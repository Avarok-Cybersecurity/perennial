//! Diffing two trees in one ascending pass, skipping shared subtrees.
//!
//! Each side keeps a stack of unvisited subtrees (front on top) and the
//! unvisited part of its current leaf. Two subtrees are skipped together only
//! when both are the next unvisited items of their sides and are the same
//! allocation: then everything before them was visited on both sides and they
//! hold identical entries. A side that is part-way through a leaf never takes
//! part in a skip, and a subtree is opened only when its first key is not
//! greater than the other side's next key, so no change after a shared run is
//! missed.

use alloc::vec::Vec;
use core::cmp::Ordering;

use super::node::{Node, NodePtr};
use super::GenericOrdMap;
use crate::shared_ptr::SharedPointerKind;

/// One step of a raw diff: an entry only on the left, only on the right, or
/// on both sides under equal keys (values not compared).
pub(crate) enum Side<'a, K, V> {
    Left(&'a (K, V)),
    Right(&'a (K, V)),
    Both(&'a (K, V), &'a (K, V)),
}

struct Walk<'a, K, V, P: SharedPointerKind> {
    stack: Vec<(&'a NodePtr<K, V, P>, usize)>,
    slice: &'a [(K, V)],
}

impl<'a, K, V, P: SharedPointerKind> Walk<'a, K, V, P> {
    fn new(root: Option<&'a NodePtr<K, V, P>>) -> Self {
        let stack = root.map(|r| (r, r.height())).into_iter().collect();
        Walk { stack, slice: &[] }
    }

    /// Replaces the top subtree by its children, or makes a top leaf current.
    fn open(&mut self) {
        let (ptr, h) = self
            .stack
            .pop()
            .expect("open is called on a non-empty stack");
        match &**ptr {
            Node::Leaf(e) => self.slice = e,
            Node::Branch(b) => self
                .stack
                .extend(b.children.iter().rev().map(|c| (&c.node, h - 1))),
        }
    }

    fn top_first_key(&self) -> Option<&'a K> {
        let &(ptr, _) = self.stack.last()?;
        ptr.first().map(|e| &e.0)
    }

    fn take(&mut self) -> &'a (K, V) {
        let (head, rest) = self
            .slice
            .split_first()
            .expect("take from a non-empty leaf");
        self.slice = rest;
        head
    }
}

/// The raw pairwise walk behind map and set diffs.
pub(crate) struct RawDiff<'a, K, V, P: SharedPointerKind> {
    left: Walk<'a, K, V, P>,
    right: Walk<'a, K, V, P>,
}

impl<'a, K: Ord, V, P: SharedPointerKind> RawDiff<'a, K, V, P> {
    pub(crate) fn new(left: &'a GenericOrdMap<K, V, P>, right: &'a GenericOrdMap<K, V, P>) -> Self {
        RawDiff {
            left: Walk::new(left.root.as_ref()),
            right: Walk::new(right.root.as_ref()),
        }
    }

    /// The next step, in ascending key order.
    pub(crate) fn step(&mut self) -> Option<Side<'a, K, V>> {
        let (l, r) = (&mut self.left, &mut self.right);
        loop {
            match (l.slice.first(), r.slice.first()) {
                (Some(a), Some(b)) => {
                    return Some(match a.0.cmp(&b.0) {
                        Ordering::Less => Side::Left(l.take()),
                        Ordering::Greater => Side::Right(r.take()),
                        Ordering::Equal => Side::Both(l.take(), r.take()),
                    });
                }
                (Some(a), None) => match r.top_first_key() {
                    Some(k) if *k <= a.0 => r.open(),
                    _ => return Some(Side::Left(l.take())),
                },
                (None, Some(b)) => match l.top_first_key() {
                    Some(k) if *k <= b.0 => l.open(),
                    _ => return Some(Side::Right(r.take())),
                },
                (None, None) => match (l.stack.last(), r.stack.last()) {
                    (None, None) => return None,
                    (Some(_), None) => l.open(),
                    (None, Some(_)) => r.open(),
                    (Some(&(lp, lh)), Some(&(rp, rh))) => {
                        if P::ptr_eq(lp, rp) {
                            l.stack.pop();
                            r.stack.pop();
                            continue;
                        }
                        match l.top_first_key().cmp(&r.top_first_key()) {
                            Ordering::Less => l.open(),
                            Ordering::Greater => r.open(),
                            Ordering::Equal => {
                                if lh >= rh {
                                    l.open();
                                }
                                if rh >= lh {
                                    r.open();
                                }
                            }
                        }
                    }
                },
            }
        }
    }
}

/// One difference between two maps.
#[derive(Debug, PartialEq, Eq)]
pub enum DiffItem<'a, K, V> {
    /// The key is only in the second map.
    Add(&'a K, &'a V),
    /// The key is in both maps with different values.
    Update {
        /// The entry in the first map.
        old: (&'a K, &'a V),
        /// The entry in the second map.
        new: (&'a K, &'a V),
    },
    /// The key is only in the first map.
    Remove(&'a K, &'a V),
}

/// An iterator over the differences between two maps, ascending by key.
pub struct DiffIter<'a, K, V, P: SharedPointerKind> {
    raw: RawDiff<'a, K, V, P>,
}

impl<K: Ord, V, P: SharedPointerKind> GenericOrdMap<K, V, P> {
    /// The edits that turn `self` into `other`, ascending by key. Subtrees the
    /// two maps share are skipped without being compared.
    #[must_use]
    pub fn diff<'a>(&'a self, other: &'a Self) -> DiffIter<'a, K, V, P> {
        DiffIter {
            raw: RawDiff::new(self, other),
        }
    }
}

impl<'a, K: Ord, V: PartialEq, P: SharedPointerKind> Iterator for DiffIter<'a, K, V, P> {
    type Item = DiffItem<'a, K, V>;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            return Some(match self.raw.step()? {
                Side::Left((k, v)) => DiffItem::Remove(k, v),
                Side::Right((k, v)) => DiffItem::Add(k, v),
                Side::Both((k, v), (k2, v2)) if v != v2 => DiffItem::Update {
                    old: (k, v),
                    new: (k2, v2),
                },
                Side::Both(..) => continue,
            });
        }
    }
}

impl<K: Ord, V: PartialEq, P: SharedPointerKind> core::iter::FusedIterator
    for DiffIter<'_, K, V, P>
{
}
