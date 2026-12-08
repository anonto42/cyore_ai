// `cyore`: the Stage 3 agent. Type what you want in plain English; Cyore proposes a command,
// shows it, and runs it only if you answer "y". See agent/README.md.

use std::io::{self, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;

use agent::agent::{Agent, Settings};
use agent::embedded::{self, Brain, ModelSource};
use agent::runner::ProcessRunner;
use agent::tools::{FallbackInterpreter, Interpreter, ModelInterpreter, TransformerInterpreter};
use intent::predict::{DEFAULT_THRESHOLD, Predictor};
use intent::seq2seq::Seq2SeqPredictor;

const USAGE: &str = "\
Cyore: plain English in, terminal commands out. Nothing runs until you answer \"y\".

Usage:
  cyore [OPTIONS]              interactive: type requests, `help` for tools, `quit` to leave
  cyore [OPTIONS] <request...> one request, then exit (options go before the request)
  cyore upgrade                update to the latest release (asks y; checks the checksum)
  cyore --version              print the version

Options:
  --brain NAME       Which of Cyore's own models reads requests: transformer (default, the
                     tiny seq2seq transformer) or joint (the BiGRU model, refuses more)
  --model DIR        Load the brain's model from this directory instead of the one built in
                     (without a built-in model: data/models/intent or data/models/seq2seq)
  --threshold P      Minimum model confidence, 0..1        [default: 0.7]
  --timeout SECS     Kill a command after this many seconds [default: 10]
  --dry-run          Show commands but never run them (shortcuts and learned tools are not saved)
  --suggest          Print the checked command for your own shell and exit; runs nothing
  --shell-init SHELL Print the Ctrl+G key binding for zsh or bash:
                     eval \"$(cyore --shell-init zsh)\" in ~/.zshrc
  --shortcuts FILE   Where `teach` saves shortcuts
                     [default: $XDG_CONFIG_HOME/cyore/shortcuts.txt or ~/.config/cyore/shortcuts.txt]
  --skills FILE      Where `learn` saves learned tools and their taught forms
                     [default: skills.txt in the same folder]
  --notes DIR        Where `remember` saves notes and `recall` searches
                     [default: notes/ in the same folder]
  --help             Show this message";

struct Options {
    brain: Brain,
    model: Option<PathBuf>,
    threshold: f32,
    timeout: u64,
    dry_run: bool,
    shortcuts: Option<PathBuf>,
    /// Where `learn` saves learned tools.
    skills: Option<PathBuf>,
    /// The folder where `remember` saves notes (notes.rs).
    notes: Option<PathBuf>,
    /// `--suggest`: print the checked command for the user's own shell, run nothing.
    suggest: bool,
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

fn parse(args: &[String]) -> Result<Option<Options>, String> {
    let mut o = Options {
        brain: Brain::Transformer,
        model: None,
        threshold: DEFAULT_THRESHOLD,
        timeout: 10,
        dry_run: false,
        shortcuts: None,
        skills: None,
        notes: None,
        suggest: false,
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
            "--suggest" => o.suggest = true,
            "--shell-init" => {
                o.shell_init = Some(
                    iter.next()
                        .ok_or_else(|| "--shell-init needs a shell: zsh or bash".to_string())?
                        .to_string(),
                )
            }
            "--model" | "--threshold" | "--timeout" | "--shortcuts" | "--skills" | "--notes"
            | "--brain" => {
                let value = iter.next().ok_or_else(|| format!("{arg} needs a value"))?;
                let bad = || format!("{arg}: invalid value '{value}'");
                match arg.as_str() {
                    "--model" => o.model = Some(PathBuf::from(value)),
                    "--brain" => {
                        o.brain = Brain::parse(value).ok_or_else(|| {
                            format!("--brain: unknown brain '{value}' (use joint or transformer)")
                        })?
                    }
                    "--shortcuts" => o.shortcuts = Some(PathBuf::from(value)),
                    "--skills" => o.skills = Some(PathBuf::from(value)),
                    "--notes" => o.notes = Some(PathBuf::from(value)),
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

/// Load one brain from the model built into cyore or from a directory.
fn load(
    brain: Brain,
    source: &ModelSource,
    threshold: f32,
) -> Result<Box<dyn Interpreter>, String> {
    match (brain, source, brain.embedded()) {
        (_, ModelSource::Embedded, None) => Err("no embedded model".to_string()),
        (Brain::Joint, ModelSource::Embedded, Some((weights, meta))) => {
            Predictor::from_static(weights, meta).map(|predictor| {
                Box::new(ModelInterpreter {
                    predictor,
                    threshold,
                }) as Box<dyn Interpreter>
            })
        }
        (Brain::Joint, ModelSource::Dir(dir), _) => Predictor::load(dir).map(|predictor| {
            Box::new(ModelInterpreter {
                predictor,
                threshold,
            }) as Box<dyn Interpreter>
        }),
        (Brain::Transformer, ModelSource::Embedded, Some((weights, meta))) => {
            Seq2SeqPredictor::from_static(weights, meta).map(|predictor| {
                Box::new(TransformerInterpreter {
                    predictor,
                    threshold,
                }) as Box<dyn Interpreter>
            })
        }
        (Brain::Transformer, ModelSource::Dir(dir), _) => {
            Seq2SeqPredictor::load(dir).map(|predictor| {
                Box::new(TransformerInterpreter {
                    predictor,
                    threshold,
                }) as Box<dyn Interpreter>
            })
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
        // ?1049h: alternate screen. ?1000h + ?1006h: mouse reporting (SGR) for the wheel. Then
        // clear and home so the frame starts from a blank page.
        print!("\x1b[?1049h\x1b[?1000h\x1b[?1006h\x1b[2J\x1b[H");
        let _ = io::stdout().flush();
        AltScreen
    }
}

#[cfg(unix)]
impl Drop for AltScreen {
    fn drop(&mut self) {
        // Mouse off, leave the alternate screen (restoring the real one), show the cursor.
        print!("\x1b[?1006l\x1b[?1000l\x1b[?1049l\x1b[?25h");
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
            let describe = |brain: Brain| {
                let source = embedded::choose(
                    None,
                    brain.embedded().is_some(),
                    Path::new(brain.default_dir()),
                );
                embedded::describe(&source, brain)
            };
            println!(
                "{USAGE}\n\nThis build uses: {}; --brain joint: {}",
                describe(Brain::Transformer),
                describe(Brain::Joint)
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
    // Stage 4: --model DIR, else the brain's int8 model built into this binary, else its
    // default directory on disk.
    let brain = options.brain;
    let source = embedded::choose(
        options.model.as_deref(),
        brain.embedded().is_some(),
        Path::new(brain.default_dir()),
    );
    let threshold = options.threshold;
    // With both brains built in (and no --model), the other brain answers when the chosen one
    // cannot make a command (FallbackInterpreter, add-brain-fallback).
    let other = match brain {
        Brain::Transformer => Brain::Joint,
        Brain::Joint => Brain::Transformer,
    };
    let loaded =
        load(brain, &source, threshold).and_then(|primary| match (&source, other.embedded()) {
            (ModelSource::Embedded, Some(_)) => {
                let secondary = load(other, &ModelSource::Embedded, threshold)?;
                Ok(Box::new(FallbackInterpreter {
                    primary,
                    secondary,
                    secondary_name: other.name(),
                }) as Box<dyn Interpreter>)
            }
            _ => Ok(primary),
        });
    let interpreter = match loaded {
        Ok(interpreter) => interpreter,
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
        brain_info: embedded::describe(&source, brain),
        brain,
        threshold,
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
        let banner = agent.banner(&embedded::describe(&source, brain));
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
