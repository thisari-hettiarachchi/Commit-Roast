/// A file that is part of the commit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    pub kind: ChangeKind,
    /// The path from the top of the repository, separated by `/`.
    pub path: String,
    /// Where a renamed file was before, if that is known.
    pub old_path: Option<String>,
    /// The changed lines, each starting with `+` or `-`. Git's `@@` lines
    /// stand between the edits. Can be empty.
    pub patch: String,
}

impl Change {
    pub fn new(kind: ChangeKind, path: impl Into<String>) -> Self {
        Self {
            kind,
            path: path.into(),
            old_path: None,
            patch: String::new(),
        }
    }

    /// Counts the lines that were added (`+`) or removed (`-`).
    pub(crate) fn count_lines(&self, side: char) -> usize {
        self.patch
            .lines()
            .filter(|line| line.starts_with(side))
            .count()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChangeKind {
    Added,
    Modified,
    Deleted,
    Renamed,
}

const LOCK_FILES: &[&str] = &[
    "Cargo.lock",
    "Gemfile.lock",
    "composer.lock",
    "go.sum",
    "package-lock.json",
    "pnpm-lock.yaml",
    "poetry.lock",
    "uv.lock",
    "yarn.lock",
];

const BUILD_FILES: &[&str] = &[
    "CMakeLists.txt",
    "Cargo.toml",
    "Dockerfile",
    "Gemfile",
    "Makefile",
    "build.gradle",
    "build.gradle.kts",
    "composer.json",
    "go.mod",
    "package.json",
    "pom.xml",
    "pyproject.toml",
    "requirements.txt",
];

const CI_PATHS: &[&str] = &[
    ".github/workflows/",
    ".buildkite/",
    ".circleci/",
    ".gitlab-ci.yml",
    "Jenkinsfile",
    "azure-pipelines.yml",
];

/// Folders that are too common to be a useful scope.
pub(crate) const GENERIC_FOLDERS: &[&str] = &[
    "__tests__",
    "app",
    "apps",
    "crates",
    "doc",
    "docs",
    "internal",
    "lib",
    "main",
    "packages",
    "pkg",
    "source",
    "spec",
    "src",
    "test",
    "tests",
    "workflows",
];

/// Folders named after a kind of code. One task often touches several of them.
pub(crate) const LAYER_FOLDERS: &[&str] = &[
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

/// Folders that hold every part of the product, so they say nothing about one.
const PART_FOLDERS: &[&str] = &["features", "modules"];

/// Extensions that can be left out without making a file name unclear.
const CODE_EXTENSIONS: &[&str] = &[
    "c", "cpp", "cs", "css", "dart", "go", "h", "hpp", "html", "java", "js", "jsx", "kt", "md",
    "mdx", "php", "py", "rb", "rs", "scss", "sh", "sql", "svelte", "swift", "ts", "tsx", "vue",
];

/// File names that only mean something together with their folder.
pub(crate) const GENERIC_STEMS: &[&str] = &["__init__", "index", "lib", "main", "mod"];

pub(crate) fn file_name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

pub(crate) fn folders(path: &str) -> Vec<&str> {
    let mut parts: Vec<&str> = path.split('/').collect();
    parts.pop();
    parts
}

pub(crate) fn extension(path: &str) -> &str {
    file_name(path)
        .rsplit_once('.')
        .map_or("", |(_, extension)| extension)
}

pub(crate) fn is_test(path: &str) -> bool {
    type_of(path) == Some("test")
}

pub(crate) fn is_lock_file(path: &str) -> bool {
    LOCK_FILES.contains(&file_name(path))
}

/// Returns `login_attempts` for a migration such as `db/0004_login_attempts.sql`.
pub(crate) fn migration_name(path: &str) -> Option<&str> {
    let name = file_name(path).strip_suffix(".sql")?;
    // Prisma puts the name on the folder.
    let name = if name == "migration" {
        *folders(path).last()?
    } else {
        name
    };
    let (number, name) = name.split_once('_')?;
    let is_number = !number.is_empty() && number.chars().all(|c| c.is_ascii_digit());
    (is_number && !name.is_empty()).then_some(name)
}

/// Returns the type that fits a single file, if the path makes it clear.
pub(crate) fn type_of(path: &str) -> Option<&'static str> {
    let name = file_name(path);
    let folders = folders(path);
    let in_folder = |names: &[&str]| folders.iter().any(|folder| names.contains(folder));
    let stem = name.rsplit_once('.').map_or(name, |(stem, _)| stem);

    if CI_PATHS.iter().any(|ci| path.starts_with(ci)) {
        Some("ci")
    } else if [".md", ".mdx", ".rst", ".adoc"]
        .iter()
        .any(|end| name.ends_with(end))
        || name == "LICENSE"
        || in_folder(&["doc", "docs"])
    {
        Some("docs")
    } else if in_folder(&["__tests__", "spec", "test", "tests"])
        || [".test", ".spec", "_test"]
            .iter()
            .any(|end| stem.ends_with(end))
        || stem.starts_with("test_")
        || stem.starts_with("test-")
    {
        Some("test")
    } else if is_lock_file(path) || BUILD_FILES.contains(&name) {
        Some("build")
    } else {
        None
    }
}

/// Returns the type that fits every file, if there is one.
pub(crate) fn common_type(changes: &[&Change]) -> Option<&'static str> {
    let kind = type_of(&changes.first()?.path)?;
    changes
        .iter()
        .all(|change| type_of(&change.path) == Some(kind))
        .then_some(kind)
}

/// Returns the files that say most about the change, with the largest first.
///
/// Tests, docs and settings usually follow from the code, and new code usually
/// matters more than the edits that connect it.
pub(crate) fn main_changes(changes: &[Change]) -> Vec<&Change> {
    fn prefer(changes: Vec<&Change>, wanted: fn(&Change) -> bool) -> Vec<&Change> {
        let found: Vec<_> = changes.iter().copied().filter(|c| wanted(c)).collect();
        if found.is_empty() { changes } else { found }
    }

    let main = changes.iter().collect();
    let main = prefer(main, |change| !is_lock_file(&change.path));
    let main = prefer(main, |change| type_of(&change.path).is_none());
    let main = prefer(main, |change| migration_name(&change.path).is_none());
    let mut main = prefer(main, |change| change.kind == ChangeKind::Added);
    main.sort_by_key(|change| std::cmp::Reverse(change.count_lines('+') + change.count_lines('-')));
    main
}

/// Returns the folder that fits the files, if its name is useful.
pub(crate) fn common_scope(changes: &[&Change]) -> Option<String> {
    shared_folder(changes).or_else(|| usual_folder(changes))
}

/// Returns the folder name that most files have somewhere in their path, such as
/// `payments` for `src/api/payments/route.ts` and `src/features/payments/list.ts`.
fn usual_folder(changes: &[&Change]) -> Option<String> {
    let has_folder = |change: &Change, name: &str| folders(&change.path).contains(&name);
    let candidates = changes.iter().flat_map(|change| folders(&change.path));
    let mut best: Option<(&str, usize)> = None;
    for name in candidates.filter(|name| is_useful_scope(name) && !LAYER_FOLDERS.contains(name)) {
        let count = changes.iter().filter(|c| has_folder(c, name)).count();
        if count > 1 && count * 2 > changes.len() && best.is_none_or(|(_, most)| count > most) {
            best = Some((name, count));
        }
    }
    best.map(|(name, _)| name.to_lowercase())
}

fn is_useful_scope(name: &str) -> bool {
    let name = name.to_lowercase();
    is_scope_name(&name)
        && !GENERIC_FOLDERS.contains(&name.as_str())
        && !PART_FOLDERS.contains(&name.as_str())
}

/// Returns the deepest folder that holds every file.
fn shared_folder(changes: &[&Change]) -> Option<String> {
    let mut common = folders(&changes.first()?.path);
    for change in changes {
        let shared = folders(&change.path)
            .iter()
            .zip(&common)
            .take_while(|(a, b)| a == b)
            .count();
        common.truncate(shared);
    }

    let scope = common.last()?.to_lowercase();
    is_useful_scope(&scope).then_some(scope)
}

pub(crate) fn is_scope_name(text: &str) -> bool {
    text.starts_with(|c: char| c.is_alphanumeric())
        && text
            .chars()
            .all(|c| c.is_alphanumeric() || matches!(c, '-' | '_'))
}

/// A short name for a file: `login` for `src/auth/login.rs`.
///
/// Keeps the extension when the rest would be unclear.
pub(crate) fn display_name(path: &str, is_unclear: impl Fn(&str) -> bool) -> &str {
    let name = file_name(path);
    match name.rsplit_once('.') {
        Some((stem, extension))
            if CODE_EXTENSIONS.contains(&extension)
                && !stem.is_empty()
                && !GENERIC_STEMS.contains(&stem)
                && !is_unclear(stem) =>
        {
            stem
        }
        _ => name,
    }
}
