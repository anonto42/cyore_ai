//! title: Box, Rc and RefCell
//! ask: what is box in rust
//! ask: when should i use rc in rust
//! ask: what is refcell and interior mutability in rust
//! ask: how do i share a mutable value between owners in rust
//! ask: example of rc refcell rust
//! dev: how do i build a recursive type like a linked list in rust
//! explain: Box<T> puts a value on the heap with one owner; use it for recursive types whose size is otherwise unknown. Rc<T> counts references so several owners share one value, read-only, on a single thread. RefCell<T> moves the borrow check to run time so you can mutate through a shared reference. Rc<RefCell<T>> gives shared and mutable data. Pitfall: two overlapping borrow_mut calls panic, and Rc cycles leak, so break them with Weak.

// --- answer ---
use std::cell::RefCell;
use std::rc::Rc;

/// A recursive type needs `Box`: otherwise its size would be infinite.
pub enum List {
    Cons(i32, Box<List>),
    Nil,
}

pub fn sum(list: &List) -> i32 {
    match list {
        List::Cons(value, rest) => value + sum(rest),
        List::Nil => 0,
    }
}

/// Shared, mutable log: `Rc` for many owners, `RefCell` to mutate.
pub type Log = Rc<RefCell<Vec<String>>>;

pub struct Logger {
    log: Log,
}

impl Logger {
    pub fn new(log: &Log) -> Self {
        Logger {
            log: Rc::clone(log),
        } // cheap: bumps a counter
    }

    /// `&self`, yet it mutates: the borrow is checked at run time.
    pub fn write(&self, line: &str) {
        self.log.borrow_mut().push(line.to_string());
    }
}
// --- end ---

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_box_list() {
        let list = List::Cons(1, Box::new(List::Cons(2, Box::new(List::Nil))));
        assert_eq!(sum(&list), 3);
    }

    #[test]
    fn test_rc_refcell() {
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let a = Logger::new(&log);
        let b = Logger::new(&log);
        a.write("one");
        b.write("two");
        assert_eq!(Rc::strong_count(&log), 3);
        assert_eq!(*log.borrow(), ["one", "two"]);
    }
}
