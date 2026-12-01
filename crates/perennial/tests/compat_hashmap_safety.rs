//! docs/design/04-safety.md and docs/spec/advisories.md: panicking user code on every
//! mutating method (drop-counted), clone-then-mutate independence (RUSTSEC-2023-0126
//! class), huge collections and changes right after shared structure.
#[path = "compat_hashmap_support.rs"]
mod support;

use std::collections::BTreeMap;
use std::panic::{catch_unwind, AssertUnwindSafe};
use support::*;

type Map = HashMap<Tracked, u32, Fixed>;
type MapOp = Box<dyn Fn(&mut Map)>;
type IntOp = Box<dyn Fn(&mut HashMap<u32, u32>)>;

fn build(n: u32) -> Map {
    let mut m = HashMap::with_hasher(Fixed);
    for k in 0..n {
        m.insert(Tracked::new(k), k);
    }
    m
}

fn keys(m: &Map) -> Vec<u32> {
    let mut v: Vec<u32> = m.keys().map(|t| t.key).collect();
    v.sort();
    v
}

fn set_trap(kind: usize, n: u32) {
    TRAPS.with(|t| {
        let mut t = t.borrow_mut();
        match kind {
            0 => t.0 = Some(n),
            1 => t.1 = Some(n),
            2 => t.2 = Some(n),
            _ => t.3 = Some(n),
        }
    });
}

/// Runs `op` on a map of `size` (and a shared clone of it) with trap `kind` armed after
/// `n` calls, for every `n` until the op completes without panicking. After each caught
/// panic both maps must be internally consistent; at the end nothing is dropped twice and
/// nothing leaks.
fn exercise(size: u32, kind: usize, op: &dyn Fn(&mut Map)) {
    for n in 0..400 {
        reset_traps();
        let mut m = build(size);
        let keep = m.clone();
        let before = keys(&keep);
        set_trap(kind, n);
        let caught = catch_unwind(AssertUnwindSafe(|| op(&mut m))).is_err();
        disarm();
        assert_eq!(m.iter().count(), m.len(), "kind {kind} n {n}");
        assert_eq!(
            keys(&keep),
            before,
            "the shared clone changed (kind {kind} n {n})"
        );
        drop((m, keep));
        assert_no_double_drop();
        assert_eq!(live(), 0, "leaked elements (kind {kind} n {n})");
        if !caught {
            return;
        }
    }
    panic!("op still panicking after 400 traps");
}

const KINDS: [usize; 3] = [0, 1, 2];

#[test]
fn panicking_user_code_in_every_mutating_method() {
    let ops: Vec<(&str, MapOp)> = vec![
        (
            "insert",
            Box::new(|m| {
                m.insert(Tracked::new(7), 70);
                m.insert(Tracked::new(1000), 1);
            }),
        ),
        (
            "remove",
            Box::new(|m| {
                let _ = m.remove(&Tracked::new(5));
            }),
        ),
        (
            "get_mut",
            Box::new(|m| {
                let _ = m.get_mut(&Tracked::new(3)).map(|v| *v += 1);
            }),
        ),
        (
            "entry",
            Box::new(|m| *m.entry(Tracked::new(2000)).or_insert(0) += 1),
        ),
        (
            "iter_mut",
            Box::new(|m| m.iter_mut().for_each(|(_, v)| *v += 1)),
        ),
        ("retain", Box::new(|m| m.retain(|k, _| k.key % 2 == 0))),
        ("union", Box::new(|m| *m = m.clone().union(build(20)))),
        (
            "intersection",
            Box::new(|m| *m = m.clone().intersection(build(10))),
        ),
        (
            "sym_diff",
            Box::new(|m| *m = m.clone().symmetric_difference(build(10))),
        ),
        (
            "complement",
            Box::new(|m| *m = m.clone().relative_complement(build(10))),
        ),
        ("update", Box::new(|m| *m = m.update(Tracked::new(3), 9))),
        ("without", Box::new(|m| *m = m.without(&Tracked::new(3)))),
        (
            "extend",
            Box::new(|m| m.extend((0..30).map(|k| (Tracked::new(k), k)))),
        ),
        (
            "into_iter",
            Box::new(|m| {
                let _ = m.clone().into_iter().count();
            }),
        ),
        ("clear", Box::new(|m| m.clear())),
    ];
    for (name, op) in &ops {
        for size in [5, 140] {
            for kind in KINDS {
                let r = catch_unwind(AssertUnwindSafe(|| exercise(size, kind, op.as_ref())));
                assert!(r.is_ok(), "{name}: size {size} trap kind {kind}");
            }
        }
    }
}

#[test]
fn panicking_drop_in_clear_remove_and_drop() {
    for size in [5u32, 140, 300] {
        for victim in [0, size / 2, size - 1] {
            let ops: [&dyn Fn(&mut Map); 3] = [
                &|m| m.clear(),
                &|m| {
                    let _ = m.remove(&Tracked::new(victim));
                },
                &|m| drop(std::mem::replace(m, HashMap::with_hasher(Fixed))),
            ];
            for (i, op) in ops.iter().enumerate() {
                reset_traps();
                let mut m = build(size);
                let shared = if i == 1 { Some(m.clone()) } else { None };
                set_trap(3, victim);
                let r = catch_unwind(AssertUnwindSafe(|| op(&mut m)));
                disarm();
                assert!(
                    r.is_err() || shared.is_some(),
                    "drop trap never fired (op {i})"
                );
                assert_eq!(m.iter().count(), m.len());
                drop((m, shared));
                assert_no_double_drop();
                assert_eq!(live(), 0, "op {i} leaked (size {size}, victim {victim})");
            }
        }
    }
}

#[test]
fn clone_then_mutate_is_independent() {
    let base: HashMap<u32, u32> = (0..500).map(|i| (i, i)).collect();
    let model: BTreeMap<u32, u32> = (0..500).map(|i| (i, i)).collect();
    let ops: Vec<IntOp> = vec![
        Box::new(|m| {
            let _ = m.insert(3, 99);
        }),
        Box::new(|m| {
            let _ = m.insert(9999, 1);
        }),
        Box::new(|m| {
            let _ = m.remove(&4);
        }),
        Box::new(|m| {
            let _ = m.get_mut(&5).map(|v| *v = 0);
        }),
        Box::new(|m| m.iter_mut().for_each(|(_, v)| *v += 1)),
        Box::new(|m| *m.entry(6).or_insert(0) += 1),
        Box::new(|m| m.retain(|k, _| k % 7 == 0)),
        Box::new(|m| m.clear()),
        Box::new(|m| m[&8] = 1),
    ];
    for op in &ops {
        let mut a = base.clone();
        let mut b = base.clone();
        op(&mut a);
        assert_eq!(sorted(&base), model.clone().into_iter().collect::<Vec<_>>());
        op(&mut b);
        assert_eq!(sorted(&a), sorted(&b));
    }
}

#[test]
fn huge_maps_drop_on_a_small_stack() {
    let worker = std::thread::Builder::new().stack_size(64 * 1024);
    let handle = worker.spawn(|| {
        let mut m: ArcHashMap<u64, u64> = ArcHashMap::new();
        for i in 0..1_000_000u64 {
            m.insert(i, i);
        }
        let s: ArcHashSet<u64> = m.keys().copied().collect();
        drop(m);
        drop(s);
    });
    handle.unwrap().join().unwrap();
}

#[test]
fn large_delete_and_iterate() {
    let mut m: HashMap<u64, u64> = (0..200_000u64).map(|i| (i, i)).collect();
    let snapshot = m.clone();
    for i in (0..200_000u64).filter(|i| i % 3 != 1) {
        assert_eq!(m.remove(&i), Some(i));
    }
    let mut left: Vec<u64> = m.keys().copied().collect();
    left.sort();
    assert_eq!(
        left,
        (0..200_000u64).filter(|i| i % 3 == 1).collect::<Vec<_>>()
    );
    assert_eq!(
        (snapshot.len(), snapshot.iter().count()),
        (200_000, 200_000)
    );
}

#[test]
fn change_right_after_shared_structure_is_seen() {
    let a: HashMap<u64, f64> = (0..100_000u64).map(|i| (i, 1.0)).collect();
    for k in [0u64, 31, 32, 1023, 99_999] {
        let b = a.update(k, 2.0);
        assert!(a != b && b != a, "edit at {k} missed");
        assert!(a == b.update(k, 1.0));
    }
    let nan = a.update(5, f64::NAN);
    assert!(nan != nan.clone());
}
