// Cyore's own data as standard conversations (add-llm-data, design.md section 3).
//
// Two sources:
//   commands  data/commands/*.jsonl, one request per line (`text` → `command`); an `unknown`
//             request has no command and gets Cyore's own out-of-domain reply
//   gpt       data/gpt/*.txt, one transcript per line in the corpus format:
//               <|output|>X<|user|>Q<|cyore|>R<|end|> … (the output part is optional)
//             where a reply R holds text, <|cmd|>c<|/cmd|>, and <|step|> before each step
//
// The special markers are Cyore's GPT vocabulary; another model has never seen them, so they are
// turned into plain text (or Markdown code blocks) here, and a reply that still holds a marker
// afterwards is an error, never written.

use serde_json::Value;

use crate::gpt::cards::OUT_OF_DOMAIN_REPLIES;
use crate::gpt::corpus::{CMD, CMD_END, CYORE, END, OUTPUT, STEP, USER};
use crate::llm::format::{Conversation, Turn};

/// The default system prompt for exported data: who the model is meant to be.
pub const DEFAULT_SYSTEM: &str = "You are Cyore, a small assistant that turns plain-English \
requests into safe terminal commands and explains them. Answer with the command when one is \
needed, and say so plainly when a request is outside what you can do.";

/// How a command appears in an exported answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReplyStyle {
    /// A Markdown code block (```sh … ```): easy for a person and a program to pick out.
    Fenced,
    /// The bare command, as Cyore's router answers.
    Plain,
}

impl ReplyStyle {
    pub fn parse(name: &str) -> Result<Self, String> {
        match name {
            "fenced" => Ok(ReplyStyle::Fenced),
            "plain" => Ok(ReplyStyle::Plain),
            other => Err(format!("--reply expects fenced or plain, got '{other}'")),
        }
    }
}

fn command_text(command: &str, style: ReplyStyle) -> String {
    match style {
        ReplyStyle::Fenced => format!("```sh\n{command}\n```"),
        ReplyStyle::Plain => command.to_string(),
    }
}

/// One line of the command dataset (train/dev/test.jsonl) as a one-exchange conversation.
pub fn from_command_line(
    line: &str,
    system: Option<&str>,
    style: ReplyStyle,
) -> Result<Conversation, String> {
    let v: Value = serde_json::from_str(line).map_err(|e| format!("not JSON: {e}"))?;
    let text = v
        .get("text")
        .and_then(Value::as_str)
        .filter(|t| !t.trim().is_empty())
        .ok_or("no 'text'")?;
    let answer = match v.get("command") {
        Some(Value::String(c)) if !c.trim().is_empty() => command_text(c, style),
        // `unknown`: Cyore has no command for it. The exported answer is the reply Cyore's
        // own GPT learns for such requests (the first one, so the export is reproducible).
        Some(Value::Null) | None => OUT_OF_DOMAIN_REPLIES[0].to_string(),
        Some(_) => return Err("'command' must be text or null".to_string()),
    };
    Ok(Conversation::single(system, text, &answer))
}

/// Undo `corpus::escape_line`: `\n` is a newline, `\\` a backslash, anything else stays.
pub fn unescape_line(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('n') => out.push('\n'),
            Some('\\') => out.push('\\'),
            Some(other) => {
                out.push('\\');
                out.push(other);
            }
            None => out.push('\\'),
        }
    }
    out
}

/// One GPT corpus line (still escaped, as in the file) as a conversation.
pub fn from_transcript(
    line: &str,
    system: Option<&str>,
    style: ReplyStyle,
) -> Result<Conversation, String> {
    let transcript = unescape_line(line.trim_end_matches(['\r', '\n']));
    let mut turns = Vec::new();
    // Every exchange ends with <|end|>; the text after the last one must be empty.
    let mut exchanges: Vec<&str> = transcript.split(END).collect();
    if exchanges.pop().is_some_and(|rest| !rest.trim().is_empty()) {
        return Err("text after the last <|end|>".to_string());
    }
    for exchange in exchanges {
        let (before, rest) = exchange
            .split_once(USER)
            .ok_or("an exchange without <|user|>")?;
        let (question, reply) = rest
            .split_once(CYORE)
            .ok_or("an exchange without <|cyore|>")?;
        // A command output shown before the question becomes part of the user's message.
        let user = match before.strip_prefix(OUTPUT) {
            Some(output) => format!(
                "Output of the last command:\n```\n{}\n```\n\n{}",
                output.trim_end(),
                question.trim()
            ),
            None if before.trim().is_empty() => question.trim().to_string(),
            None => return Err("text before <|user|>".to_string()),
        };
        let assistant = render_reply(reply, style)?;
        turns.push(Turn { user, assistant });
    }
    if turns.is_empty() {
        return Err("no exchange".to_string());
    }
    for t in &turns {
        if t.user.contains("<|") || t.assistant.contains("<|") {
            return Err("a Cyore marker is left after conversion".to_string());
        }
        if t.user.trim().is_empty() || t.assistant.trim().is_empty() {
            return Err("an empty message".to_string());
        }
    }
    Ok(Conversation {
        system: system.map(String::from),
        turns,
    })
}

/// A reply: plain text, commands, or a plan (an introduction, then one command per step).
fn render_reply(reply: &str, style: ReplyStyle) -> Result<String, String> {
    let mut parts = reply.split(STEP);
    let intro = render_commands(parts.next().unwrap_or(""), style)?;
    let steps: Vec<String> = parts
        .map(|step| render_commands(step, style))
        .collect::<Result<_, _>>()?;
    if steps.is_empty() {
        return Ok(intro);
    }
    let list: Vec<String> = steps
        .iter()
        .enumerate()
        .map(|(i, step)| match style {
            ReplyStyle::Fenced => format!("Step {}:\n{step}", i + 1),
            ReplyStyle::Plain => format!("{}. {step}", i + 1),
        })
        .collect();
    let separator = match style {
        ReplyStyle::Fenced => "\n\n",
        ReplyStyle::Plain => "\n",
    };
    Ok(
        format!("{}{separator}{}", intro.trim_end(), list.join(separator))
            .trim_start()
            .to_string(),
    )
}

/// Replace every <|cmd|>c<|/cmd|> in `text` with the command in the chosen style.
fn render_commands(text: &str, style: ReplyStyle) -> Result<String, String> {
    let mut out = String::new();
    let mut rest = text;
    while let Some(start) = rest.find(CMD) {
        out.push_str(&rest[..start]);
        let after = &rest[start + CMD.len()..];
        let end = after.find(CMD_END).ok_or("<|cmd|> without <|/cmd|>")?;
        out.push_str(&command_text(after[..end].trim(), style));
        rest = &after[end + CMD_END.len()..];
    }
    out.push_str(rest);
    Ok(out.trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_command_line_fenced_and_plain() {
        let line = r#"{"text":"show files in src","intent":"list_files","slots":{"dir":"src"},"command":"ls -la src"}"#;
        let c = from_command_line(line, Some("sys"), ReplyStyle::Fenced).unwrap();
        assert_eq!(c.system.as_deref(), Some("sys"));
        assert_eq!(c.turns[0].user, "show files in src");
        assert_eq!(c.turns[0].assistant, "```sh\nls -la src\n```");
        let c = from_command_line(line, None, ReplyStyle::Plain).unwrap();
        assert_eq!(c.turns[0].assistant, "ls -la src");
    }

    #[test]
    fn test_unknown_gets_cyores_refusal() {
        let line = r#"{"text":"delete everything","intent":"unknown","slots":{},"command":null}"#;
        let c = from_command_line(line, None, ReplyStyle::Fenced).unwrap();
        assert_eq!(c.turns[0].assistant, OUT_OF_DOMAIN_REPLIES[0]);
    }

    #[test]
    fn test_command_line_errors() {
        assert!(from_command_line("{", None, ReplyStyle::Plain).is_err());
        assert!(from_command_line(r#"{"text":" "}"#, None, ReplyStyle::Plain).is_err());
        assert!(from_command_line(r#"{"text":"x","command":3}"#, None, ReplyStyle::Plain).is_err());
    }

    #[test]
    fn test_unescape_line() {
        assert_eq!(unescape_line(r"a\nb\\n c\x"), "a\nb\\n c\\x");
    }

    #[test]
    fn test_transcript_command() {
        let t = "<|user|>show the files in src<|cyore|><|cmd|>ls -la src<|/cmd|><|end|>";
        let c = from_transcript(t, None, ReplyStyle::Plain).unwrap();
        assert_eq!(c.turns.len(), 1);
        assert_eq!(c.turns[0].user, "show the files in src");
        assert_eq!(c.turns[0].assistant, "ls -la src");
    }

    #[test]
    fn test_transcript_answer_in_words() {
        let t = "<|user|>what is grep<|cyore|>grep searches for text inside files.<|end|>";
        let c = from_transcript(t, None, ReplyStyle::Fenced).unwrap();
        assert_eq!(c.turns[0].assistant, "grep searches for text inside files.");
    }

    #[test]
    fn test_transcript_output_joins_the_question() {
        let t = r"<|output|>$ df -h\n/dev/sda1 83%<|user|>what does this mean<|cyore|>Your disk is 83% full.<|end|>";
        let c = from_transcript(t, None, ReplyStyle::Fenced).unwrap();
        assert_eq!(
            c.turns[0].user,
            "Output of the last command:\n```\n$ df -h\n/dev/sda1 83%\n```\n\nwhat does this mean"
        );
    }

    #[test]
    fn test_transcript_plan() {
        let t = "<|user|>check my network<|cyore|>Two steps:<|step|><|cmd|>ip addr<|/cmd|><|step|><|cmd|>ss -tuln<|/cmd|><|end|>";
        let plain = from_transcript(t, None, ReplyStyle::Plain).unwrap();
        assert_eq!(
            plain.turns[0].assistant,
            "Two steps:\n1. ip addr\n2. ss -tuln"
        );
        let fenced = from_transcript(t, None, ReplyStyle::Fenced).unwrap();
        assert_eq!(
            fenced.turns[0].assistant,
            "Two steps:\n\nStep 1:\n```sh\nip addr\n```\n\nStep 2:\n```sh\nss -tuln\n```"
        );
    }

    #[test]
    fn test_transcript_two_exchanges() {
        let t = "<|user|>read elf header in a.out<|cyore|><|cmd|>readelf -h a.out<|/cmd|><|end|><|user|>now for b.out<|cyore|><|cmd|>readelf -h b.out<|/cmd|><|end|>";
        let c = from_transcript(t, None, ReplyStyle::Plain).unwrap();
        assert_eq!(c.turns.len(), 2);
        assert_eq!(c.turns[1].user, "now for b.out");
        assert_eq!(c.turns[1].assistant, "readelf -h b.out");
    }

    #[test]
    fn test_transcript_errors() {
        for bad in [
            "",
            "<|user|>x<|cyore|>y",                       // no <|end|>
            "<|user|>x<|end|>",                          // no <|cyore|>
            "<|user|>x<|cyore|><|cmd|>ls<|end|>",        // unclosed command
            "<|user|>x<|cyore|>y<|end|>trailing",        // text after the end
            "<|user|>x<|cyore|>a <|odd|> marker<|end|>", // unknown marker
            "<|user|>x<|cyore|><|end|>",                 // empty answer
        ] {
            assert!(
                from_transcript(bad, None, ReplyStyle::Plain).is_err(),
                "{bad}"
            );
        }
    }
}
