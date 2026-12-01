//! docs/compat/hashset.md: constructor, query, mutation and algebra rows.
#![allow(deprecated)]
// The `&set(..)` arguments deliberately exercise `RS: Borrow<Self>` with a reference.
#![allow(clippy::needless_borrows_for_generic_args)]
#[path = "compat_hashmap_support.rs"]
mod support;

use std::hash::BuildHasher;
use std::rc::Rc;
use support::*;

#[test]
fn hash_set_type() {
    let a: HashSet<i32> = HashSet::new();
    let b: HashSet<i32, Fixed> = HashSet::with_hasher(Fixed);
    let c: ArcHashSet<i32> = ArcHashSet::new();
    assert!(a.is_empty() && b.is_empty() && c.is_empty());
}

#[test]
fn new() {
    let (a, b): (HashSet<u8>, HashSet<u8>) = (HashSet::new(), HashSet::new());
    assert_ne!(a.hasher().hash_one(7u64), b.hasher().hash_one(7u64));
}

#[test]
fn unit() {
    assert_eq!(sorted_set(&HashSet::unit(4)), vec![4]);
}

#[test]
fn with_hasher() {
    let shared = Rc::new(Fixed);
    let s: HashSet<i32, Fixed> = HashSet::with_hasher(shared.clone());
    assert!(Rc::ptr_eq(s.hasher(), &shared));
}

#[test]
fn hasher() {
    let s = set(&[1]);
    let h: &Rc<RandomState> = s.hasher();
    assert!(Rc::ptr_eq(h, s.clone().hasher()));
}

#[test]
fn new_from() {
    let s = set(&[1]);
    let t: HashSet<String> = s.new_from();
    assert!(t.is_empty() && Rc::ptr_eq(s.hasher(), t.hasher()));
}

#[test]
fn is_empty() {
    assert!(HashSet::<i32>::new().is_empty() && !set(&[1]).is_empty());
}

#[test]
fn len() {
    assert_eq!(set(&[1, 2, 2, 3]).len(), 3);
}

#[test]
fn ptr_eq() {
    assert!(HashSet::<i32>::new().ptr_eq(&HashSet::new()));
    let s = set(&[1]);
    assert!(s.ptr_eq(&s.clone()) && !s.ptr_eq(&set(&[1])));
}

#[test]
fn clear() {
    let mut s = set(&[1, 2]);
    s.clear();
    assert!(s.is_empty() && s.iter().next().is_none());
}

#[test]
fn contains() {
    let s = set(&[String::from("a")]);
    assert!(s.contains("a") && !s.contains("b"));
}

#[test]
fn is_subset() {
    assert!(set(&[1]).is_subset(set(&[1, 2])));
    assert!(!set(&[1, 3]).is_subset(&set(&[1, 2])));
}

#[test]
fn is_proper_subset() {
    assert!(!set(&[1, 2]).is_proper_subset(set(&[1, 2])));
    assert!(set(&[1]).is_proper_subset(&set(&[1, 2])));
}

#[test]
fn insert() {
    let mut s: HashSet<T> = HashSet::new();
    assert!(s.insert(T(1, "first")).is_none());
    assert_eq!(s.insert(T(1, "second")).map(|t| t.1), Some("first"));
    assert_eq!(s.iter().next().map(|t| t.1), Some("second"));
    assert_eq!(set(&[1]).insert(1), Some(1));
}

#[test]
fn remove() {
    let mut s = set(&[1, 2]);
    assert_eq!((s.remove(&1), s.remove(&1)), (Some(1), None));
    assert_eq!(sorted_set(&s), vec![2]);
}

#[test]
fn update() {
    let s = set(&[1]);
    assert_eq!((sorted_set(&s.update(2)), s.len()), (vec![1, 2], 1));
}

#[test]
fn without() {
    let s = set(&[1, 2]);
    assert_eq!((sorted_set(&s.without(&1)), s.len()), (vec![2], 2));
}

#[test]
fn retain() {
    let mut s: HashSet<i32> = (0..10).collect();
    s.retain(|x| x % 3 == 0);
    assert_eq!(sorted_set(&s), vec![0, 3, 6, 9]);
}

fn labels(s: &HashSet<T>) -> Vec<(i32, &'static str)> {
    let mut v: Vec<_> = s.iter().map(|t| (t.0, t.1)).collect();
    v.sort();
    v
}

#[test]
fn union() {
    let big: HashSet<T> = (0..100).map(|i| T(i, "big")).collect();
    let me = set(&[T(3, "self")]);
    assert_eq!(labels(&me.clone().union(big.clone()))[3], (3, "self"));
    assert_eq!(labels(&big.union(me))[3], (3, "self"));
    let a = set(&[T(1, "self"), T(2, "self")]);
    let b = set(&[T(1, "other"), T(3, "other")]);
    assert_eq!(
        labels(&a.union(b)),
        vec![(1, "other"), (2, "self"), (3, "other")]
    );
}

#[test]
fn unions() {
    let u = HashSet::unions(vec![
        set(&[T(1, "a")]),
        set(&[T(1, "b"), T(2, "b")]),
        set(&[T(1, "c")]),
    ]);
    assert_eq!(labels(&u), vec![(1, "c"), (2, "b")]);
}

#[test]
fn difference() {
    assert_eq!(
        sorted_set(&set(&[1, 2, 3]).difference(set(&[3, 4]))),
        vec![1, 2, 4]
    );
}

#[test]
fn symmetric_difference() {
    assert_eq!(
        sorted_set(&set(&[1, 2, 3]).symmetric_difference(set(&[3, 4]))),
        vec![1, 2, 4]
    );
}

#[test]
fn relative_complement() {
    assert_eq!(
        sorted_set(&set(&[1, 2, 3]).relative_complement(set(&[3, 4]))),
        vec![1, 2]
    );
}

#[test]
fn intersection() {
    assert_eq!(
        sorted_set(&set(&[1, 2, 3]).intersection(set(&[3, 4]))),
        vec![3]
    );
    let a = set(&[T(1, "self"), T(2, "self")]);
    let b = set(&[T(1, "other"), T(3, "other")]);
    assert_eq!(labels(&a.intersection(b)), vec![(1, "other")]);
}
