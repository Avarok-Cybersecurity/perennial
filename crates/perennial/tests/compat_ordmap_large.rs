//! Large collections and shared structure: dropping millions of entries on a
//! small stack, deleting from and iterating large trees, diffs right after
//! shared runs (the imbl 7.0.2 fix), and clone-then-mutate independence for
//! every mutating method (the RUSTSEC-2023-0126 class).

use std::collections::BTreeMap;

use perennial::generic::ordmap::GenericOrdMap;
use perennial::generic::ordset::GenericOrdSet;
use perennial::shared_ptr::{ArcK, RcK};

type Map = GenericOrdMap<u32, u32, ArcK>;

/// A deterministic permutation of `0..n` (multiplicative step coprime to n).
fn shuffled(n: u32) -> impl Iterator<Item = u32> {
    let step = 7_919u64;
    (0..u64::from(n)).map(move |i| ((i * step) % u64::from(n)) as u32)
}

fn on_small_stack<F: FnOnce() + Send + 'static>(f: F) {
    std::thread::Builder::new()
        .stack_size(64 * 1024)
        .spawn(f)
        .expect("spawn a small-stack thread")
        .join()
        .expect("the small-stack thread finished");
}

#[test]
fn ten_million_entries_drop_on_a_small_stack() {
    on_small_stack(|| {
        let m: GenericOrdMap<u32, u32, RcK> = (0..10_000_000u32).map(|k| (k, k)).collect();
        assert_eq!(m.len(), 10_000_000);
        let half = m.clone();
        drop(m);
        assert_eq!(half.get_max(), Some(&(9_999_999, 9_999_999)));
        let s: GenericOrdSet<u32, ArcK> = half.keys().copied().collect();
        drop(half);
        drop(s);
    });
}

#[test]
fn a_million_inserts_and_removes_on_a_small_stack() {
    on_small_stack(|| {
        let mut m = Map::new();
        for k in shuffled(1_000_000) {
            m.insert(k, k);
        }
        assert!(m.keys().copied().eq(0..1_000_000));
        for k in shuffled(1_000_000).filter(|k| k % 3 != 0) {
            assert_eq!(m.remove(&k), Some(k));
        }
        assert!(m.keys().copied().eq((0..1_000_000).filter(|k| k % 3 == 0)));
    });
}

#[test]
fn deleting_from_a_large_map_keeps_iteration_exact() {
    let n = 200_000;
    let mut m: Map = (0..n).map(|k| (k, k)).collect();
    let mut model: BTreeMap<u32, u32> = (0..n).map(|k| (k, k)).collect();
    for (i, k) in shuffled(n).enumerate() {
        assert_eq!(m.remove(&k), model.remove(&k));
        if i % 9_973 == 0 {
            assert!(m.iter().eq(model.iter()), "forward after {i} removals");
            assert!(
                m.iter().rev().eq(model.iter().rev()),
                "backward after {i} removals"
            );
            let (lo, hi) = (k / 2, k / 2 + 5_000);
            assert!(
                m.range(lo..hi).eq(model.range(lo..hi)),
                "range after {i} removals"
            );
            assert_eq!(m.range(lo..hi).len(), model.range(lo..hi).count());
        }
    }
    assert!(m.is_empty());
}

fn model_diff(a: &Map, b: &Map) -> Vec<String> {
    let (a, b): (BTreeMap<_, _>, BTreeMap<_, _>) = (a.iter().collect(), b.iter().collect());
    let keys: std::collections::BTreeSet<_> = a.keys().chain(b.keys()).collect();
    keys.into_iter()
        .filter_map(|k| match (a.get(k), b.get(k)) {
            (Some(x), None) => Some(format!("Remove({k}, {x})")),
            (None, Some(y)) => Some(format!("Add({k}, {y})")),
            (Some(x), Some(y)) if x != y => {
                Some(format!("Update {{ old: ({k}, {x}), new: ({k}, {y}) }}"))
            }
            _ => None,
        })
        .collect()
}

#[test]
fn diff_does_not_miss_edits_after_shared_runs() {
    let base: Map = (0..100_000u32).map(|k| (k * 2, k)).collect();
    // Edits next to leaf and branch boundaries, after long shared runs, at the
    // ends, and of every kind.
    let edits: [&dyn Fn(&mut Map); 6] = [
        &|m| {
            m.insert(0, 7);
        },
        &|m| {
            m.insert(199_998, 7);
        },
        &|m| {
            for i in 0..40 {
                m.insert(i * 4_097 * 2 + 1, i);
            }
        },
        &|m| {
            for i in 0..40 {
                m.remove(&(i * 2_048 * 2));
            }
        },
        &|m| {
            for k in 60_000..61_000 {
                m.remove(&(k * 2));
            }
        },
        &|m| {
            for i in 0..200 {
                m.insert(i * 997 * 2, 0);
            }
        },
    ];
    for (i, edit) in edits.iter().enumerate() {
        let mut other = base.clone();
        edit(&mut other);
        let got: Vec<String> = base.diff(&other).map(|d| format!("{d:?}")).collect();
        assert_eq!(got, model_diff(&base, &other), "edit {i}");
        let back: Vec<String> = other.diff(&base).map(|d| format!("{d:?}")).collect();
        assert_eq!(back, model_diff(&other, &base), "edit {i}, reversed");
        assert_eq!(
            base == other,
            got.is_empty(),
            "edit {i}: == agrees with diff"
        );
    }
    let rebuilt: Map = base.iter().map(|(k, v)| (*k, *v)).collect();
    assert_eq!(
        base.diff(&rebuilt).count(),
        0,
        "no shared nodes, equal contents"
    );
}

#[test]
fn a_clone_is_independent_of_every_mutating_method() {
    type Edit = fn(&mut Map);
    let edits: [(&str, Edit); 12] = [
        ("insert", |m| {
            m.insert(5, 0);
        }),
        ("insert new", |m| {
            m.insert(1_000_001, 0);
        }),
        ("remove", |m| {
            m.remove(&10);
        }),
        ("get_mut", |m| *m.get_mut(&20).unwrap() = 0),
        ("get_prev_mut", |m| *m.get_prev_mut(&31).unwrap().1 = 0),
        ("get_next_mut", |m| *m.get_next_mut(&31).unwrap().1 = 0),
        ("index_mut", |m| m[&40] = 0),
        ("entry", |m| *m.entry(50).or_insert(1) = 0),
        ("extend", |m| m.extend((0..3000u32).map(|k| (k * 7, 0u32)))),
        ("clear", |m| m.clear()),
        ("pop via without_min", |m| *m = m.without_min().1),
        ("union", |m| {
            *m = std::mem::take(m).union((0..900u32).map(|k| (k, 0u32)).collect())
        }),
    ];
    let original: Map = (0..60_000u32).map(|k| (k, k + 1)).collect();
    let model: Vec<(u32, u32)> = (0..60_000).map(|k| (k, k + 1)).collect();
    for (name, edit) in edits {
        let mut copy = original.clone();
        edit(&mut copy);
        assert!(
            original
                .iter()
                .map(|(k, v)| (*k, *v))
                .eq(model.iter().copied()),
            "{name}"
        );
        let edited = copy.clone();
        edit(&mut copy);
        assert!(
            original
                .iter()
                .map(|(k, v)| (*k, *v))
                .eq(model.iter().copied()),
            "{name}, twice"
        );
        assert!(
            edited.len() <= 63_000,
            "{name}: an earlier clone of the copy stays put"
        );
    }
    let mut set: GenericOrdSet<String, RcK> = (0..11).map(|x| x.to_string()).collect();
    let keep = set.clone();
    set.insert("z".into());
    set.remove("3");
    assert_eq!((keep.len(), keep.contains("3"), set.len()), (11, true, 11));
}
