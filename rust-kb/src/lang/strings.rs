//! title: String, &str, chars and parsing
//! ask: what is the difference between string and &str in rust
//! ask: how do i split a string in rust
//! ask: how do i parse a string to a number in rust
//! ask: how do i iterate over the characters of a string in rust
//! ask: how do i build a string with format and push in rust
//! dev: why does len give a different number than the count of letters in rust
//! explain: String is an owned, growable UTF-8 buffer; &str is a borrowed view into string data, so take &str in parameters. len counts bytes, not characters: a non-ASCII letter like é takes two bytes, so use chars() for characters and never slice in the middle of one. Build text with format!, push or push_str, split with split, split_whitespace or lines, and parse numbers with parse, which returns a Result you must handle.

// --- answer ---
/// Bytes vs characters: `len()` counts UTF-8 bytes.
pub fn sizes(text: &str) -> (usize, usize) {
    (text.len(), text.chars().count())
}

/// Building an owned String from borrowed pieces.
pub fn greeting(name: &str, times: u32) -> String {
    let mut out = format!("hello {name}");
    for _ in 0..times {
        out.push('!'); // push adds one char, push_str a &str
    }
    out
}

/// Splits "1, 2, x" and keeps the parts that parse as numbers.
pub fn parse_numbers(csv: &str) -> Vec<i64> {
    csv.split(',')
        .filter_map(|part| part.trim().parse::<i64>().ok())
        .collect()
}

/// Reverses by characters, so multi-byte letters stay whole.
pub fn reversed(text: &str) -> String {
    text.chars().rev().collect()
}

/// Safe "first n characters" (slicing by bytes could split a letter).
pub fn prefix(text: &str, n: usize) -> &str {
    match text.char_indices().nth(n) {
        Some((byte, _)) => &text[..byte],
        None => text,
    }
}
// --- end ---

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_strings() {
        assert_eq!(sizes("héllo"), (6, 5));
        assert_eq!(greeting("ada", 2), "hello ada!!");
        assert_eq!(parse_numbers("1, 2, x, -3"), [1, 2, -3]);
        assert_eq!(reversed("añb"), "bña");
        assert_eq!(prefix("héllo", 2), "hé");
        assert_eq!(prefix("hi", 5), "hi");
        let owned: String = "abc".to_string();
        assert_eq!(sizes(&owned), (3, 3)); // &String coerces to &str
    }
}
