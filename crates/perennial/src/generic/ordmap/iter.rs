//! Borrowing iterators: a small stack of (branch, child index) per end, no
//! parent pointers. Each end is set up on first use, at a position found
//! through the child counts, and the two ends stop when their positions meet.

use alloc::vec::Vec;
use core::fmt;
use core::iter::FusedIterator;
use core::slice;

use super::node::{locate, Branch, Node};
use crate::shared_ptr::SharedPointerKind;

/// One end of an iteration: the path to the current leaf and the unvisited
/// part of that leaf.
struct Cursor<'a, K, V, P: SharedPointerKind> {
    stack: Vec<(&'a Branch<K, V, P>, usize)>,
    leaf: slice::Iter<'a, (K, V)>,
}

impl<K, V, P: SharedPointerKind> Clone for Cursor<'_, K, V, P> {
    fn clone(&self) -> Self {
        Cursor {
            stack: self.stack.clone(),
            leaf: self.leaf.clone(),
        }
    }
}

impl<'a, K, V, P: SharedPointerKind> Cursor<'a, K, V, P> {
    /// A cursor whose leaf part starts at entry `index` (front) or ends just
    /// after it (back). `index` must be below the tree's length.
    fn at(root: &'a Node<K, V, P>, mut index: usize, front: bool) -> Self {
        let mut stack = Vec::with_capacity(root.height());
        let mut node = root;
        loop {
            match node {
                Node::Leaf(e) => {
                    let leaf = if front { &e[index..] } else { &e[..=index] };
                    return Cursor {
                        stack,
                        leaf: leaf.iter(),
                    };
                }
                Node::Branch(b) => {
                    let (i, rest) = locate(&b.children, index).expect("index below length");
                    index = rest;
                    stack.push((b, i));
                    node = &b.children[i].node;
                }
            }
        }
    }

    /// Moves to the next leaf in the given direction; false at the end.
    fn step(&mut self, forward: bool) -> bool {
        while let Some((b, i)) = self.stack.last_mut() {
            let b: &'a Branch<K, V, P> = b;
            let next = if forward { *i + 1 } else { i.wrapping_sub(1) };
            if next >= b.children.len() {
                self.stack.pop();
                continue;
            }
            *i = next;
            let mut node: &'a Node<K, V, P> = &b.children[next].node;
            loop {
                match node {
                    Node::Leaf(e) => {
                        self.leaf = e.iter();
                        return true;
                    }
                    Node::Branch(c) => {
                        let j = if forward { 0 } else { c.children.len() - 1 };
                        self.stack.push((c, j));
                        node = &c.children[j].node;
                    }
                }
            }
        }
        false
    }

    fn next_front(&mut self) -> Option<&'a (K, V)> {
        loop {
            if let Some(x) = self.leaf.next() {
                return Some(x);
            }
            if !self.step(true) {
                return None;
            }
        }
    }

    fn next_back(&mut self) -> Option<&'a (K, V)> {
        loop {
            if let Some(x) = self.leaf.next_back() {
                return Some(x);
            }
            if !self.step(false) {
                return None;
            }
        }
    }
}

/// An iterator over the entries of a map, or a key range of it, in ascending
/// key order. Exact-size and double-ended.
pub struct Iter<'a, K, V, P: SharedPointerKind> {
    root: Option<&'a Node<K, V, P>>,
    lo: usize,
    hi: usize,
    front: Option<Cursor<'a, K, V, P>>,
    back: Option<Cursor<'a, K, V, P>>,
}

/// The iterator `range` returns: the same type as [`Iter`].
pub type RangedIter<'a, K, V, P> = Iter<'a, K, V, P>;

impl<'a, K, V, P: SharedPointerKind> Iter<'a, K, V, P> {
    /// Iterates entries at positions `lo..hi`.
    pub(crate) fn new(root: Option<&'a Node<K, V, P>>, lo: usize, hi: usize) -> Self {
        Iter {
            root,
            lo,
            hi: hi.max(lo),
            front: None,
            back: None,
        }
    }

    pub(crate) fn next_entry(&mut self) -> Option<&'a (K, V)> {
        if self.lo >= self.hi {
            return None;
        }
        let (root, lo) = (self.root?, self.lo);
        let cursor = self.front.get_or_insert_with(|| Cursor::at(root, lo, true));
        self.lo += 1;
        cursor.next_front()
    }

    pub(crate) fn next_entry_back(&mut self) -> Option<&'a (K, V)> {
        if self.lo >= self.hi {
            return None;
        }
        let (root, last) = (self.root?, self.hi - 1);
        let cursor = self
            .back
            .get_or_insert_with(|| Cursor::at(root, last, false));
        self.hi -= 1;
        cursor.next_back()
    }
}

impl<K, V, P: SharedPointerKind> Clone for Iter<'_, K, V, P> {
    fn clone(&self) -> Self {
        Iter {
            root: self.root,
            lo: self.lo,
            hi: self.hi,
            front: self.front.clone(),
            back: self.back.clone(),
        }
    }
}

impl<'a, K, V, P: SharedPointerKind> Iterator for Iter<'a, K, V, P> {
    type Item = (&'a K, &'a V);

    fn next(&mut self) -> Option<Self::Item> {
        self.next_entry().map(|(k, v)| (k, v))
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let n = self.hi - self.lo;
        (n, Some(n))
    }
}

impl<K, V, P: SharedPointerKind> DoubleEndedIterator for Iter<'_, K, V, P> {
    fn next_back(&mut self) -> Option<Self::Item> {
        self.next_entry_back().map(|(k, v)| (k, v))
    }
}

impl<K, V, P: SharedPointerKind> ExactSizeIterator for Iter<'_, K, V, P> {}
impl<K, V, P: SharedPointerKind> FusedIterator for Iter<'_, K, V, P> {}

impl<K: fmt::Debug, V: fmt::Debug, P: SharedPointerKind> fmt::Debug for Iter<'_, K, V, P> {
    /// Lists the entries still to be visited.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.clone()).finish()
    }
}

macro_rules! projection {
    ($(#[$doc:meta])* $name:ident, $item:ty, $pick:expr) => {
        $(#[$doc])*
        pub struct $name<'a, K, V, P: SharedPointerKind> {
            pub(crate) it: Iter<'a, K, V, P>,
        }

        impl<K, V, P: SharedPointerKind> Clone for $name<'_, K, V, P> {
            fn clone(&self) -> Self {
                $name { it: self.it.clone() }
            }
        }

        impl<'a, K, V, P: SharedPointerKind> Iterator for $name<'a, K, V, P> {
            type Item = $item;
            fn next(&mut self) -> Option<Self::Item> {
                self.it.next_entry().map($pick)
            }
            fn size_hint(&self) -> (usize, Option<usize>) {
                self.it.size_hint()
            }
        }

        impl<'a, K, V, P: SharedPointerKind> DoubleEndedIterator for $name<'a, K, V, P> {
            fn next_back(&mut self) -> Option<Self::Item> {
                self.it.next_entry_back().map($pick)
            }
        }

        impl<K, V, P: SharedPointerKind> ExactSizeIterator for $name<'_, K, V, P> {}
        impl<K, V, P: SharedPointerKind> FusedIterator for $name<'_, K, V, P> {}
    };
}

projection!(
    /// An iterator over the keys of a map, ascending.
    Keys,
    &'a K,
    |e: &'a (K, V)| &e.0
);
projection!(
    /// An iterator over the values of a map, in ascending key order.
    Values,
    &'a V,
    |e: &'a (K, V)| &e.1
);
