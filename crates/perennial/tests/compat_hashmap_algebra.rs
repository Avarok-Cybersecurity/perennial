//! docs/compat/hashmap.md: set-like combination rows (docs/spec/set-algebra.md).
#![allow(deprecated)]
#[path = "compat_hashmap_support.rs"]
mod support;

use std::rc::Rc;
use support::*;

fn hundred_other() -> HashMap<i32, &'static str> {
    (0..100).map(|i| (i, "other")).collect()
}

#[test]
fn union() {
    // 01:union: self wins regardless of size (im-rc: the larger map wins).
    let small = map(&[(3, "self")]);
    assert_eq!(small.clone().union(hundred_other())[&3], "self");
    let big: HashMap<i32, &str> = (0..100).map(|i| (i, "self")).collect();
    let u = big.union(map(&[(3, "other"), (200, "other")]));
    assert_eq!((u[&3], u[&200], u.len()), ("self", "other", 101));
    let a = map(&[(1, "self"), (2, "self")]);
    let u = a.union(map(&[(1, "other"), (3, "other"), (4, "other")]));
    assert_eq!(
        sorted(&u),
        vec![(1, "self"), (2, "self"), (3, "other"), (4, "other")]
    );
}

#[test]
fn union_keeps_self_hasher_and_handles_foreign_hashers() {
    let a: HashMap<i32, i32> = (0..10).map(|i| (i, i)).collect();
    let b: HashMap<i32, i32> = (5..15).map(|i| (i, -i)).collect();
    let ha = a.hasher().clone();
    let u = a.union(b);
    assert!(Rc::ptr_eq(u.hasher(), &ha));
    assert_eq!(u.len(), 15);
    assert!((0..10).all(|i| u[&i] == i) && (10..15).all(|i| u[&i] == -i));
    let small: HashMap<i32, i32> = map(&[(1, 1)]);
    let big: HashMap<i32, i32> = small.new_from();
    let big = (0..50).fold(big, |m, i| m.update(i, -1));
    let u = small.union(big);
    assert_eq!((u[&1], u.len()), (1, 50));
}

#[test]
fn union_with() {
    let small = map(&[(3, "self")]);
    let mut seen = vec![];
    let u = small.union_with(hundred_other(), |a, b| {
        seen.push((a, b));
        a
    });
    assert_eq!(seen, vec![("self", "other")]);
    assert_eq!(u.len(), 100);
}

#[test]
fn union_with_key() {
    let u = map(&[(1, 1), (2, 2)])
        .union_with_key(map(&[(2, 3), (3, 4)]), |k, a, b| k * 100 + a * 10 + b);
    assert_eq!(sorted(&u), vec![(1, 1), (2, 223), (3, 4)]);
}

#[test]
fn unions() {
    let u = HashMap::unions(vec![
        map(&[(1, "a")]),
        map(&[(1, "b"), (2, "b")]),
        map(&[(1, "c")]),
    ]);
    assert_eq!(sorted(&u), vec![(1, "a"), (2, "b")]);
    assert!(HashMap::<i32, i32>::unions(Vec::new()).is_empty());
}

#[test]
fn unions_with() {
    let maps = vec![
        map(&[(1, "a".to_string())]),
        map(&[(1, "b".into())]),
        map(&[(1, "c".into())]),
    ];
    let u = HashMap::unions_with(maps, |a, b| format!("({a}+{b})"));
    assert_eq!(u[&1], "((a+b)+c)");
}

#[test]
fn unions_with_key() {
    let maps = vec![map(&[(1, 1)]), map(&[(1, 2)]), map(&[(1, 3)])];
    let u = HashMap::unions_with_key(maps, |k, a, b| k + a * 10 + b);
    assert_eq!(u[&1], 1 + (1 + 10 + 2) * 10 + 3);
}

fn pair() -> (HashMap<i32, i32>, HashMap<i32, i32>) {
    (map(&[(1, 1), (3, 4)]), map(&[(2, 2), (3, 5)]))
}

#[test]
fn difference() {
    let (a, b) = pair();
    assert_eq!(sorted(&a.difference(b)), vec![(1, 1), (2, 2)]);
}

#[test]
fn symmetric_difference() {
    let (a, b) = pair();
    assert_eq!(sorted(&a.symmetric_difference(b)), vec![(1, 1), (2, 2)]);
}

#[test]
fn difference_with() {
    let (a, b) = pair();
    let d = a.difference_with(b, |x, y| Some(x * 10 + y));
    assert_eq!(sorted(&d), vec![(1, 1), (2, 2), (3, 45)]);
}

#[test]
fn symmetric_difference_with() {
    let (a, b) = pair();
    let d = a
        .clone()
        .symmetric_difference_with(b.clone(), |x, y| Some(x * 10 + y));
    assert_eq!(sorted(&d), vec![(1, 1), (2, 2), (3, 45)]);
    assert_eq!(
        sorted(&a.symmetric_difference_with(b, |_, _| None)),
        vec![(1, 1), (2, 2)]
    );
}

#[test]
fn difference_with_key() {
    let (a, b) = pair();
    let d = a.difference_with_key(b, |k, x, y| Some(k * 100 + x * 10 + y));
    assert_eq!(sorted(&d), vec![(1, 1), (2, 2), (3, 345)]);
}

#[test]
fn symmetric_difference_with_key() {
    let (a, b) = pair();
    let d = a.symmetric_difference_with_key(b, |k, x, y| Some(k * 100 + x * 10 + y));
    assert_eq!(sorted(&d), vec![(1, 1), (2, 2), (3, 345)]);
}

#[test]
fn relative_complement() {
    let (a, b) = pair();
    assert_eq!(sorted(&a.relative_complement(b)), vec![(1, 1)]);
    let (a, _) = pair();
    let foreign: HashMap<i32, i32> = map(&[(3, 0)]);
    assert_eq!(sorted(&a.relative_complement(foreign)), vec![(1, 1)]);
}

#[test]
fn intersection() {
    let (a, b) = pair();
    assert_eq!(sorted(&a.intersection(b)), vec![(3, 4)]);
    let big: HashMap<i32, i32> = (0..3).map(|i| (i, -1)).collect();
    assert_eq!(
        sorted(&map(&[(1, 7), (5, 5)]).intersection(big)),
        vec![(1, 7)]
    );
}

#[test]
fn intersection_with() {
    let a = map(&[(1, 1), (2, 2)]);
    let b: HashMap<i32, &str> = a.new_from();
    let b = b.update(2, "two").update(3, "three");
    let r: HashMap<i32, String> = a.intersection_with(b, |v, s| format!("{v}{s}"));
    assert_eq!(sorted(&r), vec![(2, "2two".to_string())]);
}

#[test]
fn intersection_with_key() {
    let r = map(&[(1, 1), (2, 2)])
        .intersection_with_key(map(&[(2, 3), (3, 4)]), |k, a, b| k * 100 + a * 10 + b);
    assert_eq!(sorted(&r), vec![(2, 223)]);
}
