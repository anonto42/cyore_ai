//! title: Sorting in Rust: sort, sort_unstable, keys, comparator chains and a custom Ord
//! ask: how do i sort a vector in rust
//! ask: sort a vec of structs by a field in rust
//! ask: how to sort floats in rust
//! ask: rust sort by multiple keys with then_with
//! ask: implement ord for a struct so i can sort it in rust
//! ask: what is the difference between sort and sort_unstable in rust
//! dev: order a list of records by score and break ties by name using rust
//! explain: Rust's slice sorts take O(n log n) time. sort is stable (equal items keep their order) and needs O(n) extra space; sort_unstable is in place and usually faster for plain values. sort_by_key sorts by one field, sort_by takes a comparator, and then_with chains tie-breakers. f64 is not Ord because of NaN, so sort floats with total_cmp. Pitfall: a hand-written Ord must agree with PartialEq and PartialOrd, or sorting gives surprising orders.

// --- answer ---
use std::cmp::Ordering;

#[derive(PartialEq, Eq)]
pub struct Player {
    pub name: String,
    pub score: u32,
}

/// Natural order: highest score first, ties broken by name A to Z.
impl Ord for Player {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .score
            .cmp(&self.score)
            .then_with(|| self.name.cmp(&other.name))
    }
}

impl PartialOrd for Player {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other)) // must agree with Ord
    }
}

/// Plain values: stability cannot matter, so use the faster unstable sort.
pub fn sort_numbers(nums: &mut [i32]) {
    nums.sort_unstable();
}

/// f64 is only PartialOrd (NaN); total_cmp gives a total order.
pub fn sort_floats(xs: &mut [f64]) {
    xs.sort_by(f64::total_cmp);
}

/// Lowest score first; stable, so equal scores keep their order.
pub fn by_score(players: &mut [Player]) {
    players.sort_by_key(|p| p.score);
}

/// Shortest name first, then A to Z: a comparator chain.
pub fn by_name_length(players: &mut [Player]) {
    players.sort_by(|a, b| a.name.len().cmp(&b.name.len()).then(a.name.cmp(&b.name)));
}
// --- end ---

#[cfg(test)]
mod tests {
    use super::*;

    fn p(name: &str, score: u32) -> Player {
        Player {
            name: name.to_string(),
            score,
        }
    }

    fn names(players: &[Player]) -> Vec<&str> {
        players.iter().map(|p| p.name.as_str()).collect()
    }

    #[test]
    fn test_numbers_and_floats() {
        let mut nums = [5, -1, 3, 3, 0];
        sort_numbers(&mut nums);
        assert_eq!(nums, [-1, 0, 3, 3, 5]);
        let mut empty: [i32; 0] = [];
        sort_numbers(&mut empty);
        let mut xs = [2.5, f64::NAN, -1.0, 0.0];
        sort_floats(&mut xs);
        assert_eq!(&xs[..3], [-1.0, 0.0, 2.5]);
        assert!(xs[3].is_nan()); // total_cmp puts positive NaN last
    }

    #[test]
    fn test_custom_ord_and_keys() {
        let mut players = vec![p("cy", 7), p("al", 9), p("bo", 7), p("dee", 1)];
        players.sort();
        assert_eq!(names(&players), ["al", "bo", "cy", "dee"]);
        // Stable: "bo" stays before "cy" (both 7).
        by_score(&mut players);
        assert_eq!(names(&players), ["dee", "bo", "cy", "al"]);
        by_name_length(&mut players);
        assert_eq!(names(&players), ["al", "bo", "cy", "dee"]);
        assert!(p("a", 9) < p("a", 1)); // higher score sorts first
        let mut one = vec![p("solo", 1)];
        by_score(&mut one);
        assert_eq!(names(&one), ["solo"]);
    }
}
