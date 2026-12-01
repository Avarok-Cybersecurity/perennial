//! COMPAT rows of docs/compat/hashset.md that convert from another collection.

use perennial::shared_ptr::RcK;
use perennial::{hashset, ordset, vector, GenericHashSet, GenericOrdSet, GenericVector, HashSet};
use std::collections::hash_map::RandomState;

#[test]
fn impl_from_vector() {
    let s: HashSet<i32> = HashSet::from(vector![3, 1, 3, 2]);
    assert_eq!(s, hashset![1, 2, 3]);
    let rc: GenericHashSet<i32, RandomState, RcK> =
        GenericVector::<i32, RcK>::from(vec![1, 1]).into();
    assert_eq!(rc.len(), 1);
}

#[test]
fn impl_from_vector_ref() {
    let v = vector![String::from("a"), String::from("b"), String::from("a")];
    let s: HashSet<String> = HashSet::from(&v);
    assert_eq!(s, hashset![String::from("a"), String::from("b")]);
    let w = vector![String::from("x"), String::from("y")];
    assert_eq!(
        HashSet::<String>::from(&w),
        hashset![String::from("x"), String::from("y")]
    );
    assert_eq!(v.len(), 3, "the vector is unchanged");
}

#[test]
fn impl_from_ord_set() {
    let s: HashSet<i32> = HashSet::from(ordset![1, 2, 3]);
    assert_eq!(s, hashset![1, 2, 3]);
    let rc: GenericHashSet<i32, RandomState, RcK> = GenericOrdSet::<i32, RcK>::unit(4).into();
    assert!(rc.contains(&4));
}

#[test]
fn impl_from_ord_set_ref() {
    let o = ordset![1, 2];
    let s: HashSet<i32> = HashSet::from(&o);
    assert_eq!((s, o.len()), (hashset![1, 2], 2));
}
