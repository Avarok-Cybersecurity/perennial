//! Borrowing iterators: elements ([`Iter`]) and contiguous runs ([`Chunks`]).
//!
//! Both walk whole runs (leaves and buffers): the inner loop is a slice iterator, and the
//! tree is descended once per run.

use alloc::vec::Vec;
use core::iter::FusedIterator;
use core::slice;

use super::GenericVector;
use crate::shared_ptr::SharedPointerKind;

/// Where a read cursor finds the run holding an index.
pub(crate) enum Source<'a, A, P: SharedPointerKind> {
    /// The vector's own leaves.
    Vector(&'a GenericVector<A, P>),
    /// Runs already cut out of a vector (by a split `FocusMut`), with their start indices.
    Runs(Vec<(usize, &'a [A])>),
}

impl<A, P: SharedPointerKind> Clone for Source<'_, A, P> {
    fn clone(&self) -> Self {
        match self {
            Source::Vector(v) => Source::Vector(*v),
            Source::Runs(r) => Source::Runs(r.clone()),
        }
    }
}

impl<'a, A, P: SharedPointerKind> Source<'a, A, P> {
    /// The run holding `index` and the index of its first element.
    pub(crate) fn run_at(&self, index: usize) -> (usize, &'a [A]) {
        match self {
            Source::Vector(v) => {
                let v: &'a GenericVector<A, P> = v;
                v.chunk_at(index)
            }
            Source::Runs(runs) => {
                let k = runs.partition_point(|(s, _)| *s <= index) - 1;
                runs[k]
            }
        }
    }
}

/// An iterator over references to the elements of a vector (or a focus' view).
pub struct Iter<'a, A, P: SharedPointerKind> {
    src: Source<'a, A, P>,
    front: slice::Iter<'a, A>,
    back: slice::Iter<'a, A>,
    /// The not-yet-fetched index range.
    lo: usize,
    hi: usize,
}

impl<'a, A, P: SharedPointerKind> Iter<'a, A, P> {
    pub(crate) fn new(src: Source<'a, A, P>, lo: usize, hi: usize) -> Self {
        Iter {
            src,
            front: [].iter(),
            back: [].iter(),
            lo,
            hi,
        }
    }

    /// The part of the run at `index` that lies in `lo..hi`, and its start.
    fn fetch(&self, index: usize) -> (usize, &'a [A]) {
        let (start, run) = self.src.run_at(index);
        let from = start.max(self.lo);
        let to = (start + run.len()).min(self.hi);
        (from, &run[from - start..to - start])
    }
}

impl<A, P: SharedPointerKind> Clone for Iter<'_, A, P> {
    fn clone(&self) -> Self {
        Iter {
            src: self.src.clone(),
            front: self.front.clone(),
            back: self.back.clone(),
            lo: self.lo,
            hi: self.hi,
        }
    }
}

impl<'a, A, P: SharedPointerKind> Iterator for Iter<'a, A, P> {
    type Item = &'a A;

    #[inline]
    fn next(&mut self) -> Option<&'a A> {
        loop {
            if let Some(x) = self.front.next() {
                return Some(x);
            }
            if self.lo >= self.hi {
                return self.back.next();
            }
            let (_, run) = self.fetch(self.lo);
            self.lo += run.len();
            self.front = run.iter();
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let n = self.len();
        (n, Some(n))
    }

    fn fold<Acc, F: FnMut(Acc, &'a A) -> Acc>(mut self, init: Acc, mut f: F) -> Acc {
        let front = core::mem::replace(&mut self.front, [].iter());
        let mut acc = front.fold(init, &mut f);
        while self.lo < self.hi {
            let (_, run) = self.fetch(self.lo);
            self.lo += run.len();
            acc = run.iter().fold(acc, &mut f);
        }
        self.back.fold(acc, f)
    }
}

impl<'a, A, P: SharedPointerKind> DoubleEndedIterator for Iter<'a, A, P> {
    fn next_back(&mut self) -> Option<&'a A> {
        loop {
            if let Some(x) = self.back.next_back() {
                return Some(x);
            }
            if self.lo >= self.hi {
                return self.front.next_back();
            }
            let (from, run) = self.fetch(self.hi - 1);
            self.hi = from;
            self.back = run.iter();
        }
    }
}

impl<A, P: SharedPointerKind> ExactSizeIterator for Iter<'_, A, P> {
    fn len(&self) -> usize {
        self.front.len() + (self.hi - self.lo) + self.back.len()
    }
}

impl<A, P: SharedPointerKind> FusedIterator for Iter<'_, A, P> {}

/// An iterator over the contiguous runs of a vector, in order, covering every element once.
pub struct Chunks<'a, A, P: SharedPointerKind> {
    vector: &'a GenericVector<A, P>,
    lo: usize,
    hi: usize,
}

impl<'a, A, P: SharedPointerKind> Chunks<'a, A, P> {
    pub(crate) fn new(vector: &'a GenericVector<A, P>) -> Self {
        Chunks {
            vector,
            lo: 0,
            hi: vector.len(),
        }
    }
}

impl<'a, A, P: SharedPointerKind> Iterator for Chunks<'a, A, P> {
    type Item = &'a [A];

    fn next(&mut self) -> Option<&'a [A]> {
        if self.lo >= self.hi {
            return None;
        }
        let (start, run) = self.vector.chunk_at(self.lo);
        let run = &run[self.lo - start..(self.hi - start).min(run.len())];
        self.lo += run.len();
        Some(run)
    }
}

impl<'a, A, P: SharedPointerKind> DoubleEndedIterator for Chunks<'a, A, P> {
    fn next_back(&mut self) -> Option<&'a [A]> {
        if self.lo >= self.hi {
            return None;
        }
        let (start, run) = self.vector.chunk_at(self.hi - 1);
        let from = start.max(self.lo);
        let run = &run[from - start..self.hi - start];
        self.hi = from;
        Some(run)
    }
}

impl<A, P: SharedPointerKind> FusedIterator for Chunks<'_, A, P> {}

impl<A, P: SharedPointerKind> GenericVector<A, P> {
    /// An iterator over references to the elements. O(1) to create.
    #[must_use]
    pub fn iter(&self) -> Iter<'_, A, P> {
        Iter::new(Source::Vector(self), 0, self.len())
    }

    /// The contiguous runs that together cover the vector, in order. Run lengths are this
    /// implementation's own (leaves of up to 64 elements and the end buffers).
    #[must_use]
    pub fn leaves(&self) -> Chunks<'_, A, P> {
        Chunks::new(self)
    }
}
