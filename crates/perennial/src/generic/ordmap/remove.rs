//! Removal with copy-on-write and rebalancing of under-full nodes.
//!
//! A shared path is copied only once the entry is known to exist. Separator
//! keys are cloned before any entry moves, so a panicking `Clone` can leave a
//! node under-full but never loses or duplicates an entry; entry counts live
//! only in the tree, so they stay exact.

use super::node::{Branch, Child, Node, NodePtr, BRANCH_MAX, BRANCH_MIN, LEAF_MAX, LEAF_MIN};
use super::seek::Seek;
use crate::shared_ptr::SharedPointerKind;

/// Removes the entry `seek` names from below `ptr`.
fn remove<K, V, P, S>(ptr: &mut NodePtr<K, V, P>, seek: &mut S, mut known: bool) -> Option<(K, V)>
where
    K: Clone,
    V: Clone,
    P: SharedPointerKind,
    S: Seek<K, V, P>,
{
    if !known && P::get_mut(ptr).is_none() {
        if !seek.exists(ptr) {
            return None;
        }
        known = true;
    }
    match P::make_mut(ptr) {
        Node::Leaf(e) => {
            let i = seek.leaf(e)?;
            Some(e.remove(i))
        }
        Node::Branch(b) => {
            let i = seek.child(b)?;
            let out = remove(&mut b.children[i].node, seek, known)?;
            b.children[i].len -= 1;
            if is_underfull(&b.children[i].node) {
                rebalance(b, i);
            }
            Some(out)
        }
    }
}

fn is_underfull<K, V, P: SharedPointerKind>(node: &Node<K, V, P>) -> bool {
    match node {
        Node::Leaf(e) => e.len() < LEAF_MIN,
        Node::Branch(b) => b.children.len() < BRANCH_MIN,
    }
}

/// Restores the minimum fill of child `i` of `b` by merging it with a sibling
/// or moving one entry (or child) over from it.
fn rebalance<K: Clone, V: Clone, P: SharedPointerKind>(b: &mut Branch<K, V, P>, i: usize) {
    let r = if i + 1 < b.children.len() { i + 1 } else { i };
    let l = r - 1;
    let (lo, hi) = b.children.split_at_mut(r);
    let (left, right) = (&mut lo[l], &mut hi[0]);
    let sep = &mut b.keys[l];
    let merged = match (P::make_mut(&mut left.node), P::make_mut(&mut right.node)) {
        (Node::Leaf(le), Node::Leaf(re)) => {
            if le.len() + re.len() <= LEAF_MAX {
                le.append(re);
                true
            } else if le.len() < re.len() {
                *sep = re[1].0.clone();
                le.push(re.remove(0));
                false
            } else {
                *sep = le[le.len() - 1].0.clone();
                re.insert(0, le.pop().expect("a donor leaf is not empty"));
                false
            }
        }
        (Node::Branch(lb), Node::Branch(rb)) => {
            if lb.children.len() + rb.children.len() <= BRANCH_MAX {
                lb.keys.push(sep.clone());
                lb.keys.append(&mut rb.keys);
                lb.children.append(&mut rb.children);
                true
            } else if lb.children.len() < rb.children.len() {
                let up = rb.keys.remove(0);
                lb.keys.push(core::mem::replace(sep, up));
                lb.children.push(rb.children.remove(0));
                false
            } else {
                let up = lb.keys.pop().expect("a donor branch has separators");
                rb.keys.insert(0, core::mem::replace(sep, up));
                let moved = lb.children.pop().expect("a donor branch has children");
                rb.children.insert(0, moved);
                false
            }
        }
        _ => unreachable!("siblings in a B+tree have the same height"),
    };
    if merged {
        left.len += right.len;
        b.keys.remove(l);
        b.children.remove(r);
    } else {
        left.len = left.node.len();
        right.len = right.node.len();
    }
}

/// Removes the entry `seek` names from an optional root, shrinking the tree
/// when the root is left with one child or no entries.
pub(crate) fn remove_root<K, V, P, S>(
    root: &mut Option<NodePtr<K, V, P>>,
    mut seek: S,
) -> Option<(K, V)>
where
    K: Clone,
    V: Clone,
    P: SharedPointerKind,
    S: Seek<K, V, P>,
{
    let ptr = root.as_mut()?;
    let out = remove(ptr, &mut seek, false)?;
    let collapse: Option<Option<Child<K, V, P>>> = match &**ptr {
        Node::Leaf(e) if e.is_empty() => Some(None),
        Node::Branch(b) if b.children.len() == 1 => Some(Some(b.children[0].clone())),
        _ => None,
    };
    if let Some(next) = collapse {
        *root = next.map(|c| c.node);
    }
    Some(out)
}
