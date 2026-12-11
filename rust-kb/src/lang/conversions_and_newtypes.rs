//! title: From, TryFrom and the newtype pattern
//! ask: how do i implement from and into in rust
//! ask: what is tryfrom in rust
//! ask: what is the newtype pattern in rust
//! ask: how do i convert between my own types in rust
//! ask: example of a validated wrapper type rust
//! dev: stop mixing up meters and seconds that are both f64 in rust
//! explain: A newtype is a one-field struct like Meters(f64) that makes the compiler catch mix-ups between values with the same underlying type, at no run-time cost. Implement From for conversions that always succeed; you get into() for free. Implement TryFrom when the input must be checked, returning an error for bad values, so every value of the type is known to be valid. Prefer implementing From over Into.

// --- answer ---
/// Newtypes: same f64 inside, but the compiler keeps them apart.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Meters(pub f64);

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Feet(pub f64);

/// Always succeeds, so `From`; `Into` comes for free.
impl From<Feet> for Meters {
    fn from(feet: Feet) -> Self {
        Meters(feet.0 * 0.3048)
    }
}

/// A percentage that is always 0..=100: the field is private.
#[derive(Debug, PartialEq)]
pub struct Percent(u8);

impl Percent {
    pub fn value(&self) -> u8 {
        self.0
    }
}

/// May fail, so `TryFrom` with an error type.
impl TryFrom<i32> for Percent {
    type Error = String;

    fn try_from(n: i32) -> Result<Self, Self::Error> {
        match u8::try_from(n) {
            Ok(p) if p <= 100 => Ok(Percent(p)),
            _ => Err(format!("{n} is not a percentage")),
        }
    }
}

/// Only accepts Meters, never a bare f64 or Feet.
pub fn total(parts: &[Meters]) -> Meters {
    Meters(parts.iter().map(|m| m.0).sum())
}
// --- end ---

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_conversions() {
        let m: Meters = Feet(10.0).into();
        assert!((m.0 - 3.048).abs() < 1e-9);
        assert_eq!(total(&[Meters(1.0), Meters::from(Feet(0.0))]), Meters(1.0));
        assert_eq!(Percent::try_from(42).map(|p| p.value()), Ok(42));
        assert!(Percent::try_from(101).is_err());
        let neg: Result<Percent, _> = (-1).try_into();
        assert!(neg.is_err());
    }
}
