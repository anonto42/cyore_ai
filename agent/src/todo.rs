// A personal to-do list (add-todo-list): `todo add buy milk`, `todo`, `todo done 1`.
//
// Cyore keeps it itself, in `todo.txt` next to `skills.txt`; nothing is run, so nothing needs a
// y. One item per line: `[ ] text` open, `[x] text` done (readable and editable by hand).

use std::cell::RefCell;
use std::fs;
use std::path::PathBuf;
use std::rc::Rc;

use crate::memory::Memory;
use crate::tools::{Decision, Tool};

pub type SharedTodo = Rc<RefCell<TodoList>>;

/// The most items the list keeps, so `todo.txt` stays small and readable.
pub const MAX_ITEMS: usize = 200;

#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    pub text: String,
    pub done: bool,
}

/// The list, and where it is saved (`None`, or a dry run: kept for this session only).
pub struct TodoList {
    items: Vec<Item>,
    path: Option<PathBuf>,
    save: bool,
}

impl TodoList {
    pub fn load(path: Option<PathBuf>, save: bool) -> Self {
        let text = path
            .as_ref()
            .and_then(|p| fs::read_to_string(p).ok())
            .unwrap_or_default();
        let items = text
            .lines()
            .filter_map(|line| {
                let line = line.trim();
                if let Some(rest) = line
                    .strip_prefix("[x]")
                    .or_else(|| line.strip_prefix("[X]"))
                {
                    Some(Item {
                        text: rest.trim().to_string(),
                        done: true,
                    })
                } else {
                    let rest = line.strip_prefix("[ ]").unwrap_or(line).trim();
                    (!rest.is_empty()).then(|| Item {
                        text: rest.to_string(),
                        done: false,
                    })
                }
            })
            .collect();
        TodoList { items, path, save }
    }

    pub fn items(&self) -> &[Item] {
        &self.items
    }

    /// The texts of the items not done yet, in order.
    pub fn open_items(&self) -> Vec<String> {
        self.items
            .iter()
            .filter(|i| !i.done)
            .map(|i| i.text.clone())
            .collect()
    }

    fn write(&self) -> Result<(), String> {
        let Some(path) = self.path.as_ref().filter(|_| self.save) else {
            return Ok(());
        };
        let text: String = self
            .items
            .iter()
            .map(|i| format!("[{}] {}\n", if i.done { "x" } else { " " }, i.text))
            .collect();
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        fs::write(path, text).map_err(|e| format!("could not save {}: {e}", path.display()))
    }

    /// The item `which` names: its number in the list (1 = first) or words of its text.
    fn find(&self, which: &str) -> Result<usize, String> {
        let which = which.trim().trim_start_matches('#');
        if let Ok(n) = which.parse::<usize>() {
            return if n >= 1 && n <= self.items.len() {
                Ok(n - 1)
            } else {
                Err(format!(
                    "There is no item {n}: the list has {}.",
                    self.items.len()
                ))
            };
        }
        let lower = which.to_lowercase();
        let found: Vec<usize> = (0..self.items.len())
            .filter(|&i| self.items[i].text.to_lowercase().contains(&lower))
            .collect();
        match found.as_slice() {
            [i] => Ok(*i),
            [] => Err(format!("Nothing on the list matches \"{which}\".")),
            _ => Err(format!(
                "{} items match \"{which}\": say its number (todo shows them).",
                found.len()
            )),
        }
    }

    pub fn add(&mut self, text: &str) -> Result<usize, String> {
        let text = text.trim();
        if text.is_empty() {
            return Err("What should I add? For example: todo add buy milk".to_string());
        }
        // The same open item twice is one item (add-scenarios: 240 copies of one item).
        if let Some(n) = self
            .items
            .iter()
            .position(|i| !i.done && i.text.eq_ignore_ascii_case(text))
        {
            return Err(format!(
                "\"{text}\" is already on your to-do list, as {}.",
                n + 1
            ));
        }
        if self.items.len() >= MAX_ITEMS {
            return Err(format!(
                "Your to-do list has {MAX_ITEMS} items, the most it keeps: finish or remove some first (todo clear removes the finished ones)."
            ));
        }
        self.items.push(Item {
            text: text.to_string(),
            done: false,
        });
        self.write()?;
        Ok(self.items.len())
    }

    pub fn set_done(&mut self, which: &str, done: bool) -> Result<String, String> {
        let i = self.find(which)?;
        self.items[i].done = done;
        self.write()?;
        Ok(self.items[i].text.clone())
    }

    pub fn remove(&mut self, which: &str) -> Result<String, String> {
        let i = self.find(which)?;
        let item = self.items.remove(i);
        self.write()?;
        Ok(item.text)
    }

    /// Removes the finished items; how many.
    pub fn clear_done(&mut self) -> Result<usize, String> {
        let before = self.items.len();
        self.items.retain(|i| !i.done);
        self.write()?;
        Ok(before - self.items.len())
    }

    /// The list as shown: numbered, open items with `[ ]`, finished ones with `[x]`.
    pub fn show(&self) -> String {
        if self.items.is_empty() {
            return "Your to-do list is empty. Add to it with: todo add buy milk".to_string();
        }
        let open = self.items.iter().filter(|i| !i.done).count();
        let mut text = format!(
            "Your to-do list ({open} open, {} done):",
            self.items.len() - open
        );
        for (n, item) in self.items.iter().enumerate() {
            let mark = if item.done { "x" } else { " " };
            text.push_str(&format!("\n  {}. [{mark}] {}", n + 1, item.text));
        }
        text
    }
}

/// What a request asks of the list.
#[derive(Debug, PartialEq)]
pub enum Action {
    Show,
    Add(String),
    Done(String),
    Undone(String),
    Remove(String),
    ClearDone,
    /// "do my todo list", `todo run`: the agent runs the open items it can do as steps.
    Run,
}

/// The names of the list in a sentence ("my todo list", "the to-do list", "my todos").
const LIST_NAMES: &[&str] = &[
    "my todo list",
    "my to-do list",
    "my to do list",
    "the todo list",
    "the to-do list",
    "the to do list",
    "my todo",
    "my todos",
    "my to-dos",
    "todo list",
    "to-do list",
    "my list",
];

/// `text` without a trailing "to/from/on <list name>", if it has one.
fn strip_list_name<'a>(text: &'a str, joins: &[&str]) -> Option<&'a str> {
    let lower = text.to_lowercase();
    for join in joins {
        for name in LIST_NAMES {
            let tail = format!(" {join} {name}");
            if lower.ends_with(&tail) {
                return Some(text[..text.len() - tail.len()].trim());
            }
        }
    }
    None
}

/// Reads a request about the to-do list, if it is one.
pub fn parse(step: &str) -> Option<Action> {
    let step = step.trim().trim_end_matches(['.', '!', '?']).trim();
    let lower = step.to_lowercase();
    let words: Vec<&str> = lower.split_whitespace().collect();
    // `todo …` / `todos`: the short commands.
    if let Some(rest) = ["todo", "todos", "to-do"]
        .iter()
        .find_map(|p| crate::tools::after_prefix(step, p))
    {
        let rest_lower = rest.to_lowercase();
        let arg = |verb: &str| crate::tools::after_prefix(rest, verb).map(str::to_string);
        return Some(if rest.is_empty() || rest_lower == "list" {
            Action::Show
        } else if matches!(rest_lower.as_str(), "run" | "do" | "go" | "start") {
            Action::Run
        } else if rest_lower == "clear" || rest_lower == "clear done" {
            Action::ClearDone
        } else if let Some(a) = arg("add") {
            Action::Add(a)
        } else if rest_lower == "add" {
            Action::Add(String::new())
        } else if let Some(a) = arg("done")
            .or_else(|| arg("finish"))
            .or_else(|| arg("check"))
        {
            Action::Done(a)
        } else if let Some(a) = arg("undone")
            .or_else(|| arg("undo"))
            .or_else(|| arg("reopen"))
        {
            Action::Undone(a)
        } else if let Some(a) = arg("remove")
            .or_else(|| arg("delete"))
            .or_else(|| arg("rm"))
        {
            Action::Remove(a)
        } else {
            // `todo buy milk`: anything else is an item to add.
            Action::Add(rest.to_string())
        });
    }
    // "show my todo list", "what's on my to-do list", "my todos".
    let names_list = LIST_NAMES.iter().any(|n| lower.contains(n));
    if names_list {
        let asks_to_show = LIST_NAMES.contains(&lower.as_str())
            || matches!(
                words.first().copied(),
                Some("show" | "list" | "display" | "print" | "open" | "read")
            )
            || lower.starts_with("what's on")
            || lower.starts_with("whats on")
            || lower.starts_with("what is on")
            || lower.starts_with("what do i have on");
        if asks_to_show && strip_list_name(step, &["to", "from"]).is_none() {
            return Some(Action::Show);
        }
    }
    // "do my todo list", "work through my to-do list", "run everything on my todo list".
    if names_list
        && matches!(
            words.first().copied(),
            Some("do" | "run" | "work" | "go" | "start" | "complete" | "finish")
        )
        && strip_list_name(step, &["to", "from"]).is_none()
    {
        return Some(Action::Run);
    }
    // "add buy milk to my todo list", "put call mom on my list".
    for verb in ["add", "put"] {
        if let Some(rest) = crate::tools::after_prefix(step, verb)
            && let Some(item) = strip_list_name(rest, &["to", "on", "onto"])
            && !item.is_empty()
        {
            return Some(Action::Add(item.to_string()));
        }
    }
    // "remove 2 from my todo list", "delete buy milk from the to-do list".
    for verb in ["remove", "delete", "take"] {
        if let Some(rest) = crate::tools::after_prefix(step, verb)
            && let Some(item) = strip_list_name(rest, &["from", "off"])
            && !item.is_empty()
        {
            return Some(Action::Remove(item.to_string()));
        }
    }
    // "mark 2 as done", "mark buy milk done", "mark 2 as not done".
    if let Some(rest) = crate::tools::after_prefix(step, "mark") {
        let rest = strip_list_name(rest, &["on", "in"]).unwrap_or(rest);
        let lower_rest = rest.to_lowercase();
        for (tail, done) in [
            (" as not done", false),
            (" not done", false),
            (" as undone", false),
            (" as done", true),
            (" done", true),
            (" as finished", true),
            (" finished", true),
        ] {
            if lower_rest.ends_with(tail) {
                let item = rest[..rest.len() - tail.len()].trim().to_string();
                if !item.is_empty() {
                    return Some(if done {
                        Action::Done(item)
                    } else {
                        Action::Undone(item)
                    });
                }
            }
        }
    }
    // "clear the finished items from my todo list".
    if names_list
        && words.first() == Some(&"clear")
        && (lower.contains("done") || lower.contains("finished") || lower.contains("completed"))
    {
        return Some(Action::ClearDone);
    }
    None
}

/// `todo`, `todo add <text>`, `todo done <n>`, … and the same in plain words.
pub struct TodoTool {
    pub todo: SharedTodo,
}

impl Tool for TodoTool {
    fn name(&self) -> &str {
        "todo"
    }
    fn help(&self) -> &str {
        "todo [add <text> | done <n> | remove <n> | clear]: your to-do list (also \"add milk to my todo list\")"
    }
    fn claims(&self, step: &str) -> bool {
        parse(step).is_some()
    }
    fn decide(&self, step: &str, _: &Memory) -> Decision {
        let Some(action) = parse(step) else {
            return Decision::Say(self.todo.borrow().show());
        };
        let mut list = self.todo.borrow_mut();
        let dry = if list.save && list.path.is_some() {
            ""
        } else {
            " (for this session: not saved)"
        };
        let said = match action {
            Action::Show => Ok(list.show()),
            Action::Add(text) => list
                .add(&text)
                .map(|n| format!("Added to your to-do list as {n}: {text}{dry}.")),
            Action::Done(which) => list
                .set_done(&which, true)
                .map(|text| format!("Done: {text}{dry}.")),
            Action::Undone(which) => list
                .set_done(&which, false)
                .map(|text| format!("Open again: {text}{dry}.")),
            Action::Remove(which) => list
                .remove(&which)
                .map(|text| format!("Removed from your to-do list: {text}{dry}.")),
            // The agent runs the list before any tool sees the request; here only if it could not.
            Action::Run => Ok("Say \"do my todo list\" on its own to work through it.".to_string()),
            Action::ClearDone => list.clear_done().map(|n| match n {
                0 => "Nothing on the list is done yet.".to_string(),
                n => format!("Cleared {n} finished item(s){dry}."),
            }),
        };
        Decision::Say(said.unwrap_or_else(|e| e))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse() {
        let cases = [
            ("todo", Action::Show),
            ("todos", Action::Show),
            ("show my todo list", Action::Show),
            ("what's on my to-do list?", Action::Show),
            ("my todos", Action::Show),
            ("todo add buy milk", Action::Add("buy milk".into())),
            ("todo call mom", Action::Add("call mom".into())),
            (
                "add buy milk to my todo list",
                Action::Add("buy milk".into()),
            ),
            ("put call mom on my list", Action::Add("call mom".into())),
            ("todo done 2", Action::Done("2".into())),
            ("mark 2 as done", Action::Done("2".into())),
            ("mark buy milk done", Action::Done("buy milk".into())),
            ("mark 1 as not done", Action::Undone("1".into())),
            ("todo remove 1", Action::Remove("1".into())),
            (
                "remove buy milk from my todo list",
                Action::Remove("buy milk".into()),
            ),
            ("todo clear", Action::ClearDone),
            ("todo run", Action::Run),
            ("do my todo list", Action::Run),
            ("work through my to-do list", Action::Run),
        ];
        for (step, want) in cases {
            assert_eq!(parse(step), Some(want), "{step}");
        }
        for step in [
            "remove notes.txt",
            "show the files",
            "add a user",
            "mark my words",
            "show disk space",
        ] {
            assert_eq!(parse(step), None, "{step}");
        }
    }

    #[test]
    fn test_list_is_saved_and_loaded() {
        let dir = std::env::temp_dir().join(format!("cyore-todo-{}", std::process::id()));
        let path = dir.join("todo.txt");
        let _ = fs::remove_file(&path);
        let mut list = TodoList::load(Some(path.clone()), true);
        assert_eq!(list.add("buy milk"), Ok(1));
        assert_eq!(list.add("call mom"), Ok(2));
        assert_eq!(list.set_done("milk", true), Ok("buy milk".into()));
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            "[x] buy milk\n[ ] call mom\n"
        );
        let mut again = TodoList::load(Some(path.clone()), true);
        assert_eq!(again.items().len(), 2);
        assert!(again.items()[0].done);
        assert!(again.find("5").is_err());
        // The same open item again, or nothing, is not added.
        assert!(again.add("Call Mom").unwrap_err().contains("already"));
        assert!(again.add("  ").is_err());
        assert_eq!(again.clear_done(), Ok(1));
        assert_eq!(again.remove("1"), Ok("call mom".into()));
        assert!(again.show().contains("empty"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_dry_run_is_not_saved() {
        let dir = std::env::temp_dir().join(format!("cyore-todo-dry-{}", std::process::id()));
        let path = dir.join("todo.txt");
        let tool = TodoTool {
            todo: Rc::new(RefCell::new(TodoList::load(Some(path.clone()), false))),
        };
        match tool.decide("todo add buy milk", &Memory::default()) {
            Decision::Say(text) => assert!(text.contains("not saved"), "{text}"),
            _ => panic!("expected words"),
        }
        assert!(!path.exists());
    }

    #[test]
    fn test_no_dataset_sentence_is_a_todo() {
        use dataset::catalog::{INTENTS, POOLS};
        use dataset::grammar::expand;
        let mut wrong = Vec::new();
        for intent in INTENTS {
            let mut sentences: Vec<String> = intent.dev.iter().map(|s| s.to_string()).collect();
            for line in intent.phrasings {
                let body = line
                    .strip_prefix("do: ")
                    .or_else(|| line.strip_prefix("ask: "))
                    .unwrap_or(line);
                sentences.extend(expand(body).unwrap());
            }
            for mut sentence in sentences {
                for pool in POOLS {
                    sentence = sentence.replace(&format!("{{{}}}", pool.name), pool.train[0]);
                }
                if parse(&sentence).is_some() {
                    wrong.push(format!("{}: {sentence}", intent.name));
                }
            }
        }
        wrong.dedup();
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }
}
