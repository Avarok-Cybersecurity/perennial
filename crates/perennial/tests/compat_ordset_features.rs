//! Feature-gated COMPAT rows of docs/compat/ordset.md: serde, arbitrary, quickcheck, pool.
#![allow(unused_imports)]

mod compat_feature_support;
use compat_feature_support::*;
use perennial::{ordset, OrdSet};

#[cfg(feature = "serde")]
#[test]
fn impl_serialize() {
    use serde_oracle::json;
    let s: OrdSet<i32> = (0..50).rev().collect();
    let theirs: im::OrdSet<i32> = (0..50).rev().collect();
    assert_eq!(json(&s), json(&theirs));
}

#[cfg(feature = "serde")]
#[test]
fn impl_deserialize() {
    use serde_oracle::{error, parse};
    let s: OrdSet<i32> = parse("[3, 1, 3, 2]");
    assert_eq!(s, ordset![1, 2, 3]);
    let e = error::<OrdSet<i32>>("{}");
    assert_eq!(e, error::<im::OrdSet<i32>>("{}"));
}

#[cfg(feature = "arbitrary")]
#[test]
fn impl_arbitrary() {
    use arbitrary_draw::draw;
    let s: OrdSet<u8> = draw();
    assert!(!s.is_empty());
    assert_eq!(s, draw::<Vec<u8>>().into_iter().collect::<OrdSet<_>>());
}

#[cfg(feature = "quickcheck")]
#[test]
fn impl_quickcheck_arbitrary() {
    let (values, shrinks) = quickcheck_draw::draws::<OrdSet<u8>>(20);
    assert!(values.iter().any(|s| !s.is_empty()));
    let largest = values.iter().map(OrdSet::len).max().unwrap_or(0);
    assert!(shrinks.iter().all(|s| s.len() <= largest));
}

#[cfg(feature = "pool")]
#[test]
fn with_pool() {
    let pool = perennial::ordset::OrdSetPool::<i32>::new(4);
    let mut s = OrdSet::with_pool(&pool);
    s.insert(1);
    assert_eq!((s.len(), s.pool().pool_size()), (1, 4));
}

#[cfg(feature = "pool")]
#[test]
fn pool() {
    assert_eq!(ordset![1].pool().pool_size(), 0, "no pool given");
}
