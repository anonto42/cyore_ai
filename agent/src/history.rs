// Requests typed at the prompt, kept between sessions for ↑ and ↓ (add-saved-history).
//
// One request per line in `~/.config/cyore/history` (next to the shortcuts). Only the last
// `KEEP` lines are loaded; each new request is appended. On Unix the file is created readable
// by its owner only (0600), because a request can mention private names.

use std::io::Write;
use std::path::{Path, PathBuf};

/// How many earlier requests ↑ can reach.
pub const KEEP: usize = 500;

/// The default history file: $XDG_CONFIG_HOME/cyore/history or ~/.config/cyore/history.
pub fn default_file() -> Option<PathBuf> {
    let config = std::env::var_os("XDG_CONFIG_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))?;
    Some(config.join("cyore").join("history"))
}

/// The last `KEEP` requests in `file` (none if it does not exist or cannot be read).
pub fn load(file: &Path) -> Vec<String> {
    let Ok(text) = std::fs::read_to_string(file) else {
        return Vec::new();
    };
    let lines: Vec<String> = text
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(String::from)
        .collect();
    let start = lines.len().saturating_sub(KEEP);
    lines[start..].to_vec()
}

/// Append one request. Failing to save history must never stop Cyore, so errors are returned
/// for the caller to ignore.
pub fn append(file: &Path, request: &str) -> std::io::Result<()> {
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let mut options = std::fs::OpenOptions::new();
    options.create(true).append(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600); // only when the file is created
    }
    let mut f = options.open(file)?;
    // One request per line: a request never contains a newline, but be safe.
    writeln!(f, "{}", request.replace('\n', " "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_append_and_load() {
        let dir = std::env::temp_dir().join(format!("cyore-history-{}", std::process::id()));
        let file = dir.join("cyore").join("history");
        assert!(load(&file).is_empty());
        append(&file, "ls -la").unwrap();
        append(&file, "git status").unwrap();
        assert_eq!(load(&file), ["ls -la", "git status"]);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&file).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o600);
        }
        // Only the last KEEP lines are loaded.
        for i in 0..KEEP + 5 {
            append(&file, &format!("echo {i}")).unwrap();
        }
        let loaded = load(&file);
        assert_eq!(loaded.len(), KEEP);
        assert_eq!(loaded.last().unwrap(), &format!("echo {}", KEEP + 4));
        std::fs::remove_dir_all(dir).ok();
    }
}
