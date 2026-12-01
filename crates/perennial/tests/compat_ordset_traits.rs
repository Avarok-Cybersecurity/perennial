//! COMPAT rows of docs/compat/ordset.md: diff and iterator types, trait impls,
//! conversions and auto traits.

#[macro_use]
mod compat_ordset_support;
use compat_ordset_support::*;

use std::collections::{BTreeSet, HashSet};
use std::hash::{Hash, Hasher};

#[test]
fn diff_item() {
    let a = s();
    let b = ordset![10, 25, 30, 40];
    let items: Vec<_> = a.diff(&b).collect();
    assert_eq!(format!("{items:?}"), "[Remove(20), Add(25), Add(40)]");
    assert_eq!(items[0], DiffItem::Remove(&20));
    let (x, z) = (ordset![U(1, "x"), U(2, "y")], ordset![U(1, "z"), U(2, "y")]);
    let up: Vec<_> = x.diff(&z).collect();
    assert_eq!(
        format!("{up:?}"),
        r#"[Update { old: U(1, "x"), new: U(1, "z") }]"#,
        "01:ordset-eq"
    );
}

#[test]
fn diff_iter() {
    fn fused<I: std::iter::FusedIterator>(_: &I) {}
    let a = s();
    let it: DiffIter<'_, i32, ArcK> = a.diff(&a);
    fused(&it);
    assert_eq!(it.count(), 0);
}

#[test]
fn iter_type() {
    let a = s();
    let it: Iter<'_, i32, ArcK> = a.iter();
    assert_eq!(it.len(), 3);
}

#[test]
fn iter_impl_clone() {
    let a = s();
    let mut it = a.iter();
    it.next();
    assert_eq!(it.clone().collect::<Vec<_>>(), it.collect::<Vec<_>>());
}

#[test]
fn ranged_iter_type() {
    let a = s();
    let mut r: RangedIter<'_, i32, ArcK> = a.range(11..);
    assert_eq!((r.len(), r.next_back()), (2, Some(&30)));
}

#[test]
fn consuming_iter_type() {
    let it: ConsumingIter<i32, ArcK> = s().into_iter();
    assert_eq!(it.collect::<Vec<_>>(), vec![10, 20, 30]);
}

#[test]
fn consuming_iter_double_ended_exact_size() {
    fn fused<I: std::iter::FusedIterator>(_: &I) {}
    let mut it = s().into_iter();
    fused(&it);
    assert_eq!((it.len(), it.next_back(), it.len()), (3, Some(30), 2));
    let big: OrdSet<u32> = (0..10_000u32).collect();
    assert!(big.into_iter().rev().eq((0..10_000).rev()));
}

#[test]
fn consuming_iter_impl_clone() {
    let mut it = s().into_iter();
    it.next();
    assert_eq!(it.clone().collect::<Vec<_>>(), it.collect::<Vec<_>>());
}

#[test]
fn impl_clone() {
    let a = s();
    let mut b = a.clone();
    b.remove(&10);
    assert_eq!((a.len(), b.len()), (3, 2));
}

#[test]
fn impl_default() {
    assert!(OrdSet::<i32>::default().is_empty());
}

#[test]
fn impl_partial_eq() {
    assert_eq!(s(), ordset![30, 20, 10]);
    assert_ne!(
        ordset![U(1, "x")],
        ordset![U(1, "z")],
        "01:ordset-eq: PartialEq of elements"
    );
}

#[test]
fn impl_eq() {
    fn eq<T: Eq>(a: &T, b: &T) -> bool {
        a == b
    }
    assert!(eq(&s(), &s().clone()));
}

#[test]
fn impl_hash() {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    [10, 20, 30].iter().for_each(|x| x.hash(&mut h));
    let mut h2 = std::collections::hash_map::DefaultHasher::new();
    s().hash(&mut h2);
    assert_eq!(h.finish(), h2.finish(), "no length prefix");
}

#[test]
fn impl_add() {
    assert_eq!(elems(&(ordset![1, 2, 3] + ordset![3, 4])), vec![1, 2, 3, 4]);
}

#[test]
fn impl_add_ref() {
    assert_eq!(
        elems(&(&ordset![1, 2, 3] + &ordset![3, 4])),
        vec![1, 2, 3, 4]
    );
}

#[test]
fn impl_mul() {
    assert_eq!(elems(&(ordset![1, 2, 3] * ordset![3, 4])), vec![3]);
}

#[test]
fn impl_mul_ref() {
    assert_eq!(elems(&(&ordset![1, 2, 3] * &ordset![3, 4])), vec![3]);
}

#[test]
fn impl_sum() {
    let total: OrdSet<U> = vec![ordset![U(1, "a")], ordset![U(1, "b")]]
        .into_iter()
        .sum();
    assert_eq!(tags(&total), vec![(1, "b")]);
}

#[test]
fn impl_extend() {
    let mut a: OrdSet<i64> = OrdSet::new();
    a.extend(vec![3i32, 1, 3]);
    assert_eq!(elems(&a), vec![1, 3]);
}

#[test]
fn impl_from_iterator() {
    let a: OrdSet<U> = vec![U(1, "a"), U(1, "b")].into_iter().collect();
    assert_eq!(tags(&a), vec![(1, "b")], "the last duplicate is kept");
}

#[test]
fn impl_into_iterator() {
    assert_eq!(s().into_iter().collect::<Vec<_>>(), vec![10, 20, 30]);
}

#[test]
fn impl_into_iterator_ref() {
    let a = s();
    assert_eq!((&a).into_iter().count(), 3);
}

#[test]
fn impl_from_vec() {
    assert_eq!(elems(&OrdSet::from(vec![3, 1, 2])), vec![1, 2, 3]);
}

#[test]
fn impl_from_vec_ref() {
    assert_eq!(elems(&OrdSet::from(&vec![3, 1])), vec![1, 3]);
}

#[test]
fn impl_from_slice() {
    assert_eq!(elems(&OrdSet::from(&[2, 2, 1][..])), vec![1, 2]);
}

#[test]
fn impl_from_btree_set() {
    let b: BTreeSet<i32> = (0..50).collect();
    assert!(OrdSet::from(b.clone()).iter().eq(b.iter()));
}

#[test]
fn impl_from_btree_set_ref() {
    let b: BTreeSet<i32> = (0..50).collect();
    assert!(OrdSet::from(&b).iter().eq(b.iter()));
}

#[test]
fn impl_from_std_hash_set() {
    let h: HashSet<i32> = (0..50).collect();
    assert!(OrdSet::from(h).iter().copied().eq(0..50));
}

#[test]
fn impl_from_std_hash_set_ref() {
    let h: HashSet<i32> = (0..50).collect();
    assert!(OrdSet::from(&h).iter().copied().eq(0..50));
}

#[test]
fn impl_from_set_of_refs() {
    let (a, b) = ("a".to_string(), "b".to_string());
    let refs: OrdSet<&String> = ordset![&b, &a];
    let owned: OrdSet<String> = OrdSet::from(&refs);
    assert_eq!(elems(&owned), vec!["a".to_string(), "b".to_string()]);
}

/// `Probe::<T>::SEND` is true only when `T: Send + Sync`.
struct Probe<T>(std::marker::PhantomData<T>);
trait Fallback {
    const SEND: bool = false;
}
impl<T> Fallback for Probe<T> {}
impl<T: Send + Sync> Probe<T> {
    const SEND: bool = true;
}

#[test]
fn auto_traits() {
    const { assert!(Probe::<OrdSet<String>>::SEND) };
    const { assert!(!Probe::<GenericOrdSet<String, RcK>>::SEND) };
    const { assert!(!Probe::<OrdSet<std::rc::Rc<i32>>>::SEND) };
}
