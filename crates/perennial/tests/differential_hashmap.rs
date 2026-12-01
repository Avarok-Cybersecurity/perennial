//! Model tests: random operation sequences applied to perennial (RcK and ArcK, a random
//! and a collision-heavy hasher), a `BTreeMap` model, and imbl 7.0.2 / im-rc 15.1.0 as
//! black-box oracles. Every observable result is compared. Documented differences:
//! `union` value priority (docs/design/01-interface.md, row "`union` value priority") is
//! checked against imbl and the model only, never against im-rc's size rule.
#[path = "compat_hashmap_support.rs"]
mod support;

use perennial::shared_ptr::SharedPointerKind;
use proptest::prelude::*;
use std::collections::BTreeMap;
use std::hash::BuildHasher;
use support::*;

type Model = BTreeMap<u8, u32>;

#[derive(Debug, Clone)]
enum Op {
    Insert(u8, u32),
    Remove(u8),
    Get(u8),
    GetMut(u8, u32),
    Entry(u8, u32),
    Retain(u8),
    Snapshot,
    Union(Vec<(u8, u32)>),
    Intersection(Vec<(u8, u32)>),
    SymDiff(Vec<(u8, u32)>),
    Complement(Vec<(u8, u32)>),
    Clear,
}

fn pairs() -> impl Strategy<Value = Vec<(u8, u32)>> {
    prop::collection::vec((any::<u8>(), any::<u32>()), 0..40)
}

fn op() -> impl Strategy<Value = Op> {
    prop_oneof![
        8 => (any::<u8>(), any::<u32>()).prop_map(|(k, v)| Op::Insert(k, v)),
        4 => any::<u8>().prop_map(Op::Remove),
        2 => any::<u8>().prop_map(Op::Get),
        2 => (any::<u8>(), any::<u32>()).prop_map(|(k, v)| Op::GetMut(k, v)),
        2 => (any::<u8>(), any::<u32>()).prop_map(|(k, v)| Op::Entry(k, v)),
        1 => (2u8..7).prop_map(Op::Retain),
        1 => Just(Op::Snapshot),
        1 => pairs().prop_map(Op::Union),
        1 => pairs().prop_map(Op::Intersection),
        1 => pairs().prop_map(Op::SymDiff),
        1 => pairs().prop_map(Op::Complement),
        1 => Just(Op::Clear),
    ]
}

fn model_of(p: &[(u8, u32)]) -> Model {
    p.iter().copied().collect()
}

/// The observable result of one step, compared across implementations.
type Seen = (Option<u32>, Vec<(u8, u32)>);

fn check_shape<S, P: SharedPointerKind>(m: &GenericHashMap<u8, u32, S, P>) {
    let order: Vec<(u8, u32)> = m.iter().map(|(k, v)| (*k, *v)).collect();
    assert_eq!(order.len(), m.len());
    assert_eq!(m.iter().size_hint(), (m.len(), Some(m.len())));
    assert_eq!(
        m.keys().copied().collect::<Vec<_>>(),
        order.iter().map(|p| p.0).collect::<Vec<_>>()
    );
    assert_eq!(m.clone().into_iter().collect::<Vec<_>>(), order);
}

fn run_perennial<S, P>(ops: &[Op], hasher: S) -> Vec<Seen>
where
    S: BuildHasher + Clone,
    P: SharedPointerKind,
    P::Pointer<S>: From<S>,
{
    let mut m: GenericHashMap<u8, u32, S, P> = GenericHashMap::with_hasher(hasher.clone());
    let mut model = Model::new();
    let mut snaps = Vec::new();
    let mut seen = Vec::new();
    let other = |p: &[(u8, u32)]| -> GenericHashMap<u8, u32, S, P> {
        let mut o = GenericHashMap::with_hasher(hasher.clone());
        o.extend(p.iter().copied());
        o
    };
    for op in ops {
        let out = match op {
            Op::Insert(k, v) => same(m.insert(*k, *v), model.insert(*k, *v)),
            Op::Remove(k) => same(m.remove(k), model.remove(k)),
            Op::Get(k) => same(m.get(k).copied(), model.get(k).copied()),
            Op::GetMut(k, v) => m.get_mut(k).map(|x| std::mem::replace(x, *v)),
            Op::Entry(k, v) => Some(*m.entry(*k).and_modify(|x| *x ^= v).or_insert(*v)),
            Op::Retain(d) => {
                m.retain(|k, _| k % d != 0);
                None
            }
            Op::Snapshot => {
                snaps.push((m.clone(), model.clone()));
                None
            }
            Op::Union(p) => {
                m = m.clone().union(other(p));
                None
            }
            Op::Intersection(p) => {
                m = m.clone().intersection(other(p));
                None
            }
            Op::SymDiff(p) => {
                m = m.clone().symmetric_difference(other(p));
                None
            }
            Op::Complement(p) => {
                m = m.clone().relative_complement(other(p));
                None
            }
            Op::Clear => {
                m.clear();
                None
            }
        };
        model = apply_model(op, model);
        check_shape(&m);
        assert_eq!(sorted(&m), model.clone().into_iter().collect::<Vec<_>>());
        seen.push((out, sorted(&m)));
    }
    for (snap, model) in snaps {
        assert_eq!(sorted(&snap), model.into_iter().collect::<Vec<_>>());
    }
    seen
}

fn same(ours: Option<u32>, model: Option<u32>) -> Option<u32> {
    assert_eq!(ours, model);
    ours
}

/// The model's state after `op` (insert/remove were already applied for their results).
fn apply_model(op: &Op, mut model: Model) -> Model {
    match op {
        Op::GetMut(k, v) => {
            if let Some(x) = model.get_mut(k) {
                *x = *v;
            }
        }
        Op::Entry(k, v) => {
            model.entry(*k).and_modify(|x| *x ^= v).or_insert(*v);
        }
        Op::Retain(d) => model.retain(|k, _| k % d != 0),
        Op::Union(p) => {
            for (k, v) in model_of(p) {
                model.entry(k).or_insert(v);
            }
        }
        Op::Intersection(p) => {
            let o = model_of(p);
            model.retain(|k, _| o.contains_key(k));
        }
        Op::SymDiff(p) => {
            for (k, v) in model_of(p) {
                if model.remove(&k).is_none() {
                    model.insert(k, v);
                }
            }
        }
        Op::Complement(p) => {
            for k in model_of(p).keys() {
                model.remove(k);
            }
        }
        Op::Clear => model.clear(),
        _ => {}
    }
    model
}

macro_rules! oracle {
    ($name:ident, $map:ty, $union_checked:expr) => {
        fn $name(ops: &[Op]) -> Vec<Seen> {
            let mut m: $map = Default::default();
            let mut seen = Vec::new();
            let other = |p: &[(u8, u32)]| -> $map { p.iter().copied().collect() };
            for op in ops {
                let out = match op {
                    Op::Insert(k, v) => m.insert(*k, *v),
                    Op::Remove(k) => m.remove(k),
                    Op::Get(k) => m.get(k).copied(),
                    Op::GetMut(k, v) => m.get_mut(k).map(|x| std::mem::replace(x, *v)),
                    Op::Entry(k, v) => Some(*m.entry(*k).and_modify(|x| *x ^= v).or_insert(*v)),
                    Op::Retain(d) => {
                        m.retain(|k, _| k % d != 0);
                        None
                    }
                    Op::Snapshot => None,
                    Op::Union(p) if $union_checked => {
                        m = m.clone().union(other(p));
                        None
                    }
                    Op::Union(p) => {
                        // 01 `union` value priority: im-rc lets the larger map win.
                        let mut o = other(p);
                        o.retain(|k, _| !m.contains_key(k));
                        m = m.clone().union(o);
                        None
                    }
                    Op::Intersection(p) => {
                        m = m.clone().intersection(other(p));
                        None
                    }
                    Op::SymDiff(p) => {
                        m = m.clone().symmetric_difference(other(p));
                        None
                    }
                    Op::Complement(p) => {
                        m = m.clone().relative_complement(other(p));
                        None
                    }
                    Op::Clear => {
                        m.clear();
                        None
                    }
                };
                let mut now: Vec<(u8, u32)> = m.iter().map(|(k, v)| (*k, *v)).collect();
                now.sort();
                seen.push((out, now));
            }
            seen
        }
    };
}

oracle!(run_imbl, imbl::HashMap<u8, u32>, true);
oracle!(run_im_rc, im_rc::HashMap<u8, u32>, false);

proptest! {
    #[test]
    fn matches_model_and_oracles(ops in prop::collection::vec(op(), 1..120)) {
        let rc = run_perennial::<RandomState, RcK>(&ops, RandomState::new());
        let arc = run_perennial::<RandomState, ArcK>(&ops, RandomState::new());
        let narrow = run_perennial::<Narrow, RcK>(&ops, Narrow(3));
        let constant = run_perennial::<Constant, ArcK>(&ops, Constant);
        prop_assert_eq!(&rc, &arc);
        prop_assert_eq!(&rc, &narrow);
        prop_assert_eq!(&rc, &constant);
        prop_assert_eq!(&rc, &run_imbl(&ops));
        prop_assert_eq!(&rc, &run_im_rc(&ops));
    }
}
