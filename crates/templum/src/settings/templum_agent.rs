//! Settings ▸ Templum Agent (docs/specs/templum-agent.md#settings--templum-agent): the agent the
//! chat runs on, its model and effort, and the pill.

use gpui_kit::component::switch::Switch;
use gpui_kit::{App, Context, ElementId, Entity, SharedString, Window};

use super::fields::MAX_AGENTS;
use super::row::{Row, menu_button, remove, text_input};
use super::sections::number_row;
use crate::config::Edit;
use crate::workspace::Workspace;

/// The engines the Templum Agent runs on: Claude Code.
fn claude() -> templum_terminal::Agent {
    templum_terminal::Agent::from_name("claude").expect("Claude Code")
}

pub(super) fn rows(
    ws: &Workspace,
    entity: &Entity<Workspace>,
    window: &mut Window,
    cx: &mut App,
) -> Vec<Row> {
    let config = &ws.config.templum_agent;
    let label = if templum_terminal::installed("claude") {
        "Claude Code".to_string()
    } else {
        "Claude Code（未安装）".to_string()
    };
    let effort_label = |effort: &'static str| match effort {
        "low" => "低",
        "medium" => "中",
        "high" => "高",
        "max" => "最高",
        "xhigh" => "极高",
        other => other,
    };
    let efforts = std::iter::once((SharedString::default(), SharedString::from("默认")))
        .chain(
            claude()
                .efforts()
                .iter()
                .map(|e| (SharedString::from(*e), SharedString::from(effort_label(e)))),
        )
        .collect();
    let (e, p) = (entity.clone(), entity.clone());
    let pill = config.pill;
    let mut rows = vec![
        Row::new("templum_agent.agent", "智能体")
            .description("对话栏底层使用的 CLI 智能体，使用你现有的登录与套餐")
            .control(menu_button(
                ElementId::Name("menu-templum_agent.agent".into()),
                vec![(SharedString::from("claude"), SharedString::from(label))],
                SharedString::from(config.agent.clone()),
                false,
                |_, _| {},
            )),
    ];
    rows.extend(model_rows(ws, entity, window, cx));
    rows.extend([
        Row::new("templum_agent.effort", "思考强度")
            .description("决定其推理投入的程度")
            .control(menu_button(
                ElementId::Name("menu-templum_agent.effort".into()),
                efforts,
                SharedString::from(config.effort.clone()),
                false,
                move |effort, cx| e.update(cx, |ws, cx| set_effort(ws, &effort, cx)),
            ))
            .reset(
                !config.effort.is_empty(),
                remove(entity, "templum_agent", "effort", |c| {
                    c.templum_agent.effort.clear()
                }),
            ),
        Row::new("templum_agent.pill", "输入框胶囊")
            .description("位于画布底部的输入框；关闭后仍可通过快捷键打开")
            .control(Switch::new("templum-agent-pill").checked(pill).on_click(
                move |on: &bool, _, cx| {
                    let on = *on;
                    p.update(cx, |ws, cx| {
                        ws.edit(
                            Edit::set("templum_agent", "pill", on),
                            |c| c.templum_agent.pill = on,
                            cx,
                        )
                    })
                },
            ))
            .reset(
                !pill,
                remove(entity, "templum_agent", "pill", |c| {
                    c.templum_agent.pill = true
                }),
            ),
        number_row(ws, entity, &MAX_AGENTS, "同时运行的智能体数量", window, cx)
            .description("最多可并行运行的任务数；新任务会等待现有任务结束"),
    ]);
    rows
}

/// The agent's models (Default, then its list) with Another model under them to type one the
/// list doesn't have; an engine with no list gets the text field alone.
fn model_rows(
    ws: &Workspace,
    entity: &Entity<Workspace>,
    window: &mut Window,
    cx: &mut App,
) -> Vec<Row> {
    let model = ws.config.templum_agent.model.clone();
    let models = ws.engine_models();
    let typed = |row: Row, key, window: &mut Window, cx: &mut App| {
        row.control(text_input(
            entity,
            key,
            model.clone(),
            set_model,
            window,
            cx,
        ))
    };
    let reset = |row: Row| {
        row.reset(
            !model.is_empty(),
            remove(entity, "templum_agent", "model", |c| {
                c.templum_agent.model.clear()
            }),
        )
    };
    if models.is_empty() {
        let row = Row::new("templum_agent.model", "模型")
            .description("留空则使用智能体默认模型：1 到 64 个字母、数字、.、-、_、: 或 /");
        return vec![reset(typed(row, "templum_agent.model", window, cx))];
    }
    let options = std::iter::once(SharedString::default())
        .chain(models.into_iter().map(SharedString::from))
        .map(|m| {
            let label = if m.is_empty() {
                "默认".into()
            } else {
                m.clone()
            };
            (m, label)
        })
        .collect();
    let e = entity.clone();
    let picker = Row::new("templum_agent.model", "模型")
        .description("默认使用智能体自带设置；也可以在下方手动输入其他模型")
        .control(menu_button(
            ElementId::Name("menu-templum_agent.model".into()),
            options,
            SharedString::from(model.clone()),
            false,
            move |m, cx| e.update(cx, |ws, cx| set_model(ws, &m, cx)),
        ));
    let other =
        Row::new("templum_agent.other_model", "其他模型").description("手动输入列表中未包含的模型");
    vec![
        reset(picker),
        typed(other, "templum_agent.other_model", window, cx),
    ]
}

/// `templum_agent.model`, trimmed: empty removes the key; a model Templum wouldn't type isn't
/// taken (the field goes back to the last one).
pub(crate) fn set_model(ws: &mut Workspace, text: &str, cx: &mut Context<Workspace>) {
    let model = text.trim().to_string();
    if model.is_empty() {
        ws.edit(
            Edit::remove("templum_agent", "model"),
            |c| c.templum_agent.model.clear(),
            cx,
        );
    } else if claude().launch_args(Some(&model), None).is_ok() {
        ws.edit(
            Edit::set("templum_agent", "model", model.clone()),
            move |c| c.templum_agent.model = model.clone(),
            cx,
        );
    }
}

/// `templum_agent.effort`: Default removes the key.
fn set_effort(ws: &mut Workspace, effort: &str, cx: &mut Context<Workspace>) {
    let effort = effort.to_string();
    if effort.is_empty() {
        ws.edit(
            Edit::remove("templum_agent", "effort"),
            |c| c.templum_agent.effort.clear(),
            cx,
        );
    } else {
        ws.edit(
            Edit::set("templum_agent", "effort", effort.clone()),
            move |c| c.templum_agent.effort = effort.clone(),
            cx,
        );
    }
}
