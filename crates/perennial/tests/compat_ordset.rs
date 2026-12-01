//! COMPAT rows of docs/compat/ordset.md: type, basics, queries, mutation,
//! persistent operations, set algebra and splitting.

#[macro_use]
mod compat_ordset_support;
use compat_ordset_support::*;

#[test]
fn ord_set_type() {
    let a: OrdSet<i32> = OrdSet::new();
    let b: GenericOrdSet<i32, RcK> = GenericOrdSet::new();
    assert_eq!((a.len(), b.len()), (0, 0));
}

#[test]
fn new() {
    assert!(OrdSet::<i32>::new().iter().next().is_none());
}

#[test]
fn unit() {
    assert_eq!(elems(&OrdSet::unit(4)), vec![4]);
}

#[test]
fn is_empty() {
    assert!(OrdSet::<i32>::new().is_empty());
    assert!(!s().is_empty());
}

#[test]
fn len() {
    assert_eq!(s().len(), 3);
}

#[test]
fn ptr_eq() {
    let a = s();
    let mut b = a.clone();
    assert!(a.ptr_eq(&b));
    b.insert(1);
    assert!(!a.ptr_eq(&b));
    assert!(
        OrdSet::<i32>::new().ptr_eq(&OrdSet::new()),
        "01:ptr_eq-empty"
    );
}

#[test]
fn clear() {
    let mut a = s();
    a.clear();
    assert!(a.is_empty());
}

#[test]
fn get_min() {
    assert_eq!(
        (s().get_min(), OrdSet::<i32>::new().get_min()),
        (Some(&10), None)
    );
}

#[test]
fn get_max() {
    assert_eq!(
        (s().get_max(), OrdSet::<i32>::new().get_max()),
        (Some(&30), None)
    );
}

#[test]
fn iter() {
    let a = s();
    assert_eq!(a.iter().len(), 3);
    assert_eq!(
        a.iter().rev().copied().collect::<Vec<_>>(),
        vec![30, 20, 10]
    );
}

#[test]
fn range() {
    let a = s();
    assert_eq!(a.range(15..).copied().collect::<Vec<_>>(), vec![20, 30]);
    assert_eq!(a.range(..20).rev().copied().collect::<Vec<_>>(), vec![10]);
    #[allow(clippy::reversed_empty_ranges)]
    let inverted = a.range(30..10).count();
    assert_eq!((inverted, a.range(20..20).count()), (0, 0));
    assert_eq!(a.range(15..).len(), 2, "01:range-type: exact length");
}

#[test]
fn contains() {
    assert!(s().contains(&20) && !s().contains(&21));
    let strs: OrdSet<String> = ordset!["a".to_string()];
    assert!(strs.contains("a"));
}

#[test]
fn get() {
    let set = ordset![U(1, "stored")];
    assert_eq!(set.get(&U(1, "probe")), Some(&U(1, "stored")));
    assert_eq!(set.get(&U(2, "probe")), None);
}

#[test]
fn get_prev() {
    let a = s();
    let got: Vec<_> = [5, 10, 15, 35].iter().map(|k| a.get_prev(k)).collect();
    assert_eq!(got, vec![None, Some(&10), Some(&10), Some(&30)]);
}

#[test]
fn get_next() {
    let a = s();
    let got: Vec<_> = [5, 10, 15, 35].iter().map(|k| a.get_next(k)).collect();
    assert_eq!(got, vec![Some(&10), Some(&10), Some(&20), None]);
}

#[test]
fn is_subset() {
    assert!(ordset![1].is_subset(ordset![1, 2]));
    assert!(!ordset![1, 2].is_subset(&ordset![1]));
}

#[test]
fn is_proper_subset() {
    assert!(!ordset![1].is_proper_subset(ordset![1]));
    assert!(ordset![1].is_proper_subset(ordset![1, 2]));
}

#[test]
fn insert() {
    let mut a = OrdSet::new();
    assert_eq!((a.insert(1), a.insert(1)), (None, Some(1)));
    let mut t = ordset![U(1, "first")];
    assert_eq!(t.insert(U(1, "second")), Some(U(1, "first")));
    assert_eq!(tags(&t), vec![(1, "second")]);
}

#[test]
fn remove() {
    let mut a = ordset![1];
    assert_eq!((a.remove(&1), a.remove(&1)), (Some(1), None));
}

#[test]
fn remove_min() {
    let mut a = s();
    assert_eq!(a.remove_min(), Some(10));
    assert_eq!(OrdSet::<i32>::new().remove_min(), None);
}

#[test]
fn remove_max() {
    let mut a = s();
    assert_eq!((a.remove_max(), a.remove_min()), (Some(30), Some(10)));
    assert_eq!(elems(&a), vec![20]);
}

#[test]
fn update() {
    let a = s();
    assert_eq!((a.update(5).len(), a.len()), (4, 3));
}

#[test]
fn without() {
    let a = s();
    assert_eq!((elems(&a.without(&20)), a.len()), (vec![10, 30], 3));
}

#[test]
fn without_min() {
    let (m, rest) = s().without_min();
    assert_eq!((m, elems(&rest)), (Some(10), vec![20, 30]));
}

#[test]
fn without_max() {
    let (m, rest) = s().without_max();
    assert_eq!((m, elems(&rest)), (Some(30), vec![10, 20]));
}
