//! Building and converting sets: `FromIterator`, `Extend`, `IntoIterator` and `From`.

use alloc::borrow::ToOwned;
use alloc::collections::BTreeSet;
use alloc::vec::Vec;
use core::borrow::Borrow;
use core::hash::{BuildHasher, Hash};

use super::{ConsumingIter, GenericHashSet, Iter};
use crate::shared_ptr::SharedPointerKind;

impl<A, R, S, P> Extend<R> for GenericHashSet<A, S, P>
where
    A: Hash + Eq + Clone + From<R>,
    S: BuildHasher,
    P: SharedPointerKind,
{
    /// Inserts each item, converted with `From`; a later equal item replaces the stored one.
    fn extend<I: IntoIterator<Item = R>>(&mut self, iter: I) {
        for item in iter {
            self.insert(From::from(item));
        }
    }
}

impl<A, RA, S, P> FromIterator<RA> for GenericHashSet<A, S, P>
where
    A: Hash + Eq + Clone + From<RA>,
    S: BuildHasher + Default,
    P: SharedPointerKind,
{
    /// The last of several equal items is kept.
    fn from_iter<I: IntoIterator<Item = RA>>(iter: I) -> Self {
        let mut set = Self::default();
        set.extend(iter);
        set
    }
}

impl<A: Clone, S, P: SharedPointerKind> IntoIterator for GenericHashSet<A, S, P> {
    type Item = A;
    type IntoIter = ConsumingIter<A, P>;

    fn into_iter(self) -> Self::IntoIter {
        ConsumingIter::new(self.map.into_iter())
    }
}

impl<'a, A, S, P: SharedPointerKind> IntoIterator for &'a GenericHashSet<A, S, P> {
    type Item = &'a A;
    type IntoIter = Iter<'a, A, P>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

/// `From` conversions that collect an owned or cloned sequence of elements.
macro_rules! from_elements {
    ($( [$($gen:tt)*] $src:ty => $conv:expr; )*) => {$(
        impl<A, S, P, $($gen)*> From<$src> for GenericHashSet<A, S, P>
        where
            A: Hash + Eq + Clone,
            S: BuildHasher + Default,
            P: SharedPointerKind,
        {
            fn from(source: $src) -> Self {
                #[allow(clippy::redundant_closure_call)]
                ($conv)(source)
            }
        }
    )*};
}

from_elements! {
    [] Vec<A> => |v: Vec<A>| v.into_iter().collect();
    [] &Vec<A> => |v: &Vec<A>| v.iter().cloned().collect();
    [] &[A] => |v: &[A]| v.iter().cloned().collect();
    [] BTreeSet<A> => |v: BTreeSet<A>| v.into_iter().collect();
    [] &BTreeSet<A> => |v: &BTreeSet<A>| v.iter().cloned().collect();
    [const N: usize] [A; N] => |v: [A; N]| v.into_iter().collect();
}

#[cfg(feature = "std")]
from_elements! {
    [SS] std::collections::HashSet<A, SS> =>
        |v: std::collections::HashSet<A, SS>| v.into_iter().collect();
    [SS] &std::collections::HashSet<A, SS> =>
        |v: &std::collections::HashSet<A, SS>| v.iter().cloned().collect();
}

impl<'a, A, OA, SA, SB, P> From<&GenericHashSet<&'a A, SA, P>> for GenericHashSet<OA, SB, P>
where
    A: Hash + Eq + ToOwned<Owned = OA> + ?Sized,
    OA: Hash + Eq + Clone + Borrow<A>,
    SB: BuildHasher + Default,
    P: SharedPointerKind,
{
    /// An owning copy of a set of references.
    fn from(set: &GenericHashSet<&'a A, SA, P>) -> Self {
        set.iter().map(|a| (*a).to_owned()).collect()
    }
}
