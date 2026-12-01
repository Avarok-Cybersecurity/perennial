//! Read-only queries and ordered navigation.

use core::borrow::Borrow;
use core::ops::{Bound, RangeBounds};

use super::{GenericOrdMap, Iter, Keys, Values};
use crate::shared_ptr::SharedPointerKind;

impl<K, V, P: SharedPointerKind> GenericOrdMap<K, V, P> {
    /// An iterator over all entries, ascending by key.
    #[must_use]
    pub fn iter(&self) -> Iter<'_, K, V, P> {
        Iter::new(self.root_node(), 0, self.len())
    }

    /// An iterator over the keys, ascending.
    #[must_use]
    pub fn keys(&self) -> Keys<'_, K, V, P> {
        Keys { it: self.iter() }
    }

    /// An iterator over the values, in ascending key order.
    #[must_use]
    pub fn values(&self) -> Values<'_, K, V, P> {
        Values { it: self.iter() }
    }

    /// The entry with the smallest key.
    #[must_use]
    pub fn get_min(&self) -> Option<&(K, V)> {
        self.root_node()?.first()
    }

    /// The entry with the largest key.
    #[must_use]
    pub fn get_max(&self) -> Option<&(K, V)> {
        self.root_node()?.last()
    }
}

impl<K: Ord, V, P: SharedPointerKind> GenericOrdMap<K, V, P> {
    /// The value stored for `key`.
    #[must_use]
    pub fn get<BK>(&self, key: &BK) -> Option<&V>
    where
        BK: Ord + ?Sized,
        K: Borrow<BK>,
    {
        self.root_node()?.lookup(key).map(|e| &e.1)
    }

    /// The stored key and value for `key`.
    #[must_use]
    pub fn get_key_value<BK>(&self, key: &BK) -> Option<(&K, &V)>
    where
        BK: Ord + ?Sized,
        K: Borrow<BK>,
    {
        self.root_node()?.lookup(key).map(|e| (&e.0, &e.1))
    }

    /// True when the map has an entry for `key`.
    #[must_use]
    pub fn contains_key<BK>(&self, key: &BK) -> bool
    where
        BK: Ord + ?Sized,
        K: Borrow<BK>,
    {
        self.get(key).is_some()
    }

    /// The entry with the greatest key less than or equal to `key`.
    #[must_use]
    pub fn get_prev<BK>(&self, key: &BK) -> Option<(&K, &V)>
    where
        BK: Ord + ?Sized,
        K: Borrow<BK>,
    {
        let root = self.root_node()?;
        let i = root.rank(key, true).checked_sub(1)?;
        root.nth(i).map(|e| (&e.0, &e.1))
    }

    /// The entry with the least key greater than or equal to `key`.
    #[must_use]
    pub fn get_next<BK>(&self, key: &BK) -> Option<(&K, &V)>
    where
        BK: Ord + ?Sized,
        K: Borrow<BK>,
    {
        let root = self.root_node()?;
        root.nth(root.rank(key, false)).map(|e| (&e.0, &e.1))
    }

    /// The positions `lo..hi` of the entries whose keys lie in `range`.
    pub(crate) fn positions<R, BK>(&self, range: &R) -> (usize, usize)
    where
        R: RangeBounds<BK>,
        BK: Ord + ?Sized,
        K: Borrow<BK>,
    {
        let Some(root) = self.root_node() else {
            return (0, 0);
        };
        let lo = match range.start_bound() {
            Bound::Included(k) => root.rank(k, false),
            Bound::Excluded(k) => root.rank(k, true),
            Bound::Unbounded => 0,
        };
        let hi = match range.end_bound() {
            Bound::Included(k) => root.rank(k, true),
            Bound::Excluded(k) => root.rank(k, false),
            Bound::Unbounded => self.len(),
        };
        (lo, hi.max(lo))
    }

    /// An iterator over the entries whose keys lie in `range`, ascending.
    /// Empty and inverted ranges yield nothing; `len()` is exact.
    #[must_use]
    pub fn range<R, BK>(&self, range: R) -> Iter<'_, K, V, P>
    where
        R: RangeBounds<BK>,
        BK: Ord + ?Sized,
        K: Borrow<BK>,
    {
        let (lo, hi) = self.positions(&range);
        Iter::new(self.root_node(), lo, hi)
    }

    /// True when every key of `self` is in `other` and `cmp` accepts each pair
    /// of values.
    #[must_use]
    pub fn is_submap_by<B, RM, F>(&self, other: RM, mut cmp: F) -> bool
    where
        F: FnMut(&V, &B) -> bool,
        RM: Borrow<GenericOrdMap<K, B, P>>,
    {
        let other = other.borrow();
        self.len() <= other.len()
            && self
                .iter()
                .all(|(k, v)| other.get(k).is_some_and(|b| cmp(v, b)))
    }

    /// As [`is_submap_by`](Self::is_submap_by), and `other` has more entries.
    #[must_use]
    pub fn is_proper_submap_by<B, RM, F>(&self, other: RM, cmp: F) -> bool
    where
        F: FnMut(&V, &B) -> bool,
        RM: Borrow<GenericOrdMap<K, B, P>>,
    {
        self.len() < other.borrow().len() && self.is_submap_by(other, cmp)
    }

    /// True when every entry of `self` is in `other` with an equal value.
    #[must_use]
    pub fn is_submap<RM>(&self, other: RM) -> bool
    where
        V: PartialEq,
        RM: Borrow<Self>,
    {
        self.is_submap_by(other.borrow(), PartialEq::eq)
    }

    /// As [`is_submap`](Self::is_submap), and `other` has more entries.
    #[must_use]
    pub fn is_proper_submap<RM>(&self, other: RM) -> bool
    where
        V: PartialEq,
        RM: Borrow<Self>,
    {
        self.is_proper_submap_by(other.borrow(), PartialEq::eq)
    }
}
