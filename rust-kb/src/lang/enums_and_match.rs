//! title: Enums with data and pattern matching
//! ask: how do enums work in rust
//! ask: how do i use match in rust
//! ask: what does if let do in rust
//! ask: example of the matches macro in rust
//! ask: how do i store data inside an enum variant in rust
//! dev: model a value that can be one of several shapes in rust
//! explain: An enum is a type that is exactly one of several variants, and each variant can carry its own data. match must cover every variant, so adding a variant makes the compiler point at every place to update. Use if let when you only care about one variant, and matches! for a quick true or false test. Avoid a catch-all _ arm when you can list the variants: it hides new ones.

// --- answer ---
/// Each variant carries different data.
#[derive(Debug, PartialEq)]
pub enum Shape {
    Circle { radius: f64 },
    Rect { width: f64, height: f64 },
    Point,
}

/// `match` is exhaustive: forget a variant and it does not compile.
pub fn area(shape: &Shape) -> f64 {
    match shape {
        Shape::Circle { radius } => std::f64::consts::PI * radius * radius,
        Shape::Rect { width, height } => width * height,
        Shape::Point => 0.0,
    }
}

/// `matches!` turns a pattern into a bool.
pub fn is_round(shape: &Shape) -> bool {
    matches!(shape, Shape::Circle { .. })
}

/// `if let` handles one variant and ignores the rest.
pub fn radius(shape: &Shape) -> Option<f64> {
    if let Shape::Circle { radius } = shape {
        Some(*radius)
    } else {
        None
    }
}
// --- end ---

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_shapes() {
        let c = Shape::Circle { radius: 1.0 };
        let r = Shape::Rect {
            width: 2.0,
            height: 3.0,
        };
        assert!((area(&c) - std::f64::consts::PI).abs() < 1e-9);
        assert!((area(&r) - 6.0).abs() < 1e-9);
        assert_eq!(area(&Shape::Point), 0.0);
        assert!(is_round(&c));
        assert!(!is_round(&r));
        assert_eq!(radius(&c), Some(1.0));
        assert_eq!(radius(&Shape::Point), None);
    }
}
