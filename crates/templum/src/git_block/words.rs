//! The Git block's words for people: each Git word's one-sentence tooltip, and the sentences
//! that say where a branch stands. See docs/specs/git.md, Words.

use templum_git::{Operation, Status};

/// The tooltip of a Git word, as the spec's Words table gives it ("" for a word it hasn't).
pub(crate) fn tip(word: &str) -> &'static str {
    match word {
        "Stage" => "选择此更改以纳入下次提交。",
        "Unstage" => "将此更改移出下次提交；文件中的修改会保留。",
        "Discard" => "放弃此更改并恢复到上次提交的版本。你可以从“最近已丢弃”中恢复它。",
        "Commit" => "将已暂存的更改保存为项目的一个版本，并附上说明这些更改作用的提交信息。",
        "Amend" => "用当前更改和信息替换上一次提交，而不是创建新的提交。",
        "Push" => "将你的提交发送到远程服务器，以便他人获取。",
        "Pull" => "将远程服务器上的新提交拉取到当前分支。",
        "Fetch" => "查看远程服务器上的最新变化，但不修改本地文件。",
        "Sync" => "先拉取再推送，使本地分支与远程服务器保持一致。",
        "Stash" => "将未提交的更改暂时收起，以便日后恢复。",
        "Rebase" => "将你的提交重新应用到其他提交之上，如同基于它们之后开始开发。",
        "Merge" => "将另一个分支的提交合并到当前分支。",
        _ => "",
    }
}

/// An icon button's tooltip: the word, then its sentence ("Stage: Choose this change…").
pub(crate) fn named(word: &str) -> String {
    let label = match word {
        "Stage" => "暂存",
        "Unstage" => "取消暂存",
        "Discard" => "丢弃",
        "Commit" => "提交",
        "Amend" => "修补提交",
        "Push" => "推送",
        "Pull" => "拉取",
        "Fetch" => "获取",
        "Sync" => "同步",
        "Stash" => "贮藏",
        "Rebase" => "变基",
        "Merge" => "合并",
        other => other,
    };
    format!("{label}：{}", tip(word))
}

/// "1 commit", "3 commits".
pub(crate) fn commits(n: u32) -> String {
    format!("{n} 个提交")
}

/// What deleting a branch git calls not merged loses: its commits on no other branch (None:
/// the count couldn't be read).
pub(crate) fn unmerged(count: Option<u32>) -> String {
    match count {
        Some(0) => "其提交也存在于其他分支中，将保留在历史记录里。".to_string(),
        Some(n) => format!("其中有 {} 尚未合并到任何分支，删除后将会丢失。", commits(n)),
        None => "Git 提示此分支尚未合并，其提交可能会丢失。".to_string(),
    }
}

/// "1 changed file", "3 changed files".
pub(crate) fn changed_files(n: usize) -> String {
    format!("{n} 个已更改的文件")
}

/// Where the branch stands with the server, and the tooltip saying it in words. Empty on a
/// detached HEAD and before the first commit.
pub(crate) fn server_state(s: &Status) -> (String, String) {
    if s.branch.is_none() || s.oid.is_none() {
        return (String::new(), String::new());
    }
    if s.upstream.is_none() || s.gone {
        let tip = if s.gone {
            "远程服务器上的对应分支已被删除。点击“发布分支”可重新发送。"
        } else {
            "此分支尚未推送到远程服务器。点击“发布分支”可将其发送。"
        };
        return ("未发布".to_string(), tip.to_string());
    }
    if s.ahead == 0 && s.behind == 0 {
        return (
            "已是最新".to_string(),
            "在上次获取时，你的分支与远程服务器的提交一致。".to_string(),
        );
    }
    let mine = match s.ahead {
        0 => "没有待推送的本地提交".to_string(),
        n => format!("有 {n} 个本地提交尚未推送"),
    };
    let theirs = match s.behind {
        0 => "远程服务器没有新提交".to_string(),
        n => format!("远程服务器有 {n} 个你尚未获取的提交"),
    };
    (
        format!("↑{} ↓{}", s.ahead, s.behind),
        format!("{mine}，{theirs}"),
    )
}

/// "origin/main" → "main": the name a person switches to.
// ponytail: assumes the remote's name has no '/'; read `git remote` if one does.
pub(crate) fn local_name(branch: &str) -> &str {
    branch.split_once('/').map_or(branch, |(_, b)| b)
}

/// The banner's sentence while a merge, rebase, cherry-pick or revert is under way.
pub(crate) fn operation_sentence(op: Operation, conflicts: usize) -> String {
    if conflicts > 0 {
        return format!(
            "Git 无法自动合并这 {conflicts} 个文件中的更改。请在每处冲突中选择要保留的版本。"
        );
    }
    let what = match op {
        Operation::Merge => "正在将另一个分支合并到当前分支。",
        Operation::Rebase => "正在变基：正在将你的提交应用到另一个分支之上。",
        Operation::CherryPick => "正在将某个提交复制到当前分支（cherry-pick）。",
        Operation::Revert => "正在添加撤销另一提交的提交（revert）。",
    };
    format!("{what}点击“继续”以完成，或点击“中止”以取消并返回。")
}

/// What a Sync did: "Up to date", "Got 3 commits", "Sent 2 commits", "Got 3 commits, sent 2".
pub(crate) fn synced(got: u32, sent: u32) -> String {
    match (got, sent) {
        (0, 0) => "已是最新".to_string(),
        (g, 0) => format!("已拉取 {}", commits(g)),
        (0, s) => format!("已推送 {}", commits(s)),
        (g, s) => format!("已拉取 {}，已推送 {}", commits(g), commits(s)),
    }
}

pub(crate) use templum_git::ops::generic_summary;

#[cfg(test)]
mod tests {
    use super::*;
    use templum_git::{Change, Entry};

    fn status(upstream: Option<&str>, ahead: u32, behind: u32, gone: bool) -> Status {
        Status {
            branch: Some("main".into()),
            oid: Some("0d817e9".into()),
            upstream: upstream.map(Into::into),
            ahead,
            behind,
            gone,
            entries: Vec::new(),
        }
    }

    #[test]
    fn every_word_has_its_sentence() {
        for word in [
            "Stage", "Unstage", "Discard", "Commit", "Amend", "Push", "Pull", "Fetch", "Sync",
            "Stash", "Rebase", "Merge",
        ] {
            assert!(tip(word).ends_with('。'), "{word}");
        }
        assert_eq!(
            tip("Sync"),
            "先拉取再推送，使本地分支与远程服务器保持一致。"
        );
        assert_eq!(tip("Nope"), "");
    }

    #[test]
    fn where_a_branch_stands() {
        assert_eq!(
            server_state(&status(Some("origin/main"), 2, 1, false)),
            (
                "↑2 ↓1".to_string(),
                "有 2 个本地提交尚未推送，远程服务器有 1 个你尚未获取的提交".to_string()
            )
        );
        assert_eq!(
            server_state(&status(Some("origin/main"), 0, 0, false)).0,
            "已是最新"
        );
        assert_eq!(server_state(&status(None, 0, 0, false)).0, "未发布");
        assert_eq!(
            server_state(&status(Some("origin/main"), 0, 0, true)).0,
            "未发布",
            "gone: never up to date"
        );
        let mut detached = status(None, 0, 0, false);
        detached.branch = None;
        assert_eq!(server_state(&detached).0, "");
    }

    #[test]
    fn what_an_operation_under_way_says() {
        use templum_git::Operation;
        assert_eq!(
            operation_sentence(Operation::Merge, 2),
            "Git 无法自动合并这 2 个文件中的更改。请在每处冲突中选择要保留的版本。"
        );
        assert_eq!(
            operation_sentence(Operation::Rebase, 1),
            "Git 无法自动合并这 1 个文件中的更改。请在每处冲突中选择要保留的版本。"
        );
        assert!(operation_sentence(Operation::Rebase, 0).starts_with("正在变基"));
        assert!(
            operation_sentence(Operation::Merge, 0)
                .ends_with("点击“继续”以完成，或点击“中止”以取消并返回。")
        );
        assert_eq!(local_name("origin/main"), "main");
        assert_eq!(local_name("main"), "main");
    }

    #[test]
    fn what_deleting_an_unmerged_branch_loses() {
        assert_eq!(
            unmerged(Some(3)),
            "其中有 3 个提交尚未合并到任何分支，删除后将会丢失。"
        );
        assert_eq!(
            unmerged(Some(1)),
            "其中有 1 个提交尚未合并到任何分支，删除后将会丢失。"
        );
        assert!(!unmerged(Some(0)).contains('0'), "{}", unmerged(Some(0)));
        assert!(
            !unmerged(None).contains('0'),
            "the count couldn't be read: {}",
            unmerged(None)
        );
    }

    #[test]
    fn what_sync_did() {
        assert_eq!(synced(0, 0), "已是最新");
        assert_eq!(synced(3, 2), "已拉取 3 个提交，已推送 2 个提交");
        assert_eq!(synced(1, 0), "已拉取 1 个提交");
        assert_eq!(synced(0, 2), "已推送 2 个提交");
        assert_eq!(changed_files(3), "3 个已更改的文件");
    }

    fn entry(path: &str, staged: Option<Change>, unstaged: Option<Change>) -> Entry {
        Entry {
            path: path.into(),
            from: None,
            staged,
            unstaged,
        }
    }

    #[test]
    fn a_single_file_commit_is_named_after_its_file_and_change() {
        let m = Some(Change::Modified);
        assert_eq!(
            generic_summary(&entry("src/lib.rs", m, None), true).as_deref(),
            Some("Update lib.rs")
        );
        assert_eq!(
            generic_summary(&entry("new.txt", Some(Change::Added), None), true).as_deref(),
            Some("Add new.txt")
        );
        assert_eq!(
            generic_summary(&entry("new.txt", None, Some(Change::Untracked)), false).as_deref(),
            Some("Add new.txt")
        );
        assert_eq!(
            generic_summary(&entry("a/gone.txt", Some(Change::Deleted), None), true).as_deref(),
            Some("Delete gone.txt")
        );
        let mut renamed = entry("b/new.rs", Some(Change::Renamed), None);
        renamed.from = Some("a/old.rs".into());
        assert_eq!(
            generic_summary(&renamed, true).as_deref(),
            Some("Rename old.rs to new.rs")
        );
        // Only the folder changed: the name would read "Rename lib.rs to lib.rs".
        let mut moved = entry("core/lib.rs", Some(Change::Renamed), None);
        moved.from = Some("src/lib.rs".into());
        assert_eq!(
            generic_summary(&moved, true).as_deref(),
            Some("Move lib.rs to core/")
        );
        let mut to_root = entry("lib.rs", Some(Change::Renamed), None);
        to_root.from = Some("src/lib.rs".into());
        assert_eq!(
            generic_summary(&to_root, true).as_deref(),
            Some("Move lib.rs to the root")
        );
        // The index's change when the commit takes the index, the tree's when it takes all.
        assert_eq!(generic_summary(&entry("a", m, None), false), None);
        assert_eq!(generic_summary(&entry("a", None, m), true), None);
    }
}
