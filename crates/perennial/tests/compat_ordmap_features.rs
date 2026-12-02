//! Feature-gated COMPAT rows of docs/compat/ordmap.md and ordmap-types.md:
//! serde, arbitrary, quickcheck, pool.
#![allow(unused_imports)]

mod compat_feature_support;
use compat_feature_support::*;
use perennial::{ordmap, OrdMap};

#[cfg(feature = "serde")]
#[test]
fn impl_serialize() {
    use serde_oracle::json;
    let m: OrdMap<i32, String> = (0..50).map(|i| (50 - i, i.to_string())).collect();
    let theirs: im::OrdMap<i32, String> = (0..50).map(|i| (50 - i, i.to_string())).collect();
    assert_eq!(json(&m), json(&theirs));
}

#[cfg(feature = "serde")]
#[test]
fn impl_deserialize() {
    use serde_oracle::{error, parse};
    let m: OrdMap<String, i32> = parse(r#"{"b": 2, "a": 1, "b": 3}"#);
    assert_eq!(m, ordmap! {"a".to_string() => 1, "b".to_string() => 3});
    let e = error::<OrdMap<i32, i32>>("[1]");
    assert_eq!(e, error::<im::OrdMap<i32, i32>>("[1]"));
    assert!(
        e.starts_with("invalid type: sequence, expected a sequence"),
        "{e}"
    );
}

#[cfg(feature = "arbitrary")]
#[test]
fn impl_arbitrary() {
    use arbitrary_draw::draw;
    let m: OrdMap<u8, u8> = draw();
    assert!(!m.is_empty());
    assert_eq!(
        m,
        draw::<Vec<(u8, u8)>>()
            .into_iter()
            .collect::<OrdMap<_, _>>()
    );
}

#[cfg(feature = "quickcheck")]
#[test]
fn impl_quickcheck_arbitrary() {
    let (values, shrinks) = quickcheck_draw::draws::<OrdMap<u8, u8>>(20);
    assert!(values.iter().any(|m| !m.is_empty()));
    let largest = values.iter().map(OrdMap::len).max().unwrap_or(0);
    assert!(shrinks.iter().all(|m| m.len() <= largest));
}

#[cfg(feature = "pool")]
#[test]
fn with_pool() {
    let pool = perennial::ordmap::OrdMapPool::<i32, i32>::new(4);
    let mut m = OrdMap::with_pool(&pool);
    m.insert(1, 1);
    assert_eq!((m.len(), m.pool().pool_size()), (1, 4));
    assert_eq!(m.clone().pool().pool_size(), 4);
}

#[cfg(feature = "pool")]
#[test]
fn pool() {
    assert_eq!(ordmap! {1 => 2}.pool().pool_size(), 0, "no pool given");
}
