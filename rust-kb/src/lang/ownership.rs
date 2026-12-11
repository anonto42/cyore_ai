//! title: Ownership, moves and borrowing
//! ask: what is ownership in rust
//! ask: how does borrowing work in rust
//! ask: explain move semantics in rust
//! ask: when should a function take a reference instead of a value in rust
//! dev: why can't i use a string after passing it to a function in rust
//! explain: Every value has one owner; when the owner goes out of scope the value is dropped. Passing a String by value moves it, so the caller can no longer use it. Borrow instead: &T lets many readers look at a value, &mut T lets exactly one writer change it, and neither takes ownership. Take &str and &[T] in parameters so callers can pass any string or slice.

// --- answer ---
/// Reads the text: borrows it, so the caller keeps ownership.
pub fn word_count(text: &str) -> usize {
    text.split_whitespace().count()
}

/// Changes the vector in place: one mutable borrow at a time.
pub fn add_greeting(names: &mut Vec<String>) {
    names.push(String::from("hello"));
}

/// Takes ownership and gives a new value back.
pub fn shout(mut text: String) -> String {
    text.make_ascii_uppercase();
    text
}

pub fn demo() -> (usize, String) {
    let mut names = vec![String::from("ada")];
    add_greeting(&mut names); // mutable borrow ends here
    let count = word_count(&names[0]); // shared borrow
    let loud = shout(names.remove(0)); // the String moves into `shout`
    (count, loud)
}
// --- end ---

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_borrow_and_move() {
        assert_eq!(word_count("a b  c"), 3);
        let mut names = Vec::new();
        add_greeting(&mut names);
        assert_eq!(names, ["hello"]);
        assert_eq!(shout("hi".to_string()), "HI");
        assert_eq!(demo(), (1, "ADA".to_string()));
    }
}
