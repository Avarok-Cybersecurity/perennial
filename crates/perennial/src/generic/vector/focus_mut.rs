//! [`FocusMut`]: a write cursor that can be split into non-overlapping cursors.
//!
//! An unsplit cursor holds the vector and unshares only what it writes. Splitting cuts the
//! viewed range into disjoint mutable runs, which the two halves then own.

use alloc::vec::Vec;
use core::mem;
use core::ops::{Range, RangeBounds};

use super::focus::{view_range, Focus};
use super::iter::Source;
use super::iter_mut::IterMut;
use super::picks::{clip, split_runs};
use super::GenericVector;
use crate::shared_ptr::SharedPointerKind;

pub(super) const OOB: &str = "index out of bounds";

pub(super) enum Inner<'a, A, P: SharedPointerKind> {
    /// The view `start..start + len` of a whole vector.
    Whole {
        vector: &'a mut GenericVector<A, P>,
        start: usize,
        len: usize,
    },
    /// Disjoint runs with their view-relative starts, covering `0..len` in order.
    Runs {
        runs: Vec<(usize, &'a mut [A])>,
        len: usize,
    },
}

/// A write cursor over a vector or a sub-range of one.
pub struct FocusMut<'a, A, P: SharedPointerKind> {
    pub(super) inner: Inner<'a, A, P>,
}

impl<'a, A: Clone, P: SharedPointerKind> FocusMut<'a, A, P> {
    /// A write cursor over the whole vector; the same as [`GenericVector::focus_mut`].
    pub fn new(vector: &'a mut GenericVector<A, P>) -> Self {
        let len = vector.len();
        FocusMut {
            inner: Inner::Whole {
                vector,
                start: 0,
                len,
            },
        }
    }

    /// The number of elements in view.
    #[must_use]
    pub fn len(&self) -> usize {
        match &self.inner {
            Inner::Whole { len, .. } | Inner::Runs { len, .. } => *len,
        }
    }

    /// True when the view is empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The element at `index` of the view, or `None` past its end.
    pub fn get(&mut self, index: usize) -> Option<&A> {
        self.get_mut(index).map(|x| &*x)
    }

    /// A mutable reference to the element at `index` of the view, or `None` past its end.
    pub fn get_mut(&mut self, index: usize) -> Option<&mut A> {
        if index >= self.len() {
            return None;
        }
        let (range, run) = self.run_at(index);
        Some(&mut run[index - range.start])
    }

    /// The element at `index` of the view.
    ///
    /// # Panics
    /// When `index` is past the end of the view.
    #[allow(clippy::should_implement_trait)]
    pub fn index(&mut self, index: usize) -> &A {
        self.get(index).expect(OOB)
    }

    /// A mutable reference to the element at `index` of the view.
    ///
    /// # Panics
    /// When `index` is past the end of the view.
    #[allow(clippy::should_implement_trait)]
    pub fn index_mut(&mut self, index: usize) -> &mut A {
        self.get_mut(index).expect(OOB)
    }

    /// Replaces the element at `index`, returning the old one; `None` (and no change) when
    /// `index` is out of range.
    pub fn set(&mut self, index: usize, value: A) -> Option<A> {
        self.get_mut(index).map(|x| mem::replace(x, value))
    }

    /// The contiguous run holding `index`, clipped to the view, and the view range it covers.
    ///
    /// # Panics
    /// When `index` is past the end of the view.
    pub fn chunk_at(&mut self, index: usize) -> (Range<usize>, &mut [A]) {
        assert!(
            index < self.len(),
            "vector::FocusMut::chunk_at: index out of bounds"
        );
        self.run_at(index)
    }

    /// Restricts the view to `range` (relative to the view), like `&mut slice[range]`.
    ///
    /// # Panics
    /// When the range does not lie inside the view.
    #[must_use]
    pub fn narrow<R: RangeBounds<usize>>(self, range: R) -> Self {
        let r = view_range(
            &range,
            self.len(),
            "vector::FocusMut::narrow: range out of bounds",
        );
        let inner = match self.inner {
            Inner::Whole { vector, start, .. } => Inner::Whole {
                vector,
                start: start + r.start,
                len: r.len(),
            },
            Inner::Runs { runs, .. } => Inner::Runs {
                runs: clip(runs, r.clone()),
                len: r.len(),
            },
        };
        FocusMut { inner }
    }

    /// Splits the view into `[0, index)` and `[index, len)`; `index == len` is allowed.
    ///
    /// # Panics
    /// When `index > len`.
    #[must_use]
    pub fn split_at(self, index: usize) -> (Self, Self) {
        let len = self.len();
        assert!(
            index <= len,
            "vector::FocusMut::split_at: index out of bounds"
        );
        let (lo, hi) = split_runs(self.into_runs(), index);
        let make = |runs, len| FocusMut {
            inner: Inner::Runs { runs, len },
        };
        (make(lo, index), make(hi, len - index))
    }

    /// The read-only cursor over the same view.
    #[must_use]
    pub fn unmut(self) -> Focus<'a, A, P> {
        match self.inner {
            Inner::Whole { vector, start, len } => {
                let vector: &'a GenericVector<A, P> = vector;
                Focus::over(Source::Vector(vector), start, len)
            }
            Inner::Runs { runs, len } => {
                let runs = runs.into_iter().map(|(s, r)| (s, &*r)).collect();
                Focus::over(Source::Runs(runs), 0, len)
            }
        }
    }

    /// The view as disjoint mutable runs with view-relative starts.
    fn into_runs(self) -> Vec<(usize, &'a mut [A])> {
        match self.inner {
            Inner::Whole { vector, start, len } => {
                let runs = vector.runs_mut(start..start + len);
                runs.into_iter().map(|(s, r)| (s - start, r)).collect()
            }
            Inner::Runs { runs, .. } => runs,
        }
    }

    /// The run holding `index` (< len), clipped to the view, and its view range.
    fn run_at(&mut self, index: usize) -> (Range<usize>, &mut [A]) {
        match &mut self.inner {
            Inner::Whole { vector, start, len } => {
                let (s, run) = vector.chunk_mut_at(*start + index);
                let lo = s.max(*start);
                let hi = (s + run.len()).min(*start + *len);
                (lo - *start..hi - *start, &mut run[lo - s..hi - s])
            }
            Inner::Runs { runs, .. } => {
                let k = runs.partition_point(|(s, _)| *s <= index) - 1;
                let (s, run) = &mut runs[k];
                (*s..*s + run.len(), &mut **run)
            }
        }
    }
}

impl<'a, A: Clone, P: SharedPointerKind> IntoIterator for FocusMut<'a, A, P> {
    type Item = &'a mut A;
    type IntoIter = IterMut<'a, A, P>;

    fn into_iter(self) -> IterMut<'a, A, P> {
        IterMut::from_runs(self.into_runs().into_iter().map(|(_, r)| r).collect())
    }
}

impl<A: Clone, P: SharedPointerKind> GenericVector<A, P> {
    /// A write cursor over the whole vector.
    pub fn focus_mut(&mut self) -> FocusMut<'_, A, P> {
        FocusMut::new(self)
    }
}
