//! In-place edits of a branch that keep its length and size table current without
//! visiting its children.

use alloc::vec::Vec;

use super::node::{capacity, Branch, NodePtr, BITS};
use crate::shared_ptr::SharedPointerKind;

impl<A, P: SharedPointerKind> Branch<A, P> {
    /// Elements in children `0..=k`, from the size table or, for a strict node, by
    /// arithmetic; children are not visited.
    #[inline]
    pub(crate) fn cum(&self, k: usize, height: usize) -> usize {
        match &self.sizes {
            Some(s) => s[k],
            None => ((k + 1) << (BITS * height)).min(self.len),
        }
    }

    /// Makes the node relaxed (if strict) and returns its size table.
    pub(crate) fn relax(&mut self, height: usize) -> &mut Vec<usize> {
        if self.sizes.is_none() {
            let table = (0..self.kids.len()).map(|k| self.cum(k, height)).collect();
            self.sizes = Some(table);
        }
        self.sizes.get_or_insert_with(Vec::new)
    }

    /// Adds `n` elements to the last child's count.
    pub(crate) fn grow_last(&mut self, n: usize) {
        self.len += n;
        if let Some(last) = self.sizes.as_mut().and_then(|s| s.last_mut()) {
            *last += n;
        }
    }

    /// Removes `n` elements from the last child's count.
    pub(crate) fn shrink_last(&mut self, n: usize) {
        self.len -= n;
        if let Some(last) = self.sizes.as_mut().and_then(|s| s.last_mut()) {
            *last -= n;
        }
    }

    /// Adds `n` elements to the first child's count.
    pub(crate) fn grow_first(&mut self, n: usize, height: usize) {
        self.relax(height).iter_mut().for_each(|s| *s += n);
        self.len += n;
    }

    /// Removes `n` elements from the first child's count, dropping the child when empty.
    pub(crate) fn shrink_first(&mut self, n: usize, height: usize) {
        let table = self.relax(height);
        table.iter_mut().for_each(|s| *s -= n);
        if table.first() == Some(&0) {
            table.remove(0);
            self.kids.remove(0);
        }
        self.len -= n;
    }

    /// Removes the first child.
    pub(crate) fn pop_kid_front(&mut self, height: usize) -> NodePtr<A, P> {
        let table = self.relax(height);
        let n = table[0];
        table.remove(0);
        table.iter_mut().for_each(|s| *s -= n);
        self.len -= n;
        self.kids.remove(0)
    }

    /// Prepends a child.
    pub(crate) fn push_kid_front(&mut self, kid: NodePtr<A, P>, height: usize) {
        let n = kid.len();
        let table = self.relax(height);
        table.iter_mut().for_each(|s| *s += n);
        table.insert(0, n);
        self.kids.insert(0, kid);
        self.len += n;
    }

    /// Appends a child, keeping the node strict when the previous last child is full.
    pub(crate) fn push_kid(&mut self, kid: NodePtr<A, P>, height: usize) {
        let n = kid.len();
        let prev_full = self.sizes.is_some()
            || self
                .kids
                .last()
                .is_none_or(|k| k.len() == capacity(height - 1));
        if !prev_full {
            self.relax(height);
        }
        self.kids.push(kid);
        self.len += n;
        if let Some(s) = &mut self.sizes {
            s.push(self.len);
        }
    }

    /// Removes the last child.
    pub(crate) fn pop_kid(&mut self) -> Option<NodePtr<A, P>> {
        let kid = self.kids.pop()?;
        self.len -= kid.len();
        if let Some(s) = &mut self.sizes {
            s.pop();
        }
        Some(kid)
    }
}
