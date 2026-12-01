//! COMPAT rows of docs/compat/ordmap.md: combinations (set algebra on maps).
//! Value priority follows 01:union: `self` always wins, whatever the sizes.

#[macro_use]
mod compat_ordmap_support;
use compat_ordmap_support::*;

fn m1() -> OrdMap<i32, i32> {
    ordmap! {1 => 1, 3 => 4}
}
fn m2() -> OrdMap<i32, i32> {
    ordmap! {2 => 2, 3 => 5}
}
fn hundred(tag: &'static str) -> OrdMap<i32, &'static str> {
    (0..100).map(|k| (k, tag)).collect()
}

#[test]
fn union() {
    // 01:union rows of set-algebra.md §2, in imbl's (self wins) column.
    assert_eq!(ordmap! {3 => "self"}.union(hundred("other"))[&3], "self");
    assert_eq!(hundred("other").union(ordmap! {3 => "self"})[&3], "other");
    let a = ordmap! {1 => "self", 2 => "self"};
    assert_eq!(
        a.clone().union(ordmap! {1 => "other", 3 => "other"})[&1],
        "self"
    );
    assert_eq!(
        a.union(ordmap! {1 => "other", 3 => "other", 4 => "other"})[&1],
        "self"
    );
    let a = ordmap! {1 => "self", 3 => "self", 4 => "self"};
    let u = a.union(ordmap! {1 => "other", 3 => "other"});
    assert_eq!((u[&1], u[&3], u.len()), ("self", "self", 3));
    let big: OrdMap<i32, i32> = (0..1000).map(|k| (k, k)).collect();
    let u = big.clone().union((500..1500).map(|k| (k, -k)).collect());
    assert!(u.iter().map(|(k, v)| (*k, *v)).eq((0..1000)
        .map(|k| (k, k))
        .chain((1000..1500).map(|k| (k, -k)))));
}

#[test]
fn union_with() {
    let mut seen = vec![];
    let u = ordmap! {3 => "self"}.union_with(hundred("other"), |a, b| {
        seen.push((a, b));
        a
    });
    assert_eq!((seen, u.len()), (vec![("self", "other")], 100));
}

#[test]
fn union_with_key() {
    let u = m1().union_with_key(m2(), |k, a, b| k * 100 + a * 10 + b);
    assert_eq!(pairs(&u), vec![(1, 1), (2, 2), (3, 345)]);
}

#[test]
fn unions() {
    let u = OrdMap::unions(vec![
        ordmap! {1 => "a"},
        ordmap! {1 => "b", 2 => "b"},
        ordmap! {1 => "c"},
    ]);
    assert_eq!(
        pairs(&u),
        vec![(1, "a"), (2, "b")],
        "01:union: leftmost wins"
    );
}

#[test]
fn unions_with() {
    let maps = vec![
        ordmap! {1 => "a".to_string()},
        ordmap! {1 => "b".to_string()},
        ordmap! {1 => "c".to_string()},
    ];
    let u = OrdMap::unions_with(maps, |a, b| format!("({a}+{b})"));
    assert_eq!(u[&1], "((a+b)+c)");
}

#[test]
fn unions_with_key() {
    let u = OrdMap::unions_with_key(vec![m1(), m2(), ordmap! {3 => 1}], |k, a, b| k + a + b);
    assert_eq!(pairs(&u), vec![(1, 1), (2, 2), (3, 4 + 5 + 3 + 1 + 3)]);
}

#[test]
#[allow(deprecated)]
fn difference() {
    assert_eq!(pairs(&m1().difference(m2())), vec![(1, 1), (2, 2)]);
}

#[test]
fn symmetric_difference() {
    assert_eq!(
        pairs(&m1().symmetric_difference(m2())),
        vec![(1, 1), (2, 2)]
    );
}

#[test]
#[allow(deprecated)]
fn difference_with() {
    assert_eq!(
        pairs(&m1().difference_with(m2(), |a, b| Some(a + b))),
        vec![(1, 1), (2, 2), (3, 9)]
    );
}

#[test]
fn symmetric_difference_with() {
    assert_eq!(
        pairs(&m1().symmetric_difference_with(m2(), |_, _| None)),
        vec![(1, 1), (2, 2)]
    );
}

#[test]
#[allow(deprecated)]
fn difference_with_key() {
    let d = m1().difference_with_key(m2(), |k, a, b| Some(k * 100 + a * 10 + b));
    assert_eq!(pairs(&d), vec![(1, 1), (2, 2), (3, 345)]);
}

#[test]
fn symmetric_difference_with_key() {
    let d = m1().symmetric_difference_with_key(m2(), |k, a, b| Some(k * 100 + a * 10 + b));
    assert_eq!(pairs(&d), vec![(1, 1), (2, 2), (3, 345)]);
}

#[test]
fn relative_complement() {
    assert_eq!(pairs(&m1().relative_complement(m2())), vec![(1, 1)]);
    let big: OrdMap<i32, i32> = (0..1000).map(|k| (k, k)).collect();
    let rc = big.relative_complement(ordmap! {5 => 0, 2000 => 0});
    assert_eq!((rc.len(), rc.contains_key(&5)), (999, false));
}

#[test]
fn intersection() {
    assert_eq!(pairs(&m1().intersection(m2())), vec![(3, 4)]);
    assert_eq!(
        pairs(&ordmap! {1 => "s"}.intersection(ordmap! {1 => "o", 2 => "o"})),
        vec![(1, "s")]
    );
}

#[test]
fn intersection_with() {
    let i: OrdMap<i32, (i32, i32)> = m1().intersection_with(m2(), |a, b| (a, b));
    assert_eq!(pairs(&i), vec![(3, (4, 5))]);
}

#[test]
fn intersection_with_key() {
    let i: OrdMap<i32, String> = m1().intersection_with_key(m2(), |k, a, b| format!("{k}{a}{b}"));
    assert_eq!(pairs(&i), vec![(3, "345".to_string())]);
}
