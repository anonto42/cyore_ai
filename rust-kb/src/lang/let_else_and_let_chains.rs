//! title: let-else, let chains, slice patterns and match guards
//! ask: what is let else in rust
//! ask: how do i use let chains in rust
//! ask: how do i match on a slice in rust
//! ask: what is a match guard in rust
//! ask: example of if let with && condition rust 2024
//! dev: return early when a pattern does not match without nesting in rust
//! explain: let-else binds a pattern or runs an else block that must leave (return, break or continue), keeping the happy path unindented. Edition 2024 let chains join if let and plain conditions with &&, like if let Some(x) = a && x > 0. Slice patterns such as [first, .., last] or [] match on length and contents, and a match guard (if cond after a pattern) adds a test. Order arms from specific to general: the first match wins.

// --- answer ---
/// let-else: bind or leave early, with no nesting.
pub fn parse_pair(line: &str) -> Result<(String, i32), String> {
    let Some((key, value)) = line.split_once('=') else {
        return Err(format!("no '=' in {line}"));
    };
    let Ok(n) = value.trim().parse::<i32>() else {
        return Err(format!("not a number: {value}"));
    };
    Ok((key.trim().to_string(), n))
}

/// Let chain (edition 2024): a pattern and a condition in one `if`.
pub fn positive_first(nums: &[i32]) -> Option<i32> {
    if let Some(&x) = nums.first()
        && x > 0
    {
        Some(x)
    } else {
        None
    }
}

/// Slice patterns plus match guards; the first matching arm wins.
pub fn describe(nums: &[i32]) -> String {
    match nums {
        [] => "empty".to_string(),
        [one] if *one < 0 => format!("one negative: {one}"),
        [one] => format!("one: {one}"),
        [first, .., last] if first == last => format!("same ends: {first}"),
        [first, rest @ ..] => format!("{first} then {} more", rest.len()),
    }
}
// --- end ---

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_patterns() {
        assert_eq!(parse_pair("a = 3"), Ok(("a".to_string(), 3)));
        assert_eq!(parse_pair("a"), Err("no '=' in a".to_string()));
        assert!(parse_pair("a=x").is_err());
        assert_eq!(positive_first(&[5, -1]), Some(5));
        assert_eq!(positive_first(&[-5]), None);
        assert_eq!(positive_first(&[]), None);
        assert_eq!(describe(&[]), "empty");
        assert_eq!(describe(&[-2]), "one negative: -2");
        assert_eq!(describe(&[2]), "one: 2");
        assert_eq!(describe(&[1, 9, 1]), "same ends: 1");
        assert_eq!(describe(&[1, 2, 3]), "1 then 2 more");
    }
}
