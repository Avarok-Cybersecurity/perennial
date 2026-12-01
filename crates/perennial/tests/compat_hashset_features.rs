//! Feature-gated COMPAT rows of docs/compat/hashset.md: serde, arbitrary, quickcheck.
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
