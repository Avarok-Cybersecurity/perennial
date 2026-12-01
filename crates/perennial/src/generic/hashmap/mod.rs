//! An unordered persistent map: a CHAMP hash array mapped trie with O(1) clone.
//!
//! Operations are O(log n) with a logarithm base of 32. Iteration order is unspecified but
//! fixed for a given map value; maps sharing a hasher instance and holding the same keys
//! iterate in the same order, whatever the order the keys were inserted in.

mod algebra;
mod bitmap;
mod children;
mod convert;
mod digest;
mod drain;
mod entry;
mod insert;
mod items;
mod iter;
mod mutate;
pub(crate) mod node;
mod persist;
#[cfg(feature = "pool")]
mod pool;
mod remove;
mod traits;
pub(crate) mod trie;
pub(crate) mod walk;

use core::borrow::Borrow;
use core::hash::{BuildHasher, Hash};
#[cfg(feature = "std")]
use std::collections::hash_map::RandomState;

pub use entry::{Entry, OccupiedEntry, VacantEntry};
pub use iter::{ConsumingIter, Iter, IterMut, Keys, Values};

use crate::shared_ptr::SharedPointerKind;
use trie::Trie;
use walk::Walk;

/// A persistent hash map, generic over its hasher builder `S` and pointer kind `P`.
///
/// Cloning is O(1); a clone shares all structure with the original until either is
/// changed, and then copies only the path to the change.
pub struct GenericHashMap<K, V, S, P: SharedPointerKind> {
    pub(crate) trie: Trie<(K, V), P>,
    pub(crate) hasher: P::Pointer<S>,
    #[cfg(feature = "pool")]
    pub(crate) pool: crate::feature::pool::HashMapPool<K, V>,
}

#[cfg(feature = "std")]
impl<K, V, P: SharedPointerKind> GenericHashMap<K, V, RandomState, P> {
    /// An empty map with a fresh [`RandomState`].
    #[must_use]
    pub fn new() -> Self {
        Self::with_shared_hasher(P::new(RandomState::new()))
    }
}

#[cfg(feature = "std")]
impl<K: Hash + Eq + Clone, V: Clone, P: SharedPointerKind> GenericHashMap<K, V, RandomState, P> {
    /// A map holding the one mapping `k → v`.
    #[must_use]
    pub fn unit(k: K, v: V) -> GenericHashMap<K, V, RandomState, P> {
        let mut map = Self::new();
        map.insert(k, v);
        map
    }
}

impl<K, V, S, P: SharedPointerKind> GenericHashMap<K, V, S, P> {
    /// An empty map using `hasher`, given either as `S` or as an existing shared pointer.
    #[must_use]
    pub fn with_hasher<RS>(hasher: RS) -> Self
    where
        P::Pointer<S>: From<RS>,
    {
        Self::with_shared_hasher(From::from(hasher))
    }

    /// An empty map using an already shared hasher (works for any `P`).
    pub(crate) fn with_shared_hasher(hasher: P::Pointer<S>) -> Self {
        GenericHashMap {
            trie: Trie::new(),
            hasher,
            #[cfg(feature = "pool")]
            pool: Default::default(),
        }
    }

    /// The shared hasher builder of this map.
    #[must_use]
    pub fn hasher(&self) -> &P::Pointer<S> {
        &self.hasher
    }

    /// An empty map of other types sharing this map's hasher instance.
    #[must_use]
    pub fn new_from<K1, V1>(&self) -> GenericHashMap<K1, V1, S, P>
    where
        K1: Hash + Eq + Clone,
        V1: Clone,
    {
        GenericHashMap::with_shared_hasher(self.hasher.clone())
    }

    /// True when the map holds no entries. O(1).
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.trie.size == 0
    }

    /// The number of entries. O(1).
    #[must_use]
    pub fn len(&self) -> usize {
        self.trie.size
    }

    /// True when both maps share their whole structure (two empty maps always do). O(1).
    #[must_use]
    pub fn ptr_eq(&self, other: &Self) -> bool {
        self.trie.ptr_eq(&other.trie)
    }

    /// An iterator over `(&key, &value)` pairs.
    pub fn iter(&self) -> Iter<'_, K, V, P> {
        Iter::new(Walk::new(&self.trie))
    }

    /// An iterator over the keys, in the order of [`iter`](Self::iter).
    pub fn keys(&self) -> Keys<'_, K, V, P> {
        Keys::new(self.iter())
    }

    /// An iterator over the values, in the order of [`iter`](Self::iter).
    pub fn values(&self) -> Values<'_, K, V, P> {
        Values::new(self.iter())
    }

    /// Removes every entry. Every element is dropped even if one of the drops panics.
    pub fn clear(&mut self) {
        let old = core::mem::replace(&mut self.trie, Trie::new());
        drop(old);
    }
}

impl<K, V, S, P> GenericHashMap<K, V, S, P>
where
    K: Hash + Eq,
    S: BuildHasher,
    P: SharedPointerKind,
{
    /// The hash of `key` under this map's hasher.
    pub(crate) fn hash_key<BK: Hash + ?Sized>(&self, key: &BK) -> u64 {
        self.hasher.hash_one(key)
    }

    /// The value for `key`.
    #[must_use]
    pub fn get<BK>(&self, key: &BK) -> Option<&V>
    where
        BK: Hash + Eq + ?Sized,
        K: Borrow<BK>,
    {
        self.trie.get(self.hash_key(key), key).map(|(_, v)| v)
    }

    /// The stored key and value for `key`.
    #[must_use]
    pub fn get_key_value<BK>(&self, key: &BK) -> Option<(&K, &V)>
    where
        BK: Hash + Eq + ?Sized,
        K: Borrow<BK>,
    {
        self.trie.get(self.hash_key(key), key).map(|(k, v)| (k, v))
    }

    /// True when `key` is present.
    #[must_use]
    pub fn contains_key<BK>(&self, key: &BK) -> bool
    where
        BK: Hash + Eq + ?Sized,
        K: Borrow<BK>,
    {
        self.get(key).is_some()
    }

    /// True when every key of `self` is in `other` and `cmp` holds for the two values.
    pub fn is_submap_by<B, RM, F>(&self, other: RM, mut cmp: F) -> bool
    where
        F: FnMut(&V, &B) -> bool,
        RM: Borrow<GenericHashMap<K, B, S, P>>,
    {
        let other: &GenericHashMap<K, B, S, P> = other.borrow();
        self.iter()
            .all(|(k, v)| other.get(k).is_some_and(|b| cmp(v, b)))
    }

    /// [`is_submap_by`](Self::is_submap_by), and `self` is strictly smaller.
    pub fn is_proper_submap_by<B, RM, F>(&self, other: RM, cmp: F) -> bool
    where
        F: FnMut(&V, &B) -> bool,
        RM: Borrow<GenericHashMap<K, B, S, P>>,
    {
        let bigger = Borrow::<GenericHashMap<K, B, S, P>>::borrow(&other).len();
        self.len() < bigger && self.is_submap_by(other, cmp)
    }

    /// True when every entry of `self` is in `other` with an equal value.
    pub fn is_submap<RM>(&self, other: RM) -> bool
    where
        V: PartialEq,
        RM: Borrow<Self>,
    {
        self.is_submap_by(Borrow::<Self>::borrow(&other), PartialEq::eq)
    }

    /// [`is_submap`](Self::is_submap), and `self` is strictly smaller.
    pub fn is_proper_submap<RM>(&self, other: RM) -> bool
    where
        V: PartialEq,
        RM: Borrow<Self>,
    {
        self.is_proper_submap_by(Borrow::<Self>::borrow(&other), PartialEq::eq)
    }
}
