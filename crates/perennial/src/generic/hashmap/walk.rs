//! Depth-first walks over a trie: inline items of a branch first, then its children in
//! slot order. The order depends only on the stored hashes (and, inside a collision
//! bucket, on insertion order). Every walk is exact-size and allocation-free except the
//! consuming one.

use core::slice;

use super::bitmap::BITS;
use super::node::{Branch, Child, Hashed};
use super::trie::Trie;
use crate::shared_ptr::SharedPointerKind;

/// Deepest possible branch chain: 64 hash bits at 5 bits per level is 13 levels.
const MAX_DEPTH: usize = 14;

/// Borrowing walk yielding each item with its full hash.
pub(crate) struct Walk<'a, A, P: SharedPointerKind> {
    stack: [slice::Iter<'a, Child<A, P>>; MAX_DEPTH],
    depth: usize,
    ranks: slice::Iter<'a, u8>,
    items: &'a [Hashed<A>],
    bucket_hash: u64,
    bucket: slice::Iter<'a, A>,
    remaining: usize,
}

impl<A, P: SharedPointerKind> Clone for Walk<'_, A, P> {
    fn clone(&self) -> Self {
        Walk {
            stack: self.stack.clone(),
            depth: self.depth,
            ranks: self.ranks.clone(),
            items: self.items,
            bucket_hash: self.bucket_hash,
            bucket: self.bucket.clone(),
            remaining: self.remaining,
        }
    }
}

impl<'a, A, P: SharedPointerKind> Walk<'a, A, P> {
    /// A walk over every item of `trie`.
    pub(crate) fn new(trie: &'a Trie<A, P>) -> Self {
        let mut walk = Walk {
            stack: core::array::from_fn(|_| [].iter()),
            depth: 0,
            ranks: [].iter(),
            items: &[],
            bucket_hash: 0,
            bucket: [].iter(),
            remaining: trie.size,
        };
        if let Some(root) = &trie.root {
            walk.enter(root);
        }
        walk
    }

    fn enter(&mut self, branch: &'a Branch<A, P>) {
        self.ranks = branch.order.ranks(branch.items.len()).iter();
        self.items = &branch.items;
        if !branch.children.is_empty() {
            self.stack[self.depth] = branch.children.iter();
            self.depth += 1;
        }
    }

    /// Items not yet yielded.
    pub(crate) fn len(&self) -> usize {
        self.remaining
    }
}

impl<'a, A, P: SharedPointerKind> Iterator for Walk<'a, A, P> {
    type Item = (u64, &'a A);

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            if let Some(&at) = self.ranks.next() {
                self.remaining -= 1;
                let h = &self.items[usize::from(at)];
                return Some((h.hash, &h.item));
            }
            if let Some(item) = self.bucket.next() {
                self.remaining -= 1;
                return Some((self.bucket_hash, item));
            }
            let top = self.depth.checked_sub(1)?;
            match self.stack[top].next() {
                None => self.depth = top,
                Some(Child::Branch(b)) => self.enter(b),
                Some(Child::Collision(c)) => {
                    self.bucket_hash = c.hash;
                    self.bucket = c.items.iter();
                }
            }
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.remaining, Some(self.remaining))
    }
}

/// Mutating walk; unshares every node it enters.
pub(crate) struct WalkMut<'a, A, P: SharedPointerKind> {
    stack: [slice::IterMut<'a, Child<A, P>>; MAX_DEPTH],
    depth: usize,
    items: slice::IterMut<'a, Hashed<A>>,
    bucket: slice::IterMut<'a, A>,
    remaining: usize,
}

impl<'a, A: Clone, P: SharedPointerKind> WalkMut<'a, A, P> {
    /// A mutating walk over every item of `trie`.
    pub(crate) fn new(trie: &'a mut Trie<A, P>) -> Self {
        let mut walk = WalkMut {
            stack: core::array::from_fn(|_| [].iter_mut()),
            depth: 0,
            items: [].iter_mut(),
            bucket: [].iter_mut(),
            remaining: trie.size,
        };
        if let Some(root) = trie.root.as_mut() {
            walk.enter(P::make_mut(root));
        }
        walk
    }

    /// Enters a branch at the level below the current top frame (every branch pushes a
    /// frame, so the depth gives the shift) and puts its items in rank order.
    fn enter(&mut self, branch: &'a mut Branch<A, P>) {
        branch.sort_items(BITS * self.depth as u32);
        self.items = branch.items.iter_mut();
        self.stack[self.depth] = branch.children.iter_mut();
        self.depth += 1;
    }

    /// Items not yet yielded.
    pub(crate) fn len(&self) -> usize {
        self.remaining
    }
}

impl<'a, A: Clone, P: SharedPointerKind> Iterator for WalkMut<'a, A, P> {
    type Item = &'a mut A;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            if let Some(h) = self.items.next() {
                self.remaining -= 1;
                return Some(&mut h.item);
            }
            if let Some(item) = self.bucket.next() {
                self.remaining -= 1;
                return Some(item);
            }
            let top = self.depth.checked_sub(1)?;
            match self.stack[top].next() {
                None => self.depth = top,
                Some(Child::Branch(b)) => self.enter(P::make_mut(b)),
                Some(Child::Collision(c)) => self.bucket = P::make_mut(c).items.iter_mut(),
            }
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.remaining, Some(self.remaining))
    }
}

pub(crate) use super::drain::Drain;
