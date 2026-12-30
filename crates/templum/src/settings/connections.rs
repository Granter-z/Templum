//! Settings ▸ Connections (docs/specs/connections.md, Config): the switch for the agents Templum
//! opens, Templum's server for other agents to copy, and Gemini CLI's extension.

use std::path::Path;

use gpui_kit::component::clipboard::Clipboard;
use gpui_kit::component::spinner::Spinner;
use gpui_kit::component::switch::Switch;
use gpui_kit::component::{Sizable as _, Size as UiSize};
use gpui_kit::prelude::*;
use gpui_kit::{App, ClickEvent, Entity, TestSupportExt, Window, div, px};

use super::fields::QUESTION_TIMEOUT;
use super::row::{Row, remove};
use super::sections::number_row;
use crate::config::Edit;
use crate::grid::hsla;
use crate::prompt;
use crate::workspace::{TryIt, Workspace, templum_in};

/// The questions Install and Remove ask: title, text, button.
pub(crate) const INSTALL: (&str, &str, &str) = (
    "在 Gemini CLI 中安装 Templum？",
    "Templum 将运行 gemini extensions link 链接其扩展。此后你打开的每个 Gemini CLI 都会启用 \
     Templum 的服务器和钩子；在 Templum 之外运行时服务器会显示为未连接。可随时通过「移除」撤销。",
    "安装",
);
const REMOVE: (&str, &str, &str) = (
    "从 Gemini CLI 中移除 Templum？",
    "Templum 将运行 gemini extensions uninstall templum。",
    "移除",
);

pub(super) fn rows(
    ws: &Workspace,
    entity: &Entity<Workspace>,
    window: &mut Window,
    cx: &mut App,
) -> Vec<Row> {
    let on = ws.config.connections.enabled;
    let sound = ws.config.connections.sound;
    let e = entity.clone();
    let s = entity.clone();
    let mut rows = vec![
        Row::new("connections.enabled", "Templum 中的智能体")
            .description(
                "从画布启动或在终端中运行的智能体将获得 Templum 的服务器和钩子，可读写与其连线的区块",
            )
            .control(Switch::new("connections-switch").checked(on).on_click(
                move |on: &bool, _, cx| {
                    let on = *on;
                    e.update(cx, |ws, cx| {
                        ws.edit(
                            Edit::set("connections", "enabled", on),
                            |c| c.connections.enabled = on,
                            cx,
                        )
                    })
                },
            ))
            .reset(
                !on,
                remove(entity, "connections", "enabled", |c| {
                    c.connections.enabled = true
                }),
            ),
        number_row(ws, entity, &QUESTION_TIMEOUT, "提问等待时间", window, cx).description(
            "智能体提问等待你回复的超时时间（分钟）。设为 0 表示一直等待",
        ),
        Row::new("connections.sound", "提示音")
            .description("当智能体向你提问时播放简短提示音")
            .control(Switch::new("connections-sound").checked(sound).on_click(
                move |on: &bool, _, cx| {
                    let on = *on;
                    s.update(cx, |ws, cx| {
                        ws.edit(
                            Edit::set("connections", "sound", on),
                            |c| c.connections.sound = on,
                            cx,
                        )
                    })
                },
            ))
            .reset(
                !sound,
                remove(entity, "connections", "sound", |c| {
                    c.connections.sound = true
                }),
            ),
    ];
    let Some(data) = ws.data_dir.as_deref().filter(|_| ws.bus.is_some()) else {
        rows.push(Row::new("connections.none", "无服务器").description(
            "当前 Templum 未启用数据文件夹：智能体无法连接其服务器，终端中也没有 templum 命令",
        ));
        return rows;
    };
    let command = format!("{} mcp", templum_in(data).display());
    rows.push(
        Row::new("connections.command", "其他智能体")
            .description(
                "Grok Build、Cursor CLI、Kimi Code 或自定义智能体：将此命令添加到它们的 MCP \
                 服务器配置中。它会自动识别所在终端对应的区块；若智能体只传递显式指定的环境变量，\
                 请同时传入 TEMPLUM_BUS 和 TEMPLUM_TERMINAL",
            )
            .control(Clipboard::new("connections-copy").value(command.clone()))
            .below(
                div()
                    .id("connections-command")
                    .font_family(ws.cell.font.family.clone())
                    .text_size(px(12.0))
                    .child(command)
                    .test_support(),
            ),
    );
    rows.push(gemini_row(ws, entity, data));
    rows
}

/// Gemini CLI: Install or Remove, each after a question (it spins while Gemini CLI runs), and
/// under it what went wrong, in red.
fn gemini_row(ws: &Workspace, entity: &Entity<Workspace>, data: &Path) -> Row {
    let ui = ws.ui;
    let running = matches!(ws.gemini_job, Some(TryIt::Running(_)));
    let installed = crate::agents::dirs(data)
        .gemini
        .is_some_and(|dir| templum_usage::gemini::installed(&dir));
    let e = entity.clone();
    let button = div()
        .id("gemini-setup")
        .flex()
        .items_center()
        .gap(px(6.0))
        .px(px(10.0))
        .py(px(3.0))
        .rounded_full()
        .border_1()
        .border_color(ui.hairline)
        .text_size(px(12.0))
        .when(running, |el| {
            el.child(Spinner::new().with_size(UiSize::Size(px(12.0))))
        })
        .when(!running, |el| {
            el.cursor_pointer()
                .hover(move |s| s.bg(ui.hover))
                .active(move |s| s.bg(ui.pressed))
                .on_click(move |_: &ClickEvent, window, cx| {
                    let e = e.clone();
                    let (title, text, ok) = if installed { REMOVE } else { INSTALL };
                    prompt::confirm(
                        title,
                        text,
                        ok,
                        move |_, cx| e.update(cx, |ws, cx| ws.setup_gemini(!installed, None, cx)),
                        window,
                        cx,
                    );
                })
        })
        .child(if installed { "移除" } else { "安装" })
        .test_support();
    let row = Row::new("connections.gemini", "Gemini CLI")
        .description(if installed {
            "已安装 Templum 扩展：此后打开的每个 Gemini CLI 都会自动连接其服务器和钩子"
        } else {
            "以扩展形式提供 Templum 的服务器和钩子，安装一次即可在所有 Gemini CLI 会话中生效"
        })
        .control(button);
    match &ws.gemini_job {
        Some(TryIt::Failed(why)) => row.below(
            div()
                .id("gemini-setup-result")
                .p(px(8.0))
                .rounded(px(6.0))
                .border_1()
                .border_color(ui.hairline)
                .font_family(ws.cell.font.family.clone())
                .text_size(px(12.0))
                .text_color(hsla(ws.theme.palette.ansi[1], 1.0))
                .child(why.clone())
                .test_support(),
        ),
        _ => row,
    }
}
