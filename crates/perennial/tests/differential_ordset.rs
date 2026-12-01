//! Differential test: random operation sequences applied to perennial's
//! OrdSet (Rc and Arc), a `BTreeSet` model, imbl 7.0.2 and im-rc 15.1.0,
//! compared through `Debug` text. im-rc sits out navigation and reverse
//! ranges, whose defects differential_ordmap.rs pins.

use std::collections::BTreeSet;

use perennial::generic::ordset::GenericOrdSet;
use perennial::shared_ptr::{ArcK, RcK};
use proptest::prelude::*;

type A = u16;
type Model = BTreeSet<A>;

#[derive(Debug, Clone)]
enum Op {
    Insert(A),
    Run(A, u16),
    Remove(A),
    Probe(A),
    Range(A, A),
    PopEnds,
    Split(A),
    Slice(u16),
    Snapshot,
    Restore(usize),
    Diff(usize),
    Algebra(u8, Vec<A>),
}

fn op() -> impl Strategy<Value = Op> {
    let a = || 0..6000u16;
    prop_oneof![
        6 => a().prop_map(Op::Insert),
        1 => (a(), 1..2500u16).prop_map(|(a, n)| Op::Run(a, n)),
        4 => a().prop_map(Op::Remove),
        3 => a().prop_map(Op::Probe),
        2 => (a(), a()).prop_map(|(x, y)| Op::Range(x, y)),
        1 => Just(Op::PopEnds),
        1 => a().prop_map(Op::Split),
        1 => (0..4000u16).prop_map(Op::Slice),
        2 => Just(Op::Snapshot),
        1 => (0..8usize).prop_map(Op::Restore),
        2 => (0..8usize).prop_map(Op::Diff),
        1 => (0..4u8, prop::collection::vec(a(), 0..80)).prop_map(|(w, v)| Op::Algebra(w, v)),
    ]
}

fn d<T: std::fmt::Debug>(t: T) -> String {
    format!("{t:?}")
}

fn model_step(m: &mut Model, snaps: &mut Vec<Model>, op: &Op) -> Vec<String> {
    match op {
        Op::Insert(a) => vec![d(m.replace(*a))],
        Op::Run(a, n) => {
            m.extend(*a..a.saturating_add(*n));
            vec![]
        }
        Op::Remove(a) => vec![d(m.take(a))],
        Op::Probe(a) => vec![
            d(m.contains(a)),
            d(m.range(..=a).next_back()),
            d(m.range(a..).next()),
        ],
        Op::Range(x, y) => {
            let (lo, hi) = (*x.min(y), *x.max(y));
            vec![
                d(m.range(lo..hi).collect::<Vec<_>>()),
                d(m.range(lo..=hi).rev().collect::<Vec<_>>()),
            ]
        }
        Op::PopEnds => vec![d(m.pop_first()), d(m.pop_last())],
        Op::Split(a) => {
            let below: Model = m.range(..a).copied().collect();
            let above: Model = m.range(a + 1..).copied().collect();
            vec![d((below, m.contains(a), above))]
        }
        Op::Slice(n) => {
            let n = usize::from(*n);
            vec![
                d(m.iter().take(n).collect::<BTreeSet<_>>()),
                d(m.iter().skip(n).collect::<BTreeSet<_>>()),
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
        Op::Diff(i) => {
            let Some(s) = snaps.get(i % snaps.len().max(1)) else {
                return vec![];
            };
            let items: Vec<String> = m
                .symmetric_difference(s)
                .collect::<BTreeSet<_>>()
                .into_iter()
                .map(|a| {
                    if m.contains(a) {
                        format!("Remove({a})")
                    } else {
                        format!("Add({a})")
                    }
                })
                .collect();
            vec![
                format!("[{}]", items.join(", ")),
                d(*m == *s),
                d((*m).cmp(s)),
            ]
        }
        Op::Algebra(w, v) => {
            let o: Model = v.iter().copied().collect();
            *m = match w {
                0 => m.union(&o).copied().collect(),
                1 => m.intersection(&o).copied().collect(),
                2 => m.difference(&o).copied().collect(),
                _ => m.symmetric_difference(&o).copied().collect(),
            };
            vec![]
        }
    }
}

macro_rules! impl_step {
    ($m:expr, $snaps:expr, $op:expr, $imrc:expr, $ty:ty) => {{
        let m: &mut $ty = $m;
        let snaps: &mut Vec<$ty> = $snaps;
        match $op {
            Op::Insert(a) => vec![d(m.insert(*a))],
            Op::Run(a, n) => {
                m.extend(*a..a.saturating_add(*n));
                vec![]
            }
            Op::Remove(a) => vec![d(m.remove(a))],
            Op::Probe(a) if $imrc => vec![d(m.contains(a))],
            Op::Probe(a) => vec![d(m.contains(a)), d(m.get_prev(a)), d(m.get_next(a))],
            Op::Range(x, y) => {
                let (lo, hi) = (*x.min(y), *x.max(y));
                let fwd = d(m.range(lo..hi).collect::<Vec<_>>());
                if $imrc {
                    vec![fwd]
                } else {
                    vec![fwd, d(m.range(lo..=hi).rev().collect::<Vec<_>>())]
                }
            }
            Op::PopEnds => vec![d(m.remove_min()), d(m.remove_max())],
            Op::Split(a) => vec![d(m.clone().split_member(a))],
            Op::Slice(n) => vec![d(m.take(usize::from(*n))), d(m.skip(usize::from(*n)))],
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
            Op::Diff(i) => match snaps.get(i % snaps.len().max(1)) {
                None => vec![],
                // im-rc's diff can miss edits after shared runs (imbl 7.0.2 changelog).
                Some(s) if $imrc => vec![d(*m == *s), d((*m).cmp(s))],
                Some(s) => vec![
                    d(m.diff(s).collect::<Vec<_>>()),
                    d(*m == *s),
                    d((*m).cmp(s)),
                ],
            },
            Op::Algebra(w, v) => {
                let o: $ty = v.iter().copied().collect();
                let me = std::mem::take(m);
                *m = match w {
                    0 => me.union(o),
                    1 => me.intersection(o),
                    2 => me.relative_complement(o),
                    _ => me.symmetric_difference(o),
                };
                vec![]
            }
        }
    }};
}

fn run(ops: &[Op]) {
    let (mut model, mut ms) = (Model::new(), vec![]);
    let (mut rc, mut rcs) = (GenericOrdSet::<A, RcK>::new(), vec![]);
    let (mut arc, mut arcs) = (GenericOrdSet::<A, ArcK>::new(), vec![]);
    let (mut ib, mut ibs) = (imbl::OrdSet::<A>::new(), vec![]);
    let (mut ir, mut irs) = (im_rc::OrdSet::<A>::new(), vec![]);
    for (i, op) in ops.iter().enumerate() {
        let want = model_step(&mut model, &mut ms, op);
        let got = impl_step!(&mut rc, &mut rcs, op, false, GenericOrdSet<A, RcK>);
        assert_eq!(got, want, "perennial Rc, op {i}: {op:?}");
        let got = impl_step!(&mut arc, &mut arcs, op, false, GenericOrdSet<A, ArcK>);
        assert_eq!(got, want, "perennial Arc, op {i}: {op:?}");
        assert_eq!(
            impl_step!(&mut ib, &mut ibs, op, false, imbl::OrdSet<A>),
            want,
            "imbl, op {i}: {op:?}"
        );
        let got = impl_step!(&mut ir, &mut irs, op, true, im_rc::OrdSet<A>);
        let want_ir: Vec<String> = match op {
            Op::Probe(_) | Op::Range(..) => want[..1].to_vec(),
            Op::Diff(_) if !want.is_empty() => want[1..].to_vec(),
            _ => want.clone(),
        };
        assert_eq!(got, want_ir, "im-rc, op {i}: {op:?}");
        assert_eq!((rc.len(), arc.len()), (model.len(), model.len()));
    }
    assert!(rc.iter().eq(model.iter()) && arc.iter().eq(model.iter()));
    for ((r, a), m) in rcs.iter().zip(&arcs).zip(&ms) {
        assert!(
            r.iter().eq(m.iter()) && a.iter().eq(m.iter()),
            "a snapshot changed"
        );
    }
}

proptest! {
    // Case count from PROPTEST_CASES (proptest's default reads it).
    #![proptest_config(ProptestConfig::default())]
    #[test]
    fn ordset_matches_the_model_and_the_oracles(ops in prop::collection::vec(op(), 1..60)) {
        run(&ops);
    }
}
