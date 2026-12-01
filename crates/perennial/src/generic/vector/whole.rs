//! Whole-vector operations: concatenation, splitting and the edits built from them.

use alloc::vec::Vec;
use core::mem;
use core::ops::{Bound, RangeBounds};

use super::concat::concat;
use super::ends::deque_into_vec;
use super::node::{Node, B};
use super::split::split;
use super::GenericVector;
use crate::shared_ptr::SharedPointerKind;

/// `append` moves the elements of a right operand this short instead of merging trees.
const APPEND_BY_PUSH: usize = 4 * B;

/// Panic text of a split past the end (im 15.1).
fn split_past_end() -> ! {
    panic!("assertion failed: index <= self.len()")
}

/// Panic text of an insert or remove past the end (im 15.1).
fn edit_past_end() -> ! {
    panic!("assertion failed: index < self.len()")
}

impl<A: Clone, P: SharedPointerKind> GenericVector<A, P> {
    /// Moves every element of `other` after the last element of `self`. O(log n).
    pub fn append(&mut self, mut other: Self) {
        if other.is_empty() {
            return;
        }
        if self.is_empty() {
            *self = other;
            return;
        }
        if other.len() <= APPEND_BY_PUSH {
            while let Some(run) = other.pop_front_chunk() {
                run.into_iter().for_each(|a| self.push_back(a));
            }
            return;
        }
        if self.len() <= APPEND_BY_PUSH {
            while let Some(run) = self.pop_back_chunk() {
                run.into_iter().rev().for_each(|a| other.push_front(a));
            }
            *self = other;
            return;
        }
        if let Some(t) = self.tail.take().filter(|t| t.len() > 0) {
            self.tree.push_leaf_back(t);
        }
        if let Some(h) = other.head.take().filter(|h| !h.is_empty()) {
            let leaf = P::new(Node::Leaf(deque_into_vec::<A, P>(h)));
            other.tree.push_leaf_front(leaf);
        }
        let left = mem::take(&mut self.tree);
        self.tree = concat(left, mem::take(&mut other.tree));
        self.tail = other.tail.take();
    }

    /// Splits into `[0, index)` and `[index, len)`. O(log n).
    ///
    /// # Panics
    /// When `index > len`.
    #[must_use]
    pub fn split_at(mut self, index: usize) -> (Self, Self) {
        let right = self.split_off(index);
        (self, right)
    }

    /// Keeps `[0, index)` in `self` and returns `[index, len)`. O(log n).
    ///
    /// # Panics
    /// When `index > len`.
    pub fn split_off(&mut self, index: usize) -> Self {
        let len = self.len();
        if index > len {
            split_past_end();
        }
        if index == len {
            return Self::new();
        }
        if index == 0 {
            return mem::take(self);
        }
        let hl = self.head_len();
        if let Some(h) = self.head.as_mut().filter(|_| index < hl) {
            let right_head = P::make_mut(h).split_off(index);
            return GenericVector {
                head: Some(P::new(right_head)),
                tree: mem::take(&mut self.tree),
                tail: self.tail.take(),
                #[cfg(feature = "pool")]
                pool: self.pool.clone(),
            };
        }
        let i = index - hl;
        let mut right = Self::new();
        if i < self.tree.len {
            let (l, r) = split(mem::take(&mut self.tree), i);
            right.tree = r;
            right.tail = self.tail.take();
            self.tree = l;
            self.tail = self.tree.pop_leaf_back();
        } else if i == self.tree.len {
            right.tail = self.tail.take();
        } else {
            let tail = self.tail.as_mut().expect("vector: index past the end");
            let rest = P::make_mut(tail).leaf_mut().split_off(i - self.tree.len);
            right.tail = Some(P::new(Node::Leaf(rest)));
        }
        right
    }

    /// A vector without the first `count` elements; empty when `count >= len` (as imbl).
    #[must_use]
    pub fn skip(&self, count: usize) -> Self {
        if count >= self.len() {
            return Self::new();
        }
        self.clone().split_off(count)
    }

    /// A vector of the first `count` elements.
    ///
    /// # Panics
    /// When `count > len`.
    #[must_use]
    pub fn take(&self, count: usize) -> Self {
        let mut out = self.clone();
        out.split_off(count);
        out
    }

    /// Drops every element from index `len` on; a no-op when `len >= self.len()` (as imbl).
    pub fn truncate(&mut self, len: usize) {
        if len < self.len() {
            drop(self.split_off(len));
        }
    }

    /// Removes the elements in `range` from `self` and returns them. An empty or inverted
    /// range, or one starting at or past the end, returns an empty vector.
    ///
    /// # Panics
    /// When the range ends past the end.
    pub fn slice<R: RangeBounds<usize>>(&mut self, range: R) -> Self {
        let len = self.len();
        let start = match range.start_bound() {
            Bound::Included(&s) => s,
            Bound::Excluded(&s) => s.saturating_add(1),
            Bound::Unbounded => 0,
        };
        let end = match range.end_bound() {
            Bound::Included(&e) => e.checked_add(1).unwrap_or_else(|| split_past_end()),
            Bound::Excluded(&e) => e,
            Bound::Unbounded => len,
        };
        if start >= end || start >= len {
            return Self::new();
        }
        if end > len {
            split_past_end();
        }
        let mut middle = self.split_off(start);
        let right = middle.split_off(end - start);
        self.append(right);
        middle
    }

    /// Inserts `value` at `index`, shifting later elements right; `index == len` appends.
    ///
    /// # Panics
    /// When `index > len`.
    pub fn insert(&mut self, index: usize, value: A) {
        let len = self.len();
        if index > len {
            edit_past_end();
        }
        if index == len {
            return self.push_back(value);
        }
        if index == 0 {
            return self.push_front(value);
        }
        let hl = self.head_len();
        if let Some(h) = self.head.as_mut().filter(|h| index < hl && h.len() < B) {
            return P::make_mut(h).insert(index, value);
        }
        let tree_end = hl + self.tree.len;
        let room = self.tail_len() < B;
        if let Some(t) = self.tail.as_mut().filter(|_| index >= tree_end && room) {
            return P::make_mut(t).leaf_mut().insert(index - tree_end, value);
        }
        let right = self.split_off(index);
        self.push_back(value);
        self.append(right);
    }

    /// Removes and returns the element at `index`, shifting later elements left.
    ///
    /// # Panics
    /// When `index >= len`.
    pub fn remove(&mut self, index: usize) -> A {
        let len = self.len();
        if index >= len {
            edit_past_end();
        }
        let popped = if index == 0 {
            self.pop_front()
        } else if index == len - 1 {
            self.pop_back()
        } else if index < self.head_len() {
            self.head
                .as_mut()
                .and_then(|h| P::make_mut(h).remove(index))
        } else {
            let mut right = self.split_off(index);
            let v = right.pop_front();
            self.append(right);
            v
        };
        popped.expect("vector: an in-range element went missing")
    }

    /// Keeps the elements for which `f` returns true, in order. O(n).
    pub fn retain<F: FnMut(&A) -> bool>(&mut self, mut f: F) {
        let mut old = mem::take(self);
        while let Some(run) = old.pop_front_chunk() {
            for a in run {
                if f(&a) {
                    self.push_back(a);
                }
            }
        }
    }

    /// Moves every element out into a `Vec`, leaving `self` empty.
    pub(crate) fn take_all(&mut self) -> Vec<A> {
        let mut out = Vec::with_capacity(self.len());
        while let Some(run) = self.pop_front_chunk() {
            out.extend(run);
        }
        out
    }
}
