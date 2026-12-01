//! COMPAT rows of docs/compat/features.md for the Cargo features and the proptest strategies.
//! Each row's test is compiled with its feature; CI runs `cargo test --all-features`.
#![allow(unused_imports)]

use perennial::{HashMap, HashSet, OrdMap, OrdSet, Vector};

#[cfg(feature = "serde")]
#[test]
fn feature_serde() {
    fn both<T: serde::Serialize + serde::de::DeserializeOwned>() {}
    both::<Vector<i32>>();
    both::<HashMap<i32, i32>>();
    both::<HashSet<i32>>();
    both::<OrdMap<i32, i32>>();
    both::<OrdSet<i32>>();
}

#[cfg(feature = "proptest")]
#[test]
fn feature_proptest() {
    fn strategy<S: proptest::strategy::Strategy>(_: S) {}
    strategy(perennial::proptest::vector(0..9i32, 0..5));
}

#[cfg(feature = "quickcheck")]
#[test]
fn feature_quickcheck() {
    fn arbitrary<T: quickcheck::Arbitrary>() {}
    arbitrary::<Vector<i32>>();
    arbitrary::<HashMap<i32, i32>>();
    arbitrary::<HashSet<i32>>();
    arbitrary::<OrdMap<i32, i32>>();
    arbitrary::<OrdSet<i32>>();
}

#[cfg(feature = "arbitrary")]
#[test]
fn feature_arbitrary() {
    fn arbitrary<T: for<'a> arbitrary::Arbitrary<'a>>() {}
    arbitrary::<Vector<i32>>();
    arbitrary::<HashMap<i32, i32>>();
    arbitrary::<HashSet<i32>>();
    arbitrary::<OrdMap<i32, i32>>();
    arbitrary::<OrdSet<i32>>();
}

#[cfg(feature = "rayon")]
#[test]
fn feature_rayon() {
    use rayon::prelude::*;
    let v: Vector<i32> = (1..=4).collect();
    assert_eq!(
        v.par_iter().map(|x| x * 10).collect::<Vec<_>>(),
        [10, 20, 30, 40]
    );
}

#[cfg(feature = "rayon")]
#[test]
fn vector_rayon_module() {
    use perennial::vector::rayon::{ParIter, ParIterMut};
    use rayon::prelude::*;
    let mut v: Vector<i32> = (0..3).collect();
    let _: ParIter<'_, i32> = v.par_iter();
    let _: ParIterMut<'_, i32> = v.par_iter_mut();
}

#[cfg(feature = "debug")]
#[test]
fn feature_debug() {
    let v: Vector<i32> = (0..1000).collect();
    v.assert_invariants();
    v.skip(500).assert_invariants();
}

#[cfg(feature = "pool")]
#[test]
fn feature_pool() {
    let v = Vector::<i32>::with_pool(&perennial::vector::RRBPool::new(3));
    assert_eq!(v.pool().leaf_pool_size(), 3);
    let _ = perennial::hashmap::HashMapPool::<i32, i32>::default();
    let _ = perennial::hashset::HashSetPool::<i32>::default();
}

#[cfg(feature = "refpool")]
#[test]
fn feature_refpool() {
    let m = OrdMap::<i32, i32>::with_pool(&perennial::ordmap::OrdMapPool::new(2));
    assert_eq!(m.pool().pool_size(), 2, "refpool turns on the pool API");
}

#[cfg(feature = "std")]
#[test]
fn feature_std() {
    use std::collections::hash_map::RandomState;
    let m: HashMap<i32, i32> = HashMap::new();
    let _: &perennial::GenericHashMap<i32, i32, RandomState, perennial::shared_ptr::ArcK> = &m;
    let s: HashSet<i32> = HashSet::new();
    let _: &perennial::GenericHashSet<i32, RandomState, perennial::shared_ptr::ArcK> = &s;
}

#[cfg(feature = "proptest")]
mod strategies {
    use perennial::proptest::{hash_map, hash_set, ord_map, ord_set, vector};
    use proptest::prelude::*;

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(64))]

        #[test]
        fn proptest_module(v in vector(any::<u8>(), 0..3)) {
            prop_assert!(v.len() < 3);
        }

        #[test]
        fn proptest_vector(v in vector(any::<i32>(), 10..100)) {
            prop_assert!(v.len() >= 10 && v.len() < 100);
        }

        #[test]
        fn proptest_hash_map(m in hash_map(any::<i32>(), any::<i32>(), 10..100)) {
            prop_assert!(m.len() >= 10 && m.len() < 100);
        }

        #[test]
        fn proptest_hash_set(s in hash_set(any::<i32>(), 10..100)) {
            prop_assert!(s.len() >= 10 && s.len() < 100);
        }

        #[test]
        fn proptest_ord_map(m in ord_map(any::<i32>(), any::<i32>(), 10..100)) {
            prop_assert!(m.len() >= 10 && m.len() < 100);
        }

        #[test]
        fn proptest_ord_set(s in ord_set(any::<i32>(), 10..100)) {
            prop_assert!(s.len() >= 10 && s.len() < 100);
        }
    }
}
