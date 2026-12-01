//! Operation vocabulary and the `BTreeMap` model for differential_ordmap.rs.
#![allow(dead_code)]

use std::collections::BTreeMap;

use proptest::prelude::*;

pub type K = u16;
pub type Model = BTreeMap<K, i32>;

#[derive(Debug, Clone)]
pub enum Op {
    Insert(K, i32),
    Run(K, u16),
    Remove(K),
    Probe(K),
    Range(K, K),
    PopEnds,
    Split(K),
    Slice(u16),
    Snapshot,
    Restore(usize),
    Diff(usize),
    Compare(usize),
    Algebra(u8, Vec<(K, i32)>),
    Entry(K, i32),
}

pub fn op() -> impl Strategy<Value = Op> {
    let k = || 0..6000u16;
    prop_oneof![
        6 => (k(), any::<i32>()).prop_map(|(k, v)| Op::Insert(k, v)),
        1 => (k(), 1..2500u16).prop_map(|(k, n)| Op::Run(k, n)),
        4 => k().prop_map(Op::Remove),
        3 => k().prop_map(Op::Probe),
        2 => (k(), k()).prop_map(|(a, b)| Op::Range(a, b)),
        1 => Just(Op::PopEnds),
        1 => k().prop_map(Op::Split),
        1 => (0..4000u16).prop_map(Op::Slice),
        2 => Just(Op::Snapshot),
        1 => (0..8usize).prop_map(Op::Restore),
        2 => (0..8usize).prop_map(Op::Diff),
        1 => (0..8usize).prop_map(Op::Compare),
        1 => (0..4u8, prop::collection::vec((k(), any::<i32>()), 0..80)).prop_map(|(w, v)| Op::Algebra(w, v)),
        2 => (k(), any::<i32>()).prop_map(|(k, v)| Op::Entry(k, v)),
    ]
}

pub fn d<T: std::fmt::Debug>(t: T) -> String {
    format!("{t:?}")
}

/// What the model says each op observes, and the model after it.
pub fn model_step(m: &mut Model, snaps: &mut Vec<Model>, op: &Op) -> Vec<String> {
    match op {
        Op::Insert(k, v) => vec![d(m.insert(*k, *v))],
        Op::Run(k, n) => {
            for k in *k..k.saturating_add(*n) {
                m.insert(k, i32::from(k));
            }
            vec![]
        }
        Op::Remove(k) => vec![d(m.remove(k))],
        Op::Probe(k) => vec![
            d(m.get(k)),
            d(m.range(..=k).next_back()),
            d(m.range(k..).next()),
        ],
        Op::Range(a, b) => {
            let (lo, hi) = (*a.min(b), *a.max(b));
            vec![
                d(m.range(lo..hi).collect::<Vec<_>>()),
                d(m.range(lo..=hi).rev().collect::<Vec<_>>()),
            ]
        }
        Op::PopEnds => vec![d(m.pop_first().map(|e| e.1)), d(m.pop_last())],
        Op::Split(k) => {
            let below: Model = m.range(..k).map(|(a, b)| (*a, *b)).collect();
            let above: Model = m.range(k + 1..).map(|(a, b)| (*a, *b)).collect();
            vec![d((below, m.get(k), above))]
        }
        Op::Slice(n) => {
            let n = usize::from(*n);
            let take: Model = m.iter().take(n).map(|(a, b)| (*a, *b)).collect();
            vec![
                d(&take),
                d(m.iter().skip(n).map(|(a, b)| (*a, *b)).collect::<Model>()),
            ]
        }
        Op::Snapshot => {
            snaps.push(m.clone());
            vec![]
        }
        Op::Restore(i) => {
            if let Some(s) = snaps.get(i % snaps.len().max(1)) {
                *m = s.clone();
            }
            vec![]
        }
        Op::Diff(i) | Op::Compare(i) => {
            let Some(s) = snaps.get(i % snaps.len().max(1)) else {
                return vec![];
            };
            if let Op::Compare(_) = op {
                return vec![d(*m == *s), d((*m).cmp(s))];
            }
            let mut out = vec![];
            for k in m
                .keys()
                .chain(s.keys())
                .collect::<std::collections::BTreeSet<_>>()
            {
                match (m.get(k), s.get(k)) {
                    (Some(a), None) => out.push(format!("Remove({k}, {a})")),
                    (None, Some(b)) => out.push(format!("Add({k}, {b})")),
                    (Some(a), Some(b)) if a != b => {
                        out.push(format!("Update {{ old: ({k}, {a}), new: ({k}, {b}) }}"))
                    }
                    _ => {}
                }
            }
            vec![format!("[{}]", out.join(", "))]
        }
        Op::Algebra(w, v) => {
            let o: Model = v.iter().copied().collect();
            *m = match w {
                0 => o.into_iter().fold(m.clone(), |mut acc, (k, v)| {
                    acc.entry(k).or_insert(v);
                    acc
                }),
                1 => m
                    .iter()
                    .filter(|e| o.contains_key(e.0))
                    .map(|(a, b)| (*a, *b))
                    .collect(),
                2 => m
                    .iter()
                    .filter(|e| !o.contains_key(e.0))
                    .map(|(a, b)| (*a, *b))
                    .collect(),
                _ => {
                    let mut x: Model = m
                        .iter()
                        .filter(|e| !o.contains_key(e.0))
                        .map(|(a, b)| (*a, *b))
                        .collect();
                    x.extend(o.into_iter().filter(|e| !m.contains_key(&e.0)));
                    x
                }
            };
            vec![]
        }
        Op::Entry(k, v) => {
            let e = m
                .entry(*k)
                .and_modify(|x| *x = x.wrapping_add(1))
                .or_insert(*v);
            vec![d(*e)]
        }
    }
}
