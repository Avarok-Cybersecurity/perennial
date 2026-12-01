//! Bottom-up construction from sorted input.

use alloc::vec::Vec;

use super::node::{second, Branch, Child, Node, NodePtr, BRANCH_MAX, LEAF_MAX};
use crate::shared_ptr::SharedPointerKind;

/// Sizes of `parts` groups that split `n` items as evenly as possible.
fn group_sizes(n: usize, max: usize) -> impl Iterator<Item = usize> {
    let parts = n.div_ceil(max).max(1);
    let (base, extra) = (n / parts, n % parts);
    (0..parts).map(move |i| base + usize::from(i < extra))
}

/// Builds a tree from entries sorted by strictly ascending key.
///
/// Every node is filled as evenly as possible, so all non-root nodes hold at
/// least half their capacity.
pub(crate) fn from_sorted<K: Clone, V, P: SharedPointerKind>(
    entries: Vec<(K, V)>,
) -> Option<NodePtr<K, V, P>> {
    if entries.is_empty() {
        return None;
    }
    let mut level: Vec<(K, Child<K, V, P>)> = Vec::new();
    let mut rest = entries.into_iter();
    for size in group_sizes(rest.len(), LEAF_MAX) {
        let mut leaf = Vec::with_capacity(size + 1);
        leaf.extend(rest.by_ref().take(size));
        let low = leaf[0].0.clone();
        let node = P::new(Node::Leaf(leaf));
        level.push((low, Child { len: size, node }));
    }
    while level.len() > 1 {
        let mut next = Vec::new();
        let mut rest = level.into_iter();
        for size in group_sizes(rest.len(), BRANCH_MAX) {
            let mut keys = Vec::with_capacity(size);
            let mut children = Vec::with_capacity(size + 1);
            let mut low = None;
            for (key, child) in rest.by_ref().take(size) {
                if low.is_none() {
                    low = Some(key);
                } else {
                    keys.push(key);
                }
                children.push(child);
            }
            let len = children.iter().map(|c: &Child<K, V, P>| c.len).sum();
            let node = P::new(Node::Branch(Branch { keys, children }));
            let low = low.expect("every group holds at least one child");
            next.push((low, Child { len, node }));
        }
        level = next;
    }
    level.pop().map(|low_and_child| second(low_and_child).node)
}

/// Sorts `entries` by key, keeping the last of each run of equal keys, and
/// builds a tree from them.
pub(crate) fn from_unsorted<K: Ord + Clone, V, P: SharedPointerKind>(
    mut entries: Vec<(K, V)>,
) -> Option<NodePtr<K, V, P>> {
    entries.sort_by(|a, b| a.0.cmp(&b.0));
    keep_last_of_runs(&mut entries);
    from_sorted::<K, V, P>(entries)
}

/// Removes all but the last entry of each run of equal keys from sorted input.
fn keep_last_of_runs<K: Ord, V>(entries: &mut Vec<(K, V)>) {
    entries.reverse();
    entries.dedup_by(|later, earlier| later.0.cmp(&earlier.0).is_eq());
    entries.reverse();
}
