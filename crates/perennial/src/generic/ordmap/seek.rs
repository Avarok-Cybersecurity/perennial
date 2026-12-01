//! Finding one entry, by key or by position, for the mutating descents.

use core::borrow::Borrow;

use super::node::{locate, route, search, Branch, Node, NodePtr};
use crate::shared_ptr::SharedPointerKind;

/// A way of naming one entry of a tree.
pub(crate) trait Seek<K, V, P: SharedPointerKind> {
    /// The child of `b` that holds the entry; may update `self` to address the
    /// entry relative to that child.
    fn child(&mut self, b: &Branch<K, V, P>) -> Option<usize>;
    /// The entry's index in a leaf.
    fn leaf(&self, entries: &[(K, V)]) -> Option<usize>;
    /// Whether the entry exists below `node` (checked before unsharing a path).
    fn exists(&self, node: &Node<K, V, P>) -> bool;
}

/// Names the entry whose key equals the borrowed key.
pub(crate) struct ByKey<'k, BK: ?Sized>(pub(crate) &'k BK);

impl<K, V, P, BK> Seek<K, V, P> for ByKey<'_, BK>
where
    K: Borrow<BK>,
    BK: Ord + ?Sized,
    P: SharedPointerKind,
{
    #[inline]
    fn child(&mut self, b: &Branch<K, V, P>) -> Option<usize> {
        Some(route(&b.keys, self.0))
    }
    #[inline]
    fn leaf(&self, entries: &[(K, V)]) -> Option<usize> {
        search(entries, self.0).ok()
    }
    fn exists(&self, node: &Node<K, V, P>) -> bool {
        node.lookup(self.0).is_some()
    }
}

/// Names the entry at a position in ascending order.
pub(crate) struct ByIndex(pub(crate) usize);

impl<K, V, P: SharedPointerKind> Seek<K, V, P> for ByIndex {
    #[inline]
    fn child(&mut self, b: &Branch<K, V, P>) -> Option<usize> {
        let (i, rest) = locate(&b.children, self.0)?;
        self.0 = rest;
        Some(i)
    }
    #[inline]
    fn leaf(&self, entries: &[(K, V)]) -> Option<usize> {
        (self.0 < entries.len()).then_some(self.0)
    }
    fn exists(&self, node: &Node<K, V, P>) -> bool {
        node.nth(self.0).is_some()
    }
}

/// Mutable access to the entry `seek` names. A shared path is copied only
/// when the entry exists, so a miss leaves the tree sharing all its nodes.
pub(crate) fn entry_mut<K, V, P, S>(
    mut ptr: &mut NodePtr<K, V, P>,
    mut seek: S,
) -> Option<&mut (K, V)>
where
    K: Clone,
    V: Clone,
    P: SharedPointerKind,
    S: Seek<K, V, P>,
{
    let mut known = false;
    loop {
        if !known && P::get_mut(ptr).is_none() {
            if !seek.exists(ptr) {
                return None;
            }
            known = true;
        }
        match P::make_mut(ptr) {
            Node::Leaf(e) => return seek.leaf(e).map(move |i| &mut e[i]),
            Node::Branch(b) => {
                let i = seek.child(b)?;
                ptr = &mut b.children[i].node;
            }
        }
    }
}
