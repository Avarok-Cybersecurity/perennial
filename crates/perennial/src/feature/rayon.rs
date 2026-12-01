//! Parallel iterators over a [`Vector`](crate::Vector) (feature `rayon`).
//!
//! `v.par_iter()` and `v.par_iter_mut()` split the vector with its cursors
//! ([`Focus`](crate::vector::Focus) and [`FocusMut`](crate::vector::FocusMut)), so the parallel
//! iterators are indexed and keep the vector's order. Only `perennial` has this module: an
//! `Rc` vector cannot be shared between threads.

use rayon::iter::plumbing::{bridge, Consumer, Producer, ProducerCallback, UnindexedConsumer};
use rayon::iter::{IndexedParallelIterator, IntoParallelIterator, ParallelIterator};

use crate::generic::vector::{Focus, FocusMut, GenericVector, Iter, IterMut};
use crate::shared_ptr::ArcK;

/// A parallel iterator over shared references to a vector's elements.
pub struct ParIter<'a, A> {
    focus: Focus<'a, A, ArcK>,
}

/// A parallel iterator over mutable references to a vector's elements.
pub struct ParIterMut<'a, A: Clone> {
    focus: FocusMut<'a, A, ArcK>,
}

impl<'a, A: Send + Sync + 'a> IntoParallelIterator for &'a GenericVector<A, ArcK> {
    type Item = &'a A;
    type Iter = ParIter<'a, A>;

    fn into_par_iter(self) -> ParIter<'a, A> {
        ParIter {
            focus: self.focus(),
        }
    }
}

impl<'a, A: Clone + Send + Sync + 'a> IntoParallelIterator for &'a mut GenericVector<A, ArcK> {
    type Item = &'a mut A;
    type Iter = ParIterMut<'a, A>;

    fn into_par_iter(self) -> ParIterMut<'a, A> {
        ParIterMut {
            focus: self.focus_mut(),
        }
    }
}

/// Implements the parallel-iterator traits for a cursor-backed iterator and its producer.
macro_rules! par_iter {
    ($par:ident, $producer:ident, $focus:ident, $iter:ident, $item:ty, [$($bound:tt)*]) => {
        impl<'a, A: $($bound)* + 'a> ParallelIterator for $par<'a, A> {
            type Item = $item;

            fn drive_unindexed<C: UnindexedConsumer<$item>>(self, consumer: C) -> C::Result {
                bridge(self, consumer)
            }

            fn opt_len(&self) -> Option<usize> {
                Some(self.focus.len())
            }
        }

        impl<'a, A: $($bound)* + 'a> IndexedParallelIterator for $par<'a, A> {
            fn drive<C: Consumer<$item>>(self, consumer: C) -> C::Result {
                bridge(self, consumer)
            }

            fn len(&self) -> usize {
                self.focus.len()
            }

            fn with_producer<CB: ProducerCallback<$item>>(self, callback: CB) -> CB::Output {
                callback.callback($producer(self.focus))
            }
        }

        struct $producer<'a, A: $($bound)*>($focus<'a, A, ArcK>);

        impl<'a, A: $($bound)* + 'a> Producer for $producer<'a, A> {
            type Item = $item;
            type IntoIter = $iter<'a, A, ArcK>;

            fn into_iter(self) -> Self::IntoIter {
                self.0.into_iter()
            }

            fn split_at(self, index: usize) -> (Self, Self) {
                let (left, right) = self.0.split_at(index);
                ($producer(left), $producer(right))
            }
        }
    };
}

par_iter!(ParIter, FocusProducer, Focus, Iter, &'a A, [Send + Sync]);
par_iter!(
    ParIterMut,
    FocusMutProducer,
    FocusMut,
    IterMut,
    &'a mut A,
    [Clone + Send + Sync]
);
