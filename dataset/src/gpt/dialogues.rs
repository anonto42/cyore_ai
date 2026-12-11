// Multi-turn transcripts (add-conversation-context): conversations, so the GPT learns to read the
// earlier turns it is given before a request.
//
//   follow-ups  the second request only makes sense with the first:
//               <|user|>show the files in kemo<|cyore|><|cmd|>ls -la kemo<|/cmd|><|end|>
//               <|user|>what about pirad<|cyore|><|cmd|>ls -la pirad<|/cmd|><|end|>
//   chains      two or three unrelated turns: the history must not change an unrelated answer.
//
// The new name in a follow-up is made up (names.rs), so the model learns to take the command
// from the earlier turn and the name from the new request, not to memorise either. Dev uses
// follow-up phrasings never trained on.

use crate::gpt::corpus::{CMD, CMD_END, CYORE, CommandExample, END, USER};
use crate::gpt::names;
use crate::random::Rng;

/// Ways to ask for the last command again with another name (`{v}`), for training.
pub const FOLLOW_UPS_TRAIN: &[&str] = &[
    "what about {v}",
    "what about {v}?",
    "now the same for {v}",
    "and {v}?",
    "same for {v}",
    "do the same for {v}",
    "how about {v}",
    "now {v}",
    "the same with {v}",
    "again for {v}",
    "and for {v}",
    "now do it for {v}",
];

/// Held-out follow-up phrasings: dev only.
pub const FOLLOW_UPS_DEV: &[&str] = &[
    "try {v} instead",
    "repeat that for {v}",
    "same thing but with {v}",
];

fn turn(request: &str, reply: &str) -> String {
    format!("{USER}{}{CYORE}{reply}{END}", request.trim())
}

/// A follow-up conversation from `e`: its request and command, then `phrasing` with a made-up
/// name of the same kind and the command with that name. `None` when `e` does not have exactly
/// one name that appears as a whole word in its command.
pub fn follow_up(e: &CommandExample, phrasing: &str, rng: &mut Rng) -> Option<String> {
    let command = e.command.as_ref()?;
    let [(kind, old)] = e.slots.as_slice() else {
        return None;
    };
    let new = names::fresh(kind, rng).filter(|n| n != old)?;
    let next = names::replace_name(command, old, &new, None);
    if &next == command {
        return None;
    }
    Some(format!(
        "{}{}",
        turn(&e.text, &format!("{CMD}{command}{CMD_END}")),
        turn(
            &phrasing.replace("{v}", &new),
            &format!("{CMD}{next}{CMD_END}")
        )
    ))
}

/// `count` follow-ups from `examples`, with `phrasings`.
pub fn follow_ups(
    examples: &[CommandExample],
    phrasings: &[&str],
    count: usize,
    rng: &mut Rng,
) -> Vec<String> {
    let usable: Vec<&CommandExample> = examples
        .iter()
        .filter(|e| e.command.is_some() && e.slots.len() == 1)
        .collect();
    let mut out = Vec::with_capacity(count);
    if usable.is_empty() {
        return out;
    }
    // Some draws are skipped (a name that cannot be swapped): stop after enough tries.
    for _ in 0..count * 3 {
        if out.len() == count {
            break;
        }
        let e = usable[rng.below(usable.len())];
        let phrasing = *rng.choose(phrasings);
        out.extend(follow_up(e, phrasing, rng));
    }
    out
}

/// Single-turn transcripts short enough to sit in a conversation (long answers, such as the
/// Rust examples, would leave little room for the turns around them).
const MAX_CHAIN_TURN: usize = 400;

/// `count` conversations of two or three unrelated turns drawn from `singles`.
pub fn chains(singles: &[String], count: usize, rng: &mut Rng) -> Vec<String> {
    let usable: Vec<&String> = singles
        .iter()
        .filter(|t| {
            t.starts_with(USER) && t.len() <= MAX_CHAIN_TURN && t.matches(USER).count() == 1
        })
        .collect();
    if usable.len() < 3 {
        return Vec::new();
    }
    (0..count)
        .map(|_| {
            let turns = 2 + rng.below(2);
            (0..turns)
                .map(|_| usable[rng.below(usable.len())].as_str())
                .collect::<String>()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example(text: &str, command: &str, kind: &str, value: &str) -> CommandExample {
        CommandExample {
            text: text.into(),
            intent: "list_files".into(),
            command: Some(command.into()),
            slots: vec![(kind.into(), value.into())],
        }
    }

    #[test]
    fn test_follow_up_carries_the_command_with_the_new_name() {
        let mut rng = Rng::new(3);
        let e = example("show the files in src", "ls -la src", "dir", "src");
        let t = follow_up(&e, "what about {v}", &mut rng).unwrap();
        let parts: Vec<&str> = t.split(USER).collect();
        assert_eq!(parts.len(), 3, "two turns: {t}");
        assert!(parts[1].starts_with("show the files in src<|cyore|><|cmd|>ls -la src<|/cmd|>"));
        // The second command is the first with the second request's (made-up) name.
        let request = parts[2].split(CYORE).next().unwrap();
        let name = request.strip_prefix("what about ").unwrap();
        assert_ne!(name, "src");
        assert!(
            parts[2].contains(&format!("{CMD}ls -la {name}{CMD_END}")),
            "{t}"
        );
        // No single name: no follow-up.
        let none = CommandExample {
            slots: vec![],
            ..e.clone()
        };
        assert_eq!(follow_up(&none, "what about {v}", &mut rng), None);
    }

    #[test]
    fn test_chains_join_short_single_turns() {
        let mut rng = Rng::new(1);
        let singles: Vec<String> = ["a", "b", "c", "d"]
            .iter()
            .map(|r| turn(r, "<|cmd|>ls<|/cmd|>"))
            .collect();
        let long = turn("long", &"x".repeat(MAX_CHAIN_TURN));
        let all: Vec<String> = singles.iter().cloned().chain([long]).collect();
        for c in chains(&all, 20, &mut rng) {
            let n = c.matches(USER).count();
            assert!((2..=3).contains(&n), "{c}");
            assert!(!c.contains("long"), "long answers stay out: {c}");
        }
    }

    #[test]
    fn test_dev_phrasings_are_held_out() {
        for p in FOLLOW_UPS_DEV {
            assert!(!FOLLOW_UPS_TRAIN.contains(p));
        }
    }
}
