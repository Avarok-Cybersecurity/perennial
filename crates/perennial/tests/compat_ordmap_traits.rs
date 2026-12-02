//! COMPAT rows of docs/compat/ordmap-types.md: diff and iterator types, trait impls,
//! conversions and auto traits.

#[macro_use]
mod compat_ordmap_support;
use compat_ordmap_support::*;

use std::hash::{BuildHasher, Hash, Hasher};

fn hash_of<T: Hash>(t: &T) -> u64 {
    std::hash::BuildHasherDefault::<std::collections::hash_map::DefaultHasher>::default()
        .hash_one(t)
}

#[test]
fn diff_item() {
    let other = ordmap! {10 => "a", 20 => "B", 40 => "d"};
    let base = om();
    let items: Vec<_> = base.diff(&other).collect();
    let text = format!("{items:?}");
    assert_eq!(
        text,
        r#"[Update { old: (20, "b"), new: (20, "B") }, Remove(30, "c"), Add(40, "d")]"#
    );
    assert_eq!(items[1], DiffItem::Remove(&30, &"c"));
}

#[test]
fn diff_iter() {
    let a = om();
    let it: DiffIter<'_, i32, &str, ArcK> = a.diff(&a);
    assert_eq!(it.count(), 0);
}

#[test]
fn iter_type() {
    let m = om();
    let it: Iter<'_, i32, &str, ArcK> = m.iter();
    assert_eq!(it.len(), 3);
}

#[test]
fn iter_impl_clone() {
    let m = om();
    let mut it = m.iter();
    it.next();
    let copy = it.clone();
    assert_eq!(it.collect::<Vec<_>>(), copy.collect::<Vec<_>>());
}

#[test]
fn keys_type() {
    let m = om();
    let mut k: Keys<'_, i32, &str, ArcK> = m.keys();
    assert_eq!((k.len(), k.next_back()), (3, Some(&30)));
}

#[test]
fn values_type() {
    let m = om();
    let mut v: Values<'_, i32, &str, ArcK> = m.values();
    assert_eq!((v.len(), v.next_back()), (3, Some(&"c")));
}

#[test]
fn consuming_iter_type() {
    let it: ConsumingIter<(i32, &str), ArcK> = om().into_iter();
    assert_eq!(it.len(), 3);
    assert_eq!(om().into_iter().next_back(), Some((30, "c")));
}

#[test]
fn consuming_iter_impl_clone() {
    let mut it = om().into_iter();
    it.next_back();
    let copy = it.clone();
    assert_eq!(it.collect::<Vec<_>>(), copy.collect::<Vec<_>>());
}

#[test]
fn ranged_iter_type() {
    let m = om();
    let r: RangedIter<'_, i32, &str, ArcK> = m.range(15..);
    assert_eq!(r.len(), 2);
}

#[test]
fn ranged_iter_impl_debug() {
    let m = om();
    assert_eq!(format!("{:?}", m.range(15..)), r#"[(20, "b"), (30, "c")]"#);
}

#[test]
fn impl_clone() {
    let a = om();
    let mut b = a.clone();
    b.insert(1, "x");
    assert_eq!((a.len(), b.len()), (3, 4));
}

#[test]
fn impl_default() {
    assert!(OrdMap::<i32, i32>::default().is_empty());
}

#[test]
fn impl_as_ref() {
    let a = om();
    let r: &OrdMap<i32, &str> = a.as_ref();
    assert!(r.ptr_eq(&a));
}

#[test]
fn impl_eq() {
    assert_eq!(om(), om());
    assert_ne!(om(), om().update(10, "z"));
    let nan: OrdMap<i32, f64> = (0..300).map(|k| (k, f64::NAN)).collect();
    assert!(nan == nan.clone(), "shared structure counts as equal");
    assert!(nan != nan.update(0, f64::NAN), "edited part is compared");
}

#[test]
fn impl_hash() {
    let m = ordmap! {1 => 10, 2 => 20};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    for (k, v) in [(1, 10), (2, 20)] {
        k.hash(&mut h);
        v.hash(&mut h);
    }
    let mut h2 = std::collections::hash_map::DefaultHasher::new();
    m.hash(&mut h2);
    assert_eq!(h.finish(), h2.finish(), "no length prefix");
    assert_eq!(hash_of(&m), hash_of(&m.clone()));
}

#[test]
fn impl_index() {
    assert_eq!(om()[&20], "b");
    let r = std::panic::catch_unwind(|| om()[&21]);
    let msg = r.unwrap_err();
    assert_eq!(
        msg.downcast_ref::<&str>(),
        Some(&"OrdMap::index: invalid key")
    );
}

#[test]
fn impl_index_mut() {
    let mut m = om();
    m[&20] = "B";
    assert_eq!(m[&20], "B");
    let r = std::panic::catch_unwind(move || m[&21] = "x");
    assert_eq!(
        r.unwrap_err().downcast_ref::<&str>(),
        Some(&"OrdMap::index: invalid key")
    );
}

#[test]
fn impl_add() {
    let s = ordmap! {1 => "self"} + ordmap! {1 => "other", 2 => "other"};
    assert_eq!(pairs(&s), vec![(1, "self"), (2, "other")]);
}

#[test]
fn impl_add_ref() {
    let (a, b) = (ordmap! {1 => "self"}, ordmap! {1 => "other"});
    assert_eq!(pairs(&(&a + &b)), vec![(1, "self")]);
}

#[test]
fn impl_sum() {
    let s: OrdMap<i32, i32> = vec![ordmap! {1 => 1}, ordmap! {1 => 2, 2 => 2}]
        .into_iter()
        .sum();
    assert_eq!(pairs(&s), vec![(1, 1), (2, 2)], "01:union: leftmost wins");
}

#[test]
fn impl_extend() {
    let mut m: OrdMap<i64, String> = OrdMap::new();
    m.extend(vec![(1i32, "a"), (1, "b"), (0, "c")]);
    assert_eq!(pairs(&m), vec![(0, "c".to_string()), (1, "b".to_string())]);
}

#[test]
fn impl_from_iterator() {
    let m: OrdMap<i32, &str> = vec![(2, "x"), (1, "y"), (2, "z")].into_iter().collect();
    assert_eq!(pairs(&m), vec![(1, "y"), (2, "z")], "later duplicates win");
}

#[test]
fn impl_into_iterator() {
    assert_eq!(
        om().into_iter().collect::<Vec<_>>(),
        vec![(10, "a"), (20, "b"), (30, "c")]
    );
}

#[test]
fn impl_into_iterator_ref() {
    let m = om();
    let ks: Vec<_> = (&m).into_iter().map(|(k, _)| *k).collect();
    assert_eq!(ks, vec![10, 20, 30]);
}

/// `Probe::<T>::SEND` is true only when `T: Send` (inherent consts win over
/// the trait fallback when their bounds hold).
struct Probe<T>(std::marker::PhantomData<T>);
trait Fallback {
    const SEND: bool = false;
    const SYNC: bool = false;
}
impl<T> Fallback for Probe<T> {}
impl<T: Send + Sync> Probe<T> {
    const SEND: bool = true;
    const SYNC: bool = true;
}

#[test]
fn auto_traits() {
    const { assert!(Probe::<OrdMap<i32, String>>::SEND && Probe::<OrdMap<i32, String>>::SYNC) };
    const { assert!(Probe::<Iter<'static, i32, String, ArcK>>::SEND) };
    const { assert!(!Probe::<GenericOrdMap<i32, String, RcK>>::SEND) };
    const { assert!(!Probe::<OrdMap<i32, std::rc::Rc<i32>>>::SYNC) };
}
