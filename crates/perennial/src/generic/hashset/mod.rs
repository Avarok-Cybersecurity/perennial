//! An unordered persistent set: the map's CHAMP trie with no values.
//!
//! Same structure, iteration-order rules and hasher rules as
//! [`GenericHashMap`](crate::generic::hashmap::GenericHashMap).

mod algebra;
mod convert;
mod iter;
#[cfg(feature = "pool")]
mod pool;
mod traits;

use core::borrow::Borrow;
use core::hash::{BuildHasher, Hash};
#[cfg(feature = "std")]
use std::collections::hash_map::RandomState;

pub use iter::{ConsumingIter, Iter};

use crate::generic::hashmap::GenericHashMap;
use crate::shared_ptr::SharedPointerKind;

/// A persistent hash set, generic over its hasher builder `S` and pointer kind `P`.
pub struct GenericHashSet<A, S, P: SharedPointerKind> {
    pub(crate) map: GenericHashMap<A, (), S, P>,
}

#[cfg(feature = "std")]
impl<A, P: SharedPointerKind> GenericHashSet<A, RandomState, P> {
    /// An empty set with a fresh [`RandomState`].
    #[must_use]
    pub fn new() -> Self {
        GenericHashSet {
            map: GenericHashMap::new(),
        }
    }
}

#[cfg(feature = "std")]
impl<A: Hash + Eq + Clone, P: SharedPointerKind> GenericHashSet<A, RandomState, P> {
    /// A set holding the one element `a`.
    #[must_use]
    pub fn unit(a: A) -> Self {
        let mut set = Self::new();
        set.insert(a);
        set
    }
}

impl<A, S, P: SharedPointerKind> GenericHashSet<A, S, P> {
    /// An empty set using `hasher`, given either as `S` or as an existing shared pointer.
    #[must_use]
    pub fn with_hasher<RS>(hasher: RS) -> Self
    where
        P::Pointer<S>: From<RS>,
    {
        GenericHashSet {
            map: GenericHashMap::with_hasher(hasher),
        }
    }

    /// The shared hasher builder of this set.
    #[must_use]
    pub fn hasher(&self) -> &P::Pointer<S> {
        self.map.hasher()
    }

    /// An empty set of another element type sharing this set's hasher instance.
    #[must_use]
    pub fn new_from<A1>(&self) -> GenericHashSet<A1, S, P>
    where
        A1: Hash + Eq + Clone,
    {
        GenericHashSet {
            map: self.map.new_from(),
        }
    }

    /// True when the set holds no elements. O(1).
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    /// The number of elements. O(1).
    #[must_use]
    pub fn len(&self) -> usize {
        self.map.len()
    }

    /// True when both sets share their whole structure (two empty sets always do). O(1).
    #[must_use]
    pub fn ptr_eq(&self, other: &Self) -> bool {
        self.map.ptr_eq(&other.map)
    }

    /// Removes every element. Every element is dropped even if one of the drops panics.
    pub fn clear(&mut self) {
        self.map.clear();
    }

    /// An iterator over the elements.
    pub fn iter(&self) -> Iter<'_, A, P> {
        Iter::new(self.map.keys())
    }
}

impl<A: Hash + Eq, S: BuildHasher, P: SharedPointerKind> GenericHashSet<A, S, P> {
    /// True when `a` is in the set.
    #[must_use]
    pub fn contains<BA>(&self, a: &BA) -> bool
    where
        BA: Hash + Eq + ?Sized,
        A: Borrow<BA>,
    {
        self.map.contains_key(a)
    }

    /// True when every element of `self` is in `other`.
    pub fn is_subset<RS: Borrow<Self>>(&self, other: RS) -> bool {
        let other: &Self = other.borrow();
        self.len() <= other.len() && self.iter().all(|a| other.contains(a))
    }

    /// [`is_subset`](Self::is_subset), and `self` is strictly smaller.
    pub fn is_proper_subset<RS: Borrow<Self>>(&self, other: RS) -> bool {
        let other: &Self = other.borrow();
        self.len() < other.len() && self.is_subset(other)
    }
}

impl<A: Hash + Eq + Clone, S: BuildHasher, P: SharedPointerKind> GenericHashSet<A, S, P> {
    /// Inserts `a`. If an equal element was stored, it is replaced by `a` and returned.
    pub fn insert(&mut self, a: A) -> Option<A> {
        let hash = self.map.hash_key(&a);
        self.map
            .trie
            .insert(hash, (a, ()), true)
            .map(|(old, ())| old)
    }

    /// Removes and returns the element equal to `a`.
    pub fn remove<BA>(&mut self, a: &BA) -> Option<A>
    where
        BA: Hash + Eq + ?Sized,
        A: Borrow<BA>,
    {
        self.map.remove_with_key(a).map(|(a, ())| a)
    }

    /// A copy with `a` inserted.
    #[must_use]
    pub fn update(&self, a: A) -> Self {
        let mut out = self.clone();
        out.insert(a);
        out
    }

    /// A copy without `a`.
    #[must_use]
    pub fn without<BA>(&self, a: &BA) -> Self
    where
        BA: Hash + Eq + ?Sized,
        A: Borrow<BA>,
    {
        let mut out = self.clone();
        out.remove(a);
        out
    }

    /// Keeps only the elements for which `f` returns true.
    pub fn retain<F>(&mut self, mut f: F)
    where
        F: FnMut(&A) -> bool,
    {
        self.map.retain(|a, ()| f(a));
    }
}
