//! COMPAT rows of docs/compat/ordmap-types.md: `From` conversions.

#[macro_use]
mod compat_ordmap_support;
use compat_ordmap_support::*;

use std::collections::{BTreeMap, HashMap};

#[test]
fn impl_from_vec() {
    let m: OrdMap<i64, String> = OrdMap::from(vec![(2i32, "b"), (1, "a")]);
    assert_eq!(m.len(), 2);
}

#[test]
fn impl_from_vec_ref() {
    let v = vec![(2, "b".to_string()), (1, "a".to_string())];
    let m: OrdMap<i32, String> = OrdMap::from(&v);
    assert_eq!(m[&1], "a");
}

#[test]
fn impl_from_slice() {
    let v = [("k".to_string(), 1)];
    let m: OrdMap<String, i32> = OrdMap::from(&v[..]);
    assert_eq!(m["k"], 1);
}

#[test]
fn impl_from_btree_map() {
    let b: BTreeMap<i32, i32> = (0..100).map(|k| (k, k)).collect();
    assert!(OrdMap::from(b.clone()).iter().eq(b.iter()));
}

#[test]
fn impl_from_btree_map_ref() {
    let b: BTreeMap<i32, i32> = (0..100).map(|k| (k, k)).collect();
    let m: OrdMap<i32, i32> = OrdMap::from(&b);
    assert!(m.iter().eq(b.iter()));
}

#[test]
fn impl_from_std_hash_map() {
    let h: HashMap<i32, i32> = (0..100).map(|k| (k, -k)).collect();
    let m: OrdMap<i32, i32> = OrdMap::from(h);
    assert!(m.keys().copied().eq(0..100));
}

#[test]
fn impl_from_std_hash_map_ref() {
    let h: HashMap<i32, i32> = (0..100).map(|k| (k, -k)).collect();
    let m: OrdMap<i32, i32> = OrdMap::from(&h);
    assert_eq!(m[&5], -5);
}

#[test]
fn impl_from_map_of_refs() {
    let (k, v) = ("key".to_string(), "value".to_string());
    let refs: OrdMap<&String, &String> = ordmap! {&k => &v};
    let owned: OrdMap<String, String> = OrdMap::from(&refs);
    assert_eq!(owned["key"], "value");
}
