//! Standard trait implementations of the set; most delegate to the map's.

use core::cmp::Ordering;
use core::fmt;
use core::hash::{BuildHasher, Hash, Hasher};
use core::iter::Sum;
use core::ops::{Add, Mul};

use super::GenericHashSet;
use crate::generic::hashmap::GenericHashMap;
use crate::shared_ptr::SharedPointerKind;

impl<A, S, P: SharedPointerKind> Clone for GenericHashSet<A, S, P> {
    /// O(1): shares the structure and the hasher.
    fn clone(&self) -> Self {
        GenericHashSet {
            map: self.map.clone(),
        }
    }
}

impl<A, S: BuildHasher + Default, P: SharedPointerKind> Default for GenericHashSet<A, S, P> {
    fn default() -> Self {
        GenericHashSet {
            map: GenericHashMap::with_shared_hasher(P::new(S::default())),
        }
    }
}

impl<A: fmt::Debug, S, P: SharedPointerKind> fmt::Debug for GenericHashSet<A, S, P> {
    /// `{a, b, ...}` in iteration order.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_set().entries(self.iter()).finish()
    }
}

impl<A, S1, S2, P1, P2> PartialEq<GenericHashSet<A, S2, P2>> for GenericHashSet<A, S1, P1>
where
    A: Hash + Eq,
    S1: BuildHasher,
    S2: BuildHasher,
    P1: SharedPointerKind,
    P2: SharedPointerKind,
{
    /// Content equality, independent of hasher instances.
    fn eq(&self, other: &GenericHashSet<A, S2, P2>) -> bool {
        self.map == other.map
    }
}

impl<A: Hash + Eq, S: BuildHasher, P: SharedPointerKind> Eq for GenericHashSet<A, S, P> {}

impl<A: Hash + Ord, S: BuildHasher, P: SharedPointerKind> PartialOrd for GenericHashSet<A, S, P> {
    /// Lexicographic over the sorted elements (independent of hasher instances).
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<A: Hash + Ord, S: BuildHasher, P: SharedPointerKind> Ord for GenericHashSet<A, S, P> {
    /// Lexicographic over the sorted elements (independent of hasher instances).
    fn cmp(&self, other: &Self) -> Ordering {
        self.map.cmp(&other.map)
    }
}

impl<A: Hash, S, P: SharedPointerKind> Hash for GenericHashSet<A, S, P> {
    /// Order-independent: equal sets hash equally whatever their hashers.
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.map.hash(state);
    }
}

impl<A: Hash + Eq + Clone, S: BuildHasher, P: SharedPointerKind> Add for GenericHashSet<A, S, P> {
    type Output = Self;

    /// [`union`](GenericHashSet::union).
    fn add(self, other: Self) -> Self {
        self.union(other)
    }
}

impl<A: Hash + Eq + Clone, S: BuildHasher, P: SharedPointerKind> Add for &GenericHashSet<A, S, P> {
    type Output = GenericHashSet<A, S, P>;

    /// [`union`](GenericHashSet::union) of two clones.
    fn add(self, other: Self) -> Self::Output {
        self.clone().union(other.clone())
    }
}

impl<A: Hash + Eq + Clone, S: BuildHasher, P: SharedPointerKind> Mul for GenericHashSet<A, S, P> {
    type Output = Self;

    /// [`intersection`](GenericHashSet::intersection).
    fn mul(self, other: Self) -> Self {
        self.intersection(other)
    }
}

impl<A: Hash + Eq + Clone, S: BuildHasher, P: SharedPointerKind> Mul for &GenericHashSet<A, S, P> {
    type Output = GenericHashSet<A, S, P>;

    /// [`intersection`](GenericHashSet::intersection) of two clones.
    fn mul(self, other: Self) -> Self::Output {
        self.clone().intersection(other.clone())
    }
}

impl<A, S, P> Sum for GenericHashSet<A, S, P>
where
    A: Hash + Eq + Clone,
    S: BuildHasher + Default,
    P: SharedPointerKind,
{
    /// [`unions`](GenericHashSet::unions).
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        Self::unions(iter)
    }
}
