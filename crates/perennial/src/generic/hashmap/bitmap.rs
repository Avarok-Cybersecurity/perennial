//! The 32-bit occupancy bitmaps of a trie node: slot bits and ranks.

/// Bits of the hash consumed per trie level.
pub(crate) const BITS: u32 = 5;

/// The bitmap bit of the slot `hash` selects at `shift`.
#[inline]
pub(crate) fn bit(hash: u64, shift: u32) -> u32 {
    1 << ((hash >> shift) & 31)
}

/// The storage index of `bit` in a node whose occupied slots are `map`.
#[inline]
pub(crate) fn rank(map: u32, bit: u32) -> usize {
    (map & (bit - 1)).count_ones() as usize
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slot_bits_follow_five_hash_bits_per_level() {
        assert_eq!(bit(0b00011_00010, 0), 1 << 2);
        assert_eq!(bit(0b00011_00010, BITS), 1 << 3);
        assert_eq!(bit(u64::MAX, 60), 1 << 15);
    }

    #[test]
    fn rank_counts_lower_occupied_slots() {
        assert_eq!(rank(0, 1), 0);
        assert_eq!(rank(0b1011, 0b1000), 2);
        assert_eq!(rank(u32::MAX, 1 << 31), 31);
    }
}
