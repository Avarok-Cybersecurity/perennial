//! `with_pool`, `with_pool_hasher` and `pool` (feature `pool`): the pool is a size-only
//! handle.

use super::GenericHashMap;
use crate::feature::pool::HashMapPool;
use crate::shared_ptr::SharedPointerKind;

#[cfg(feature = "std")]
impl<K, V, P: SharedPointerKind> GenericHashMap<K, V, std::collections::hash_map::RandomState, P> {
    /// An empty map with a fresh `RandomState` that records `pool`; allocation is
    /// unchanged.
    #[must_use]
    pub fn with_pool(pool: &HashMapPool<K, V>) -> Self {
        GenericHashMap {
            pool: pool.clone(),
            ..Self::new()
        }
    }
}

impl<K, V, S, P: SharedPointerKind> GenericHashMap<K, V, S, P> {
    /// An empty map using `hasher` (as `S` or as an existing shared pointer) that records
    /// `pool`; allocation is unchanged.
    #[must_use]
    pub fn with_pool_hasher<RS>(pool: &HashMapPool<K, V>, hasher: RS) -> Self
    where
        P::Pointer<S>: From<RS>,
    {
        GenericHashMap {
            pool: pool.clone(),
            ..Self::with_hasher(hasher)
        }
    }

    /// The pool this map was made with; size 0 when it was made without one.
    #[must_use]
    pub fn pool(&self) -> &HashMapPool<K, V> {
        &self.pool
    }
}
