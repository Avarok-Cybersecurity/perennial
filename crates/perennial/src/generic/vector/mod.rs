//! A persistent vector: an RRB tree with owned head and tail buffers.
//!
//! [`GenericVector`] is a sequence with O(1) clone, O(log n) random access, split and
//! concatenation, and amortised O(1) push and pop at both ends. Elements live in leaves of up
//! to 64 elements; `push_back` and `push_front` fill a tail and a head buffer and touch the
//! tree once per leaf. Every write is copy-on-write: a node that only this vector holds is
//! changed in place, a shared one is copied once.

use alloc::collections::VecDeque;

use crate::shared_ptr::SharedPointerKind;

mod access;
mod concat;
mod consuming;
mod convert;
mod ends;
mod focus;
mod focus_mut;
mod focus_mut_pick;
#[cfg(feature = "debug")]
mod invariants;
mod iter;
mod iter_mut;
mod node;
mod node_edit;
mod picks;
#[cfg(feature = "pool")]
mod pool;
mod split;
mod traits;
mod tree;
mod tree_front;
mod whole;
mod whole_ord;

pub use consuming::ConsumingIter;
pub use focus::Focus;
pub use focus_mut::FocusMut;
pub use iter::{Chunks, Iter};
pub use iter_mut::{ChunksMut, IterMut};

use node::{NodePtr, Ptr};
use tree::Tree;

/// A persistent sequence, generic over the shared-pointer kind `P`.
///
/// Cloning is O(1): the clone shares every node with the original until one of them writes.
pub struct GenericVector<A, P: SharedPointerKind> {
    /// Elements before the tree, in order.
    head: Option<Ptr<VecDeque<A>, P>>,
    tree: Tree<A, P>,
    /// Elements after the tree, in order; always a leaf node.
    tail: Option<NodePtr<A, P>>,
    #[cfg(feature = "pool")]
    pool: crate::feature::pool::RRBPool<A>,
}

impl<A, P: SharedPointerKind> GenericVector<A, P> {
    /// An empty vector. O(1), allocates nothing.
    #[must_use]
    pub fn new() -> Self {
        GenericVector {
            head: None,
            tree: Tree::default(),
            tail: None,
            #[cfg(feature = "pool")]
            pool: Default::default(),
        }
    }

    /// The number of elements. O(1).
    #[must_use]
    pub fn len(&self) -> usize {
        self.head_len() + self.tree.len + self.tail_len()
    }

    /// True when the vector has no elements.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// True while the vector holds no heap chunks. This implementation stores no elements
    /// inside the struct itself, so only an empty vector is inline.
    #[must_use]
    pub fn is_inline(&self) -> bool {
        self.head.is_none() && self.tree.root.is_none() && self.tail.is_none()
    }

    /// True when both vectors are non-empty and share all of their storage, as a vector and
    /// its unmodified clone do. Never true for inline (empty) vectors. O(1).
    #[must_use]
    pub fn ptr_eq(&self, other: &Self) -> bool {
        fn same<T, P: SharedPointerKind>(a: &Option<Ptr<T, P>>, b: &Option<Ptr<T, P>>) -> bool {
            match (a, b) {
                (None, None) => true,
                (Some(a), Some(b)) => P::ptr_eq(a, b),
                _ => false,
            }
        }
        !self.is_inline()
            && same::<_, P>(&self.head, &other.head)
            && same::<_, P>(&self.tree.root, &other.tree.root)
            && same::<_, P>(&self.tail, &other.tail)
    }

    /// Removes every element. O(n) for the drops.
    pub fn clear(&mut self) {
        *self = Self::new();
    }

    fn head_len(&self) -> usize {
        self.head.as_ref().map_or(0, |h| h.len())
    }

    fn tail_len(&self) -> usize {
        self.tail.as_ref().map_or(0, |t| t.len())
    }
}

impl<A, P: SharedPointerKind> Default for GenericVector<A, P> {
    fn default() -> Self {
        Self::new()
    }
}

impl<A, P: SharedPointerKind> Clone for GenericVector<A, P> {
    /// O(1): the clone shares every node.
    fn clone(&self) -> Self {
        GenericVector {
            head: self.head.clone(),
            tree: self.tree.clone(),
            tail: self.tail.clone(),
            #[cfg(feature = "pool")]
            pool: self.pool.clone(),
        }
    }
}
