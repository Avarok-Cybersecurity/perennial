//! `FocusMut` operations on several elements at once.

use alloc::vec::Vec;

use super::access::swap_picked;
use super::focus_mut::{FocusMut, Inner, OOB};
use super::picks::pick_in_runs;
use crate::shared_ptr::SharedPointerKind;

impl<A: Clone, P: SharedPointerKind> FocusMut<'_, A, P> {
    /// Swaps two elements; equal indices do nothing.
    ///
    /// # Panics
    /// When the indices differ and either is out of range.
    pub fn swap(&mut self, a: usize, b: usize) {
        if a != b {
            swap_picked(self.pick(&[a, b]));
        }
    }

    /// Calls `f` with mutable references to two distinct elements.
    ///
    /// # Panics
    /// When `a == b` or either is out of range.
    pub fn pair<F, B>(&mut self, a: usize, b: usize, mut f: F) -> B
    where
        F: FnMut(&mut A, &mut A) -> B,
    {
        assert!(a != b, "vector::FocusMut::pair: indices cannot be equal!");
        let mut got = self.pick(&[a, b]).into_iter();
        match (got.next(), got.next()) {
            (Some(x), Some(y)) => f(x, y),
            _ => unreachable!("vector: two picks"),
        }
    }

    /// Calls `f` with mutable references to three distinct elements.
    ///
    /// # Panics
    /// When two indices are equal or any is out of range.
    pub fn triplet<F, B>(&mut self, a: usize, b: usize, c: usize, mut f: F) -> B
    where
        F: FnMut(&mut A, &mut A, &mut A) -> B,
    {
        assert!(
            a != b && b != c && a != c,
            "vector::FocusMut::triplet: indices cannot be equal!"
        );
        let mut got = self.pick(&[a, b, c]).into_iter();
        match (got.next(), got.next(), got.next()) {
            (Some(x), Some(y), Some(z)) => f(x, y, z),
            _ => unreachable!("vector: three picks"),
        }
    }

    /// Mutable references to distinct in-view indices, in the order given.
    ///
    /// # Panics
    /// When an index is out of range.
    fn pick(&mut self, idx: &[usize]) -> Vec<&mut A> {
        let len = self.len();
        assert!(idx.iter().all(|&i| i < len), "{OOB}");
        match &mut self.inner {
            Inner::Whole { vector, start, .. } => {
                let abs: Vec<usize> = idx.iter().map(|&i| *start + i).collect();
                vector.pick_mut(&abs)
            }
            Inner::Runs { runs, .. } => {
                let borrowed = runs.iter_mut().map(|(s, r)| (*s, &mut **r)).collect();
                pick_in_runs(borrowed, idx)
            }
        }
    }
}
