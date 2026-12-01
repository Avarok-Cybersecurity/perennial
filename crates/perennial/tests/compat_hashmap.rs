//! docs/compat/hashmap.md: type, constructors, hasher and query rows.
// The `&map(..)` arguments deliberately exercise `RM: Borrow<..>` with a reference.
#![allow(clippy::needless_borrows_for_generic_args)]
#[path = "compat_hashmap_support.rs"]
mod support;

use std::hash::BuildHasher;
use std::rc::Rc;
use support::*;

#[test]
fn hash_map_type() {
    let m: HashMap<i32, &str> = HashMap::new();
    let n: HashMap<i32, &str, Fixed> = HashMap::with_hasher(Fixed);
    let a: ArcHashMap<i32, &str> = ArcHashMap::new();
    assert!(m.is_empty() && n.is_empty() && a.is_empty());
}

#[test]
fn new() {
    let a: HashMap<u64, ()> = HashMap::new();
    let b: HashMap<u64, ()> = HashMap::new();
    assert!(a.is_empty());
    assert_ne!(a.hasher().hash_one(7u64), b.hasher().hash_one(7u64));
}

#[test]
fn unit() {
    let m = HashMap::unit(1, "a");
    assert_eq!(sorted(&m), vec![(1, "a")]);
}

#[test]
fn with_hasher() {
    let m: HashMap<i32, i32, Fixed> = HashMap::with_hasher(Fixed);
    let shared = Rc::new(Fixed);
    let n: HashMap<i32, i32, Fixed> = HashMap::with_hasher(shared.clone());
    assert!(Rc::ptr_eq(n.hasher(), &shared));
    assert!(m.is_empty());
}

#[test]
fn hasher() {
    let m: HashMap<i32, i32> = HashMap::new();
    let c = m.clone();
    let h: &Rc<RandomState> = m.hasher();
    assert!(Rc::ptr_eq(h, c.hasher()));
}

#[test]
fn new_from() {
    let m: HashMap<i32, i32> = map(&[(1, 1)]);
    let n: HashMap<String, u8> = m.new_from();
    assert!(n.is_empty());
    assert!(Rc::ptr_eq(m.hasher(), n.hasher()));
}

#[test]
fn is_empty() {
    assert!(HashMap::<i32, i32>::new().is_empty());
    assert!(!map(&[(1, 1)]).is_empty());
}

#[test]
fn len() {
    assert_eq!(map(&[(1, 1), (2, 2), (1, 3)]).len(), 2);
}

#[test]
fn ptr_eq() {
    let a: HashMap<i32, i32> = HashMap::new();
    let b: HashMap<i32, i32> = HashMap::new();
    assert!(a.ptr_eq(&b), "01:ptr_eq-empty: empty maps are ptr_eq");
    let m = map(&[(1, 1)]);
    let mut c = m.clone();
    assert!(m.ptr_eq(&c));
    c.insert(2, 2);
    assert!(!m.ptr_eq(&c));
    assert!(!m.ptr_eq(&map(&[(1, 1)])));
}

#[test]
fn keys() {
    let m = map(&[(1, 10), (2, 20), (3, 30)]);
    let ks: Vec<_> = m.keys().copied().collect();
    let it: Vec<_> = m.iter().map(|(k, _)| *k).collect();
    assert_eq!(ks, it);
    assert_eq!(m.keys().len(), 3);
}

#[test]
fn values() {
    let m = map(&[(1, 10), (2, 20), (3, 30)]);
    let vs: Vec<_> = m.values().copied().collect();
    let it: Vec<_> = m.iter().map(|(_, v)| *v).collect();
    assert_eq!(vs, it);
}

#[test]
fn clear() {
    let mut m = map(&[(1, 1), (2, 2)]);
    let keep = m.clone();
    m.clear();
    assert!(m.is_empty() && m.iter().next().is_none());
    assert_eq!(keep.len(), 2);
}

#[test]
fn get() {
    let m = map(&[(String::from("a"), 1)]);
    assert_eq!(m.get("a"), Some(&1));
    assert_eq!(m.get("b"), None);
}

#[test]
fn get_key_value() {
    let m: HashMap<T, i32> = map(&[(T(1, "stored"), 5)]);
    let (k, v) = m.get_key_value(&T(1, "probe")).unwrap();
    assert_eq!((k.1, *v), ("stored", 5));
    assert!(m.get_key_value(&T(2, "x")).is_none());
}

#[test]
fn contains_key() {
    let m = map(&[(1, 1)]);
    assert!(m.contains_key(&1));
    assert!(!m.contains_key(&2));
}

#[test]
fn is_submap_by() {
    let a = map(&[(1, 1)]);
    let b = map(&[(1, "x")]);
    assert!(a.is_submap_by(&b, |a, b| *a == 1 && *b == "x"));
    assert!(!a.is_submap_by(b, |_, b| *b == "y"));
}

#[test]
fn is_proper_submap_by() {
    let a = map(&[(1, 1)]);
    assert!(!a.is_proper_submap_by(&map(&[(1, 1)]), |x, y| x == y));
    assert!(a.is_proper_submap_by(map(&[(1, 1), (2, 2)]), |x, y| x == y));
}

#[test]
fn is_submap() {
    let a = map(&[(1, 1)]);
    assert!(a.is_submap(map(&[(1, 1), (2, 2)])));
    assert!(!a.is_submap(&map(&[(1, 2)])));
    assert!(!map(&[(1, 1), (2, 2)]).is_submap(&a));
}

#[test]
fn is_proper_submap() {
    let a = map(&[(1, 1)]);
    assert!(!a.is_proper_submap(&map(&[(1, 1)])));
    assert!(a.is_proper_submap(map(&[(1, 1), (2, 2)])));
}

#[test]
fn equal_hashes_iterate_in_insertion_order() {
    let mut up: HashMap<i32, (), Constant> = HashMap::with_hasher(Constant);
    let mut down: HashMap<i32, (), Constant> = HashMap::with_hasher(Constant);
    for i in 0..50 {
        up.insert(i, ());
        down.insert(49 - i, ());
    }
    assert_eq!(
        up.keys().copied().collect::<Vec<_>>(),
        (0..50).collect::<Vec<_>>()
    );
    assert_eq!(
        down.keys().copied().collect::<Vec<_>>(),
        (0..50).rev().collect::<Vec<_>>()
    );
    for i in 0..50 {
        assert_eq!(up.remove(&i), Some(()));
    }
    assert!(up.is_empty());
}

#[test]
fn order_depends_on_hashes_not_history() {
    let a: HashMap<u32, u32> = HashMap::new();
    let mut b = a.new_from::<u32, u32>();
    let mut c = a.new_from::<u32, u32>();
    for i in 0..2000 {
        b.insert(i, i);
        c.insert(1999 - i, i);
    }
    for i in (0..2000).step_by(3) {
        b.remove(&i);
        c.remove(&i);
    }
    let mut fresh = a.new_from::<u32, u32>();
    for i in (0..2000).filter(|i| i % 3 != 0) {
        fresh.insert(i, i);
    }
    let kb: Vec<_> = b.keys().collect();
    assert_eq!(kb, c.keys().collect::<Vec<_>>());
    assert_eq!(kb, fresh.keys().collect::<Vec<_>>());
    assert_eq!(kb, b.clone().keys().collect::<Vec<_>>());
}
