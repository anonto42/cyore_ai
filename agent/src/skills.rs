// Learned tools (add-learn-tool): "learn ssh", then "teach ssh version = ssh -V".
//
// Cyore's model cannot write commands for a program it was never trained on, and Cyore must not
// widen its own allowlist. So the owner teaches it: `learn <tool>` starts learning (after reading
// about the tool on Wikipedia), and each `teach <phrase> = <command>` for that tool saves one
// **form**, an exact command shape. From then on:
//   - a request matching the phrase proposes the command (shown, run only after "y"), and
//   - the safety check (`safety::check_with`) lets the program run in exactly those forms and no
//     other, after every other rule. Programs that can run other code (shells, interpreters,
//     sudo, package managers, …) can never be learned (`safety::NEVER_LEARN`).
// The forms are saved in `skills.txt` (next to `shortcuts.txt`), whose format and parser are
// shared with the dataset generator (`dataset::learned`): `make release` trains the next model on
// them, so it understands more ways of asking.
//
// Two tools share one store: `LearnTool` (learn / learned / unlearn) and `SkillTool` (claims a
// step that matches a learned phrase). `teach` itself is `shortcuts::TeachTool`, which saves into
// this store when the command's program is a tool being learned.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::rc::Rc;

use dataset::learned::{LearnedTool, parse, render};

use crate::memory::Memory;
use crate::safety::not_learnable;
use crate::tools::{Decision, Proposal, Tool, WebTool, after_prefix, is_word};

/// The learned tools, optionally backed by a file.
pub struct SkillStore {
    tools: Vec<LearnedTool>,
    /// Where to save; `None` keeps them in memory only (tests, no home directory).
    file: Option<PathBuf>,
    /// False in dry-run mode: learned for the session, never written.
    save: bool,
}

pub type SharedSkills = Rc<RefCell<SkillStore>>;

impl SkillStore {
    /// Load `file` if it exists. Returns the store and a warning for each line it skipped.
    pub fn load(file: Option<PathBuf>, save: bool) -> (Self, Vec<String>) {
        let text = file
            .as_ref()
            .and_then(|f| fs::read_to_string(f).ok())
            .unwrap_or_default();
        let (tools, warnings) = parse(&text);
        (SkillStore { tools, file, save }, warnings)
    }

    pub fn tools(&self) -> &[LearnedTool] {
        &self.tools
    }

    pub fn is_learning(&self, name: &str) -> bool {
        self.tools.iter().any(|t| t.name == name)
    }

    /// Every taught command, for the safety check.
    pub fn forms(&self) -> Vec<String> {
        self.tools
            .iter()
            .flat_map(|t| t.forms.iter().map(|(_, command)| command.clone()))
            .collect()
    }

    /// The learned form a request uses, if any: (tool, phrase, filled command, values).
    pub fn lookup(&self, step: &str) -> Option<(String, String, String, BTreeMap<String, String>)> {
        self.tools.iter().find_map(|tool| {
            let map: BTreeMap<String, String> = tool.forms.iter().cloned().collect();
            crate::shortcuts::lookup_in(&map, step)
                .map(|(phrase, command, values)| (tool.name.clone(), phrase, command, values))
        })
    }

    pub fn saves(&self) -> bool {
        self.save && self.file.is_some()
    }

    /// Start learning `name`. False if it was already being learned.
    pub fn start(&mut self, name: &str) -> Result<bool, String> {
        if self.is_learning(name) {
            return Ok(false);
        }
        self.tools.push(LearnedTool {
            name: name.to_string(),
            forms: Vec::new(),
        });
        self.persist().map(|_| true)
    }

    /// Save a form for `name` (a tool being learned); a phrase taught again gets the new command.
    pub fn add_form(&mut self, name: &str, phrase: &str, command: &str) -> Result<(), String> {
        let Some(tool) = self.tools.iter_mut().find(|t| t.name == name) else {
            return Err(format!("I am not learning {name}"));
        };
        tool.forms.retain(|(p, _)| p != phrase);
        tool.forms.push((phrase.to_string(), command.to_string()));
        self.persist()
    }

    /// Forget `name` and all its forms. False if it was not learned.
    pub fn remove(&mut self, name: &str) -> Result<bool, String> {
        let before = self.tools.len();
        self.tools.retain(|t| t.name != name);
        if self.tools.len() == before {
            return Ok(false);
        }
        self.persist().map(|_| true)
    }

    /// Write the file atomically (temporary file, then rename), as shortcuts do.
    fn persist(&self) -> Result<(), String> {
        let (Some(file), true) = (&self.file, self.save) else {
            return Ok(());
        };
        if let Some(dir) = file.parent() {
            fs::create_dir_all(dir)
                .map_err(|e| format!("could not create {}: {e}", dir.display()))?;
        }
        let temp = file.with_extension("tmp");
        fs::write(&temp, render(&self.tools))
            .and_then(|_| fs::rename(&temp, file))
            .map_err(|e| format!("could not save {}: {e}", file.display()))
    }
}

/// "1 form", "3 forms".
pub fn count_forms(n: usize) -> String {
    if n == 1 {
        "1 form".to_string()
    } else {
        format!("{n} forms")
    }
}

/// Where `program` is installed, from `PATH`.
fn installed_at(program: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|dir| dir.join(program))
        .find(|candidate| candidate.is_file())
}

/// The tool in "learn ssh", "learn the tool ssh", "learn tool ssh", "learn to use ssh": exactly
/// one word after the lead-in, so "learn about facebook" (a research request) is not claimed.
fn learn_target(step: &str) -> Option<String> {
    let rest = after_prefix(step.trim(), "learn")?;
    let words: Vec<&str> = rest.split_whitespace().collect();
    let name = match words.as_slice() {
        [name] => *name,
        ["tool" | "to", name] => *name,
        ["the", "tool", name] | ["to", "use", name] => *name,
        _ => return None,
    };
    let name = name.trim_end_matches(['?', '!', '.']);
    (!matches!(name, "about" | "more" | "how")).then(|| name.to_string())
}

/// How to teach a tool, shown after `learn <tool>`.
fn teaching_hint(name: &str) -> String {
    format!(
        "I'm ready to learn {name}. Teach me the ways you use it, one at a time, for example:
  teach {name} version = {name} --version
  teach {name} info for {{file}} = {name} --info {{file}}
Each command is checked when you teach it, and shown with y every time it runs; {name} may run
only in the forms you teach. A {{name}} in the phrase is a value you say each time: use the
dataset's names (file, dir, host, text, pattern, program, process) so the next `make release`
trains the model on it. `learned` lists what I know; `unlearn {name}` forgets it."
    )
}

/// `learn <tool>`, `learned`, `unlearn <tool>`.
pub struct LearnTool {
    pub skills: SharedSkills,
}

impl LearnTool {
    fn learn(&self, name: &str) -> Decision {
        if let Some(why) = not_learnable(name) {
            return Decision::Say(format!("I can't learn {name}: {why}."));
        }
        let mut skills = self.skills.borrow_mut();
        let saves = skills.saves();
        let started = match skills.start(name) {
            Ok(started) => started,
            Err(e) => return Decision::Say(format!("I couldn't start learning {name}: {e}.")),
        };
        drop(skills);
        let installed = match installed_at(name) {
            Some(path) => format!("{name} is installed at {}.", path.display()),
            None => format!(
                "{name} is not installed on this computer: you can teach it now, but its commands will fail until you install it."
            ),
        };
        let session = if saves {
            ""
        } else {
            " (for this session only: nothing is saved in a dry run)"
        };
        let again = if started {
            String::new()
        } else {
            format!(" I was already learning {name}; new forms are added to the ones I know.")
        };
        let after = format!("{installed}{again}{session}\n{}", teaching_hint(name));
        // Read about it first (Lightpanda, shown, needs y), then say how to teach it.
        match WebTool::search(
            name,
            format!("learning {name}: reading about it on Wikipedia"),
        ) {
            Decision::Propose(proposal) => Decision::Report {
                proposal,
                topic: name.to_string(),
                size: crate::webtext::ReportSize::Short,
                after: Some(after),
            },
            _ => Decision::Say(after),
        }
    }

    fn list(&self) -> String {
        let skills = self.skills.borrow();
        if skills.tools().is_empty() {
            return "I haven't learned any tools yet. Type `learn <tool>` to start, e.g. learn ssh."
                .to_string();
        }
        let mut lines = Vec::new();
        for tool in skills.tools() {
            lines.push(format!(
                "{} ({})",
                tool.name,
                crate::skills::count_forms(tool.forms.len())
            ));
            for (phrase, command) in &tool.forms {
                lines.push(format!("  {phrase}  →  {command}"));
            }
        }
        lines.join("\n")
    }

    fn unlearn(&self, name: &str) -> String {
        match self.skills.borrow_mut().remove(name) {
            Ok(true) => format!("Forgot {name} and all its forms."),
            Ok(false) => format!("I haven't learned {name}."),
            Err(e) => format!("Forgot {name} for this session, but {e}."),
        }
    }
}

impl Tool for LearnTool {
    fn name(&self) -> &str {
        "learn"
    }
    fn help(&self) -> &str {
        "learn <tool>: read about a new tool, then teach me its commands (learned, unlearn <tool>)"
    }
    fn claims(&self, step: &str) -> bool {
        learn_target(step).is_some()
            || is_word(step, &["learned", "learned tools"])
            || after_prefix(step.trim(), "unlearn").is_some()
    }
    fn decide(&self, step: &str, _: &Memory) -> Decision {
        if let Some(name) = learn_target(step) {
            return self.learn(&name);
        }
        if let Some(rest) = after_prefix(step.trim(), "unlearn") {
            return Decision::Say(self.unlearn(rest.trim()));
        }
        Decision::Say(self.list())
    }
}

/// Claims a step that matches a learned phrase and proposes its command.
pub struct SkillTool {
    pub skills: SharedSkills,
}

impl Tool for SkillTool {
    fn name(&self) -> &str {
        "skill"
    }
    fn help(&self) -> &str {
        "<a learned phrase>: run a learned tool's command (you confirm it)"
    }
    fn claims(&self, step: &str) -> bool {
        self.skills.borrow().lookup(step).is_some()
    }
    fn decide(&self, step: &str, _: &Memory) -> Decision {
        match self.skills.borrow().lookup(step) {
            Some((tool, phrase, command, slots)) => Decision::Propose(Proposal {
                command,
                slots,
                why: format!("learned {tool}: \"{phrase}\""),
            }),
            None => Decision::Say("That is not a learned phrase.".to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn store() -> SharedSkills {
        Rc::new(RefCell::new(SkillStore::load(None, false).0))
    }

    #[test]
    fn test_learn_target() {
        for (step, name) in [
            ("learn ssh", "ssh"),
            ("learn the tool tree", "tree"),
            ("learn to use jq", "jq"),
            ("learn tool ssh", "ssh"),
        ] {
            assert_eq!(learn_target(step).as_deref(), Some(name), "{step}");
        }
        for step in [
            "learn about facebook",
            "learn more about rust",
            "learn",
            "learned",
        ] {
            assert_eq!(learn_target(step), None, "{step}");
        }
    }

    #[test]
    fn test_learn_refuses_never_learnable() {
        let skills = store();
        let tool = LearnTool {
            skills: skills.clone(),
        };
        match tool.decide("learn bash", &Memory::default()) {
            Decision::Say(text) => assert!(text.contains("can never be learned"), "{text}"),
            other => panic!("{other:?}"),
        }
        assert!(!skills.borrow().is_learning("bash"));
    }

    #[test]
    fn test_learn_reads_then_hints() {
        let skills = store();
        let tool = LearnTool {
            skills: skills.clone(),
        };
        match tool.decide("learn ssh", &Memory::default()) {
            Decision::Report {
                proposal, after, ..
            } => {
                assert!(
                    proposal.command.ends_with("search=ssh"),
                    "{}",
                    proposal.command
                );
                assert!(after.unwrap().contains("teach ssh version"));
            }
            other => panic!("{other:?}"),
        }
        assert!(skills.borrow().is_learning("ssh"));
        match tool.decide("learned", &Memory::default()) {
            Decision::Say(text) => assert!(text.contains("ssh (0 forms)"), "{text}"),
            other => panic!("{other:?}"),
        }
        match tool.decide("unlearn ssh", &Memory::default()) {
            Decision::Say(text) => assert!(text.contains("Forgot ssh")),
            other => panic!("{other:?}"),
        }
        assert!(!skills.borrow().is_learning("ssh"));
    }

    #[test]
    fn test_skill_tool_uses_forms() {
        let skills = store();
        skills.borrow_mut().start("ssh").unwrap();
        skills
            .borrow_mut()
            .add_form("ssh", "ssh settings for {host}", "ssh -G {host}")
            .unwrap();
        let tool = SkillTool {
            skills: skills.clone(),
        };
        assert!(tool.claims("ssh settings for myserver"));
        assert!(!tool.claims("ssh settings"));
        match tool.decide("ssh settings for myserver", &Memory::default()) {
            Decision::Propose(p) => {
                assert_eq!(p.command, "ssh -G myserver");
                assert_eq!(p.slots.get("host").map(String::as_str), Some("myserver"));
            }
            other => panic!("{other:?}"),
        }
        assert_eq!(skills.borrow().forms(), ["ssh -G {host}"]);
    }

    #[test]
    fn test_store_saves_and_loads() {
        let dir = std::env::temp_dir().join(format!("cyore-skills-{}", std::process::id()));
        let file = dir.join("skills.txt");
        let (mut s, _) = SkillStore::load(Some(file.clone()), true);
        s.start("ssh").unwrap();
        s.add_form("ssh", "ssh version", "ssh -V").unwrap();
        let (loaded, warnings) = SkillStore::load(Some(file), true);
        assert!(warnings.is_empty());
        assert_eq!(loaded.forms(), ["ssh -V"]);
        let _ = fs::remove_dir_all(dir);
    }
}
