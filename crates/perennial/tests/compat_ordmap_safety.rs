//! Panic safety (docs/design/04-safety.md, docs/spec/advisories.md): `Ord`,
//! `Clone` and `Drop` of keys and values panic on the n-th call during every
//! mutating method, on owned and on shared (cloned) maps and sets. Afterwards
//! the collection must still be valid, and at the end every instance must
//! have been dropped exactly once.

mod compat_ordmap_safety_support;
use compat_ordmap_safety_support::*;

use perennial::generic::ordmap::{Entry, GenericOrdMap};
use perennial::shared_ptr::RcK;

type Map = GenericOrdMap<E, E, RcK>;

fn map_of(n: u32) -> Map {
    (0..n).map(|k| (E::new(2 * k), E::new(k))).collect()
}

/// Length matches iteration, keys strictly ascend, values were not mixed up.
fn assert_valid(m: &Map, context: &str) {
    let keys: Vec<u32> = m.keys().map(|e| e.key).collect();
    assert_eq!(keys.len(), m.len(), "{context}: len");
    assert!(keys.windows(2).all(|w| w[0] < w[1]), "{context}: order");
    assert!(
        m.iter().all(|(k, v)| k.key == 2 * v.key || k.key % 2 == 1),
        "{context}: pairs"
    );
    assert_eq!(m.iter().rev().count(), m.len(), "{context}: reverse");
}

type MapOp = fn(&mut Map, u32);

/// Every mutating map method, applied to a map of `n` entries (keys 0, 2, ...).
/// Probes and results are bound to locals: a temporary whose `Drop` panics
/// would make rustc leak the statement's other temporaries, which would be a
/// harness artefact, not the map's behaviour.
fn map_ops() -> Vec<(&'static str, MapOp)> {
    vec![
        ("insert new", |m, n| {
            let old = m.insert(E::new(n | 1), E::new(n));
            drop(old);
        }),
        ("insert existing", |m, n| {
            let old = m.insert(E::new(n & !1), E::new(n / 2));
            drop(old);
        }),
        ("remove", |m, n| {
            let p = E::new(n & !1);
            let old = m.remove(&p);
            drop((old, p));
        }),
        ("remove absent", |m, n| {
            let p = E::new(n | 1);
            let old = m.remove(&p);
            drop((old, p));
        }),
        ("get_mut", |m, n| {
            let p = E::new(n & !1);
            if let Some(v) = m.get_mut(&p) {
                *v = E::new(n / 2);
            }
        }),
        ("entry", |m, n| {
            let v = m.entry(E::new(n | 1)).or_insert_with(|| E::new(n));
            assert_eq!(
                v.key, n,
                "odd keys are vacant, so the new value is returned"
            );
        }),
        ("without_min", |m, _| {
            let (v, rest) = m.without_min();
            *m = rest;
            drop(v);
        }),
        ("without_max", |m, _| {
            let (e, rest) = m.without_max_with_key();
            *m = rest;
            drop(e);
        }),
        ("split", |m, n| {
            let p = E::new(n & !1);
            let (l, r) = m.split(&p);
            *m = r;
            drop((l, p));
        }),
        ("take", |m, n| *m = m.take(n as usize / 2)),
        ("skip", |m, n| *m = m.skip(n as usize / 3)),
        ("union", |m, n| {
            let o = map_of(n / 4 + 1);
            *m = std::mem::take(m).union(o);
        }),
        ("intersection", |m, n| {
            let o = map_of(n / 2 + 1);
            *m = std::mem::take(m).intersection(o);
        }),
        ("sym diff", |m, n| {
            let o = map_of(n / 3);
            *m = std::mem::take(m).symmetric_difference(o);
        }),
        ("extend", |m, n| {
            m.extend((0..5).map(|i| (E::new(2 * (n + i)), E::new(n + i))))
        }),
        ("entry remove", |m, n| {
            if let Entry::Occupied(e) = m.entry(E::new(n & !1)) {
                let (k, v) = e.remove_entry();
                drop((k, v));
            }
            if let Entry::Occupied(e) = m.entry(E::new(0)) {
                let v = e.remove();
                drop(v);
            }
        }),
        ("relative complement", |m, n| {
            let o = map_of(n / 9);
            *m = std::mem::take(m).relative_complement(o);
        }),
        ("clear", |m, _| m.clear()),
        ("into_iter", |m, _| {
            let mut it = std::mem::take(m).into_iter();
            let last = it.next_back();
            let first = it.next();
            drop((first, last, it));
        }),
    ]
}

fn sizes() -> [u32; 4] {
    [5, 140, 300, 3000]
}

/// Calls per arm to try: every n for small maps, a spread for large ones.
fn budgets(n: u32) -> Vec<usize> {
    if n <= 300 {
        (0..64).collect()
    } else {
        (0..400).step_by(13).collect()
    }
}

fn scenario(n: u32, shared: bool, arm: Arm, name: &str, op: MapOp) {
    reset();
    {
        let mut m = map_of(n);
        let keep = shared.then(|| m.clone());
        let before = m.len();
        armed(arm, || op(&mut m, n));
        let ctx = format!("{name} n={n} shared={shared} {arm:?}");
        assert_valid(&m, &ctx);
        if let Some(k) = keep {
            assert_valid(&k, &ctx);
            assert_eq!(k.len(), before, "{ctx}: the clone changed");
        }
    }
    assert_all_dropped_once(&format!("{name} n={n} shared={shared} {arm:?}"));
}

#[test]
fn map_survives_panicking_ord() {
    for n in sizes() {
        for (name, op) in map_ops() {
            for b in budgets(n) {
                scenario(n, false, Arm::Cmp(b), name, op);
                scenario(n, true, Arm::Cmp(b), name, op);
            }
        }
    }
}

#[test]
fn map_survives_panicking_clone() {
    for n in sizes() {
        for (name, op) in map_ops() {
            for b in budgets(n) {
                scenario(n, false, Arm::Clone(b), name, op);
                scenario(n, true, Arm::Clone(b), name, op);
            }
        }
    }
}

#[test]
fn map_survives_panicking_drop() {
    for n in sizes() {
        for (name, op) in map_ops() {
            for key in [0, n - 1, n, 2 * n - 2] {
                scenario(n, false, Arm::Drop(key), name, op);
                scenario(n, true, Arm::Drop(key), name, op);
            }
        }
    }
}

#[test]
fn dropping_a_map_with_a_panicking_element_drops_the_rest() {
    for n in sizes() {
        for key in [0, n - 1, 2 * n - 2] {
            reset();
            let m = map_of(n);
            assert!(armed(Arm::Drop(key), move || drop(m)));
            assert_all_dropped_once(&format!("drop n={n} key={key}"));
        }
    }
}
