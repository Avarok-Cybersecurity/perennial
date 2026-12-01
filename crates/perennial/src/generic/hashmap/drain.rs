//! The consuming walk: moves items out of nodes it owns alone and clones them from shared
//! ones, in the same order as the borrowing walks.

use alloc::vec::{IntoIter, Vec};

use super::bitmap::BITS;
use super::node::{Branch, Child, Hashed};
use super::trie::Trie;
use crate::shared_ptr::SharedPointerKind;

/// Consuming walk: moves items out of nodes it owns alone, clones them from shared ones.
pub(crate) struct Drain<A, P: SharedPointerKind> {
    stack: Vec<IntoIter<Child<A, P>>>,
    items: IntoIter<Hashed<A>>,
    bucket_hash: u64,
    bucket: IntoIter<A>,
    remaining: usize,
}

impl<A: Clone, P: SharedPointerKind> Clone for Drain<A, P> {
    fn clone(&self) -> Self {
        Drain {
            stack: self.stack.clone(),
            items: self.items.clone(),
            bucket_hash: self.bucket_hash,
            bucket: self.bucket.clone(),
            remaining: self.remaining,
        }
    }
}

impl<A: Clone, P: SharedPointerKind> Drain<A, P> {
    /// A consuming walk over every item of `trie`.
    pub(crate) fn new(trie: Trie<A, P>) -> Self {
        let mut drain = Drain {
            stack: Vec::new(),
            items: Vec::new().into_iter(),
            bucket_hash: 0,
            bucket: Vec::new().into_iter(),
            remaining: trie.size,
        };
        if let Some(root) = trie.root {
            drain.enter(root);
        }
        drain
    }

    /// Enters a branch one level below the top frame (every branch pushes a frame, so the
    /// stack height gives the shift), taking its items in rank order.
    fn enter(&mut self, branch: P::Pointer<Branch<A, P>>) {
        let mut branch = P::try_unwrap(branch).unwrap_or_else(|shared| (*shared).clone());
        branch.sort_items(BITS * self.stack.len() as u32);
        self.items = branch.items.into_iter();
        self.stack.push(branch.children.into_iter());
    }

    /// Items not yet yielded.
    pub(crate) fn len(&self) -> usize {
        self.remaining
    }
}

impl<A: Clone, P: SharedPointerKind> Iterator for Drain<A, P> {
    type Item = (u64, A);

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            if let Some(h) = self.items.next() {
                self.remaining -= 1;
                return Some((h.hash, h.item));
            }
            if let Some(item) = self.bucket.next() {
                self.remaining -= 1;
                return Some((self.bucket_hash, item));
            }
            let top = self.stack.last_mut()?;
            match top.next() {
                None => {
                    self.stack.pop();
                }
                Some(Child::Branch(b)) => self.enter(b),
                Some(Child::Collision(c)) => {
                    let c = P::try_unwrap(c).unwrap_or_else(|shared| (*shared).clone());
                    self.bucket_hash = c.hash;
                    self.bucket = c.items.into_iter();
                }
            }
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.remaining, Some(self.remaining))
    }
}
