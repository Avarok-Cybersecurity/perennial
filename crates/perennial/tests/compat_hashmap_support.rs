//! Shared helpers for the HashMap / HashSet test files (included with `#[path]`).
#![allow(dead_code, missing_docs)]

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::hash::{BuildHasher, Hash, Hasher};

pub use perennial::generic::hashmap::GenericHashMap;
pub use perennial::generic::hashset::GenericHashSet;
pub use perennial::shared_ptr::{ArcK, RcK};
pub use std::collections::hash_map::RandomState;

/// The im-rc shape: `HashMap<K, V, S = RandomState>` on `Rc`.
pub type HashMap<K, V, S = RandomState> = GenericHashMap<K, V, S, RcK>;
/// The im shape on `Arc`.
pub type ArcHashMap<K, V, S = RandomState> = GenericHashMap<K, V, S, ArcK>;
/// The im-rc set shape.
pub type HashSet<A, S = RandomState> = GenericHashSet<A, S, RcK>;
/// The im set shape on `Arc`.
pub type ArcHashSet<A, S = RandomState> = GenericHashSet<A, S, ArcK>;

/// A map from literal pairs (test convenience).
pub fn map<K: Hash + Eq + Clone, V: Clone>(pairs: &[(K, V)]) -> HashMap<K, V> {
    pairs.iter().cloned().collect()
}

/// A set from literal elements.
pub fn set<A: Hash + Eq + Clone>(items: &[A]) -> HashSet<A> {
    items.iter().cloned().collect()
}

/// The map's contents in key order, for order-free comparison.
pub fn sorted<K: Ord + Clone, V: Clone, S, P>(m: &GenericHashMap<K, V, S, P>) -> Vec<(K, V)>
where
    P: perennial::shared_ptr::SharedPointerKind,
{
    let b: BTreeMap<K, V> = m.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
    b.into_iter().collect()
}

/// The set's elements in order.
pub fn sorted_set<A: Ord + Clone, S, P>(s: &GenericHashSet<A, S, P>) -> Vec<A>
where
    P: perennial::shared_ptr::SharedPointerKind,
{
    let mut v: Vec<A> = s.iter().cloned().collect();
    v.sort();
    v
}

/// Equal by the number only; the label tells which object was stored.
#[derive(Clone, Debug)]
pub struct T(pub i32, pub &'static str);
impl PartialEq for T {
    fn eq(&self, o: &T) -> bool {
        self.0 == o.0
    }
}
impl Eq for T {}
impl Hash for T {
    fn hash<H: Hasher>(&self, h: &mut H) {
        self.0.hash(h)
    }
}
impl PartialOrd for T {
    fn partial_cmp(&self, o: &T) -> Option<std::cmp::Ordering> {
        Some(self.cmp(o))
    }
}
impl Ord for T {
    fn cmp(&self, o: &T) -> std::cmp::Ordering {
        self.0.cmp(&o.0)
    }
}

/// A builder whose hashers all return the same value: every key collides.
#[derive(Clone, Default)]
pub struct Constant;
pub struct ConstantHasher;
impl Hasher for ConstantHasher {
    fn write(&mut self, _: &[u8]) {}
    fn finish(&self) -> u64 {
        42
    }
}
impl BuildHasher for Constant {
    type Hasher = ConstantHasher;
    fn build_hasher(&self) -> ConstantHasher {
        ConstantHasher
    }
}

/// A deterministic builder: hashes are reproducible across map instances.
#[derive(Clone, Default)]
pub struct Fixed;
pub struct FixedHasher(u64);
impl Hasher for FixedHasher {
    fn write(&mut self, bytes: &[u8]) {
        for b in bytes {
            self.0 = (self.0 ^ u64::from(*b)).wrapping_mul(0x100_0000_01b3);
        }
    }
    fn finish(&self) -> u64 {
        let z = self.0 ^ (self.0 >> 29);
        z.wrapping_mul(0xbf58_476d_1ce4_e5b9) ^ (z >> 32)
    }
}
impl BuildHasher for Fixed {
    type Hasher = FixedHasher;
    fn build_hasher(&self) -> FixedHasher {
        FixedHasher(0xcbf2_9ce4_8422_2325)
    }
}

/// A builder that keeps only the low `bits` bits plus three high bits: many full-hash
/// collisions, and hashes that differ only at bit 55 or above form deep chains.
#[derive(Clone)]
pub struct Narrow(pub u32);
pub struct NarrowHasher(FixedHasher, u32);
impl Hasher for NarrowHasher {
    fn write(&mut self, bytes: &[u8]) {
        self.0.write(bytes)
    }
    fn finish(&self) -> u64 {
        let h = self.0.finish();
        let mask = (1u64 << self.1) - 1;
        (h & mask) | (((h >> 32) & 7) << 55)
    }
}
impl BuildHasher for Narrow {
    type Hasher = NarrowHasher;
    fn build_hasher(&self) -> NarrowHasher {
        NarrowHasher(Fixed.build_hasher(), self.0)
    }
}

/// Panic switches: `(clones_left, hashes_left, eqs_left, panicking_drop_key)`.
pub type Traps = (Option<u32>, Option<u32>, Option<u32>, Option<u32>);

thread_local! {
    /// Drops per serial number of [`Tracked`] values.
    pub static DROPS: RefCell<BTreeMap<u64, u32>> = const { RefCell::new(BTreeMap::new()) };
    static NEXT: RefCell<u64> = const { RefCell::new(0) };
    static CREATED: RefCell<usize> = const { RefCell::new(0) };
    /// Panic switches: `(clones_left, hashes_left, eqs_left, panicking_drop_key)`.
    pub static TRAPS: RefCell<Traps> =
        const { RefCell::new((None, None, None, None)) };
}

fn countdown(slot: &mut Option<u32>, what: &str) {
    if let Some(n) = slot {
        if *n == 0 {
            *slot = None;
            panic!("trap: {what}");
        }
        *n -= 1;
    }
}

/// An element with a unique serial per instance and switchable panics.
pub struct Tracked {
    pub key: u32,
    serial: u64,
}
impl Tracked {
    pub fn new(key: u32) -> Self {
        let serial = NEXT.with(|n| {
            let mut n = n.borrow_mut();
            *n += 1;
            *n
        });
        CREATED.with(|c| *c.borrow_mut() += 1);
        Tracked { key, serial }
    }
}
impl Clone for Tracked {
    fn clone(&self) -> Self {
        TRAPS.with(|t| countdown(&mut t.borrow_mut().0, "clone"));
        Tracked::new(self.key)
    }
}
impl Hash for Tracked {
    fn hash<H: Hasher>(&self, h: &mut H) {
        TRAPS.with(|t| countdown(&mut t.borrow_mut().1, "hash"));
        self.key.hash(h)
    }
}
impl PartialEq for Tracked {
    fn eq(&self, o: &Self) -> bool {
        TRAPS.with(|t| countdown(&mut t.borrow_mut().2, "eq"));
        self.key == o.key
    }
}
impl Eq for Tracked {}
impl Drop for Tracked {
    fn drop(&mut self) {
        DROPS.with(|d| *d.borrow_mut().entry(self.serial).or_insert(0) += 1);
        let trap = TRAPS.with(|t| t.borrow().3);
        if trap == Some(self.key) && !std::thread::panicking() {
            TRAPS.with(|t| t.borrow_mut().3 = None);
            panic!("trap: drop");
        }
    }
}

/// Disarms every trap, keeping the drop records.
pub fn disarm() {
    TRAPS.with(|t| *t.borrow_mut() = (None, None, None, None));
}

/// Clears every trap and drop record.
pub fn reset_traps() {
    TRAPS.with(|t| *t.borrow_mut() = (None, None, None, None));
    DROPS.with(|d| d.borrow_mut().clear());
    CREATED.with(|c| *c.borrow_mut() = 0);
}

/// Asserts that no `Tracked` value was dropped more than once.
pub fn assert_no_double_drop() {
    DROPS.with(|d| {
        for (serial, n) in d.borrow().iter() {
            assert!(*n <= 1, "serial {serial} dropped {n} times");
        }
    });
}

/// `Tracked` values created since the last reset and not yet dropped.
pub fn live() -> usize {
    CREATED.with(|c| *c.borrow()) - DROPS.with(|d| d.borrow().len())
}
