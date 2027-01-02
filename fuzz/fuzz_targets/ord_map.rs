//! `OrdMap`: any sequence of calls on four maps leaves in each what a `BTreeMap` holds after the same
//! calls, in its order, and `diff` lists exactly the differences between two of them.
#![no_main]
use libfuzzer_sys::fuzz_target;
use perennial::{ordmap::DiffItem, OrdMap};
use std::ops::Bound::{Excluded, Included, Unbounded};

#[path = "../maps.rs"]
#[macro_use]
mod maps;
use maps::{Model, Op};

type Map = OrdMap<u16, u8>;

fn compare(map: &Map, model: &Model) {
    assert_eq!((map.len(), map.is_empty()), (model.len(), model.is_empty()));
    assert!(map.iter().eq(model.iter()), "the same entries, in order");
    assert!(map.iter().rev().eq(model.iter().rev()), "and backwards");
    assert_eq!(map.get_min().map(|e| (&e.0, &e.1)), model.first_key_value());
    assert_eq!(map.get_max().map(|e| (&e.0, &e.1)), model.last_key_value());
}

fn seek(map: &Map, model: &Model, a: u16, b: u16) {
    assert_eq!(map.get_key_value(&a), model.get_key_value(&a));
    assert_eq!(map.get_prev(&a), model.range(..=a).next_back());
    assert_eq!(map.get_next(&a), model.range(a..).next());
    let (a, b) = (a.min(b), a.max(b));
    assert!(map.range(a..b).eq(model.range(a..b)), "{a}..{b}");
    assert!(
        map.range(a..=b).rev().eq(model.range(a..=b).rev()),
        "{a}..={b}, backwards"
    );
    let (low, high) = ((Excluded(a), Included(b)), (Unbounded, Excluded(b)));
    assert!(map.range(low).eq(model.range(low)), "after {a}, to {b}");
    assert!(map.range(high).eq(model.range(high)), "before {b}");
}

/// Applies `a.diff(b)` to `a`, which must give `b`.
fn diff(maps: (&Map, &Map), models: (&Model, &Model)) {
    let mut from = models.0.clone();
    let mut last = None;
    for item in maps.0.diff(maps.1) {
        let key = match item {
            DiffItem::Add(k, v) => {
                assert_eq!(from.insert(*k, *v), None);
                *k
            }
            DiffItem::Remove(k, v) => {
                assert_eq!(from.remove(k), Some(*v));
                *k
            }
            DiffItem::Update { old, new } => {
                assert!(old.0 == new.0 && old.1 != new.1);
                assert_eq!(from.insert(*new.0, *new.1), Some(*old.1));
                *new.0
            }
        };
        assert!(last < Some(key), "ascending");
        last = Some(key);
    }
    assert!(from == *models.1, "the edits lead from one to the other");
}

fuzz_target!(|ops: Vec<(u8, Op)>| {
    let mut maps: [Map; 4] = Default::default();
    let mut models: [Model; 4] = Default::default();
    for (at, op) in ops.into_iter().take(48) {
        let at = usize::from(at) % 4;
        let (map, model) = (&mut maps[at], &mut models[at]);
        match op {
            Op::Range(a, b) => seek(map, model, a, b),
            Op::Split(k) => {
                let (below, found, above) = map.split_lookup(&k);
                assert_eq!(found, model.remove(&k));
                let upper = model.split_off(&k);
                compare(&below, model);
                *map = above;
                *model = upper;
            }
            Op::Take(n) => {
                *map = map.take(usize::from(n));
                *model = std::mem::take(model)
                    .into_iter()
                    .take(usize::from(n))
                    .collect();
            }
            Op::Skip(n) => {
                *map = map.skip(usize::from(n));
                *model = std::mem::take(model)
                    .into_iter()
                    .skip(usize::from(n))
                    .collect();
            }
            Op::Ends => {
                let (least, rest) = map.without_min_with_key();
                let (most, rest) = rest.without_max_with_key();
                assert_eq!((least, most), (model.pop_first(), model.pop_last()));
                *map = rest;
            }
            _ => {}
        }
        step!(maps, models, at, op);
        compare(&maps[at], &models[at]);
    }
    for (a, b) in [(0, 1), (1, 0), (2, 3), (3, 3)] {
        compare(&maps[a], &models[a]);
        assert_eq!(maps[a].cmp(&maps[b]), models[a].cmp(&models[b]));
        let inside = models[a].iter().all(|(k, v)| models[b].get(k) == Some(v));
        assert_eq!(maps[a].is_submap(&maps[b]), inside);
        diff((&maps[a], &maps[b]), (&models[a], &models[b]));
    }
});
