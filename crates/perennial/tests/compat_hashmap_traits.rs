//! docs/compat/hashmap-types.md: trait-implementation and conversion rows.
#[path = "compat_hashmap_support.rs"]
mod support;

use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::hash::{Hash, Hasher};
use support::*;

fn digest<H: Hash>(x: &H) -> u64 {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    x.hash(&mut h);
    h.finish()
}

#[test]
fn impl_clone() {
    let m = map(&[(1, 1)]);
    let c = m.clone();
    assert!(c.ptr_eq(&m) && std::rc::Rc::ptr_eq(c.hasher(), m.hasher()));
}

#[test]
fn impl_default() {
    let m: HashMap<i32, i32, Fixed> = Default::default();
    assert!(m.is_empty());
}

#[test]
fn debug_format() {
    let m = map(&[(1, 10)]);
    assert_eq!(format!("{m:?}"), "{1: 10}");
    assert_eq!(format!("{:?}", HashMap::<i32, i32>::new()), "{}");
}

#[test]
fn impl_partial_eq_other_hasher() {
    let a: HashMap<i32, i32> = (0..12).map(|i| (i, i)).collect();
    let b: HashMap<i32, i32, Fixed> = (0..12).rev().map(|i| (i, i)).collect();
    let c: ArcHashMap<i32, i32, Constant> = (0..12).map(|i| (i, i)).collect();
    assert!(a == b && b == c);
    assert!(a != map(&[(1, 1)]));
    let nan = map(&[(1, f64::NAN)]);
    assert!(nan != nan.clone());
}

#[test]
fn impl_eq() {
    fn is_eq<E: Eq>(_: &E) {}
    let a = map(&[(1, 1), (2, 2)]);
    is_eq(&a);
    assert_eq!(a, map(&[(2, 2), (1, 1)]));
}

#[test]
fn impl_partial_ord() {
    // 01:ord: sorted contents, so equal maps with different hashers compare Equal.
    let a: HashMap<i32, f64> = (0..20).map(|i| (i, 1.0)).collect();
    let b: HashMap<i32, f64> = (0..20).rev().map(|i| (i, 1.0)).collect();
    assert_eq!(a.partial_cmp(&b), Some(Ordering::Equal));
    assert!(map(&[(1, 9.0)]) > map(&[(0, 0.0), (1, 2.0)]));
    assert_eq!(map(&[(1, f64::NAN)]).partial_cmp(&map(&[(1, 1.0)])), None);
}

#[test]
fn impl_ord() {
    let a: HashMap<i32, i32> = (0..20).map(|i| (i, i)).collect();
    let b: HashMap<i32, i32> = (0..20).rev().map(|i| (i, i)).collect();
    assert_eq!(a.cmp(&b), Ordering::Equal);
    assert_eq!(map(&[(1, 1)]).cmp(&map(&[(1, 2)])), Ordering::Less);
    assert_eq!(map(&[(1, 1)]).cmp(&map(&[(1, 1), (2, 0)])), Ordering::Less);
}

#[test]
fn impl_hash() {
    // 01:hash: equal maps hash equally whatever their hashers.
    let a: HashMap<i32, i32> = (0..12).map(|i| (i, i)).collect();
    let b: HashMap<i32, i32> = (0..12).rev().map(|i| (i, i)).collect();
    assert_eq!(digest(&a), digest(&b));
    assert_ne!(digest(&a), digest(&b.update(3, 4)));
}

#[test]
fn impl_index() {
    let m = map(&[(String::from("a"), 1)]);
    assert_eq!(m["a"], 1);
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| m["b"]));
    let msg = r.unwrap_err();
    assert_eq!(
        msg.downcast_ref::<&str>(),
        Some(&"HashMap::index: invalid key")
    );
}

#[test]
fn impl_index_mut() {
    let mut m = map(&[(1, 1)]);
    m[&1] += 1;
    assert_eq!(m[&1], 2);
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || m[&2] += 1));
    let msg = r.unwrap_err();
    assert_eq!(
        msg.downcast_ref::<&str>(),
        Some(&"HashMap::index_mut: invalid key")
    );
}

#[test]
fn impl_add() {
    let u = map(&[(1, "self")]) + map(&[(1, "other"), (2, "other")]);
    assert_eq!(sorted(&u), vec![(1, "self"), (2, "other")]);
}

#[test]
fn impl_add_ref() {
    let (a, b) = (map(&[(1, "self")]), map(&[(1, "other")]));
    assert_eq!(sorted(&(&a + &b)), vec![(1, "self")]);
    assert_eq!(a.len() + b.len(), 2);
}

#[test]
fn impl_sum() {
    let s: HashMap<i32, i32> = vec![map(&[(1, 1)]), map(&[(1, 2), (2, 2)])]
        .into_iter()
        .sum();
    assert_eq!(sorted(&s), vec![(1, 1), (2, 2)]);
}

#[test]
fn impl_extend() {
    let mut m: HashMap<i64, String> = HashMap::new();
    m.extend(vec![(1i32, "a"), (1, "b"), (2, "c")]);
    assert_eq!(sorted(&m), vec![(1, "b".to_string()), (2, "c".to_string())]);
}

#[test]
fn impl_from_iterator() {
    let m: HashMap<i32, &str> = vec![(1, "a"), (1, "b")].into_iter().collect();
    assert_eq!(sorted(&m), vec![(1, "b")]);
}

#[test]
fn impl_into_iterator() {
    let m = map(&[(1, 1), (2, 2), (3, 3)]);
    let by_ref: Vec<_> = m.iter().map(|(k, v)| (*k, *v)).collect();
    assert_eq!(m.into_iter().collect::<Vec<_>>(), by_ref);
}

#[test]
fn impl_into_iterator_ref() {
    let m = map(&[(1, 1)]);
    let mut n = 0;
    for (k, v) in &m {
        n += k + v;
    }
    assert_eq!(n, 2);
}

#[test]
fn impl_as_ref() {
    let m = map(&[(1, 1)]);
    let r: &HashMap<i32, i32> = m.as_ref();
    assert!(r.ptr_eq(&m));
}

#[test]
fn auto_traits() {
    fn send_sync<X: Send + Sync>() {}
    send_sync::<ArcHashMap<i32, String>>();
    send_sync::<ArcHashSet<i32>>();
    send_sync::<perennial::generic::hashmap::Iter<'static, i32, i32, ArcK>>();
}

#[test]
fn impl_from_vec() {
    let m: HashMap<i32, i32> = vec![(1, 1), (1, 2)].into();
    assert_eq!(sorted(&m), vec![(1, 2)]);
}

#[test]
fn impl_from_vec_ref() {
    let v = vec![(1, 1)];
    let m: HashMap<i32, i32> = (&v).into();
    assert_eq!(sorted(&m), v);
}

#[test]
fn impl_from_slice() {
    let m: HashMap<i32, i32> = [(1, 1), (2, 2)][..].into();
    assert_eq!(m.len(), 2);
}

#[test]
fn impl_from_btree_map() {
    let b: BTreeMap<i32, i32> = (0..5).map(|i| (i, i)).collect();
    let m: HashMap<i32, i32> = (&b).into();
    let n: HashMap<i32, i32> = b.clone().into();
    assert_eq!(sorted(&m), b.into_iter().collect::<Vec<_>>());
    assert_eq!(m, n);
}

#[test]
fn impl_from_std_hash_map() {
    let s: std::collections::HashMap<i32, i32> = (0..5).map(|i| (i, i)).collect();
    let m: HashMap<i32, i32> = (&s).into();
    let n: HashMap<i32, i32> = s.into();
    assert_eq!((m.len(), m == n), (5, true));
}

#[test]
fn impl_from_map_of_refs() {
    let owned: Vec<(String, String)> = vec![("a".into(), "x".into())];
    let refs: HashMap<&str, &str> = owned
        .iter()
        .map(|(k, v)| (k.as_str(), v.as_str()))
        .collect();
    let m: HashMap<String, String> = (&refs).into();
    assert_eq!(m["a"], "x");
}
