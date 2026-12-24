//! Finds staged files that belong to separate tasks.
//!
//! A wrong split can leave a commit that does not build, so files stay together
//! unless their paths and changed lines show no connection.

use crate::details::generate;
use crate::files::{
    Change, GENERIC_FOLDERS, GENERIC_STEMS, common_type, file_name, folders, is_lock_file,
    main_changes, type_of,
};
use crate::hints::Hints;

/// More areas than this is one change everywhere, such as a new name.
const MAX_AREAS: usize = 4;

/// Short names, such as "app", are found in too many lines to prove anything.
const MIN_STEM_CHARS: usize = 4;

/// Folders named after a kind of code. One task often touches several of them.
const LAYER_FOLDERS: &[&str] = &[
    "api",
    "assets",
    "common",
    "components",
    "config",
    "controllers",
    "core",
    "handlers",
    "helpers",
    "hooks",
    "interfaces",
    "layouts",
    "middleware",
    "migrations",
    "models",
    "pages",
    "public",
    "repositories",
    "routers",
    "routes",
    "schemas",
    "screens",
    "scripts",
    "services",
    "shared",
    "static",
    "store",
    "stores",
    "styles",
    "templates",
    "types",
    "utils",
    "views",
];

/// One of the commits that the staged files could be split into.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Part {
    pub message: String,
    pub files: Vec<String>,
    /// The files, and where moved files were before. Git needs both.
    pub paths: Vec<String>,
}

/// Splits the files into commits, or returns nothing if one commit is fine.
pub fn split(changes: &[Change], hints: &Hints) -> Vec<Part> {
    let groups = group(changes);
    if groups.len() < 2 {
        return Vec::new();
    }
    let groups: Vec<Vec<Change>> = groups
        .into_iter()
        .map(|group| group.into_iter().cloned().collect())
        .collect();

    // The user thinks of the code when they say why, not of its docs.
    let is_code = |group: &Vec<Change>| common_type(&main_changes(group)).is_none();
    let has_code = groups.iter().any(is_code);
    let parts: Option<Vec<Part>> = groups
        .iter()
        .map(|group| {
            if is_code(group) || !has_code {
                part(group, hints)
            } else {
                part(group, &Hints::default())
            }
        })
        .collect();
    parts.unwrap_or_default()
}

fn part(changes: &[Change], hints: &Hints) -> Option<Part> {
    let files: Vec<String> = changes.iter().map(|change| change.path.clone()).collect();
    let old_paths = changes.iter().filter_map(|change| change.old_path.clone());
    Some(Part {
        message: generate(changes, hints)?,
        paths: files.iter().cloned().chain(old_paths).collect(),
        files,
    })
}

/// Groups the files, in an order where each commit can build on the last one.
fn group(changes: &[Change]) -> Vec<Vec<&Change>> {
    let mut code = Vec::new();
    let mut setup = Vec::new();
    let mut tests = Vec::new();
    let mut docs = Vec::new();
    let mut ci = Vec::new();
    for change in changes {
        match type_of(&change.path) {
            Some("ci") => ci.push(change),
            Some("docs") => docs.push(change),
            Some("test") => tests.push(change),
            Some(_) => setup.push(change),
            // Settings such as .gitignore.
            None if file_name(&change.path).starts_with('.') => setup.push(change),
            None => code.push(change),
        }
    }

    let mut areas = group_code(code);
    let mut other_tests = Vec::new();
    for test in tests {
        match owner(test, &areas) {
            Some(index) => areas[index].push(test),
            None => other_tests.push(test),
        }
    }
    let mut other_docs = Vec::new();
    for doc in docs {
        let folder = doc.path.strip_suffix(file_name(&doc.path)).unwrap_or("");
        let is_below = |change: &&Change| change.path.starts_with(folder);
        let described = areas.iter().position(|area| area.iter().any(is_below));
        match described.filter(|_| area_of(doc).is_some()) {
            Some(index) => areas[index].push(doc),
            None => other_docs.push(doc),
        }
    }
    if let [only] = areas.as_mut_slice() {
        only.append(&mut setup);
    }

    let mut groups = vec![setup];
    groups.extend(areas);
    groups.extend([other_tests, other_docs, ci]);
    groups.retain(|group| !group.is_empty());
    groups
}

/// Finds the code that a test belongs to.
fn owner(test: &Change, areas: &[Vec<&Change>]) -> Option<usize> {
    if areas.len() == 1 {
        return Some(0);
    }
    areas
        .iter()
        .position(|area| area.iter().any(|change| are_connected(test, change)))
}

/// Groups code by area, such as `auth` for `src/auth/login.ts`.
fn group_code(code: Vec<&Change>) -> Vec<Vec<&Change>> {
    // A file without an area could belong to any of them.
    if code.iter().any(|change| area_of(change).is_none()) {
        return vec![code];
    }

    let mut groups: Vec<Vec<&Change>> = Vec::new();
    for &change in &code {
        let (connected, mut rest): (Vec<_>, Vec<_>) = groups
            .into_iter()
            .partition(|group| group.iter().any(|other| are_connected(change, other)));
        let mut joined = connected.concat();
        joined.push(change);
        rest.push(joined);
        groups = rest;
    }
    if groups.len() > MAX_AREAS {
        return vec![code];
    }

    // Joining changes the order, so this goes back to the order of the files.
    let position = |change: &Change| code.iter().position(|other| other.path == change.path);
    for group in &mut groups {
        group.sort_by_key(|change| position(change));
    }
    groups.sort_by_key(|group| position(group[0]));
    groups
}

fn are_connected(a: &Change, b: &Change) -> bool {
    let is_same_area = area_of(a).is_some() && area_of(a) == area_of(b);
    is_same_area || stem(a) == stem(b) || mentions(a, stem(b)) || mentions(b, stem(a))
}

/// Returns the first folder that is named after a part of the product.
fn area_of(change: &Change) -> Option<&str> {
    folders(&change.path)
        .into_iter()
        .find(|folder| !GENERIC_FOLDERS.contains(folder) && !LAYER_FOLDERS.contains(folder))
}

/// Returns `login` for `login.ts`, `login.test.ts` and `test_login.py`.
fn stem(change: &Change) -> &str {
    let name = file_name(&change.path);
    let stem = name.split('.').next().unwrap_or(name);
    let stem = stem.strip_prefix("test_").unwrap_or(stem);
    let stem = stem.strip_suffix("_test").unwrap_or(stem);
    // "index" and "mod" stand for their folder.
    match folders(&change.path).last() {
        Some(folder) if GENERIC_STEMS.contains(&stem) => folder,
        _ => stem,
    }
}

/// True if a changed line has the name, for example in an import.
fn mentions(change: &Change, name: &str) -> bool {
    name.chars().count() >= MIN_STEM_CHARS
        && !is_lock_file(&change.path)
        && change
            .patch
            .lines()
            .filter(|line| line.starts_with(['+', '-']))
            .flat_map(|line| line.split(|c: char| !(c.is_alphanumeric() || c == '_' || c == '-')))
            .any(|word| word == name)
}
