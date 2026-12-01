//! The element type of the advisory tests (docs/spec/advisories.md): every instance has its own
//! serial number, a per-thread ledger counts the drops of each serial, and switches make one
//! `Drop`, a later `Clone`, or a later `Ord::cmp`/`Hash::hash` panic. Sizes stay small so the
//! whole set runs under Miri in minutes.
#![allow(dead_code)]

use std::cell::{Cell, RefCell};
use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::hash::{Hash, Hasher};
use std::panic::{catch_unwind, AssertUnwindSafe};

thread_local! {
    static NEXT: Cell<u64> = const { Cell::new(0) };
    static DROPS: RefCell<BTreeMap<u64, u32>> = const { RefCell::new(BTreeMap::new()) };
    static DROP_PANICS_FOR: Cell<Option<i64>> = const { Cell::new(None) };
    static CLONES_LEFT: Cell<Option<usize>> = const { Cell::new(None) };
    static CMPS_LEFT: Cell<Option<usize>> = const { Cell::new(None) };
}

/// The number of elements a test builds: enough to need several nodes, small for Miri.
pub const N: i64 = if cfg!(miri) { 140 } else { 300 };

/// An element that records its drops and can be told to panic.
#[derive(Debug)]
pub struct E {
    pub key: i64,
    serial: u64,
}

impl E {
    pub fn new(key: i64) -> E {
        let serial = NEXT.with(|n| {
            let s = n.get();
            n.set(s + 1);
            s
        });
        E { key, serial }
    }
}

/// Counts one use of a budget; panics with `what` when the budget is spent.
fn spend(budget: &'static std::thread::LocalKey<Cell<Option<usize>>>, what: &str) {
    if let Some(left) = budget.with(Cell::get) {
        if left == 0 {
            budget.with(|b| b.set(None));
            panic!("{what} panics");
        }
        budget.with(|b| b.set(Some(left - 1)));
    }
}

impl Clone for E {
    fn clone(&self) -> E {
        spend(&CLONES_LEFT, "clone");
        E::new(self.key)
    }
}

impl Drop for E {
    fn drop(&mut self) {
        DROPS.with(|d| *d.borrow_mut().entry(self.serial).or_insert(0) += 1);
        if DROP_PANICS_FOR.with(Cell::get) == Some(self.key) {
            DROP_PANICS_FOR.with(|p| p.set(None));
            panic!("drop panics");
        }
    }
}

impl PartialEq for E {
    fn eq(&self, other: &E) -> bool {
        self.key == other.key
    }
}

impl Eq for E {}

impl PartialOrd for E {
    fn partial_cmp(&self, other: &E) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for E {
    fn cmp(&self, other: &E) -> Ordering {
        spend(&CMPS_LEFT, "cmp");
        self.key.cmp(&other.key)
    }
}

impl Hash for E {
    fn hash<H: Hasher>(&self, state: &mut H) {
        spend(&CMPS_LEFT, "hash");
        self.key.hash(state);
    }
}

/// The next drop of an element with `key` panics (once).
pub fn panic_on_drop_of(key: i64) {
    DROP_PANICS_FOR.with(|p| p.set(Some(key)));
}

/// The clone after the next `n` clones panics (once).
pub fn panic_after_clones(n: usize) {
    CLONES_LEFT.with(|c| c.set(Some(n)));
}

/// The comparison or hash after the next `n` panics (once).
pub fn panic_after_cmps(n: usize) {
    CMPS_LEFT.with(|c| c.set(Some(n)));
}

/// Clears the switches and the ledger before a probe.
pub fn reset() {
    DROP_PANICS_FOR.with(|p| p.set(None));
    CLONES_LEFT.with(|c| c.set(None));
    CMPS_LEFT.with(|c| c.set(None));
    DROPS.with(|d| d.borrow_mut().clear());
}

/// Runs `probe`, which must panic.
pub fn expect_panic(probe: impl FnOnce()) {
    let result = catch_unwind(AssertUnwindSafe(probe));
    clear_switches();
    assert!(result.is_err(), "the probe should panic");
}

/// Turns every panic switch off, keeping the ledger.
pub fn clear_switches() {
    DROP_PANICS_FOR.with(|p| p.set(None));
    CLONES_LEFT.with(|c| c.set(None));
    CMPS_LEFT.with(|c| c.set(None));
}

/// Asserts that no element was dropped twice since the last [`reset`].
pub fn assert_no_double_drop() {
    DROPS.with(|d| {
        let twice: Vec<u64> = d
            .borrow()
            .iter()
            .filter(|(_, n)| **n > 1)
            .map(|(s, _)| *s)
            .collect();
        assert!(twice.is_empty(), "dropped more than once: {twice:?}");
    });
}

/// `n` elements with keys `0..n`.
pub fn elements(n: i64) -> impl Iterator<Item = E> {
    (0..n).map(E::new)
}
