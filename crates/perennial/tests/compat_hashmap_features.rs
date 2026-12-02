//! Feature-gated COMPAT rows of docs/compat/hashmap.md and hashmap-types.md:
//! serde, arbitrary, quickcheck, pool.
#![allow(unused_imports)]

mod compat_feature_support;
use compat_feature_support::*;
use perennial::{hashmap, HashMap};

#[cfg(feature = "serde")]
#[test]
fn impl_serialize() {
    use serde_oracle::{json, parse};
    let m: HashMap<String, i32> = (0..50).map(|i| (i.to_string(), i)).collect();
    let text = json(&m);
    let theirs: im::HashMap<String, i32> = parse(&text);
    assert_eq!(theirs.len(), 50);
    assert!(theirs.iter().all(|(k, v)| m.get(k) == Some(v)));
    let pairs: Vec<String> = m.iter().map(|(k, v)| format!("\"{k}\":{v}")).collect();
    assert_eq!(text, format!("{{{}}}", pairs.join(",")), "iteration order");
}

#[cfg(feature = "serde")]
#[test]
fn impl_deserialize() {
    use serde_oracle::{error, parse};
    let m: HashMap<String, i32> = parse(r#"{"a": 1, "a": 2}"#);
    assert_eq!(m, hashmap! {"a".to_string() => 2});
    assert_eq!(
        error::<HashMap<i32, i32>>("[1]"),
        error::<im::HashMap<i32, i32>>("[1]")
    );
}

#[cfg(feature = "arbitrary")]
#[test]
fn impl_arbitrary() {
    use arbitrary_draw::draw;
    let m: HashMap<u8, u8> = draw();
    assert!(!m.is_empty());
    assert_eq!(
        m,
        draw::<Vec<(u8, u8)>>()
            .into_iter()
            .collect::<HashMap<_, _>>()
    );
}

#[cfg(feature = "quickcheck")]
#[test]
fn impl_quickcheck_arbitrary() {
    let (values, shrinks) = quickcheck_draw::draws::<HashMap<u8, u8>>(20);
    assert!(values.iter().any(|m| !m.is_empty()));
    let largest = values.iter().map(HashMap::len).max().unwrap_or(0);
    assert!(shrinks.iter().all(|m| m.len() <= largest));
}

#[cfg(feature = "pool")]
#[test]
fn with_pool() {
    let pool = perennial::hashmap::HashMapPool::<i32, i32>::new(4);
    let mut m = HashMap::with_pool(&pool);
    m.insert(1, 1);
    assert_eq!((m.len(), m.pool().pool_size()), (1, 4));
    assert_eq!(m.clone().pool().pool_size(), 4);
}

#[cfg(feature = "pool")]
#[test]
fn with_pool_hasher() {
    let pool = perennial::hashmap::HashMapPool::<i32, i32>::new(3);
    let first: HashMap<i32, i32> = HashMap::new();
    let mut m: HashMap<i32, i32> = HashMap::with_pool_hasher(&pool, first.hasher().clone());
    m.insert(1, 1);
    assert_eq!((m.len(), m.pool().pool_size()), (1, 3));
    assert!(
        core::ptr::eq(&**m.hasher(), &**first.hasher()),
        "hasher shared"
    );
}

#[cfg(feature = "pool")]
#[test]
fn pool() {
    assert_eq!(hashmap! {1 => 2}.pool().pool_size(), 0, "no pool given");
}
