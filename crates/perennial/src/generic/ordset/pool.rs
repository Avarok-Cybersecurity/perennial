//! `with_pool` and `pool` (feature `pool`): the pool is a size-only handle.

use super::GenericOrdSet;
use crate::feature::pool::OrdSetPool;
use crate::generic::ordmap::GenericOrdMap;
use crate::shared_ptr::SharedPointerKind;

impl<A, P: SharedPointerKind> GenericOrdSet<A, P> {
    /// An empty set that records `pool`; allocation is unchanged.
    #[must_use]
    pub fn with_pool(pool: &OrdSetPool<A>) -> Self {
        GenericOrdSet {
            map: GenericOrdMap::with_pool(pool),
        }
    }

    /// The pool this set was made with; size 0 when it was made without one.
    #[must_use]
    pub fn pool(&self) -> &OrdSetPool<A> {
        self.map.pool()
    }
}
