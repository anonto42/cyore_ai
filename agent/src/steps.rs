// Perceive: split one request into steps (design.md, decision 6).
// "show disk space and then list the files" → ["show disk space", "list the files"]
// Splits at `;` and at the whole word "then"; an "and" or a comma right before "then" goes too.

pub fn split_steps(request: &str) -> Vec<String> {
    let mut steps = Vec::new();
    for part in request.split(';') {
        let mut current: Vec<&str> = Vec::new();
        for word in part.split_whitespace() {
            // "… and save it to x.txt": saving is its own step (add-save-output).
            let save_step = word.eq_ignore_ascii_case("save")
                && current.len() > 1
                && current
                    .last()
                    .is_some_and(|w| w.eq_ignore_ascii_case("and"));
            if save_step {
                current.pop();
                push(&mut steps, &current);
                current.clear();
                current.push(word);
                continue;
            }
            if word.eq_ignore_ascii_case("then") {
                // Drop a connecting "and" ("… and then …") and a trailing comma ("…, then …").
                if current
                    .last()
                    .is_some_and(|w| w.eq_ignore_ascii_case("and"))
                {
                    current.pop();
                }
                if let Some(last) = current.last_mut() {
                    *last = last.trim_end_matches(',');
                }
                push(&mut steps, &current);
                current.clear();
            } else {
                current.push(word);
            }
        }
        push(&mut steps, &current);
    }
    steps
}

/// "1. show disk space 2. list the files", "1) … 2) …": the items of a numbered list
/// (add-multi-task), if `step` is one (it starts with `1.` or `1)` and has a `2.` or `2)`).
pub fn numbered(step: &str) -> Option<Vec<String>> {
    let words: Vec<&str> = step.split_whitespace().collect();
    let marker = |w: &str, n: usize| w == format!("{n}.") || w == format!("{n})");
    if !words.first().is_some_and(|w| marker(w, 1)) {
        return None;
    }
    let mut items: Vec<String> = Vec::new();
    let mut current: Vec<&str> = Vec::new();
    let mut next = 2;
    for word in &words[1..] {
        if marker(word, next) {
            items.push(current.join(" ").trim_end_matches([',', ';']).to_string());
            current.clear();
            next += 1;
        } else {
            current.push(word);
        }
    }
    items.push(current.join(" ").trim_end_matches([',', ';']).to_string());
    items.retain(|i| !i.trim().is_empty());
    (next > 2 && items.len() > 1).then_some(items)
}

/// The parts of `step` at the words that may join two tasks ("and", "also", "plus", "after
/// that", a comma), with a leading "first" left out: candidates only; the agent splits there
/// only when every part is a request of its own (add-multi-task).
pub fn task_parts(step: &str) -> Vec<String> {
    let mut words: Vec<&str> = step.split_whitespace().collect();
    if words
        .first()
        .is_some_and(|w| w.trim_end_matches(',').eq_ignore_ascii_case("first"))
    {
        words.remove(0);
    }
    let mut parts: Vec<String> = Vec::new();
    let mut current: Vec<&str> = Vec::new();
    let mut i = 0;
    while i < words.len() {
        let word = words[i];
        let lower = word.to_ascii_lowercase();
        let after_that = lower == "after"
            && words
                .get(i + 1)
                .is_some_and(|w| w.trim_end_matches(',').eq_ignore_ascii_case("that"));
        if after_that || matches!(lower.as_str(), "and" | "also" | "plus" | "afterwards") {
            if !current.is_empty() {
                parts.push(current.join(" "));
                current.clear();
            }
            i += if after_that { 2 } else { 1 };
            continue;
        }
        if let Some(bare) = word.strip_suffix(',') {
            current.push(bare);
            parts.push(current.join(" "));
            current.clear();
        } else {
            current.push(word);
        }
        i += 1;
    }
    if !current.is_empty() {
        parts.push(current.join(" "));
    }
    parts
        .into_iter()
        .map(|p| p.trim().to_string())
        .filter(|p| !p.is_empty())
        .collect()
}

/// "show the size of src, docs and target" → its parts ["show the size of src", "docs",
/// "target"] as one request per value: ["show the size of src", "show the size of docs",
/// "show the size of target"] (add-multi-task). Only when the first part is a request of two
/// or more words and every other part is one word, which takes the place of its last word.
/// Candidates only: the agent uses them when each is a request it is sure of.
pub fn with_values(parts: &[String]) -> Option<Vec<String>> {
    let (first, values) = parts.split_first()?;
    let words: Vec<&str> = first.split_whitespace().collect();
    if words.len() < 2 || values.is_empty() {
        return None;
    }
    if values.iter().any(|v| v.split_whitespace().count() != 1) {
        return None;
    }
    let head = words[..words.len() - 1].join(" ");
    let mut out = vec![first.clone()];
    out.extend(values.iter().map(|v| format!("{head} {}", v.trim())));
    Some(out)
}

fn push(steps: &mut Vec<String>, words: &[&str]) {
    let step = words.join(" ");
    let step = step.trim().trim_end_matches(',').trim();
    if !step.is_empty() {
        steps.push(step.to_string());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_and_save_is_a_step() {
        assert_eq!(
            split_steps("give me a report about rust and save it to rust.txt"),
            ["give me a report about rust", "save it to rust.txt"]
        );
        assert_eq!(split_steps("save it to a.txt"), ["save it to a.txt"]);
    }

    #[test]
    fn test_single_step() {
        assert_eq!(split_steps("show my files"), ["show my files"]);
    }

    #[test]
    fn test_then_variants() {
        assert_eq!(
            split_steps("show disk space and then list the files"),
            ["show disk space", "list the files"]
        );
        assert_eq!(
            split_steps("show disk space, then list the files"),
            ["show disk space", "list the files"]
        );
        assert_eq!(split_steps("pwd THEN ls"), ["pwd", "ls"]);
        assert_eq!(split_steps("pwd then ls then date"), ["pwd", "ls", "date"]);
    }

    #[test]
    fn test_semicolon() {
        assert_eq!(split_steps("pwd; ls ;date"), ["pwd", "ls", "date"]);
    }

    #[test]
    fn test_whole_words_only() {
        assert_eq!(split_steps("strengthen athena"), ["strengthen athena"]);
    }

    #[test]
    fn test_empty_steps_dropped() {
        assert!(split_steps("").is_empty());
        assert!(split_steps(" ; then ;; ").is_empty());
        assert_eq!(split_steps("then pwd then"), ["pwd"]);
    }

    #[test]
    fn test_numbered_lists() {
        assert_eq!(
            numbered("1. show disk space 2. list the files 3) who am i").unwrap(),
            ["show disk space", "list the files", "who am i"]
        );
        assert_eq!(numbered("show the 2. file"), None);
        assert_eq!(numbered("1. show disk space"), None);
    }

    #[test]
    fn test_task_parts() {
        assert_eq!(
            task_parts("first show disk space, list the files and also who am i"),
            ["show disk space", "list the files", "who am i"]
        );
        assert_eq!(
            task_parts("show uptime after that show memory"),
            ["show uptime", "show memory"]
        );
        assert_eq!(
            task_parts("search for cats and dogs"),
            ["search for cats", "dogs"]
        );
    }

    #[test]
    fn test_with_values() {
        let parts = task_parts("show the size of src, docs and target");
        assert_eq!(
            with_values(&parts).unwrap(),
            [
                "show the size of src",
                "show the size of docs",
                "show the size of target"
            ]
        );
        let parts = task_parts("show disk space and list the files");
        assert_eq!(with_values(&parts), None);
    }
}
