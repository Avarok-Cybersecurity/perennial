//! `with_pool`, `with_pool_hasher` and `pool` (feature `pool`): the pool is a size-only
//! handle.

use super::GenericHashSet;
use crate::feature::pool::HashSetPool;
use crate::generic::hashmap::GenericHashMap;
use crate::shared_ptr::SharedPointerKind;

#[cfg(feature = "std")]
impl<A, P: SharedPointerKind> GenericHashSet<A, std::collections::hash_map::RandomState, P> {
    /// An empty set with a fresh `RandomState` that records `pool`; allocation is
    /// unchanged.
    #[must_use]
    pub fn with_pool(pool: &HashSetPool<A>) -> Self {
        GenericHashSet {
            map: GenericHashMap::with_pool(pool),
        }
    }
}

impl<A, S, P: SharedPointerKind> GenericHashSet<A, S, P> {
    /// An empty set using `hasher` (as `S` or as an existing shared pointer) that records
    /// `pool`; allocation is unchanged.
    #[must_use]
    pub fn with_pool_hasher<RS>(pool: &HashSetPool<A>, hasher: RS) -> Self
    where
        P::Pointer<S>: From<RS>,
    {
        GenericHashSet {
            map: GenericHashMap::with_pool_hasher(pool, hasher),
        }
    }

    /// The pool this set was made with; size 0 when it was made without one.
    #[must_use]
    pub fn pool(&self) -> &HashSetPool<A> {
        self.map.pool()
    }
}
