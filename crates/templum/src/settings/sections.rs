//! Each section's rows, read from the workspace as it is every frame.

use gpui_kit::component::Sizable as _;
use gpui_kit::component::input::NumberInput;
use gpui_kit::component::kbd::Kbd;
use gpui_kit::component::switch::Switch;
use gpui_kit::prelude::*;
use gpui_kit::{App, ClickEvent, ElementId, Entity, SharedString, TestSupportExt, Window, div, px};

use super::agents::agent_row;
use super::edits::set_shell;
use super::fields::{CURSOR, Choice, FONT_SIZE, MODE, Number, RESET, WARN};
use super::instructions::{empty_row, instruction_row};
use super::row::{Row, menu_button, remove, text_input};
use super::{
    NumberState, SCROLLBACK, Section, args_error, args_text, chip, folder_hint, folder_text,
    program_text, set_args, set_family, set_folder, set_folder_kind, set_git_program, set_program,
};
use crate::config::{Config, Edit, ThemeConfig, WorkingDirectory};
use crate::grid::hsla;
use crate::keys::Command;
use crate::workspace::Workspace;

/// The section's rows, read from the workspace as it is now.
pub(super) fn rows(
    ws: &Workspace,
    entity: &Entity<Workspace>,
    section: Section,
    window: &mut Window,
    cx: &mut App,
) -> Vec<Row> {
    match section {
        Section::General => super::general::rows(ws, entity),
        Section::Appearance => {
            let names: Vec<SharedString> = ws
                .themes
                .iter()
                .map(|e| SharedString::from(e.theme.name.clone()))
                .collect();
            vec![
                choice_row(ws, entity, &MODE, "模式").description("跟随系统浅色或深色外观设置"),
                theme_row(ws, entity, names.clone(), false),
                theme_row(ws, entity, names, true),
            ]
        }
        Section::Canvas => {
            let on = ws.config.canvas.focus_follows_pointer;
            let e = entity.clone();
            vec![
                Row::new("canvas.focus_follows_pointer", "焦点跟随指针")
                    .description(
                        "指针悬停处的区块无需点击即可接收键盘输入。网格模式下的平铺区块始终如此",
                    )
                    .control(Switch::new("focus-follows-switch").checked(on).on_click(
                        move |on: &bool, _, cx| {
                            let on = *on;
                            e.update(cx, |ws, cx| {
                                ws.edit(
                                    Edit::set("canvas", "focus_follows_pointer", on),
                                    |c| c.canvas.focus_follows_pointer = on,
                                    cx,
                                )
                            })
                        },
                    ))
                    .reset(
                        !on,
                        remove(entity, "canvas", "focus_follows_pointer", |c| {
                            c.canvas.focus_follows_pointer = true
                        }),
                    ),
            ]
        }
        Section::Font => vec![
            font_family_row(ws, entity),
            number_row(ws, entity, &FONT_SIZE, "字号", window, cx)
                .description("100% 缩放时的字号（pt）"),
            Row::new("font.preview", "预览").below(preview(ws)),
        ],
        Section::Terminal => {
            let blink = ws.config.cursor.blink;
            let notifications = ws.config.terminal.notifications;
            let copy = ws.config.terminal.copy_on_select;
            let e = entity.clone();
            let n = entity.clone();
            let c = entity.clone();
            vec![
                choice_row(ws, entity, &CURSOR, "光标").description("方块、竖线或下划线"),
                Row::new("cursor.blink", "闪烁")
                    .description("当前聚焦终端的光标闪烁")
                    .control(Switch::new("blink-switch").checked(blink).on_click(
                        move |on: &bool, _, cx| {
                            let on = *on;
                            e.update(cx, |ws, cx| {
                                ws.edit(
                                    Edit::set("cursor", "blink", on),
                                    |c| c.cursor.blink = on,
                                    cx,
                                )
                            })
                        },
                    ))
                    .reset(
                        blink,
                        remove(entity, "cursor", "blink", |c| c.cursor.blink = false),
                    ),
                number_row(ws, entity, &SCROLLBACK, "回滚行数", window, cx)
                    .description("每个终端保留的历史输出行数"),
                Row::new("terminal.notifications", "系统通知")
                    .description("当 Templum 处于后台，且耗时命令结束或终端请求关注时发送通知")
                    .control(
                        Switch::new("notifications-switch")
                            .checked(notifications)
                            .on_click(move |on: &bool, _, cx| {
                                let on = *on;
                                n.update(cx, |ws, cx| {
                                    ws.edit(
                                        Edit::set("terminal", "notifications", on),
                                        |c| c.terminal.notifications = on,
                                        cx,
                                    )
                                })
                            }),
                    )
                    .reset(
                        !notifications,
                        remove(entity, "terminal", "notifications", |c| {
                            c.terminal.notifications = true
                        }),
                    ),
                Row::new("terminal.copy_on_select", "选中即自动复制")
                    .description("鼠标拖选文本后，松开按键即自动复制到剪贴板")
                    .control(Switch::new("copy-on-select-switch").checked(copy).on_click(
                        move |on: &bool, _, cx| {
                            let on = *on;
                            c.update(cx, |ws, cx| {
                                ws.edit(
                                    Edit::set("terminal", "copy_on_select", on),
                                    |c| c.terminal.copy_on_select = on,
                                    cx,
                                )
                            })
                        },
                    ))
                    .reset(
                        !copy,
                        remove(entity, "terminal", "copy_on_select", |c| {
                            c.terminal.copy_on_select = true
                        }),
                    ),
            ]
        }
        Section::Shell => {
            let shell = &ws.config.shell;
            let integration = shell.integration;
            let e = entity.clone();
            let mut rows = vec![
                shell_row(ws, entity),
                Row::new("shell.program", "程序")
                    .description("留空则使用上方的默认 Shell。可通过列表选择或手动输入")
                    .control(text_input(
                        entity,
                        "shell.program",
                        program_text(ws),
                        set_program,
                        window,
                        cx,
                    ))
                    .reset(
                        shell.program.is_some(),
                        remove(entity, "shell", "program", |c| c.shell.program = None),
                    ),
                Row::new("shell.args", "参数")
                    .description(
                        args_error(ws)
                            .unwrap_or("以空格分隔；使用 \"…\" 或 '…' 可在单个参数内保留空格"),
                    )
                    .control(text_input(
                        entity,
                        "shell.args",
                        args_text(ws),
                        set_args,
                        window,
                        cx,
                    ))
                    .reset(
                        !shell.args.is_empty(),
                        remove(entity, "shell", "args", |c| c.shell.args.clear()),
                    ),
                folder_kind_row(ws, entity),
            ];
            if matches!(shell.working_directory, WorkingDirectory::Path(_)) {
                rows.push(
                    Row::new("shell.folder", "文件夹")
                        .description(folder_hint(ws).unwrap_or("输入路径；~/ 表示主目录"))
                        .control(text_input(
                            entity,
                            "shell.folder",
                            folder_text(ws),
                            set_folder,
                            window,
                            cx,
                        )),
                );
            }
            rows.push(
                Row::new("shell.integration", "Shell 集成")
                    .description(
                        "bash、zsh、fish 和 PowerShell 会向 Templum 报告当前目录，以及命令的\
                         结束时机与状态",
                    )
                    .control(
                        Switch::new("integration-switch")
                            .checked(integration)
                            .on_click(move |on: &bool, _, cx| {
                                let on = *on;
                                e.update(cx, |ws, cx| {
                                    ws.edit(
                                        Edit::set("shell", "integration", on),
                                        |c| c.shell.integration = on,
                                        cx,
                                    )
                                })
                            }),
                    )
                    .reset(
                        !integration,
                        remove(entity, "shell", "integration", |c| {
                            c.shell.integration = true
                        }),
                    ),
            );
            rows
        }
        Section::Tools => {
            let program = ws.config.git.program.clone();
            let changed = ws.config.git.program() != "git";
            let version = match &ws.git_version {
                Some(Ok(v)) => v.clone(),
                Some(Err(e)) => format!("未找到：{e}"),
                None => "正在查找…".to_string(),
            };
            vec![
                Row::new("git.program", "Git")
                    .description(version)
                    .control(text_input(
                        entity,
                        "git.program",
                        program.clone(),
                        set_git_program,
                        window,
                        cx,
                    ))
                    .reset(
                        changed,
                        remove(entity, "git", "program", |c| {
                            c.git.program = "git".to_string()
                        }),
                    ),
            ]
        }
        Section::Git => super::git::rows(ws, entity, window, cx),
        // The accounts are under them (`accounts.rs`).
        Section::Agents => ws
            .agents
            .iter()
            .filter(|agent| agent.account.is_none())
            .map(|agent| agent_row(ws, entity, agent))
            .collect(),
        Section::Instructions => match ws.standing.instructions.as_slice() {
            [] => vec![empty_row()],
            list => list
                .iter()
                .map(|instruction| instruction_row(ws, entity, instruction))
                .collect(),
        },
        Section::Usage => {
            let on = ws.config.usage.claude_limits;
            let e = entity.clone();
            let mut rows = vec![
                choice_row(ws, entity, &RESET, "限额重置通知")
                    .description("当 5 小时限额或每周限额恢复时通知"),
                choice_row(ws, entity, &WARN, "接近限额警告")
                    .description("每项限额提醒一次，并附带重置时间"),
                Row::new("usage.claude_limits", "Claude Code 限额")
                    .description(
                        "Templum 每 5 分钟向 Claude Code 查询一次限额（调用其免费的 /usage），\
                         且由 Templum 启动的 Claude Code 在运行时也会同步限额信息。你原有的状态\
                         栏仍会正常显示。",
                    )
                    .control(Switch::new("claude-limits-switch").checked(on).on_click(
                        move |on: &bool, _, cx| {
                            let on = *on;
                            e.update(cx, |ws, cx| {
                                ws.edit(
                                    Edit::set("usage", "claude_limits", on),
                                    |c| c.usage.claude_limits = on,
                                    cx,
                                )
                            })
                        },
                    ))
                    .reset(
                        !on,
                        remove(entity, "usage", "claude_limits", |c| {
                            c.usage.claude_limits = true
                        }),
                    ),
            ];
            // Which agents' limits the title bar's meter shows, in turn: an account's are its own.
            let accounts = ws.agents.iter().filter(|a| {
                a.account
                    .as_ref()
                    .is_some_and(|acc| templum_usage::LIMITED.contains(&acc.kind.agent))
            });
            let ids: Vec<String> = templum_usage::LIMITED
                .iter()
                .map(|a| a.to_string())
                .chain(accounts.map(|a| a.id.clone()))
                .collect();
            for agent in ids {
                let shown = !ws.config.usage.hide.contains(&agent);
                let (e, r) = (entity.clone(), entity.clone());
                let (on_agent, reset_agent) = (agent.clone(), agent.clone());
                rows.push(
                    Row::new(
                        format!("usage.hide.{agent}"),
                        format!("在标题栏显示 {}", ws.agent_title(&agent)),
                    )
                    .description("其限额将在标题栏中与其他智能体轮流显示")
                    .control(
                        Switch::new(SharedString::from(format!("title-bar-{agent}-switch")))
                            .checked(shown)
                            .on_click(move |on: &bool, _, cx| {
                                let on = *on;
                                e.update(cx, |ws, cx| ws.show_in_title_bar(&on_agent, on, cx))
                            }),
                    )
                    .reset(!shown, move |_, cx| {
                        r.update(cx, |ws, cx| ws.show_in_title_bar(&reset_agent, true, cx))
                    }),
                );
            }
            rows
        }
        Section::Connections => super::connections::rows(ws, entity, window, cx),
        Section::Api => super::api::rows(ws, entity, window, cx),
        Section::TemplumAgent => super::templum_agent::rows(ws, entity, window, cx),
        Section::Updates => super::updates::rows(ws, entity),
        Section::Shortcuts => Command::ALL
            .map(|command| shortcut_row(ws, entity, command))
            .into_iter()
            .collect(),
    }
}

fn choice_row(
    ws: &Workspace,
    entity: &Entity<Workspace>,
    choice: &'static Choice,
    title: &'static str,
) -> Row {
    let current = (choice.get)(&ws.config);
    let default = (choice.get)(&Config::default());
    let options = choice
        .options
        .iter()
        .map(|(value, label)| (SharedString::from(*value), SharedString::from(*label)))
        .collect();
    let e = entity.clone();
    Row::new(format!("{}.{}", choice.table, choice.key), title)
        .control(menu_button(
            ElementId::Name(format!("menu-{}.{}", choice.table, choice.key).into()),
            options,
            current.into(),
            false,
            move |value, cx| {
                e.update(cx, |ws, cx| {
                    ws.edit(
                        Edit::set(choice.table, choice.key, (choice.toml)(&value)),
                        |c| (choice.set)(c, &value),
                        cx,
                    )
                })
            },
        ))
        .reset(
            current != default,
            remove(entity, choice.table, choice.key, move |c| {
                (choice.set)(c, default)
            }),
        )
}

/// `theme.light` or `theme.dark`: the built-in themes and the user's themes folder.
fn theme_row(
    ws: &Workspace,
    entity: &Entity<Workspace>,
    names: Vec<SharedString>,
    dark: bool,
) -> Row {
    let key = if dark { "dark" } else { "light" };
    let current = ws.config.theme.name(dark).to_string();
    let default = ThemeConfig::default().name(dark).to_string();
    let e = entity.clone();
    Row::new(
        format!("theme.{key}"),
        if dark { "深色主题" } else { "浅色主题" },
    )
    .description(if dark {
        "深色模式下使用"
    } else {
        "浅色模式下使用"
    })
    .control(menu_button(
        ElementId::Name(format!("menu-theme.{key}").into()),
        names.into_iter().map(|n| (n.clone(), n)).collect(),
        current.clone().into(),
        true,
        move |name, cx| {
            e.update(cx, |ws, cx| {
                ws.edit(
                    Edit::set("theme", key, name.to_string()),
                    |c| set_theme(c, dark, name.to_string()),
                    cx,
                )
            })
        },
    ))
    .reset(
        current != default,
        remove(entity, "theme", key, move |c| {
            set_theme(c, dark, default.clone())
        }),
    )
}

fn font_family_row(ws: &Workspace, entity: &Entity<Workspace>) -> Row {
    let options = std::iter::once((
        SharedString::default(),
        SharedString::from("默认（内置列表）"),
    ))
    .chain(ws.fonts.iter().map(|f| (f.clone(), f.clone())))
    .collect();
    let current = ws.config.font.family.clone().unwrap_or_default();
    let e = entity.clone();
    Row::new("font.family", "字体族")
        .description("已安装的等宽字体")
        .control(menu_button(
            "menu-font.family",
            options,
            current.into(),
            true,
            move |family, cx| e.update(cx, |ws, cx| set_family(ws, &family, cx)),
        ))
        .reset(
            ws.config.font.family.is_some(),
            remove(entity, "font", "family", |c| c.font.family = None),
        )
}

fn folder_kind_row(ws: &Workspace, entity: &Entity<Workspace>) -> Row {
    let current = match ws.config.shell.working_directory {
        WorkingDirectory::Inherit => "inherit",
        WorkingDirectory::Home => "home",
        WorkingDirectory::Path(_) => "folder",
    };
    let e = entity.clone();
    Row::new("shell.working_directory", "启动文件夹")
        .description("新建终端的初始工作目录")
        .control(menu_button(
            "menu-shell.working_directory",
            vec![
                ("inherit".into(), "继承当前聚焦区块的目录".into()),
                ("home".into(), "主目录".into()),
                ("folder".into(), "指定文件夹…".into()),
            ],
            current.into(),
            false,
            move |kind, cx| e.update(cx, |ws, cx| set_folder_kind(ws, &kind, cx)),
        ))
        .reset(
            current != "inherit",
            remove(entity, "shell", "working_directory", |c| {
                c.shell.working_directory = WorkingDirectory::Inherit
            }),
        )
}

pub(super) fn number_row(
    ws: &Workspace,
    entity: &Entity<Workspace>,
    n: &'static Number,
    title: &'static str,
    window: &mut Window,
    cx: &mut App,
) -> Row {
    let value = (n.get)(&ws.config);
    let default = (n.get)(&Config::default());
    let e = entity.clone();
    let key = SharedString::from(format!("number-{}.{}", n.table, n.key));
    let state = window.use_keyed_state(key, cx, move |window, cx| {
        NumberState::new(e, n, value, window, cx)
    });
    // A hand edit of the file, or a reset, replaces the text.
    state.update(cx, |state, cx| {
        if state.shown != value {
            state.shown = value;
            state.input.update(cx, |input, cx| {
                input.set_value(value.to_string(), window, cx)
            });
        }
    });
    Row::new(format!("{}.{}", n.table, n.key), title)
        .control(NumberInput::new(&state.read(cx).input).small().w_32())
        .reset(
            value != default,
            remove(entity, n.table, n.key, move |c| (n.set)(c, default)),
        )
}

/// One command's shortcuts as keys; a click starts recording. Resetting removes
/// `keys.<command>` (the OS defaults again).
fn shortcut_row(ws: &Workspace, entity: &Entity<Workspace>, command: Command) -> Row {
    let recording = ws.recording == Some(command);
    let strokes = ws.keymap.keystrokes(command);
    let ui = ws.ui;
    let e = entity.clone();
    let control = div()
        .id(ElementId::Name(
            format!("shortcut-{}", command.name()).into(),
        ))
        .flex()
        .items_center()
        .gap(px(4.0))
        .px(px(6.0))
        .py(px(3.0))
        .rounded(px(8.0))
        .border_1()
        .border_color(if recording {
            ui.accent
        } else {
            gpui_kit::transparent_black()
        })
        .text_size(px(12.0))
        .cursor_pointer()
        .hover(move |s| s.bg(ui.hover))
        .map(|el| {
            if recording {
                el.child("请按下快捷键…")
            } else if strokes.is_empty() {
                el.text_color(ui.title_dim).child("无")
            } else {
                el.children(strokes.iter().cloned().map(|s| chip(Kbd::new(s), ui)))
            }
        })
        .on_click(move |_: &ClickEvent, window, cx| {
            e.update(cx, |ws, cx| ws.record(command, window, cx))
        })
        .test_support();
    let description = match &ws.key_note {
        Some(note) if recording => Some(SharedString::from(note.clone())),
        _ if recording => Some("按 Esc 取消；按 Backspace 清除快捷键".into()),
        _ => None,
    };
    let e = entity.clone();
    let row = Row::new(format!("keys.{}", command.name()), command.title())
        .control(control)
        .reset(ws.config.keys.get(command).is_some(), move |window, cx| {
            e.update(cx, |ws, cx| ws.reset_shortcut(command, window, cx))
        });
    match description {
        Some(text) => row.description(text),
        None => row,
    }
}

/// A few lines of terminal output in the chosen font, size and theme.
fn preview(ws: &Workspace) -> impl IntoElement {
    let family = ws.cell.font.family.clone();
    let size = ws.config.font.size;
    let p = ws.theme.palette;
    let line = |parts: &[(&str, templum_terminal::Rgb)]| {
        div().flex().children(
            parts
                .iter()
                .map(|(text, color)| div().text_color(hsla(*color, 1.0)).child(text.to_string())),
        )
    };
    div()
        .w_full()
        .p(px(12.0))
        .rounded(px(8.0))
        .border_1()
        .border_color(ws.ui.hairline)
        .bg(hsla(p.background, 1.0))
        .font_family(family)
        .text_size(px(size))
        .child(line(&[("~/templum", p.ansi[4])]))
        .child(line(&[("❯ ", p.ansi[2]), ("cargo test", p.foreground)]))
        .child(line(&[
            ("test result: ", p.foreground),
            ("ok", p.ansi[2]),
            (". 135 passed", p.foreground),
        ]))
}

/// The shell new terminals run: the default, or one found on this computer. One set by hand that
/// isn't in the list shows as Custom.
fn shell_row(ws: &Workspace, entity: &Entity<Workspace>) -> Row {
    let shell = &ws.config.shell;
    let current = match &shell.program {
        None => "default".to_string(),
        Some(program) => ws
            .shells
            .iter()
            .position(|s| s.program == *program && s.args == shell.args)
            .map_or_else(|| "custom".to_string(), |i| i.to_string()),
    };
    let mut options: Vec<(SharedString, SharedString)> = vec![(
        "default".into(),
        format!("默认 ({})", ws.default_shell).into(),
    )];
    options.extend(
        ws.shells
            .iter()
            .enumerate()
            .map(|(i, s)| (i.to_string().into(), s.label.clone().into())),
    );
    if current == "custom" {
        options.push(("custom".into(), "自定义".into()));
    }
    let (e, shells) = (entity.clone(), ws.shells.clone());
    let reset = entity.clone();
    Row::new("shell.shell", "Shell")
        .description("新建终端时运行的 Shell")
        .control(menu_button(
            "menu-shell.shell",
            options,
            current.into(),
            false,
            move |value, cx| {
                let chosen = value.parse::<usize>().ok().and_then(|i| shells.get(i));
                if chosen.is_none() && value != "default" {
                    return;
                }
                e.update(cx, |ws, cx| set_shell(ws, chosen, cx))
            },
        ))
        .reset(shell.program.is_some(), move |_, cx| {
            reset.update(cx, |ws, cx| set_shell(ws, None, cx))
        })
}

pub(crate) fn set_theme(c: &mut Config, dark: bool, name: String) {
    if dark {
        c.theme.dark = name;
    } else {
        c.theme.light = name;
    }
}
