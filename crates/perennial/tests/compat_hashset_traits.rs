//! docs/compat/hashset.md: iterator, trait-implementation and conversion rows.
#[path = "compat_hashmap_support.rs"]
mod support;

use perennial::generic::hashset::{ConsumingIter, Iter};
use std::cmp::Ordering;
use std::collections::BTreeSet;
use std::hash::{Hash, Hasher};
use std::iter::FusedIterator;
use support::*;

fn exact_fused<I: ExactSizeIterator + FusedIterator>(_: &I) {}

fn digest<H: Hash>(x: &H) -> u64 {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    x.hash(&mut h);
    h.finish()
}

#[test]
fn iter_type() {
    let s: HashSet<i32> = (0..10).collect();
    let mut it: Iter<'_, i32, RcK> = s.iter();
    exact_fused(&it);
    it.next();
    assert_eq!(it.size_hint(), (9, Some(9)));
}

#[test]
fn iter_impl_clone() {
    let s: HashSet<i32> = (0..10).collect();
    let it = s.iter();
    assert_eq!(it.clone().collect::<Vec<_>>(), it.collect::<Vec<_>>());
}

#[test]
fn consuming_iter_type() {
    let s: HashSet<i32> = (0..10).collect();
    let order: Vec<i32> = s.iter().copied().collect();
    let it: ConsumingIter<i32, RcK> = s.into_iter();
    exact_fused(&it);
    assert_eq!(it.collect::<Vec<_>>(), order);
}

#[test]
fn consuming_iter_impl_clone() {
    let mut it = (0..10).collect::<HashSet<i32>>().into_iter();
    it.next();
    assert_eq!(it.clone().collect::<Vec<_>>(), it.collect::<Vec<_>>());
}

#[test]
fn impl_clone() {
    let s = set(&[1]);
    assert!(s.clone().ptr_eq(&s));
}

#[test]
fn impl_default() {
    let s: HashSet<i32, Fixed> = Default::default();
    assert!(s.is_empty());
}

#[test]
fn debug_format() {
    assert_eq!(format!("{:?}", set(&[8])), "{8}");
    assert_eq!(format!("{:?}", HashSet::<i32>::new()), "{}");
}

#[test]
fn impl_partial_eq_other_hasher() {
    let a: HashSet<i32> = (0..12).collect();
    let b: ArcHashSet<i32, Fixed> = (0..12).rev().collect();
    assert!(a == b && a != set(&[1]));
}

#[test]
fn impl_eq() {
    fn is_eq<E: Eq>(_: &E) {}
    is_eq(&set(&[1]));
    assert_eq!(set(&[1, 2]), set(&[2, 1]));
}

#[test]
fn impl_partial_ord() {
    let a: HashSet<i32> = (0..20).collect();
    let b: HashSet<i32> = (0..20).rev().collect();
    assert_eq!(a.partial_cmp(&b), Some(Ordering::Equal));
    assert!(set(&[1, 9]) < set(&[2]));
}

#[test]
fn impl_ord() {
    assert_eq!(set(&[1]).cmp(&set(&[0, 1])), Ordering::Greater);
    assert_eq!(set(&[1, 2]).cmp(&set(&[2, 1])), Ordering::Equal);
}

#[test]
fn impl_hash() {
    let a: HashSet<i32> = (0..12).collect();
    let b: HashSet<i32> = (0..12).rev().collect();
    assert_eq!(digest(&a), digest(&b));
    assert_ne!(digest(&a), digest(&b.update(99)));
}

#[test]
fn impl_add() {
    assert_eq!(sorted_set(&(set(&[1]) + set(&[2]))), vec![1, 2]);
}

#[test]
fn impl_add_ref() {
    let (a, b) = (set(&[1]), set(&[2]));
    assert_eq!(sorted_set(&(&a + &b)), vec![1, 2]);
}

#[test]
fn impl_mul() {
    assert_eq!(sorted_set(&(set(&[1, 2]) * set(&[2, 3]))), vec![2]);
}

#[test]
fn impl_mul_ref() {
    let (a, b) = (set(&[1, 2]), set(&[2, 3]));
    assert_eq!(sorted_set(&(&a * &b)), vec![2]);
}

#[test]
fn impl_sum() {
    let s: HashSet<i32> = vec![set(&[1]), set(&[2]), set(&[1, 3])].into_iter().sum();
    assert_eq!(sorted_set(&s), vec![1, 2, 3]);
}

#[test]
fn impl_extend() {
    let mut s: HashSet<i64> = HashSet::new();
    s.extend(vec![1i32, 2, 2]);
    assert_eq!(sorted_set(&s), vec![1, 2]);
}

#[test]
fn impl_from_iterator() {
    let s: HashSet<T> = vec![T(1, "a"), T(1, "b")].into_iter().collect();
    assert_eq!(s.iter().map(|t| t.1).collect::<Vec<_>>(), vec!["b"]);
    let w: HashSet<i64> = vec![1i32, 2].into_iter().collect();
    assert_eq!(w.len(), 2);
}

#[test]
fn impl_into_iterator() {
    let mut v: Vec<i32> = set(&[1, 2]).into_iter().collect();
    v.sort();
    assert_eq!(v, vec![1, 2]);
}

#[test]
fn impl_into_iterator_ref() {
    let s = set(&[1, 2]);
    assert_eq!((&s).into_iter().sum::<i32>(), 3);
}

#[test]
fn impl_from_vec() {
    let s: HashSet<i32> = vec![1, 1, 2].into();
    assert_eq!(s.len(), 2);
}

#[test]
fn impl_from_vec_ref() {
    let v = vec![1, 2];
    let s: HashSet<i32> = (&v).into();
    assert_eq!(sorted_set(&s), v);
}

#[test]
fn impl_from_slice() {
    let s: HashSet<i32> = [1, 2][..].into();
    assert_eq!(s.len(), 2);
}

#[test]
fn impl_from_btree_set_ref() {
    let b: BTreeSet<i32> = (0..4).collect();
    let s: HashSet<i32> = (&b).into();
    assert_eq!(sorted_set(&s), b.into_iter().collect::<Vec<_>>());
}

#[test]
fn impl_from_btree_set() {
    let s: HashSet<i32> = (0..4).collect::<BTreeSet<i32>>().into();
    assert_eq!(s.len(), 4);
}

#[test]
fn impl_from_std_hash_set() {
    let h: std::collections::HashSet<i32> = (0..4).collect();
    let a: HashSet<i32> = (&h).into();
    let b: HashSet<i32> = h.into();
    assert!(a == b && a.len() == 4);
}

#[test]
fn impl_from_set_of_refs() {
    let owned = [String::from("a"), String::from("b")];
    let refs: HashSet<&str> = owned.iter().map(String::as_str).collect();
    let s: HashSet<String> = (&refs).into();
    assert!(s.contains("a") && s.len() == 2);
}

#[test]
fn impl_from_array() {
    let s: HashSet<i32> = [3, 1, 3].into();
    assert_eq!(sorted_set(&s), vec![1, 3]);
}

#[test]
fn auto_traits() {
    fn send_sync<X: Send + Sync>() {}
    send_sync::<ArcHashSet<String>>();
    send_sync::<perennial::generic::hashset::ConsumingIter<i32, ArcK>>();
}
