// Fresh names for the GPT corpus (add-tiny-gpt, task 7.1).
//
// Why: the command dataset fills its slots from small pools (24 file names, 20 folders, 10 hosts,
// …), and the development set uses names that never appear in training. The joint model and the
// transformer copy names through a tagger, so small pools are fine for them. A GPT has to *write*
// every name itself, and with only 185 different names in 10,000 examples it learned to write
// the names it had seen (`app.log`, `1.1.1.1`) instead of the one in the request.
//
// The fix is in the data: every training example that has names is repeated with made-up names
// of the same kind. When a name is new every time, the only way to get it right is to copy it from
// the request, and that is the skill we want. The names are pseudo-words built from syllables, so
// they are not real words that could be held-out requests.

use crate::random::Rng;

const ONSETS: &[&str] = &[
    "b", "c", "d", "f", "g", "h", "j", "k", "l", "m", "n", "p", "r", "s", "t", "v", "w", "z", "br",
    "ch", "cl", "dr", "fl", "gr", "pl", "pr", "sh", "sk", "sl", "sp", "st", "th", "tr",
];
const VOWELS: &[&str] = &["a", "e", "i", "o", "u", "ai", "ea", "io", "ou", "y"];
const CODAS: &[&str] = &[
    "", "", "", "n", "r", "s", "t", "l", "m", "x", "ck", "nd", "st",
];
const EXTENSIONS: &[&str] = &[
    "txt", "md", "log", "csv", "json", "toml", "yaml", "yml", "py", "rs", "js", "ts", "go", "c",
    "h", "cpp", "sh", "html", "css", "pdf", "png", "jpg", "gif", "zip", "tar", "gz", "conf", "ini",
    "xml", "sql", "db", "bin", "out", "env", "lock", "rb", "java", "kt", "svg", "mp3", "mp4",
    "doc",
];
const TLDS: &[&str] = &[
    "com", "org", "net", "io", "dev", "local", "lan", "edu", "co", "app",
];

/// A pronounceable made-up word of 1–3 syllables, e.g. "brastok".
pub fn word(rng: &mut Rng) -> String {
    let syllables = 1 + rng.below(3);
    let mut w = String::new();
    for _ in 0..syllables {
        w.push_str(rng.choose(ONSETS));
        w.push_str(rng.choose(VOWELS));
    }
    w.push_str(rng.choose(CODAS));
    w
}

/// A name made of one or two words, sometimes joined by `_` or `-`, sometimes with a digit or a
/// capital, the way real file and folder names look.
fn stem(rng: &mut Rng) -> String {
    let mut s = word(rng);
    if rng.chance(0.3) {
        s.push(*rng.choose(&['_', '-']));
        s.push_str(&word(rng));
    }
    if rng.chance(0.2) {
        s.push_str(&(1 + rng.below(99)).to_string());
    }
    if rng.chance(0.2) {
        let mut c = s.chars();
        if let Some(first) = c.next() {
            s = first.to_ascii_uppercase().to_string() + c.as_str();
        }
    }
    s
}

fn ipv4(rng: &mut Rng) -> String {
    let first = *rng.choose(&[10, 172, 192, 8, 1, 45, 93, 104, 151, 203]);
    format!(
        "{first}.{}.{}.{}",
        rng.below(256),
        rng.below(256),
        1 + rng.below(254)
    )
}

/// A fresh value for a slot of this kind (the slot names of the command dataset). `None` for a
/// kind without a generator: the example then keeps its original value.
pub fn fresh(kind: &str, rng: &mut Rng) -> Option<String> {
    Some(match kind {
        "file" => match rng.below(10) {
            0 => stem(rng),                 // no extension: Makefile, notes
            1 => format!(".{}", word(rng)), // a dotfile: .bashrc
            2 => format!("{}/{}.{}", word(rng), stem(rng), rng.choose(EXTENSIONS)),
            _ => format!("{}.{}", stem(rng), rng.choose(EXTENSIONS)),
        },
        "dir" => match rng.below(8) {
            0 => format!("/{}/{}", word(rng), word(rng)),
            1 => format!("{}/{}", stem(rng), word(rng)),
            _ => stem(rng),
        },
        "dirname" => stem(rng),
        "host" => match rng.below(3) {
            0 => ipv4(rng),
            1 => format!("{}.{}.{}", word(rng), word(rng), rng.choose(TLDS)),
            _ => format!("{}.{}", word(rng), rng.choose(TLDS)),
        },
        "pattern" => format!("*.{}", rng.choose(EXTENSIONS)),
        "process" | "program" => {
            let mut w = word(rng);
            if rng.chance(0.2) {
                w.push_str(&rng.below(10).to_string());
            }
            w
        }
        "text" => {
            let w = word(rng);
            if rng.chance(0.3) { w.to_uppercase() } else { w }
        }
        "topic" => {
            if rng.chance(0.3) {
                format!("{} {}", word(rng), word(rng))
            } else {
                word(rng)
            }
        }
        "exploit_term" => {
            if rng.chance(0.4) {
                format!("CVE-{}-{}", 2000 + rng.below(26), 1000 + rng.below(49000))
            } else {
                word(rng)
            }
        }
        _ => return None,
    })
}

/// Replace `old` with `new` where it stands as a whole name (not inside a longer word): the
/// characters around it must not be letters, digits, `_`, `.` or `-`, except at the ends.
/// `limit` replacements at most (None: all).
pub fn replace_name(haystack: &str, old: &str, new: &str, limit: Option<usize>) -> String {
    let is_name = |c: char| c.is_alphanumeric() || matches!(c, '_' | '-' | '.' | '/' | '*');
    let mut out = String::new();
    let mut rest = haystack;
    let mut done = 0;
    while let Some(at) = rest.find(old) {
        let before = rest[..at].chars().next_back();
        let after = rest[at + old.len()..].chars().next();
        // A sentence-ending '.' or '?' after a name is punctuation, not part of it.
        let after_ok = match after {
            None => true,
            Some('.') => rest[at + old.len() + 1..]
                .chars()
                .next()
                .is_none_or(|c| c.is_whitespace()),
            Some(c) => !is_name(c),
        };
        let whole = before.is_none_or(|c| !is_name(c)) && after_ok;
        if whole && limit.is_none_or(|l| done < l) {
            out.push_str(&rest[..at]);
            out.push_str(new);
            done += 1;
        } else {
            out.push_str(&rest[..at + old.len()]);
        }
        rest = &rest[at + old.len()..];
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_names_vary_and_are_seeded() {
        let mut a = Rng::new(7);
        let mut b = Rng::new(7);
        let names: Vec<String> = (0..200).map(|_| fresh("file", &mut a).unwrap()).collect();
        let again: Vec<String> = (0..200).map(|_| fresh("file", &mut b).unwrap()).collect();
        assert_eq!(names, again);
        let distinct: std::collections::BTreeSet<_> = names.iter().collect();
        assert!(distinct.len() > 190, "{}", distinct.len());
        assert!(fresh("no_such_kind", &mut a).is_none());
    }

    #[test]
    fn test_names_are_safe_values() {
        let mut rng = Rng::new(1);
        for kind in [
            "file",
            "dir",
            "dirname",
            "host",
            "pattern",
            "process",
            "program",
            "text",
            "topic",
            "exploit_term",
        ] {
            for _ in 0..500 {
                let v = fresh(kind, &mut rng).unwrap();
                assert!(!v.is_empty() && !v.starts_with('-'), "{kind}: {v}");
                assert!(
                    !v.contains(['|', ';', '&', '$', '`', '>', '<', '\'', '"', '\\']),
                    "{kind}: {v}"
                );
            }
        }
    }

    #[test]
    fn test_replace_whole_names_only() {
        assert_eq!(
            replace_name("grep -c main domain.c main", "main", "X", None),
            "grep -c X domain.c X"
        );
        assert_eq!(
            replace_name("show app.log.", "app.log", "a.txt", None),
            "show a.txt."
        );
        assert_eq!(
            replace_name("cat app.log.1", "app.log", "z", None),
            "cat app.log.1"
        );
        assert_eq!(
            replace_name("find . -name *.md", "*.md", "*.rs", Some(1)),
            "find . -name *.rs"
        );
        assert_eq!(replace_name("a a a", "a", "b", Some(2)), "b b a");
        assert_eq!(
            replace_name("is main there?", "main", "x", None),
            "is x there?"
        );
    }
}
