//! News from a terminal nobody is looking at: a long command ended, or it asked for attention (a
//! bell, or a notification from an agent). Shown as a dot on its block and its workspace, and as a
//! notification.

use std::time::Duration;

use gpui_kit::component::notification::NotificationType;
use templum_terminal::{Outcome, Status};

/// Commands that end sooner aren't news: the user just ran them.
pub(crate) const LONG: Duration = Duration::from_secs(5);

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Alert {
    /// A command that ran at least [`LONG`] ended.
    Finished(Outcome),
    /// A bell (no text), or a notification.
    Attention(Option<String>),
}

/// What changed in `status` since the counts in `heard` (finished, attention).
pub(crate) fn news(status: &Status, (finished, attention): (u64, u64)) -> Option<Alert> {
    if status.attention > attention {
        return Some(Alert::Attention(status.message.clone()));
    }
    match status.last {
        Some(outcome) if status.finished > finished && outcome.took >= LONG => {
            Some(Alert::Finished(outcome))
        }
        _ => None,
    }
}

impl Alert {
    pub(crate) fn failed(&self) -> bool {
        matches!(self, Alert::Finished(o) if failed(o))
    }

    pub(crate) fn text(&self) -> String {
        match self {
            Alert::Finished(o) => finished(o),
            Alert::Attention(Some(message)) => message.clone(),
            Alert::Attention(None) => "需要你的注意".to_string(),
        }
    }

    pub(crate) fn kind(&self) -> NotificationType {
        match self {
            Alert::Attention(_) => NotificationType::Warning,
            Alert::Finished(o) if failed(o) => NotificationType::Error,
            Alert::Finished(_) => NotificationType::Success,
        }
    }
}

fn failed(o: &Outcome) -> bool {
    o.code.is_some_and(|c| c != 0)
}

/// "Finished after 12 s", "Failed (exit 2) after 3 min".
pub(crate) fn finished(o: &Outcome) -> String {
    match o.code {
        Some(code) if code != 0 => format!("已失败（退出码 {code}），耗时 {}", took(o.took)),
        _ => format!("已完成，耗时 {}", took(o.took)),
    }
}

/// "12 s", "3 min", "1 h 5 min".
/// Why closing a terminal would lose work, or None: the agent running in it (by its title), or
/// the command running (with shell integration).
pub(crate) fn busy(status: &Status, agent: Option<&str>) -> Option<String> {
    match (agent, status.running) {
        (Some(agent), _) => Some(format!("{agent} 正在其中运行。")),
        (None, Some(since)) => Some(format!(
            "有一条命令已在其中运行了 {}。",
            took(since.elapsed())
        )),
        (None, None) => None,
    }
}

pub(crate) fn took(d: Duration) -> String {
    let s = d.as_secs();
    match s {
        0..60 => format!("{s} 秒"),
        60..3600 => format!("{} 分钟", s / 60),
        _ if s % 3600 / 60 == 0 => format!("{} 小时", s / 3600),
        _ => format!("{} 小时 {} 分钟", s / 3600, s % 3600 / 60),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn busy_says_why() {
        let idle = Status::default();
        assert_eq!(busy(&idle, None), None);
        assert_eq!(
            busy(&idle, Some("Claude Code")).as_deref(),
            Some("Claude Code 正在其中运行。")
        );
        let running = Status {
            running: Some(std::time::Instant::now()),
            ..Status::default()
        };
        assert_eq!(
            busy(&running, None).as_deref(),
            Some("有一条命令已在其中运行了 0 秒。")
        );
    }

    fn ended(code: Option<i32>, secs: u64, finished: u64) -> Status {
        Status {
            finished,
            last: Some(Outcome {
                code,
                took: Duration::from_secs(secs),
            }),
            ..Status::default()
        }
    }

    #[test]
    fn a_long_command_ending_is_news_once() {
        let status = ended(Some(0), 7, 1);
        assert_eq!(
            news(&status, (0, 0)),
            Some(Alert::Finished(status.last.unwrap()))
        );
        assert_eq!(news(&status, (1, 0)), None, "already heard");
        assert_eq!(news(&ended(Some(0), 1, 1), (0, 0)), None, "too short");
    }

    #[test]
    fn a_call_for_attention_is_news_even_after_a_command() {
        let status = Status {
            attention: 2,
            message: Some("Claude needs your permission".into()),
            ..ended(Some(1), 60, 3)
        };
        assert_eq!(
            news(&status, (3, 1)),
            Some(Alert::Attention(Some(
                "Claude needs your permission".into()
            )))
        );
    }

    #[test]
    fn texts() {
        let o = |code, secs| Outcome {
            code,
            took: Duration::from_secs(secs),
        };
        assert_eq!(Alert::Finished(o(Some(0), 12)).text(), "已完成，耗时 12 秒");
        assert_eq!(Alert::Finished(o(None, 125)).text(), "已完成，耗时 2 分钟");
        assert_eq!(
            Alert::Finished(o(Some(2), 3700)).text(),
            "已失败（退出码 2），耗时 1 小时 1 分钟"
        );
        assert_eq!(Alert::Attention(None).text(), "需要你的注意");
        assert_eq!(took(Duration::from_secs(7200)), "2 小时");
        assert!(Alert::Finished(o(Some(2), 9)).failed());
        assert!(!Alert::Finished(o(None, 9)).failed());
    }
}
