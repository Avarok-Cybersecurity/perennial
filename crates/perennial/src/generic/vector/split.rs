//! Splitting a tree at an index in O(log n): the path to the split point is cut in two and
//! every child left of it goes left, every child right of it goes right, unchanged.

use alloc::vec::Vec;

use super::node::{unwrap_or_clone, Branch, Node, NodePtr};
use super::tree::Tree;
use crate::shared_ptr::SharedPointerKind;

/// Splits `tree` into `[0, at)` and `[at, len)`; `at` must be in `0..=len`.
pub(crate) fn split<A: Clone, P: SharedPointerKind>(
    tree: Tree<A, P>,
    at: usize,
) -> (Tree<A, P>, Tree<A, P>) {
    if at == 0 {
        return (Tree::default(), tree);
    }
    if at >= tree.len {
        return (tree, Tree::default());
    }
    let Tree { root, height, .. } = tree;
    let root = root.expect("vector tree: a non-empty tree without a root");
    let (l, r) = split_node::<A, P>(root, height, at);
    (Tree::from_root(l, height), Tree::from_root(r, height))
}

type Halves<A, P> = (Option<NodePtr<A, P>>, Option<NodePtr<A, P>>);

fn split_node<A: Clone, P: SharedPointerKind>(
    node: NodePtr<A, P>,
    height: usize,
    at: usize,
) -> Halves<A, P> {
    if at == 0 {
        return (None, Some(node));
    }
    if at >= node.len() {
        return (Some(node), None);
    }
    match unwrap_or_clone::<A, P>(node) {
        Node::Leaf(mut left) => {
            let right = left.split_off(at);
            (
                Some(P::new(Node::Leaf(left))),
                Some(P::new(Node::Leaf(right))),
            )
        }
        Node::Branch(b) => {
            let (j, sub) = b.locate(at, height);
            let count = b.kids.len();
            let left_sizes = b.sizes.as_ref().map(|s| {
                let mut t = s[..j].to_vec();
                t.extend((sub > 0).then_some(at));
                t
            });
            let right_strict = b.sizes.is_none() && (sub == 0 || j + 1 == count);
            let right_sizes =
                (!right_strict).then(|| (j..count).map(|k| b.cum(k, height) - at).collect());
            let total = b.len;
            let mut left = b.kids;
            let mut right = left.split_off(j);
            let child = right.remove(0);
            let (cl, cr) = split_node::<A, P>(child, height - 1, sub);
            left.extend(cl);
            right.insert(0, cr.expect("vector tree: split point past the child"));
            (
                branch::<A, P>(left, at, left_sizes),
                branch::<A, P>(right, total - at, right_sizes),
            )
        }
    }
}

/// A branch from parts already known, or `None` when there are no children.
fn branch<A, P: SharedPointerKind>(
    kids: Vec<NodePtr<A, P>>,
    len: usize,
    sizes: Option<Vec<usize>>,
) -> Option<NodePtr<A, P>> {
    (!kids.is_empty()).then(|| P::new(Node::Branch(Branch { len, sizes, kids })))
}
