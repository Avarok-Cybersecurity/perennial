//! [`Focus`]: a read cursor that remembers the last run it visited.

use core::ops::{Bound, Range, RangeBounds};

use super::focus_mut::FocusMut;
use super::iter::{Iter, Source};
use super::GenericVector;
use crate::shared_ptr::SharedPointerKind;

/// Panic text of `split_at` past the end of a view.
pub(crate) const SPLIT_OOB: &str = "vector::Focus::split_at: index out of bounds";

/// `range` resolved against a view of `len` elements. Empty ranges inside the view are
/// allowed, as for slices; otherwise im 15.1's texts: a range ending past the view but
/// starting inside it gets the slice-indexing message, any other bad range `out_of_bounds`.
pub(crate) fn view_range<R: RangeBounds<usize>>(
    range: &R,
    len: usize,
    out_of_bounds: &str,
) -> Range<usize> {
    let start = match range.start_bound() {
        Bound::Included(&s) => Some(s),
        Bound::Excluded(&s) => s.checked_add(1),
        Bound::Unbounded => Some(0),
    };
    let end = match range.end_bound() {
        Bound::Included(&e) => e.checked_add(1),
        Bound::Excluded(&e) => Some(e),
        Bound::Unbounded => Some(len),
    };
    match (start, end) {
        (Some(s), Some(e)) if s <= e && e <= len => s..e,
        (Some(s), Some(e)) if s < len && s <= e => {
            panic!("range end index {e} out of range for slice of length {len}")
        }
        _ => panic!("{out_of_bounds}"),
    }
}

/// A read cursor over a vector or a sub-range of one. Reads near the previous one are a
/// single bounds check; narrowing or splitting it never changes the vector.
pub struct Focus<'a, A, P: SharedPointerKind> {
    src: Source<'a, A, P>,
    /// Index in `src` of the view's first element.
    start: usize,
    len: usize,
    /// The last run visited and the `src` index of its first element.
    cache: (usize, &'a [A]),
}

impl<A, P: SharedPointerKind> Clone for Focus<'_, A, P> {
    fn clone(&self) -> Self {
        Focus {
            src: self.src.clone(),
            start: self.start,
            len: self.len,
            cache: self.cache,
        }
    }
}

impl<'a, A, P: SharedPointerKind> Focus<'a, A, P> {
    /// A focus over the whole vector; the same as [`GenericVector::focus`].
    #[must_use]
    pub fn new(vector: &'a GenericVector<A, P>) -> Self {
        Self::over(Source::Vector(vector), 0, vector.len())
    }

    pub(crate) fn over(src: Source<'a, A, P>, start: usize, len: usize) -> Self {
        Focus {
            src,
            start,
            len,
            cache: (0, &[]),
        }
    }

    /// The number of elements in view.
    #[must_use]
    pub fn len(&self) -> usize {
        self.len
    }

    /// True when the view is empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// The element at `index` of the view, or `None` past its end.
    #[inline]
    pub fn get(&mut self, index: usize) -> Option<&A> {
        if index >= self.len {
            return None;
        }
        let at = self.start + index;
        let (s, run) = self.cache;
        if let Some(x) = run.get(at.wrapping_sub(s)) {
            return Some(x);
        }
        self.cache = self.src.run_at(at);
        Some(&self.cache.1[at - self.cache.0])
    }

    /// The element at `index` of the view.
    ///
    /// # Panics
    /// When `index` is past the end of the view.
    #[allow(clippy::should_implement_trait)]
    pub fn index(&mut self, index: usize) -> &A {
        self.get(index).expect("index out of bounds")
    }

    /// The contiguous run holding `index`, clipped to the view, and the view range it covers.
    ///
    /// # Panics
    /// When `index` is past the end of the view.
    pub fn chunk_at(&mut self, index: usize) -> (Range<usize>, &[A]) {
        assert!(
            index < self.len,
            "vector::Focus::chunk_at: index out of bounds"
        );
        let (s, run) = self.src.run_at(self.start + index);
        self.cache = (s, run);
        let lo = s.max(self.start);
        let hi = (s + run.len()).min(self.start + self.len);
        (lo - self.start..hi - self.start, &run[lo - s..hi - s])
    }

    /// Restricts the view to `range` (relative to the view), like `&slice[range]`.
    ///
    /// # Panics
    /// When the range does not lie inside the view, with the slice-indexing message.
    #[must_use]
    pub fn narrow<R: RangeBounds<usize>>(mut self, range: R) -> Self {
        let r = view_range(
            &range,
            self.len,
            "vector::Focus::narrow: range out of bounds",
        );
        self.start += r.start;
        self.len = r.len();
        self
    }

    /// Splits the view into `[0, index)` and `[index, len)`; `index == len` is allowed.
    ///
    /// # Panics
    /// When `index > len`.
    #[must_use]
    pub fn split_at(self, index: usize) -> (Self, Self) {
        assert!(index <= self.len, "{SPLIT_OOB}");
        let right = Focus {
            src: self.src.clone(),
            start: self.start + index,
            len: self.len - index,
            cache: self.cache,
        };
        let left = Focus { len: index, ..self };
        (left, right)
    }
}

impl<'a, A, P: SharedPointerKind> IntoIterator for Focus<'a, A, P> {
    type Item = &'a A;
    type IntoIter = Iter<'a, A, P>;

    fn into_iter(self) -> Iter<'a, A, P> {
        Iter::new(self.src, self.start, self.start + self.len)
    }
}

impl<'a, A: Clone, P: SharedPointerKind> From<FocusMut<'a, A, P>> for Focus<'a, A, P> {
    fn from(f: FocusMut<'a, A, P>) -> Self {
        f.unmut()
    }
}

impl<A, P: SharedPointerKind> GenericVector<A, P> {
    /// A read cursor over the whole vector.
    #[must_use]
    pub fn focus(&self) -> Focus<'_, A, P> {
        Focus::new(self)
    }
}
