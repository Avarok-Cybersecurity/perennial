//! docs/compat/hashmap-types.md: entry API and iterator-type rows.
#[path = "compat_hashmap_support.rs"]
mod support;

use perennial::generic::hashmap::{
    ConsumingIter, Entry, Iter, IterMut, Keys, OccupiedEntry, VacantEntry, Values,
};
use std::iter::FusedIterator;
use support::*;

fn exact_fused<I: ExactSizeIterator + FusedIterator>(_: &I) {}

#[test]
fn entry_type() {
    let mut m = map(&[(1, 1)]);
    let e: Entry<'_, i32, i32, RandomState, RcK> = m.entry(1);
    assert!(matches!(e, Entry::Occupied(_)));
    assert!(matches!(m.entry(2), Entry::Vacant(_)));
}

#[test]
fn entry_or_insert() {
    let mut m = map(&[(1, 1)]);
    *m.entry(1).or_insert(0) += 1;
    *m.entry(2).or_insert(5) += 1;
    assert_eq!(sorted(&m), vec![(1, 2), (2, 6)]);
}

#[test]
fn entry_or_insert_with() {
    let mut m = map(&[(1, 1)]);
    *m.entry(1).or_insert_with(|| unreachable!()) += 1;
    assert_eq!(*m.entry(3).or_insert_with(|| 9), 9);
    assert_eq!(sorted(&m), vec![(1, 2), (3, 9)]);
}

#[test]
fn entry_or_default() {
    let mut m: HashMap<i32, i32> = HashMap::new();
    *m.entry(1).or_default() += 4;
    assert_eq!(m[&1], 4);
}

#[test]
fn entry_key() {
    let mut m: HashMap<T, i32> = map(&[(T(1, "stored"), 1)]);
    assert_eq!(m.entry(T(1, "given")).key().1, "stored");
    assert_eq!(m.entry(T(9, "given")).key().1, "given");
    assert_eq!(m.len(), 1);
}

#[test]
fn entry_and_modify() {
    let mut m = map(&[(1, 1)]);
    *m.entry(1).and_modify(|v| *v *= 10).or_insert(0) += 1;
    *m.entry(2).and_modify(|_| unreachable!()).or_insert(7) += 0;
    assert_eq!(sorted(&m), vec![(1, 11), (2, 7)]);
}

fn occupied<'a>(m: &'a mut HashMap<T, i32>) -> OccupiedEntry<'a, T, i32, RandomState, RcK> {
    match m.entry(T(1, "given")) {
        Entry::Occupied(e) => e,
        Entry::Vacant(_) => panic!("expected occupied"),
    }
}

fn stored() -> HashMap<T, i32> {
    map(&[(T(1, "stored"), 10), (T(2, "other"), 20)])
}

#[test]
fn occupied_entry_type() {
    let mut m = stored();
    let _: OccupiedEntry<'_, T, i32, RandomState, RcK> = occupied(&mut m);
}

#[test]
fn occupied_entry_key() {
    let mut m = stored();
    assert_eq!(occupied(&mut m).key().1, "stored");
}

#[test]
fn occupied_entry_get() {
    let mut m = stored();
    assert_eq!(*occupied(&mut m).get(), 10);
}

#[test]
fn occupied_entry_get_mut() {
    let mut m = stored();
    let shared = m.clone();
    *occupied(&mut m).get_mut() += 1;
    assert_eq!((m[&T(1, "")], shared[&T(1, "")]), (11, 10));
}

#[test]
fn occupied_entry_into_mut() {
    let mut m = stored();
    *occupied(&mut m).into_mut() = 0;
    assert_eq!(m[&T(1, "")], 0);
}

#[test]
fn occupied_entry_insert() {
    let mut m = stored();
    assert_eq!(occupied(&mut m).insert(99), 10);
    let (k, v) = m.get_key_value(&T(1, "")).unwrap();
    assert_eq!((k.1, *v), ("stored", 99));
}

#[test]
fn occupied_entry_remove() {
    let mut m = stored();
    assert_eq!(occupied(&mut m).remove(), 10);
    assert_eq!(m.len(), 1);
}

#[test]
fn occupied_entry_remove_entry() {
    let mut m = stored();
    let (k, v) = occupied(&mut m).remove_entry();
    assert_eq!((k.1, v, m.len()), ("stored", 10, 1));
}

fn vacant(m: &mut HashMap<T, i32>) -> VacantEntry<'_, T, i32, RandomState, RcK> {
    match m.entry(T(5, "given")) {
        Entry::Vacant(e) => e,
        Entry::Occupied(_) => panic!("expected vacant"),
    }
}

#[test]
fn vacant_entry_type() {
    let mut m = stored();
    let _: VacantEntry<'_, T, i32, RandomState, RcK> = vacant(&mut m);
}

#[test]
fn vacant_entry_key() {
    let mut m = stored();
    assert_eq!(vacant(&mut m).key().1, "given");
}

#[test]
fn vacant_entry_into_key() {
    let mut m = stored();
    assert_eq!(vacant(&mut m).into_key().1, "given");
    assert_eq!(m.len(), 2);
}

#[test]
fn vacant_entry_insert() {
    let mut m = stored();
    *vacant(&mut m).insert(50) += 1;
    assert_eq!((m[&T(5, "")], m.len()), (51, 3));
}

fn ten() -> HashMap<i32, i32> {
    (0..10).map(|i| (i, i * 10)).collect()
}

#[test]
fn iter_type() {
    let m = ten();
    let mut it: Iter<'_, i32, i32, RcK> = m.iter();
    exact_fused(&it);
    it.next();
    assert_eq!(it.size_hint(), (9, Some(9)));
    assert_eq!(it.len(), 9);
}

#[test]
fn iter_impl_clone() {
    let m = ten();
    let mut it = m.iter();
    it.next();
    let rest: Vec<_> = it.clone().collect();
    assert_eq!(rest, it.collect::<Vec<_>>());
}

#[test]
fn iter_mut_type() {
    let mut m = ten();
    let it: IterMut<'_, i32, i32, RcK> = m.iter_mut();
    exact_fused(&it);
    assert_eq!(it.len(), 10);
}

#[test]
fn keys_type() {
    let m = ten();
    let it: Keys<'_, i32, i32, RcK> = m.keys();
    exact_fused(&it);
    assert_eq!(it.len(), 10);
}

#[test]
fn values_type() {
    let m = ten();
    let it: Values<'_, i32, i32, RcK> = m.values();
    exact_fused(&it);
    assert_eq!(it.len(), 10);
}

#[test]
fn consuming_iter_type() {
    let m = ten();
    let order: Vec<_> = m.iter().map(|(k, v)| (*k, *v)).collect();
    let mut it: ConsumingIter<(i32, i32), RcK> = m.clone().into_iter();
    exact_fused(&it);
    it.next();
    assert_eq!(it.size_hint(), (9, Some(9)));
    assert_eq!(m.into_iter().collect::<Vec<_>>(), order);
}

#[test]
fn consuming_iter_impl_clone() {
    let mut it = ten().into_iter();
    it.next();
    let copy = it.clone();
    assert_eq!(copy.collect::<Vec<_>>(), it.collect::<Vec<_>>());
}
