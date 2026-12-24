use std::process::Command;

use commit_roast::{Change, ChangeKind};

/// Returns the staged files, or nothing if Git or a repository is missing.
pub fn staged_changes() -> Vec<Change> {
    let output = Command::new("git")
        .args(["diff", "--cached", "--name-status", "-z", "--find-renames"])
        .output();
    match output {
        Ok(output) if output.status.success() => {
            parse_name_status(&String::from_utf8_lossy(&output.stdout))
        }
        _ => Vec::new(),
    }
}

/// Parses `status NUL path NUL`, where renames and copies have two paths.
fn parse_name_status(output: &str) -> Vec<Change> {
    let mut fields = output.split_terminator('\0');
    let mut changes = Vec::new();

    while let (Some(status), Some(path)) = (fields.next(), fields.next()) {
        let (kind, path) = match status.as_bytes().first() {
            Some(b'A') => (ChangeKind::Added, Some(path)),
            Some(b'D') => (ChangeKind::Deleted, Some(path)),
            Some(b'R') => (ChangeKind::Renamed, fields.next()),
            Some(b'C') => (ChangeKind::Added, fields.next()),
            _ => (ChangeKind::Modified, Some(path)),
        };
        changes.extend(path.map(|path| Change {
            kind,
            path: path.to_string(),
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
    fn parses_an_empty_diff() {
        assert_eq!(parse_name_status(""), []);
    }
}
