//! Shared fixtures for the OrdSet compatibility tests.
#![allow(dead_code, unused_imports, unused_macros)]

use std::cmp::Ordering;

pub use perennial::generic::ordset::{
    ConsumingIter, DiffItem, DiffIter, GenericOrdSet, Iter, RangedIter,
};
pub use perennial::shared_ptr::{ArcK, RcK};

/// The im-shaped alias these tests exercise.
pub type OrdSet<A> = GenericOrdSet<A, ArcK>;

/// Builds an `OrdSet` from elements (a later equal element replaces an earlier one).
macro_rules! ordset {
    ($($x:expr),* $(,)?) => {{
        #[allow(unused_mut)]
        let mut s = OrdSet::new();
        $(s.insert($x);)*
        s
    }};
}

/// The spec's example set `{10, 20, 30}`.
pub fn s() -> OrdSet<i32> {
    ordset![10, 20, 30]
}

/// The elements of `s`, ascending.
pub fn elems<A: Clone>(s: &OrdSet<A>) -> Vec<A> {
    s.iter().cloned().collect()
}

/// An element ordered by its number only; `PartialEq` compares both fields,
/// so Ord-equal elements can differ under `==` (the `U` of the spec).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct U(pub i32, pub &'static str);

impl PartialOrd for U {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for U {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.cmp(&other.0)
    }
}

/// The tags of a set of `U`, ascending, to see which object survived.
pub fn tags(s: &OrdSet<U>) -> Vec<(i32, &'static str)> {
    s.iter().map(|u| (u.0, u.1)).collect()
}
