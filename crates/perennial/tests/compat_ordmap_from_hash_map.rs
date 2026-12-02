//! COMPAT rows of docs/compat/ordmap-types.md that convert from the crate's HashMap.

use perennial::shared_ptr::RcK;
use perennial::{hashmap, GenericHashMap, GenericOrdMap, OrdMap};
use std::collections::hash_map::RandomState;

#[test]
fn impl_from_hash_map() {
    let m = OrdMap::from(hashmap! {3 => "c", 1 => "a", 2 => "b"});
    assert_eq!(
        m.into_iter().collect::<Vec<_>>(),
        [(1, "a"), (2, "b"), (3, "c")]
    );
    let rc: GenericOrdMap<i32, i32, RcK> =
        GenericHashMap::<i32, i32, RandomState, RcK>::unit(1, 2).into();
    assert_eq!(rc.get(&1), Some(&2));
}

#[test]
fn impl_from_hash_map_ref() {
    let h = hashmap! {2 => 20, 1 => 10};
    let m = OrdMap::from(&h);
    assert_eq!(m.iter().collect::<Vec<_>>(), [(&1, &10), (&2, &20)]);
    assert_eq!(h.len(), 2);
}
