//! The map's iterators. All visit entries in the same order for a given map value; none
//! is double-ended; every `size_hint` is exact.

use core::iter::FusedIterator;

use super::walk::{Drain, Walk, WalkMut};
use crate::shared_ptr::SharedPointerKind;

/// An iterator over `(&K, &V)` pairs.
pub struct Iter<'a, K, V, P: SharedPointerKind> {
    walk: Walk<'a, (K, V), P>,
}

impl<'a, K, V, P: SharedPointerKind> Iter<'a, K, V, P> {
    pub(crate) fn new(walk: Walk<'a, (K, V), P>) -> Self {
        Iter { walk }
    }
}

impl<K, V, P: SharedPointerKind> Clone for Iter<'_, K, V, P> {
    fn clone(&self) -> Self {
        Iter {
            walk: self.walk.clone(),
        }
    }
}

impl<'a, K, V, P: SharedPointerKind> Iterator for Iter<'a, K, V, P> {
    type Item = (&'a K, &'a V);

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        self.walk.next().map(|(_, (k, v))| (k, v))
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.walk.size_hint()
    }
}

impl<K, V, P: SharedPointerKind> ExactSizeIterator for Iter<'_, K, V, P> {
    fn len(&self) -> usize {
        self.walk.len()
    }
}

impl<K, V, P: SharedPointerKind> FusedIterator for Iter<'_, K, V, P> {}

/// An iterator over `(&K, &mut V)` pairs; unshares the nodes it visits.
pub struct IterMut<'a, K, V, P: SharedPointerKind> {
    walk: WalkMut<'a, (K, V), P>,
}

impl<'a, K: Clone, V: Clone, P: SharedPointerKind> IterMut<'a, K, V, P> {
    pub(crate) fn new(walk: WalkMut<'a, (K, V), P>) -> Self {
        IterMut { walk }
    }
}

impl<'a, K: Clone, V: Clone, P: SharedPointerKind> Iterator for IterMut<'a, K, V, P> {
    type Item = (&'a K, &'a mut V);

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        self.walk.next().map(|(k, v)| (&*k, v))
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.walk.size_hint()
    }
}

impl<K: Clone, V: Clone, P: SharedPointerKind> ExactSizeIterator for IterMut<'_, K, V, P> {
    fn len(&self) -> usize {
        self.walk.len()
    }
}

impl<K: Clone, V: Clone, P: SharedPointerKind> FusedIterator for IterMut<'_, K, V, P> {}

/// An iterator over the keys of a map.
pub struct Keys<'a, K, V, P: SharedPointerKind> {
    it: Iter<'a, K, V, P>,
}

impl<'a, K, V, P: SharedPointerKind> Keys<'a, K, V, P> {
    pub(crate) fn new(it: Iter<'a, K, V, P>) -> Self {
        Keys { it }
    }
}

impl<K, V, P: SharedPointerKind> Clone for Keys<'_, K, V, P> {
    fn clone(&self) -> Self {
        Keys {
            it: self.it.clone(),
        }
    }
}

impl<'a, K, V, P: SharedPointerKind> Iterator for Keys<'a, K, V, P> {
    type Item = &'a K;

    #[inline]
    fn next(&mut self) -> Option<&'a K> {
        self.it.next().map(|(k, _)| k)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.it.size_hint()
    }
}

impl<K, V, P: SharedPointerKind> ExactSizeIterator for Keys<'_, K, V, P> {}
impl<K, V, P: SharedPointerKind> FusedIterator for Keys<'_, K, V, P> {}

/// An iterator over the values of a map.
pub struct Values<'a, K, V, P: SharedPointerKind> {
    it: Iter<'a, K, V, P>,
}

impl<'a, K, V, P: SharedPointerKind> Values<'a, K, V, P> {
    pub(crate) fn new(it: Iter<'a, K, V, P>) -> Self {
        Values { it }
    }
}

impl<K, V, P: SharedPointerKind> Clone for Values<'_, K, V, P> {
    fn clone(&self) -> Self {
        Values {
            it: self.it.clone(),
        }
    }
}

impl<'a, K, V, P: SharedPointerKind> Iterator for Values<'a, K, V, P> {
    type Item = &'a V;

    #[inline]
    fn next(&mut self) -> Option<&'a V> {
        self.it.next().map(|(_, v)| v)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.it.size_hint()
    }
}

impl<K, V, P: SharedPointerKind> ExactSizeIterator for Values<'_, K, V, P> {}
impl<K, V, P: SharedPointerKind> FusedIterator for Values<'_, K, V, P> {}

/// A consuming iterator over the items `A` (`(K, V)` for maps) of a collection.
pub struct ConsumingIter<A, P: SharedPointerKind> {
    drain: Drain<A, P>,
}

impl<A: Clone, P: SharedPointerKind> ConsumingIter<A, P> {
    pub(crate) fn new(drain: Drain<A, P>) -> Self {
        ConsumingIter { drain }
    }
}

impl<A: Clone, P: SharedPointerKind> Clone for ConsumingIter<A, P> {
    fn clone(&self) -> Self {
        ConsumingIter {
            drain: self.drain.clone(),
        }
    }
}

impl<A: Clone, P: SharedPointerKind> Iterator for ConsumingIter<A, P> {
    type Item = A;

    #[inline]
    fn next(&mut self) -> Option<A> {
        self.drain.next().map(|(_, item)| item)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.drain.size_hint()
    }
}

impl<A: Clone, P: SharedPointerKind> ExactSizeIterator for ConsumingIter<A, P> {
    fn len(&self) -> usize {
        self.drain.len()
    }
}

impl<A: Clone, P: SharedPointerKind> FusedIterator for ConsumingIter<A, P> {}
