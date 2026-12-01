//! proptest strategies for the collections (feature `proptest`).
//!
//! The functions here are generic over the pointer kind; each crate's `proptest` module
//! fixes it. A generated collection's length lies in `size` (lower bound inclusive, upper
//! exclusive); maps and sets draw distinct keys until they reach the drawn length.

use core::hash::{BuildHasher, Hash};
use core::ops::Range;

use alloc::vec::Vec;
use proptest::collection::{
    btree_map, btree_set, hash_map as std_hash_map, hash_set as std_hash_set, vec,
};
use proptest::strategy::{BoxedStrategy, ValueTree};

use crate::generic::hashmap::GenericHashMap;
use crate::generic::hashset::GenericHashSet;
use crate::generic::ordmap::GenericOrdMap;
use crate::generic::ordset::GenericOrdSet;
use crate::generic::vector::GenericVector;
use crate::shared_ptr::SharedPointerKind;

pub use proptest::strategy::{BoxedStrategy as Boxed, Strategy};

/// The value type a strategy generates.
pub type Value<S> = <<S as Strategy>::Tree as ValueTree>::Value;

/// Vectors of `element` with a length in `size`.
pub fn vector<A, P>(element: A, size: Range<usize>) -> BoxedStrategy<GenericVector<Value<A>, P>>
where
    A: Strategy + 'static,
    Value<A>: Clone,
    P: SharedPointerKind,
{
    vec(element, size)
        .prop_map(|v: Vec<_>| v.into_iter().collect())
        .boxed()
}

/// Hash maps from `key` to `value` with a length in `size`.
pub fn hash_map<K, V, S, P>(
    key: K,
    value: V,
    size: Range<usize>,
) -> BoxedStrategy<GenericHashMap<Value<K>, Value<V>, S, P>>
where
    K: Strategy + 'static,
    V: Strategy + 'static,
    Value<K>: Hash + Eq + Clone,
    Value<V>: Clone,
    S: BuildHasher + Default + 'static,
    P: SharedPointerKind,
{
    std_hash_map(key, value, size)
        .prop_map(|m| m.into_iter().collect())
        .boxed()
}

/// Hash sets of `element` with a length in `size`.
pub fn hash_set<A, S, P>(
    element: A,
    size: Range<usize>,
) -> BoxedStrategy<GenericHashSet<Value<A>, S, P>>
where
    A: Strategy + 'static,
    Value<A>: Hash + Eq + Clone,
    S: BuildHasher + Default + 'static,
    P: SharedPointerKind,
{
    std_hash_set(element, size)
        .prop_map(|s| s.into_iter().collect())
        .boxed()
}

/// Ordered maps from `key` to `value` with a length in `size`.
pub fn ord_map<K, V, P>(
    key: K,
    value: V,
    size: Range<usize>,
) -> BoxedStrategy<GenericOrdMap<Value<K>, Value<V>, P>>
where
    K: Strategy + 'static,
    V: Strategy + 'static,
    Value<K>: Ord + Clone,
    Value<V>: Clone,
    P: SharedPointerKind,
{
    btree_map(key, value, size)
        .prop_map(|m| m.into_iter().collect())
        .boxed()
}

/// Ordered sets of `element` with a length in `size`.
pub fn ord_set<A, P>(element: A, size: Range<usize>) -> BoxedStrategy<GenericOrdSet<Value<A>, P>>
where
    A: Strategy + 'static,
    Value<A>: Ord + Clone,
    P: SharedPointerKind,
{
    btree_set(element, size)
        .prop_map(|s| s.into_iter().collect())
        .boxed()
}
