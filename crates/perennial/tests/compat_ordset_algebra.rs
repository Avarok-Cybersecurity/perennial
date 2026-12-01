//! COMPAT rows of docs/compat/ordset.md: set algebra and splitting.

#[macro_use]
mod compat_ordset_support;
use compat_ordset_support::*;

#[test]
fn union() {
    let big: OrdSet<U> = (0..100).map(|i| U(i, "big")).collect();
    assert_eq!(
        ordset![U(3, "self")]
            .union(big.clone())
            .get(&U(3, ""))
            .unwrap()
            .1,
        "self"
    );
    assert_eq!(
        big.union(ordset![U(3, "self")]).get(&U(3, "")).unwrap().1,
        "self"
    );
    let eq = ordset![U(1, "self"), U(2, "self")].union(ordset![U(1, "other"), U(3, "other")]);
    assert_eq!(tags(&eq), vec![(1, "other"), (2, "self"), (3, "other")]);
}

#[test]
fn unions() {
    let u = OrdSet::unions(vec![
        ordset![U(1, "a")],
        ordset![U(1, "b"), U(2, "b")],
        ordset![U(1, "c")],
    ]);
    assert_eq!(tags(&u), vec![(1, "c"), (2, "b")]);
}

#[test]
#[allow(deprecated)]
fn difference() {
    assert_eq!(
        elems(&ordset![1, 2, 3].difference(ordset![3, 4])),
        vec![1, 2, 4]
    );
}

#[test]
fn symmetric_difference() {
    assert_eq!(
        elems(&ordset![1, 2, 3].symmetric_difference(ordset![3, 4])),
        vec![1, 2, 4]
    );
}

#[test]
fn relative_complement() {
    assert_eq!(
        elems(&ordset![1, 2, 3].relative_complement(ordset![3, 4])),
        vec![1, 2]
    );
}

#[test]
fn intersection() {
    assert_eq!(
        elems(&ordset![1, 2, 3].intersection(ordset![3, 4])),
        vec![3]
    );
    let i = ordset![U(1, "self"), U(2, "self")].intersection(ordset![U(1, "other"), U(3, "other")]);
    assert_eq!(tags(&i), vec![(1, "other")]);
}

#[test]
fn split() {
    let (l, r) = s().split(&20);
    assert_eq!((elems(&l), elems(&r)), (vec![10], vec![30]));
}

#[test]
fn split_member() {
    let (l, found, r) = s().split_member(&20);
    assert_eq!((elems(&l), found, elems(&r)), (vec![10], true, vec![30]));
    let (l, found, r) = s().split_member(&25);
    assert_eq!(
        (elems(&l), found, elems(&r)),
        (vec![10, 20], false, vec![30])
    );
}

#[test]
fn take() {
    assert_eq!((elems(&s().take(1)), s().take(10).len()), (vec![10], 3));
}

#[test]
fn skip() {
    assert_eq!((elems(&s().skip(1)), s().skip(10).len()), (vec![20, 30], 0));
}
