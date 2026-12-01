//! Persistent (copying) operations, splitting and slicing.

use core::borrow::Borrow;
use core::ops::Bound;

use super::build::from_sorted;
use super::node::second;
use super::{GenericOrdMap, Iter};
use crate::shared_ptr::SharedPointerKind;

impl<K: Ord + Clone, V: Clone, P: SharedPointerKind> GenericOrdMap<K, V, P> {
    /// A new map holding the entries at positions `lo..hi`.
    pub(crate) fn slice(&self, lo: usize, hi: usize) -> Self {
        let entries = Iter::new(self.root_node(), lo, hi)
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        Self::from_root(from_sorted::<K, V, P>(entries))
    }

    /// A copy of the map with `value` stored for `key`.
    #[must_use]
    pub fn update(&self, key: K, value: V) -> Self {
        let mut out = self.clone();
        out.insert(key, value);
        out
    }

    /// Stores `value` for `key`, or `f(old, value)` when the key is present.
    #[must_use]
    pub fn update_with<F>(self, key: K, value: V, f: F) -> Self
    where
        F: FnOnce(V, V) -> V,
    {
        self.update_with_key(key, value, |_, old, new| f(old, new))
    }

    /// Stores `value` for `key`, or `f(&key, old, value)` when the key is present.
    #[must_use]
    pub fn update_with_key<F>(mut self, key: K, value: V, f: F) -> Self
    where
        F: FnOnce(&K, V, V) -> V,
    {
        let new = match self.remove_with_key(&key) {
            Some(old) => f(&key, second(old), value),
            None => value,
        };
        self.insert(key, new);
        self
    }

    /// As [`update_with_key`](Self::update_with_key), also returning the
    /// previous value.
    #[must_use]
    pub fn update_lookup_with_key<F>(mut self, key: K, value: V, f: F) -> (Option<V>, Self)
    where
        F: FnOnce(&K, &V, V) -> V,
    {
        match self.remove_with_key(&key) {
            Some(old) => {
                let old = second(old);
                let new = f(&key, &old, value);
                self.insert(key, new);
                (Some(old), self)
            }
            None => {
                self.insert(key, value);
                (None, self)
            }
        }
    }

    /// A copy of the map in which the value for `key` is replaced by
    /// `f(current)`; `None` from `f` removes the key.
    #[must_use]
    pub fn alter<F>(&self, f: F, key: K) -> Self
    where
        F: FnOnce(Option<V>) -> Option<V>,
    {
        let mut out = self.clone();
        let old = out.remove(&key);
        if let Some(new) = f(old) {
            out.insert(key, new);
        }
        out
    }

    /// A copy of the map without `key`.
    #[must_use]
    pub fn without<BK>(&self, key: &BK) -> Self
    where
        BK: Ord + ?Sized,
        K: Borrow<BK>,
    {
        let mut out = self.clone();
        out.remove(key);
        out
    }

    /// The value for `key` and a copy of the map without it.
    #[must_use]
    pub fn extract<BK>(&self, key: &BK) -> Option<(V, Self)>
    where
        BK: Ord + ?Sized,
        K: Borrow<BK>,
    {
        self.extract_with_key(key)
            .map(|(k, v, m)| second((k, (v, m))))
    }

    /// The stored key and value for `key` and a copy of the map without them.
    #[must_use]
    pub fn extract_with_key<BK>(&self, key: &BK) -> Option<(K, V, Self)>
    where
        BK: Ord + ?Sized,
        K: Borrow<BK>,
    {
        let mut out = self.clone();
        let (k, v) = out.remove_with_key(key)?;
        Some((k, v, out))
    }

    /// The entries with keys below `split` and those above it; an entry equal
    /// to `split` is dropped.
    #[must_use]
    pub fn split<BK>(&self, split: &BK) -> (Self, Self)
    where
        BK: Ord + ?Sized,
        K: Borrow<BK>,
    {
        let (left, _, right) = self.split_lookup(split);
        (left, right)
    }

    /// As [`split`](Self::split), also returning the dropped value.
    #[must_use]
    pub fn split_lookup<BK>(&self, split: &BK) -> (Self, Option<V>, Self)
    where
        BK: Ord + ?Sized,
        K: Borrow<BK>,
    {
        let below = self
            .positions(&(Bound::Unbounded, Bound::Excluded(split)))
            .1;
        let upto = self
            .positions(&(Bound::Unbounded, Bound::Included(split)))
            .1;
        let found = self.get(split).cloned();
        (self.slice(0, below), found, self.slice(upto, self.len()))
    }

    /// The `n` entries with the smallest keys (all of them when `n >= len`).
    #[must_use]
    pub fn take(&self, n: usize) -> Self {
        self.slice(0, n.min(self.len()))
    }

    /// All but the `n` entries with the smallest keys.
    #[must_use]
    pub fn skip(&self, n: usize) -> Self {
        self.slice(n.min(self.len()), self.len())
    }

    /// The smallest entry's value and a copy of the map without it.
    #[must_use]
    pub fn without_min(&self) -> (Option<V>, Self) {
        let (e, m) = self.without_min_with_key();
        (e.map(second), m)
    }

    /// The smallest entry and a copy of the map without it.
    #[must_use]
    pub fn without_min_with_key(&self) -> (Option<(K, V)>, Self) {
        let mut out = self.clone();
        let e = out.pop_first();
        (e, out)
    }

    /// The largest entry's value and a copy of the map without it.
    #[must_use]
    pub fn without_max(&self) -> (Option<V>, Self) {
        let (e, m) = self.without_max_with_key();
        (e.map(second), m)
    }

    /// The largest entry and a copy of the map without it.
    #[must_use]
    pub fn without_max_with_key(&self) -> (Option<(K, V)>, Self) {
        let mut out = self.clone();
        let e = out.pop_last();
        (e, out)
    }
}
