//! COMPAT rows of docs/compat/features.md for the pool types (feature `pool`): size-only
//! handles that record the sizes they were made with.
#![cfg(feature = "pool")]

use perennial::hashmap::HashMapPool;
use perennial::hashset::HashSetPool;
use perennial::ordmap::OrdMapPool;
use perennial::ordset::OrdSetPool;
use perennial::vector::RRBPool;

/// The rows shared by the four single-size pool types.
macro_rules! sized_pool_rows {
    ($ty:ty, $ty_test:ident, $new:ident, $fill:ident, $size:ident) => {
        #[test]
        fn $ty_test() {
            let p: $ty = Default::default();
            assert_eq!(p.clone().pool_size(), 0);
        }

        #[test]
        fn $new() {
            assert_eq!(<$ty>::new(16).pool_size(), 16);
        }

        #[test]
        fn $fill() {
            let p = <$ty>::new(5);
            p.fill();
            assert_eq!(p.pool_size(), 5, "fill changes nothing");
        }

        #[test]
        fn $size() {
            assert_eq!(<$ty>::new(0).pool_size(), 0);
            assert_eq!(<$ty>::new(usize::MAX).clone().pool_size(), usize::MAX);
        }
    };
}

sized_pool_rows!(HashMapPool<i32, i32>, hash_map_pool, hash_map_pool_new, hash_map_pool_fill, hash_map_pool_pool_size);
sized_pool_rows!(
    HashSetPool<i32>,
    hash_set_pool,
    hash_set_pool_new,
    hash_set_pool_fill,
    hash_set_pool_pool_size
);
sized_pool_rows!(OrdMapPool<i32, i32>, ord_map_pool, ord_map_pool_new, ord_map_pool_fill, ord_map_pool_pool_size);
sized_pool_rows!(
    OrdSetPool<i32>,
    ord_set_pool,
    ord_set_pool_new,
    ord_set_pool_fill,
    ord_set_pool_pool_size
);

fn sizes(p: &RRBPool<i32>) -> (usize, usize, usize) {
    (
        p.node_pool_size(),
        p.leaf_pool_size(),
        p.size_table_pool_size(),
    )
}

#[test]
fn rrb_pool() {
    let p: RRBPool<i32> = Default::default();
    assert_eq!(sizes(&p.clone()), (0, 0, 0));
}

#[test]
fn rrb_pool_new() {
    assert_eq!(sizes(&RRBPool::new(8)), (8, 8, 8));
}

#[test]
fn rrb_pool_with_sizes() {
    assert_eq!(sizes(&RRBPool::with_sizes(1, 2, 3)), (1, 2, 3));
}

#[test]
fn rrb_pool_fill() {
    let p = RRBPool::<i32>::with_sizes(1, 2, 3);
    p.fill();
    assert_eq!(sizes(&p), (1, 2, 3));
}

#[test]
fn rrb_pool_node_pool_size() {
    assert_eq!(RRBPool::<i32>::with_sizes(4, 0, 0).node_pool_size(), 4);
}

#[test]
fn rrb_pool_leaf_pool_size() {
    assert_eq!(RRBPool::<i32>::with_sizes(0, 5, 0).leaf_pool_size(), 5);
}

#[test]
fn rrb_pool_size_table_pool_size() {
    assert_eq!(
        RRBPool::<i32>::with_sizes(0, 0, 6).size_table_pool_size(),
        6
    );
}
