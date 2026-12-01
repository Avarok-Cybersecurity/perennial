//! COMPAT rows of docs/compat/ordset.md that convert from the crate's HashSet.

use perennial::shared_ptr::RcK;
use perennial::{hashset, GenericHashSet, GenericOrdSet, OrdSet};
use std::collections::hash_map::RandomState;

#[test]
fn impl_from_hash_set() {
    let s = OrdSet::from(hashset![5, 3, 9, 1]);
    assert_eq!(s.into_iter().collect::<Vec<_>>(), [1, 3, 5, 9]);
    let rc: GenericOrdSet<i32, RcK> = GenericHashSet::<i32, RandomState, RcK>::unit(2).into();
    assert_eq!(rc.get_min(), Some(&2));
}

#[test]
fn impl_from_hash_set_ref() {
    let h = hashset![2, 1];
    let s = OrdSet::from(&h);
    assert_eq!(s.iter().copied().collect::<Vec<_>>(), [1, 2]);
    assert_eq!(h.len(), 2);
}
