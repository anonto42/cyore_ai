// A byte-level BPE tokenizer, written from scratch (add-tiny-gpt design, decision 1).
//
// Why not words? The GPT must copy things it has never seen: `/var/log/syslog`, `83%`,
// `192.168.1.4`. A word vocabulary turns those into "unknown". Bytes can spell anything, but a
// byte-only model reads ~4× more positions, and attention costs grow with the square of the
// length. Byte-pair encoding (BPE) is the middle way GPT-2 uses:
//
//   1. start with the 256 bytes as tokens;
//   2. count every adjacent pair of tokens in the training text;
//   3. make the most frequent pair a new token ("t"+"h" → "th"), and repeat.
//
// After ~1,800 merges, common words are one token ("ls", " the", " disk"), rare ones are a few
// pieces, and anything at all can still be written byte by byte. Decoding just glues the bytes
// back together, so `decode(encode(s)) == s` for every string.
//
// Two rules keep it simple and predictable:
// - Text is first cut into chunks (a word with its leading space, a run of punctuation, a run of
//   spaces, a newline, ONE digit), and merges never cross chunks. One digit per chunk means every
//   number is spelled digit by digit, so the model copies `83` as `8`,`3` from command output
//   instead of needing a token for every number.
// - Special tokens (`<|user|>`, `<|cmd|>`, …) are found first and are never split.

use std::collections::HashMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

/// Padding (never trained on; fills the end of short rows in a batch).
pub const PAD: &str = "<|pad|>";
/// The person's request starts.
pub const USER: &str = "<|user|>";
/// Cyore's reply starts.
pub const CYORE: &str = "<|cyore|>";
/// A command Cyore proposes (the only text that can ever become a command).
pub const CMD: &str = "<|cmd|>";
pub const CMD_END: &str = "<|/cmd|>";
/// A command's output, given to the model to explain.
pub const OUTPUT: &str = "<|output|>";
/// One step of a plan.
pub const STEP: &str = "<|step|>";
/// Cyore's reply ends.
pub const END: &str = "<|end|>";

/// The special tokens, in id order: they take ids 256, 257, … right after the bytes.
pub const SPECIALS: [&str; 8] = [PAD, USER, CYORE, CMD, CMD_END, OUTPUT, STEP, END];

/// A trained tokenizer: the ordered merge list. Merge `i` makes token id `256 + specials + i`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Bpe {
    pub specials: Vec<String>,
    pub merges: Vec<(u32, u32)>,
    /// (left, right) → (rank, new id). Rebuilt after loading, not saved.
    #[serde(skip)]
    ranks: HashMap<(u32, u32), (usize, u32)>,
}

/// What a piece of text is, for cutting it into chunks.
#[derive(Clone, Copy, PartialEq)]
enum Class {
    Letter,
    Digit,
    Space,
    Newline,
    Other,
}

fn class(b: u8) -> Class {
    match b {
        // Bytes ≥ 0x80 are parts of non-ASCII letters (é, ß, …): keep them with letters.
        b'a'..=b'z' | b'A'..=b'Z' | b'_' | 0x80..=0xFF => Class::Letter,
        b'0'..=b'9' => Class::Digit,
        b' ' | b'\t' => Class::Space,
        b'\n' | b'\r' => Class::Newline,
        _ => Class::Other,
    }
}

/// Cut plain text (no special tokens) into chunks. A single space before a word or punctuation
/// joins it (" disk"), as in GPT-2, so words at the start of a line and after a space are
/// different tokens, which is how the model learns where spaces go.
pub fn chunks(text: &str) -> Vec<&str> {
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut start = 0;
    while start < bytes.len() {
        let mut end = start;
        // One space glued to a following letter/punctuation chunk.
        if bytes[end] == b' '
            && end + 1 < bytes.len()
            && matches!(class(bytes[end + 1]), Class::Letter | Class::Other)
        {
            end += 1;
        }
        let c = class(bytes[end]);
        end += 1;
        match c {
            // A digit or a newline is always its own chunk.
            Class::Digit | Class::Newline => {}
            _ => {
                while end < bytes.len() && class(bytes[end]) == c {
                    end += 1;
                }
            }
        }
        // `end` always lands on a UTF-8 boundary: multi-byte characters are all Letter bytes,
        // and a run of one class never stops inside one.
        out.push(&text[start..end]);
        start = end;
    }
    out
}

/// Split text into (is_special, piece) parts: special tokens found left to right.
fn split_specials<'a>(text: &'a str, specials: &[String]) -> Vec<(Option<usize>, &'a str)> {
    let mut out = Vec::new();
    let mut rest = text;
    while !rest.is_empty() {
        // The earliest special token in the rest of the text.
        let next = specials
            .iter()
            .enumerate()
            .filter_map(|(i, s)| rest.find(s.as_str()).map(|at| (at, i, s.len())))
            .min();
        match next {
            Some((at, i, len)) => {
                if at > 0 {
                    out.push((None, &rest[..at]));
                }
                out.push((Some(i), &rest[at..at + len]));
                rest = &rest[at + len..];
            }
            None => {
                out.push((None, rest));
                rest = "";
            }
        }
    }
    out
}

impl Bpe {
    fn first_merge_id(&self) -> u32 {
        (256 + self.specials.len()) as u32
    }

    /// Total number of tokens: bytes + specials + merges.
    pub fn vocab_size(&self) -> usize {
        256 + self.specials.len() + self.merges.len()
    }

    /// The id of a special token such as `CMD`.
    pub fn special_id(&self, name: &str) -> Option<u32> {
        self.specials
            .iter()
            .position(|s| s == name)
            .map(|i| (256 + i) as u32)
    }

    fn rebuild_ranks(&mut self) {
        let first = self.first_merge_id();
        self.ranks = self
            .merges
            .iter()
            .enumerate()
            .map(|(rank, &pair)| (pair, (rank, first + rank as u32)))
            .collect();
    }

    /// Learn merges from `texts` until the vocabulary has `vocab_size` tokens (or no pair occurs
    /// twice). Deterministic: counts are exact, and a tie goes to the smaller pair of ids.
    pub fn train(texts: &[&str], vocab_size: usize) -> Bpe {
        let specials: Vec<String> = SPECIALS.iter().map(|s| s.to_string()).collect();
        let mut bpe = Bpe {
            specials,
            merges: Vec::new(),
            ranks: HashMap::new(),
        };

        // Count each distinct chunk once (a corpus has millions of chunks but only tens of
        // thousands of distinct ones), as a sequence of byte ids.
        let mut counts: HashMap<&str, u64> = HashMap::new();
        for text in texts {
            for (special, piece) in split_specials(text, &bpe.specials) {
                if special.is_none() {
                    for chunk in chunks(piece) {
                        *counts.entry(chunk).or_default() += 1;
                    }
                }
            }
        }
        // Sorted, so the work below happens in the same order every run.
        let mut words: Vec<(Vec<u32>, u64)> = counts
            .into_iter()
            .map(|(chunk, n)| (chunk.bytes().map(u32::from).collect(), n))
            .collect();
        words.sort();

        let mut next_id = bpe.first_merge_id();
        while (next_id as usize) < vocab_size {
            // Count adjacent pairs, weighted by how often each chunk occurs.
            let mut pairs: HashMap<(u32, u32), u64> = HashMap::new();
            for (ids, n) in &words {
                for w in ids.windows(2) {
                    *pairs.entry((w[0], w[1])).or_default() += n;
                }
            }
            // Most frequent; on a tie the smallest pair, so the result never depends on hashing.
            let best = pairs
                .into_iter()
                .filter(|&(_, n)| n >= 2)
                .max_by(|a, b| a.1.cmp(&b.1).then(b.0.cmp(&a.0)));
            let Some((pair, _)) = best else { break };
            for (ids, _) in &mut words {
                merge_in_place(ids, pair, next_id);
            }
            bpe.merges.push(pair);
            next_id += 1;
        }
        bpe.rebuild_ranks();
        bpe
    }

    /// Apply the merges to one chunk: repeatedly merge the adjacent pair learned earliest.
    fn encode_chunk(&self, chunk: &str, out: &mut Vec<u32>) {
        let mut ids: Vec<u32> = chunk.bytes().map(u32::from).collect();
        while ids.len() >= 2 {
            let best = ids
                .windows(2)
                .filter_map(|w| self.ranks.get(&(w[0], w[1])))
                .min_by_key(|(rank, _)| *rank);
            let Some(&(rank, id)) = best else { break };
            merge_in_place(&mut ids, self.merges[rank], id);
        }
        out.extend(ids);
    }

    /// Text (which may contain special tokens) → token ids.
    pub fn encode(&self, text: &str) -> Vec<u32> {
        let mut cache: HashMap<&str, Vec<u32>> = HashMap::new();
        let mut out = Vec::new();
        for (special, piece) in split_specials(text, &self.specials) {
            match special {
                Some(i) => out.push((256 + i) as u32),
                None => {
                    for chunk in chunks(piece) {
                        let ids = cache.entry(chunk).or_insert_with(|| {
                            let mut v = Vec::new();
                            self.encode_chunk(chunk, &mut v);
                            v
                        });
                        out.extend_from_slice(ids);
                    }
                }
            }
        }
        out
    }

    /// The bytes one token stands for (a special token gives its name).
    pub fn token_bytes(&self, id: u32) -> Vec<u8> {
        let mut out = Vec::new();
        self.push_bytes(id, &mut out);
        out
    }

    fn push_bytes(&self, id: u32, out: &mut Vec<u8>) {
        let first = self.first_merge_id();
        if id < 256 {
            out.push(id as u8);
        } else if id < first {
            out.extend_from_slice(self.specials[(id - 256) as usize].as_bytes());
        } else if let Some(&(a, b)) = self.merges.get((id - first) as usize) {
            self.push_bytes(a, out);
            self.push_bytes(b, out);
        }
        // An id past the vocabulary decodes to nothing (never produced by a trained model).
    }

    /// Token ids → text. Invalid UTF-8 (a model can stop in the middle of a character) is
    /// replaced with U+FFFD rather than failing.
    pub fn decode(&self, ids: &[u32]) -> String {
        let mut bytes = Vec::new();
        for &id in ids {
            self.push_bytes(id, &mut bytes);
        }
        String::from_utf8_lossy(&bytes).into_owned()
    }

    pub fn to_json(&self) -> Result<String, String> {
        serde_json::to_string(self).map_err(|e| e.to_string())
    }

    pub fn from_json(json: &str) -> Result<Bpe, String> {
        let mut bpe: Bpe = serde_json::from_str(json).map_err(|e| format!("tokenizer: {e}"))?;
        if bpe.specials != SPECIALS {
            return Err("tokenizer: unexpected special tokens".to_string());
        }
        let first = bpe.first_merge_id();
        for (i, &(a, b)) in bpe.merges.iter().enumerate() {
            // A merge may only use tokens that exist before it.
            if a >= first + i as u32 || b >= first + i as u32 {
                return Err(format!("tokenizer: merge {i} uses an unknown token"));
            }
        }
        bpe.rebuild_ranks();
        Ok(bpe)
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        std::fs::write(path, self.to_json()? + "\n")
            .map_err(|e| format!("could not write {}: {e}", path.display()))
    }

    pub fn load(path: &Path) -> Result<Bpe, String> {
        let json = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        Bpe::from_json(&json)
    }
}

/// Replace every non-overlapping `pair` in `ids` (left to right) with `new`.
fn merge_in_place(ids: &mut Vec<u32>, pair: (u32, u32), new: u32) {
    let mut out = 0;
    let mut i = 0;
    while i < ids.len() {
        if i + 1 < ids.len() && ids[i] == pair.0 && ids[i + 1] == pair.1 {
            ids[out] = new;
            i += 2;
        } else {
            ids[out] = ids[i];
            i += 1;
        }
        out += 1;
    }
    ids.truncate(out);
}

#[cfg(test)]
mod tests {
    use super::*;

    const CORPUS: &str = "\
<|user|>show the files in Downloads<|cyore|><|cmd|>ls -la Downloads<|/cmd|><|end|>
<|user|>show the files in Documents<|cyore|><|cmd|>ls -la Documents<|/cmd|><|end|>
<|output|>$ df -h
Filesystem      Size  Used Avail Use% Mounted on
/dev/sda2       234G  194G   40G  83% /
<|user|>what does this mean<|cyore|>Your main disk (/) is 83% full.<|end|>
<|user|>how much disk space<|cyore|><|cmd|>df -h<|/cmd|><|end|>";

    fn trained() -> Bpe {
        Bpe::train(&[CORPUS, CORPUS], 400)
    }

    #[test]
    fn test_chunks() {
        assert_eq!(chunks("ls -la Downloads"), ["ls", " -", "la", " Downloads"]);
        // Digits are single chunks; runs of spaces stay together; a newline stands alone.
        assert_eq!(chunks("83%  ok\nx"), ["8", "3", "%", "  ", "ok", "\n", "x"]);
        assert_eq!(chunks("/var/log"), ["/", "var", "/", "log"]);
        assert_eq!(chunks("café 12"), ["café", " ", "1", "2"]);
        assert_eq!(chunks(""), Vec::<&str>::new());
    }

    #[test]
    fn test_round_trip() {
        let bpe = trained();
        for s in [
            CORPUS,
            "",
            "/var/log/syslog 192.168.1.4 83% 1,234,567 bytes",
            "naïve café ünïcödé — 東京 🚀",
            "tabs\tand\r\nwindows lines\n\n  indented",
            "never seen: zxqv wqzz <|notspecial|> <|user",
        ] {
            assert_eq!(bpe.decode(&bpe.encode(s)), s, "{s:?}");
        }
    }

    #[test]
    fn test_specials_are_single_tokens() {
        let bpe = trained();
        let ids = bpe.encode("<|cmd|>ls -la<|/cmd|>");
        assert_eq!(ids[0], bpe.special_id(CMD).unwrap());
        assert_eq!(*ids.last().unwrap(), bpe.special_id(CMD_END).unwrap());
        assert_eq!(
            ids.iter()
                .filter(|&&i| (256..256 + SPECIALS.len() as u32).contains(&i))
                .count(),
            2
        );
    }

    #[test]
    fn test_merges_compress() {
        let bpe = trained();
        assert!(bpe.vocab_size() > 300, "{} tokens", bpe.vocab_size());
        // Frequent text costs fewer tokens than bytes.
        let text = "show the files in Downloads";
        assert!(bpe.encode(text).len() * 2 < text.len());
        // Digits are never merged.
        assert_eq!(bpe.encode("83").len(), 2);
    }

    #[test]
    fn test_deterministic_training() {
        assert_eq!(trained().merges, trained().merges);
    }

    #[test]
    fn test_save_load() {
        let bpe = trained();
        let loaded = Bpe::from_json(&bpe.to_json().unwrap()).unwrap();
        assert_eq!(loaded, bpe);
        assert_eq!(loaded.encode(CORPUS), bpe.encode(CORPUS));
        // A merge that refers to a later token is rejected.
        let bad = r#"{"specials":["<|pad|>","<|user|>","<|cyore|>","<|cmd|>","<|/cmd|>","<|output|>","<|step|>","<|end|>"],"merges":[[300,1]]}"#;
        assert!(Bpe::from_json(bad).is_err());
    }

    #[test]
    fn test_merge_in_place() {
        let mut ids = vec![1, 2, 1, 2, 2, 1, 2];
        merge_in_place(&mut ids, (1, 2), 9);
        assert_eq!(ids, [9, 9, 2, 9]);
        let mut ids = vec![5, 5, 5];
        merge_in_place(&mut ids, (5, 5), 7);
        assert_eq!(ids, [7, 5]);
    }
}
