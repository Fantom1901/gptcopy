use std::borrow::Cow;
use std::collections::HashSet;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

pub(crate) const IGNORE_LIST: &[&str] = &[
    "node_modules",
    "venv",
    ".venv",
    ".git",
    ".idea",
    ".vscode",
    "__pycache__",
    "target",
    "dist",
    "build",
    ".next",
    ".astro",
    ".cache",
    "package-lock.json",
    "pnpm-lock.yaml",
    "yarn.lock",
];

/// Набор имён, которые нужно игнорировать: статические значения не аллоцируются,
/// а записи из `.gitignore` хранятся как `Cow::Owned`.
pub(crate) type IgnoreSet = HashSet<Cow<'static, str>>;

pub(crate) fn build_ignore_set(dir: &Path) -> IgnoreSet {
    let mut set: IgnoreSet = IGNORE_LIST.iter().copied().map(Cow::Borrowed).collect();

    let gitignore_path = dir.join(".gitignore");
    if let Ok(content) = fs::read_to_string(gitignore_path) {
        for line in content.lines() {
            let trimmed = line.trim();
            if !trimmed.is_empty() && !trimmed.starts_with('#') {
                let clean = trimmed.trim_matches('/');
                set.insert(Cow::Owned(clean.to_string()));
            }
        }
    }
    set
}

pub(crate) fn is_ignored(path: &Path, custom_ignores: &IgnoreSet) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| custom_ignores.contains(name))
}

pub(crate) fn is_text_file(path: &Path) -> bool {
    let Ok(mut file) = fs::File::open(path) else {
        return false;
    };

    let mut buffer = [0_u8; 512];
    match file.read(&mut buffer) {
        Ok(0) => true,
        Ok(read) => !buffer[..read].contains(&0),
        Err(_) => false,
    }
}

pub(crate) fn matches_extension(path: &Path, extensions: &[String]) -> bool {
    if extensions.is_empty() {
        return true;
    }
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| {
            extensions
                .iter()
                .any(|target| target.eq_ignore_ascii_case(ext))
        })
}

pub(crate) fn collect_files(
    dir: &Path,
    files: &mut Vec<PathBuf>,
    extensions: &[String],
    custom_ignores: &IgnoreSet,
) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };

    for entry in entries.flatten() {
        let path = entry.path();
        if is_ignored(&path, custom_ignores) {
            continue;
        }

        let Ok(file_type) = entry.file_type() else {
            continue;
        };

        if file_type.is_dir() {
            collect_files(&path, files, extensions, custom_ignores);
        } else if file_type.is_file() && matches_extension(&path, extensions) && is_text_file(&path)
        {
            files.push(path);
        }
    }
}

/// Единственный проход по дереву: рисует структуру в `tree` и попутно собирает
/// подходящие текстовые файлы в `files`.
pub(crate) fn render_tree_and_collect(
    dir: &Path,
    prefix: &mut String,
    tree: &mut String,
    files: &mut Vec<PathBuf>,
    extensions: &[String],
    custom_ignores: &IgnoreSet,
) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };

    let mut children: Vec<(PathBuf, fs::FileType)> = entries
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            entry.file_type().ok().map(|file_type| (path, file_type))
        })
        .filter(|(path, _)| !is_ignored(path, custom_ignores))
        .collect();

    children.sort_by(|a, b| a.0.cmp(&b.0));
    let total = children.len();

    for (index, (path, file_type)) in children.iter().enumerate() {
        let is_last = index + 1 == total;
        let pointer = if is_last { "└── " } else { "├── " };
        let name = path.file_name().unwrap_or_default().to_string_lossy();

        tree.push_str(prefix);
        tree.push_str(pointer);
        tree.push_str(&name);
        tree.push('\n');

        if file_type.is_dir() {
            let len = prefix.len();
            prefix.push_str(if is_last { "    " } else { "│   " });
            render_tree_and_collect(path, prefix, tree, files, extensions, custom_ignores);
            prefix.truncate(len);
        } else if file_type.is_file() && matches_extension(path, extensions) && is_text_file(path) {
            files.push(path.clone());
        }
    }
}
