//! Shared fixtures for the OrdMap compatibility tests.
#![allow(dead_code, unused_imports, unused_macros)]

use std::cmp::Ordering;

pub use perennial::generic::ordmap::{
    ConsumingIter, DiffItem, DiffIter, Entry, GenericOrdMap, Iter, Keys, OccupiedEntry, RangedIter,
    VacantEntry, Values,
};
pub use perennial::shared_ptr::{ArcK, RcK};

/// The im-shaped alias these tests exercise.
pub type OrdMap<K, V> = GenericOrdMap<K, V, ArcK>;

/// Builds an `OrdMap` from `key => value` pairs (later duplicates win).
macro_rules! ordmap {
    ($($k:expr => $v:expr),* $(,)?) => {{
        #[allow(unused_mut)]
        let mut m = OrdMap::new();
        $(m.insert($k, $v);)*
        m
    }};
}

/// The spec's example map `{10: "a", 20: "b", 30: "c"}`.
pub fn om() -> OrdMap<i32, &'static str> {
    ordmap! {10 => "a", 20 => "b", 30 => "c"}
}

/// The entries of `m` as owned pairs, ascending.
pub fn pairs<K: Clone, V: Clone>(m: &OrdMap<K, V>) -> Vec<(K, V)> {
    m.iter().map(|(k, v)| (k.clone(), v.clone())).collect()
}

/// A key compared by its number only, so equal keys can be told apart.
#[derive(Debug, Clone, Copy)]
pub struct T(pub i32, pub &'static str);

impl PartialEq for T {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}
impl Eq for T {}
impl PartialOrd for T {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for T {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.cmp(&other.0)
    }
}
