//! Pushing and popping at both ends.

use alloc::collections::VecDeque;
use alloc::vec::Vec;

use super::node::{unwrap_or_clone, Node, NodePtr, Ptr, B};
use super::GenericVector;
use crate::shared_ptr::SharedPointerKind;

/// A new leaf node holding `value`, with room for a full leaf.
fn fresh_leaf<A, P: SharedPointerKind>(value: A) -> NodePtr<A, P> {
    let mut v = Vec::with_capacity(B);
    v.push(value);
    P::new(Node::Leaf(v))
}

/// The elements of a leaf node, moved out when unshared.
pub(crate) fn leaf_into_vec<A: Clone, P: SharedPointerKind>(leaf: NodePtr<A, P>) -> Vec<A> {
    unwrap_or_clone::<A, P>(leaf).into_leaf()
}

/// The elements of a head buffer, moved out when unshared.
pub(crate) fn deque_into_vec<A: Clone, P: SharedPointerKind>(head: Ptr<VecDeque<A>, P>) -> Vec<A> {
    Vec::from(P::try_unwrap(head).unwrap_or_else(|s| (*s).clone()))
}

impl<A: Clone, P: SharedPointerKind> GenericVector<A, P> {
    /// Appends an element. Amortised O(1): the tree is touched once per 64 pushes.
    #[inline]
    pub fn push_back(&mut self, value: A) {
        if let Some(t) = &mut self.tail {
            let leaf = P::make_mut(t).leaf_mut();
            if leaf.len() < B {
                leaf.push(value);
                return;
            }
        }
        self.push_back_slow(value);
    }

    #[cold]
    fn push_back_slow(&mut self, value: A) {
        match self.tail.take() {
            Some(full) => self.tree.push_leaf_back(full),
            None => {
                let room = self.tree.last_leaf_len();
                if room > 0 && room < B {
                    self.tail = self.tree.pop_leaf_back();
                    return self.push_back(value);
                }
            }
        }
        self.tail = Some(fresh_leaf::<A, P>(value));
    }

    /// Prepends an element. Amortised O(1): the tree is touched once per 64 pushes.
    pub fn push_front(&mut self, value: A) {
        if let Some(h) = &mut self.head {
            let deque = P::make_mut(h);
            if deque.len() < B {
                deque.push_front(value);
                return;
            }
        }
        if let Some(full) = self.head.take() {
            let leaf = deque_into_vec::<A, P>(full);
            self.tree.push_leaf_front(P::new(Node::Leaf(leaf)));
        }
        let mut deque = VecDeque::with_capacity(B);
        deque.push_front(value);
        self.head = Some(P::new(deque));
    }

    /// Removes and returns the last element; `None` when empty. Amortised O(1).
    pub fn pop_back(&mut self) -> Option<A> {
        if self.tail_len() == 0 {
            self.tail = self.tree.pop_leaf_back();
        }
        match &mut self.tail {
            Some(t) => P::make_mut(t).leaf_mut().pop(),
            None => self.head.as_mut().and_then(|h| P::make_mut(h).pop_back()),
        }
    }

    /// Removes and returns the first element; `None` when empty. Amortised O(1).
    pub fn pop_front(&mut self) -> Option<A> {
        if self.head_len() == 0 {
            let next = self.tree.pop_leaf_front().or_else(|| self.tail.take());
            self.head = next.map(|leaf| P::new(VecDeque::from(leaf_into_vec::<A, P>(leaf))));
        }
        self.head.as_mut().and_then(|h| P::make_mut(h).pop_front())
    }

    /// Removes and returns the first contiguous run of elements.
    pub(crate) fn pop_front_chunk(&mut self) -> Option<Vec<A>> {
        if let Some(h) = self.head.take().filter(|h| !h.is_empty()) {
            return Some(deque_into_vec::<A, P>(h));
        }
        self.tree
            .pop_leaf_front()
            .or_else(|| self.tail.take().filter(|t| t.len() > 0))
            .map(leaf_into_vec::<A, P>)
    }

    /// Removes and returns the last contiguous run of elements.
    pub(crate) fn pop_back_chunk(&mut self) -> Option<Vec<A>> {
        if let Some(t) = self.tail.take().filter(|t| t.len() > 0) {
            return Some(leaf_into_vec::<A, P>(t));
        }
        if let Some(leaf) = self.tree.pop_leaf_back() {
            return Some(leaf_into_vec::<A, P>(leaf));
        }
        let h = self.head.take().filter(|h| !h.is_empty())?;
        Some(deque_into_vec::<A, P>(h))
    }
}
