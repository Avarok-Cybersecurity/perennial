//! Mutation, persistent operations, set algebra and splitting.

use core::borrow::Borrow;

use super::GenericOrdSet;
use crate::generic::ordmap::{second, Merged, FOLD_RATIO};
use crate::shared_ptr::SharedPointerKind;

impl<A: Ord + Clone, P: SharedPointerKind> GenericOrdSet<A, P> {
    /// Inserts `a`, returning the equal element it replaced.
    pub fn insert(&mut self, a: A) -> Option<A> {
        self.map.insert_entry(a, ()).map(|(old, ())| old)
    }

    /// Removes the element equal to `a`, returning it.
    pub fn remove<BA>(&mut self, a: &BA) -> Option<A>
    where
        BA: Ord + ?Sized,
        A: Borrow<BA>,
    {
        self.map.remove_with_key(a).map(|(old, ())| old)
    }

    /// Removes and returns the smallest element.
    pub fn remove_min(&mut self) -> Option<A> {
        self.map.pop_first().map(|(a, ())| a)
    }

    /// Removes and returns the largest element.
    pub fn remove_max(&mut self) -> Option<A> {
        self.map.pop_last().map(|(a, ())| a)
    }

    /// A copy of the set with `a` inserted.
    #[must_use]
    pub fn update(&self, a: A) -> Self {
        let mut out = self.clone();
        out.insert(a);
        out
    }

    /// A copy of the set without `a`.
    #[must_use]
    pub fn without<BA>(&self, a: &BA) -> Self
    where
        BA: Ord + ?Sized,
        A: Borrow<BA>,
    {
        let mut out = self.clone();
        out.remove(a);
        out
    }

    /// The smallest element and a copy of the set without it.
    #[must_use]
    pub fn without_min(&self) -> (Option<A>, Self) {
        let mut out = self.clone();
        (out.remove_min(), out)
    }

    /// The largest element and a copy of the set without it.
    #[must_use]
    pub fn without_max(&self) -> (Option<A>, Self) {
        let mut out = self.clone();
        (out.remove_max(), out)
    }

    /// Elements in either set. For elements in both, the smaller set's element
    /// is kept (`other`'s when the sizes are equal).
    #[must_use]
    pub fn union(self, other: Self) -> Self {
        let (mut big, small) = if self.len() >= other.len() {
            (self, other)
        } else {
            (other, self)
        };
        if small.len().saturating_mul(FOLD_RATIO) <= big.len() {
            for a in small {
                big.insert(a);
            }
            return big;
        }
        let map = big.map.merge(small.map, |m| match m {
            Merged::Left(a, ()) | Merged::Right(a, ()) => Some((a, ())),
            Merged::Both(from_big, (), from_small, ()) => {
                Some((second((from_big, from_small)), ()))
            }
        });
        GenericOrdSet { map }
    }

    /// The union of all the sets.
    #[must_use]
    pub fn unions<I: IntoIterator<Item = Self>>(i: I) -> Self {
        i.into_iter().fold(Self::new(), Self::union)
    }

    /// The symmetric difference (an alias kept from im).
    #[deprecated(
        since = "0.1.0",
        note = "use symmetric_difference or relative_complement"
    )]
    #[must_use]
    pub fn difference(self, other: Self) -> Self {
        self.symmetric_difference(other)
    }

    /// Elements in exactly one of the sets.
    #[must_use]
    pub fn symmetric_difference(self, other: Self) -> Self {
        GenericOrdSet {
            map: self.map.symmetric_difference(other.map),
        }
    }

    /// Elements of `self` that are not in `other`.
    #[must_use]
    pub fn relative_complement(self, other: Self) -> Self {
        GenericOrdSet {
            map: self.map.relative_complement(other.map),
        }
    }

    /// Elements in both sets; `other`'s element is kept.
    #[must_use]
    pub fn intersection(self, other: Self) -> Self {
        let map = self.map.merge(other.map, |m| match m {
            Merged::Both(a, (), b, ()) => Some((second((a, b)), ())),
            _ => None,
        });
        GenericOrdSet { map }
    }

    /// The elements below `split` and those above it; an equal one is dropped.
    #[must_use]
    pub fn split<BA>(self, split: &BA) -> (Self, Self)
    where
        BA: Ord + ?Sized,
        A: Borrow<BA>,
    {
        let (left, _, right) = self.split_member(split);
        (left, right)
    }

    /// As [`split`](Self::split), also telling whether `split` was present.
    #[must_use]
    pub fn split_member<BA>(self, split: &BA) -> (Self, bool, Self)
    where
        BA: Ord + ?Sized,
        A: Borrow<BA>,
    {
        let (left, found, right) = self.map.split_lookup(split);
        // Dropped before the result is built, so a panicking element `Drop`
        // unwinds through locals instead of leaking the returned halves.
        drop(self);
        (
            GenericOrdSet { map: left },
            found.is_some(),
            GenericOrdSet { map: right },
        )
    }

    /// The `n` smallest elements (all of them when `n >= len`).
    #[must_use]
    pub fn take(&self, n: usize) -> Self {
        GenericOrdSet {
            map: self.map.take(n),
        }
    }

    /// All but the `n` smallest elements.
    #[must_use]
    pub fn skip(&self, n: usize) -> Self {
        GenericOrdSet {
            map: self.map.skip(n),
        }
    }
}
