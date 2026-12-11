// `packages`: how much software is installed, per package manager, and how many programs can be
// run (improve-research-and-basics). It reads the package managers' own records on disk with the
// standard library: no package manager is started, nothing is changed and nothing is contacted.
// It takes no argument, so it can only ever read the fixed places below.
//
// Where each count comes from:
// - dpkg (Debian, Ubuntu): /var/lib/dpkg/status, the entries whose status is "install ok installed";
// - pacman (Arch): one folder per package in /var/lib/pacman/local;
// - apk (Alpine): one `P:` line per package in /lib/apk/db/installed;
// - rpm (Fedora): its database is binary, so only its presence is reported (`rpm -qa` lists them);
// - snap: one folder per snap in /snap; flatpak: one folder per app, system-wide and per user;
// - Homebrew: one folder per formula in its Cellar;
// - cargo, pipx, npm: the programs and packages a user installed with them;
// - and every distinct program name in the folders of `PATH`.

use std::collections::BTreeSet;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

use super::Output;

/// The places to read, so tests can point them at a made-up system.
pub struct Places {
    /// The root of the system (`/`).
    pub root: PathBuf,
    /// The user's home folder.
    pub home: Option<PathBuf>,
    /// The `PATH` variable.
    pub path: Option<OsString>,
}

impl Places {
    fn real() -> Places {
        Places {
            root: PathBuf::from("/"),
            home: std::env::var_os("HOME").map(PathBuf::from),
            path: std::env::var_os("PATH"),
        }
    }

    fn sys(&self, path: &str) -> PathBuf {
        self.root.join(path.trim_start_matches('/'))
    }
}

/// The names in a folder (hidden ones and `skip` left out); `None` if it cannot be read.
fn names(dir: &Path, skip: &[&str]) -> Option<Vec<String>> {
    Some(
        fs::read_dir(dir)
            .ok()?
            .filter_map(Result::ok)
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|n| !n.starts_with('.') && !skip.contains(&n.as_str()))
            .collect(),
    )
}

/// Installed packages in a dpkg status file: entries whose `Status:` ends in "installed" (not
/// "config-files", which a removed package leaves behind).
fn dpkg_installed(status: &str) -> usize {
    status
        .lines()
        .filter(|l| l.starts_with("Status:") && l.trim_end().ends_with(" installed"))
        .count()
}

fn group(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// Every distinct program name in the `PATH` folders, and how many folders were read.
fn programs_on_path(path: &OsString) -> (usize, usize) {
    let mut seen = BTreeSet::new();
    let mut folders = 0;
    for dir in std::env::split_paths(path) {
        let Ok(list) = fs::read_dir(&dir) else {
            continue;
        };
        folders += 1;
        for entry in list.filter_map(Result::ok) {
            // `metadata` follows links: most programs in /usr/bin are links to the real file.
            let Ok(meta) = entry.path().metadata() else {
                continue;
            };
            if meta.is_file() && runnable(&meta) {
                seen.insert(entry.file_name());
            }
        }
    }
    (seen.len(), folders)
}

#[cfg(unix)]
fn runnable(meta: &fs::Metadata) -> bool {
    use std::os::unix::fs::PermissionsExt;
    meta.permissions().mode() & 0o111 != 0
}

#[cfg(not(unix))]
fn runnable(_: &fs::Metadata) -> bool {
    true
}

/// The report for `places`.
pub fn report(places: &Places) -> String {
    // (what, count, how to list them)
    let mut rows: Vec<(String, usize, String)> = Vec::new();
    if let Ok(status) = fs::read_to_string(places.sys("/var/lib/dpkg/status")) {
        rows.push((
            "Debian packages (dpkg)".into(),
            dpkg_installed(&status),
            "apt list --installed".into(),
        ));
    }
    if let Some(list) = names(&places.sys("/var/lib/pacman/local"), &["ALPM_DB_VERSION"]) {
        rows.push((
            "Arch packages (pacman)".into(),
            list.len(),
            "pacman -Q".into(),
        ));
    }
    if let Ok(db) = fs::read_to_string(places.sys("/lib/apk/db/installed")) {
        let n = db.lines().filter(|l| l.starts_with("P:")).count();
        rows.push(("Alpine packages (apk)".into(), n, "apk info".into()));
    }
    if let Some(list) = names(&places.sys("/snap"), &["bin", "README"]) {
        rows.push(("Snap packages".into(), list.len(), "snap list".into()));
    }
    let mut flatpaks = BTreeSet::new();
    let user_flatpak = places
        .home
        .as_ref()
        .map(|h| h.join(".local/share/flatpak/app"));
    for dir in [Some(places.sys("/var/lib/flatpak/app")), user_flatpak]
        .into_iter()
        .flatten()
    {
        flatpaks.extend(names(&dir, &[]).unwrap_or_default());
    }
    if !flatpaks.is_empty() {
        rows.push(("Flatpak apps".into(), flatpaks.len(), "flatpak list".into()));
    }
    for cellar in [
        "/opt/homebrew/Cellar",
        "/usr/local/Cellar",
        "/home/linuxbrew/.linuxbrew/Cellar",
    ] {
        if let Some(list) = names(&places.sys(cellar), &[]) {
            rows.push(("Homebrew formulas".into(), list.len(), "brew list".into()));
            break;
        }
    }
    if let Some(home) = &places.home {
        if let Some(list) = names(&home.join(".cargo/bin"), &[]) {
            rows.push((
                "Cargo programs".into(),
                list.len(),
                "ls ~/.cargo/bin".into(),
            ));
        }
        let pipx = [".local/share/pipx/venvs", ".local/pipx/venvs"]
            .iter()
            .find_map(|d| names(&home.join(d), &[]));
        if let Some(list) = pipx {
            rows.push(("pipx programs".into(), list.len(), "pipx list".into()));
        }
    }
    if let Some(list) = names(
        &places.sys("/usr/local/lib/node_modules"),
        &["npm", "corepack"],
    ) {
        rows.push(("npm global packages".into(), list.len(), "npm ls -g".into()));
    }
    let rpm = places.sys("/var/lib/rpm").is_dir();

    let mut out = String::from("Installed software on this computer:\n");
    if rows.is_empty() && !rpm {
        out.push_str("  No package manager records found.\n");
    }
    let width = rows.iter().map(|r| r.0.len()).max().unwrap_or(0);
    let numbers = rows.iter().map(|r| group(r.1).len()).max().unwrap_or(0);
    for (what, n, list) in &rows {
        out.push_str(&format!(
            "  {what:<width$}  {:>numbers$}   list them: {list}\n",
            group(*n)
        ));
    }
    if rpm {
        out.push_str("  An RPM database is present (rpm -qa lists those packages).\n");
    }
    if let Some(path) = &places.path {
        let (programs, folders) = programs_on_path(path);
        out.push_str(&format!(
            "\nPrograms you can run (on PATH): {} distinct names in {folders} folders.\n",
            group(programs)
        ));
    }
    let total: usize = rows.iter().map(|r| r.1).sum();
    if rows.len() > 1 {
        out.push_str(&format!(
            "In all: {} packages and programs across {} package managers.\n",
            group(total),
            rows.len()
        ));
    }
    out
}

pub fn run() -> Output {
    Output::ok(report(&Places::real()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_counts_from_made_up_system() {
        let root = std::env::temp_dir().join(format!("cyore-packages-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let home = root.join("home/u");
        let bin = root.join("usr/bin");
        for dir in [
            "var/lib/dpkg",
            "snap/firefox",
            "snap/core22",
            "snap/bin",
            "var/lib/flatpak/app/org.gimp.GIMP",
            "usr/bin",
        ] {
            fs::create_dir_all(root.join(dir)).unwrap();
        }
        fs::create_dir_all(home.join(".cargo/bin")).unwrap();
        fs::create_dir_all(home.join(".local/share/flatpak/app/org.gimp.GIMP")).unwrap();
        fs::write(home.join(".cargo/bin/cargo"), "").unwrap();
        fs::write(
            root.join("var/lib/dpkg/status"),
            "Package: a\nStatus: install ok installed\n\nPackage: b\nStatus: deinstall ok config-files\n\nPackage: c\nStatus: install ok installed\n",
        )
        .unwrap();
        for name in ["ls", "grep"] {
            fs::write(bin.join(name), "").unwrap();
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                fs::set_permissions(bin.join(name), fs::Permissions::from_mode(0o755)).unwrap();
            }
        }
        fs::write(bin.join("README"), "").unwrap();
        let places = Places {
            root: root.clone(),
            home: Some(home),
            path: Some(std::env::join_paths([&bin, &bin]).unwrap()),
        };
        let text = report(&places);
        assert!(
            text.contains("Debian packages (dpkg)  2   list them: apt list --installed"),
            "{text}"
        );
        assert!(text.contains("Snap packages           2"), "{text}");
        // The same app system-wide and per user counts once.
        assert!(text.contains("Flatpak apps            1"), "{text}");
        assert!(text.contains("Cargo programs          1"), "{text}");
        #[cfg(unix)]
        assert!(
            text.contains("on PATH): 2 distinct names in 2 folders"),
            "{text}"
        );
        assert!(
            text.contains("In all: 6 packages and programs across 4"),
            "{text}"
        );
        assert!(!text.contains("RPM"));
        let _ = fs::remove_dir_all(&root);
        let empty = Places {
            root: std::env::temp_dir().join("cyore-packages-none"),
            home: None,
            path: None,
        };
        assert!(report(&empty).contains("No package manager records found."));
    }

    #[test]
    fn test_group_digits() {
        assert_eq!(group(7), "7");
        assert_eq!(group(1234), "1,234");
        assert_eq!(group(1_234_567), "1,234,567");
    }
}
