//! Ordering-based edits: stable sorting and sorted insertion.

use alloc::vec::Vec;
use core::cmp::Ordering;
use core::mem;

use super::GenericVector;
use crate::shared_ptr::SharedPointerKind;

/// Holds the elements while they are sorted and puts them back even if the comparator
/// panics, so the vector keeps every element.
struct Restore<'v, A: Clone, P: SharedPointerKind> {
    into: &'v mut GenericVector<A, P>,
    buf: Vec<A>,
}

impl<A: Clone, P: SharedPointerKind> Drop for Restore<'_, A, P> {
    fn drop(&mut self) {
        self.into.extend(mem::take(&mut self.buf));
    }
}

impl<A: Clone, P: SharedPointerKind> GenericVector<A, P> {
    /// Sorts ascending. Stable (equal elements keep their order). O(n log n).
    pub fn sort(&mut self)
    where
        A: Ord,
    {
        self.sort_by(Ord::cmp);
    }

    /// Sorts by a comparator. Stable. O(n log n).
    pub fn sort_by<F>(&mut self, cmp: F)
    where
        F: Fn(&A, &A) -> Ordering,
    {
        let buf = self.take_all();
        let mut guard = Restore { into: self, buf };
        guard.buf.sort_by(|a, b| cmp(a, b));
    }

    /// Inserts `item` keeping the vector sorted; it goes after existing equal elements.
    pub fn insert_ord(&mut self, item: A)
    where
        A: Ord,
    {
        self.insert_ord_by(item, Ord::cmp);
    }

    /// Inserts `item` keeping the vector sorted by `f`; it goes after equal elements.
    pub fn insert_ord_by<F>(&mut self, item: A, mut f: F)
    where
        F: FnMut(&A, &A) -> Ordering,
    {
        let after_equal = |x: &A| match f(x, &item) {
            Ordering::Greater => Ordering::Greater,
            Ordering::Less | Ordering::Equal => Ordering::Less,
        };
        let (Ok(at) | Err(at)) = self.binary_search_by(after_equal);
        self.insert(at, item);
    }

    /// Inserts `item` keeping the vector sorted by the key `f`; it goes after equal keys.
    pub fn insert_ord_by_key<K, F>(&mut self, item: A, mut f: F)
    where
        K: Ord,
        F: FnMut(&A) -> K,
    {
        let key = f(&item);
        self.insert_ord_by(item, |x, _| f(x).cmp(&key));
    }
}
