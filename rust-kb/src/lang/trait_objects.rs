//! title: Trait objects and dynamic dispatch
//! ask: how do i store different types in one vec in rust
//! ask: what is dyn trait in rust
//! ask: what is the difference between generics and trait objects in rust
//! ask: example of box dyn trait rust
//! ask: when should i use dynamic dispatch in rust
//! dev: keep a list of plugins that each behave differently in rust
//! explain: A trait object such as Box<dyn Trait> lets one collection hold values of different types that share a trait; each call is looked up at run time through a vtable (dynamic dispatch). Generics are resolved at compile time instead: faster calls but one type per use. Use dyn when the set of types is open or mixed at run time, generics otherwise. A trait used as dyn must be object safe: no generic methods and no returning Self.

// --- answer ---
pub trait Sound {
    fn speak(&self) -> String;
}

pub struct Dog;
pub struct Cat {
    pub name: String,
}

impl Sound for Dog {
    fn speak(&self) -> String {
        "woof".to_string()
    }
}

impl Sound for Cat {
    fn speak(&self) -> String {
        format!("{} says meow", self.name)
    }
}

/// Dynamic dispatch: the Vec mixes types; each call goes through a vtable.
pub fn chorus(animals: &[Box<dyn Sound>]) -> Vec<String> {
    animals.iter().map(|a| a.speak()).collect()
}

/// Static dispatch: one compiled copy per concrete type, but no mixing.
pub fn twice<T: Sound>(animal: &T) -> String {
    format!("{0} {0}", animal.speak())
}
// --- end ---

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dispatch() {
        let zoo: Vec<Box<dyn Sound>> = vec![
            Box::new(Dog),
            Box::new(Cat {
                name: "tom".to_string(),
            }),
        ];
        assert_eq!(chorus(&zoo), ["woof", "tom says meow"]);
        assert_eq!(twice(&Dog), "woof woof");
    }
}
