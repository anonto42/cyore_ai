//! title: Traits, generics and trait bounds
//! ask: how do i define a trait in rust
//! ask: how do generics with trait bounds work in rust
//! ask: what is a where clause in rust
//! ask: what does impl trait mean in rust
//! ask: how do i give a trait a default method in rust
//! dev: write one function that works for many types sharing a behaviour in rust
//! explain: A trait names a behaviour that types can implement, like an interface; a default method gives every implementor that code for free. A generic function with a bound such as T: Summary accepts any type with that trait, and the compiler makes a fast copy per type. A where clause keeps long bounds readable. impl Trait in an argument is short for a generic, and in a return type it hides the concrete type. Keep bounds as small as the body needs.

// --- answer ---
use std::fmt::Display;

pub trait Summary {
    /// Required: every type must write this.
    fn title(&self) -> String;

    /// Default method: implementors get it unless they override it.
    fn summary(&self) -> String {
        format!("[{}]", self.title())
    }
}

pub struct Post {
    pub heading: String,
}

impl Summary for Post {
    fn title(&self) -> String {
        self.heading.clone()
    }
}

/// Generic with a bound: works for any `T` that implements Summary.
pub fn headline<T: Summary>(item: &T) -> String {
    item.summary().to_uppercase()
}

/// A `where` clause keeps several bounds readable.
pub fn labelled<T, L>(item: &T, label: L) -> String
where
    T: Summary,
    L: Display,
{
    format!("{label}: {}", item.title())
}

/// `impl Trait` as an argument (any iterator of numbers) and as a return type.
pub fn doubled(nums: impl Iterator<Item = i32>) -> impl Iterator<Item = i32> {
    nums.map(|n| n * 2)
}
// --- end ---

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_traits_and_generics() {
        let post = Post {
            heading: "rust".to_string(),
        };
        assert_eq!(post.summary(), "[rust]");
        assert_eq!(headline(&post), "[RUST]");
        assert_eq!(labelled(&post, 1), "1: rust");
        let v: Vec<i32> = doubled([1, 2, 3].into_iter()).collect();
        assert_eq!(v, [2, 4, 6]);
    }
}
