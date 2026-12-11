//! title: Union-find (disjoint sets) with path compression and union by size
//! ask: how do i implement union find in rust
//! ask: disjoint set union in rust
//! ask: count connected components in rust
//! ask: path compression and union by size rust
//! dev: rust code to group items that are linked and say how many groups there are
//! explain: Union-find keeps each set as a tree named by its root. find walks up to the root and compresses the path (points every node passed straight at the root); union hangs the smaller tree under the larger. Together they make each operation O(α(n)) amortised, effectively constant, with O(n) space. Use it for connected components, Kruskal's spanning tree, or "are these linked?". Pitfall: without both tricks, trees grow tall and find costs O(n).

// --- answer ---
/// Disjoint sets over 0..n; an index >= n panics.
pub struct UnionFind {
    parent: Vec<usize>, // parent[x] == x: x is a root, naming its set
    size: Vec<usize>,   // at a root: its set's size
    sets: usize,
}

impl UnionFind {
    pub fn new(n: usize) -> Self {
        let (parent, size, sets) = ((0..n).collect(), vec![1; n], n);
        Self { parent, size, sets }
    }

    /// The root (name) of x's set.
    pub fn find(&mut self, x: usize) -> usize {
        if self.parent[x] != x {
            // Path compression; union by size keeps this recursion shallow.
            self.parent[x] = self.find(self.parent[x]);
        }
        self.parent[x]
    }

    /// Merges the sets of a and b; false if already in one set.
    pub fn union(&mut self, a: usize, b: usize) -> bool {
        let (mut big, mut small) = (self.find(a), self.find(b));
        if big == small {
            return false;
        }
        // Union by size: hang the smaller tree under the bigger one.
        if self.size[big] < self.size[small] {
            std::mem::swap(&mut big, &mut small);
        }
        self.parent[small] = big;
        self.size[big] += self.size[small];
        self.sets -= 1;
        true
    }

    /// How many sets (connected components) there are.
    pub fn count(&self) -> usize {
        self.sets
    }
}
// --- end ---

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_union_and_find() {
        let mut uf = UnionFind::new(6);
        assert_eq!(uf.count(), 6);
        assert!(uf.union(0, 1));
        assert!(uf.union(2, 3));
        assert!(uf.union(1, 3));
        assert!(!uf.union(0, 2)); // already joined through 1 and 3
        assert_eq!(uf.find(0), uf.find(3));
        assert_ne!(uf.find(0), uf.find(4));
        assert_eq!(uf.count(), 3); // {0,1,2,3}, {4}, {5}
        assert!(!uf.union(5, 5));
    }

    #[test]
    fn test_components_and_edge_cases() {
        let edges = [(0, 1), (1, 2), (3, 4), (6, 6)];
        let mut uf = UnionFind::new(7);
        for (a, b) in edges {
            uf.union(a, b);
        }
        assert_eq!(uf.count(), 4); // {0,1,2}, {3,4}, {5}, {6}
        assert_eq!(UnionFind::new(0).count(), 0);
        let mut chain = UnionFind::new(1000);
        for i in 1..1000 {
            chain.union(i - 1, i);
        }
        assert_eq!(chain.count(), 1);
        let root = chain.find(999);
        assert_eq!(chain.parent[999], root); // compressed
    }
}
