// Learned tools (add-learn-tool): the file where Cyore keeps the tools its owner taught it.
//
// In the agent, `learn ssh` starts a section and `teach ssh version = ssh -V` adds a form to it.
// The agent uses the forms at once (each command still checked and confirmed); the generator
// (`dataset --skills FILE`) turns each form into a training intent, so the next model knows it.
// Both read the file with this one parser, so they always agree on what it says.
//
// Format, one tool per `[section]`, then `phrase = command` lines:
//
//     # Cyore learned tools
//     [ssh]
//     ssh version = ssh -V
//     check ssh settings for {host} = ssh -G {host}
//
// A section with no lines is a tool being learned that has no forms yet.

/// One learned tool: its program name and its forms (phrase → command), in the order taught.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct LearnedTool {
    pub name: String,
    pub forms: Vec<(String, String)>,
}

/// Parse a skills file. Blank lines and `#` comments are ignored. Returns the tools and a
/// warning for each line that was skipped (a form before any `[tool]`, a line without `=`, a bad
/// section name).
pub fn parse(text: &str) -> (Vec<LearnedTool>, Vec<String>) {
    let mut tools: Vec<LearnedTool> = Vec::new();
    let mut warnings = Vec::new();
    for (n, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            let name = name.trim();
            if !is_tool_name(name) {
                warnings.push(format!("skills line {}: bad tool name [{name}]", n + 1));
                continue;
            }
            if !tools.iter().any(|t| t.name == name) {
                tools.push(LearnedTool {
                    name: name.to_string(),
                    forms: Vec::new(),
                });
            }
            continue;
        }
        let Some(tool) = tools.last_mut() else {
            warnings.push(format!("skills line {}: a form before any [tool]", n + 1));
            continue;
        };
        match line.split_once('=') {
            Some((phrase, command))
                if !normalise(phrase).is_empty() && !command.trim().is_empty() =>
            {
                let phrase = normalise(phrase);
                let command = command.split_whitespace().collect::<Vec<_>>().join(" ");
                tool.forms.retain(|(p, _)| *p != phrase);
                tool.forms.push((phrase, command));
            }
            _ => warnings.push(format!(
                "skills line {}: expected \"phrase = command\"",
                n + 1
            )),
        }
    }
    (tools, warnings)
}

/// The file text for `tools` (what `parse` reads back).
pub fn render(tools: &[LearnedTool]) -> String {
    let mut text = String::from(
        "# Cyore learned tools: [tool], then phrase = command (see `learn` in cyore)\n",
    );
    for tool in tools {
        text.push_str(&format!("\n[{}]\n", tool.name));
        for (phrase, command) in &tool.forms {
            text.push_str(&format!("{phrase} = {command}\n"));
        }
    }
    text
}

/// A program name Cyore may treat as a tool: a plain name (no path, no option), letters, digits
/// and `._+-`, starting with a letter or digit.
pub fn is_tool_name(name: &str) -> bool {
    name.len() <= 40
        && name.starts_with(|c: char| c.is_ascii_alphanumeric())
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '+' | '-'))
}

/// The form phrases are stored and compared in: lowercase, single spaces, no trailing `?!.`.
pub fn normalise(phrase: &str) -> String {
    phrase
        .trim()
        .trim_end_matches(['?', '!', '.'])
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_and_render_round_trip() {
        let text =
            "# comment\n[ssh]\nSSH version? = ssh   -V\ncheck {host} = ssh -G {host}\n\n[tree]\n";
        let (tools, warnings) = parse(text);
        assert!(warnings.is_empty(), "{warnings:?}");
        assert_eq!(tools.len(), 2);
        assert_eq!(
            tools[0].forms,
            vec![
                ("ssh version".to_string(), "ssh -V".to_string()),
                ("check {host}".to_string(), "ssh -G {host}".to_string()),
            ]
        );
        assert!(tools[1].forms.is_empty());
        assert_eq!(parse(&render(&tools)).0, tools);
    }

    #[test]
    fn test_parse_warnings() {
        let (tools, warnings) = parse("orphan = ls\n[bad name]\n[ssh]\nno equals sign\n");
        assert_eq!(tools.len(), 1);
        assert_eq!(warnings.len(), 3, "{warnings:?}");
    }

    #[test]
    fn test_tool_names() {
        for good in ["ssh", "ssh-keygen", "python3.12", "g++"] {
            assert!(is_tool_name(good), "{good}");
        }
        for bad in ["", "-x", "/bin/ls", "a b", "~/x", "ls;rm"] {
            assert!(!is_tool_name(bad), "{bad}");
        }
    }
}
