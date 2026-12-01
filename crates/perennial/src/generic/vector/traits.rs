//! Standard trait implementations.

use core::cmp::Ordering;
use core::fmt;
use core::hash::{Hash, Hasher};
use core::iter::Sum;
use core::ops::{Add, Index, IndexMut};

use super::access::INDEX_MUT_OOB;
use super::iter::Iter;
use super::iter_mut::IterMut;
use super::GenericVector;
use crate::shared_ptr::SharedPointerKind;

impl<A: fmt::Debug, P: SharedPointerKind> fmt::Debug for GenericVector<A, P> {
    /// The list format of `Vec`: `[10, 20, 30]`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.iter()).finish()
    }
}

impl<A: PartialEq, P: SharedPointerKind> PartialEq for GenericVector<A, P> {
    /// Same length and element-wise `==`, run by run. No identity short-cut.
    fn eq(&self, other: &Self) -> bool {
        if self.len() != other.len() {
            return false;
        }
        let (mut a, mut b) = (self.leaves(), other.leaves());
        let (mut x, mut y): (&[A], &[A]) = (&[], &[]);
        loop {
            if x.is_empty() {
                x = match a.next() {
                    Some(r) => r,
                    None => return true,
                };
            }
            if y.is_empty() {
                y = b.next().expect("vector: equal lengths, unequal runs");
            }
            let n = x.len().min(y.len());
            if x[..n] != y[..n] {
                return false;
            }
            x = &x[n..];
            y = &y[n..];
        }
    }
}

impl<A: Eq, P: SharedPointerKind> Eq for GenericVector<A, P> {}

impl<A: PartialOrd, P: SharedPointerKind> PartialOrd for GenericVector<A, P> {
    /// Lexicographic, as slices.
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        self.iter().partial_cmp(other.iter())
    }
}

impl<A: Ord, P: SharedPointerKind> Ord for GenericVector<A, P> {
    /// Lexicographic, as slices.
    fn cmp(&self, other: &Self) -> Ordering {
        self.iter().cmp(other.iter())
    }
}

impl<A: Hash, P: SharedPointerKind> Hash for GenericVector<A, P> {
    /// Hashes each element in order, without a length prefix (as im 15.1).
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.iter().for_each(|a| a.hash(state));
    }
}

impl<A, P: SharedPointerKind> Index<usize> for GenericVector<A, P> {
    type Output = A;

    /// # Panics
    /// When `index >= len`.
    fn index(&self, index: usize) -> &A {
        match self.get(index) {
            Some(a) => a,
            None => panic!(
                "Vector::index: index out of bounds: {} < {}",
                index,
                self.len()
            ),
        }
    }
}

impl<A: Clone, P: SharedPointerKind> IndexMut<usize> for GenericVector<A, P> {
    /// # Panics
    /// When `index >= len`.
    fn index_mut(&mut self, index: usize) -> &mut A {
        self.get_mut(index).expect(INDEX_MUT_OOB)
    }
}

impl<A: Clone, P: SharedPointerKind> Add for GenericVector<A, P> {
    type Output = Self;

    /// Concatenation. O(log n).
    fn add(mut self, other: Self) -> Self {
        self.append(other);
        self
    }
}

impl<A: Clone, P: SharedPointerKind> Add for &GenericVector<A, P> {
    type Output = GenericVector<A, P>;

    /// Concatenation of two clones. O(log n).
    fn add(self, other: Self) -> GenericVector<A, P> {
        self.clone() + other.clone()
    }
}

impl<A: Clone, P: SharedPointerKind> Sum for GenericVector<A, P> {
    /// The concatenation of every vector, in order.
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(Self::new(), |acc, v| acc + v)
    }
}

impl<A: Clone, P: SharedPointerKind> Extend<A> for GenericVector<A, P> {
    /// Pushes each item to the back.
    fn extend<I: IntoIterator<Item = A>>(&mut self, iter: I) {
        iter.into_iter().for_each(|a| self.push_back(a));
    }
}

impl<A: Clone, P: SharedPointerKind> FromIterator<A> for GenericVector<A, P> {
    /// O(n).
    fn from_iter<I: IntoIterator<Item = A>>(iter: I) -> Self {
        let mut v = Self::new();
        v.extend(iter);
        v
    }
}

impl<'a, A, P: SharedPointerKind> IntoIterator for &'a GenericVector<A, P> {
    type Item = &'a A;
    type IntoIter = Iter<'a, A, P>;

    fn into_iter(self) -> Iter<'a, A, P> {
        self.iter()
    }
}

impl<'a, A: Clone, P: SharedPointerKind> IntoIterator for &'a mut GenericVector<A, P> {
    type Item = &'a mut A;
    type IntoIter = IterMut<'a, A, P>;

    fn into_iter(self) -> IterMut<'a, A, P> {
        self.iter_mut()
    }
}
