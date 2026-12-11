//! title: Shortest path in a grid with BFS and a VecDeque queue
//! ask: shortest path in a grid in rust
//! ask: how do i use vecdeque as a queue in rust
//! ask: bfs on a 2d grid maze rust
//! ask: fewest steps through a maze with walls in rust
//! dev: rust breadth first search to get out of a labyrinth of # and . cells
//! explain: Breadth-first search explores cells in order of distance, using a VecDeque as a FIFO queue (push_back, pop_front), so the first time it reaches the goal is along a shortest path when every step costs the same. O(rows·cols) time and space. Use it for unweighted shortest paths; with weighted steps use Dijkstra. Pitfall: mark a cell as seen when it is queued, not when it is popped, or the same cell is queued many times.

// --- answer ---
use std::collections::VecDeque;

/// Fewest up/down/left/right steps from `start` to `goal` (row, col) through
/// '.' cells ('#' is a wall), or None if the goal cannot be reached.
pub fn shortest_path(grid: &[&str], start: (usize, usize), goal: (usize, usize)) -> Option<usize> {
    // Out-of-bounds positions are simply not open.
    let open =
        |(r, c): (usize, usize)| grid.get(r).and_then(|row| row.as_bytes().get(c)) == Some(&b'.');
    if !open(start) || !open(goal) {
        return None;
    }
    let mut seen: Vec<Vec<bool>> = grid.iter().map(|row| vec![false; row.len()]).collect();
    seen[start.0][start.1] = true;
    let mut queue = VecDeque::from([(start, 0)]);
    while let Some(((r, c), steps)) = queue.pop_front() {
        if (r, c) == goal {
            return Some(steps);
        }
        // wrapping_sub turns 0 - 1 into usize::MAX, which `open` rejects.
        for (nr, nc) in [
            (r.wrapping_sub(1), c),
            (r + 1, c),
            (r, c.wrapping_sub(1)),
            (r, c + 1),
        ] {
            if open((nr, nc)) && !seen[nr][nc] {
                seen[nr][nc] = true; // mark when queued, so never queued twice
                queue.push_back(((nr, nc), steps + 1));
            }
        }
    }
    None
}
// --- end ---

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_shortest_path() {
        let maze = ["..#....", ".##.##.", "....#..", "#.#...#"];
        assert_eq!(shortest_path(&maze, (0, 0), (0, 6)), Some(10));
        assert_eq!(shortest_path(&maze, (0, 0), (0, 0)), Some(0));
        assert_eq!(shortest_path(&maze, (0, 0), (1, 0)), Some(1));
    }

    #[test]
    fn test_unreachable_and_invalid() {
        let walled = [".#.", "##.", "..."];
        assert_eq!(shortest_path(&walled, (0, 0), (2, 2)), None);
        assert_eq!(shortest_path(&walled, (0, 0), (0, 1)), None); // goal is a wall
        assert_eq!(shortest_path(&walled, (0, 0), (9, 9)), None); // off the grid
        assert_eq!(shortest_path(&[], (0, 0), (0, 0)), None);
        let ragged = ["...", "."];
        assert_eq!(shortest_path(&ragged, (0, 2), (1, 0)), Some(3));
    }
}
