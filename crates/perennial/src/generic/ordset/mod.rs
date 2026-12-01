//! A persistent ordered set: the ordered map's B+tree with `()` values.

mod iter;
mod ops;
#[cfg(feature = "pool")]
mod pool;
mod traits;

use core::borrow::Borrow;
use core::ops::RangeBounds;

use crate::generic::ordmap::{GenericOrdMap, Keys};
use crate::shared_ptr::SharedPointerKind;

pub use iter::{ConsumingIter, DiffItem, DiffIter, Iter, RangedIter};

/// A persistent sorted set of `A`, generic over the pointer kind `P` that
/// shares its nodes.
pub struct GenericOrdSet<A, P: SharedPointerKind> {
    map: GenericOrdMap<A, (), P>,
}

impl<A, P: SharedPointerKind> GenericOrdSet<A, P> {
    /// Makes an empty set. O(1); allocates nothing.
    #[must_use]
    pub fn new() -> Self {
        GenericOrdSet {
            map: GenericOrdMap::new(),
        }
    }

    /// Makes a set holding one element.
    #[must_use]
    pub fn unit(a: A) -> Self {
        GenericOrdSet {
            map: GenericOrdMap::unit(a, ()),
        }
    }

    /// True when the set has no elements. O(1).
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    /// The number of elements. O(1).
    #[must_use]
    pub fn len(&self) -> usize {
        self.map.len()
    }

    /// True when both sets share the same root. Two empty sets are `ptr_eq`.
    #[must_use]
    pub fn ptr_eq(&self, other: &Self) -> bool {
        self.map.ptr_eq(&other.map)
    }

    /// Removes every element.
    pub fn clear(&mut self) {
        self.map.clear();
    }

    /// The smallest element.
    #[must_use]
    pub fn get_min(&self) -> Option<&A> {
        self.map.get_min().map(|e| &e.0)
    }

    /// The largest element.
    #[must_use]
    pub fn get_max(&self) -> Option<&A> {
        self.map.get_max().map(|e| &e.0)
    }

    /// An iterator over the elements, ascending.
    #[must_use]
    pub fn iter(&self) -> Iter<'_, A, P> {
        Iter {
            keys: self.map.keys(),
        }
    }
}

impl<A: Ord, P: SharedPointerKind> GenericOrdSet<A, P> {
    /// An iterator over the elements inside `range`, ascending. Empty and
    /// inverted ranges yield nothing; `len()` is exact.
    #[must_use]
    pub fn range<R, BA>(&self, range: R) -> RangedIter<'_, A, P>
    where
        R: RangeBounds<BA>,
        BA: Ord + ?Sized,
        A: Borrow<BA>,
    {
        Iter {
            keys: Keys {
                it: self.map.range(range),
            },
        }
    }

    /// True when the set holds an element equal to `a`.
    #[must_use]
    pub fn contains<BA>(&self, a: &BA) -> bool
    where
        BA: Ord + ?Sized,
        A: Borrow<BA>,
    {
        self.map.contains_key(a)
    }

    /// The stored element equal to `a`.
    #[must_use]
    pub fn get<BA>(&self, a: &BA) -> Option<&A>
    where
        BA: Ord + ?Sized,
        A: Borrow<BA>,
    {
        self.map.get_key_value(a).map(|(k, _)| k)
    }

    /// The greatest element less than or equal to `a`.
    #[must_use]
    pub fn get_prev<BA>(&self, a: &BA) -> Option<&A>
    where
        BA: Ord + ?Sized,
        A: Borrow<BA>,
    {
        self.map.get_prev(a).map(|(k, _)| k)
    }

    /// The least element greater than or equal to `a`.
    #[must_use]
    pub fn get_next<BA>(&self, a: &BA) -> Option<&A>
    where
        BA: Ord + ?Sized,
        A: Borrow<BA>,
    {
        self.map.get_next(a).map(|(k, _)| k)
    }

    /// True when every element of `self` is in `other`.
    #[must_use]
    pub fn is_subset<RS: Borrow<Self>>(&self, other: RS) -> bool {
        let other = other.borrow();
        self.len() <= other.len() && self.iter().all(|a| other.contains(a))
    }

    /// True when `self` is a subset of `other` and strictly smaller.
    #[must_use]
    pub fn is_proper_subset<RS: Borrow<Self>>(&self, other: RS) -> bool {
        self.len() < other.borrow().len() && self.is_subset(other)
    }
}

impl<A, P: SharedPointerKind> Clone for GenericOrdSet<A, P> {
    /// O(1): the clone shares every node with `self`.
    fn clone(&self) -> Self {
        GenericOrdSet {
            map: self.map.clone(),
        }
    }
}

impl<A, P: SharedPointerKind> Default for GenericOrdSet<A, P> {
    fn default() -> Self {
        Self::new()
    }
}
