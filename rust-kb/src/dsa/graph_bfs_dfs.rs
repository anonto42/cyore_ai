//! title: Graph traversal on an adjacency list: BFS distances and iterative DFS
//! ask: how do i represent a graph in rust
//! ask: bfs on a graph in rust
//! ask: iterative dfs with a stack in rust
//! ask: adjacency list vec of vec rust
//! ask: find all nodes reachable from a start node in rust
//! dev: rust code to count the hops from one vertex to every other vertex
//! explain: Store a graph as an adjacency list, graph[u] = the neighbours of u (Vec<Vec<usize>>). Breadth-first search with a VecDeque finds the fewest edges from the start to every node; depth-first search with a Vec as an explicit stack goes deep first and cannot overflow the call stack like recursion can. Both are O(V + E) time and O(V) space plus the queue or stack. Pitfall: without a visited marker, a cycle makes the search loop forever.

// --- answer ---
use std::collections::VecDeque;

// graph[u] lists u's neighbours; every neighbour is below graph.len().

/// Fewest edges from `start` to each node; None = unreachable.
pub fn bfs_distances(graph: &[Vec<usize>], start: usize) -> Vec<Option<usize>> {
    let mut dist = vec![None; graph.len()];
    if start >= graph.len() {
        return dist;
    }
    dist[start] = Some(0);
    let mut queue = VecDeque::from([(start, 0)]);
    while let Some((u, d)) = queue.pop_front() {
        for &v in &graph[u] {
            if dist[v].is_none() {
                dist[v] = Some(d + 1); // the first visit is the shortest
                queue.push_back((v, d + 1));
            }
        }
    }
    dist
}

/// Nodes reachable from `start`, in depth-first order.
pub fn dfs_order(graph: &[Vec<usize>], start: usize) -> Vec<usize> {
    let mut visited = vec![false; graph.len()];
    let mut order = Vec::new();
    let mut stack = vec![start];
    while let Some(u) = stack.pop() {
        if u >= graph.len() || visited[u] {
            continue; // not a node, or already visited
        }
        visited[u] = true;
        order.push(u);
        // Reversed so the first neighbour pops first, as in recursion.
        stack.extend(graph[u].iter().rev().filter(|&&v| !visited[v]));
    }
    order
}
// --- end ---

#[cfg(test)]
mod tests {
    use super::*;

    // 0 - 1 - 3, 0 - 2 - 3, 4 isolated; undirected, so each edge is listed both ways.
    fn sample() -> Vec<Vec<usize>> {
        vec![vec![1, 2], vec![0, 3], vec![0, 3], vec![1, 2], vec![]]
    }

    #[test]
    fn test_bfs_distances() {
        let g = sample();
        assert_eq!(
            bfs_distances(&g, 0),
            [Some(0), Some(1), Some(1), Some(2), None]
        );
        assert_eq!(bfs_distances(&g, 4), [None, None, None, None, Some(0)]);
        assert_eq!(bfs_distances(&g, 9), [None; 5]);
        assert!(bfs_distances(&[], 0).is_empty());
    }

    #[test]
    fn test_dfs_order() {
        let g = sample();
        assert_eq!(dfs_order(&g, 0), [0, 1, 3, 2]);
        assert_eq!(dfs_order(&g, 4), [4]);
        assert!(dfs_order(&g, 9).is_empty());
        let self_loop = vec![vec![0, 1], vec![]];
        assert_eq!(dfs_order(&self_loop, 0), [0, 1]);
    }
}
