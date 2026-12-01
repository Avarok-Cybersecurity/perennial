//! Splitting a tree at an index in O(log n): the path to the split point is cut in two and
//! every child left of it goes left, every child right of it goes right, unchanged.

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
            let mut left = b.kids;
            let mut right = left.split_off(j);
            let child = right.remove(0);
            let (cl, cr) = split_node::<A, P>(child, height - 1, sub);
            left.extend(cl);
            if let Some(cr) = cr {
                right.insert(0, cr);
            }
            (wrap::<A, P>(left, height), wrap::<A, P>(right, height))
        }
    }
}

fn wrap<A, P: SharedPointerKind>(
    kids: alloc::vec::Vec<NodePtr<A, P>>,
    height: usize,
) -> Option<NodePtr<A, P>> {
    if kids.is_empty() {
        None
    } else {
        Some(P::new(Node::Branch(Branch::from_kids(kids, height))))
    }
}
