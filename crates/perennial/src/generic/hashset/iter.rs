//! The set's iterators (not double-ended; exact `size_hint`).

use core::iter::FusedIterator;

use crate::generic::hashmap;
use crate::shared_ptr::SharedPointerKind;

/// An iterator over `&A`.
pub struct Iter<'a, A, P: SharedPointerKind> {
    keys: hashmap::Keys<'a, A, (), P>,
}

impl<'a, A, P: SharedPointerKind> Iter<'a, A, P> {
    pub(crate) fn new(keys: hashmap::Keys<'a, A, (), P>) -> Self {
        Iter { keys }
    }
}

impl<A, P: SharedPointerKind> Clone for Iter<'_, A, P> {
    fn clone(&self) -> Self {
        Iter {
            keys: self.keys.clone(),
        }
    }
}

impl<'a, A, P: SharedPointerKind> Iterator for Iter<'a, A, P> {
    type Item = &'a A;

    #[inline]
    fn next(&mut self) -> Option<&'a A> {
        self.keys.next()
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.keys.size_hint()
    }
}

impl<A, P: SharedPointerKind> ExactSizeIterator for Iter<'_, A, P> {}
impl<A, P: SharedPointerKind> FusedIterator for Iter<'_, A, P> {}

/// A consuming iterator over `A`.
pub struct ConsumingIter<A, P: SharedPointerKind> {
    items: hashmap::ConsumingIter<(A, ()), P>,
}

impl<A: Clone, P: SharedPointerKind> ConsumingIter<A, P> {
    pub(crate) fn new(items: hashmap::ConsumingIter<(A, ()), P>) -> Self {
        ConsumingIter { items }
    }
}

impl<A: Clone, P: SharedPointerKind> Clone for ConsumingIter<A, P> {
    fn clone(&self) -> Self {
        ConsumingIter {
            items: self.items.clone(),
        }
    }
}

impl<A: Clone, P: SharedPointerKind> Iterator for ConsumingIter<A, P> {
    type Item = A;

    #[inline]
    fn next(&mut self) -> Option<A> {
        self.items.next().map(|(a, ())| a)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.items.size_hint()
    }
}

impl<A: Clone, P: SharedPointerKind> ExactSizeIterator for ConsumingIter<A, P> {}
impl<A: Clone, P: SharedPointerKind> FusedIterator for ConsumingIter<A, P> {}
