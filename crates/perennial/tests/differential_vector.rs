//! Model test: random operation sequences applied to perennial (Rc and Arc), `std::vec::Vec`,
//! imbl 7.0.2 and im-rc 15.1.0, comparing every observable result.
//!
//! Deliberate differences (docs/design/01-interface.md) are kept out of the oracle
//! comparison: `skip`/`truncate` past the end (01:skip-truncate-split) are only generated in
//! range; `sort` is checked for stability against the model only (01:sort); `ptr_eq` and
//! `is_inline` are implementation-defined and not compared.

use proptest::prelude::*;

mod compat_vector_common;
use compat_vector_common::ops::{op, Op};
use compat_vector_common::*;

/// The same state in every implementation.
struct All {
    rc: GenericVector<i32, RcK>,
    arc: GenericVector<i32, ArcK>,
    imbl: imbl::Vector<i32>,
    imrc: im_rc::Vector<i32>,
    /// Set when im-rc panicked inside the last step; it is rebuilt from the model.
    imrc_poisoned: bool,
    model: Vec<i32>,
}

impl All {
    fn apply(&mut self, op: Op) {
        let len = self.model.len();
        let at = |i: usize| if len == 0 { 0 } else { i % len };
        let upto = |i: usize| i % (len + 1);
        let s = self;
        match op {
            Op::PushBack(x) => {
                each!(s, |v| v.push_back(x));
                s.model.push(x)
            }
            Op::PushFront(x) => {
                each!(s, |v| v.push_front(x));
                s.model.insert(0, x)
            }
            Op::PopBack => agree!(s, |v| v.pop_back(), s.model.pop()),
            Op::PopFront => {
                let want = if len == 0 {
                    None
                } else {
                    Some(s.model.remove(0))
                };
                agree!(s, |v| v.pop_front(), want);
            }
            Op::Insert(i, x) => {
                let i = upto(i);
                each!(s, |v| v.insert(i, x));
                s.model.insert(i, x)
            }
            Op::Remove(i) if len > 0 => {
                let i = at(i);
                agree!(s, |v| v.remove(i), s.model.remove(i))
            }
            Op::Set(i, x) if len > 0 => {
                let i = at(i);
                agree!(s, |v| v.set(i, x), std::mem::replace(&mut s.model[i], x));
            }
            Op::Swap(a, b) if len > 0 => {
                let (a, b) = (at(a), at(b));
                each!(s, |v| v.swap(a, b));
                s.model.swap(a, b)
            }
            Op::SplitKeepLeft(i) => {
                let i = upto(i);
                let right = s.model.split_off(i);
                agree!(
                    s,
                    |v| v.split_off(i).iter().copied().collect::<Vec<_>>(),
                    right.clone()
                );
            }
            Op::SplitKeepRight(i) => {
                let i = upto(i);
                each!(s, |v| *v = v.clone().split_off(i));
                s.model.drain(..i);
            }
            Op::AppendRun(x, n) => {
                each!(s, |v| v.append((x..x + n as i32).collect()));
                s.model.extend(x..x + n as i32);
            }
            Op::AppendSelf => {
                each!(s, |v| v.append(v.clone()));
                s.model.extend(s.model.clone())
            }
            Op::PrependSelfHalf => {
                each!(s, |v| *v = v.take(v.len() / 2) + v.clone());
                let half = s.model[..len / 2].to_vec();
                s.model.splice(0..0, half);
            }
            Op::Truncate(i) => {
                let i = upto(i);
                each!(s, |v| v.truncate(i));
                s.model.truncate(i)
            }
            Op::Skip(i) => {
                let i = upto(i);
                each!(s, |v| *v = v.skip(i));
                s.model.drain(..i);
            }
            Op::Take(i) => {
                let i = upto(i);
                each!(s, |v| *v = v.take(i));
                s.model.truncate(i)
            }
            Op::Slice(a, b) => {
                let (a, b) = (upto(a), upto(b));
                let cut: Vec<i32> = if a < b && a < len {
                    s.model.drain(a..b).collect()
                } else {
                    Vec::new()
                };
                agree!(
                    s,
                    |v| v.slice(a..b).iter().copied().collect::<Vec<_>>(),
                    cut.clone()
                );
            }
            Op::Retain(m) => {
                // imbl 7.0.2's `retain` is wrong after an `append` (see
                // compat_vector_oracles.rs), so imbl is rebuilt from the model here.
                s.model.retain(|x| x % m != 0);
                s.rc.retain(|x| x % m != 0);
                s.arc.retain(|x| x % m != 0);
                s.imrc.retain(|x| x % m != 0);
                s.imbl = s.model.iter().copied().collect();
            }
            Op::SortByKey(m) => {
                s.model.sort_by_key(|x| x.rem_euclid(m));
                s.rc.sort_by(|a, b| a.rem_euclid(m).cmp(&b.rem_euclid(m)));
                s.arc.sort_by(|a, b| a.rem_euclid(m).cmp(&b.rem_euclid(m)));
                s.imbl = s.model.iter().copied().collect();
                s.imrc = s.model.iter().copied().collect();
            }
            Op::InsertOrdAfterSort(x) => {
                each!(s, |v| v.sort());
                s.model.sort();
                each!(s, |v| v.insert_ord(x));
                let pos = s.model.partition_point(|e| *e <= x);
                s.model.insert(pos, x);
            }
            Op::CloneMutate(i, x) => {
                let before = s.model.clone();
                each!(s, |v| {
                    let mut c = v.clone();
                    c.push_back(x);
                    c.push_front(x);
                    if !c.is_empty() {
                        let k = i % c.len();
                        c.set(k, x);
                        c.remove(k);
                    }
                });
                assert_eq!(s.model, before);
            }
            _ => {}
        }
    }

    fn check(&mut self) {
        let model = self.model.clone();
        let s = self;
        agree!(s, |v| v.len(), model.len());
        agree!(s, |v| v.iter().copied().collect::<Vec<_>>(), model.clone());
        agree!(
            s,
            |v| v.iter().rev().copied().collect::<Vec<_>>(),
            model.iter().rev().copied().collect::<Vec<_>>()
        );
        agree!(
            s,
            |v| (v.front().copied(), v.back().copied()),
            (model.first().copied(), model.last().copied())
        );
        for i in (0..model.len())
            .step_by(1 + model.len() / 17)
            .chain([model.len()])
        {
            agree!(s, |v| v.get(i).copied(), model.get(i).copied());
            agree!(s, |v| v.focus().get(i).copied(), model.get(i).copied());
        }
        agree!(
            s,
            |v| v.leaves().flatten().copied().collect::<Vec<_>>(),
            model.clone()
        );
        s.rc.assert_invariants();
        s.arc.assert_invariants();
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(
        std::env::var("PROPTEST_CASES").ok().and_then(|c| c.parse().ok()).unwrap_or(256)
    ))]

    #[test]
    fn differential_ops(start in 0usize..3000, ops in proptest::collection::vec(op(), 1..60)) {
        let mut s = All {
            rc: (0..start as i32).collect(),
            arc: (0..start as i32).collect(),
            imbl: (0..start as i32).collect(),
            imrc: (0..start as i32).collect(),
            imrc_poisoned: false,
            model: (0..start as i32).collect(),
        };
        for op in ops {
            s.apply(op);
            s.check();
            if s.imrc_poisoned {
                s.imrc = s.model.iter().copied().collect();
                s.imrc_poisoned = false;
            }
        }
    }
}
