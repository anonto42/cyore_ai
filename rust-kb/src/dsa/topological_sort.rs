//! title: Topological sort with Kahn's algorithm, detecting cycles
//! ask: topological sort in rust
//! ask: kahn's algorithm in rust
//! ask: order tasks by their dependencies in rust
//! ask: detect a cycle in a directed graph in rust
//! dev: rust code for a build order where every step comes after what it needs
//! explain: Kahn's algorithm counts each node's incoming edges (its in-degree) and starts from the nodes with none; each node it outputs removes its edges, releasing any neighbour whose count drops to zero. O(V + E) time and space. Use it for build orders, task scheduling and course prerequisites. Nodes that never reach zero lie on a cycle, so no order exists. Pitfall: an edge (a, b) means a comes before b; reversing it reverses the order.

// --- answer ---
use std::collections::VecDeque;

/// Orders nodes 0..n so every edge (a, b) puts a before b. None if the edges
/// contain a cycle (no order exists) or name a node outside 0..n.
pub fn topo_sort(n: usize, edges: &[(usize, usize)]) -> Option<Vec<usize>> {
    let mut out_edges = vec![Vec::new(); n];
    let mut in_degree = vec![0; n];
    for &(a, b) in edges {
        out_edges.get_mut(a)?.push(b);
        *in_degree.get_mut(b)? += 1;
    }
    // Ready: nodes with nothing left that must come before them.
    let mut ready: VecDeque<usize> = (0..n).filter(|&v| in_degree[v] == 0).collect();
    let mut order = Vec::with_capacity(n);
    while let Some(u) = ready.pop_front() {
        order.push(u);
        for &v in &out_edges[u] {
            in_degree[v] -= 1; // u is placed, so v waits on one less node
            if in_degree[v] == 0 {
                ready.push_back(v);
            }
        }
    }
    // Nodes on a cycle never reach in-degree 0, so they are missing.
    (order.len() == n).then_some(order)
}
// --- end ---

#[cfg(test)]
mod tests {
    use super::*;

    /// Every edge goes forward in `order`.
    fn respects(order: &[usize], edges: &[(usize, usize)]) -> bool {
        let pos = |x| order.iter().position(|&y| y == x);
        edges.iter().all(|&(a, b)| pos(a) < pos(b))
    }

    #[test]
    fn test_order() {
        let edges = [(0, 2), (1, 2), (2, 3), (1, 3), (4, 0)];
        let order = topo_sort(5, &edges).unwrap();
        assert_eq!(order.len(), 5);
        assert!(respects(&order, &edges));
        assert_eq!(topo_sort(3, &[]), Some(vec![0, 1, 2])); // no edges: any order
        assert_eq!(topo_sort(0, &[]), Some(vec![]));
        assert_eq!(topo_sort(1, &[]), Some(vec![0]));
    }

    #[test]
    fn test_cycles_and_bad_edges() {
        assert_eq!(topo_sort(3, &[(0, 1), (1, 2), (2, 0)]), None);
        assert_eq!(topo_sort(4, &[(0, 1), (2, 3), (3, 2)]), None); // cycle in one part
        assert_eq!(topo_sort(1, &[(0, 0)]), None); // self-loop
        assert_eq!(topo_sort(2, &[(0, 5)]), None);
    }
}
