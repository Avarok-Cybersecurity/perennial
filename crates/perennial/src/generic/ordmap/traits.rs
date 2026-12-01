//! Standard trait implementations.

use core::borrow::Borrow;
use core::cmp::Ordering;
use core::fmt;
use core::hash::{Hash, Hasher};
use core::iter::Sum;
use core::ops::{Add, Index, IndexMut};

use alloc::vec::Vec;

use super::build::from_unsorted;
use super::{ConsumingIter, GenericOrdMap, Iter};
use crate::shared_ptr::SharedPointerKind;

/// Panics with im's text; a literal, so the payload is a `&'static str` as in im.
macro_rules! invalid_key {
    () => {
        panic!("OrdMap::index: invalid key")
    };
}

impl<K: fmt::Debug, V: fmt::Debug, P: SharedPointerKind> fmt::Debug for GenericOrdMap<K, V, P> {
    /// `{1: "a", 2: "b"}`, ascending by key.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_map().entries(self.iter()).finish()
    }
}

impl<K: Ord, V: PartialEq, P: SharedPointerKind> PartialEq for GenericOrdMap<K, V, P> {
    /// Same keys with equal values. Subtrees the two maps share count as
    /// equal without comparing their values, so a map always equals its clone.
    fn eq(&self, other: &Self) -> bool {
        self.len() == other.len() && self.diff(other).next().is_none()
    }
}

impl<K: Ord, V: Eq, P: SharedPointerKind> Eq for GenericOrdMap<K, V, P> {}

impl<K: Ord, V: PartialOrd, P: SharedPointerKind> PartialOrd for GenericOrdMap<K, V, P> {
    /// Lexicographic over the ascending `(key, value)` pairs.
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        self.iter().partial_cmp(other.iter())
    }
}

impl<K: Ord, V: Ord, P: SharedPointerKind> Ord for GenericOrdMap<K, V, P> {
    /// Lexicographic over the ascending `(key, value)` pairs.
    fn cmp(&self, other: &Self) -> Ordering {
        self.iter().cmp(other.iter())
    }
}

impl<K: Hash, V: Hash, P: SharedPointerKind> Hash for GenericOrdMap<K, V, P> {
    /// Feeds every key and value in ascending order, with no length prefix.
    fn hash<H: Hasher>(&self, state: &mut H) {
        for (k, v) in self.iter() {
            k.hash(state);
            v.hash(state);
        }
    }
}

impl<K, V, P: SharedPointerKind> AsRef<GenericOrdMap<K, V, P>> for GenericOrdMap<K, V, P> {
    fn as_ref(&self) -> &Self {
        self
    }
}

impl<BK, K, V, P> Index<&BK> for GenericOrdMap<K, V, P>
where
    BK: Ord + ?Sized,
    K: Ord + Borrow<BK>,
    P: SharedPointerKind,
{
    type Output = V;

    /// Panics with `OrdMap::index: invalid key` when the key is absent.
    fn index(&self, key: &BK) -> &V {
        self.get(key).unwrap_or_else(|| invalid_key!())
    }
}

impl<BK, K, V, P> IndexMut<&BK> for GenericOrdMap<K, V, P>
where
    BK: Ord + ?Sized,
    K: Ord + Clone + Borrow<BK>,
    V: Clone,
    P: SharedPointerKind,
{
    /// Panics with `OrdMap::index: invalid key` when the key is absent.
    fn index_mut(&mut self, key: &BK) -> &mut V {
        self.get_mut(key).unwrap_or_else(|| invalid_key!())
    }
}

impl<K: Ord + Clone, V: Clone, P: SharedPointerKind> Add for GenericOrdMap<K, V, P> {
    type Output = Self;

    /// [`union`](GenericOrdMap::union): `self`'s values win.
    fn add(self, other: Self) -> Self {
        self.union(other)
    }
}

impl<K: Ord + Clone, V: Clone, P: SharedPointerKind> Add for &GenericOrdMap<K, V, P> {
    type Output = GenericOrdMap<K, V, P>;

    /// [`union`](GenericOrdMap::union) of two clones: `self`'s values win.
    fn add(self, other: Self) -> GenericOrdMap<K, V, P> {
        self.clone().union(other.clone())
    }
}

impl<K: Ord + Clone, V: Clone, P: SharedPointerKind> Sum for GenericOrdMap<K, V, P> {
    /// [`unions`](GenericOrdMap::unions): the leftmost value wins.
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        Self::unions(iter)
    }
}

impl<K, V, RK, RV, P> Extend<(RK, RV)> for GenericOrdMap<K, V, P>
where
    K: Ord + Clone + From<RK>,
    V: Clone + From<RV>,
    P: SharedPointerKind,
{
    /// Inserts every pair; later duplicates win.
    fn extend<I: IntoIterator<Item = (RK, RV)>>(&mut self, iter: I) {
        for (k, v) in iter {
            self.insert(K::from(k), V::from(v));
        }
    }
}

impl<K, V, RK, RV, P> FromIterator<(RK, RV)> for GenericOrdMap<K, V, P>
where
    K: Ord + Clone + From<RK>,
    V: Clone + From<RV>,
    P: SharedPointerKind,
{
    /// Builds the map bottom-up from the sorted pairs; later duplicates win.
    fn from_iter<I: IntoIterator<Item = (RK, RV)>>(iter: I) -> Self {
        let entries: Vec<(K, V)> = iter
            .into_iter()
            .map(|(k, v)| (K::from(k), V::from(v)))
            .collect();
        Self::from_root(from_unsorted::<K, V, P>(entries))
    }
}

impl<K: Clone, V: Clone, P: SharedPointerKind> IntoIterator for GenericOrdMap<K, V, P> {
    type Item = (K, V);
    type IntoIter = ConsumingIter<(K, V), P>;

    fn into_iter(self) -> Self::IntoIter {
        ConsumingIter::new(self)
    }
}

impl<'a, K, V, P: SharedPointerKind> IntoIterator for &'a GenericOrdMap<K, V, P> {
    type Item = (&'a K, &'a V);
    type IntoIter = Iter<'a, K, V, P>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
