//! Conversions into a vector.

use alloc::borrow::ToOwned;
use alloc::vec::Vec;
use core::borrow::Borrow;

use super::node::{Node, B};
use super::GenericVector;
use crate::shared_ptr::SharedPointerKind;

impl<A: Clone, P: SharedPointerKind> GenericVector<A, P> {
    /// A one-element vector.
    #[must_use]
    pub fn unit(a: A) -> Self {
        let mut v = Self::new();
        v.push_back(a);
        v
    }

    /// Builds the vector a leaf at a time, moving the elements.
    fn from_owned(items: Vec<A>) -> Self {
        let mut v = Self::new();
        let mut it = items.into_iter();
        loop {
            let mut leaf = Vec::with_capacity(B);
            leaf.extend(it.by_ref().take(B));
            if leaf.len() < B {
                v.extend(leaf);
                return v;
            }
            if let Some(full) = v.tail.replace(P::new(Node::Leaf(leaf))) {
                v.tree.push_leaf_back(full);
            }
        }
    }
}

impl<A: Clone, P: SharedPointerKind> From<Vec<A>> for GenericVector<A, P> {
    fn from(v: Vec<A>) -> Self {
        Self::from_owned(v)
    }
}

impl<A: Clone, P: SharedPointerKind> From<&Vec<A>> for GenericVector<A, P> {
    fn from(v: &Vec<A>) -> Self {
        v.iter().cloned().collect()
    }
}

impl<A: Clone, P: SharedPointerKind> From<&[A]> for GenericVector<A, P> {
    fn from(v: &[A]) -> Self {
        v.iter().cloned().collect()
    }
}

impl<A: Clone, P: SharedPointerKind, const N: usize> From<[A; N]> for GenericVector<A, P> {
    fn from(v: [A; N]) -> Self {
        v.into_iter().collect()
    }
}

impl<A, OA, P> From<&GenericVector<&A, P>> for GenericVector<OA, P>
where
    A: ToOwned<Owned = OA>,
    OA: Borrow<A> + Clone,
    P: SharedPointerKind,
{
    /// Clones every referenced element.
    fn from(v: &GenericVector<&A, P>) -> Self {
        v.iter().map(|a| (*a).to_owned()).collect()
    }
}
