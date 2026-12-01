//! The consuming iterator.

use alloc::vec::IntoIter;
use core::iter::FusedIterator;

use super::GenericVector;
use crate::shared_ptr::SharedPointerKind;

/// An iterator that moves the elements out of a vector (cloning those still shared).
pub struct ConsumingIter<A, P: SharedPointerKind> {
    front: IntoIter<A>,
    rest: GenericVector<A, P>,
    back: IntoIter<A>,
}

impl<A: Clone, P: SharedPointerKind> Clone for ConsumingIter<A, P> {
    fn clone(&self) -> Self {
        ConsumingIter {
            front: self.front.clone(),
            rest: self.rest.clone(),
            back: self.back.clone(),
        }
    }
}

impl<A: Clone, P: SharedPointerKind> Iterator for ConsumingIter<A, P> {
    type Item = A;

    fn next(&mut self) -> Option<A> {
        loop {
            if let Some(x) = self.front.next() {
                return Some(x);
            }
            match self.rest.pop_front_chunk() {
                Some(run) => self.front = run.into_iter(),
                None => return self.back.next(),
            }
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let n = self.len();
        (n, Some(n))
    }
}

impl<A: Clone, P: SharedPointerKind> DoubleEndedIterator for ConsumingIter<A, P> {
    fn next_back(&mut self) -> Option<A> {
        loop {
            if let Some(x) = self.back.next_back() {
                return Some(x);
            }
            match self.rest.pop_back_chunk() {
                Some(run) => self.back = run.into_iter(),
                None => return self.front.next_back(),
            }
        }
    }
}

impl<A: Clone, P: SharedPointerKind> ExactSizeIterator for ConsumingIter<A, P> {
    fn len(&self) -> usize {
        self.front.len() + self.rest.len() + self.back.len()
    }
}

impl<A: Clone, P: SharedPointerKind> FusedIterator for ConsumingIter<A, P> {}

impl<A: Clone, P: SharedPointerKind> IntoIterator for GenericVector<A, P> {
    type Item = A;
    type IntoIter = ConsumingIter<A, P>;

    fn into_iter(self) -> ConsumingIter<A, P> {
        ConsumingIter {
            front: alloc::vec::Vec::new().into_iter(),
            rest: self,
            back: alloc::vec::Vec::new().into_iter(),
        }
    }
}
