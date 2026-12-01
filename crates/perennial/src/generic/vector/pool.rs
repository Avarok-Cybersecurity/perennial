//! `with_pool` and `pool` (feature `pool`): the pool is a size-only handle.

use super::GenericVector;
use crate::feature::pool::RRBPool;
use crate::shared_ptr::SharedPointerKind;

impl<A, P: SharedPointerKind> GenericVector<A, P> {
    /// An empty vector that records `pool`; allocation is unchanged.
    #[must_use]
    pub fn with_pool(pool: &RRBPool<A>) -> Self {
        GenericVector {
            pool: pool.clone(),
            ..Self::new()
        }
    }

    /// The pool this vector was made with; size 0 when it was made without one.
    #[must_use]
    pub fn pool(&self) -> &RRBPool<A> {
        &self.pool
    }
}
