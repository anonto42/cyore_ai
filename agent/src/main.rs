// `cyore`: the Stage 3 agent. Type what you want in plain English; Cyore proposes a command,
// shows it, and runs it only if you answer "y". See agent/README.md.

use std::io::{self, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;

use agent::agent::{Agent, Settings};
use agent::embedded::{self, Brain, ModelSource};
use agent::runner::ProcessRunner;
use agent::tools::{
    GptInterpreter, Interpreter, RoutedInterpreter, RouterInterpreter, load_embedded_gpt,
    load_embedded_router,
};
use intent::gpt::GptPredictor;
use intent::predict::DEFAULT_THRESHOLD;

const USAGE: &str = "\
Cyore: plain English in, terminal commands out. Nothing runs until you answer \"y\".

Usage:
  cyore [OPTIONS]              interactive: type requests, `help` for tools, `quit` to leave
  cyore [OPTIONS] <request...> one request, then exit (options go before the request)
  cyore upgrade                update to the latest release (asks y; checks the checksum)
  cyore --version              print the version

Options:
  --brain NAME       Which brains answer: auto (the router, then the GPT when the router is
                     unsure), router (the router alone) or gpt (the GPT alone)  [default: auto]
  --router DIR       Load the router from this directory instead of the one built in
                     (without a built-in router: data/models/router)
  --model DIR        Load the GPT from this directory instead of the one built in
                     (without a built-in GPT: data/models/gpt)
  --threshold P      Minimum model confidence, 0..1        [default: 0.7]
  --timeout SECS     Kill a command after this many seconds [default: 10]
  --dry-run          Show commands but never run them (shortcuts and learned tools are not saved)
  --continue, -c     Reopen the last saved conversation (/resume inside Cyore picks another)
  --suggest          Print the checked command for your own shell and exit; runs nothing
  --shell-init SHELL Print the Ctrl+G key binding for zsh or bash:
                     eval \"$(cyore --shell-init zsh)\" in ~/.zshrc
  --shortcuts FILE   Where `teach` saves shortcuts
                     [default: $XDG_CONFIG_HOME/cyore/shortcuts.txt or ~/.config/cyore/shortcuts.txt]
  --skills FILE      Where `learn` saves learned tools and their taught forms
                     [default: skills.txt in the same folder]
  --notes DIR        Where `remember` saves notes and `recall` searches
                     [default: notes/ in the same folder]
  --findings DIR     Where `finding` saves findings (with the command that proves them)
                     [default: findings/ in the same folder]
  --rules FILE       Where `rule` saves your deny/warn command rules
                     [default: rules.txt in the same folder]
  --scope FILE       Where `scope` saves the targets scan/whois/shodan may touch
                     [default: scope.txt in the same folder]
  --help             Show this message";

struct Options {
    /// `--model DIR`: the GPT's directory.
    model: Option<PathBuf>,
    /// `--router DIR`: the router's directory (add-router-brains).
    router: Option<PathBuf>,
    brain: Brain,
    threshold: f32,
    timeout: u64,
    dry_run: bool,
    shortcuts: Option<PathBuf>,
    /// Where `learn` saves learned tools.
    skills: Option<PathBuf>,
    /// The folder where `remember` saves notes (notes.rs).
    notes: Option<PathBuf>,
    /// The folder where `finding` saves findings (findings.rs).
    findings: Option<PathBuf>,
    /// The file where `rule` saves command rules (rules.rs).
    rules: Option<PathBuf>,
    /// The file where `scope` saves the recon scope (scope.rs).
    scope: Option<PathBuf>,
    /// `--suggest`: print the checked command for the user's own shell, run nothing.
    suggest: bool,
    /// `--continue`: reopen the last saved conversation.
    continue_last: bool,
    /// `--shell-init zsh|bash`: print the Ctrl+G key binding.
    shell_init: Option<String>,
    request: Vec<String>,
}

/// The Ctrl+G key for zsh: the typed line goes to `cyore --suggest`, and the checked command
/// replaces it, ready to edit or run with Enter. A reason is shown under the prompt instead.
const ZSH_INIT: &str = r#"# cyore: type a request, press Ctrl+G, get the checked command on your prompt line.
_cyore_suggest() {
  local out
  if out=$(command cyore --suggest "$BUFFER" 2>/dev/null); then
    BUFFER=$out
    CURSOR=${#BUFFER}
  else
    zle -M "cyore: $out"
  fi
}
zle -N _cyore_suggest
bindkey '^G' _cyore_suggest
"#;

/// The same for bash (readline).
const BASH_INIT: &str = r#"# cyore: type a request, press Ctrl+G, get the checked command on your prompt line.
_cyore_suggest() {
  local out
  if out=$(command cyore --suggest "$READLINE_LINE" 2>/dev/null); then
    READLINE_LINE=$out
    READLINE_POINT=${#READLINE_LINE}
  else
    printf 'cyore: %s\n' "$out" >&2
  fi
}
bind -x '"\C-g": _cyore_suggest'
"#;

/// A file in Cyore's settings folder: $XDG_CONFIG_HOME/cyore/<name>, or ~/.config/cyore/<name>;
/// none if neither variable is set.
fn config_file(name: &str) -> Option<PathBuf> {
    let config = std::env::var_os("XDG_CONFIG_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))?;
    Some(config.join("cyore").join(name))
}

/// The default shortcuts file (`teach`).
fn default_shortcuts_file() -> Option<PathBuf> {
    config_file("shortcuts.txt")
}

/// The default learned-tools file (`learn`, add-learn-tool).
fn default_skills_file() -> Option<PathBuf> {
    config_file("skills.txt")
}

/// The default notebook folder (`remember`/`recall`, add-agent-memory).
fn default_notes_dir() -> Option<PathBuf> {
    config_file("notes")
}

/// The default findings folder (`finding`/`findings`, add-findings).
fn default_findings_dir() -> Option<PathBuf> {
    config_file("findings")
}

/// The default command-rules file (`rule`/`rules`, add-command-rules).
fn default_rules_file() -> Option<PathBuf> {
    config_file("rules.txt")
}

/// The default recon-scope file (`scope`, add-scope-gate).
fn default_scope_file() -> Option<PathBuf> {
    config_file("scope.txt")
}

fn parse(args: &[String]) -> Result<Option<Options>, String> {
    let mut o = Options {
        model: None,
        router: None,
        brain: Brain::Auto,
        threshold: DEFAULT_THRESHOLD,
        timeout: 10,
        dry_run: false,
        shortcuts: None,
        skills: None,
        notes: None,
        findings: None,
        rules: None,
        scope: None,
        suggest: false,
        continue_last: false,
        shell_init: None,
        request: Vec::new(),
    };
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        // Once the request has started, every word belongs to it, so a typed command keeps
        // its own options: `cyore git log --oneline`, `cyore ls -h`.
        if !o.request.is_empty() {
            o.request.push(arg.to_string());
            continue;
        }
        match arg.as_str() {
            "--help" | "-h" => return Ok(None),
            "--dry-run" => o.dry_run = true,
            "--continue" | "-c" => o.continue_last = true,
            "--suggest" => o.suggest = true,
            "--shell-init" => {
                o.shell_init = Some(
                    iter.next()
                        .ok_or_else(|| "--shell-init needs a shell: zsh or bash".to_string())?
                        .to_string(),
                )
            }
            "--model" | "--router" | "--threshold" | "--timeout" | "--shortcuts" | "--skills"
            | "--notes" | "--findings" | "--rules" | "--scope" | "--brain" => {
                let value = iter.next().ok_or_else(|| format!("{arg} needs a value"))?;
                let bad = || format!("{arg}: invalid value '{value}'");
                match arg.as_str() {
                    "--model" => o.model = Some(PathBuf::from(value)),
                    "--router" => o.router = Some(PathBuf::from(value)),
                    "--brain" => {
                        o.brain = Brain::parse(value).ok_or_else(|| {
                            format!("--brain: unknown brain '{value}' (use auto, router or gpt)")
                        })?
                    }
                    "--shortcuts" => o.shortcuts = Some(PathBuf::from(value)),
                    "--skills" => o.skills = Some(PathBuf::from(value)),
                    "--notes" => o.notes = Some(PathBuf::from(value)),
                    "--findings" => o.findings = Some(PathBuf::from(value)),
                    "--rules" => o.rules = Some(PathBuf::from(value)),
                    "--scope" => o.scope = Some(PathBuf::from(value)),
                    "--threshold" => {
                        o.threshold = value
                            .parse()
                            .ok()
                            .filter(|p: &f32| (0.0..=1.0).contains(p))
                            .ok_or_else(bad)?
                    }
                    _ => o.timeout = value.parse().ok().filter(|&s| s > 0).ok_or_else(bad)?,
                }
            }
            flag if flag.starts_with("--") => return Err(format!("unknown option '{flag}'")),
            word => o.request.push(word.to_string()),
        }
    }
    Ok(Some(o))
}

/// Load the GPT from the copy built into cyore or from a directory.
fn load_gpt(source: &ModelSource, threshold: f32) -> Result<Box<dyn Interpreter>, String> {
    let dir = match source {
        ModelSource::Embedded => return load_embedded_gpt(threshold),
        ModelSource::Dir(dir) => dir,
    };
    // The f32 model if there is one (just trained), else the int8 copy.
    GptPredictor::load(dir)
        .or_else(|_| GptPredictor::load_q8(dir))
        .map(|predictor| {
            Box::new(GptInterpreter {
                predictor,
                threshold,
            }) as Box<dyn Interpreter>
        })
        .map_err(|e| format!("{e} (train it with `make gpt-train`)"))
}

/// Load the router from the copy built into cyore or from a directory (add-router-brains).
fn load_router(source: &ModelSource, threshold: f32) -> Result<Box<dyn Interpreter>, String> {
    let dir = match source {
        ModelSource::Embedded => return load_embedded_router(threshold),
        ModelSource::Dir(dir) => dir,
    };
    intent::router::Predictor::load(dir)
        .or_else(|_| intent::router::Predictor::load_q8(dir))
        .map(|predictor| {
            Box::new(RouterInterpreter::new(predictor, threshold)) as Box<dyn Interpreter>
        })
        .map_err(|e| format!("{e} (train it with `make router-train`: seconds)"))
}

/// Where each brain would come from: the flag's directory, else the embedded copy, else the
/// default directory.
fn sources(
    options_router: Option<&Path>,
    options_gpt: Option<&Path>,
) -> (ModelSource, ModelSource) {
    (
        embedded::choose(
            options_router,
            embedded::router().is_some(),
            Path::new(embedded::ROUTER_DIR),
        ),
        embedded::choose(
            options_gpt,
            embedded::embedded().is_some(),
            Path::new(embedded::DEFAULT_DIR),
        ),
    )
}

/// The brains `--brain` asks for, and their description for the banner and `/status`.
///
/// `auto` routes when both brains load, and uses the one that loads when only one does, so a
/// build with only the cheap router still works. A brain named with `--router`/`--model` must
/// load, so a typo in a path is never hidden.
fn load(
    brain: Brain,
    (router_src, gpt_src): (&ModelSource, &ModelSource),
    explicit: (bool, bool),
    threshold: f32,
) -> Result<(Box<dyn Interpreter>, String), String> {
    match brain {
        Brain::Router => load_router(router_src, threshold)
            .map(|r| (r, embedded::describe(Some(router_src), None))),
        Brain::Gpt => {
            load_gpt(gpt_src, threshold).map(|g| (g, embedded::describe(None, Some(gpt_src))))
        }
        Brain::Auto => {
            let router = load_router(router_src, threshold);
            let gpt = load_gpt(gpt_src, threshold);
            match (router, gpt) {
                (Ok(r), Ok(g)) => Ok((
                    Box::new(RoutedInterpreter::new(r, g, threshold)) as Box<dyn Interpreter>,
                    embedded::describe(Some(router_src), Some(gpt_src)),
                )),
                (Err(e), _) if explicit.0 => Err(e),
                (_, Err(e)) if explicit.1 => Err(e),
                (Ok(r), Err(_)) => Ok((r, embedded::describe(Some(router_src), None))),
                (Err(_), Ok(g)) => Ok((g, embedded::describe(None, Some(gpt_src)))),
                (Err(r), Err(g)) => Err(format!("no brain to load.\n  router: {r}\n  GPT: {g}")),
            }
        }
    }
}

/// Switch the terminal to the alternate screen (a clean fixed page that is thrown away on exit, so
/// the real terminal and its scrollback are untouched) and turn on mouse reporting so the wheel can
/// scroll the conversation. Dropping it turns both off again and restores the terminal, even on a
/// panic (the drop runs while the stack unwinds). Unix only, like the frame itself.
#[cfg(unix)]
struct AltScreen;

#[cfg(unix)]
impl AltScreen {
    fn enter() -> Self {
        // ?1049h: alternate screen. ?1000h + ?1006h: mouse reporting (SGR) for the wheel and
        // clicks; ?1002h adds moves while a button is held, so Cyore can select text itself (the
        // terminal no longer can) and copy it. Then clear and home for a blank page.
        print!("\x1b[?1049h\x1b[?1000h\x1b[?1002h\x1b[?1006h\x1b[2J\x1b[H");
        let _ = io::stdout().flush();
        AltScreen
    }
}

#[cfg(unix)]
impl Drop for AltScreen {
    fn drop(&mut self) {
        // Mouse off, leave the alternate screen (restoring the real one), show the cursor.
        print!("\x1b[?1006l\x1b[?1002l\x1b[?1000l\x1b[?1049l\x1b[?25h");
        let _ = io::stdout().flush();
    }
}

/// Run the interactive session on the alternate screen as a full-screen frame. Starts a background
/// thread that checks GitHub once for a newer release (silent on failure) and shows it as an
/// indicator in the input box when it arrives. Unix only.
#[cfg(unix)]
fn run_fullscreen(agent: &mut Agent, banner: &str) -> io::Result<()> {
    use std::sync::{Arc, Mutex};
    let updates: agent::frame::Updates = Arc::new(Mutex::new(None));
    let background = Arc::clone(&updates);
    std::thread::spawn(move || {
        if let Some(latest) = agent::upgrade::check_latest()
            && let Ok(mut slot) = background.lock()
        {
            *slot = Some(latest);
        }
    });
    let _screen = AltScreen::enter();
    agent.run_framed(banner, updates)
}

/// The frame is Unix-only; elsewhere `settings_fullscreen()` is always false, so this is never
/// reached, but it keeps the call site compiling.
#[cfg(not(unix))]
fn run_fullscreen(_agent: &mut Agent, _banner: &str) -> io::Result<()> {
    unreachable!("the full-screen frame is only built on Unix")
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    // `cyore --version` and `cyore upgrade` (add-easy-install): only as the whole command line,
    // so `cyore upgrade firefox` stays an ordinary request.
    match args
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>()
        .as_slice()
    {
        ["--version" | "-V"] => {
            println!("cyore {}", agent::upgrade::VERSION);
            return ExitCode::SUCCESS;
        }
        ["upgrade"] | ["--upgrade"] => {
            let stdin = io::stdin();
            return match agent::upgrade::run(&mut stdin.lock(), &mut io::stdout()) {
                Ok(()) => ExitCode::SUCCESS,
                Err(message) => {
                    eprintln!("error: {message}");
                    ExitCode::FAILURE
                }
            };
        }
        _ => {}
    }
    let options = match parse(&args) {
        Ok(Some(o)) => o,
        Ok(None) => {
            // What is built in (a brain that is not is loaded from its directory at start).
            let router = embedded::router().map(|_| ModelSource::Embedded);
            let gpt = embedded::embedded().map(|_| ModelSource::Embedded);
            println!(
                "{USAGE}\n\nBuilt in: {}",
                embedded::describe(router.as_ref(), gpt.as_ref())
            );
            return ExitCode::SUCCESS;
        }
        Err(message) => {
            eprintln!("error: {message}\n\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    // `--shell-init zsh|bash`: print the Ctrl+G key binding (no model needed).
    if let Some(shell) = &options.shell_init {
        return match shell.as_str() {
            "zsh" => {
                print!("{ZSH_INIT}");
                ExitCode::SUCCESS
            }
            "bash" => {
                print!("{BASH_INIT}");
                ExitCode::SUCCESS
            }
            other => {
                eprintln!("error: --shell-init: unknown shell '{other}' (use zsh or bash)");
                ExitCode::from(2)
            }
        };
    }
    // Stage 4: each brain from its flag's directory, else built in, else its default directory.
    let (router_src, gpt_src) = sources(options.router.as_deref(), options.model.as_deref());
    let explicit = (options.router.is_some(), options.model.is_some());
    let (interpreter, brain_info) = match load(
        options.brain,
        (&router_src, &gpt_src),
        explicit,
        options.threshold,
    ) {
        Ok(loaded) => loaded,
        Err(message) => {
            eprintln!("error: {message}");
            return ExitCode::FAILURE;
        }
    };
    let runner = ProcessRunner::default();
    let settings = Settings {
        timeout: Duration::from_secs(options.timeout),
        dry_run: options.dry_run,
        home: std::env::var("HOME").ok(),
        shortcuts_file: options.shortcuts.clone().or_else(default_shortcuts_file),
        skills_file: options.skills.clone().or_else(default_skills_file),
        notes_dir: options.notes.clone().or_else(default_notes_dir),
        findings_dir: options.findings.clone().or_else(default_findings_dir),
        rules_file: options.rules.clone().or_else(default_rules_file),
        scope_file: options.scope.clone().or_else(default_scope_file),
        windows: cfg!(windows),
        // `cd` starts from where cyore was started; "." if that folder is gone.
        cwd: std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")),
        // Colour only for a person at a terminal, and never when NO_COLOR is set (no-color.org).
        color: io::stdout().is_terminal()
            && std::env::var_os("NO_COLOR").is_none_or(|v| v.is_empty()),
        // At a terminal, wrap to its width, asked again before every request (it can be
        // resized). Piped output is never wrapped, so other programs get whole lines.
        width: if io::stdout().is_terminal() {
            None
        } else {
            Some(0)
        },
        // Arrow keys, history and Tab need a real terminal on both sides (and Unix).
        line_editor: cfg!(unix) && io::stdin().is_terminal() && io::stdout().is_terminal(),
        // The full-screen viewport needs the same (a real terminal on both sides, Unix): there it
        // runs as a bordered, scrollable frame (add-fullscreen-viewport).
        fullscreen: cfg!(unix) && io::stdin().is_terminal() && io::stdout().is_terminal(),
        // ↑ and ↓ reach requests from earlier sessions (~/.config/cyore/history).
        history_file: agent::history::default_file(),
        brain_info: brain_info.clone(),
        // Conversations are saved for an interactive session (add-conversation-context), never
        // for a one-off request or a dry run (which saves nothing).
        conversations: (options.request.is_empty()
            && io::stdin().is_terminal()
            && !options.dry_run)
            .then(agent::conversation::default_dir)
            .flatten(),
        continue_last: options.continue_last,
    };
    let mut agent = Agent::new(interpreter, &runner, settings);
    // `--suggest` (the Ctrl+G key): only the command line, or the reason, on stdout; nothing
    // runs and no warnings, so the shell can put the output straight on the prompt line.
    if options.suggest {
        return match agent.suggest(&options.request.join(" ")) {
            Ok(line) => {
                println!("{line}");
                ExitCode::SUCCESS
            }
            Err(why) => {
                println!("{why}");
                ExitCode::FAILURE
            }
        };
    }
    for warning in agent.warnings() {
        eprintln!("warning: {warning}");
    }

    let stdin = io::stdin();
    let mut input = stdin.lock();
    let mut out = io::stdout().lock();
    let result = if options.request.is_empty() {
        let banner = agent.banner(&brain_info);
        // The full-screen frame runs on the alternate screen on Unix at a terminal (same test as
        // the line editor); otherwise fall back to the plain streamed-line interactive loop.
        if agent.settings_fullscreen() {
            run_fullscreen(&mut agent, &banner).map(|_| true)
        } else {
            let interactive = io::stdin().is_terminal();
            if interactive {
                let _ = write!(out, "{banner}");
            }
            agent
                .run_interactive(&mut input, &mut out, interactive)
                .map(|_| true)
        }
    } else {
        agent
            .handle(&options.request.join(" "), &mut input, &mut out)
            .map(|report| !report.failed)
    };
    match result {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(words: &[&str]) -> Vec<String> {
        words.iter().map(|w| w.to_string()).collect()
    }

    #[test]
    fn test_brain_flag() {
        // auto is the default; router and gpt pick one brain; the old names are a usage error.
        let o = parse(&args(&["--dry-run", "uptime"])).unwrap().unwrap();
        assert_eq!(o.brain, Brain::Auto);
        for (name, brain) in [
            ("auto", Brain::Auto),
            ("router", Brain::Router),
            ("gpt", Brain::Gpt),
        ] {
            let o = parse(&args(&["--brain", name, "uptime"])).unwrap().unwrap();
            assert_eq!(o.brain, brain);
            assert_eq!(o.request, ["uptime"]);
        }
        for old in ["joint", "transformer", "llama"] {
            let err = parse(&args(&["--brain", old])).err().unwrap();
            assert!(err.contains("auto, router or gpt"), "{err}");
        }
        let o = parse(&args(&["--router", "/tmp/r", "--model", "/tmp/g"]))
            .unwrap()
            .unwrap();
        assert_eq!(o.router.as_deref(), Some(Path::new("/tmp/r")));
        assert_eq!(o.model.as_deref(), Some(Path::new("/tmp/g")));
    }

    #[test]
    fn test_named_brain_must_load() {
        // A missing directory given with --router is an error, not a silent fallback.
        let missing = ModelSource::Dir("/nonexistent/router".into());
        let gpt = ModelSource::Dir("/nonexistent/gpt".into());
        let err = load(Brain::Auto, (&missing, &gpt), (true, false), 0.7)
            .err()
            .unwrap();
        assert!(err.contains("make router-train"), "{err}");
        let err = load(Brain::Auto, (&missing, &gpt), (false, false), 0.7)
            .err()
            .unwrap();
        assert!(
            err.contains("no brain") && err.contains("make gpt-train"),
            "{err}"
        );
    }
}
