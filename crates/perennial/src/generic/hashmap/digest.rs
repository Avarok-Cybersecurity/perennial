//! An order-independent digest of a collection's entries, so `Hash` agrees with `Eq`:
//! equal maps and sets hash equally whatever their hasher instances or iteration orders.
//!
//! Each entry is digested with a fixed-key hasher (independent of the map's own hasher),
//! and the digests are combined with commutative operations.

use core::hash::{Hash, Hasher};

const MUL: u64 = 0x9e37_79b9_7f4a_7c15;

/// A deterministic 64-bit hasher with a fixed key (the splitmix64 finaliser per word).
struct EntryHasher(u64);

fn mix(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

impl Hasher for EntryHasher {
    fn write(&mut self, bytes: &[u8]) {
        let mut chunks = bytes.chunks_exact(8);
        for chunk in &mut chunks {
            let mut word = [0u8; 8];
            word.copy_from_slice(chunk);
            self.write_u64(u64::from_le_bytes(word));
        }
        let rest = chunks.remainder();
        let mut word = [0u8; 8];
        word[..rest.len()].copy_from_slice(rest);
        self.write_u64(u64::from_le_bytes(word) ^ ((rest.len() as u64) << 59));
    }

    fn write_u64(&mut self, word: u64) {
        self.0 = mix(self.0.rotate_left(23) ^ word).wrapping_add(MUL);
    }

    fn write_u8(&mut self, n: u8) {
        self.write_u64(u64::from(n));
    }

    fn write_u32(&mut self, n: u32) {
        self.write_u64(u64::from(n));
    }

    fn write_usize(&mut self, n: usize) {
        self.write_u64(n as u64);
    }

    fn finish(&self) -> u64 {
        mix(self.0)
    }
}

/// Feeds `len` and a commutative combination of every entry's digest into `state`.
pub(crate) fn hash_unordered<T, I, H>(len: usize, entries: I, state: &mut H)
where
    T: Hash,
    I: Iterator<Item = T>,
    H: Hasher,
{
    let (mut sum, mut xor) = (0u64, 0u64);
    for entry in entries {
        let mut hasher = EntryHasher(MUL);
        entry.hash(&mut hasher);
        let digest = hasher.finish();
        sum = sum.wrapping_add(digest);
        xor ^= mix(digest);
    }
    state.write_usize(len);
    state.write_u64(sum);
    state.write_u64(xor);
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Recorder(alloc::vec::Vec<u64>);
    impl Hasher for Recorder {
        fn write(&mut self, _: &[u8]) {
            self.0.push(u64::MAX);
        }
        fn write_u64(&mut self, n: u64) {
            self.0.push(n);
        }
        fn write_usize(&mut self, n: usize) {
            self.0.push(n as u64);
        }
        fn finish(&self) -> u64 {
            0
        }
    }

    fn digest(entries: &[(u32, &str)]) -> alloc::vec::Vec<u64> {
        let mut r = Recorder(alloc::vec::Vec::new());
        hash_unordered(entries.len(), entries.iter(), &mut r);
        r.0
    }

    #[test]
    fn order_does_not_change_the_digest() {
        assert_eq!(digest(&[(1, "a"), (2, "b")]), digest(&[(2, "b"), (1, "a")]));
    }

    #[test]
    fn contents_change_the_digest() {
        assert_ne!(digest(&[(1, "a"), (2, "b")]), digest(&[(1, "b"), (2, "a")]));
        assert_ne!(digest(&[(1, "a")]), digest(&[(1, "a"), (1, "a")]));
    }
}
