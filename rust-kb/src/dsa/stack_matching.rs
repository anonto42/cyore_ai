//! title: Balanced brackets with a Vec as a stack
//! ask: check balanced parentheses in rust
//! ask: how to use a vec as a stack in rust
//! ask: valid brackets problem in rust
//! ask: match opening and closing brackets in a string rust
//! dev: rust function to tell whether every ( [ { in some text is properly closed
//! explain: Push the closer each opener expects onto a stack (a Vec, using push and pop); each closer must match the top, and the stack must be empty at the end. One pass: O(n) time, O(n) space in the worst case of all openers. Use a stack whenever the most recent unfinished thing must be finished first: brackets, undo, expression parsing. Pitfall: a closer with an empty stack and openers left over at the end are both errors.

// --- answer ---
/// Checks that every (, [ and { in `s` is closed in order; other characters are ignored.
/// Err holds the byte index of the first bad closer, or of the first unclosed opener.
pub fn check_brackets(s: &str) -> Result<(), usize> {
    // Each entry: the closer we expect, and where its opener was. Innermost last.
    let mut stack: Vec<(char, usize)> = Vec::new();
    for (i, c) in s.char_indices() {
        match c {
            '(' => stack.push((')', i)),
            '[' => stack.push((']', i)),
            '{' => stack.push(('}', i)),
            ')' | ']' | '}' => match stack.pop() {
                Some((expected, _)) if expected == c => {}
                _ => return Err(i), // wrong closer, or nothing open
            },
            _ => {}
        }
    }
    // Anything left was never closed.
    match stack.first() {
        Some(&(_, opened_at)) => Err(opened_at),
        None => Ok(()),
    }
}

pub fn is_balanced(s: &str) -> bool {
    check_brackets(s).is_ok()
}
// --- end ---

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_balanced() {
        assert!(is_balanced(""));
        assert!(is_balanced("()[]{}"));
        assert!(is_balanced("fn f(x: [u8; 2]) { g(x) }"));
        assert!(!is_balanced("("));
        assert!(!is_balanced(")"));
        assert!(!is_balanced("(]"));
        assert!(!is_balanced("([)]"));
    }

    #[test]
    fn test_error_positions() {
        assert_eq!(check_brackets("{[()]}"), Ok(()));
        assert_eq!(check_brackets("ab)"), Err(2));
        assert_eq!(check_brackets("(x]"), Err(2));
        assert_eq!(check_brackets("a(b(c)"), Err(1)); // first unclosed opener
        assert_eq!(check_brackets("é)"), Err(2)); // byte index
    }
}
