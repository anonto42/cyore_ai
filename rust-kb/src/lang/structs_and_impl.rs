//! title: Structs, impl blocks and methods
//! ask: how do i define a struct with methods in rust
//! ask: what is an impl block in rust
//! ask: what is the difference between self, &self and &mut self in rust
//! ask: how do i write a constructor in rust
//! ask: example of derive debug clone partialeq rust
//! dev: how can i attach functions to my own type in rust
//! explain: A struct groups named fields; an impl block adds functions to it. An associated function without self, usually called new, builds a value. Methods take &self to read, &mut self to change, or self to consume the value. derive writes common traits for you: Debug for {:?} printing, Clone for copies, PartialEq for ==. Keep fields private and expose methods when the type has rules to protect.

// --- answer ---
/// A bank account: the balance is private so only methods can change it.
#[derive(Debug, Clone, PartialEq)]
pub struct Account {
    owner: String,
    balance: u64,
}

impl Account {
    /// Associated function (no `self`): the usual constructor.
    pub fn new(owner: &str) -> Self {
        Self {
            owner: owner.to_string(),
            balance: 0,
        }
    }

    /// `&self`: read-only access.
    pub fn balance(&self) -> u64 {
        self.balance
    }

    /// `&mut self`: changes the value in place.
    pub fn deposit(&mut self, amount: u64) {
        self.balance += amount;
    }

    /// Returns `None` instead of going below zero.
    pub fn withdraw(&mut self, amount: u64) -> Option<u64> {
        self.balance = self.balance.checked_sub(amount)?;
        Some(self.balance)
    }

    /// `self`: consumes the account and hands back its owner.
    pub fn close(self) -> String {
        self.owner
    }
}
// --- end ---

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_account_methods() {
        let mut acc = Account::new("ada");
        acc.deposit(50);
        assert_eq!(acc.balance(), 50);
        assert_eq!(acc.withdraw(80), None);
        assert_eq!(acc.withdraw(20), Some(30));
        let copy = acc.clone();
        assert_eq!(copy, acc);
        assert!(format!("{acc:?}").contains("ada"));
        assert_eq!(acc.close(), "ada");
    }
}
