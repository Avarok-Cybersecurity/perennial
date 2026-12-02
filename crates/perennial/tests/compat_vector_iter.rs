//! COMPAT rows of docs/compat/vector-types.md: the iterator types.

mod compat_vector_common;
use compat_vector_common::*;

use perennial::generic::vector::{Chunks, ChunksMut, ConsumingIter, Iter, IterMut};

fn fused<I: std::iter::FusedIterator>(_: &I) {}
fn double_exact<I: DoubleEndedIterator + ExactSizeIterator>(_: &I) {}

both!(
    iter_type,
    iter_impl_clone,
    iter_mut_type,
    consuming_iter_type,
    consuming_iter_impl_clone,
    chunks_type,
    chunks_mut_type,
);

mod bodies {
    use super::*;

    pub fn iter_type<P: SharedPointerKind>() {
        let x = v::<P>(&[10, 20, 30]);
        let it: Iter<'_, i32, P> = x.iter();
        fused(&it);
        double_exact(&it);
        assert_eq!(it.len(), 3);
    }

    pub fn iter_impl_clone<P: SharedPointerKind>() {
        let x: GenericVector<i32, P> = (0..300).collect();
        let mut it = x.iter();
        it.nth(100);
        let copy = it.clone();
        assert_eq!(
            it.copied().collect::<Vec<_>>(),
            copy.copied().collect::<Vec<_>>()
        );
    }

    pub fn iter_mut_type<P: SharedPointerKind>() {
        let mut x = v::<P>(&[10, 20, 30]);
        let it: IterMut<'_, i32, P> = x.iter_mut();
        fused(&it);
        double_exact(&it);
    }

    pub fn consuming_iter_type<P: SharedPointerKind>() {
        for s in shapes::<P>(2000) {
            let keep = s.clone();
            let it: ConsumingIter<i32, P> = s.into_iter();
            fused(&it);
            double_exact(&it);
            assert_eq!(it.len(), 2000);
            assert_eq!(
                it.rev().collect::<Vec<_>>(),
                (0..2000).rev().collect::<Vec<_>>()
            );
            let mut it = keep.into_iter();
            let mut model = 0..2000;
            for k in 0..2000 {
                let (a, b) = if k % 5 < 2 {
                    (it.next_back(), model.next_back())
                } else {
                    (it.next(), model.next())
                };
                assert_eq!((a, it.len()), (b, model.len()));
            }
        }
    }

    pub fn consuming_iter_impl_clone<P: SharedPointerKind>() {
        let x: GenericVector<String, P> = (0..300).map(|i| i.to_string()).collect();
        let mut it = x.into_iter();
        it.nth(70);
        let copy = it.clone();
        assert_eq!(it.collect::<Vec<_>>(), copy.collect::<Vec<_>>());
    }

    pub fn chunks_type<P: SharedPointerKind>() {
        let x: GenericVector<i32, P> = (0..200).collect();
        let c: Chunks<'_, i32, P> = x.leaves();
        fused(&c);
        assert_eq!(c.rev().map(<[i32]>::len).sum::<usize>(), 200);
    }

    pub fn chunks_mut_type<P: SharedPointerKind>() {
        let mut x: GenericVector<i32, P> = (0..200).collect();
        let c: ChunksMut<'_, i32, P> = x.leaves_mut();
        fused(&c);
        assert_eq!(c.rev().map(|s| s.len()).sum::<usize>(), 200);
    }
}
