//! The consuming iterator: subtrees are opened lazily from either end; a
//! uniquely owned node is taken apart without cloning, a shared one is copied.

use alloc::collections::VecDeque;
use alloc::vec::{self, Vec};
use core::iter::FusedIterator;

use super::node::{Child, Node, NodePtr};
use super::GenericOrdMap;
use crate::shared_ptr::SharedPointerKind;

mod sealed {
    pub trait Sealed {}
}

/// The item type of a map's [`ConsumingIter`]: a `(key, value)` tuple. Lets
/// the iterator keep im's one-parameter shape, `ConsumingIter<(K, V), P>`.
pub trait Pair: sealed::Sealed {
    /// The key type.
    type Key;
    /// The value type.
    type Value;
}

impl<K, V> sealed::Sealed for (K, V) {}
impl<K, V> Pair for (K, V) {
    type Key = K;
    type Value = V;
}

type Entries<A> = vec::IntoIter<(<A as Pair>::Key, <A as Pair>::Value)>;

/// A consuming iterator over the entries of a map, in ascending key order.
pub struct ConsumingIter<A: Pair, P: SharedPointerKind> {
    pending: VecDeque<NodePtr<A::Key, A::Value, P>>,
    front: Entries<A>,
    back: Entries<A>,
    remaining: usize,
}

enum Opened<K, V, P: SharedPointerKind> {
    Leaf(Vec<(K, V)>),
    Branch(Vec<Child<K, V, P>>),
}

fn open<K: Clone, V: Clone, P: SharedPointerKind>(ptr: NodePtr<K, V, P>) -> Opened<K, V, P> {
    match P::try_unwrap(ptr) {
        Ok(Node::Leaf(e)) => Opened::Leaf(e),
        Ok(Node::Branch(b)) => Opened::Branch(b.children),
        Err(shared) => match &*shared {
            Node::Leaf(e) => Opened::Leaf(e.clone()),
            Node::Branch(b) => Opened::Branch(b.children.clone()),
        },
    }
}

impl<K, V, P: SharedPointerKind> ConsumingIter<(K, V), P> {
    pub(crate) fn new(map: GenericOrdMap<K, V, P>) -> Self {
        let remaining = map.len();
        ConsumingIter {
            pending: map.root.into_iter().collect(),
            front: Vec::new().into_iter(),
            back: Vec::new().into_iter(),
            remaining,
        }
    }
}

impl<K: Clone, V: Clone, P: SharedPointerKind> Iterator for ConsumingIter<(K, V), P> {
    type Item = (K, V);

    fn next(&mut self) -> Option<(K, V)> {
        while self.remaining > 0 {
            if let Some(x) = self.front.next() {
                self.remaining -= 1;
                return Some(x);
            }
            let Some(ptr) = self.pending.pop_front() else {
                self.remaining -= 1;
                return self.back.next();
            };
            match open::<K, V, P>(ptr) {
                Opened::Leaf(e) => self.front = e.into_iter(),
                Opened::Branch(c) => c
                    .into_iter()
                    .rev()
                    .for_each(|c| self.pending.push_front(c.node)),
            }
        }
        None
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.remaining, Some(self.remaining))
    }
}

impl<K: Clone, V: Clone, P: SharedPointerKind> DoubleEndedIterator for ConsumingIter<(K, V), P> {
    fn next_back(&mut self) -> Option<(K, V)> {
        while self.remaining > 0 {
            if let Some(x) = self.back.next_back() {
                self.remaining -= 1;
                return Some(x);
            }
            let Some(ptr) = self.pending.pop_back() else {
                self.remaining -= 1;
                return self.front.next_back();
            };
            match open::<K, V, P>(ptr) {
                Opened::Leaf(e) => self.back = e.into_iter(),
                Opened::Branch(c) => c.into_iter().for_each(|c| self.pending.push_back(c.node)),
            }
        }
        None
    }
}

impl<K: Clone, V: Clone, P: SharedPointerKind> ExactSizeIterator for ConsumingIter<(K, V), P> {}
impl<K: Clone, V: Clone, P: SharedPointerKind> FusedIterator for ConsumingIter<(K, V), P> {}

impl<K: Clone, V: Clone, P: SharedPointerKind> Clone for ConsumingIter<(K, V), P> {
    fn clone(&self) -> Self {
        ConsumingIter {
            pending: self.pending.clone(),
            front: self.front.clone(),
            back: self.back.clone(),
            remaining: self.remaining,
        }
    }
}
