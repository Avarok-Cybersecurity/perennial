//! Conversions between two of the collections. Each keeps the pointer kind, so an Rc
//! collection converts to an Rc collection and an Arc one to an Arc one.

use core::hash::{BuildHasher, Hash};

use crate::generic::hashmap::GenericHashMap;
use crate::generic::hashset::GenericHashSet;
use crate::generic::ordmap::GenericOrdMap;
use crate::generic::ordset::GenericOrdSet;
use crate::generic::vector::GenericVector;
use crate::shared_ptr::SharedPointerKind;

impl<A, S, P> From<GenericVector<A, P>> for GenericHashSet<A, S, P>
where
    A: Hash + Eq + Clone,
    S: BuildHasher + Default,
    P: SharedPointerKind,
{
    /// The set of the vector's elements; of several equal elements, the last is kept.
    fn from(vector: GenericVector<A, P>) -> Self {
        vector.into_iter().collect()
    }
}

impl<A, S, P> From<&GenericVector<A, P>> for GenericHashSet<A, S, P>
where
    A: Hash + Eq + Clone,
    S: BuildHasher + Default,
    P: SharedPointerKind,
{
    /// The set of clones of the vector's elements.
    fn from(vector: &GenericVector<A, P>) -> Self {
        vector.iter().cloned().collect()
    }
}

impl<A, S, P> From<GenericOrdSet<A, P>> for GenericHashSet<A, S, P>
where
    A: Ord + Hash + Eq + Clone,
    S: BuildHasher + Default,
    P: SharedPointerKind,
{
    /// The same elements in a hash set.
    fn from(set: GenericOrdSet<A, P>) -> Self {
        set.into_iter().collect()
    }
}

impl<A, S, P> From<&GenericOrdSet<A, P>> for GenericHashSet<A, S, P>
where
    A: Ord + Hash + Eq + Clone,
    S: BuildHasher + Default,
    P: SharedPointerKind,
{
    /// Clones of the elements in a hash set.
    fn from(set: &GenericOrdSet<A, P>) -> Self {
        set.iter().cloned().collect()
    }
}

impl<A, S, P> From<GenericHashSet<A, S, P>> for GenericOrdSet<A, P>
where
    A: Ord + Hash + Eq + Clone,
    S: BuildHasher,
    P: SharedPointerKind,
{
    /// The same elements in ascending order.
    fn from(set: GenericHashSet<A, S, P>) -> Self {
        set.into_iter().collect()
    }
}

impl<A, S, P> From<&GenericHashSet<A, S, P>> for GenericOrdSet<A, P>
where
    A: Ord + Hash + Eq + Clone,
    S: BuildHasher,
    P: SharedPointerKind,
{
    /// Clones of the elements in ascending order.
    fn from(set: &GenericHashSet<A, S, P>) -> Self {
        set.iter().cloned().collect()
    }
}

impl<K, V, S, P> From<GenericHashMap<K, V, S, P>> for GenericOrdMap<K, V, P>
where
    K: Ord + Hash + Eq + Clone,
    V: Clone,
    S: BuildHasher,
    P: SharedPointerKind,
{
    /// The same entries sorted by key.
    fn from(map: GenericHashMap<K, V, S, P>) -> Self {
        map.into_iter().collect()
    }
}

impl<K, V, S, P> From<&GenericHashMap<K, V, S, P>> for GenericOrdMap<K, V, P>
where
    K: Ord + Hash + Eq + Clone,
    V: Clone,
    S: BuildHasher,
    P: SharedPointerKind,
{
    /// Clones of the entries sorted by key.
    fn from(map: &GenericHashMap<K, V, S, P>) -> Self {
        map.iter().map(|(k, v)| (k.clone(), v.clone())).collect()
    }
}
