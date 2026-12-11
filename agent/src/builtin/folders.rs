// `folders [DIR]`: the folder structure as a tree, two levels deep (improve-research-and-basics).
// `tree` is not on the allowlist and is often not installed on a small PC, and `find` prints a
// flat list; this built-in only reads folder listings (like `ls`), never a file's contents, and
// never follows a symbolic link.
//
// What it leaves out, and why:
// - hidden entries (`.git`, `.cache`): rarely what "my folder structure" means;
// - the inside of build and dependency folders (`target`, `node_modules`, …): thousands of
//   generated files that hide the real structure; they are shown, marked, not opened;
// - more than `MAX_PER_FOLDER` entries of one folder, and more than `MAX_LINES` lines in all:
//   the rest is counted ("… and 40 more").

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;

use super::{Output, time_left};

/// How deep the tree goes: the folder's entries, and the entries of its sub-folders.
const DEPTH: usize = 2;
const MAX_PER_FOLDER: usize = 25;
const MAX_LINES: usize = 400;

/// Folders shown but never opened: generated or downloaded content.
const SKIPPED: &[(&str, &str)] = &[
    ("target", "build output"),
    ("node_modules", "dependencies"),
    ("__pycache__", "Python cache"),
    ("venv", "Python environment"),
    ("dist", "build output"),
    ("build", "build output"),
    ("vendor", "dependencies"),
];

/// One entry of a folder.
struct Entry {
    name: String,
    path: PathBuf,
    is_dir: bool,
}

/// The visible entries of `dir`, folders first, then by name (case-insensitive). Unreadable
/// folders give `None`.
fn entries(dir: &Path) -> Option<Vec<Entry>> {
    let mut out: Vec<Entry> = fs::read_dir(dir)
        .ok()?
        .filter_map(Result::ok)
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            if name.starts_with('.') {
                return None;
            }
            // `symlink_metadata`: a link is listed as itself and never followed.
            let is_dir = e.path().symlink_metadata().ok()?.is_dir();
            Some(Entry {
                name,
                path: e.path(),
                is_dir,
            })
        })
        .collect();
    out.sort_by(|a, b| {
        b.is_dir
            .cmp(&a.is_dir)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    Some(out)
}

/// "(3 folders, 12 files)" for a folder that is not opened.
fn counts(dir: &Path) -> String {
    match entries(dir) {
        None => "(cannot be read)".to_string(),
        Some(list) if list.is_empty() => "(empty)".to_string(),
        Some(list) => {
            let folders = list.iter().filter(|e| e.is_dir).count();
            let files = list.len() - folders;
            let part = |n: usize, one: &str, many: &str| match n {
                0 => None,
                1 => Some(format!("1 {one}")),
                n => Some(format!("{n} {many}")),
            };
            let parts: Vec<String> = [
                part(folders, "folder", "folders"),
                part(files, "file", "files"),
            ]
            .into_iter()
            .flatten()
            .collect();
            format!("({})", parts.join(", "))
        }
    }
}

struct Walk {
    lines: Vec<String>,
    folders: usize,
    files: usize,
    cut: bool,
    deadline: Instant,
}

impl Walk {
    fn add(&mut self, line: String) {
        if self.lines.len() < MAX_LINES {
            self.lines.push(line);
        } else {
            self.cut = true;
        }
    }

    /// The entries of `dir` under `prefix`, `depth` levels down.
    fn folder(&mut self, dir: &Path, prefix: &str, depth: usize) {
        let Some(list) = entries(dir) else {
            self.add(format!("{prefix}└── (cannot be read)"));
            return;
        };
        let shown = list.len().min(MAX_PER_FOLDER);
        for (i, entry) in list.iter().take(shown).enumerate() {
            if time_left(self.deadline).is_none() {
                self.cut = true;
                return;
            }
            let last = i + 1 == shown && list.len() <= MAX_PER_FOLDER;
            let (branch, indent) = if last {
                ("└── ", "    ")
            } else {
                ("├── ", "│   ")
            };
            if !entry.is_dir {
                self.files += 1;
                self.add(format!("{prefix}{branch}{}", entry.name));
                continue;
            }
            self.folders += 1;
            let skipped = SKIPPED.iter().find(|(name, _)| *name == entry.name);
            if let Some((_, why)) = skipped {
                self.add(format!(
                    "{prefix}{branch}{}/  ({why}, not opened)",
                    entry.name
                ));
            } else if depth + 1 < DEPTH {
                self.add(format!("{prefix}{branch}{}/", entry.name));
                self.folder(&entry.path, &format!("{prefix}{indent}"), depth + 1);
            } else {
                self.add(format!(
                    "{prefix}{branch}{}/  {}",
                    entry.name,
                    counts(&entry.path)
                ));
            }
        }
        if list.len() > MAX_PER_FOLDER {
            self.add(format!(
                "{prefix}└── … and {} more",
                list.len() - MAX_PER_FOLDER
            ));
        }
    }
}

/// The tree of `dir` (relative to `cwd`; `None` = `cwd` itself).
pub fn run(dir: Option<&str>, cwd: &Path, deadline: Instant) -> Output {
    let root = match dir {
        Some(d) => cwd.join(d),
        None => cwd.to_path_buf(),
    };
    match root.symlink_metadata() {
        Ok(meta) if meta.is_dir() => {}
        Ok(_) => return Output::failed(format!("folders: {} is not a folder", root.display())),
        Err(e) => return Output::failed(format!("folders: {}: {e}", root.display())),
    }
    let mut walk = Walk {
        lines: vec![format!("{}/", root.display()).replace("//", "/")],
        folders: 0,
        files: 0,
        cut: false,
        deadline,
    };
    walk.folder(&root, "", 0);
    let mut text = walk.lines.join("\n");
    text.push_str(&format!(
        "\n\n{} folders, {} files shown, {DEPTH} levels deep; hidden entries are left out.",
        walk.folders, walk.files
    ));
    if walk.cut {
        text.push_str(" The listing was cut short.");
    }
    text.push('\n');
    Output::ok(text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn temp_tree(name: &str) -> PathBuf {
        let root =
            std::env::temp_dir().join(format!("cyore-folders-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        for dir in ["src/builtin/deep", "docs", "target/debug", ".git"] {
            fs::create_dir_all(root.join(dir)).unwrap();
        }
        for file in [
            "Cargo.toml",
            "src/main.rs",
            "src/builtin/a.rs",
            "docs/b.md",
            ".env",
        ] {
            fs::write(root.join(file), "x").unwrap();
        }
        root
    }

    #[test]
    fn test_tree_two_levels_skips_hidden_and_build_folders() {
        let root = temp_tree("tree");
        let out = run(None, &root, Instant::now() + Duration::from_secs(5));
        assert_eq!(out.code, 0);
        let text = out.stdout;
        let expected = "├── docs/\n│   └── b.md\n├── src/\n│   ├── builtin/  (1 folder, 1 file)\n│   └── main.rs\n├── target/  (build output, not opened)\n└── Cargo.toml";
        assert!(text.contains(expected), "{text}");
        assert!(!text.contains(".git") && !text.contains(".env"), "{text}");
        assert!(!text.contains("deep/"), "only two levels: {text}");
        assert!(text.contains("4 folders, 3 files shown"), "{text}");
        // A folder given by name, relative to the working folder; a file is refused.
        let sub = run(Some("src"), &root, Instant::now() + Duration::from_secs(5));
        assert!(sub.stdout.contains("builtin/"), "{}", sub.stdout);
        let file = run(
            Some("Cargo.toml"),
            &root,
            Instant::now() + Duration::from_secs(5),
        );
        assert_eq!(file.code, 1);
        assert!(file.stderr.contains("not a folder"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn test_long_folder_is_counted() {
        let root = std::env::temp_dir().join(format!("cyore-folders-long-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        for i in 0..MAX_PER_FOLDER + 5 {
            fs::write(root.join(format!("f{i:02}")), "").unwrap();
        }
        let out = run(None, &root, Instant::now() + Duration::from_secs(5));
        assert!(out.stdout.contains("└── … and 5 more"), "{}", out.stdout);
        let _ = fs::remove_dir_all(&root);
    }
}
