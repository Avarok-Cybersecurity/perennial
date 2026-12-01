//! Reading and writing single elements, and the leaf lookups the cursors use.

use core::cmp::Ordering;

use super::GenericVector;
use crate::shared_ptr::SharedPointerKind;

/// Panic text of an out-of-range write (im 15.1).
pub(crate) const INDEX_MUT_OOB: &str = "Vector::index_mut: index out of bounds";

impl<A, P: SharedPointerKind> GenericVector<A, P> {
    /// The element at `index`, or `None` when `index >= len`. O(log n).
    #[inline]
    #[must_use]
    pub fn get(&self, index: usize) -> Option<&A> {
        let mut i = index;
        if let Some(h) = &self.head {
            if i < h.len() {
                return h.get(i);
            }
            i -= h.len();
        }
        if i < self.tree.len {
            return Some(self.tree.get(i));
        }
        let t = self.tail.as_ref()?;
        t.leaf().get(i - self.tree.len)
    }

    /// The first element. O(log n).
    #[must_use]
    pub fn front(&self) -> Option<&A> {
        self.get(0)
    }

    /// The first element; an alias of [`front`](Self::front).
    #[must_use]
    pub fn head(&self) -> Option<&A> {
        self.front()
    }

    /// The last element. O(log n).
    #[must_use]
    pub fn back(&self) -> Option<&A> {
        self.len().checked_sub(1).and_then(|i| self.get(i))
    }

    /// The last element; an alias of [`back`](Self::back).
    #[must_use]
    pub fn last(&self) -> Option<&A> {
        self.back()
    }

    /// The position of the first element equal to `value`. O(n).
    #[must_use]
    pub fn index_of(&self, value: &A) -> Option<usize>
    where
        A: PartialEq,
    {
        self.iter().position(|x| x == value)
    }

    /// True when some element equals `value`. O(n).
    #[must_use]
    pub fn contains(&self, value: &A) -> bool
    where
        A: PartialEq,
    {
        self.index_of(value).is_some()
    }

    /// Binary search of a sorted vector, as [`slice::binary_search`]. O(log² n).
    pub fn binary_search(&self, value: &A) -> Result<usize, usize>
    where
        A: Ord,
    {
        self.binary_search_by(|x| x.cmp(value))
    }

    /// Binary search with a key function, as [`slice::binary_search_by_key`].
    pub fn binary_search_by_key<K, F>(&self, key: &K, mut f: F) -> Result<usize, usize>
    where
        F: FnMut(&A) -> K,
        K: Ord,
    {
        self.binary_search_by(|x| f(x).cmp(key))
    }

    /// Binary search with a comparator, as [`slice::binary_search_by`]: `Ok` with a matching
    /// index, or `Err` with the position where the element would keep the order.
    pub fn binary_search_by<F>(&self, mut f: F) -> Result<usize, usize>
    where
        F: FnMut(&A) -> Ordering,
    {
        let mut size = self.len();
        if size == 0 {
            return Err(0);
        }
        let mut focus = self.focus();
        let mut base = 0;
        while size > 1 {
            let half = size / 2;
            let mid = base + half;
            if f(focus.index(mid)) != Ordering::Greater {
                base = mid;
            }
            size -= half;
        }
        match f(focus.index(base)) {
            Ordering::Equal => Ok(base),
            Ordering::Less => Err(base + 1),
            Ordering::Greater => Err(base),
        }
    }

    /// The contiguous run holding `index` (< len) and the vector index of its first element.
    pub(crate) fn chunk_at(&self, index: usize) -> (usize, &[A]) {
        let hl = self.head_len();
        if let Some(h) = self.head.as_ref().filter(|_| index < hl) {
            let (a, b) = h.as_slices();
            return if index < a.len() {
                (0, a)
            } else {
                (a.len(), b)
            };
        }
        let i = index - hl;
        if i < self.tree.len {
            let (start, leaf) = self.tree.leaf_at(i);
            return (hl + start, leaf);
        }
        let tail = self.tail.as_ref().expect("vector: index past the end");
        (hl + self.tree.len, tail.leaf())
    }
}

/// Swaps the two picked elements.
pub(crate) fn swap_picked<A>(mut both: alloc::vec::Vec<&mut A>) {
    let b = both.pop().expect("vector: two picks");
    let a = both.pop().expect("vector: two picks");
    core::mem::swap(a, b);
}

impl<A: Clone, P: SharedPointerKind> GenericVector<A, P> {
    /// A mutable reference to the element at `index`, unsharing its leaf. O(log n).
    pub fn get_mut(&mut self, index: usize) -> Option<&mut A> {
        if index >= self.len() {
            return None;
        }
        let (start, chunk) = self.chunk_mut_at(index);
        Some(&mut chunk[index - start])
    }

    /// A mutable reference to the first element.
    pub fn front_mut(&mut self) -> Option<&mut A> {
        self.get_mut(0)
    }

    /// A mutable reference to the last element.
    pub fn back_mut(&mut self) -> Option<&mut A> {
        let last = self.len().checked_sub(1)?;
        self.get_mut(last)
    }

    /// Replaces the element at `index`, returning the old one.
    ///
    /// # Panics
    /// When `index >= len`.
    pub fn set(&mut self, index: usize, value: A) -> A {
        core::mem::replace(self.get_mut(index).expect(INDEX_MUT_OOB), value)
    }

    /// A copy of the vector with the element at `index` replaced.
    ///
    /// # Panics
    /// When `index >= len`.
    #[must_use]
    pub fn update(&self, index: usize, value: A) -> Self {
        let mut out = self.clone();
        out.set(index, value);
        out
    }

    /// Swaps the elements at `i` and `j`; equal indices do nothing (as im 15.1, even out of
    /// range).
    ///
    /// # Panics
    /// When the indices differ and either is out of range.
    pub fn swap(&mut self, i: usize, j: usize) {
        if i == j {
            return;
        }
        let len = self.len();
        assert!(i < len && j < len, "{INDEX_MUT_OOB}");
        swap_picked(self.pick_mut(&[i, j]));
    }

    /// The contiguous run holding `index` (< len), unshared, with the index of its start.
    pub(crate) fn chunk_mut_at(&mut self, index: usize) -> (usize, &mut [A]) {
        let hl = self.head_len();
        if index < hl {
            let h = P::make_mut(self.head.as_mut().expect("vector: head vanished"));
            let (a, b) = h.as_mut_slices();
            let al = a.len();
            return if index < al { (0, a) } else { (al, b) };
        }
        let i = index - hl;
        let tree_len = self.tree.len;
        if i < tree_len {
            let (start, leaf) = self.tree.leaf_mut_at(i);
            return (hl + start, leaf);
        }
        let tail = self.tail.as_mut().expect("vector: index past the end");
        (hl + tree_len, P::make_mut(tail).leaf_mut())
    }
}
