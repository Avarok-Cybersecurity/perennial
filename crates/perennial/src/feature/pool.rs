//! Pool handles (feature `pool`, alias `refpool`).
//!
//! im-rc pre-allocates nodes in pools; perennial keeps the types and methods so im-rc code
//! compiles, but a pool is a size-only handle: it records the sizes it was made with and
//! allocation is unchanged. A collection made without a pool reports a pool of size 0.

use core::fmt;
use core::marker::PhantomData;

/// The node family of the hash collections.
#[doc(hidden)]
pub enum HashNodes {}

/// The node family of the ordered collections.
#[doc(hidden)]
pub enum OrdNodes {}

/// A size-only pool handle for the nodes of family `F` holding items `T`.
pub struct PoolHandle<F, T> {
    size: usize,
    family: PhantomData<fn() -> (F, T)>,
}

/// A pool handle for [`HashMap`](crate::HashMap) nodes.
pub type HashMapPool<K, V> = PoolHandle<HashNodes, (K, V)>;
/// A pool handle for [`HashSet`](crate::HashSet) nodes (a set is a map to `()`).
pub type HashSetPool<A> = PoolHandle<HashNodes, (A, ())>;
/// A pool handle for [`OrdMap`](crate::OrdMap) nodes.
pub type OrdMapPool<K, V> = PoolHandle<OrdNodes, (K, V)>;
/// A pool handle for [`OrdSet`](crate::OrdSet) nodes (a set is a map to `()`).
pub type OrdSetPool<A> = PoolHandle<OrdNodes, (A, ())>;

impl<F, T> PoolHandle<F, T> {
    /// A handle recording `size`; nothing is allocated.
    #[must_use]
    pub fn new(size: usize) -> Self {
        PoolHandle {
            size,
            family: PhantomData,
        }
    }

    /// Would pre-fill the pool; a size-only handle has nothing to fill.
    pub fn fill(&self) {}

    /// The size this handle was made with.
    #[must_use]
    pub fn pool_size(&self) -> usize {
        self.size
    }
}

impl<F, T> Clone for PoolHandle<F, T> {
    fn clone(&self) -> Self {
        Self::new(self.size)
    }
}

impl<F, T> Default for PoolHandle<F, T> {
    /// A handle of size 0, the pool of a collection made without one.
    fn default() -> Self {
        Self::new(0)
    }
}

impl<F, T> fmt::Debug for PoolHandle<F, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PoolHandle")
            .field("size", &self.size)
            .finish()
    }
}

/// A size-only pool handle for [`Vector`](crate::Vector) nodes, leaves and size tables.
pub struct RRBPool<A> {
    sizes: [usize; 3],
    items: PhantomData<fn() -> A>,
}

impl<A> RRBPool<A> {
    /// A handle recording `size` for all three pools; nothing is allocated.
    #[must_use]
    pub fn new(size: usize) -> Self {
        Self::with_sizes(size, size, size)
    }

    /// A handle recording one size per pool; nothing is allocated.
    #[must_use]
    pub fn with_sizes(
        node_pool_size: usize,
        leaf_pool_size: usize,
        size_table_pool_size: usize,
    ) -> Self {
        RRBPool {
            sizes: [node_pool_size, leaf_pool_size, size_table_pool_size],
            items: PhantomData,
        }
    }

    /// Would pre-fill the pools; a size-only handle has nothing to fill.
    pub fn fill(&self) {}

    /// The branch-node pool size this handle was made with.
    #[must_use]
    pub fn node_pool_size(&self) -> usize {
        self.sizes[0]
    }

    /// The leaf pool size this handle was made with.
    #[must_use]
    pub fn leaf_pool_size(&self) -> usize {
        self.sizes[1]
    }

    /// The size-table pool size this handle was made with.
    #[must_use]
    pub fn size_table_pool_size(&self) -> usize {
        self.sizes[2]
    }
}

impl<A> Clone for RRBPool<A> {
    fn clone(&self) -> Self {
        let [n, l, s] = self.sizes;
        Self::with_sizes(n, l, s)
    }
}

impl<A> Default for RRBPool<A> {
    /// Handles of size 0, the pool of a vector made without one.
    fn default() -> Self {
        Self::new(0)
    }
}

impl<A> fmt::Debug for RRBPool<A> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RRBPool")
            .field("sizes", &self.sizes)
            .finish()
    }
}
