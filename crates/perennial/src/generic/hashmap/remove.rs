//! Removal from a branch, restoring the canonical shape on the way back up: a sub-branch
//! left with one item, or with nothing but one collision bucket, is lifted into its
//! parent. The shape therefore depends only on the stored hashes, never on history.

use core::borrow::Borrow;

use super::bitmap::{bit, rank, BITS};
use super::node::{Branch, Child, HashItem, Hashed};
use crate::shared_ptr::SharedPointerKind;

/// What a shrunken child is replaced by in its parent.
enum Lift<A, P: SharedPointerKind> {
    Item(Hashed<A>),
    Bucket(Child<A, P>),
}

impl<A, P: SharedPointerKind> Branch<A, P> {
    /// The single item or bucket this branch reduces to, if it is no longer a real fork.
    fn collapse(&mut self) -> Option<Lift<A, P>> {
        if self.nodemap == 0 && self.items.len() == 1 {
            return self.items.pop().map(Lift::Item);
        }
        let lone_bucket = matches!(self.children.as_slice(), [Child::Collision(_)]);
        if self.items.is_empty() && lone_bucket {
            return self.children.pop().map(Lift::Bucket);
        }
        None
    }
}

impl<A: HashItem + Clone, P: SharedPointerKind> Branch<A, P> {
    /// Removes and returns the item with `key` below this branch at `shift`.
    pub(crate) fn remove<BK>(&mut self, hash: u64, shift: u32, key: &BK) -> Option<A>
    where
        BK: Eq + ?Sized,
        A::Key: Borrow<BK>,
    {
        let bit = bit(hash, shift);
        if self.datamap & bit != 0 {
            let at = rank(self.datamap, bit);
            let slot = &self.items[at];
            if slot.hash != hash || slot.item.key().borrow() != key {
                return None;
            }
            self.datamap ^= bit;
            return Some(self.items.remove(at).item);
        }
        if self.nodemap & bit == 0 {
            return None;
        }
        let at = rank(self.nodemap, bit);
        let (removed, lift) = match &mut self.children[at] {
            Child::Branch(b) => {
                let child = P::make_mut(b);
                let removed = child.remove(hash, shift + BITS, key)?;
                (removed, child.collapse())
            }
            Child::Collision(c) => {
                if c.hash != hash {
                    return None;
                }
                let pos = c.items.iter().position(|a| a.key().borrow() == key)?;
                let bucket = P::make_mut(c);
                let removed = bucket.items.remove(pos);
                let lift = if bucket.items.len() == 1 {
                    bucket
                        .items
                        .pop()
                        .map(|item| Lift::Item(Hashed { hash, item }))
                } else {
                    None
                };
                (removed, lift)
            }
        };
        match lift {
            None => {}
            Some(Lift::Bucket(bucket)) => self.children[at] = bucket,
            Some(Lift::Item(item)) => {
                self.children.remove(at);
                self.nodemap ^= bit;
                self.items.insert(rank(self.datamap, bit), item);
                self.datamap |= bit;
            }
        }
        Some(removed)
    }
}
