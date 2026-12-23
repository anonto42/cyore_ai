// The standard fine-tuning shapes, and the one conversation type they all go through.
//
// | format            | one line                                                           | turns |
// |-------------------|--------------------------------------------------------------------|-------|
// | messages          | {"messages":[{"role":"system|user|assistant","content":…}]}        | many  |
// | sharegpt          | {"conversations":[{"from":"system|human|gpt","value":…}]}          | many  |
// | gemini            | {"systemInstruction":{…},"contents":[{"role":"user|model","parts":[{"text":…}]}]} | many |
// | alpaca            | {"instruction":…,"input":"","output":…}                            | one   |
// | prompt-completion | {"prompt":…,"completion":…}                                        | one   |
// | dpo (check only)  | {"prompt":…,"chosen":…,"rejected":…}                               | one   |
//
// Reading a line *is* the schema check: `read` either returns a well-formed record or says what
// is wrong with the line. Writing never invents anything: a conversation a format cannot hold
// (two exchanges into a one-turn format) gives `None`, and the caller counts it.

use serde::Serialize;
use serde_json::Value;

/// One exchange: what the user said, and the answer the model should learn to give.
#[derive(Debug, Clone, PartialEq)]
pub struct Turn {
    pub user: String,
    pub assistant: String,
}

/// A training conversation: an optional system prompt, then one or more exchanges.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Conversation {
    pub system: Option<String>,
    pub turns: Vec<Turn>,
}

impl Conversation {
    pub fn single(system: Option<&str>, user: &str, assistant: &str) -> Self {
        Conversation {
            system: system.map(String::from),
            turns: vec![Turn {
                user: user.to_string(),
                assistant: assistant.to_string(),
            }],
        }
    }
}

/// A line read from a file: a conversation, or a preference pair (DPO), which is two answers to
/// one prompt and so is not a conversation.
#[derive(Debug, Clone, PartialEq)]
pub enum Record {
    Chat(Conversation),
    Preference {
        prompt: String,
        chosen: String,
        rejected: String,
    },
}

impl Record {
    /// The first thing the user asked: the key for duplicate and leak checks.
    pub fn first_prompt(&self) -> &str {
        match self {
            Record::Chat(c) => c.turns.first().map_or("", |t| t.user.as_str()),
            Record::Preference { prompt, .. } => prompt,
        }
    }

    /// Every piece of text in the record (for the secret and personal-data scans).
    pub fn texts(&self) -> Vec<&str> {
        match self {
            Record::Chat(c) => c
                .system
                .iter()
                .map(String::as_str)
                .chain(
                    c.turns
                        .iter()
                        .flat_map(|t| [t.user.as_str(), t.assistant.as_str()]),
                )
                .collect(),
            Record::Preference {
                prompt,
                chosen,
                rejected,
            } => vec![prompt, chosen, rejected],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Messages,
    ShareGpt,
    Gemini,
    Alpaca,
    PromptCompletion,
    Dpo,
}

impl Format {
    pub const ALL: &[Format] = &[
        Format::Messages,
        Format::ShareGpt,
        Format::Gemini,
        Format::Alpaca,
        Format::PromptCompletion,
        Format::Dpo,
    ];

    /// The format's name, as `--format` takes it and as file names use it.
    pub fn name(self) -> &'static str {
        match self {
            Format::Messages => "messages",
            Format::ShareGpt => "sharegpt",
            Format::Gemini => "gemini",
            Format::Alpaca => "alpaca",
            Format::PromptCompletion => "prompt-completion",
            Format::Dpo => "dpo",
        }
    }

    /// Names people use for the same shape. OpenAI's chat fine-tuning format, ChatML-style
    /// `messages` and Hugging Face's chat datasets are one and the same line.
    fn aliases(self) -> &'static [&'static str] {
        match self {
            Format::Messages => &["openai", "chatml", "hf", "huggingface", "chat"],
            Format::ShareGpt => &["vicuna"],
            Format::Gemini => &["vertex", "google"],
            Format::Alpaca => &["instruction"],
            Format::PromptCompletion => &["completion", "prompt"],
            Format::Dpo => &["preference"],
        }
    }

    pub fn parse(name: &str) -> Result<Format, String> {
        let name = name.trim().to_lowercase();
        Format::ALL
            .iter()
            .copied()
            .find(|f| f.name() == name || f.aliases().contains(&name.as_str()))
            .ok_or_else(|| {
                let names: Vec<_> = Format::ALL.iter().map(|f| f.name()).collect();
                format!(
                    "unknown format '{name}' (use one of: {}; openai/chatml/hf mean messages)",
                    names.join(", ")
                )
            })
    }

    /// Can one line hold more than one exchange?
    pub fn multi_turn(self) -> bool {
        matches!(self, Format::Messages | Format::ShareGpt | Format::Gemini)
    }

    /// Does the format have a place for a system prompt?
    pub fn has_system(self) -> bool {
        self.multi_turn()
    }

    /// Tell the format from a line's keys (for `--format auto`).
    pub fn detect(line: &Value) -> Option<Format> {
        let obj = line.as_object()?;
        let has = |k: &str| obj.contains_key(k);
        if has("messages") {
            Some(Format::Messages)
        } else if has("conversations") {
            Some(Format::ShareGpt)
        } else if has("contents") {
            Some(Format::Gemini)
        } else if has("chosen") && has("rejected") {
            Some(Format::Dpo)
        } else if has("instruction") && has("output") {
            Some(Format::Alpaca)
        } else if has("prompt") && has("completion") {
            Some(Format::PromptCompletion)
        } else {
            None
        }
    }
}

// ----- Reading -----

/// Who said a message, after each format's own words are mapped onto these three.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Role {
    System,
    User,
    Assistant,
}

/// Read one parsed line as `format`. The error says what is wrong, in words a person can fix.
pub fn read(line: &Value, format: Format) -> Result<Record, String> {
    let obj = line
        .as_object()
        .ok_or("the line is not a JSON object ({...})")?;
    match format {
        Format::Messages => {
            let list = array(obj.get("messages"), "messages")?;
            let mut said = Vec::new();
            for (i, m) in list.iter().enumerate() {
                let role = match text_field(m, "role", &format!("messages[{i}]"))? {
                    // OpenAI's newer models call the system prompt "developer".
                    "system" | "developer" => Role::System,
                    "user" => Role::User,
                    "assistant" => Role::Assistant,
                    other => {
                        return Err(format!(
                            "messages[{i}]: role '{other}' is not system, user or assistant \
                             (tool and function calls are not supported)"
                        ));
                    }
                };
                said.push((
                    role,
                    text_field(m, "content", &format!("messages[{i}]"))?.to_string(),
                ));
            }
            conversation(&said).map(Record::Chat)
        }
        Format::ShareGpt => {
            let list = array(obj.get("conversations"), "conversations")?;
            let mut said = Vec::new();
            for (i, m) in list.iter().enumerate() {
                let role = match text_field(m, "from", &format!("conversations[{i}]"))? {
                    "system" => Role::System,
                    "human" | "user" => Role::User,
                    "gpt" | "assistant" => Role::Assistant,
                    other => {
                        return Err(format!(
                            "conversations[{i}]: from '{other}' is not system, human or gpt"
                        ));
                    }
                };
                said.push((
                    role,
                    text_field(m, "value", &format!("conversations[{i}]"))?.to_string(),
                ));
            }
            conversation(&said).map(Record::Chat)
        }
        Format::Gemini => {
            let mut said = Vec::new();
            let system = obj
                .get("systemInstruction")
                .or_else(|| obj.get("system_instruction"));
            if let Some(system) = system {
                said.push((Role::System, parts_text(system, "systemInstruction")?));
            }
            let list = array(obj.get("contents"), "contents")?;
            for (i, m) in list.iter().enumerate() {
                let role = match text_field(m, "role", &format!("contents[{i}]"))? {
                    "user" => Role::User,
                    "model" => Role::Assistant,
                    other => {
                        return Err(format!(
                            "contents[{i}]: role '{other}' is not user or model"
                        ));
                    }
                };
                said.push((role, parts_text(m, &format!("contents[{i}]"))?));
            }
            conversation(&said).map(Record::Chat)
        }
        Format::Alpaca => {
            let instruction = required(line, "instruction")?;
            // `input` is optional extra context; when present it follows the instruction.
            let input = match obj.get("input") {
                None | Some(Value::Null) => "",
                Some(Value::String(s)) => s.as_str(),
                Some(_) => return Err("'input' must be text".to_string()),
            };
            let user = if input.trim().is_empty() {
                instruction.to_string()
            } else {
                format!("{instruction}\n\n{input}")
            };
            let output = required(line, "output")?;
            Ok(Record::Chat(Conversation::single(None, &user, output)))
        }
        Format::PromptCompletion => {
            let prompt = required(line, "prompt")?;
            let completion = required(line, "completion")?;
            Ok(Record::Chat(Conversation::single(None, prompt, completion)))
        }
        Format::Dpo => {
            let prompt = required(line, "prompt")?.to_string();
            let chosen = required(line, "chosen")?.to_string();
            let rejected = required(line, "rejected")?.to_string();
            if chosen.trim() == rejected.trim() {
                return Err("'chosen' and 'rejected' are the same answer".to_string());
            }
            Ok(Record::Preference {
                prompt,
                chosen,
                rejected,
            })
        }
    }
}

fn array<'a>(value: Option<&'a Value>, name: &str) -> Result<&'a Vec<Value>, String> {
    match value {
        Some(Value::Array(list)) if !list.is_empty() => Ok(list),
        Some(Value::Array(_)) => Err(format!("'{name}' is an empty list")),
        Some(_) => Err(format!("'{name}' must be a list")),
        None => Err(format!("no '{name}' field")),
    }
}

/// A text field of an object inside a list (`where` names it in the error).
fn text_field<'a>(item: &'a Value, key: &str, place: &str) -> Result<&'a str, String> {
    match item.get(key) {
        Some(Value::String(s)) => Ok(s.as_str()),
        Some(_) => Err(format!("{place}: '{key}' must be text")),
        None => Err(format!("{place}: no '{key}'")),
    }
}

/// A top-level text field that must say something.
fn required<'a>(line: &'a Value, key: &str) -> Result<&'a str, String> {
    let text = text_field(line, key, "line")?;
    if text.trim().is_empty() {
        return Err(format!("'{key}' is empty"));
    }
    Ok(text)
}

/// Gemini keeps text in `parts: [{"text": …}, …]`; the parts are joined.
fn parts_text(item: &Value, place: &str) -> Result<String, String> {
    let parts = array(item.get("parts"), &format!("{place}.parts"))?;
    let mut text = String::new();
    for (i, part) in parts.iter().enumerate() {
        text.push_str(text_field(part, "text", &format!("{place}.parts[{i}]"))?);
    }
    Ok(text)
}

/// Turn a list of (role, text) into a conversation, checking the order every chat trainer
/// expects: an optional system prompt first, then user and assistant taking turns, starting with
/// the user and ending with the assistant (the last answer is what the model learns).
fn conversation(said: &[(Role, String)]) -> Result<Conversation, String> {
    let mut rest = said;
    let mut system = None;
    if let Some(((Role::System, text), after)) = rest.split_first() {
        system = Some(text.clone());
        rest = after;
    }
    if rest.is_empty() {
        return Err("no user message".to_string());
    }
    let mut turns = Vec::new();
    for (i, pair) in rest.chunks(2).enumerate() {
        let n = i * 2 + usize::from(system.is_some());
        match pair {
            [(Role::User, user), (Role::Assistant, answer)] => {
                if user.trim().is_empty() {
                    return Err(format!("message {n} (user) is empty"));
                }
                if answer.trim().is_empty() {
                    return Err(format!("message {} (assistant) is empty", n + 1));
                }
                turns.push(Turn {
                    user: user.clone(),
                    assistant: answer.clone(),
                });
            }
            [(Role::User, _)] => {
                return Err("the last message is the user's: it needs an assistant answer".into());
            }
            [(Role::System, _), ..] | [_, (Role::System, _)] => {
                return Err("a system message can only come first".to_string());
            }
            _ => {
                return Err(format!(
                    "message {n}: user and assistant must take turns, starting with the user"
                ));
            }
        }
    }
    Ok(Conversation { system, turns })
}

// ----- Writing -----
//
// Lines are written from structs, not maps, so keys come out in the order people expect to read
// them (role before content) and the output is the same every time.

#[derive(Serialize)]
struct Message<'a> {
    role: &'a str,
    content: &'a str,
}

#[derive(Serialize)]
struct MessagesLine<'a> {
    messages: Vec<Message<'a>>,
}

#[derive(Serialize)]
struct ShareGptMessage<'a> {
    from: &'a str,
    value: &'a str,
}

#[derive(Serialize)]
struct ShareGptLine<'a> {
    conversations: Vec<ShareGptMessage<'a>>,
}

#[derive(Serialize)]
struct GeminiPart<'a> {
    text: &'a str,
}

#[derive(Serialize)]
struct GeminiContent<'a> {
    role: &'a str,
    parts: [GeminiPart<'a>; 1],
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct GeminiLine<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    system_instruction: Option<GeminiContent<'a>>,
    contents: Vec<GeminiContent<'a>>,
}

#[derive(Serialize)]
struct AlpacaLine<'a> {
    instruction: &'a str,
    input: &'a str,
    output: &'a str,
}

#[derive(Serialize)]
struct PromptCompletionLine<'a> {
    prompt: &'a str,
    completion: &'a str,
}

/// Write a conversation as one JSONL line (without the newline). `None` when the format cannot
/// hold it: more than one exchange into a one-turn format, or anything into `dpo`.
pub fn write(c: &Conversation, format: Format) -> Option<String> {
    if c.turns.is_empty() || (!format.multi_turn() && c.turns.len() > 1) {
        return None;
    }
    let system = c.system.as_deref().filter(|s| !s.trim().is_empty());
    let first = &c.turns[0];
    // serde_json cannot fail on these structs (only strings, no maps with non-text keys).
    let line = match format {
        Format::Messages => {
            let mut messages: Vec<Message> = system
                .map(|s| Message {
                    role: "system",
                    content: s,
                })
                .into_iter()
                .collect();
            for t in &c.turns {
                messages.push(Message {
                    role: "user",
                    content: &t.user,
                });
                messages.push(Message {
                    role: "assistant",
                    content: &t.assistant,
                });
            }
            serde_json::to_string(&MessagesLine { messages })
        }
        Format::ShareGpt => {
            let mut conversations: Vec<ShareGptMessage> = system
                .map(|s| ShareGptMessage {
                    from: "system",
                    value: s,
                })
                .into_iter()
                .collect();
            for t in &c.turns {
                conversations.push(ShareGptMessage {
                    from: "human",
                    value: &t.user,
                });
                conversations.push(ShareGptMessage {
                    from: "gpt",
                    value: &t.assistant,
                });
            }
            serde_json::to_string(&ShareGptLine { conversations })
        }
        Format::Gemini => {
            let content = |role, text| GeminiContent {
                role,
                parts: [GeminiPart { text }],
            };
            let mut contents = Vec::new();
            for t in &c.turns {
                contents.push(content("user", &t.user));
                contents.push(content("model", &t.assistant));
            }
            serde_json::to_string(&GeminiLine {
                system_instruction: system.map(|s| content("system", s)),
                contents,
            })
        }
        Format::Alpaca => serde_json::to_string(&AlpacaLine {
            instruction: &first.user,
            input: "",
            output: &first.assistant,
        }),
        Format::PromptCompletion => serde_json::to_string(&PromptCompletionLine {
            prompt: &first.user,
            completion: &first.assistant,
        }),
        Format::Dpo => return None,
    };
    line.ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn two_turns() -> Conversation {
        Conversation {
            system: Some("You are Cyore.".to_string()),
            turns: vec![
                Turn {
                    user: "show files".to_string(),
                    assistant: "ls -la".to_string(),
                },
                Turn {
                    user: "and in src?".to_string(),
                    assistant: "ls -la src".to_string(),
                },
            ],
        }
    }

    fn parse_line(line: &str) -> Value {
        serde_json::from_str(line).unwrap()
    }

    #[test]
    fn test_names_and_aliases() {
        assert_eq!(Format::parse("openai"), Ok(Format::Messages));
        assert_eq!(Format::parse("ChatML"), Ok(Format::Messages));
        assert_eq!(Format::parse("vertex"), Ok(Format::Gemini));
        assert_eq!(
            Format::parse("prompt-completion"),
            Ok(Format::PromptCompletion)
        );
        for f in Format::ALL {
            assert_eq!(Format::parse(f.name()), Ok(*f));
        }
        assert!(Format::parse("csv").unwrap_err().contains("messages"));
    }

    #[test]
    fn test_every_chat_format_round_trips() {
        let one = Conversation::single(None, "show files", "ls -la");
        for &f in Format::ALL {
            if f == Format::Dpo {
                continue;
            }
            // Multi-turn formats keep everything, including the system prompt.
            let c = if f.multi_turn() {
                two_turns()
            } else {
                one.clone()
            };
            let line = write(&c, f).unwrap();
            let v = parse_line(&line);
            assert_eq!(Format::detect(&v), Some(f), "{line}");
            assert_eq!(read(&v, f), Ok(Record::Chat(c)), "{line}");
        }
    }

    #[test]
    fn test_messages_line_shape() {
        let line = write(
            &Conversation::single(Some("sys"), "hi", "hello"),
            Format::Messages,
        );
        assert_eq!(
            line.unwrap(),
            r#"{"messages":[{"role":"system","content":"sys"},{"role":"user","content":"hi"},{"role":"assistant","content":"hello"}]}"#
        );
    }

    #[test]
    fn test_gemini_line_shape() {
        let line = write(
            &Conversation::single(Some("sys"), "hi", "hello"),
            Format::Gemini,
        );
        assert_eq!(
            line.unwrap(),
            r#"{"systemInstruction":{"role":"system","parts":[{"text":"sys"}]},"contents":[{"role":"user","parts":[{"text":"hi"}]},{"role":"model","parts":[{"text":"hello"}]}]}"#
        );
    }

    #[test]
    fn test_single_turn_formats_refuse_two_turns() {
        assert_eq!(write(&two_turns(), Format::Alpaca), None);
        assert_eq!(write(&two_turns(), Format::PromptCompletion), None);
        assert_eq!(write(&two_turns(), Format::Dpo), None);
    }

    #[test]
    fn test_alpaca_input_joins_the_instruction() {
        let v = parse_line(r#"{"instruction":"Translate","input":"hola","output":"hello"}"#);
        let Ok(Record::Chat(c)) = read(&v, Format::Alpaca) else {
            panic!()
        };
        assert_eq!(c.turns[0].user, "Translate\n\nhola");
    }

    #[test]
    fn test_turn_order_errors() {
        let bad = [
            (r#"{"messages":[]}"#, "empty list"),
            (
                r#"{"messages":[{"role":"user","content":"hi"}]}"#,
                "needs an assistant",
            ),
            (
                r#"{"messages":[{"role":"assistant","content":"x"},{"role":"user","content":"y"}]}"#,
                "take turns",
            ),
            (
                r#"{"messages":[{"role":"user","content":"x"},{"role":"system","content":"y"}]}"#,
                "only come first",
            ),
            (
                r#"{"messages":[{"role":"user","content":"x"},{"role":"assistant","content":"  "}]}"#,
                "(assistant) is empty",
            ),
            (
                r#"{"messages":[{"role":"tool","content":"x"}]}"#,
                "not supported",
            ),
            (r#"{"messages":[{"role":"user"}]}"#, "no 'content'"),
            (r#"{"messages":"hi"}"#, "must be a list"),
        ];
        for (line, why) in bad {
            let err = read(&parse_line(line), Format::Messages).unwrap_err();
            assert!(err.contains(why), "{line}: {err}");
        }
    }

    #[test]
    fn test_developer_role_is_the_system_prompt() {
        let v = parse_line(
            r#"{"messages":[{"role":"developer","content":"d"},{"role":"user","content":"u"},{"role":"assistant","content":"a"}]}"#,
        );
        let Ok(Record::Chat(c)) = read(&v, Format::Messages) else {
            panic!()
        };
        assert_eq!(c.system.as_deref(), Some("d"));
    }

    #[test]
    fn test_dpo_reads_and_rejects_equal_answers() {
        let ok = parse_line(r#"{"prompt":"p","chosen":"good","rejected":"bad"}"#);
        assert_eq!(Format::detect(&ok), Some(Format::Dpo));
        assert_eq!(read(&ok, Format::Dpo).unwrap().first_prompt(), "p");
        let same = parse_line(r#"{"prompt":"p","chosen":"x","rejected":" x"}"#);
        assert!(read(&same, Format::Dpo).unwrap_err().contains("same"));
    }

    #[test]
    fn test_record_texts_cover_every_field() {
        let r = Record::Chat(two_turns());
        assert_eq!(
            r.texts(),
            [
                "You are Cyore.",
                "show files",
                "ls -la",
                "and in src?",
                "ls -la src"
            ]
        );
    }

    #[test]
    fn test_not_an_object() {
        assert!(read(&parse_line("[1,2]"), Format::Messages).is_err());
        assert_eq!(Format::detect(&parse_line(r#"{"text":"x"}"#)), None);
    }
}
