//! CHAMP trie nodes (Steindorfer & Vinju 2015): a branch keeps its inline items and its
//! children in two popcount-sized vectors indexed by two 32-bit bitmaps; items whose full
//! 64-bit hashes are equal share a collision bucket.

use alloc::vec::Vec;
use core::borrow::Borrow;

use super::bitmap::{bit, rank, BITS};
use super::items::Order;
use crate::shared_ptr::SharedPointerKind;

/// A stored item that exposes the key it is hashed and compared by.
pub(crate) trait HashItem {
    /// The key type.
    type Key: Eq;
    /// The key of this item.
    fn key(&self) -> &Self::Key;
}

impl<K: Eq, V> HashItem for (K, V) {
    type Key = K;
    #[inline]
    fn key(&self) -> &K {
        &self.0
    }
}

/// An inline item with its full hash, so no operation ever rehashes it.
#[derive(Clone)]
pub(crate) struct Hashed<A> {
    pub(crate) hash: u64,
    pub(crate) item: A,
}

/// Items whose full hashes are all `hash`, in insertion order.
#[derive(Clone)]
pub(crate) struct Collision<A> {
    pub(crate) hash: u64,
    pub(crate) items: Vec<A>,
}

/// A child slot: a sub-branch or a collision bucket.
pub(crate) enum Child<A, P: SharedPointerKind> {
    Branch(P::Pointer<Branch<A, P>>),
    Collision(P::Pointer<Collision<A>>),
}

impl<A, P: SharedPointerKind> Clone for Child<A, P> {
    fn clone(&self) -> Self {
        match self {
            Child::Branch(b) => Child::Branch(b.clone()),
            Child::Collision(c) => Child::Collision(c.clone()),
        }
    }
}

/// One trie level: inline items for `datamap` slots, children for `nodemap` slots.
/// Children are stored in slot order; items in arrival order, found through `order`.
pub(crate) struct Branch<A, P: SharedPointerKind> {
    pub(crate) datamap: u32,
    pub(crate) nodemap: u32,
    pub(crate) order: Order,
    pub(crate) items: Vec<Hashed<A>>,
    pub(crate) children: Vec<Child<A, P>>,
}

impl<A: Clone, P: SharedPointerKind> Clone for Branch<A, P> {
    fn clone(&self) -> Self {
        Branch {
            datamap: self.datamap,
            nodemap: self.nodemap,
            order: self.order,
            items: self.items.clone(),
            children: self.children.clone(),
        }
    }
}

impl<A, P: SharedPointerKind> Branch<A, P> {
    /// A branch with nothing in it (only ever the root of a fresh trie).
    pub(crate) fn empty() -> Self {
        Branch {
            datamap: 0,
            nodemap: 0,
            order: Order::IN_ORDER,
            items: Vec::new(),
            children: Vec::new(),
        }
    }
}

impl<A: HashItem, P: SharedPointerKind> Branch<A, P> {
    /// The item whose key equals `key`, found by its precomputed `hash`.
    pub(crate) fn get<BK>(&self, hash: u64, key: &BK) -> Option<&A>
    where
        BK: Eq + ?Sized,
        A::Key: Borrow<BK>,
    {
        let mut node = self;
        let mut shift = 0;
        loop {
            let bit = bit(hash, shift);
            if node.datamap & bit != 0 {
                let slot = node.item(rank(node.datamap, bit));
                let hit = slot.hash == hash && slot.item.key().borrow() == key;
                return hit.then_some(&slot.item);
            }
            if node.nodemap & bit == 0 {
                return None;
            }
            match &node.children[rank(node.nodemap, bit)] {
                Child::Branch(b) => {
                    node = b;
                    shift += BITS;
                }
                Child::Collision(c) => {
                    if c.hash != hash {
                        return None;
                    }
                    return c.items.iter().find(|a| a.key().borrow() == key);
                }
            }
        }
    }
}

impl<A: HashItem + Clone, P: SharedPointerKind> Branch<A, P> {
    /// Mutable access to the item with `key`, unsharing the path to it.
    pub(crate) fn get_mut<BK>(&mut self, hash: u64, key: &BK) -> Option<&mut A>
    where
        BK: Eq + ?Sized,
        A::Key: Borrow<BK>,
    {
        let mut node = self;
        let mut shift = 0;
        loop {
            let bit = bit(hash, shift);
            if node.datamap & bit != 0 {
                let slot = node.item_mut(rank(node.datamap, bit));
                let hit = slot.hash == hash && slot.item.key().borrow() == key;
                return hit.then_some(&mut slot.item);
            }
            if node.nodemap & bit == 0 {
                return None;
            }
            match &mut node.children[rank(node.nodemap, bit)] {
                Child::Branch(b) => {
                    node = P::make_mut(b);
                    shift += BITS;
                }
                Child::Collision(c) => {
                    if c.hash != hash {
                        return None;
                    }
                    let bucket = P::make_mut(c);
                    return bucket.items.iter_mut().find(|a| a.key().borrow() == key);
                }
            }
        }
    }
}
