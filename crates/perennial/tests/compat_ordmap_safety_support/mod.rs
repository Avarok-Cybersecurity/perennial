//! An instrumented element for panic-safety tests: every instance has a
//! serial number, drops are counted per serial, and `Clone`, `Ord::cmp` and
//! `Drop` can be armed to panic.
#![allow(dead_code)]

use std::cell::{Cell, RefCell};
use std::cmp::Ordering;
use std::collections::HashMap;
use std::panic::{catch_unwind, AssertUnwindSafe};

thread_local! {
    static DROPS: RefCell<HashMap<u64, u32>> = RefCell::new(HashMap::new());
    static NEXT: Cell<u64> = const { Cell::new(0) };
    static CMP_LEFT: Cell<Option<usize>> = const { Cell::new(None) };
    static CLONE_LEFT: Cell<Option<usize>> = const { Cell::new(None) };
    static DROP_PANIC_KEY: Cell<Option<u32>> = const { Cell::new(None) };
}

/// The instrumented element.
#[derive(Debug)]
pub struct E {
    pub key: u32,
    serial: u64,
}

impl E {
    pub fn new(key: u32) -> E {
        let serial = NEXT.with(|n| {
            let s = n.get();
            n.set(s + 1);
            s
        });
        DROPS.with(|d| d.borrow_mut().insert(serial, 0));
        E { key, serial }
    }
}

/// Counts one use of an armed budget; panics when it runs out.
fn spend(budget: &'static std::thread::LocalKey<Cell<Option<usize>>>, what: &str) {
    budget.with(|b| match b.get() {
        Some(0) => {
            b.set(None);
            panic!("armed {what} panic");
        }
        Some(n) => b.set(Some(n - 1)),
        None => {}
    });
}

impl Clone for E {
    fn clone(&self) -> E {
        spend(&CLONE_LEFT, "clone");
        E::new(self.key)
    }
}

impl PartialEq for E {
    fn eq(&self, other: &E) -> bool {
        self.cmp(other) == Ordering::Equal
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
        spend(&CMP_LEFT, "cmp");
        self.key.cmp(&other.key)
    }
}

impl Drop for E {
    fn drop(&mut self) {
        DROPS.with(|d| *d.borrow_mut().entry(self.serial).or_insert(0) += 1);
        if DROP_PANIC_KEY.with(|k| k.get()) == Some(self.key) && !std::thread::panicking() {
            DROP_PANIC_KEY.with(|k| k.set(None));
            panic!("armed drop panic");
        }
    }
}

/// Which switch to arm before an operation.
#[derive(Debug, Clone, Copy)]
pub enum Arm {
    Cmp(usize),
    Clone(usize),
    Drop(u32),
}

/// Runs `f` with the switch armed, catching the panic; disarms afterwards.
/// Returns true when `f` panicked.
pub fn armed<F: FnOnce()>(arm: Arm, f: F) -> bool {
    match arm {
        Arm::Cmp(n) => CMP_LEFT.with(|c| c.set(Some(n))),
        Arm::Clone(n) => CLONE_LEFT.with(|c| c.set(Some(n))),
        Arm::Drop(k) => DROP_PANIC_KEY.with(|c| c.set(Some(k))),
    }
    let panicked = catch_unwind(AssertUnwindSafe(f)).is_err();
    CMP_LEFT.with(|c| c.set(None));
    CLONE_LEFT.with(|c| c.set(None));
    DROP_PANIC_KEY.with(|c| c.set(None));
    panicked
}

/// Forgets all recorded instances (start of a scenario).
pub fn reset() {
    DROPS.with(|d| d.borrow_mut().clear());
}

/// Asserts that no instance was dropped twice and none is still alive.
pub fn assert_all_dropped_once(context: &str) {
    DROPS.with(|d| {
        let d = d.borrow();
        let twice: Vec<_> = d.iter().filter(|(_, n)| **n > 1).collect();
        let alive = d.values().filter(|n| **n == 0).count();
        assert!(twice.is_empty(), "{context}: dropped twice: {twice:?}");
        assert_eq!(alive, 0, "{context}: {alive} instances leaked");
    });
}
