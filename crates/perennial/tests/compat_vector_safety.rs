//! Panic safety (docs/spec/advisories.md, docs/design/04-safety.md): element types whose
//! `Clone`, `Ord` or `Drop` panic on the n-th call, on every mutating method, on unique and
//! shared vectors. After each caught panic the vector must be consistent (`len` equals the
//! number of elements iteration yields, the tree invariants hold), and at the end every
//! element must have been dropped exactly once: no double drop, no leak.

mod compat_vector_common;
use compat_vector_common::*;

use std::cell::{Cell, RefCell};
use std::cmp::Ordering;
use std::collections::HashMap;

thread_local! {
    static NEXT: Cell<u64> = const { Cell::new(0) };
    static DROPS: RefCell<HashMap<u64, u32>> = RefCell::new(HashMap::new());
    static CLONE_BUDGET: Cell<Option<u32>> = const { Cell::new(None) };
    static CMP_BUDGET: Cell<Option<u32>> = const { Cell::new(None) };
    static PANIC_DROP: Cell<Option<i32>> = const { Cell::new(None) };
}

/// An element with a serial number per instance and switchable panics.
#[derive(Debug)]
struct E {
    id: u64,
    val: i32,
}

fn spend(budget: &'static std::thread::LocalKey<Cell<Option<u32>>>, what: &str) {
    budget.with(|b| match b.get() {
        Some(0) => {
            b.set(None);
            panic!("{what} panics")
        }
        Some(n) => b.set(Some(n - 1)),
        None => {}
    });
}

impl E {
    fn new(val: i32) -> E {
        let id = NEXT.with(|n| {
            n.set(n.get() + 1);
            n.get()
        });
        E { id, val }
    }
}

impl Clone for E {
    fn clone(&self) -> E {
        spend(&CLONE_BUDGET, "clone");
        E::new(self.val)
    }
}

impl Drop for E {
    fn drop(&mut self) {
        DROPS.with(|d| *d.borrow_mut().entry(self.id).or_insert(0) += 1);
        if PANIC_DROP.with(|p| p.get()) == Some(self.val) {
            PANIC_DROP.with(|p| p.set(None));
            panic!("drop panics");
        }
    }
}

impl PartialEq for E {
    fn eq(&self, o: &E) -> bool {
        self.val == o.val
    }
}
impl Eq for E {}
impl PartialOrd for E {
    fn partial_cmp(&self, o: &E) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}
impl Ord for E {
    fn cmp(&self, o: &E) -> Ordering {
        spend(&CMP_BUDGET, "cmp");
        o.val.cmp(&self.val)
    }
}

type Op<P> = fn(&mut GenericVector<E, P>);

fn ops<P: SharedPointerKind>() -> Vec<(&'static str, Op<P>)> {
    vec![
        ("push_back", |v| v.push_back(E::new(-1))),
        ("push_front", |v| v.push_front(E::new(-1))),
        ("pop_back", |v| drop(v.pop_back())),
        ("pop_front", |v| drop(v.pop_front())),
        ("insert", |v| v.insert(v.len() / 2, E::new(-1))),
        ("remove", |v| drop(v.remove(v.len() / 2))),
        ("set", |v| drop(v.set(v.len() / 3, E::new(-1)))),
        ("swap", |v| v.swap(0, v.len() - 1)),
        ("split_off", |v| drop(v.split_off(v.len() / 2))),
        ("append", |v| v.append(v.clone())),
        ("truncate", |v| v.truncate(1)),
        ("slice", |v| drop(v.slice(1..v.len() - 1))),
        ("retain", |v| v.retain(|e| e.val % 2 == 0)),
        ("sort", |v| v.sort()),
        ("insert_ord", |v| v.insert_ord(E::new(3))),
        ("iter_mut", |v| v.iter_mut().for_each(|e| e.val += 1)),
        ("focus_mut", |v| drop(v.focus_mut().set(1, E::new(-1)))),
        ("clear", |v| v.clear()),
        ("extend", |v| v.extend((0..70).map(E::new))),
        ("into_iter", |v| {
            std::mem::take(v).into_iter().rev().take(3).for_each(drop);
        }),
    ]
}

/// Runs `op` on a vector of `n` elements (and, when `shared`, on a clone of it) with one
/// switch armed, then checks consistency, drops everything and checks the drop counts.
fn run<P: SharedPointerKind>(
    n: i32,
    shared: bool,
    arm: &dyn Fn(),
    (name, op): (&str, Op<P>),
) -> bool {
    DROPS.with(|d| d.borrow_mut().clear());
    let created_before = NEXT.with(|c| c.get());
    let mut v: GenericVector<E, P> = (0..n).map(E::new).collect();
    let keep = shared.then(|| v.clone());
    arm();
    let cmp_armed = CMP_BUDGET.with(|b| b.get().is_some());
    let panicked = panic_msg(|| op(&mut v)) != "no panic";
    CLONE_BUDGET.with(|b| b.set(None));
    CMP_BUDGET.with(|b| b.set(None));
    PANIC_DROP.with(|p| p.set(None));
    for w in [Some(&v), keep.as_ref()].into_iter().flatten() {
        assert_eq!(w.len(), w.iter().count(), "len agrees with iteration");
        w.assert_invariants();
    }
    if name == "sort" && cmp_armed {
        assert_eq!(
            v.len(),
            n as usize,
            "a panicking comparator loses no element"
        );
    }
    if let Some(k) = &keep {
        assert_eq!(
            k.iter().map(|e| e.val).collect::<Vec<_>>(),
            (0..n).collect::<Vec<_>>()
        );
    }
    drop((v, keep));
    let created = NEXT.with(|c| c.get()) - created_before;
    DROPS.with(|d| {
        let d = d.borrow();
        assert!(d.values().all(|&c| c == 1), "an element was dropped twice");
        assert_eq!(
            d.len() as u64,
            created,
            "every element dropped once (no leak)"
        );
    });
    panicked
}

fn sweep<P: SharedPointerKind>() {
    let mut panics = [0; 3];
    for op in ops::<P>() {
        for n in [5, 140, 300] {
            for shared in [false, true] {
                for k in 0..400 {
                    let arm = || CLONE_BUDGET.with(|b| b.set(Some(k)));
                    if !run::<P>(n, shared, &arm, op) {
                        break;
                    }
                    panics[0] += 1;
                }
                for k in 0..4000 {
                    let arm = || CMP_BUDGET.with(|b| b.set(Some(k)));
                    if !run::<P>(n, shared, &arm, op) {
                        break;
                    }
                    panics[1] += 1;
                }
                for victim in [0, 1, 63, 64, 127, 128, n / 2, n - 1] {
                    let arm = || PANIC_DROP.with(|p| p.set(Some(victim)));
                    panics[2] += usize::from(run::<P>(n, shared, &arm, op));
                }
            }
        }
    }
    assert!(
        panics.iter().all(|&p| p > 100),
        "every switch fired: {panics:?}"
    );
}

#[test]
fn panicking_element_types_rc() {
    sweep::<RcK>();
}

#[test]
fn panicking_element_types_arc() {
    sweep::<ArcK>();
}
