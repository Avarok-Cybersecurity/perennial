//! Standard trait implementations and conversions.

use alloc::borrow::ToOwned;
use alloc::collections::BTreeSet;
use alloc::vec::Vec;
use core::borrow::Borrow;
use core::cmp::Ordering;
use core::fmt;
use core::hash::{Hash, Hasher};
use core::iter::Sum;
use core::ops::{Add, Mul};

use super::{ConsumingIter, GenericOrdSet, Iter};
use crate::shared_ptr::SharedPointerKind;

impl<A: fmt::Debug, P: SharedPointerKind> fmt::Debug for GenericOrdSet<A, P> {
    /// `{1, 2, 3}`, ascending.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_set().entries(self.iter()).finish()
    }
}

impl<A: Ord, P: SharedPointerKind> PartialEq for GenericOrdSet<A, P> {
    /// Element-wise `PartialEq` over the ascending sequences; subtrees the two
    /// sets share count as equal without being compared.
    fn eq(&self, other: &Self) -> bool {
        self.len() == other.len() && self.diff(other).next().is_none()
    }
}

impl<A: Ord, P: SharedPointerKind> Eq for GenericOrdSet<A, P> {}

impl<A: Ord, P: SharedPointerKind> PartialOrd for GenericOrdSet<A, P> {
    /// Lexicographic over the ascending elements.
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<A: Ord, P: SharedPointerKind> Ord for GenericOrdSet<A, P> {
    /// Lexicographic over the ascending elements.
    fn cmp(&self, other: &Self) -> Ordering {
        self.iter().cmp(other.iter())
    }
}

impl<A: Hash, P: SharedPointerKind> Hash for GenericOrdSet<A, P> {
    /// Feeds every element in ascending order, with no length prefix.
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.iter().for_each(|a| a.hash(state));
    }
}

impl<A: Ord + Clone, P: SharedPointerKind> Add for GenericOrdSet<A, P> {
    type Output = Self;
    /// [`union`](GenericOrdSet::union).
    fn add(self, other: Self) -> Self {
        self.union(other)
    }
}

impl<A: Ord + Clone, P: SharedPointerKind> Add for &GenericOrdSet<A, P> {
    type Output = GenericOrdSet<A, P>;
    /// [`union`](GenericOrdSet::union) of two clones.
    fn add(self, other: Self) -> GenericOrdSet<A, P> {
        self.clone().union(other.clone())
    }
}

impl<A: Ord + Clone, P: SharedPointerKind> Mul for GenericOrdSet<A, P> {
    type Output = Self;
    /// [`intersection`](GenericOrdSet::intersection).
    fn mul(self, other: Self) -> Self {
        self.intersection(other)
    }
}

impl<A: Ord + Clone, P: SharedPointerKind> Mul for &GenericOrdSet<A, P> {
    type Output = GenericOrdSet<A, P>;
    /// [`intersection`](GenericOrdSet::intersection) of two clones.
    fn mul(self, other: Self) -> GenericOrdSet<A, P> {
        self.clone().intersection(other.clone())
    }
}

impl<A: Ord + Clone, P: SharedPointerKind> Sum for GenericOrdSet<A, P> {
    /// [`unions`](GenericOrdSet::unions).
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        Self::unions(iter)
    }
}

impl<A: Ord + Clone + From<R>, R, P: SharedPointerKind> Extend<R> for GenericOrdSet<A, P> {
    /// Inserts every element; a later equal element replaces an earlier one.
    fn extend<I: IntoIterator<Item = R>>(&mut self, iter: I) {
        iter.into_iter().for_each(|r| {
            self.insert(A::from(r));
        });
    }
}

impl<A: Ord + Clone + From<R>, R, P: SharedPointerKind> FromIterator<R> for GenericOrdSet<A, P> {
    /// Builds the set bottom-up; of equal elements the last is kept.
    fn from_iter<I: IntoIterator<Item = R>>(iter: I) -> Self {
        GenericOrdSet {
            map: iter.into_iter().map(|r| (A::from(r), ())).collect(),
        }
    }
}

impl<A: Clone, P: SharedPointerKind> IntoIterator for GenericOrdSet<A, P> {
    type Item = A;
    type IntoIter = ConsumingIter<A, P>;
    fn into_iter(self) -> ConsumingIter<A, P> {
        ConsumingIter {
            inner: self.map.into_iter(),
        }
    }
}

impl<'a, A, P: SharedPointerKind> IntoIterator for &'a GenericOrdSet<A, P> {
    type Item = &'a A;
    type IntoIter = Iter<'a, A, P>;
    fn into_iter(self) -> Iter<'a, A, P> {
        self.iter()
    }
}

impl<A: Ord + Clone, P: SharedPointerKind> From<Vec<A>> for GenericOrdSet<A, P> {
    fn from(v: Vec<A>) -> Self {
        v.into_iter().collect()
    }
}

impl<A: Ord + Clone, P: SharedPointerKind> From<BTreeSet<A>> for GenericOrdSet<A, P> {
    fn from(s: BTreeSet<A>) -> Self {
        s.into_iter().collect()
    }
}

macro_rules! from_cloned {
    ($($src:ty),*) => {$(
        impl<'a, A: Ord + Clone, P: SharedPointerKind> From<$src> for GenericOrdSet<A, P> {
            fn from(src: $src) -> Self {
                src.iter().cloned().collect()
            }
        }
    )*};
}

from_cloned!(&'a Vec<A>, &'a [A], &'a BTreeSet<A>);

#[cfg(feature = "std")]
impl<A: Ord + Clone, S, P: SharedPointerKind> From<std::collections::HashSet<A, S>>
    for GenericOrdSet<A, P>
{
    fn from(s: std::collections::HashSet<A, S>) -> Self {
        s.into_iter().collect()
    }
}

#[cfg(feature = "std")]
impl<'a, A: Ord + Clone, S, P: SharedPointerKind> From<&'a std::collections::HashSet<A, S>>
    for GenericOrdSet<A, P>
{
    fn from(s: &'a std::collections::HashSet<A, S>) -> Self {
        s.iter().cloned().collect()
    }
}

impl<'a, A, OA, P> From<&'a GenericOrdSet<&'a A, P>> for GenericOrdSet<OA, P>
where
    A: ToOwned<Owned = OA> + Ord + ?Sized,
    OA: Ord + Clone + Borrow<A>,
    P: SharedPointerKind,
{
    /// An owning copy of a set of references.
    fn from(src: &'a GenericOrdSet<&'a A, P>) -> Self {
        src.iter().map(|a| (*a).to_owned()).collect()
    }
}
