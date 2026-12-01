//! COMPAT rows of docs/compat/ordmap.md: type, basics, lookup and navigation.

#[macro_use]
mod compat_ordmap_support;
use compat_ordmap_support::*;

use std::ops::Bound::{Excluded, Included, Unbounded};

#[test]
fn ord_map_type() {
    let m: OrdMap<i32, i32> = OrdMap::new();
    let g: GenericOrdMap<i32, i32, RcK> = GenericOrdMap::new();
    assert_eq!((m.len(), g.len()), (0, 0));
}

#[test]
fn new() {
    let m: OrdMap<i32, i32> = OrdMap::new();
    assert!(m.is_empty());
    assert_eq!(m.iter().next(), None);
}

#[test]
fn unit() {
    let m = OrdMap::unit(1, "x");
    assert_eq!(pairs(&m), vec![(1, "x")]);
}

#[test]
fn is_empty() {
    assert!(ordmap! {}.update(1, 1).without(&1).is_empty());
    assert!(!om().is_empty());
}

#[test]
fn len() {
    assert_eq!(om().len(), 3);
    let big: OrdMap<u32, u32> = (0..10_000u32).map(|i| (i, i)).collect();
    assert_eq!(big.len(), 10_000);
}

#[test]
fn ptr_eq() {
    let a = om();
    let mut b = a.clone();
    assert!(a.ptr_eq(&b));
    b.insert(40, "d");
    assert!(!a.ptr_eq(&b));
    let (e1, e2): (OrdMap<i32, i32>, OrdMap<i32, i32>) = (OrdMap::new(), OrdMap::new());
    assert!(e1.ptr_eq(&e2), "01:ptr_eq-empty: two empty maps are ptr_eq");
}

#[test]
fn clear() {
    let mut m = om();
    let keep = m.clone();
    m.clear();
    assert!(m.is_empty());
    assert_eq!(keep.len(), 3);
}

#[test]
fn get_max() {
    assert_eq!(om().get_max(), Some(&(30, "c")));
    assert_eq!(OrdMap::<i32, i32>::new().get_max(), None);
}

#[test]
fn get_min() {
    assert_eq!(om().get_min(), Some(&(10, "a")));
    assert_eq!(OrdMap::<i32, i32>::new().get_min(), None);
}

#[test]
fn get() {
    assert_eq!(om().get(&20), Some(&"b"));
    assert_eq!(om().get(&25), None);
    let s: OrdMap<String, i32> = ordmap! {"k".to_string() => 1};
    assert_eq!(s.get("k"), Some(&1), "borrowed key form");
}

#[test]
fn get_key_value() {
    assert_eq!(om().get_key_value(&30), Some((&30, &"c")));
    assert_eq!(om().get_key_value(&31), None);
}

#[test]
fn contains_key() {
    assert!(om().contains_key(&10));
    assert!(!om().contains_key(&11));
}

#[test]
fn get_prev() {
    let m = om();
    let got: Vec<_> = [5, 10, 15, 30, 35].iter().map(|k| m.get_prev(k)).collect();
    assert_eq!(
        got,
        vec![
            None,
            Some((&10, &"a")),
            Some((&10, &"a")),
            Some((&30, &"c")),
            Some((&30, &"c"))
        ]
    );
}

#[test]
fn get_next() {
    let m = om();
    let got: Vec<_> = [5, 10, 15, 30, 35].iter().map(|k| m.get_next(k)).collect();
    assert_eq!(
        got,
        vec![
            Some((&10, &"a")),
            Some((&10, &"a")),
            Some((&20, &"b")),
            Some((&30, &"c")),
            None
        ]
    );
}

#[test]
fn iter() {
    let m = om();
    let it = m.iter();
    assert_eq!(it.len(), 3);
    assert_eq!(
        it.rev().collect::<Vec<_>>(),
        vec![(&30, &"c"), (&20, &"b"), (&10, &"a")]
    );
}

#[test]
fn range() {
    let m = om();
    assert_eq!(m.range(15..30).collect::<Vec<_>>(), vec![(&20, &"b")]);
    assert_eq!(
        m.range(..=20).rev().collect::<Vec<_>>(),
        vec![(&20, &"b"), (&10, &"a")]
    );
    #[allow(clippy::reversed_empty_ranges)]
    let inverted = m.range(30..10).count();
    assert_eq!(inverted, 0);
    assert_eq!(m.range(20..20).count(), 0);
    assert_eq!(m.range((Excluded(10), Excluded(10))).count(), 0);
    assert_eq!(m.range((Excluded(10), Unbounded)).count(), 2);
    assert_eq!(m.range((Included(10), Included(30))).count(), 3);
    // 01:range-len: exact length, not the whole map's (im reports 3 here).
    let r = m.range(15..30);
    assert_eq!((r.len(), r.size_hint()), (1, (1, Some(1))));
    let big: OrdMap<u32, u32> = (0..50_000u32).map(|i| (i * 2, i)).collect();
    let r = big.range(1001..=40_000);
    assert_eq!(r.len(), 19_500);
    assert!(r.map(|(k, _)| *k).eq((1002..=40_000).step_by(2)));
}

#[test]
fn keys() {
    let m = om();
    assert_eq!(m.keys().rev().collect::<Vec<_>>(), vec![&30, &20, &10]);
    assert_eq!(m.keys().len(), 3);
}

#[test]
fn values() {
    let m = om();
    assert_eq!(m.values().collect::<Vec<_>>(), vec![&"a", &"b", &"c"]);
}

#[test]
fn is_submap_by() {
    let a = ordmap! {1 => 1};
    let b: OrdMap<i32, i64> = ordmap! {1 => 10, 2 => 20};
    assert!(a.is_submap_by(&b, |x, y| i64::from(*x) * 10 == *y));
    assert!(!a.is_submap_by(b, |_, _| false));
}

#[test]
fn is_proper_submap_by() {
    let a = ordmap! {1 => 1};
    assert!(a.is_proper_submap_by(ordmap! {1 => 1, 2 => 2}, |x: &i32, y: &i32| x == y));
    assert!(!a.is_proper_submap_by(ordmap! {1 => 1}, |x: &i32, y: &i32| x == y));
}

#[test]
fn is_submap() {
    let a = ordmap! {1 => 1};
    assert!(a.is_submap(ordmap! {1 => 1, 2 => 2}));
    assert!(!a.is_submap(ordmap! {1 => 2, 2 => 2}));
    assert!(a.is_submap(&a));
}

#[test]
fn is_proper_submap() {
    let a = ordmap! {1 => 1};
    assert!(a.is_proper_submap(ordmap! {1 => 1, 2 => 2}));
    assert!(!a.is_proper_submap(&a));
}
