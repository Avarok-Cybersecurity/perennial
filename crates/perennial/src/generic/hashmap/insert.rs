//! Insertion into a branch. All user code (`Eq`) runs before the node is changed, so a
//! panic leaves the trie exactly as it was.

use alloc::vec;
use alloc::vec::Vec;
use core::mem;

use super::bitmap::{bit, rank, BITS};
use super::node::{Branch, Child, Collision, HashItem, Hashed};
use crate::shared_ptr::SharedPointerKind;

/// What already occupies the slot a new item lands in, when the two must be split apart.
enum Occupant<A, P: SharedPointerKind> {
    Item(Hashed<A>),
    Bucket(u64, Child<A, P>),
}

impl<A, P: SharedPointerKind> Occupant<A, P> {
    fn hash(&self) -> u64 {
        match self {
            Occupant::Item(h) => h.hash,
            Occupant::Bucket(hash, _) => *hash,
        }
    }
}

/// A branch at `shift` holding `old` and `new`, whose full hashes differ.
fn fork<A, P: SharedPointerKind>(shift: u32, old: Occupant<A, P>, new: Hashed<A>) -> Branch<A, P> {
    let (old_bit, new_bit) = (bit(old.hash(), shift), bit(new.hash, shift));
    if old_bit == new_bit {
        let child = Child::Branch(P::new(fork(shift + BITS, old, new)));
        return Branch {
            datamap: 0,
            nodemap: old_bit,
            items: Vec::new(),
            children: vec![child],
        };
    }
    match old {
        Occupant::Item(old) => {
            let items = if old_bit < new_bit {
                vec![old, new]
            } else {
                vec![new, old]
            };
            Branch {
                datamap: old_bit | new_bit,
                nodemap: 0,
                items,
                children: Vec::new(),
            }
        }
        Occupant::Bucket(_, child) => Branch {
            datamap: new_bit,
            nodemap: old_bit,
            items: vec![new],
            children: vec![child],
        },
    }
}

/// Puts `item` in a bucket of equal hashes; see [`Branch::insert`] for the result.
fn insert_bucket<A: HashItem>(bucket: &mut Collision<A>, item: A, replace: bool) -> Option<A> {
    match bucket.items.iter().position(|a| a.key() == item.key()) {
        Some(at) if replace => Some(mem::replace(&mut bucket.items[at], item)),
        Some(_) => Some(item),
        None => {
            bucket.items.push(item);
            None
        }
    }
}

impl<A: HashItem + Clone, P: SharedPointerKind> Branch<A, P> {
    /// Inserts `item` (hashed to `hash`) below this branch at `shift`.
    ///
    /// Returns `None` when the key was new. When the key was present, returns the stored
    /// item after replacing it with `item` if `replace`, or else returns `item` unused.
    pub(crate) fn insert(&mut self, hash: u64, shift: u32, item: A, replace: bool) -> Option<A> {
        let bit = bit(hash, shift);
        if self.datamap & bit != 0 {
            let at = rank(self.datamap, bit);
            let slot = &mut self.items[at];
            if slot.hash == hash && slot.item.key() == item.key() {
                return Some(if replace {
                    mem::replace(&mut slot.item, item)
                } else {
                    item
                });
            }
            let old = self.items.remove(at);
            self.datamap ^= bit;
            let child = if old.hash == hash {
                let items = vec![old.item, item];
                Child::Collision(P::new(Collision { hash, items }))
            } else {
                let new = Hashed { hash, item };
                Child::Branch(P::new(fork(shift + BITS, Occupant::Item(old), new)))
            };
            self.children.insert(rank(self.nodemap, bit), child);
            self.nodemap |= bit;
            return None;
        }
        if self.nodemap & bit == 0 {
            self.items
                .insert(rank(self.datamap, bit), Hashed { hash, item });
            self.datamap |= bit;
            return None;
        }
        let at = rank(self.nodemap, bit);
        let bucket_hash = match &mut self.children[at] {
            Child::Branch(b) => return P::make_mut(b).insert(hash, shift + BITS, item, replace),
            Child::Collision(c) if c.hash == hash => {
                return insert_bucket(P::make_mut(c), item, replace)
            }
            Child::Collision(c) => c.hash,
        };
        let bucket = self.children.remove(at);
        let new = Hashed { hash, item };
        let pushed = fork(shift + BITS, Occupant::Bucket(bucket_hash, bucket), new);
        self.children.insert(at, Child::Branch(P::new(pushed)));
        None
    }
}
