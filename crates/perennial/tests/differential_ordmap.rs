//! Differential test: random operation sequences applied to perennial's
//! OrdMap (Rc and Arc), a `BTreeMap` model, imbl 7.0.2 and im-rc 15.1.0. Every
//! result is compared through its `Debug` text (all five print maps alike).
//! Deliberate differences are excluded where they apply, citing
//! docs/design/01-interface.md.

use perennial::generic::ordmap::GenericOrdMap;
use perennial::shared_ptr::{ArcK, RcK};
use proptest::prelude::*;

mod differential_ordmap_support;
use differential_ordmap_support::*;

/// Runs `op` on one implementation; `$imrc` marks im-rc for the documented
/// exclusions. Every map type below has the same method names.
macro_rules! impl_step {
    ($m:expr, $snaps:expr, $op:expr, $imrc:expr, $ty:ty) => {{
        let m: &mut $ty = $m;
        let snaps: &mut Vec<$ty> = $snaps;
        match $op {
            Op::Insert(k, v) => vec![d(m.insert(*k, *v))],
            Op::Run(k, n) => {
                for k in *k..k.saturating_add(*n) {
                    m.insert(k, i32::from(k));
                }
                vec![]
            }
            Op::Remove(k) => vec![d(m.remove(k))],
            // im-rc 15.1 navigation is defective (see im_rc_get_next_defect);
            // only its exact lookup is compared.
            Op::Probe(k) if $imrc => vec![d(m.get(k))],
            Op::Probe(k) => vec![d(m.get(k)), d(m.get_prev(k)), d(m.get_next(k))],
            Op::Range(a, b) => {
                let (lo, hi) = (*a.min(b), *a.max(b));
                let fwd = d(m.range(lo..hi).collect::<Vec<_>>());
                if $imrc {
                    // im-rc's reverse iteration is defective
                    // (im_rc_reverse_iteration_defect).
                    vec![fwd]
                } else {
                    vec![fwd, d(m.range(lo..=hi).rev().collect::<Vec<_>>())]
                }
            }
            Op::PopEnds => {
                let (lo, rest) = m.without_min();
                let (hi, rest) = rest.without_max_with_key();
                *m = rest;
                vec![d(lo), d(hi)]
            }
            Op::Split(k) => vec![d(m.split_lookup(k))],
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
            Op::Diff(i) | Op::Compare(i) => match snaps.get(i % snaps.len().max(1)) {
                None => vec![],
                Some(s) if matches!($op, Op::Compare(_)) => vec![d(*m == *s), d((*m).cmp(s))],
                // im-rc 15.1 can miss edits right after shared runs (imbl 7.0.2
                // changelog); perennial must not, so im-rc sits this one out.
                Some(_) if $imrc => vec![],
                Some(s) => vec![d(m.diff(s).collect::<Vec<_>>())],
            },
            // 01:union: im-rc lets the larger map's value win; perennial and
            // imbl keep `self`'s, so im-rc sits union out.
            Op::Algebra(0, _) if $imrc => vec![],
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
            Op::Entry(k, v) => {
                let e = m
                    .entry(*k)
                    .and_modify(|x| *x = x.wrapping_add(1))
                    .or_insert(*v);
                vec![d(*e)]
            }
        }
    }};
}

fn run(ops: &[Op]) {
    let (mut model, mut ms) = (Model::new(), vec![]);
    let (mut rc, mut rcs) = (GenericOrdMap::<K, i32, RcK>::new(), vec![]);
    let (mut arc, mut arcs) = (GenericOrdMap::<K, i32, ArcK>::new(), vec![]);
    let (mut ib, mut ibs) = (imbl::OrdMap::<K, i32>::new(), vec![]);
    let (mut ir, mut irs) = (im_rc::OrdMap::<K, i32>::new(), vec![]);
    for (i, op) in ops.iter().enumerate() {
        let want = model_step(&mut model, &mut ms, op);
        let got = impl_step!(&mut rc, &mut rcs, op, false, GenericOrdMap<K, i32, RcK>);
        assert_eq!(got, want, "perennial Rc, op {i}: {op:?}");
        let got = impl_step!(&mut arc, &mut arcs, op, false, GenericOrdMap<K, i32, ArcK>);
        assert_eq!(got, want, "perennial Arc, op {i}: {op:?}");
        assert_eq!(
            impl_step!(&mut ib, &mut ibs, op, false, imbl::OrdMap<K, i32>),
            want,
            "imbl, op {i}: {op:?}"
        );
        let got = impl_step!(&mut ir, &mut irs, op, true, im_rc::OrdMap<K, i32>);
        if matches!(op, Op::Probe(_) | Op::Range(..)) {
            assert_eq!(got[..], want[..1], "im-rc, op {i}: {op:?}");
        } else if !got.is_empty() || matches!(op, Op::Snapshot | Op::Restore(_) | Op::Run(..)) {
            assert_eq!(got, want, "im-rc, op {i}: {op:?}");
        }
        if matches!(op, Op::Algebra(0, _)) {
            ir = model.iter().map(|(k, v)| (*k, *v)).collect();
        }
        assert_eq!(
            (rc.len(), arc.len(), ib.len()),
            (model.len(), model.len(), model.len())
        );
    }
    assert!(rc.iter().eq(model.iter()) && arc.iter().eq(model.iter()));
    for (s, m) in rcs.iter().zip(&ms) {
        assert!(
            s.iter().eq(m.iter()),
            "an Rc snapshot changed after its clone was edited"
        );
    }
    for (s, m) in arcs.iter().zip(&ms) {
        assert!(
            s.iter().eq(m.iter()),
            "an Arc snapshot changed after its clone was edited"
        );
    }
}

proptest! {
    // Case count from PROPTEST_CASES (proptest's default reads it).
    #![proptest_config(ProptestConfig::default())]
    #[test]
    fn ordmap_matches_the_model_and_the_oracles(ops in prop::collection::vec(op(), 1..60)) {
        run(&ops);
    }
}

/// Found by this test: im-rc 15.1 answers `get_next(&32)` with `None` on this
/// map although 1617 is the least key at or above 32 (imbl and the model
/// agree on 1617). perennial must give the documented inclusive answer.
#[test]
fn im_rc_get_next_defect() {
    let keys = (2007..2072u16).chain([1617]).chain(0..32);
    let ours: GenericOrdMap<K, (), ArcK> = keys.clone().map(|k| (k, ())).collect();
    let theirs: im_rc::OrdMap<K, ()> = keys.map(|k| (k, ())).collect();
    assert_eq!(ours.get_next(&32), Some((&1617, &())));
    assert_eq!(ours.get_prev(&1616), Some((&31, &())));
    assert_eq!(
        theirs.get_next(&32),
        None,
        "im-rc's defect is still present"
    );
}

/// Found by this test: im-rc 15.1's reverse iteration skips entries once a
/// map spans several nodes (imbl's changelog lists the same class as fixed).
#[test]
fn im_rc_reverse_iteration_defect() {
    let ours: GenericOrdMap<K, (), ArcK> = (0..3000u16).map(|k| (k, ())).collect();
    let theirs: im_rc::OrdMap<K, ()> = (0..3000u16).map(|k| (k, ())).collect();
    assert!(ours.iter().rev().map(|(k, _)| *k).eq((0..3000).rev()));
    assert_eq!(ours.range(1000..1500).rev().count(), 500);
    assert!(
        theirs.iter().rev().count() < 3000,
        "im-rc's defect is still present"
    );
}
