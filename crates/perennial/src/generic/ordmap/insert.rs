//! Insertion with copy-on-write along the path and node splitting.
//!
//! Every user callback (`Ord::cmp`, `Clone::clone`) runs before the node it
//! concerns is changed, so a panic leaves a valid tree with the old contents;
//! child counts are only adjusted after the child edit returned.

use alloc::vec::Vec;

use super::node::{route, search, Branch, Child, Node, NodePtr, BRANCH_MAX, LEAF_MAX};
use crate::shared_ptr::SharedPointerKind;

/// What an insertion below a node did.
pub(crate) enum Inserted<K, V, P: SharedPointerKind> {
    /// The key was present; its entry was replaced and the old entry is returned.
    Replaced((K, V)),
    /// A new entry was added and the node still fits.
    Added,
    /// A new entry was added and the node split; the separator and the new right
    /// sibling must be added to the parent.
    Split(K, Child<K, V, P>),
}

/// Inserts `entry` below `ptr`.
pub(crate) fn insert<K, V, P>(ptr: &mut NodePtr<K, V, P>, entry: (K, V)) -> Inserted<K, V, P>
where
    K: Ord + Clone,
    V: Clone,
    P: SharedPointerKind,
{
    match P::make_mut(ptr) {
        Node::Leaf(entries) => match search(entries, &entry.0) {
            Ok(i) => Inserted::Replaced(core::mem::replace(&mut entries[i], entry)),
            Err(i) if entries.len() < LEAF_MAX => {
                entries.insert(i, entry);
                Inserted::Added
            }
            Err(i) => split_leaf(entries, i, entry),
        },
        Node::Branch(b) => {
            let i = route(&b.keys, &entry.0);
            match insert(&mut b.children[i].node, entry) {
                Inserted::Replaced(old) => Inserted::Replaced(old),
                Inserted::Added => {
                    b.children[i].len += 1;
                    Inserted::Added
                }
                Inserted::Split(sep, right) => {
                    b.children[i].len = b.children[i].len + 1 - right.len;
                    b.keys.insert(i, sep);
                    b.children.insert(i + 1, right);
                    if b.children.len() <= BRANCH_MAX {
                        return Inserted::Added;
                    }
                    split_branch(b)
                }
            }
        }
    }
}

/// Adds `entry` at position `i` of a full leaf by splitting it in two halves.
/// The separator is cloned before anything moves, so a panicking `Clone`
/// leaves the leaf untouched.
fn split_leaf<K: Clone, V, P: SharedPointerKind>(
    entries: &mut Vec<(K, V)>,
    i: usize,
    entry: (K, V),
) -> Inserted<K, V, P> {
    let mid = entries.len() / 2;
    let sep = if i == mid {
        entry.0.clone()
    } else {
        entries[mid].0.clone()
    };
    let mut right = Vec::with_capacity(LEAF_MAX);
    right.extend(entries.drain(mid..));
    if i < mid {
        entries.insert(i, entry);
    } else {
        right.insert(i - mid, entry);
    }
    let len = right.len();
    Inserted::Split(
        sep,
        Child {
            len,
            node: P::new(Node::Leaf(right)),
        },
    )
}

/// Splits an over-full branch in two halves.
fn split_branch<K, V, P: SharedPointerKind>(b: &mut Branch<K, V, P>) -> Inserted<K, V, P> {
    let mid = b.children.len() / 2;
    let children: Vec<Child<K, V, P>> = b.children.split_off(mid);
    let keys = b.keys.split_off(mid);
    let sep = b
        .keys
        .pop()
        .expect("a split branch has a separator at its midpoint");
    let len = children.iter().map(|c| c.len).sum();
    let right = Node::Branch(Branch { keys, children });
    Inserted::Split(
        sep,
        Child {
            len,
            node: P::new(right),
        },
    )
}

/// Inserts into an optional root, growing the tree when the root splits.
/// Returns the replaced entry, if any.
pub(crate) fn insert_root<K, V, P>(
    root: &mut Option<NodePtr<K, V, P>>,
    entry: (K, V),
) -> Option<(K, V)>
where
    K: Ord + Clone,
    V: Clone,
    P: SharedPointerKind,
{
    let Some(ptr) = root else {
        *root = Some(P::new(Node::Leaf(alloc::vec![entry])));
        return None;
    };
    match insert(ptr, entry) {
        Inserted::Replaced(old) => Some(old),
        Inserted::Added => None,
        Inserted::Split(sep, right) => {
            let left_len = ptr.len();
            let left = Child {
                len: left_len,
                node: ptr.clone(),
            };
            let node = Node::Branch(Branch {
                keys: alloc::vec![sep],
                children: alloc::vec![left, right],
            });
            *ptr = P::new(node);
            None
        }
    }
}
