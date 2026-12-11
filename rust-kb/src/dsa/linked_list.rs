//! title: A singly linked list with Option<Box<Node>>: push, pop and reverse
//! ask: how do i implement a linked list in rust
//! ask: singly linked list with option box in rust
//! ask: reverse a linked list in rust
//! ask: why is a linked list hard in rust
//! dev: rust code for a stack made of boxed nodes that can be flipped in place
//! explain: Each node owns the next through Option<Box<Node>>; push and pop at the head are O(1), and reversing re-points every node in O(n) time and O(1) extra space. Option::take moves a node out while leaving None behind, which keeps the borrow checker happy. In real code a Vec or VecDeque is almost always better: contiguous memory is far faster to walk. Pitfall: the default drop is recursive and can overflow the stack on a long list, so drop iteratively.

// --- answer ---
struct Node<T> {
    value: T,
    next: Option<Box<Node<T>>>,
}

/// A singly linked list used as a stack: push and pop at the head.
pub struct List<T> {
    head: Option<Box<Node<T>>>,
}

// Written by hand: #[derive(Default)] would demand T: Default.
impl<T> Default for List<T> {
    fn default() -> Self {
        Self { head: None }
    }
}

impl<T> List<T> {
    /// O(1): the new node takes over the old head.
    pub fn push(&mut self, value: T) {
        let next = self.head.take();
        self.head = Some(Box::new(Node { value, next }));
    }

    /// O(1): unlink the head and return its value.
    pub fn pop(&mut self) -> Option<T> {
        let node = self.head.take()?;
        self.head = node.next;
        Some(node.value)
    }

    /// O(n) time, O(1) space: turn every link around.
    pub fn reverse(&mut self) {
        let (mut prev, mut cur) = (None, self.head.take());
        while let Some(mut node) = cur {
            cur = node.next.take(); // detach the rest of the list
            node.next = prev; // point this node backwards
            prev = Some(node);
        }
        self.head = prev;
    }
}

impl<T> Drop for List<T> {
    // Iterative: the default recursive drop can overflow the stack.
    fn drop(&mut self) {
        while self.pop().is_some() {}
    }
}
// --- end ---

#[cfg(test)]
mod tests {
    use super::*;

    /// Empties the list, front to back.
    fn drain<T>(list: &mut List<T>) -> Vec<T> {
        std::iter::from_fn(|| list.pop()).collect()
    }

    #[test]
    fn test_push_pop_reverse() {
        let mut list = List::default();
        assert_eq!(list.pop(), None);
        list.reverse(); // empty: no-op
        for x in 1..=4 {
            list.push(x);
        }
        assert_eq!(list.pop(), Some(4)); // last in, first out
        list.reverse();
        assert_eq!(list.pop(), Some(1));
        list.push(9);
        assert_eq!(drain(&mut list), [9, 2, 3]);
        assert_eq!(list.pop(), None);
    }

    #[test]
    fn test_single_and_long() {
        let mut one = List::default();
        one.push("a".to_string()); // T needs no Default
        one.reverse();
        assert_eq!(drain(&mut one), ["a"]);
        let mut long = List::default();
        for x in 0..200_000 {
            long.push(x);
        }
        long.reverse();
        assert_eq!(long.pop(), Some(0));
        // Dropping 200k nodes must not overflow the stack.
    }
}
