//! `with_pool` and `pool` (feature `pool`): the pool is a size-only handle.

use super::GenericOrdMap;
use crate::feature::pool::OrdMapPool;
use crate::shared_ptr::SharedPointerKind;

impl<K, V, P: SharedPointerKind> GenericOrdMap<K, V, P> {
    /// An empty map that records `pool`; allocation is unchanged.
    #[must_use]
    pub fn with_pool(pool: &OrdMapPool<K, V>) -> Self {
        GenericOrdMap {
            pool: pool.clone(),
            ..Self::new()
        }
    }

    /// The pool this map was made with; size 0 when it was made without one.
    #[must_use]
    pub fn pool(&self) -> &OrdMapPool<K, V> {
        &self.pool
    }
}
