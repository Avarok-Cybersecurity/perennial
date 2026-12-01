//! A persistent ordered map, kept as a B+tree with copy-on-write nodes.
//!
//! Entries live only in leaves; inner nodes hold separator keys and child
//! pointers. Cloning a map is O(1); a mutation copies only the nodes on its
//! path that are still shared with another map, so a uniquely owned map is
//! edited in place.

mod algebra;
mod build;
mod consume;
mod convert;
mod diff;
mod entry;
mod insert;
mod iter;
mod lookup;
mod mutate;
mod node;
mod persistent;
#[cfg(feature = "pool")]
mod pool;
mod remove;
mod seek;
mod traits;

use crate::shared_ptr::SharedPointerKind;
use node::{Node, NodePtr};

pub(crate) use algebra::{Merged, FOLD_RATIO};
pub use consume::{ConsumingIter, Pair};
pub use diff::{DiffItem, DiffIter};
pub(crate) use diff::{RawDiff, Side};
pub use entry::{Entry, OccupiedEntry, VacantEntry};
pub use iter::{Iter, Keys, RangedIter, Values};
pub(crate) use node::second;

/// A persistent map from `K` to `V`, sorted by key, generic over the pointer
/// kind `P` that shares its nodes.
pub struct GenericOrdMap<K, V, P: SharedPointerKind> {
    root: Option<NodePtr<K, V, P>>,
    #[cfg(feature = "pool")]
    pool: crate::feature::pool::OrdMapPool<K, V>,
}

impl<K, V, P: SharedPointerKind> GenericOrdMap<K, V, P> {
    /// Makes an empty map. O(1); allocates nothing.
    #[must_use]
    pub fn new() -> Self {
        Self::from_root(None)
    }

    /// Makes a map holding one entry.
    #[must_use]
    pub fn unit(key: K, value: V) -> Self {
        Self::from_root(Some(P::new(Node::Leaf(alloc::vec![(key, value)]))))
    }

    /// True when the map has no entries. O(1).
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.root.is_none()
    }

    /// The number of entries. O(1): the root records its children's counts.
    #[must_use]
    pub fn len(&self) -> usize {
        self.root.as_ref().map_or(0, |r| r.len())
    }

    /// True when both maps share the same root, so they are certainly equal.
    /// Two empty maps share no allocation and are `ptr_eq`.
    #[must_use]
    pub fn ptr_eq(&self, other: &Self) -> bool {
        match (&self.root, &other.root) {
            (None, None) => true,
            (Some(a), Some(b)) => P::ptr_eq(a, b),
            _ => false,
        }
    }

    /// Removes every entry.
    pub fn clear(&mut self) {
        self.root = None;
    }

    fn from_root(root: Option<NodePtr<K, V, P>>) -> Self {
        GenericOrdMap {
            root,
            #[cfg(feature = "pool")]
            pool: Default::default(),
        }
    }

    pub(crate) fn root_node(&self) -> Option<&Node<K, V, P>> {
        self.root.as_deref()
    }
}

impl<K, V, P: SharedPointerKind> Clone for GenericOrdMap<K, V, P> {
    /// O(1): the clone shares every node with `self`.
    fn clone(&self) -> Self {
        GenericOrdMap {
            root: self.root.clone(),
            #[cfg(feature = "pool")]
            pool: self.pool.clone(),
        }
    }
}

impl<K, V, P: SharedPointerKind> Default for GenericOrdMap<K, V, P> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests;
