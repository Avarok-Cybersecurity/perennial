//! COMPAT rows of docs/compat/ordmap-types.md: the entry API.

#[macro_use]
mod compat_ordmap_support;
use compat_ordmap_support::*;

fn base() -> OrdMap<i32, i32> {
    ordmap! {1 => 1, 2 => 2}
}

fn occupied(m: &mut OrdMap<i32, i32>, k: i32) -> OccupiedEntry<'_, i32, i32, ArcK> {
    match m.entry(k) {
        Entry::Occupied(e) => e,
        Entry::Vacant(_) => panic!("expected an occupied entry"),
    }
}

fn vacant(m: &mut OrdMap<i32, i32>, k: i32) -> VacantEntry<'_, i32, i32, ArcK> {
    match m.entry(k) {
        Entry::Vacant(e) => e,
        Entry::Occupied(_) => panic!("expected a vacant entry"),
    }
}

#[test]
fn entry_type() {
    let mut m = base();
    assert!(matches!(m.entry(1), Entry::Occupied(_)));
    assert!(matches!(m.entry(9), Entry::Vacant(_)));
}

#[test]
fn entry_or_insert() {
    let mut m = base();
    *m.entry(9).or_insert(90) += 1;
    *m.entry(1).or_insert(0) += 10;
    assert_eq!(pairs(&m), vec![(1, 11), (2, 2), (9, 91)]);
}

#[test]
fn entry_or_insert_with() {
    let mut m = base();
    m.entry(1).or_insert_with(|| unreachable!());
    assert_eq!(*m.entry(5).or_insert_with(|| 50), 50);
}

#[test]
fn entry_or_default() {
    let mut m = base();
    assert_eq!(*m.entry(5).or_default(), 0);
    assert_eq!(*m.entry(2).or_default(), 2);
}

#[test]
fn entry_key() {
    let mut m = base();
    assert_eq!(*m.entry(7).key(), 7);
    assert_eq!(m.len(), 2, "key() does not insert");
}

#[test]
fn entry_and_modify() {
    let mut m = base();
    let _ = m.entry(2).and_modify(|v| *v *= 10);
    let _ = m.entry(3).and_modify(|_| unreachable!());
    assert_eq!(pairs(&m), vec![(1, 1), (2, 20)]);
}

#[test]
fn occupied_entry_type() {
    let mut m = base();
    let e: OccupiedEntry<'_, i32, i32, ArcK> = occupied(&mut m, 2);
    assert_eq!(*e.get(), 2);
}

#[test]
fn occupied_entry_key() {
    let mut m = base();
    assert_eq!(*occupied(&mut m, 1).key(), 1);
}

#[test]
fn occupied_entry_get() {
    let mut m = base();
    assert_eq!(*occupied(&mut m, 2).get(), 2);
}

#[test]
fn occupied_entry_get_mut() {
    let mut m = base();
    let keep = m.clone();
    *occupied(&mut m, 2).get_mut() = 7;
    assert_eq!((m[&2], keep[&2]), (7, 2));
}

#[test]
fn occupied_entry_into_mut() {
    let mut m = base();
    *occupied(&mut m, 1).into_mut() += 5;
    assert_eq!(m[&1], 6);
}

#[test]
fn occupied_entry_insert() {
    let mut m = base();
    let mut e = occupied(&mut m, 1);
    assert_eq!(e.insert(5), 1);
    assert_eq!((*e.get(), *e.key()), (5, 1));
    assert_eq!(e.remove_entry(), (1, 5));
    assert_eq!(pairs(&m), vec![(2, 2)]);
}

#[test]
fn occupied_entry_remove() {
    let mut m = base();
    assert_eq!(occupied(&mut m, 2).remove(), 2);
    assert_eq!(pairs(&m), vec![(1, 1)]);
}

#[test]
fn occupied_entry_remove_entry() {
    let mut m = base();
    assert_eq!(occupied(&mut m, 1).remove_entry(), (1, 1));
    assert_eq!(m.len(), 1);
}

#[test]
fn vacant_entry_type() {
    let mut m = base();
    let e: VacantEntry<'_, i32, i32, ArcK> = vacant(&mut m, 3);
    assert_eq!(*e.key(), 3);
}

#[test]
fn vacant_entry_key() {
    let mut m = base();
    assert_eq!(*vacant(&mut m, 0).key(), 0);
}

#[test]
fn vacant_entry_into_key() {
    let mut m = base();
    assert_eq!(vacant(&mut m, 4).into_key(), 4);
    assert_eq!(m.len(), 2);
}

#[test]
fn vacant_entry_insert() {
    let mut m: OrdMap<i32, i32> = (0..500).map(|k| (k * 2, k)).collect();
    let keep = m.clone();
    *vacant(&mut m, 301).insert(7) += 1;
    assert_eq!((m[&301], m.len(), keep.len()), (8, 501, 500));
}
