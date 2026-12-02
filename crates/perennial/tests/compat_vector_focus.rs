//! COMPAT rows of docs/compat/vector-types.md: `Focus` and `FocusMut`.

mod compat_vector_common;
use compat_vector_common::*;

use perennial::generic::vector::Focus;

both!(
    focus_type,
    focus_new,
    focus_len,
    focus_is_empty,
    focus_get,
    focus_index,
    focus_chunk_at,
    focus_narrow,
    focus_split_at,
    focus_impl_clone,
    focus_impl_from_focus_mut,
    focus_impl_into_iterator,
);

mod bodies {
    use super::*;

    const NARROW: &str = "vector::Focus::narrow: range out of bounds";

    pub fn focus_type<P: SharedPointerKind>() {
        let x = v::<P>(&[1]);
        let _f: Focus<'_, i32, P> = x.focus();
    }

    pub fn focus_new<P: SharedPointerKind>() {
        let x = v::<P>(&[10, 20, 30]);
        assert_eq!(
            Focus::new(&x).into_iter().copied().collect::<Vec<_>>(),
            vec![10, 20, 30]
        );
    }

    pub fn focus_len<P: SharedPointerKind>() {
        let x: GenericVector<i32, P> = (0..300).collect();
        assert_eq!(x.focus().narrow(10..20).len(), 10);
    }

    pub fn focus_is_empty<P: SharedPointerKind>() {
        assert!(v::<P>(&[]).focus().is_empty());
        assert!(v::<P>(&[1, 2]).focus().narrow(1..1).is_empty());
    }

    pub fn focus_get<P: SharedPointerKind>() {
        for s in shapes::<P>(1000) {
            let mut f = s.focus().narrow(100..900);
            for i in [0usize, 799, 5, 400, 63, 64, 1] {
                assert_eq!(f.get(i), Some(&(100 + i as i32)));
            }
            assert_eq!(f.get(800), None);
        }
    }

    pub fn focus_index<P: SharedPointerKind>() {
        let x = v::<P>(&[10, 20, 30]);
        assert_eq!(*x.focus().index(2), 30);
        assert_eq!(
            panic_msg(|| {
                x.focus().index(5);
            }),
            "index out of bounds"
        );
    }

    pub fn focus_chunk_at<P: SharedPointerKind>() {
        let x = v::<P>(&[10, 20, 30]);
        assert_eq!(x.focus().chunk_at(1), (0..3, &[10, 20, 30][..]));
        let big: GenericVector<i32, P> = (0..300).collect();
        let mut bf = big.focus();
        let (r, c) = bf.chunk_at(130);
        assert!(r.contains(&130) && c.len() == r.len() && c[130 - r.start] == 130);
        for (a, b, i) in [(100, 150, 30), (100, 150, 0), (130, 140, 5)] {
            let mut f = big.focus().narrow(a..b);
            let (r, c) = f.chunk_at(i);
            assert!(r.contains(&i) && r.end <= b - a && c.len() == r.len());
            assert_eq!(c[0], (a + r.start) as i32);
        }
        let msg = panic_msg(|| {
            x.focus().chunk_at(9);
        });
        assert_eq!(msg, "vector::Focus::chunk_at: index out of bounds");
    }

    pub fn focus_narrow<P: SharedPointerKind>() {
        let x = v::<P>(&[10, 20, 30]);
        let got: Vec<i32> = x.focus().narrow(1..).into_iter().copied().collect();
        assert_eq!(got, vec![20, 30]);
        assert_eq!(
            x.focus().narrow(3..3).len(),
            0,
            "empty ranges allowed, as slices"
        );
        let end = panic_msg(|| x.focus().narrow(1..9));
        assert_eq!(end, "range end index 9 out of range for slice of length 3");
        let incl = panic_msg(|| x.focus().narrow(2..=3));
        assert_eq!(incl, "range end index 4 out of range for slice of length 3");
        #[allow(clippy::reversed_empty_ranges)]
        let inverted = panic_msg(|| x.focus().narrow(2..1));
        assert_eq!(inverted, NARROW);
        assert_eq!(panic_msg(|| x.focus().narrow(4..9)), NARROW);
        assert_eq!(panic_msg(|| x.focus().narrow(3..4)), NARROW);
    }

    pub fn focus_split_at<P: SharedPointerKind>() {
        let x: GenericVector<i32, P> = (0..300).collect();
        let (l, r) = x.focus().narrow(10..290).split_at(100);
        assert_eq!(
            l.into_iter().copied().collect::<Vec<_>>(),
            (10..110).collect::<Vec<_>>()
        );
        assert_eq!(
            r.into_iter().copied().collect::<Vec<_>>(),
            (110..290).collect::<Vec<_>>()
        );
        let (all, none) = x.focus().split_at(300);
        assert_eq!(
            (all.len(), none.len()),
            (300, 0),
            "split_at(len) allowed (01)"
        );
        let msg = panic_msg(|| x.focus().split_at(301));
        assert_eq!(msg, "vector::Focus::split_at: index out of bounds");
    }

    pub fn focus_impl_clone<P: SharedPointerKind>() {
        let x = v::<P>(&[1, 2, 3]);
        let f = x.focus().narrow(1..);
        let g = f.clone();
        assert_eq!(f.into_iter().count() + g.into_iter().count(), 4);
    }

    pub fn focus_impl_from_focus_mut<P: SharedPointerKind>() {
        let mut x: GenericVector<i32, P> = (0..300).collect();
        let (_, right) = x.focus_mut().split_at(200);
        let f: Focus<'_, i32, P> = right.into();
        assert_eq!(
            f.into_iter().copied().collect::<Vec<_>>(),
            (200..300).collect::<Vec<_>>()
        );
    }

    pub fn focus_impl_into_iterator<P: SharedPointerKind>() {
        for s in shapes::<P>(2000) {
            let it = s.focus().narrow(5..1995).into_iter();
            assert_eq!(it.len(), 1990);
            assert_eq!(
                it.rev().copied().collect::<Vec<_>>(),
                (5..1995).rev().collect::<Vec<_>>()
            );
        }
    }
}
