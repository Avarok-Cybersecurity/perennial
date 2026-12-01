//! COMPAT rows of docs/compat/crate.md: `shared_ptr` items and the `Generic*` structs.

use perennial::vector;

#[test]
fn shared_ptr_module() {
    use perennial::shared_ptr::{ArcK, DefaultSharedPtr, RcK, SharedPointerKind};
    fn kind<P: SharedPointerKind>() {}
    kind::<RcK>();
    kind::<ArcK>();
    kind::<DefaultSharedPtr>();
}

#[test]
fn shared_pointer_kind() {
    use perennial::shared_ptr::{ArcK, SharedPointerKind};
    let mut a = ArcK::new(1);
    let b = a.clone();
    assert!(ArcK::ptr_eq(&a, &b));
    *ArcK::make_mut(&mut a) = 2;
    assert_eq!((*a, *b), (2, 1));
}

#[test]
fn rc_k() {
    let v = perennial::GenericVector::<i32, perennial::shared_ptr::RcK>::from(vec![1, 2]);
    assert_eq!(v.iter().sum::<i32>(), 3);
}

#[test]
fn arc_k() {
    fn send<T: Send + Sync>(_: &T) {}
    let v = perennial::GenericVector::<i32, perennial::shared_ptr::ArcK>::from(vec![1, 2]);
    send(&v);
}

#[test]
fn default_shared_ptr() {
    let v: perennial::GenericVector<i32, perennial::shared_ptr::DefaultSharedPtr> = vector![1];
    let _: perennial::Vector<i32> = v;
}

#[test]
fn generic_vector() {
    let v: perennial::GenericVector<i32, perennial::shared_ptr::RcK> = (0..5).collect();
    assert_eq!(v.len(), 5);
}

#[test]
fn generic_hash_map() {
    use std::collections::hash_map::RandomState;
    let m: perennial::GenericHashMap<i32, i32, RandomState, perennial::shared_ptr::RcK> =
        (0..5).map(|i| (i, i)).collect();
    assert_eq!(m.len(), 5);
}

#[test]
fn generic_hash_set() {
    use std::collections::hash_map::RandomState;
    let s: perennial::GenericHashSet<i32, RandomState, perennial::shared_ptr::RcK> =
        (0..5).collect();
    assert_eq!(s.len(), 5);
}

#[test]
fn generic_ord_map() {
    let m: perennial::GenericOrdMap<i32, i32, perennial::shared_ptr::RcK> =
        (0..5).map(|i| (i, i)).collect();
    assert_eq!(m.get_max(), Some(&(4, 4)));
}

#[test]
fn generic_ord_set() {
    let s: perennial::GenericOrdSet<i32, perennial::shared_ptr::RcK> = (0..5).collect();
    assert_eq!(s.get_max(), Some(&4));
}
