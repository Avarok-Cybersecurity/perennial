//! Mutable iterators: elements ([`IterMut`]) and contiguous runs ([`ChunksMut`]).
//!
//! Creating one unshares the runs it will visit and collects disjoint `&mut` slices to them.

use alloc::vec::{IntoIter, Vec};
use core::iter::FusedIterator;
use core::marker::PhantomData;
use core::slice;

use super::GenericVector;
use crate::shared_ptr::SharedPointerKind;

/// An iterator over mutable references to the elements of a vector.
pub struct IterMut<'a, A, P: SharedPointerKind> {
    runs: IntoIter<&'a mut [A]>,
    front: slice::IterMut<'a, A>,
    back: slice::IterMut<'a, A>,
    remaining: usize,
    kind: PhantomData<P>,
}

impl<'a, A, P: SharedPointerKind> IterMut<'a, A, P> {
    pub(crate) fn from_runs(runs: Vec<&'a mut [A]>) -> Self {
        let remaining = runs.iter().map(|r| r.len()).sum();
        IterMut {
            runs: runs.into_iter(),
            front: Default::default(),
            back: Default::default(),
            remaining,
            kind: PhantomData,
        }
    }
}

impl<'a, A, P: SharedPointerKind> Iterator for IterMut<'a, A, P> {
    type Item = &'a mut A;

    fn next(&mut self) -> Option<&'a mut A> {
        loop {
            if let Some(x) = self.front.next() {
                self.remaining -= 1;
                return Some(x);
            }
            match self.runs.next() {
                Some(run) => self.front = run.iter_mut(),
                None => {
                    let x = self.back.next()?;
                    self.remaining -= 1;
                    return Some(x);
                }
            }
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.remaining, Some(self.remaining))
    }
}

impl<'a, A, P: SharedPointerKind> DoubleEndedIterator for IterMut<'a, A, P> {
    fn next_back(&mut self) -> Option<&'a mut A> {
        loop {
            if let Some(x) = self.back.next_back() {
                self.remaining -= 1;
                return Some(x);
            }
            match self.runs.next_back() {
                Some(run) => self.back = run.iter_mut(),
                None => {
                    let x = self.front.next_back()?;
                    self.remaining -= 1;
                    return Some(x);
                }
            }
        }
    }
}

impl<A, P: SharedPointerKind> ExactSizeIterator for IterMut<'_, A, P> {}
impl<A, P: SharedPointerKind> FusedIterator for IterMut<'_, A, P> {}

/// An iterator over the contiguous runs of a vector as mutable slices, in order.
pub struct ChunksMut<'a, A, P: SharedPointerKind> {
    runs: IntoIter<&'a mut [A]>,
    kind: PhantomData<P>,
}

impl<'a, A, P: SharedPointerKind> Iterator for ChunksMut<'a, A, P> {
    type Item = &'a mut [A];

    fn next(&mut self) -> Option<&'a mut [A]> {
        self.runs.next()
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.runs.size_hint()
    }
}

impl<'a, A, P: SharedPointerKind> DoubleEndedIterator for ChunksMut<'a, A, P> {
    fn next_back(&mut self) -> Option<&'a mut [A]> {
        self.runs.next_back()
    }
}

impl<A, P: SharedPointerKind> FusedIterator for ChunksMut<'_, A, P> {}

impl<A: Clone, P: SharedPointerKind> GenericVector<A, P> {
    /// An iterator over mutable references to the elements; shared storage is copied first.
    pub fn iter_mut(&mut self) -> IterMut<'_, A, P> {
        IterMut::from_runs(self.bare_runs_mut())
    }

    /// The contiguous runs of the vector as mutable slices, in order.
    pub fn leaves_mut(&mut self) -> ChunksMut<'_, A, P> {
        ChunksMut {
            runs: self.bare_runs_mut().into_iter(),
            kind: PhantomData,
        }
    }

    fn bare_runs_mut(&mut self) -> Vec<&mut [A]> {
        let len = self.len();
        self.runs_mut(0..len).into_iter().map(|(_, r)| r).collect()
    }
}
