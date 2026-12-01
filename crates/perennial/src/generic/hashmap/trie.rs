//! The hash-free core shared by maps and sets: a root, a length and operations keyed by
//! precomputed hashes. An empty trie has no root, so empty tries are `ptr_eq`.

use core::borrow::Borrow;

use super::node::{Branch, HashItem};
use crate::shared_ptr::SharedPointerKind;

/// A CHAMP trie with its item count. Invariant: `size == 0` exactly when `root` is `None`.
pub(crate) struct Trie<A, P: SharedPointerKind> {
    pub(crate) size: usize,
    pub(crate) root: Option<P::Pointer<Branch<A, P>>>,
}

impl<A, P: SharedPointerKind> Clone for Trie<A, P> {
    fn clone(&self) -> Self {
        Trie {
            size: self.size,
            root: self.root.clone(),
        }
    }
}

impl<A, P: SharedPointerKind> Trie<A, P> {
    /// An empty trie (no allocation).
    pub(crate) const fn new() -> Self {
        Trie {
            size: 0,
            root: None,
        }
    }

    /// True when both tries are empty or share their root.
    pub(crate) fn ptr_eq(&self, other: &Self) -> bool {
        match (&self.root, &other.root) {
            (None, None) => true,
            (Some(a), Some(b)) => P::ptr_eq(a, b),
            _ => false,
        }
    }
}

impl<A: HashItem, P: SharedPointerKind> Trie<A, P> {
    /// The item with `key`.
    pub(crate) fn get<BK>(&self, hash: u64, key: &BK) -> Option<&A>
    where
        BK: Eq + ?Sized,
        A::Key: Borrow<BK>,
    {
        self.root.as_ref()?.get(hash, key)
    }
}

impl<A: HashItem + Clone, P: SharedPointerKind> Trie<A, P> {
    /// True when writing for `key` must first prove the key is present: the root is
    /// shared, and a miss must not copy a path that nothing then changes.
    fn shared_miss<BK>(&mut self, hash: u64, key: &BK) -> bool
    where
        BK: Eq + ?Sized,
        A::Key: Borrow<BK>,
    {
        match self.root.as_mut() {
            None => true,
            Some(root) => P::get_mut(root).is_none() && root.get(hash, key).is_none(),
        }
    }

    /// Mutable access to the item with `key`, unsharing only a path that leads to it.
    pub(crate) fn get_mut<BK>(&mut self, hash: u64, key: &BK) -> Option<&mut A>
    where
        BK: Eq + ?Sized,
        A::Key: Borrow<BK>,
    {
        if self.shared_miss(hash, key) {
            return None;
        }
        P::make_mut(self.root.as_mut()?).get_mut(hash, key)
    }

    /// Inserts `item`; see [`Branch::insert`] for `replace` and the result.
    pub(crate) fn insert(&mut self, hash: u64, item: A, replace: bool) -> Option<A> {
        let root = self.root.get_or_insert_with(|| P::new(Branch::empty()));
        let displaced = P::make_mut(root).insert(hash, 0, item, replace);
        if displaced.is_none() {
            self.size += 1;
        }
        displaced
    }

    /// Removes and returns the item with `key`.
    pub(crate) fn remove<BK>(&mut self, hash: u64, key: &BK) -> Option<A>
    where
        BK: Eq + ?Sized,
        A::Key: Borrow<BK>,
    {
        if self.shared_miss(hash, key) {
            return None;
        }
        let removed = P::make_mut(self.root.as_mut()?).remove(hash, 0, key)?;
        self.size -= 1;
        if self.size == 0 {
            self.root = None;
        }
        Some(removed)
    }
}
