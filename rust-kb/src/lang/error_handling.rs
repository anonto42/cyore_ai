//! title: Custom error types and the ? operator
//! ask: how do i make a custom error type in rust
//! ask: how does the question mark operator work with result in rust
//! ask: how do i implement std error error in rust
//! ask: how do i convert one error type into another in rust
//! ask: best way to handle errors in a rust library
//! dev: my function can fail in two different ways, how should it report that in rust
//! explain: Library code returns Result<T, E> with its own error enum, one variant per way to fail, so callers can match on the cause. Implement Display for a readable message and std::error::Error so it works with other error tools. A From impl lets ? convert a lower-level error automatically while it returns early. Do not panic or print inside a library; return the error and let the caller decide.

// --- answer ---
use std::fmt;
use std::num::ParseIntError;

/// Every way `parse_age` can fail.
#[derive(Debug, PartialEq)]
pub enum AgeError {
    NotANumber(ParseIntError),
    TooOld(u32),
}

impl fmt::Display for AgeError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            AgeError::NotANumber(e) => write!(f, "not a number: {e}"),
            AgeError::TooOld(age) => write!(f, "{age} is too old"),
        }
    }
}

impl std::error::Error for AgeError {}

/// Lets `?` turn a ParseIntError into an AgeError.
impl From<ParseIntError> for AgeError {
    fn from(e: ParseIntError) -> Self {
        AgeError::NotANumber(e)
    }
}

/// Parses an age in years, rejecting impossible ones.
pub fn parse_age(text: &str) -> Result<u32, AgeError> {
    let age: u32 = text.trim().parse()?; // converts the error and returns early
    if age > 150 {
        return Err(AgeError::TooOld(age));
    }
    Ok(age)
}
// --- end ---

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_age() {
        assert_eq!(parse_age(" 42 "), Ok(42));
        assert_eq!(parse_age("200"), Err(AgeError::TooOld(200)));
        let err = parse_age("abc").unwrap_err();
        assert!(matches!(err, AgeError::NotANumber(_)));
        assert!(err.to_string().starts_with("not a number"));
        let boxed: Box<dyn std::error::Error> = Box::new(AgeError::TooOld(151));
        assert_eq!(boxed.to_string(), "151 is too old");
    }
}
