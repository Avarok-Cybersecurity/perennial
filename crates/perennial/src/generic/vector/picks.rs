//! Disjoint mutable access: several elements at once, and every run of a range at once.
//!
//! Both walk the tree with `iter_mut`, so each child is borrowed once and the borrows the
//! walk hands out never overlap.

use alloc::vec::Vec;
use core::ops::Range;

use super::node::{Node, NodePtr};
use super::GenericVector;
use crate::shared_ptr::SharedPointerKind;

/// Disjoint mutable runs, each with the index of its first element.
pub(crate) type Runs<'a, A> = Vec<(usize, &'a mut [A])>;

impl<A: Clone, P: SharedPointerKind> GenericVector<A, P> {
    /// Mutable references to the elements at the distinct, in-range indices `idx`, in the
    /// order given.
    pub(crate) fn pick_mut(&mut self, idx: &[usize]) -> Vec<&mut A> {
        let lo = idx.iter().copied().min().expect("vector: nothing to pick");
        let hi = idx.iter().copied().max().expect("vector: nothing to pick") + 1;
        pick_in_runs(self.runs_mut(lo..hi), idx)
    }

    /// Every contiguous run overlapping `range` (absolute indices), clipped to it and
    /// unshared, with the absolute index of each run's first element.
    pub(crate) fn runs_mut(&mut self, range: Range<usize>) -> Vec<(usize, &mut [A])> {
        let mut out = Vec::new();
        let hl = self.head_len();
        let tree_len = self.tree.len;
        if let Some(h) = self.head.as_mut().filter(|_| range.start < hl) {
            let (a, b) = P::make_mut(h).as_mut_slices();
            let al = a.len();
            clip_into(a, 0, &range, &mut out);
            clip_into(b, al, &range, &mut out);
        }
        if let Some(root) = self.tree.root.as_mut() {
            collect_runs::<A, P>(root, hl, &range, &mut out);
        }
        if let Some(t) = self.tail.as_mut().filter(|_| range.end > hl + tree_len) {
            clip_into(P::make_mut(t).leaf_mut(), hl + tree_len, &range, &mut out);
        }
        out
    }
}

/// Mutable references to the elements at the distinct indices `idx` (in the order given),
/// taken from `runs`, which must cover them and be sorted by start.
pub(crate) fn pick_in_runs<'a, A>(
    runs: Vec<(usize, &'a mut [A])>,
    idx: &[usize],
) -> Vec<&'a mut A> {
    let mut order: Vec<usize> = (0..idx.len()).collect();
    order.sort_unstable_by_key(|&k| idx[k]);
    let sorted: Vec<usize> = order.iter().map(|&k| idx[k]).collect();
    let mut found = Vec::with_capacity(idx.len());
    for (start, run) in runs {
        let end = start + run.len();
        let mine = sorted.iter().copied().filter(|&i| start <= i && i < end);
        pick_from(run, start, mine, &mut found);
    }
    let mut slots: Vec<Option<&mut A>> = (0..idx.len()).map(|_| None).collect();
    for (r, k) in found.into_iter().zip(order) {
        slots[k] = Some(r);
    }
    slots
        .into_iter()
        .map(|s| s.expect("vector: index not found"))
        .collect()
}

fn pick_from<'a, A>(
    run: &'a mut [A],
    start: usize,
    mine: impl Iterator<Item = usize>,
    found: &mut Vec<&'a mut A>,
) {
    let mut it = run.iter_mut();
    let mut pos = start;
    for i in mine {
        found.push(it.nth(i - pos).expect("vector: run shorter than its range"));
        pos = i + 1;
    }
}

fn clip_into<'a, A>(
    run: &'a mut [A],
    start: usize,
    range: &Range<usize>,
    out: &mut Vec<(usize, &'a mut [A])>,
) {
    let end = start + run.len();
    let lo = range.start.max(start);
    let hi = range.end.min(end);
    if lo < hi {
        out.push((lo, &mut run[lo - start..hi - start]));
    }
}

fn collect_runs<'a, A: Clone, P: SharedPointerKind>(
    node: &'a mut NodePtr<A, P>,
    start: usize,
    range: &Range<usize>,
    out: &mut Vec<(usize, &'a mut [A])>,
) {
    let end = start + node.len();
    if end <= range.start || range.end <= start {
        return;
    }
    match P::make_mut(node) {
        Node::Leaf(v) => clip_into(v, start, range, out),
        Node::Branch(b) => {
            let mut at = start;
            for kid in b.kids.iter_mut() {
                let n = kid.len();
                if at >= range.end {
                    break;
                }
                collect_runs::<A, P>(kid, at, range, out);
                at += n;
            }
        }
    }
}

/// The parts of `runs` inside `range`, rebased so the range starts at 0.
pub(crate) fn clip<A>(runs: Runs<'_, A>, range: Range<usize>) -> Runs<'_, A> {
    let mut out = Vec::new();
    for (s, run) in runs {
        let e = s + run.len();
        let (lo, hi) = (s.max(range.start), e.min(range.end));
        if lo < hi {
            out.push((lo - range.start, &mut run[lo - s..hi - s]));
        }
    }
    out
}

/// `runs` cut at view index `at` into the part before it and the part after it, rebased.
pub(crate) fn split_runs<A>(runs: Runs<'_, A>, at: usize) -> (Runs<'_, A>, Runs<'_, A>) {
    let (mut lo, mut hi) = (Vec::new(), Vec::new());
    for (s, run) in runs {
        if s + run.len() <= at {
            lo.push((s, run));
        } else if s >= at {
            hi.push((s - at, run));
        } else {
            let (a, b) = run.split_at_mut(at - s);
            lo.push((s, a));
            hi.push((0, b));
        }
    }
    (lo, hi)
}
