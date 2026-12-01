//! A branch's children: one entry per child, in slot order. A branch with all 32
//! children holds the child of slot `i` at index `i`, so for it the index is the slot
//! number itself and needs no popcount; otherwise the index is the popcount rank.
//!
//! Only the write paths use the shortcut. A lookup computing both indexes and selecting
//! one waits for the popcount anyway, and measured slower than the plain rank.

use super::bitmap::rank;
use super::node::{Branch, Child};
use crate::shared_ptr::SharedPointerKind;

/// Children of a full branch.
const SLOTS: usize = 32;

impl<A, P: SharedPointerKind> Branch<A, P> {
    /// The index in `children` of the slot bit `bit`.
    #[inline]
    fn child_index(&self, bit: u32) -> usize {
        if self.children.len() == SLOTS {
            bit.trailing_zeros() as usize
        } else {
            rank(self.nodemap, bit)
        }
    }

    /// The child of the occupied slot bit `bit`, mutably.
    #[inline]
    pub(crate) fn child_mut(&mut self, bit: u32) -> &mut Child<A, P> {
        let at = self.child_index(bit);
        &mut self.children[at]
    }

    /// Stores `child` for the unoccupied slot bit `bit`.
    pub(crate) fn put_child(&mut self, bit: u32, child: Child<A, P>) {
        self.children.insert(rank(self.nodemap, bit), child);
        self.nodemap |= bit;
    }

    /// Removes and returns the child of the occupied slot bit `bit`.
    pub(crate) fn take_child(&mut self, bit: u32) -> Child<A, P> {
        let at = self.child_index(bit);
        self.nodemap &= !bit;
        self.children.remove(at)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::generic::hashmap::node::Collision;
    use crate::generic::hashmap::trie::Trie;
    use crate::shared_ptr::{RcK, SharedPointerKind};
    use alloc::collections::BTreeMap;
    use alloc::vec;
    use alloc::vec::Vec;

    type B = Branch<(u64, u64), RcK>;

    /// A bucket child naming the slot it was stored for.
    fn tagged(slot: u64) -> Child<(u64, u64), RcK> {
        let items = vec![(slot, 0), (slot, 1)];
        Child::Collision(RcK::new(Collision { hash: slot, items }))
    }

    fn tag(child: &Child<(u64, u64), RcK>) -> u64 {
        match child {
            Child::Collision(c) => c.hash,
            Child::Branch(_) => u64::MAX,
        }
    }

    #[test]
    fn every_child_is_found_at_its_slot_while_filling_and_emptying() {
        let order: Vec<u32> = (0..32).map(|i| (i * 13 + 5) % 32).collect();
        let mut b = B::empty();
        for (n, &slot) in order.iter().enumerate() {
            b.put_child(1 << slot, tagged(u64::from(slot)));
            for &s in &order[..=n] {
                assert_eq!(
                    tag(b.child_mut(1 << s)),
                    u64::from(s),
                    "slot {s} of {}",
                    n + 1
                );
            }
        }
        for (n, &slot) in order.iter().enumerate().rev() {
            assert_eq!(tag(&b.take_child(1 << slot)), u64::from(slot));
            for &s in &order[..n] {
                assert_eq!(tag(b.child_mut(1 << s)), u64::from(s), "slot {s} of {n}");
            }
        }
        assert!(b.children.is_empty() && b.nodemap == 0);
    }

    /// Every branch below `b` keeps one child per nodemap bit, one item per datamap bit.
    fn check(b: &B) -> usize {
        assert_eq!(b.datamap & b.nodemap, 0);
        assert_eq!(b.children.len(), b.nodemap.count_ones() as usize);
        assert_eq!(b.items.len(), b.datamap.count_ones() as usize);
        let below = b.children.iter().map(|c| match c {
            Child::Branch(sub) => check(sub),
            Child::Collision(c) => c.items.len(),
        });
        b.items.len() + below.sum::<usize>()
    }

    /// A hash shared by keys `3k`, `3k + 1` and `3k + 2`, so collision buckets form.
    fn hash(key: u64) -> u64 {
        let mut z = (key / 3).wrapping_add(0x9e37_79b9_7f4a_7c15);
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    #[test]
    fn random_inserts_and_removes_keep_the_shape_and_the_contents() {
        let mut trie: Trie<(u64, u64), RcK> = Trie::new();
        let mut model = BTreeMap::new();
        let mut x = 0x2545_f491_4f6c_dd1du64;
        for step in 0..20_000u64 {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            let key = x % 3_000;
            // A live copy makes every write unshare its path first.
            let _shared = trie.clone();
            if x & (1 << 40) == 0 {
                let old = trie.insert(hash(key), (key, step), true).map(|(_, v)| v);
                assert_eq!(old, model.insert(key, step));
            } else {
                let old = trie.remove(hash(key), &key).map(|(_, v)| v);
                assert_eq!(old, model.remove(&key));
            }
            assert_eq!(trie.size, model.len());
            if step % 97 == 0 {
                let counted = trie.root.as_deref().map_or(0, check);
                assert_eq!(counted, model.len(), "step {step}");
                assert!(model
                    .iter()
                    .all(|(k, v)| trie.get(hash(*k), k) == Some(&(*k, *v))));
            }
        }
    }
}
