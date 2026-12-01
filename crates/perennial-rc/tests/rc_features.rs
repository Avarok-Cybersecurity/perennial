//! perennial-rc's feature-gated paths fix the pointer kind to `RcK` too.
#![allow(unused_imports)]

use perennial::shared_ptr::RcK;
use perennial_rc::{ordmap, vector, OrdMap, Vector};

#[cfg(feature = "serde")]
#[test]
fn serde_round_trip() {
    let v: Vector<i32> = vector![1, 2, 3];
    let text = serde_json::to_string(&v).expect("serializable");
    let back: perennial::GenericVector<i32, RcK> = serde_json::from_str(&text).expect("parses");
    assert_eq!(back, v);
}

#[cfg(feature = "pool")]
#[test]
fn pool_paths() {
    let v = Vector::<i32>::with_pool(&perennial_rc::vector::RRBPool::new(2));
    assert_eq!(v.pool().leaf_pool_size(), 2);
    let m = OrdMap::<i32, i32>::with_pool(&perennial_rc::ordmap::OrdMapPool::new(3));
    assert_eq!(m.pool().pool_size(), 3);
    let _ = perennial_rc::hashmap::HashMapPool::<i32, i32>::new(1);
    let _ = perennial_rc::hashset::HashSetPool::<i32>::new(1);
    let _ = perennial_rc::ordset::OrdSetPool::<i32>::new(1);
}

#[cfg(feature = "debug")]
#[test]
fn debug_path() {
    let v: Vector<i32> = (0..300).collect();
    v.assert_invariants();
}

#[cfg(feature = "proptest")]
mod strategies {
    use perennial::shared_ptr::RcK;
    use perennial_rc::proptest::{hash_map, hash_set, ord_map, ord_set, vector};
    use proptest::prelude::*;
    use std::collections::hash_map::RandomState;

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(16))]

        #[test]
        fn rc_strategies(
            v in vector(any::<u8>(), 1..4),
            hm in hash_map(any::<u8>(), any::<u8>(), 1..4),
            hs in hash_set(any::<u8>(), 1..4),
            om in ord_map(any::<u8>(), any::<u8>(), 1..4),
            os in ord_set(any::<u8>(), 1..4),
        ) {
            let _: &perennial::GenericVector<u8, RcK> = &v;
            let _: &perennial::GenericHashMap<u8, u8, RandomState, RcK> = &hm;
            let _: &perennial::GenericHashSet<u8, RandomState, RcK> = &hs;
            let _: &perennial::GenericOrdMap<u8, u8, RcK> = &om;
            let _: &perennial::GenericOrdSet<u8, RcK> = &os;
            prop_assert!(!v.is_empty() && !hm.is_empty() && !hs.is_empty());
            prop_assert!(!om.is_empty() && !os.is_empty());
        }
    }
}

#[test]
fn ordmap_macro_is_rc() {
    let m: perennial::GenericOrdMap<i32, i32, RcK> = ordmap! {1 => 1};
    assert_eq!(m.len(), 1);
}
