//! Splitting a tree at an index in O(log n): the path to the split point is cut in two and
//! every child left of it goes left, every child right of it goes right, unchanged.

use alloc::vec::Vec;

use super::node::{Branch, Node, NodePtr};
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
    match P::try_unwrap(node) {
        Ok(Node::Leaf(mut left)) => {
            let right = left.split_off(at);
            leaves::<A, P>(left, right)
        }
        Ok(Node::Branch(b)) => {
            let (j, sub) = b.locate(at, height);
            let sizes = halve_sizes(&b, j, sub, at, height);
            let mut left = b.kids;
            let mut right = left.split_off(j);
            let child = right.remove(0);
            rejoin::<A, P>(
                left,
                child,
                right,
                Cut {
                    height,
                    at,
                    sub,
                    total: b.len,
                },
                sizes,
            )
        }
        // Shared: copy only the two halves instead of the whole node first.
        Err(shared) => match &*shared {
            Node::Leaf(items) => leaves::<A, P>(items[..at].to_vec(), items[at..].to_vec()),
            Node::Branch(b) => {
                let (j, sub) = b.locate(at, height);
                let sizes = halve_sizes(b, j, sub, at, height);
                let (left, right) = (room_for(&b.kids[..j]), room_for(&b.kids[j + 1..]));
                let child = b.kids[j].clone();
                rejoin::<A, P>(
                    left,
                    child,
                    right,
                    Cut {
                        height,
                        at,
                        sub,
                        total: b.len,
                    },
                    sizes,
                )
            }
        },
    }
}

/// A copy of `kids` with room for the one half-child `rejoin` adds.
fn room_for<T: Clone>(kids: &[T]) -> Vec<T> {
    let mut v = Vec::with_capacity(kids.len() + 1);
    v.extend_from_slice(kids);
    v
}

type Sizes = (Option<Vec<usize>>, Option<Vec<usize>>);

fn leaves<A, P: SharedPointerKind>(left: Vec<A>, right: Vec<A>) -> Halves<A, P> {
    (
        Some(P::new(Node::Leaf(left))),
        Some(P::new(Node::Leaf(right))),
    )
}

/// The size tables of the two halves of `b` cut inside child `j` at `sub`, from the
/// parent's table or arithmetic; `None` where a half stays strict.
fn halve_sizes<A, P: SharedPointerKind>(
    b: &Branch<A, P>,
    j: usize,
    sub: usize,
    at: usize,
    height: usize,
) -> Sizes {
    let count = b.kids.len();
    let left = b.sizes.as_ref().map(|s| {
        let mut t = s[..j].to_vec();
        t.extend((sub > 0).then_some(at));
        t
    });
    let right_strict = b.sizes.is_none() && (sub == 0 || j + 1 == count);
    let right = (!right_strict).then(|| (j..count).map(|k| b.cum(k, height) - at).collect());
    (left, right)
}

/// Where a branch of `total` elements at `height` is cut: at `at`, which is `sub` into
/// the child holding it.
struct Cut {
    height: usize,
    at: usize,
    sub: usize,
    total: usize,
}

/// Splits `child` at `sub` and puts its halves back between `left` and `right`.
fn rejoin<A: Clone, P: SharedPointerKind>(
    mut left: Vec<NodePtr<A, P>>,
    child: NodePtr<A, P>,
    mut right: Vec<NodePtr<A, P>>,
    Cut {
        height,
        at,
        sub,
        total,
    }: Cut,
    (left_sizes, right_sizes): Sizes,
) -> Halves<A, P> {
    let (cl, cr) = split_node::<A, P>(child, height - 1, sub);
    left.extend(cl);
    right.insert(0, cr.expect("vector tree: split point past the child"));
    (
        branch::<A, P>(left, at, left_sizes),
        branch::<A, P>(right, total - at, right_sizes),
    )
}

/// A branch from parts already known, or `None` when there are no children.
fn branch<A, P: SharedPointerKind>(
    kids: Vec<NodePtr<A, P>>,
    len: usize,
    sizes: Option<Vec<usize>>,
) -> Option<NodePtr<A, P>> {
    (!kids.is_empty()).then(|| P::new(Node::Branch(Branch { len, sizes, kids })))
}
