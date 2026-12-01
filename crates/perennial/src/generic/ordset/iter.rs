//! Set iterators and the set diff, as views of the map's.

use core::fmt;
use core::iter::FusedIterator;

use super::GenericOrdSet;
use crate::generic::ordmap::{self, Keys, RawDiff, Side};
use crate::shared_ptr::SharedPointerKind;

/// An iterator over the elements of a set, or a range of it, ascending.
/// Exact-size and double-ended.
pub struct Iter<'a, A, P: SharedPointerKind> {
    pub(super) keys: Keys<'a, A, (), P>,
}

/// The iterator `range` returns: the same type as [`Iter`].
pub type RangedIter<'a, A, P> = Iter<'a, A, P>;

impl<A, P: SharedPointerKind> Clone for Iter<'_, A, P> {
    fn clone(&self) -> Self {
        Iter {
            keys: self.keys.clone(),
        }
    }
}

impl<'a, A, P: SharedPointerKind> Iterator for Iter<'a, A, P> {
    type Item = &'a A;

    fn next(&mut self) -> Option<&'a A> {
        self.keys.next()
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.keys.size_hint()
    }
}

impl<A, P: SharedPointerKind> DoubleEndedIterator for Iter<'_, A, P> {
    fn next_back(&mut self) -> Option<Self::Item> {
        self.keys.next_back()
    }
}

impl<A, P: SharedPointerKind> ExactSizeIterator for Iter<'_, A, P> {}
impl<A, P: SharedPointerKind> FusedIterator for Iter<'_, A, P> {}

impl<A: fmt::Debug, P: SharedPointerKind> fmt::Debug for Iter<'_, A, P> {
    /// Lists the elements still to be visited.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.clone()).finish()
    }
}

/// A consuming iterator over the elements of a set, ascending.
pub struct ConsumingIter<A, P: SharedPointerKind> {
    pub(super) inner: ordmap::ConsumingIter<(A, ()), P>,
}

impl<A: Clone, P: SharedPointerKind> Clone for ConsumingIter<A, P> {
    fn clone(&self) -> Self {
        ConsumingIter {
            inner: self.inner.clone(),
        }
    }
}

impl<A: Clone, P: SharedPointerKind> Iterator for ConsumingIter<A, P> {
    type Item = A;

    fn next(&mut self) -> Option<A> {
        self.inner.next().map(|(a, ())| a)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.inner.size_hint()
    }
}

impl<A: Clone, P: SharedPointerKind> DoubleEndedIterator for ConsumingIter<A, P> {
    fn next_back(&mut self) -> Option<A> {
        self.inner.next_back().map(|(a, ())| a)
    }
}

impl<A: Clone, P: SharedPointerKind> ExactSizeIterator for ConsumingIter<A, P> {}
impl<A: Clone, P: SharedPointerKind> FusedIterator for ConsumingIter<A, P> {}

/// One difference between two sets.
#[derive(Debug, PartialEq, Eq)]
pub enum DiffItem<'a, A> {
    /// The element is only in the second set.
    Add(&'a A),
    /// The sets hold elements that are equal by `Ord` but not by `PartialEq`.
    Update {
        /// The element in the first set.
        old: &'a A,
        /// The element in the second set.
        new: &'a A,
    },
    /// The element is only in the first set.
    Remove(&'a A),
}

/// An iterator over the differences between two sets, ascending.
pub struct DiffIter<'a, A, P: SharedPointerKind> {
    raw: RawDiff<'a, A, (), P>,
}

impl<A: Ord, P: SharedPointerKind> GenericOrdSet<A, P> {
    /// The edits that turn `self` into `other`, ascending. Elements that are
    /// equal by `Ord` but differ by `PartialEq` appear as `Update`. Subtrees
    /// the two sets share are skipped without being compared.
    #[must_use]
    pub fn diff<'a>(&'a self, other: &'a Self) -> DiffIter<'a, A, P> {
        DiffIter {
            raw: RawDiff::new(&self.map, &other.map),
        }
    }
}

impl<'a, A: Ord, P: SharedPointerKind> Iterator for DiffIter<'a, A, P> {
    type Item = DiffItem<'a, A>;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            return Some(match self.raw.step()? {
                Side::Left((a, ())) => DiffItem::Remove(a),
                Side::Right((a, ())) => DiffItem::Add(a),
                Side::Both((a, ()), (b, ())) if a != b => DiffItem::Update { old: a, new: b },
                Side::Both(..) => continue,
            });
        }
    }
}

impl<A: Ord, P: SharedPointerKind> FusedIterator for DiffIter<'_, A, P> {}
