// `cyore model install|status|remove`: the language model and its engine, downloaded once.
//
// Both downloads are pinned: an exact revision or release, an exact size, and a SHA-256 that is
// checked before anything is unpacked or used. They go to ~/.local/share/cyore/llm (no root), and
// nothing is downloaded before the user has seen what, from where and how big, and typed y.

use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

use super::sha256;

struct Download {
    url: &'static str,
    bytes: u64,
    sha256: &'static str,
}

const MODEL_NAME: &str = "Qwen3.5-0.8B (4-bit, Q4_K_M)";
const MODEL_FILE: &str = "Qwen3.5-0.8B-Q4_K_M.gguf";
const MODEL: Download = Download {
    url: "https://huggingface.co/unsloth/Qwen3.5-0.8B-GGUF/resolve/6ab461498e2023f6e3c1baea90a8f0fe38ab64d0/Qwen3.5-0.8B-Q4_K_M.gguf",
    bytes: 532_517_120,
    sha256: "bd258782e35f7f458f8aced1adc053e6e92e89bc735ba3be89d38a06121dc517",
};

/// The llama.cpp release; also the name of its folder, so a new one is installed beside it.
const ENGINE_VERSION: &str = "b13718";
const SERVER: &str = if cfg!(windows) {
    "llama-server.exe"
} else {
    "llama-server"
};

/// The engine for this computer, if llama.cpp publishes one.
fn engine() -> Option<Download> {
    let (url, bytes, sha256) = match (std::env::consts::OS, std::env::consts::ARCH) {
        ("linux", "x86_64") => (
            "https://github.com/ggml-org/llama.cpp/releases/download/b13718/llama-b13718-bin-ubuntu-x64.tar.gz",
            24_831_735,
            "0aeb71e7a2227da4e52ce64b9af50a5eb7d232730f846cd3d586392cbd50e0ff",
        ),
        ("linux", "aarch64") => (
            "https://github.com/ggml-org/llama.cpp/releases/download/b13718/llama-b13718-bin-ubuntu-arm64.tar.gz",
            20_265_659,
            "1c5379eb3ff660da4472248c08b17ea96bba4b433c4350ce69fe2aa017d7891b",
        ),
        ("macos", "aarch64") => (
            "https://github.com/ggml-org/llama.cpp/releases/download/b13718/llama-b13718-bin-macos-arm64.tar.gz",
            17_924_462,
            "51e7cdb802fd2cf885bee0ef85ae0af97c4d39527b25d0cc19825ac86fbfd852",
        ),
        ("windows", "x86_64") => (
            "https://github.com/ggml-org/llama.cpp/releases/download/b13718/llama-b13718-bin-win-cpu-x64.zip",
            27_791_604,
            "ca89c205048e38ec40f2408b8b9d1b5092db20c12e1ad4c71596c2c6f96a5c78",
        ),
        _ => return None,
    };
    Some(Download { url, bytes, sha256 })
}

/// The two files the brain needs.
#[derive(Debug, Clone, PartialEq)]
pub struct Files {
    pub server: PathBuf,
    pub model: PathBuf,
}

/// $CYORE_LLM_DIR, or the usual place for a program's data.
pub fn dir() -> Option<PathBuf> {
    let var = |name: &str| {
        std::env::var_os(name)
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
    };
    if let Some(dir) = var("CYORE_LLM_DIR") {
        return Some(dir);
    }
    let data = if cfg!(windows) {
        var("LOCALAPPDATA")?
    } else {
        var("XDG_DATA_HOME").or_else(|| Some(var("HOME")?.join(".local/share")))?
    };
    Some(data.join("cyore").join("llm"))
}

/// The installed files, or None when one is missing. `CYORE_LLAMA_SERVER` names another engine,
/// for a computer the published ones do not run on.
pub fn find() -> Option<Files> {
    let own = std::env::var_os("CYORE_LLAMA_SERVER").map(PathBuf::from);
    find_in(&dir()?, own)
}

fn find_in(dir: &Path, own_server: Option<PathBuf>) -> Option<Files> {
    let files = Files {
        server: own_server.unwrap_or_else(|| dir.join(ENGINE_VERSION).join(SERVER)),
        model: dir.join(MODEL_FILE),
    };
    (files.server.is_file() && files.model.is_file()).then_some(files)
}

/// One line for the banner and `/status`.
pub fn describe() -> String {
    match find() {
        Some(_) => format!("{MODEL_NAME}, on this computer"),
        None => "no language model yet: cyore model install".to_string(),
    }
}

fn megabytes(bytes: u64) -> u64 {
    bytes.div_ceil(1_000_000)
}

/// Written when the owner says no to the model or removes it, so that no installer or upgrade
/// brings it back. `cyore model install` deletes it.
const DECLINED: &str = "declined";

/// Computers with less memory than this in all are not given the model without being asked.
const LEAST_MEMORY: u64 = 1_500_000_000;

fn decline(dir: &Path) {
    // Not being able to write it only means the question comes again.
    let _ = std::fs::create_dir_all(dir);
    let _ = std::fs::write(
        dir.join(DECLINED),
        "Cyore does not download its language model here. To get it: cyore model install\n",
    );
}

/// Why the installer should not download the model here, if it should not.
fn skip_reason(dir: &Path, memory: Option<u64>) -> Option<String> {
    if dir.join(DECLINED).exists() {
        return Some("you said no to it or removed it before".to_string());
    }
    memory.filter(|m| *m < LEAST_MEMORY).map(|m| {
        format!(
            "this computer has only {} MB of memory, and it needs about 750",
            megabytes(m)
        )
    })
}

/// `cyore model install --yes`, which install.sh and install.ps1 run after Cyore itself: running
/// the installer, which says that it does this, was the yes. And `remove --yes`, for uninstall.
pub fn run_agreed(action: &str, out: &mut dyn Write) -> Result<(), String> {
    let dir = dir().ok_or("no home folder to keep the model in (set CYORE_LLM_DIR)")?;
    if action == "remove" {
        remove(&dir, None, out)?;
        let _ = std::fs::remove_file(dir.join(DECLINED));
        let _ = std::fs::remove_dir(&dir); // only if nothing else is in it
        return Ok(());
    }
    if find().is_none()
        && let Some(why) = skip_reason(&dir, memory("MemTotal:"))
    {
        return writeln!(
            out,
            "The language model was not downloaded: {why}. Cyore works without it; to get it: cyore model install"
        )
        .map_err(|e| e.to_string());
    }
    install(&dir, None, out)
}

/// The first interactive start without the model (a downloaded archive, a source build): offer
/// it, once. A no is remembered.
pub fn offer(input: &mut dyn BufRead, out: &mut dyn Write) -> Result<(), String> {
    let Some(dir) = dir() else { return Ok(()) };
    let known = std::env::var_os("CYORE_LLAMA_SERVER").is_some() || engine().is_some();
    if find().is_some() || !known || skip_reason(&dir, memory("MemTotal:")).is_some() {
        return Ok(());
    }
    writeln!(
        out,
        "Cyore understands more requests with its language model, which is not here yet."
    )
    .map_err(|e| e.to_string())?;
    install(&dir, Some(input), out)
}

/// `cyore model <action>`.
pub fn run(action: &str, input: &mut dyn BufRead, out: &mut dyn Write) -> Result<(), String> {
    let dir = dir().ok_or("no home folder to keep the model in (set CYORE_LLM_DIR)")?;
    let io = |e: std::io::Error| e.to_string();
    match action {
        "status" => match find() {
            Some(f) => writeln!(
                out,
                "{MODEL_NAME} is installed.\n  model:  {}\n  engine: {}",
                f.model.display(),
                f.server.display()
            ),
            None => writeln!(
                out,
                "The language model is not installed. Install it with: cyore model install"
            ),
        }
        .map_err(io),
        "install" => install(&dir, Some(input), out),
        "remove" => {
            if remove(&dir, Some(input), out)? {
                decline(&dir);
            }
            Ok(())
        }
        other => Err(format!(
            "cyore model: unknown action '{other}' (use install, status or remove)"
        )),
    }
}

/// Delete the model and the engine, after a yes. Returns whether they were deleted.
fn remove(
    dir: &Path,
    input: Option<&mut dyn BufRead>,
    out: &mut dyn Write,
) -> Result<bool, String> {
    let io = |e: std::io::Error| e.to_string();
    // Only what `install` puts there, never the whole folder: CYORE_LLM_DIR may name one with
    // other things in it.
    let model = dir.join(MODEL_FILE);
    let part = dir.join(format!("{MODEL_FILE}.part"));
    let engine = dir.join(ENGINE_VERSION);
    let there: Vec<&PathBuf> = [&model, &part, &engine]
        .into_iter()
        .filter(|p| p.exists())
        .collect();
    if there.is_empty() {
        writeln!(out, "Nothing to remove.").map_err(io)?;
        return Ok(false);
    }
    for path in &there {
        writeln!(out, "Remove {}", path.display()).map_err(io)?;
    }
    if !confirmed("Remove these? (y/n) ", input, out)? {
        writeln!(out, "Nothing was removed.").map_err(io)?;
        return Ok(false);
    }
    for path in there {
        if path.is_dir() {
            std::fs::remove_dir_all(path).map_err(io)?;
        } else {
            std::fs::remove_file(path).map_err(io)?;
        }
    }
    writeln!(out, "Removed.").map_err(io)?;
    Ok(true)
}

/// `input` is `None` when the answer was given already (`--yes`): nothing is asked.
fn confirmed(
    question: &str,
    input: Option<&mut dyn BufRead>,
    out: &mut dyn Write,
) -> Result<bool, String> {
    let Some(input) = input else {
        return Ok(true);
    };
    write!(out, "{question}").map_err(|e| e.to_string())?;
    out.flush().map_err(|e| e.to_string())?;
    let mut answer = String::new();
    input.read_line(&mut answer).map_err(|e| e.to_string())?;
    Ok(matches!(
        answer.trim().to_ascii_lowercase().as_str(),
        "y" | "yes"
    ))
}

fn install(dir: &Path, input: Option<&mut dyn BufRead>, out: &mut dyn Write) -> Result<(), String> {
    let io = |e: std::io::Error| e.to_string();
    let model = dir.join(MODEL_FILE);
    let folder = dir.join(ENGINE_VERSION);
    let own_server = std::env::var_os("CYORE_LLAMA_SERVER").is_some();
    let need_engine = !own_server && !folder.join(SERVER).is_file();
    let need_model = !model.is_file();
    if !need_engine && !need_model {
        return writeln!(out, "{MODEL_NAME} is already installed.").map_err(io);
    }
    writeln!(
        out,
        "Cyore's language model, downloaded once to {}:",
        dir.display()
    )
    .map_err(io)?;
    let engine = if need_engine {
        let engine = engine().ok_or(
            "llama.cpp publishes no engine for this computer: build llama-server and set CYORE_LLAMA_SERVER to it",
        )?;
        writeln!(
            out,
            "  engine  llama.cpp {ENGINE_VERSION}, MIT license, {} MB\n          {}",
            megabytes(engine.bytes),
            engine.url
        )
        .map_err(io)?;
        Some(engine)
    } else {
        None
    };
    if need_model {
        writeln!(
            out,
            "  model   {MODEL_NAME}, Apache-2.0 license, {} MB\n          {}",
            megabytes(MODEL.bytes),
            MODEL.url
        )
        .map_err(io)?;
    }
    writeln!(
        out,
        "It uses about 750 MB of memory while it answers, and none two minutes later."
    )
    .map_err(io)?;
    if let Some(free) = memory("MemAvailable:")
        && free < 1_000_000_000
    {
        writeln!(
            out,
            "Warning: only {} MB of memory is free here now; it may be slow or fail.",
            megabytes(free)
        )
        .map_err(io)?;
    }
    if !confirmed("Download and install? (y/n) ", input, out)? {
        decline(dir);
        return writeln!(
            out,
            "Nothing was downloaded, and Cyore works without it. To get it later: cyore model install"
        )
        .map_err(io);
    }
    std::fs::create_dir_all(dir).map_err(io)?;
    let _ = std::fs::remove_file(dir.join(DECLINED));
    if let Some(engine) = engine {
        let archive = dir.join(if engine.url.ends_with(".zip") {
            "engine.zip"
        } else {
            "engine.tar.gz"
        });
        fetch(&engine, &archive, out)?;
        let result = unpack(&archive, &folder);
        let _ = std::fs::remove_file(&archive);
        result?;
    }
    if need_model {
        fetch(&MODEL, &model, out)?;
    }
    writeln!(out, "Installed. Try: cyore show the files here").map_err(io)
}

/// `MemTotal:`, or `MemAvailable:` (what can be used without swapping). Linux only.
fn memory(line: &str) -> Option<u64> {
    let info = std::fs::read_to_string("/proc/meminfo").ok()?;
    let line = info.lines().find(|l| l.starts_with(line))?;
    let kb: u64 = line.split_whitespace().nth(1)?.parse().ok()?;
    Some(kb * 1024)
}

/// Download to `<to>.part`, check it, then rename: `to` only ever exists whole and correct. A
/// download that was cut off continues where it stopped.
fn fetch(what: &Download, to: &Path, out: &mut dyn Write) -> Result<(), String> {
    let name = to.file_name().unwrap_or_default().to_string_lossy();
    let part = to.with_file_name(format!("{name}.part"));
    writeln!(out, "Downloading {name} ...").map_err(|e| e.to_string())?;
    let have = std::fs::metadata(&part).map_or(0, |m| m.len());
    if have < what.bytes {
        // curl comes with Linux distributions, macOS and Windows 10 and later.
        let status = Command::new("curl")
            .args(["-fL", "--retry", "3", "--progress-bar", "-C", "-", "-o"])
            .arg(&part)
            .arg(what.url)
            .status()
            .map_err(|_| "curl is needed to download the model".to_string())?;
        if !status.success() {
            return Err(format!(
                "could not download {} (run it again to continue)",
                what.url
            ));
        }
    }
    accept(&part, to, what.sha256)
}

/// Keep `part` as `to` if its SHA-256 is right; delete it if not.
fn accept(part: &Path, to: &Path, expected: &str) -> Result<(), String> {
    let file = std::fs::File::open(part).map_err(|e| e.to_string())?;
    let sum = sha256::hex(file).map_err(|e| e.to_string())?;
    if sum != expected {
        let _ = std::fs::remove_file(part);
        return Err(format!(
            "{}: the checksum is wrong, so it was not installed (expected {expected}, got {sum})",
            to.display()
        ));
    }
    std::fs::rename(part, to).map_err(|e| e.to_string())
}

/// Unpack the checked archive into a new folder, then move its engine folder into place.
fn unpack(archive: &Path, folder: &Path) -> Result<(), String> {
    let temp = folder.with_extension("unpacking");
    let _ = std::fs::remove_dir_all(&temp);
    std::fs::create_dir_all(&temp).map_err(|e| e.to_string())?;
    let result = (|| {
        let status = Command::new("tar")
            .arg("-xf")
            .arg(archive)
            .arg("-C")
            .arg(&temp)
            .status()
            .map_err(|_| "tar is needed to unpack the engine".to_string())?;
        if !status.success() {
            return Err("could not unpack the engine".to_string());
        }
        // The files are in a folder of their own, or (zip) at the top.
        let inner = std::iter::once(temp.clone())
            .chain(
                std::fs::read_dir(&temp)
                    .map_err(|e| e.to_string())?
                    .flatten()
                    .map(|e| e.path()),
            )
            .find(|d| d.join(SERVER).is_file())
            .ok_or("the engine archive has no llama-server in it")?;
        let _ = std::fs::remove_dir_all(folder);
        std::fs::rename(&inner, folder).map_err(|e| e.to_string())
    })();
    let _ = std::fs::remove_dir_all(&temp);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("cyore-llm-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn test_a_wrong_checksum_is_never_installed() {
        let dir = folder("sum");
        let (part, to) = (dir.join("m.part"), dir.join("m"));
        std::fs::write(&part, "not the model").unwrap();
        let error = accept(&part, &to, MODEL.sha256).unwrap_err();
        assert!(error.contains("checksum is wrong"), "{error}");
        assert!(!part.exists() && !to.exists());
        std::fs::write(&part, "abc").unwrap();
        let abc = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
        accept(&part, &to, abc).unwrap();
        assert!(to.exists());
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// A no, or a removal, is remembered: the installer does not bring the model back.
    #[test]
    fn test_a_no_is_remembered() {
        let dir = folder("declined");
        std::fs::create_dir_all(&dir).unwrap();
        assert_eq!(skip_reason(&dir, None), None);
        assert_eq!(skip_reason(&dir, Some(8_000_000_000)), None);
        assert!(
            skip_reason(&dir, Some(1_000_000_000))
                .unwrap()
                .contains("memory")
        );
        let mut out = Vec::new();
        install(&dir, Some(&mut &b"n\n"[..]), &mut out).unwrap();
        assert!(skip_reason(&dir, None).unwrap().contains("said no"));
        // Removing deletes only Cyore's own files.
        std::fs::write(dir.join(MODEL_FILE), "x").unwrap();
        std::fs::write(dir.join("mine.txt"), "x").unwrap();
        assert!(!remove(&dir, Some(&mut &b"n\n"[..]), &mut out).unwrap());
        assert!(dir.join(MODEL_FILE).exists());
        assert!(remove(&dir, Some(&mut &b"y\n"[..]), &mut out).unwrap());
        assert!(!dir.join(MODEL_FILE).exists() && dir.join("mine.txt").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_nothing_is_downloaded_without_y() {
        let dir = folder("no");
        let mut out = Vec::new();
        install(&dir, Some(&mut "n\n".as_bytes()), &mut out).unwrap();
        let text = String::from_utf8(out).unwrap();
        assert!(text.contains(MODEL.url) && text.contains("Apache-2.0"));
        assert!(text.contains("Nothing was downloaded, and"), "{text}");
        // Only the note that the owner said no.
        assert!(dir.join(DECLINED).exists());
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn test_find_needs_both_files() {
        let dir = folder("find");
        assert_eq!(find_in(&dir, None), None);
        std::fs::write(dir.join(MODEL_FILE), "x").unwrap();
        assert_eq!(find_in(&dir, None), None);
        std::fs::create_dir(dir.join(ENGINE_VERSION)).unwrap();
        std::fs::write(dir.join(ENGINE_VERSION).join(SERVER), "x").unwrap();
        assert!(find_in(&dir, None).is_some());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
