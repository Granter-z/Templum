//! Settings ▸ API (docs/specs/api.md, Settings ▸ API): the switch, who can reach it, HTTPS and
//! its certificate, the web pages allowed to call, the tokens and who is connected.

use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};

use chrono::{Local, NaiveDate};
use gpui_kit::component::WindowExt as _;
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::clipboard::Clipboard;
use gpui_kit::component::dialog::DialogButtonProps;
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::switch::Switch;
use gpui_kit::prelude::*;
use gpui_kit::{
    App, ClickEvent, Context, ElementId, Entity, SharedString, TestSupportExt, Window, div, px,
};
use templum_api::store::{Listen, Scope, Tls, Token, Use, Way};

use super::row::{Row, commit_input, menu_button, text_area};
use crate::grid::hsla;
use crate::prompt;
use crate::theme::Ui;
use crate::workspace::{Workspace, show_notification};

/// The words of the line under HTTPS, when it is plain on this computer.
pub(crate) const PLAIN: &str =
    "此电脑上使用明文 HTTP：请通过隧道或代理提供 HTTPS（如 cloudflared）。";
pub(crate) const NEEDS_HTTPS: &str = "在此电脑之外访问 API 必须启用 HTTPS。";
const FULL_WARNING: &str = "持有完全权限令牌的任何人都可以在此电脑上执行命令。";
const SHOWN_ONCE: &str = "请立即复制：Templum 仅保存其指纹，之后将无法再次查看。";
const NO_CLIENT: &str = "当前没有已连接的客户端。";

/// How long ago, in the largest unit that is at least 1: "3 min", "2 days".
pub(crate) fn span(secs: u64) -> String {
    let (n, unit) = match secs {
        0..=59 => (secs, " 秒"),
        60..=3599 => (secs / 60, " 分钟"),
        3600..=86_399 => (secs / 3600, " 小时"),
        _ => (secs / 86_400, " 天"),
    };
    format!("{n}{unit}")
}

/// "expires in 29 days", "never expires", "expired 2 days ago".
pub(crate) fn expiry_words(expires: Option<u64>, now: u64) -> String {
    match expires {
        None => "永不过期".into(),
        Some(end) if end > now => format!("{}后过期", span(end - now)),
        Some(end) => format!("已过期 {}", span(now - end)),
    }
}

/// "last used 3 min ago from 203.0.113.7", "never used".
pub(crate) fn used_words(last: Option<&Use>, now: u64) -> String {
    match last {
        None => "从未使用".into(),
        Some(used) => format!(
            "{}前由 {} 使用",
            span(now.saturating_sub(used.at)),
            used.addr
        ),
    }
}

/// What a share's token says it is in place of its workspaces: "share of API", or "share of a
/// deleted workspace" when the workspace it was made for is not among `names` (workspace id →
/// name). None for a token Settings made.
pub(crate) fn share_line(token: &Token, names: &HashMap<String, String>) -> Option<String> {
    token.share.as_ref()?;
    // The token's list is the truth: the workspace it was made for may be gone and its id used again.
    let live = token
        .workspaces
        .iter()
        .flatten()
        .find_map(|id| names.get(id));
    Some(match live {
        Some(name) => format!("共享自 {name}"),
        None => "共享自已删除的工作区".into(),
    })
}

/// What New certificate's question says it breaks: every client that pinned the old one, and the
/// `direct` mirrors that did.
pub(crate) fn renew_words(direct: usize) -> String {
    let base = "已固定旧证书的客户端将无法继续连接";
    match direct {
        0 => format!("{base}。"),
        n => format!("{base}，其中包括 {n} 个直接连接的镜像：请重新为其共享。"),
    }
}

/// The end of the day `YYYY-MM-DD`, local time, in Unix seconds.
pub(crate) fn end_of(date: &str) -> Option<u64> {
    let day = NaiveDate::parse_from_str(date.trim(), "%Y-%m-%d").ok()?;
    let end = day
        .and_hms_opt(23, 59, 59)?
        .and_local_timezone(Local)
        .latest()?;
    u64::try_from(end.timestamp()).ok()
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

fn pill(
    ui: Ui,
    id: &'static str,
    label: impl Into<SharedString>,
) -> gpui_kit::Stateful<gpui_kit::Div> {
    div()
        .id(id)
        .flex()
        .items_center()
        .px(px(10.0))
        .py(px(3.0))
        .rounded_full()
        .border_1()
        .border_color(ui.hairline)
        .text_size(px(12.0))
        .cursor_pointer()
        .hover(move |s| s.bg(ui.hover))
        .active(move |s| s.bg(ui.pressed))
        .child(label.into())
}

fn set_port(ws: &mut Workspace, text: &str, cx: &mut Context<Workspace>) -> Result<(), String> {
    match text.trim().parse::<u16>() {
        Ok(port) if port >= 1024 => {
            ws.api_edit(|s| s.port = port, cx);
            Ok(())
        }
        _ => Err("端口号需为 1024 到 65535 之间的数字。".into()),
    }
}

fn set_address(ws: &mut Workspace, text: &str, cx: &mut Context<Workspace>) -> Result<(), String> {
    let text = text.trim().to_string();
    ws.api_edit(|s| s.listen = Listen::Address(text), cx);
    Ok(())
}

fn set_cert(ws: &mut Workspace, text: &str, cx: &mut Context<Workspace>) -> Result<(), String> {
    let text = text.trim().to_string();
    ws.api_edit(
        |s| {
            if let Tls::Files { cert, .. } = &mut s.tls {
                *cert = text.into();
            }
        },
        cx,
    );
    Ok(())
}

fn set_key(ws: &mut Workspace, text: &str, cx: &mut Context<Workspace>) -> Result<(), String> {
    let text = text.trim().to_string();
    ws.api_edit(
        |s| {
            if let Tls::Files { key, .. } = &mut s.tls {
                *key = text.into();
            }
        },
        cx,
    );
    Ok(())
}

fn set_origins(ws: &mut Workspace, text: &str, cx: &mut Context<Workspace>) {
    let origins: Vec<String> = text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(String::from)
        .collect();
    ws.api_edit(|s| s.origins = origins, cx);
}

pub(super) fn rows(
    ws: &Workspace,
    entity: &Entity<Workspace>,
    window: &mut Window,
    cx: &mut App,
) -> Vec<Row> {
    let ui = ws.ui;
    let red = hsla(ws.theme.palette.ansi[1], 1.0);
    let Some(store) = ws.api.store.as_ref() else {
        return vec![
            Row::new("api.none", "无 API")
                .description("当前 Templum 未启用数据文件夹，而 API 需要将令牌保存在其中"),
        ];
    };
    let settings = &store.settings;
    let e = entity.clone();
    let mut rows = Vec::new();

    // The switch, and what it did.
    let mut on = Row::new("api.enabled", "开启 API")
        .description("默认关闭；开启后仅响应你创建的令牌")
        .control(
            Switch::new("api-switch")
                .checked(settings.enabled)
                .on_click(move |on: &bool, _, cx| {
                    let on = *on;
                    e.update(cx, |ws, cx| ws.api_edit(|s| s.enabled = on, cx))
                }),
        );
    if settings.enabled {
        on = match (&ws.api.server, &ws.api.error) {
            (Some(server), _) => {
                let url = format!(
                    "{}://{}",
                    if ws.api_tls() { "https" } else { "http" },
                    server.addr()
                );
                on.below(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .text_size(px(12.0))
                        .child(
                            div()
                                .id("api-listening")
                                .child(format!("正在监听 {url}"))
                                .test_support(),
                        )
                        .child(Clipboard::new("api-copy-url").value(url)),
                )
            }
            (None, Some(why)) => on.below(
                div()
                    .id("api-error")
                    .text_size(px(12.0))
                    .text_color(red)
                    .child(why.clone())
                    .test_support(),
            ),
            (None, None) => on,
        };
    }
    rows.push(on);

    // Who can reach it.
    let kind = match &settings.listen {
        Listen::Loopback => "loopback",
        Listen::All => "all",
        Listen::Address(_) => "address",
    };
    let e = entity.clone();
    let options = vec![
        ("loopback".into(), "仅限本机 (127.0.0.1)".into()),
        ("all".into(), "本机所有网络 (0.0.0.0)".into()),
        ("address".into(), "指定地址…".into()),
    ];
    let mut reach = Row::new("api.listen", "允许访问范围").control(menu_button(
        "menu-api-listen",
        options,
        kind.into(),
        false,
        move |value: SharedString, cx: &mut App| {
            e.update(cx, |ws, cx| {
                ws.api_edit(
                    |s| {
                        s.listen = match value.as_ref() {
                            "all" => Listen::All,
                            "address" => Listen::Address(String::new()),
                            _ => Listen::Loopback,
                        }
                    },
                    cx,
                )
            })
        },
    ));
    if let Listen::Address(address) = &settings.listen {
        reach = reach.below(commit_input(
            entity,
            "api-address",
            address.clone(),
            set_address,
            red,
            window,
            cx,
        ));
    }
    rows.push(reach);

    rows.push(
        Row::new("api.port", "端口")
            .description("1024–65535。固定端口可避免隧道配置失效")
            .control(commit_input(
                entity,
                "api-port",
                settings.port.to_string(),
                set_port,
                red,
                window,
                cx,
            )),
    );

    // HTTPS.
    let loopback = matches!(settings.listen, Listen::Loopback)
        || matches!(&settings.listen, Listen::Address(a) if a.trim().parse::<std::net::IpAddr>().is_ok_and(|ip| ip.is_loopback()));
    let tls_kind = match &settings.tls {
        Tls::Off => "off",
        Tls::Own => "own",
        Tls::Files { .. } => "files",
    };
    let mut tls_options: Vec<(SharedString, SharedString)> = Vec::new();
    if loopback {
        tls_options.push(("off".into(), "关闭：由隧道或代理提供 HTTPS".into()));
    }
    tls_options.push(("own".into(), "Templum 自签证书".into()));
    tls_options.push(("files".into(), "自定义证书…".into()));
    let e = entity.clone();
    let words = if loopback && tls_kind == "off" {
        PLAIN
    } else if !loopback {
        NEEDS_HTTPS
    } else {
        ""
    };
    let mut https = Row::new("api.tls", "HTTPS")
        .description(words)
        .control(menu_button(
            "menu-api-tls",
            tls_options,
            tls_kind.into(),
            false,
            move |value: SharedString, cx: &mut App| {
                e.update(cx, |ws, cx| {
                    ws.api_edit(
                        |s| {
                            s.tls = match value.as_ref() {
                                "own" => Tls::Own,
                                "files" => Tls::Files {
                                    cert: Default::default(),
                                    key: Default::default(),
                                },
                                _ => Tls::Off,
                            }
                        },
                        cx,
                    )
                })
            },
        ));
    if let Tls::Files { cert, key } = &settings.tls {
        https = https.below(
            div()
                .flex()
                .flex_col()
                .gap(px(6.0))
                .child(
                    div()
                        .text_size(px(12.0))
                        .text_color(ui.title_dim)
                        .child("证书（PEM）与私钥（PEM）"),
                )
                .child(commit_input(
                    entity,
                    "api-cert",
                    cert.display().to_string(),
                    set_cert,
                    red,
                    window,
                    cx,
                ))
                .child(commit_input(
                    entity,
                    "api-key",
                    key.display().to_string(),
                    set_key,
                    red,
                    window,
                    cx,
                )),
        );
    }
    rows.push(https);

    if matches!(settings.tls, Tls::Own) {
        rows.push(certificate_row(ws, entity, ui));
    }

    rows.push(
        Row::new("api.origins", "允许访问的网页")
            .description("每行一个来源（如 https://dash.example.com）。留空则禁止任何网页调用 API")
            .below(text_area(
                entity,
                "api-origins",
                settings.origins.join("\n"),
                3,
                set_origins,
                window,
                cx,
            )),
    );

    // Tokens.
    let at = now();
    let names: HashMap<String, String> = ws
        .order()
        .iter()
        .map(|s| (s.id.clone(), s.name.clone()))
        .collect();
    for token in &store.tokens {
        let id = token.id;
        let e = entity.clone();
        let workspaces = share_line(token, &names).unwrap_or_else(|| match &token.workspaces {
            None => "全部工作区".to_string(),
            Some(list) => list
                .iter()
                .map(|id| names.get(id).cloned().unwrap_or_else(|| id.clone()))
                .collect::<Vec<_>>()
                .join("、"),
        });
        let scope = match token.scope {
            Scope::Read => "只读",
            Scope::Control => "控制",
            Scope::Full => "完全权限",
        };
        let expired = token.expires.is_some_and(|end| end <= at);
        let detail = format!(
            "{} · {} · {} · {}",
            scope,
            workspaces,
            expiry_words(token.expires, at),
            used_words(token.last.as_ref(), at)
        );
        rows.push(
            Row::new(format!("api.token.{id}"), token.name.clone())
                .description(detail)
                .control(
                    pill(ui, "api-revoke", "吊销")
                        .id(ElementId::Name(format!("api-revoke-{id}").into()))
                        .when(expired, |el| {
                            el.text_color(hsla(ws.theme.palette.ansi[3], 1.0))
                        })
                        .on_click(move |_: &ClickEvent, _, cx| {
                            e.update(cx, |ws, cx| ws.revoke_token(id, cx))
                        })
                        .test_support(),
                ),
        );
    }
    let e = entity.clone();
    rows.push(
        Row::new("api.new-token", "令牌")
            .description("客户端通过 Authorization: Bearer 发送的密钥。仅显示一次，仅以指纹保存")
            .control(
                pill(ui, "api-new-token", "新建令牌…")
                    .on_click(move |_: &ClickEvent, window, cx| {
                        e.update(cx, |ws, cx| token_dialog(ws, window, cx))
                    })
                    .test_support(),
            ),
    );
    if !store.tokens.is_empty() {
        let (e, n) = (entity.clone(), store.tokens.len());
        rows.push(
            Row::new("api.revoke-all", "全部吊销").control(
                pill(ui, "api-revoke-all", "全部吊销")
                    .on_click(move |_: &ClickEvent, window, cx| {
                        let e = e.clone();
                        prompt::confirm(
                            format!("吊销全部 {n} 个令牌？"),
                            "所有客户端将立即断开连接。",
                            "全部吊销",
                            move |_, cx| e.update(cx, |ws, cx| ws.revoke_all_tokens(cx)),
                            window,
                            cx,
                        )
                    })
                    .test_support(),
            ),
        );
    }

    // Who is connected.
    let clients = ws
        .api
        .server
        .as_ref()
        .map(|s| s.clients())
        .unwrap_or_default();
    if clients.is_empty() {
        rows.push(Row::new("api.clients", "当前连接").description(NO_CLIENT));
    }
    for client in clients {
        let (e, id) = (entity.clone(), client.id);
        let listening = if client.streaming {
            " · 正在监听事件"
        } else {
            ""
        };
        rows.push(
            Row::new(
                format!("api.client.{id}"),
                format!("{} · {}", client.name, client.addr),
            )
            .description(format!(
                "已连接 {}{listening}",
                span(at.saturating_sub(client.since))
            ))
            .control(
                pill(ui, "api-disconnect", "断开连接")
                    .id(ElementId::Name(format!("api-disconnect-{id}").into()))
                    .on_click(move |_: &ClickEvent, _, cx| {
                        e.update(cx, |ws, _| ws.disconnect_client(id))
                    })
                    .test_support(),
            ),
        );
    }
    rows
}

/// Templum's certificate: its fingerprint to pin, a copy to install, and a new one.
fn certificate_row(ws: &Workspace, entity: &Entity<Workspace>, ui: Ui) -> Row {
    let fingerprint = ws.api.fingerprint.clone().unwrap_or_default();
    let (save, renew) = (entity.clone(), entity.clone());
    // The mirrors that pinned it: a live share made for Directly.
    let at = now();
    let direct = ws
        .api
        .store
        .iter()
        .flat_map(|s| s.tokens.iter())
        .filter(|t| {
            t.live(at)
                && t.share
                    .as_ref()
                    .is_some_and(|share| share.way == Way::Pinned)
        });
    let question = renew_words(direct.count());
    Row::new("api.certificate", "证书")
        .description("SHA-256 指纹供客户端固定信任。可在手机上安装该 .pem 文件以信任证书")
        .below(
            div()
                .flex()
                .flex_col()
                .gap(px(6.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .child(
                            div()
                                .id("api-fingerprint")
                                .flex_1()
                                .min_w(px(0.0))
                                .text_size(px(11.0))
                                .font_family(ws.cell.font.family.clone())
                                .overflow_hidden()
                                .child(fingerprint.clone())
                                .test_support(),
                        )
                        .child(Clipboard::new("api-copy-fingerprint").value(fingerprint)),
                )
                .child(
                    div()
                        .flex()
                        .gap(px(8.0))
                        .child(
                            pill(ui, "api-save-certificate", "保存证书…")
                                .on_click(move |_: &ClickEvent, window, cx| {
                                    save.update(cx, |ws, cx| ws.save_certificate(window, cx))
                                })
                                .test_support(),
                        )
                        .child(
                            pill(ui, "api-new-certificate", "重新生成证书")
                                .on_click(move |_: &ClickEvent, window, cx| {
                                    let e = renew.clone();
                                    prompt::confirm(
                                        "重新生成证书？",
                                        question.clone(),
                                        "重新生成",
                                        move |_, cx| {
                                            e.update(cx, |ws, cx| ws.renew_certificate(cx))
                                        },
                                        window,
                                        cx,
                                    )
                                })
                                .test_support(),
                        ),
                ),
        )
}

/// How long a new token lives.
#[derive(Clone, Copy, PartialEq)]
enum Life {
    Days(u64),
    Date,
    Never,
}

/// What the New token dialog holds.
struct Draft {
    scope: Scope,
    life: Life,
    /// None: all workspaces.
    workspaces: Option<Vec<String>>,
}

/// New token…: a name, what it can do, when it expires and which workspaces; Make token, then the
/// token once.
fn token_dialog(ws: &Workspace, window: &mut Window, cx: &mut Context<Workspace>) {
    let ui = ws.ui;
    let entity = cx.entity();
    let name = cx.new(|cx| InputState::new(window, cx).placeholder("用途说明，如：手机、仪表盘"));
    let date = cx.new(|cx| InputState::new(window, cx).placeholder("YYYY-MM-DD"));
    let draft = cx.new(|_| Draft {
        scope: Scope::Control,
        life: Life::Days(30),
        workspaces: None,
    });
    let spaces: Vec<(String, String)> = ws
        .order()
        .iter()
        .map(|s| (s.id.clone(), s.name.clone()))
        .collect();
    let first = name.clone();
    window.open_alert_dialog(cx, move |alert, _, cx| {
        let current = draft.read(cx);
        let (scope, life, chosen) = (current.scope, current.life, current.workspaces.clone());
        let pick_scope = {
            let (draft, entity) = (draft.clone(), entity.clone());
            move |value: SharedString, cx: &mut App| {
                draft.update(cx, |d, _| {
                    d.scope = match value.as_ref() {
                        "read" => Scope::Read,
                        "full" => Scope::Full,
                        _ => Scope::Control,
                    }
                });
                entity.update(cx, |_, cx| cx.notify());
            }
        };
        let lives: Vec<(SharedString, SharedString)> = vec![
            ("1".into(), "1 天后".into()),
            ("7".into(), "7 天后".into()),
            ("30".into(), "30 天后".into()),
            ("90".into(), "90 天后".into()),
            ("365".into(), "1 年后".into()),
            ("date".into(), "指定日期…".into()),
            ("never".into(), "永不过期".into()),
        ];
        let life_key: SharedString = match life {
            Life::Days(n) => n.to_string().into(),
            Life::Date => "date".into(),
            Life::Never => "never".into(),
        };
        let pick_life = {
            let (draft, entity) = (draft.clone(), entity.clone());
            move |value: SharedString, cx: &mut App| {
                draft.update(cx, |d, _| {
                    d.life = match value.as_ref() {
                        "date" => Life::Date,
                        "never" => Life::Never,
                        days => Life::Days(days.parse().unwrap_or(30)),
                    }
                });
                entity.update(cx, |_, cx| cx.notify());
            }
        };
        let every = {
            let (draft, entity) = (draft.clone(), entity.clone());
            Checkbox::new("api-token-all-workspaces")
                .label("全部工作区")
                .checked(chosen.is_none())
                .on_click(move |on: &bool, _, cx| {
                    let on = *on;
                    draft.update(cx, |d, _| {
                        d.workspaces = if on { None } else { Some(Vec::new()) }
                    });
                    entity.update(cx, |_, cx| cx.notify());
                })
        };
        let boxes = spaces.iter().map(|(id, title)| {
            let (draft, entity, id) = (draft.clone(), entity.clone(), id.clone());
            let checked = chosen.as_ref().is_some_and(|c| c.contains(&id));
            Checkbox::new(ElementId::Name(format!("api-token-workspace-{id}").into()))
                .label(title.clone())
                .checked(checked)
                .on_click(move |on: &bool, _, cx| {
                    let on = *on;
                    draft.update(cx, |d, _| {
                        let list = d.workspaces.get_or_insert_with(Vec::new);
                        list.retain(|w| *w != id);
                        if on {
                            list.push(id.clone());
                        }
                    });
                    entity.update(cx, |_, cx| cx.notify());
                })
        });
        let label = |text: &'static str| {
            div()
                .mt(px(4.0))
                .text_size(px(12.0))
                .text_color(ui.title_dim)
                .child(text)
        };
        let make = {
            let (entity, name, date, draft) =
                (entity.clone(), name.clone(), date.clone(), draft.clone());
            move |window: &mut Window, cx: &mut App| -> bool {
                let (name, date) = (
                    name.read(cx).value().to_string(),
                    date.read(cx).value().to_string(),
                );
                let d = draft.read(cx);
                let expires = match d.life {
                    Life::Never => Ok(None),
                    Life::Days(n) => Ok(Some(now() + n * 86_400)),
                    Life::Date => end_of(&date)
                        .map(Some)
                        .ok_or("请按 YYYY-MM-DD 格式填写日期。"),
                };
                let (scope, workspaces) = (d.scope, d.workspaces.clone());
                let made = expires.map_err(String::from).and_then(|expires| {
                    entity.update(cx, |ws, cx| {
                        ws.mint_token(&name, scope, expires, workspaces, cx)
                    })
                });
                match made {
                    Ok(()) => {
                        let e = entity.clone();
                        window.defer(cx, move |window, cx| {
                            e.update(cx, |ws, cx| shown_dialog(ws, window, cx))
                        });
                        true
                    }
                    Err(problem) => {
                        show_notification(
                            window,
                            cx,
                            gpui_kit::component::notification::Notification::warning(problem),
                        );
                        false
                    }
                }
            }
        };
        alert
            .confirm()
            .title("新建令牌")
            .w(px(480.0))
            .button_props(DialogButtonProps::default().ok_text("创建令牌"))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(label("名称"))
                    .child(Input::new(&name))
                    .child(label("权限"))
                    .child(menu_button(
                        "menu-api-token-scope",
                        vec![
                            ("read".into(), "只读：查看所有内容，包括终端文本".into()),
                            (
                                "control".into(),
                                "控制：还可操作界面、响应请求、启动智能体、运行自动化".into(),
                            ),
                            (
                                "full".into(),
                                "完全权限：还可向终端输入文本和发送按键".into(),
                            ),
                        ],
                        scope.word().to_lowercase().into(),
                        false,
                        pick_scope,
                    ))
                    .when(scope == Scope::Full, |el| {
                        el.child(
                            div()
                                .id("api-full-warning")
                                .text_size(px(12.0))
                                .child(FULL_WARNING)
                                .test_support(),
                        )
                    })
                    .child(label("过期时间"))
                    .child(menu_button(
                        "menu-api-token-expires",
                        lives,
                        life_key,
                        false,
                        pick_life,
                    ))
                    .when(life == Life::Date, |el| el.child(Input::new(&date)))
                    .child(label("工作区"))
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap_x(px(14.0))
                            .gap_y(px(4.0))
                            .child(every)
                            .children(boxes),
                    ),
            )
            .on_ok(move |_, window, cx| make(window, cx))
    });
    first.update(cx, |input, cx| input.focus(window, cx));
}

/// The token just made, once, with Copy: its text leaves memory when the dialog closes.
fn shown_dialog(ws: &Workspace, window: &mut Window, cx: &mut Context<Workspace>) {
    let Some(text) = ws.api.shown.clone() else {
        return;
    };
    let ui = ws.ui;
    let entity = cx.entity();
    window.open_alert_dialog(cx, move |alert, _, _| {
        let done = entity.clone();
        alert
            .confirm()
            .title("你的令牌")
            .w(px(520.0))
            .show_cancel(false)
            .button_props(DialogButtonProps::default().ok_text("完成"))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .id("api-token-text")
                                    .flex_1()
                                    .min_w(px(0.0))
                                    .text_size(px(12.0))
                                    .overflow_hidden()
                                    .child(text.clone())
                                    .test_support(),
                            )
                            .child(Clipboard::new("api-copy-token").value(text.clone())),
                    )
                    .child(
                        div()
                            .text_size(px(12.0))
                            .text_color(ui.title_dim)
                            .child(SHOWN_ONCE),
                    ),
            )
            .on_ok(|_, _, _| true)
            .on_close(move |_, _, cx| done.update(cx, |ws, _| ws.token_seen()))
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spans_use_the_largest_unit() {
        for (secs, want) in [
            (5, "5 秒"),
            (59, "59 秒"),
            (60, "1 分钟"),
            (3 * 60 + 30, "3 分钟"),
            (7200, "2 小时"),
            (86_400, "1 天"),
            (29 * 86_400, "29 天"),
        ] {
            assert_eq!(span(secs), want, "{secs}");
        }
    }

    #[test]
    fn a_token_says_when_it_ends_and_when_it_was_used() {
        assert_eq!(expiry_words(None, 100), "永不过期");
        assert_eq!(expiry_words(Some(100 + 29 * 86_400), 100), "29 天后过期");
        assert_eq!(expiry_words(Some(100), 100 + 2 * 86_400), "已过期 2 天");
        assert_eq!(used_words(None, 5), "从未使用");
        let used = Use {
            at: 1000,
            addr: "203.0.113.7".into(),
        };
        assert_eq!(
            used_words(Some(&used), 1000 + 180),
            "3 分钟前由 203.0.113.7 使用"
        );
    }

    #[test]
    fn a_shares_line_names_its_workspace_or_says_it_is_gone() {
        use templum_api::store::{Share, Store};
        let mut store = Store::default();
        let share = Share {
            workspace: "w3".into(),
            way: Way::Public,
            address: "https://t.example.com".into(),
        };
        store
            .mint_share(share, "Another computer", Scope::Full, None, 0)
            .unwrap();
        store.mint("phone", Scope::Read, None, None, 0).unwrap();
        let names = HashMap::from([("w3".to_string(), "API".to_string())]);
        assert_eq!(
            share_line(&store.tokens[0], &names).as_deref(),
            Some("共享自 API")
        );
        assert_eq!(
            share_line(&store.tokens[0], &HashMap::new()).as_deref(),
            Some("共享自已删除的工作区")
        );
        assert_eq!(share_line(&store.tokens[1], &names), None);
        // The workspace it was made for is gone and its id is another workspace's now.
        store.tokens[0].workspaces = Some(vec![]);
        assert_eq!(
            share_line(&store.tokens[0], &names).as_deref(),
            Some("共享自已删除的工作区")
        );
    }

    #[test]
    fn new_certificate_counts_the_direct_mirrors() {
        assert_eq!(renew_words(0), "已固定旧证书的客户端将无法继续连接。");
        assert_eq!(
            renew_words(1),
            "已固定旧证书的客户端将无法继续连接，其中包括 1 个直接连接的镜像：请重新为其共享。"
        );
        assert_eq!(
            renew_words(2),
            "已固定旧证书的客户端将无法继续连接，其中包括 2 个直接连接的镜像：请重新为其共享。"
        );
    }

    #[test]
    fn a_date_ends_at_the_end_of_that_day() {
        let end = end_of("2030-01-15").unwrap();
        let next = end_of("2030-01-16").unwrap();
        assert_eq!(
            next - end,
            86_400,
            "a day apart (no change of clock that week)"
        );
        let local = chrono::DateTime::from_timestamp(end as i64, 0)
            .unwrap()
            .with_timezone(&Local);
        assert_eq!(
            local.format("%Y-%m-%d %H:%M:%S").to_string(),
            "2030-01-15 23:59:59"
        );
        for bad in ["", "tomorrow", "2030-13-01", "15/01/2030"] {
            assert_eq!(end_of(bad), None, "{bad}");
        }
    }
}
