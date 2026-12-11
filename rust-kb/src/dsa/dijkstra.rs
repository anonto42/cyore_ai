//! title: Dijkstra's shortest paths with a BinaryHeap
//! ask: how do i implement dijkstra in rust
//! ask: shortest path in a weighted graph in rust
//! ask: dijkstra with binaryheap and reverse in rust
//! ask: rust code for single source shortest paths
//! dev: cheapest route cost from one city to all others with rust
//! explain: Dijkstra's algorithm settles nodes cheapest first: a min-heap (BinaryHeap<Reverse<(cost, node)>>) pops the closest unsettled node, and each of its edges may lower a neighbour's cost. O((V + E) log V) time, O(V + E) space. Rust's heap has no decrease-key, so push a new entry and skip popped entries costlier than the best known (stale). Use it for non-negative weights; negative weights need Bellman-Ford, and equal weights just BFS.

// --- answer ---
use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// Cheapest cost from `start` to each node; None = unreachable.
/// graph[u] lists (v, weight) edges, with every v below graph.len().
pub fn dijkstra(graph: &[Vec<(usize, u64)>], start: usize) -> Vec<Option<u64>> {
    let mut dist: Vec<Option<u64>> = vec![None; graph.len()];
    if start >= graph.len() {
        return dist;
    }
    dist[start] = Some(0);
    // Reverse turns the max-heap into a min-heap: the cheapest node pops first.
    let mut heap = BinaryHeap::from([Reverse((0, start))]);
    while let Some(Reverse((cost, u))) = heap.pop() {
        // A node can be queued several times; skip entries beaten by a cheaper path.
        if dist[u].is_some_and(|best| cost > best) {
            continue;
        }
        for &(v, weight) in &graph[u] {
            let next = cost + weight;
            if dist[v].is_none_or(|best| next < best) {
                dist[v] = Some(next);
                heap.push(Reverse((next, v)));
            }
        }
    }
    dist
}
// --- end ---

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dijkstra() {
        // 0->1 costs 4, but 0->2->1 costs 1 + 2 = 3.
        let graph = vec![
            vec![(1, 4), (2, 1)],
            vec![(3, 1)],
            vec![(1, 2), (3, 5)],
            vec![],
            vec![(0, 1)], // 4 reaches 0, but nothing reaches 4
        ];
        assert_eq!(
            dijkstra(&graph, 0),
            [Some(0), Some(3), Some(1), Some(4), None]
        );
        assert_eq!(dijkstra(&graph, 3), [None, None, None, Some(0), None]);
        assert_eq!(dijkstra(&graph, 7), [None; 5]);
        assert!(dijkstra(&[], 0).is_empty());
    }

    #[test]
    fn test_zero_weights_and_cycles() {
        let graph = vec![vec![(1, 0)], vec![(0, 0), (2, 7)], vec![(2, 1)]];
        assert_eq!(dijkstra(&graph, 0), [Some(0), Some(0), Some(7)]);
    }
}
