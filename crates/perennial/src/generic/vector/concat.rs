//! Concatenation of two trees in O(log n) by the RRB rebalancing rule
//! (Bagwell & Rompf 2011; Stucki, Rompf, Ureche & Bagwell 2015).
//!
//! The right spine of the left tree and the left spine of the right tree are merged level by
//! level, bottom up. At each level the children of the two meeting nodes are pooled; when
//! there are more of them than `optimal + SLACK`, the plan moves the contents of under-full
//! children into their right neighbours until the count is within bounds. Only the children
//! the plan touches are rebuilt; the others are reused as they are.

use alloc::vec::Vec;
use core::cmp::{max, min};

use super::node::{unwrap_or_clone, Branch, Node, NodePtr, B, SLACK, UNDERFULL};
use super::tree::Tree;
use crate::shared_ptr::SharedPointerKind;

/// The concatenation of two trees.
pub(crate) fn concat<A: Clone, P: SharedPointerKind>(
    left: Tree<A, P>,
    right: Tree<A, P>,
) -> Tree<A, P> {
    if left.len == 0 {
        return right;
    }
    if right.len == 0 {
        return left;
    }
    let (
        Tree {
            root: Some(l),
            height: lh,
            ..
        },
        Tree {
            root: Some(r),
            height: rh,
            ..
        },
    ) = (left, right)
    else {
        unreachable!("vector tree: a non-empty tree without a root");
    };
    let h = max(lh, rh);
    let mut nodes = concat_level::<A, P>(l, lh, r, rh);
    if nodes.len() == 1 {
        Tree::from_root(nodes.pop(), h)
    } else {
        let root = P::new(Node::Branch(Branch::from_kids(nodes, h + 1)));
        Tree::from_root(Some(root), h + 1)
    }
}

/// Merges `l` (height `lh`) and `r` (height `rh`) into one or two nodes at the larger height.
fn concat_level<A: Clone, P: SharedPointerKind>(
    l: NodePtr<A, P>,
    lh: usize,
    r: NodePtr<A, P>,
    rh: usize,
) -> Vec<NodePtr<A, P>> {
    if lh == 0 && rh == 0 {
        return alloc::vec![l, r];
    }
    if lh > rh {
        let mut lb = unwrap_or_clone::<A, P>(l).into_branch();
        let last = lb.kids.pop().expect("vector tree: empty branch");
        let mid = concat_level::<A, P>(last, lh - 1, r, rh);
        return rebalance::<A, P>(lb.kids, mid, Vec::new(), lh);
    }
    if lh < rh {
        let mut rb = unwrap_or_clone::<A, P>(r).into_branch();
        let first = rb.kids.remove(0);
        let mid = concat_level::<A, P>(l, lh, first, rh - 1);
        return rebalance::<A, P>(Vec::new(), mid, rb.kids, rh);
    }
    let mut lb = unwrap_or_clone::<A, P>(l).into_branch();
    let mut rb = unwrap_or_clone::<A, P>(r).into_branch();
    let last = lb.kids.pop().expect("vector tree: empty branch");
    let first = rb.kids.remove(0);
    let mid = concat_level::<A, P>(last, lh - 1, first, rh - 1);
    rebalance::<A, P>(lb.kids, mid, rb.kids, lh)
}

/// Pools the children, applies the plan and packs them into nodes at `height`.
fn rebalance<A: Clone, P: SharedPointerKind>(
    mut all: Vec<NodePtr<A, P>>,
    mid: Vec<NodePtr<A, P>>,
    right: Vec<NodePtr<A, P>>,
    height: usize,
) -> Vec<NodePtr<A, P>> {
    all.extend(mid);
    all.extend(right);
    let mut all = redistribute::<A, P>(all, height - 1);
    let mut out = Vec::with_capacity(2);
    while !all.is_empty() {
        let rest = all.split_off(min(B, all.len()));
        let mut kids = core::mem::replace(&mut all, rest);
        kids.reserve(B - kids.len());
        out.push(P::new(Node::Branch(Branch::from_kids(kids, height))));
    }
    out
}

/// Child slot counts after merging under-full children, or `None` when within bounds.
pub(crate) fn plan(sizes: &[usize]) -> Option<Vec<usize>> {
    let total: usize = sizes.iter().sum();
    let optimal = total.div_ceil(B);
    if sizes.len() <= optimal + SLACK {
        return None;
    }
    let mut s = sizes.to_vec();
    while s.len() > optimal + SLACK {
        let Some(i) = s.iter().position(|&x| x < UNDERFULL) else {
            break;
        };
        let mut carry = s.remove(i);
        let mut k = i;
        while carry > 0 && k < s.len() {
            let t = s[k] + carry;
            s[k] = min(t, B);
            carry = t - s[k];
            k += 1;
        }
        if carry > 0 {
            s.push(carry);
            break;
        }
    }
    Some(s)
}

/// Applies the plan to `all` (children at `height`), rebuilding only the touched ones.
fn redistribute<A: Clone, P: SharedPointerKind>(
    mut all: Vec<NodePtr<A, P>>,
    height: usize,
) -> Vec<NodePtr<A, P>> {
    let sizes: Vec<usize> = all.iter().map(|n| n.slots()).collect();
    let Some(plan) = plan(&sizes) else {
        return all;
    };
    let (n, m) = (sizes.len(), plan.len());
    let pre = sizes.iter().zip(&plan).take_while(|(a, b)| a == b).count();
    let room = min(n, m) - pre;
    let suf = sizes[pre..]
        .iter()
        .rev()
        .zip(plan[pre..].iter().rev())
        .take(room)
        .take_while(|(a, b)| a == b)
        .count();
    let tail = all.split_off(n - suf);
    let middle = all.split_off(pre);
    let rebuilt = regroup::<A, P>(middle, &plan[pre..m - suf], height);
    all.extend(rebuilt);
    all.extend(tail);
    all
}

/// Repacks the contents of `nodes` (at `height`) into nodes of the given slot counts.
fn regroup<A: Clone, P: SharedPointerKind>(
    nodes: Vec<NodePtr<A, P>>,
    counts: &[usize],
    height: usize,
) -> Vec<NodePtr<A, P>> {
    let mut out = Vec::with_capacity(counts.len());
    if height == 0 {
        let mut flat = Vec::new();
        for n in nodes {
            flat.extend(unwrap_or_clone::<A, P>(n).into_leaf());
        }
        let mut items = flat.into_iter();
        for &c in counts {
            let mut leaf = Vec::with_capacity(B);
            leaf.extend(items.by_ref().take(c));
            out.push(P::new(Node::Leaf(leaf)));
        }
    } else {
        let mut flat = Vec::new();
        for n in nodes {
            flat.extend(unwrap_or_clone::<A, P>(n).into_branch().kids);
        }
        let mut items = flat.into_iter();
        for &c in counts {
            let mut kids = Vec::with_capacity(B);
            kids.extend(items.by_ref().take(c));
            out.push(P::new(Node::Branch(Branch::from_kids(kids, height))));
        }
    }
    out
}
