//! Adds and removes the `commit-msg` hook that roasts new commits.

use std::fs;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use crate::git;

pub fn install() -> Result<PathBuf, String> {
    let folder = git::hooks_folder()?;
    let path = folder.join("commit-msg");
    let program =
        std::env::current_exe().map_err(|error| format!("could not find this program: {error}"))?;
    let program = program
        .to_str()
        .ok_or("the path of this program is not valid Unicode")?;

    fs::create_dir_all(&folder)
        .map_err(|error| format!("could not create {}: {error}", folder.display()))?;

    // An older hook of ours is replaced, because the program may have moved.
    if read(&path)?.is_some_and(|content| is_ours(&content)) {
        remove(&path)?;
    }

    // This fails if there is a file, so another hook is never overwritten.
    let mut file = match fs::File::create_new(&path) {
        Ok(file) => file,
        Err(error) if error.kind() == ErrorKind::AlreadyExists => {
            return Err(format!(
                "this repository already has a commit-msg hook. To use both, add this line to {}: commit-roast hook \"$1\"",
                path.display(),
            ));
        }
        Err(error) => return Err(format!("could not create {}: {error}", path.display())),
    };
    file.write_all(script(program).as_bytes())
        .and_then(|()| make_executable(&file))
        .map_err(|error| format!("could not write {}: {error}", path.display()))?;
    Ok(path)
}

pub fn uninstall() -> Result<PathBuf, String> {
    let path = git::hooks_folder()?.join("commit-msg");
    match read(&path)? {
        None => Err("the hook is not installed in this repository".to_string()),
        Some(content) if is_ours(&content) => remove(&path).map(|()| path),
        Some(_) => Err(format!(
            "commit-roast did not write {}, or it was edited, so it was left alone",
            path.display(),
        )),
    }
}

/// The hook always succeeds, so it can never block a commit.
fn script(program: &str) -> String {
    // Git for Windows runs hooks in a Unix shell, which expects forward slashes.
    let program = if cfg!(windows) {
        program.replace('\\', "/")
    } else {
        program.to_string()
    };
    let program = program.replace('\'', r"'\''");
    format!(
        "#!/bin/sh\n\
         # Installed by commit-roast. Remove it with: commit-roast uninstall\n\
         program='{program}'\n\
         [ -x \"$program\" ] || program=$(command -v commit-roast) || exit 0\n\
         \"$program\" hook \"$1\"\n\
         exit 0\n"
    )
}

/// Only the path of the program may differ from what we write.
fn is_ours(content: &str) -> bool {
    let without_program = |text: &str| -> Vec<String> {
        text.lines()
            .filter(|line| !line.starts_with("program="))
            .map(str::to_string)
            .collect()
    };
    without_program(content) == without_program(&script(""))
}

/// Returns the content of a file, or `None` if it does not exist.
fn read(path: &Path) -> Result<Option<String>, String> {
    match fs::read(path) {
        Ok(bytes) => Ok(Some(String::from_utf8_lossy(&bytes).into_owned())),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(format!("could not read {}: {error}", path.display())),
    }
}

fn remove(path: &Path) -> Result<(), String> {
    fs::remove_file(path).map_err(|error| format!("could not remove {}: {error}", path.display()))
}

#[cfg(unix)]
fn make_executable(file: &fs::File) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    file.set_permissions(fs::Permissions::from_mode(0o755))
}

/// Git for Windows does not need an executable flag.
#[cfg(not(unix))]
fn make_executable(_file: &fs::File) -> std::io::Result<()> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quotes_the_program_path() {
        assert!(script("/it's here/roast").contains(r"program='/it'\''s here/roast'"));
    }

    #[test]
    fn recognises_only_its_own_hook() {
        assert!(is_ours(&script("/old/path/commit-roast")));
        assert!(!is_ours(&(script("") + "npm test\n")));
        assert!(!is_ours(""));
    }
}
