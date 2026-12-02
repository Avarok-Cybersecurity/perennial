//! Feature-gated COMPAT rows of docs/compat/vector.md and vector-types.md:
//! serde, arbitrary, quickcheck, rayon
//! and pool.
#![allow(unused_imports)]

mod compat_feature_support;
use compat_feature_support::*;
use perennial::{vector, Vector};

#[cfg(feature = "serde")]
#[test]
fn impl_serialize() {
    use serde_oracle::json;
    let v: Vector<i32> = (0..100).collect();
    let theirs: im::Vector<i32> = (0..100).collect();
    assert_eq!(json(&v), json(&theirs));
    assert_eq!(json(&Vector::<i32>::new()), "[]");
}

#[cfg(feature = "serde")]
#[test]
fn impl_deserialize() {
    use serde_oracle::{error, parse};
    let v: Vector<i32> = parse("[3, 1, 2]");
    assert_eq!(v, vector![3, 1, 2]);
    let e = error::<Vector<i32>>("{}");
    assert_eq!(e, error::<im::Vector<i32>>("{}"));
    assert_eq!(
        e,
        "invalid type: map, expected a sequence at line 1 column 0"
    );
}

#[cfg(feature = "arbitrary")]
#[test]
fn impl_arbitrary() {
    use arbitrary_draw::{draw, draw_rest};
    let v: Vector<u8> = draw();
    assert!(!v.is_empty());
    assert_eq!(v, Vector::from(draw::<Vec<u8>>()), "draws as Vec does");
    let bytes = [1, 2, 3, 4, 5, 6, 7];
    let all: Vector<u8> = draw_rest(&bytes);
    assert_eq!(all, Vector::from(draw_rest::<Vec<u8>>(&bytes)));
}

#[cfg(feature = "quickcheck")]
#[test]
fn impl_quickcheck_arbitrary() {
    let (values, shrinks) = quickcheck_draw::draws::<Vector<u8>>(20);
    assert!(values.iter().any(|v| !v.is_empty()));
    let longest = values.iter().map(Vector::len).max().unwrap_or(0);
    assert!(shrinks.iter().all(|s| s.len() <= longest));
}

#[cfg(feature = "rayon")]
#[test]
fn par_iter_type() {
    use perennial::vector::rayon::ParIter;
    use rayon::prelude::*;
    let v: Vector<u64> = (0..10_000).collect();
    let it: ParIter<'_, u64> = v.par_iter();
    assert_eq!(it.len(), 10_000);
    assert_eq!(v.par_iter().sum::<u64>(), (0..10_000u64).sum::<u64>());
    let seen: Vec<u64> = v.par_iter().copied().collect();
    assert_eq!(seen, v.iter().copied().collect::<Vec<_>>(), "order kept");
    assert_eq!(
        v.par_iter().rev().copied().take(2).collect::<Vec<_>>(),
        [9_999, 9_998]
    );
}

#[cfg(feature = "rayon")]
#[test]
fn par_iter_mut_type() {
    use perennial::vector::rayon::ParIterMut;
    use rayon::prelude::*;
    let mut v: Vector<u64> = (0..10_000).collect();
    let shared = v.clone();
    let it: ParIterMut<'_, u64> = v.par_iter_mut();
    it.for_each(|x| *x *= 2);
    assert_eq!(
        v.iter().copied().collect::<Vec<_>>(),
        (0..10_000).map(|x| x * 2).collect::<Vec<_>>()
    );
    assert_eq!(
        shared.iter().sum::<u64>(),
        (0..10_000u64).sum::<u64>(),
        "the clone is unchanged"
    );
}

#[cfg(feature = "pool")]
#[test]
fn with_pool() {
    use perennial::vector::RRBPool;
    let pool = RRBPool::<i32>::with_sizes(1, 2, 3);
    let mut v = Vector::with_pool(&pool);
    assert!(v.is_empty());
    v.push_back(1);
    assert_eq!(v.pool().leaf_pool_size(), 2);
    assert_eq!(v.clone().pool().size_table_pool_size(), 3);
}

#[cfg(feature = "pool")]
#[test]
fn pool() {
    let v: Vector<i32> = vector![1];
    assert_eq!(v.pool().node_pool_size(), 0, "no pool given");
    let pooled = Vector::<i32>::with_pool(&perennial::vector::RRBPool::new(7));
    assert_eq!(pooled.pool().node_pool_size(), 7);
}
