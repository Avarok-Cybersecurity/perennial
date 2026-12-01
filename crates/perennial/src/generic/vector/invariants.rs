//! The tree's consistency check, public as `assert_invariants` (im's `debug` feature).

use super::node::{capacity, Node, NodePtr, B};
use super::GenericVector;
use crate::shared_ptr::SharedPointerKind;

impl<A, P: SharedPointerKind> GenericVector<A, P> {
    /// Panics when the internal structure is inconsistent: a node over capacity, an empty
    /// node inside the tree, a stale length or size table, a strict node whose children
    /// are not full, or leaves at different depths. O(n / 64).
    pub fn assert_invariants(&self) {
        assert!(self.head_len() <= B, "vector: head buffer over capacity");
        assert!(self.tail_len() <= B, "vector: tail buffer over capacity");
        if let Some(t) = &self.tail {
            assert!(matches!(**t, Node::Leaf(_)), "vector: tail is not a leaf");
        }
        match &self.tree.root {
            None => assert!(
                self.tree.len == 0 && self.tree.height == 0,
                "vector: empty tree with a length or height"
            ),
            Some(root) => {
                let n = check::<A, P>(root, self.tree.height);
                assert_eq!(n, self.tree.len, "vector: stale tree length");
                if let Node::Branch(b) = &**root {
                    assert!(b.kids.len() > 1, "vector: uncollapsed single-child root");
                }
            }
        }
    }
}

/// Checks the subtree at `height` and returns its element count.
fn check<A, P: SharedPointerKind>(node: &NodePtr<A, P>, height: usize) -> usize {
    match &**node {
        Node::Leaf(v) => {
            assert_eq!(height, 0, "vector: leaf above the bottom level");
            assert!(
                !v.is_empty() && v.len() <= B,
                "vector: leaf size {}",
                v.len()
            );
            v.len()
        }
        Node::Branch(b) => {
            assert!(height > 0, "vector: branch at the bottom level");
            let k = b.kids.len();
            assert!(k > 0 && k <= B, "vector: branch with {k} children");
            let counts: alloc::vec::Vec<usize> = b
                .kids
                .iter()
                .map(|c| check::<A, P>(c, height - 1))
                .collect();
            let total: usize = counts.iter().sum();
            assert_eq!(total, b.len, "vector: stale branch length");
            match &b.sizes {
                None => {
                    let cap = capacity(height - 1);
                    assert!(
                        counts[..k - 1].iter().all(|&c| c == cap),
                        "vector: strict branch with a non-full child"
                    );
                }
                Some(sizes) => {
                    let mut run = 0;
                    let cum: alloc::vec::Vec<usize> = counts
                        .iter()
                        .map(|c| {
                            run += c;
                            run
                        })
                        .collect();
                    assert_eq!(&cum, sizes, "vector: stale size table");
                }
            }
            total
        }
    }
}
