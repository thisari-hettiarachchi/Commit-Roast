use std::path::PathBuf;
use std::process::Command;

use commit_roast::{Change, ChangeKind};

pub struct Commit {
    pub message: String,
    pub changes: Vec<Change>,
}

/// Returns the staged files.
pub fn staged_changes() -> Result<Vec<Change>, String> {
    require_repository()?;
    changes(&["diff", "--cached"])
}

/// Returns the current branch, or nothing if there is none.
pub fn current_branch() -> String {
    run(&["symbolic-ref", "--quiet", "--short", "HEAD"])
        .map(|name| name.trim_end().to_string())
        .unwrap_or_default()
}

/// Returns the latest commit that is not a merge.
pub fn last_commit() -> Result<Commit, String> {
    require_repository()?;
    let log = [
        "log",
        "-1",
        "--no-merges",
        "--no-show-signature",
        "--format=%H%n%B",
    ];
    // Git also fails here if the branch has no commits.
    let output = run(&log).unwrap_or_default();
    let (hash, message) = output
        .split_once('\n')
        .ok_or("this branch has no commits to roast yet")?;

    let changes = changes(&["diff-tree", "-r", "--root", "--no-commit-id", hash])?;
    Ok(Commit {
        message: message.to_string(),
        changes,
    })
}

/// Runs a Git diff command and returns the files with their changed lines.
fn changes(command: &[&str]) -> Result<Vec<Change>, String> {
    let names = ["--find-renames", "--name-status", "-z"];
    let mut changes = parse_name_status(&run(&[command, &names].concat())?);

    let patch = [
        "--find-renames",
        "--patch",
        "--unified=0",
        "--no-color",
        "--no-ext-diff",
        "--no-textconv",
    ];
    let output = run(&[command, &patch].concat())?;
    add_patches(&mut changes, &output);
    Ok(changes)
}

/// Gives each file its part of the output. Git lists files in the same order.
fn add_patches(changes: &mut [Change], output: &str) {
    let start = "diff --git ";
    let mut patches: Vec<String> = Vec::new();
    let mut in_header = true;
    for line in output.lines() {
        if line.starts_with(start) {
            patches.push(String::new());
            in_header = true;
        } else {
            in_header &= !line.starts_with("@@");
            if in_header {
                continue;
            }
            if let Some(patch) = patches.last_mut() {
                patch.push_str(line);
                patch.push('\n');
            }
        }
    }

    // A file that became a link has two parts. Names alone are good enough then.
    if patches.len() == changes.len() {
        for (change, patch) in changes.iter_mut().zip(patches) {
            change.patch = patch;
        }
    }
}

/// Returns the folder where Git looks for this repository's hooks.
///
/// Fails if `core.hooksPath` is set, because that folder can be shared with
/// other repositories or managed by another tool.
pub fn hooks_folder() -> Result<PathBuf, String> {
    require_repository()?;
    if let Ok(custom) = run(&["config", "--get", "core.hooksPath"]) {
        return Err(format!(
            "core.hooksPath is set to {}. Call commit-roast hook \"$1\" from the commit-msg hook there instead",
            custom.trim_end(),
        ));
    }
    let folder = run(&["rev-parse", "--git-path", "hooks"])?;
    Ok(PathBuf::from(folder.trim_end_matches(['\r', '\n'])))
}

fn require_repository() -> Result<(), String> {
    match run(&["rev-parse", "--git-dir"]) {
        Ok(_) => Ok(()),
        Err(error) if error.contains("not a git repository") => {
            Err("this folder is not inside a Git repository".to_string())
        }
        Err(error) => Err(error),
    }
}

/// Runs Git and returns its output, or its error text if it fails.
fn run(args: &[&str]) -> Result<String, String> {
    let output = Command::new("git")
        .args(args)
        // Keeps error texts in English so they can be recognised.
        .env("LC_ALL", "C")
        .output()
        .map_err(|error| format!("could not run git: {error}"))?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).trim().to_string())
    }
}

/// Parses `status NUL path NUL`, where renames and copies have two paths.
fn parse_name_status(output: &str) -> Vec<Change> {
    let mut fields = output.split_terminator('\0');
    let mut changes = Vec::new();

    while let (Some(status), Some(path)) = (fields.next(), fields.next()) {
        let (kind, new_path) = match status.as_bytes().first() {
            Some(b'A') => (ChangeKind::Added, Some(path)),
            Some(b'D') => (ChangeKind::Deleted, Some(path)),
            Some(b'R') => (ChangeKind::Renamed, fields.next()),
            Some(b'C') => (ChangeKind::Added, fields.next()),
            _ => (ChangeKind::Modified, Some(path)),
        };
        changes.extend(new_path.map(|new_path| Change {
            old_path: (kind == ChangeKind::Renamed).then(|| path.to_string()),
            ..Change::new(kind, new_path)
        }));
    }
    changes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_every_kind_of_change() {
        let output = "A\0new.rs\0M\0my file.rs\0R100\0old.rs\0renamed.rs\0C75\0a.rs\0copy.rs\0D\0gone.rs\0T\0link\0";
        let found: Vec<_> = parse_name_status(output)
            .into_iter()
            .map(|change| (change.kind, change.path))
            .collect();

        let expected = [
            (ChangeKind::Added, "new.rs"),
            (ChangeKind::Modified, "my file.rs"),
            (ChangeKind::Renamed, "renamed.rs"),
            (ChangeKind::Added, "copy.rs"),
            (ChangeKind::Deleted, "gone.rs"),
            (ChangeKind::Modified, "link"),
        ]
        .map(|(kind, path)| (kind, path.to_string()));
        assert_eq!(found, expected);
    }

    #[test]
    fn gives_each_file_its_changed_lines() {
        let mut changes = [
            Change::new(ChangeKind::Modified, "a.rs"),
            Change::new(ChangeKind::Renamed, "b.rs"),
        ];
        let output = "diff --git a/a.rs b/a.rs\n--- a/a.rs\n+++ b/a.rs\n@@ -1 +1 @@ fn x\n-old\n+new\n--- sql comment\ndiff --git a/c.rs b/b.rs\nsimilarity index 100%\n";

        add_patches(&mut changes, output);
        assert_eq!(
            changes[0].patch,
            "@@ -1 +1 @@ fn x\n-old\n+new\n--- sql comment\n"
        );
        assert_eq!(changes[1].patch, "");

        changes[0].patch.clear();
        add_patches(&mut changes[..1], output);
        assert_eq!(changes[0].patch, "");
    }

    #[test]
    fn parses_an_empty_diff() {
        assert_eq!(parse_name_status(""), []);
    }
}
