//! A branch's inline items: stored in arrival order, addressed by slot rank through a
//! rank → index table of 32 bytes held in two 128-bit words. Adding or removing an item
//! moves at most one item and shifts the table with word arithmetic, instead of shifting
//! every item behind it (a byte-wise shift compiles to a `memmove` call that cost more
//! than the rest of an insert).

use super::node::{Branch, Hashed};
use crate::shared_ptr::SharedPointerKind;

/// Rank → storage index of the inline items: byte `r` is the index of rank `r`. Only the
/// first `items.len()` bytes are meaningful. Shifts treat the bytes as two 128-bit
/// little-endian words.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Order([u8; 32]);

/// Masks selecting the first `n` bytes (0..=32) of the table, as (low, high) words.
#[inline]
fn low_bytes(n: usize) -> (u128, u128) {
    let mask = |b: usize| {
        if b >= 16 {
            u128::MAX
        } else {
            (1u128 << (8 * b)) - 1
        }
    };
    (mask(n), mask(n.saturating_sub(16)))
}

impl Order {
    /// The table of items stored in rank order.
    pub(crate) const IN_ORDER: Order = {
        let mut order = [0u8; 32];
        let mut i = 0;
        while i < 32 {
            order[i] = i as u8;
            i += 1;
        }
        Order(order)
    };

    /// The storage index of rank `rank`.
    #[inline]
    pub(crate) fn get(&self, rank: usize) -> usize {
        usize::from(self.0[rank])
    }

    #[inline]
    fn set(&mut self, rank: usize, index: usize) {
        self.0[rank] = index as u8;
    }

    #[inline]
    fn words(&self) -> (u128, u128) {
        let lo: [u8; 16] = core::array::from_fn(|i| self.0[i]);
        let hi: [u8; 16] = core::array::from_fn(|i| self.0[16 + i]);
        (u128::from_le_bytes(lo), u128::from_le_bytes(hi))
    }

    #[inline]
    fn store(&mut self, lo: u128, hi: u128) {
        self.0[..16].copy_from_slice(&lo.to_le_bytes());
        self.0[16..].copy_from_slice(&hi.to_le_bytes());
    }

    /// Moves the entries from `rank` on up one place and stores `index` at `rank`.
    #[inline]
    fn insert(&mut self, rank: usize, index: usize) {
        let (lo, hi) = self.words();
        let (keep_lo, keep_hi) = low_bytes(rank);
        let (up_lo, up_hi) = (lo << 8, (hi << 8) | (lo >> 120));
        self.store(
            (lo & keep_lo) | (up_lo & !keep_lo),
            (hi & keep_hi) | (up_hi & !keep_hi),
        );
        self.set(rank, index);
    }

    /// Moves the entries after `rank` down one place over it.
    #[inline]
    fn remove(&mut self, rank: usize) {
        let (lo, hi) = self.words();
        let (keep_lo, keep_hi) = low_bytes(rank);
        let (down_lo, down_hi) = ((lo >> 8) | (hi << 120), hi >> 8);
        self.store(
            (lo & keep_lo) | (down_lo & !keep_lo),
            (hi & keep_hi) | (down_hi & !keep_hi),
        );
    }

    /// The storage indexes of ranks `0..len`, in rank order.
    #[inline]
    pub(crate) fn ranks(&self, len: usize) -> &[u8] {
        &self.0[..len]
    }

    /// True when the first `len` entries are the identity.
    fn is_in_order(&self, len: usize) -> bool {
        self.0[..len] == Self::IN_ORDER.0[..len]
    }
}

impl<A, P: SharedPointerKind> Branch<A, P> {
    /// The item of slot rank `rank`.
    #[inline]
    pub(crate) fn item(&self, rank: usize) -> &Hashed<A> {
        &self.items[self.order.get(rank)]
    }

    /// The item of slot rank `rank`, mutably.
    #[inline]
    pub(crate) fn item_mut(&mut self, rank: usize) -> &mut Hashed<A> {
        &mut self.items[self.order.get(rank)]
    }

    /// Adds `item` as slot rank `rank` (the caller sets the datamap bit).
    #[inline]
    pub(crate) fn put_item(&mut self, rank: usize, item: Hashed<A>) {
        self.order.insert(rank, self.items.len());
        self.items.push(item);
    }

    /// Removes and returns the item of slot rank `rank` (the caller clears the bit). The
    /// last stored item moves into the hole, and its table entry follows it.
    pub(crate) fn take_item(&mut self, rank: usize) -> Hashed<A> {
        let at = self.order.get(rank);
        self.order.remove(rank);
        let last = self.items.len() - 1;
        if let Some(moved) = (0..last).find(|r| self.order.get(*r) == last) {
            self.order.set(moved, at);
        }
        self.items.swap_remove(at)
    }

    /// Stores the items in rank order (slot order at `shift`), so a slice walk over them
    /// visits them in the same order as [`item`](Self::item) by rank.
    pub(crate) fn sort_items(&mut self, shift: u32) {
        if !self.order.is_in_order(self.items.len()) {
            self.items.sort_unstable_by_key(|h| (h.hash >> shift) & 31);
            self.order = Order::IN_ORDER;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::node::Branch;
    use super::*;
    use crate::shared_ptr::RcK;
    use alloc::vec::Vec;

    fn h(hash: u64) -> Hashed<u64> {
        Hashed { hash, item: hash }
    }

    fn by_rank(b: &Branch<u64, RcK>) -> Vec<u64> {
        (0..b.items.len()).map(|r| b.item(r).item).collect()
    }

    #[test]
    fn put_and_take_keep_rank_order() {
        let mut b: Branch<u64, RcK> = Branch::empty();
        for (rank, v) in [(0, 5), (0, 1), (2, 9), (1, 3)] {
            b.put_item(rank, h(v));
        }
        assert_eq!(by_rank(&b), [1, 3, 5, 9]);
        assert_eq!(b.take_item(0).item, 1);
        assert_eq!(by_rank(&b), [3, 5, 9]);
        assert_eq!(b.take_item(2).item, 9);
        assert_eq!(by_rank(&b), [3, 5]);
        b.item_mut(1).item = 6;
        assert_eq!(by_rank(&b), [3, 6]);
    }

    #[test]
    fn table_shifts_match_byte_shifts() {
        let base: [u8; 32] = core::array::from_fn(|i| (i * 7 % 32) as u8);
        let table = |bytes: &[u8; 32]| {
            let mut o = Order::IN_ORDER;
            bytes
                .iter()
                .enumerate()
                .for_each(|(r, i)| o.set(r, usize::from(*i)));
            o
        };
        for rank in 0..32 {
            let mut up = base;
            up.copy_within(rank..31, rank + 1);
            up[rank] = 31;
            let mut ours = table(&base);
            ours.insert(rank, 31);
            assert_eq!(ours, table(&up), "insert at {rank}");
            let mut down = base;
            down.copy_within(rank + 1..32, rank);
            let mut ours = table(&base);
            ours.remove(rank);
            assert!(
                (0..31).all(|r| ours.get(r) == usize::from(down[r])),
                "remove at {rank}"
            );
        }
        assert!(Order::IN_ORDER.is_in_order(32) && !table(&base).is_in_order(2));
    }

    #[test]
    fn sorting_makes_storage_match_rank_order() {
        let mut b: Branch<u64, RcK> = Branch::empty();
        for (rank, v) in [(0, 7), (0, 2), (1, 4)] {
            b.put_item(rank, h(v));
        }
        b.sort_items(0);
        let stored: Vec<u64> = b.items.iter().map(|x| x.item).collect();
        assert_eq!(stored, by_rank(&b));
        assert_eq!(stored, [2, 4, 7]);
    }
}
