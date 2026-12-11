//! title: BTreeMap: sorted iteration and range queries
//! ask: how do i use btreemap in rust
//! ask: range query on a sorted map in rust
//! ask: btreemap vs hashmap in rust
//! ask: find the largest key less than or equal to x in rust
//! ask: iterate a map in sorted key order in rust
//! dev: rust code for all readings between two timestamps
//! explain: A BTreeMap keeps its keys sorted: insert, get and remove are O(log n), iteration is in key order, and range(a..b) visits the k keys in a range in O(log n + k). Use it instead of a HashMap (O(1) expected, unordered) when you need order: time series, floor/ceiling lookups, smallest or largest key. Pitfall: range panics if the start is after the end (or both bounds are the same excluded key), so check the bounds first.

// --- answer ---
use std::collections::BTreeMap;

/// Readings keyed by timestamp, kept in time order.
pub type Readings = BTreeMap<u64, i32>;

/// Readings with from <= time < to, in time order. O(log n + k).
pub fn between(readings: &Readings, from: u64, to: u64) -> Vec<(u64, i32)> {
    if from >= to {
        return Vec::new(); // range() would panic on a reversed range
    }
    readings.range(from..to).map(|(&t, &v)| (t, v)).collect()
}

/// The latest reading at or before `time` (a floor lookup).
pub fn at_or_before(readings: &Readings, time: u64) -> Option<(u64, i32)> {
    readings.range(..=time).next_back().map(|(&t, &v)| (t, v))
}

/// The first and last timestamps: the ends of the sorted keys, O(log n).
pub fn span(readings: &Readings) -> Option<(u64, u64)> {
    let (&first, _) = readings.first_key_value()?;
    let (&last, _) = readings.last_key_value()?;
    Some((first, last))
}
// --- end ---

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Readings {
        // Inserted out of order; the map sorts them.
        BTreeMap::from([(30, 7), (10, 5), (20, 6), (40, 9)])
    }

    #[test]
    fn test_sorted_iteration_and_ranges() {
        let r = sample();
        assert_eq!(r.keys().copied().collect::<Vec<_>>(), [10, 20, 30, 40]);
        assert_eq!(between(&r, 15, 40), [(20, 6), (30, 7)]);
        assert_eq!(between(&r, 10, 11), [(10, 5)]);
        assert_eq!(between(&r, 40, 10), []); // reversed: empty, no panic
        assert_eq!(between(&r, 20, 20), []);
        assert_eq!(between(&Readings::new(), 0, 99), []);
    }

    #[test]
    fn test_floor_and_span() {
        let r = sample();
        assert_eq!(at_or_before(&r, 25), Some((20, 6)));
        assert_eq!(at_or_before(&r, 30), Some((30, 7)));
        assert_eq!(at_or_before(&r, 5), None);
        assert_eq!(span(&r), Some((10, 40)));
        assert_eq!(span(&Readings::new()), None);
        assert_eq!(at_or_before(&Readings::new(), 5), None);
    }
}
