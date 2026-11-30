// Quoted values with spaces (add-quoted-values): `show the files in "My Files"`.
//
// Everything in Cyore splits on spaces: the model's tokenizer splits the request, and the
// safety check splits the command into program and arguments. So a value with a space needs two
// tricks, one on each side of the model:
//
//   1. Before the model: each quoted value is replaced by a one-word *stand-in* with the same
//      shape (`/cyoreq0` for a path, `cyoreq0.txt` for a file, `cyoreq0` for a word), so the
//      model tags it exactly as it would tag any unseen value of that kind.
//   2. After the model: the stand-in in the command is replaced by the real value, with each of
//      its spaces written as `ARG_SPACE`. `safety::check` splits the command on whitespace as
//      always and only then turns `ARG_SPACE` back into a space, so the value stays one
//      argument (`ls` receives `My Files`, not `My` and `Files`).

use std::collections::BTreeMap;

use crate::safety::ARG_SPACE;

const STAND_IN: &str = "cyoreq";

/// A request with its quoted values replaced by stand-ins.
#[derive(Debug, Clone, PartialEq)]
pub struct Quoted {
    /// The request as the model should see it.
    pub text: String,
    /// (stand-in, real value), in order.
    pub values: Vec<(String, String)>,
}

/// A stand-in shaped like `value`, so the model's shape tokens treat it the same way.
fn stand_in(n: usize, value: &str) -> String {
    if value.contains('/') || value.starts_with('~') {
        return format!("/{STAND_IN}{n}");
    }
    match value.rsplit_once('.') {
        Some((_, ext))
            if ext.chars().next().is_some_and(|c| c.is_alphabetic())
                && ext.chars().all(|c| c.is_alphanumeric()) =>
        {
            format!("{STAND_IN}{n}.{ext}")
        }
        _ => format!("{STAND_IN}{n}"),
    }
}

/// Find quoted values. A quote (`"` or `'`) opens only at the start of a word and closes at the
/// end of a word (before any trailing `?!.,`), so the apostrophe in "what's" is not a quote.
/// Spaces inside a value are normalised to single spaces.
pub fn extract(text: &str) -> Result<Quoted, String> {
    let tokens: Vec<&str> = text.split_whitespace().collect();
    let mut out: Vec<String> = Vec::new();
    let mut values = Vec::new();
    let mut i = 0;
    while i < tokens.len() {
        let token = tokens[i];
        let Some(quote) = token.chars().next().filter(|c| *c == '"' || *c == '\'') else {
            out.push(token.to_string());
            i += 1;
            continue;
        };
        // Collect words until one ends with the same quote.
        let mut parts: Vec<&str> = Vec::new();
        let mut closing = None;
        for (j, &word) in tokens.iter().enumerate().skip(i) {
            let word = if j == i { &word[1..] } else { word };
            let bare = word.trim_end_matches(['?', '!', '.', ',']);
            let trailing = &word[bare.len()..];
            if let Some(inner) = bare.strip_suffix(quote) {
                parts.push(inner);
                closing = Some((j, trailing));
                break;
            }
            parts.push(word);
        }
        let Some((end, trailing)) = closing else {
            return Err(format!("the quote {quote} is not closed"));
        };
        let value = parts.join(" ").trim().to_string();
        if value.is_empty() {
            return Err("there is an empty quoted value".to_string());
        }
        let name = stand_in(values.len(), &value);
        out.push(format!("{name}{trailing}"));
        values.push((name, value));
        i = end + 1;
    }
    Ok(Quoted {
        text: out.join(" "),
        values,
    })
}

/// Put the real values back into a command and its slots. Returns the command (spaces inside a
/// value written as `ARG_SPACE`), the slots, and the values the command did not use.
pub fn restore(
    command: &str,
    slots: &BTreeMap<String, String>,
    values: &[(String, String)],
) -> (String, BTreeMap<String, String>, Vec<String>) {
    let real = |word: &str| values.iter().find(|(name, _)| name == word).map(|(_, v)| v);
    let mut used = vec![false; values.len()];
    let command = command
        .split_whitespace()
        .map(
            |word| match values.iter().position(|(name, _)| name == word) {
                Some(k) => {
                    used[k] = true;
                    values[k].1.replace(' ', &ARG_SPACE.to_string())
                }
                None => word.to_string(),
            },
        )
        .collect::<Vec<_>>()
        .join(" ");
    let slots = slots
        .iter()
        .map(|(k, v)| (k.clone(), real(v).cloned().unwrap_or_else(|| v.clone())))
        .collect();
    let unused = values
        .iter()
        .zip(used)
        .filter(|(_, used)| !used)
        .map(|((_, value), _)| value.clone())
        .collect();
    (command, slots, unused)
}

/// A command string as the user should read it: arguments containing a space are quoted.
pub fn display(command: &str) -> String {
    command
        .split_whitespace()
        .map(|word| {
            if word.contains(ARG_SPACE) {
                format!("\"{}\"", word.replace(ARG_SPACE, " "))
            } else {
                word.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_shapes() {
        let q = extract("show the files in \"My Files\"").unwrap();
        assert_eq!(q.text, "show the files in cyoreq0");
        assert_eq!(q.values, [("cyoreq0".to_string(), "My Files".to_string())]);
        let q = extract("list '~/My Docs' and show \"notes 2026.txt\"?").unwrap();
        assert_eq!(q.text, "list /cyoreq0 and show cyoreq1.txt?");
        assert_eq!(q.values[1].1, "notes 2026.txt");
        // One-word quoted value, and extra spaces normalised.
        let q = extract("cat \"a.md\" and \"x   y\"").unwrap();
        assert_eq!(q.values[0], ("cyoreq0.md".to_string(), "a.md".to_string()));
        assert_eq!(q.values[1].1, "x y");
    }

    #[test]
    fn test_apostrophes_are_not_quotes() {
        let q = extract("what's in \"Old Photos\"").unwrap();
        assert_eq!(q.text, "what's in cyoreq0");
        assert_eq!(q.values.len(), 1);
        assert_eq!(extract("what's my ip").unwrap().values.len(), 0);
    }

    #[test]
    fn test_unclosed_and_empty() {
        assert!(
            extract("list \"My Files")
                .unwrap_err()
                .contains("not closed")
        );
        assert!(extract("list \"\"").unwrap_err().contains("empty"));
    }

    #[test]
    fn test_restore_and_display() {
        let values = vec![("cyoreq0".to_string(), "My Files".to_string())];
        let slots = BTreeMap::from([("dir".to_string(), "cyoreq0".to_string())]);
        let (command, slots, unused) = restore("ls -la cyoreq0", &slots, &values);
        assert_eq!(command, format!("ls -la My{ARG_SPACE}Files"));
        assert_eq!(slots["dir"], "My Files");
        assert!(unused.is_empty());
        assert_eq!(display(&command), "ls -la \"My Files\"");
        // A command that ignores the value reports it as unused.
        let (_, _, unused) = restore("ls -la", &BTreeMap::new(), &values);
        assert_eq!(unused, ["My Files"]);
    }
}
