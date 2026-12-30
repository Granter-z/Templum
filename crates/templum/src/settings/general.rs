//! Settings ▸ General: starting Templum when the person logs in to the computer. The row reads
//! the system's own entry, so it follows a change made with the system's tools; the welcome has
//! the same row, which applies its choice when it closes (docs/specs/settings.md, Start at login).

use gpui_kit::component::Disableable as _;
use gpui_kit::component::switch::Switch;
use gpui_kit::{Context, Entity, Window};

use super::row::Row;
use crate::workspace::Workspace;

/// Linux: the entry is an XDG autostart file, which only some sessions run.
#[cfg(target_os = "linux")]
const XDG_NOTE: &str = "。未使用 uwsm 或 dex 的 Hyprland、sway 和 niri 不会执行这些文件，请在它们\
                        的配置文件中自行启动 Templum";
#[cfg(not(target_os = "linux"))]
const XDG_NOTE: &str = "";

/// What a click on the toggle does.
pub(super) type Choose = fn(&mut Workspace, bool, &mut Window, &mut Context<Workspace>);

pub(super) fn rows(ws: &Workspace, entity: &Entity<Workspace>) -> Vec<Row> {
    vec![autostart_row(
        ws,
        entity,
        ws.autostart.on(),
        |ws, on, window, cx| ws.set_autostart(on, window, cx),
    )]
}

/// "Start Templum when you log in", showing `on`; `choose` runs on a click. Without an entry (no
/// home folder, or no way to tell which executable is running) it only says so.
pub(super) fn autostart_row(
    ws: &Workspace,
    entity: &Entity<Workspace>,
    on: bool,
    choose: Choose,
) -> Row {
    let row = Row::new("general.autostart", "登录时启动 Templum");
    if ws.autostart.entry.is_none() {
        return row.description("Templum 无法将自身添加到此系统的开机启动项");
    }
    let e = entity.clone();
    row.description(ws.autostart.error.clone().unwrap_or_else(|| {
        format!(
            "登录此电脑时自动打开 Templum。使用系统自带的启动项：在系统启动应用中关闭它，此处也\
             会同步{XDG_NOTE}"
        )
    }))
    .control(
        Switch::new("autostart-switch")
            .checked(on)
            // A change is being written: its answer comes before another.
            .disabled(ws.autostart.changing)
            .on_click(move |on: &bool, window, cx| {
                let on = *on;
                e.update(cx, |ws, cx| choose(ws, on, window, cx))
            }),
    )
}
