//! Feature-gated COMPAT rows of docs/compat/hashset.md: serde, arbitrary, quickcheck, pool.
#![allow(unused_imports)]

mod compat_feature_support;
use compat_feature_support::*;
use perennial::{hashset, HashSet};

#[cfg(feature = "serde")]
#[test]
fn impl_serialize() {
    use serde_oracle::{json, parse};
    let s: HashSet<i32> = (0..50).collect();
    let text = json(&s);
    let theirs: im::HashSet<i32> = parse(&text);
    assert_eq!(theirs, (0..50).collect());
    let items: Vec<String> = s.iter().map(i32::to_string).collect();
    assert_eq!(text, format!("[{}]", items.join(",")), "iteration order");
}

#[cfg(feature = "serde")]
#[test]
fn impl_deserialize() {
    use serde_oracle::{error, parse};
    let s: HashSet<i32> = parse("[1, 1, 2]");
    assert_eq!(s, hashset![1, 2]);
    assert_eq!(error::<HashSet<i32>>("{}"), error::<im::HashSet<i32>>("{}"));
}

#[cfg(feature = "arbitrary")]
#[test]
fn impl_arbitrary() {
    use arbitrary_draw::draw;
    let s: HashSet<u8> = draw();
    assert!(!s.is_empty());
    assert_eq!(s, draw::<Vec<u8>>().into_iter().collect::<HashSet<_>>());
}

#[cfg(feature = "quickcheck")]
#[test]
fn impl_quickcheck_arbitrary() {
    let (values, shrinks) = quickcheck_draw::draws::<HashSet<u8>>(20);
    assert!(values.iter().any(|s| !s.is_empty()));
    let largest = values.iter().map(HashSet::len).max().unwrap_or(0);
    assert!(shrinks.iter().all(|s| s.len() <= largest));
}

#[cfg(feature = "pool")]
#[test]
fn with_pool() {
    let pool = perennial::hashset::HashSetPool::<i32>::new(4);
    let mut s = HashSet::with_pool(&pool);
    s.insert(1);
    assert_eq!((s.len(), s.pool().pool_size()), (1, 4));
    assert_eq!(s.clone().pool().pool_size(), 4);
}

#[cfg(feature = "pool")]
#[test]
fn with_pool_hasher() {
    let pool = perennial::hashset::HashSetPool::<i32>::new(3);
    let first: HashSet<i32> = HashSet::new();
    let mut s: HashSet<i32> = HashSet::with_pool_hasher(&pool, first.hasher().clone());
    s.insert(1);
    assert_eq!((s.len(), s.pool().pool_size()), (1, 3));
    assert!(
        core::ptr::eq(&**s.hasher(), &**first.hasher()),
        "hasher shared"
    );
}

#[cfg(feature = "pool")]
#[test]
fn pool() {
    assert_eq!(hashset![1].pool().pool_size(), 0, "no pool given");
}
