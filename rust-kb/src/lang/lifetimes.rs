//! title: Lifetimes in functions and structs
//! ask: what are lifetimes in rust
//! ask: how do i return a reference from a function in rust
//! ask: what does 'a mean in rust
//! ask: how do i store a &str in a struct in rust
//! ask: what are the lifetime elision rules in rust
//! dev: the compiler says missing lifetime specifier, what do i do in rust
//! explain: A lifetime like 'a names how long a borrow is valid, so the compiler can prove no reference outlives its data. Elision fills them in for you: each input reference gets its own lifetime, a single input lifetime is given to the outputs, and with &self the output borrows from self. With two input references you must say which one the result borrows from. A struct holding a reference needs a lifetime parameter; if that gets awkward, own a String.

// --- answer ---
/// Two inputs: `'a` says the result lives as long as both of them.
pub fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

/// One input reference: elision gives the output the same lifetime.
pub fn first_word(text: &str) -> &str {
    text.split_whitespace().next().unwrap_or("")
}

/// A struct that borrows text; it cannot outlive that text.
pub struct Excerpt<'a> {
    pub part: &'a str,
}

impl<'a> Excerpt<'a> {
    /// The result borrows the original text, not `self`.
    pub fn first_sentence(text: &'a str) -> Excerpt<'a> {
        let part = text.split('.').next().unwrap_or(text);
        Excerpt { part }
    }

    /// With `&self`, elision ties the output to `self`.
    pub fn trimmed(&self) -> &str {
        self.part.trim()
    }
}
// --- end ---

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lifetimes() {
        let long = String::from("rustacean");
        {
            let short = String::from("crab");
            assert_eq!(longest(&long, &short), "rustacean");
        }
        assert_eq!(first_word("  hello world"), "hello");
        assert_eq!(first_word(""), "");
        let text = String::from(" Call me Ishmael. Some years ago.");
        let ex = Excerpt::first_sentence(&text);
        assert_eq!(ex.part, " Call me Ishmael");
        assert_eq!(ex.trimmed(), "Call me Ishmael");
    }
}
