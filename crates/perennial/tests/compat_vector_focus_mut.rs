//! COMPAT rows of docs/compat/vector-types.md: `FocusMut`.

mod compat_vector_common;
use compat_vector_common::*;

use perennial::generic::vector::FocusMut;

const NARROW_MUT: &str = "vector::FocusMut::narrow: range out of bounds";

both!(
    focus_mut_type,
    focus_mut_new,
    focus_mut_len,
    focus_mut_is_empty,
    focus_mut_get,
    focus_mut_get_mut,
    focus_mut_index,
    focus_mut_index_mut,
    focus_mut_set,
    focus_mut_swap,
    focus_mut_pair,
    focus_mut_triplet,
    focus_mut_chunk_at,
    focus_mut_narrow,
    focus_mut_split_at,
    focus_mut_unmut,
    focus_mut_impl_into_iterator,
);

mod bodies {
    use super::*;

    pub fn focus_mut_type<P: SharedPointerKind>() {
        let mut x = v::<P>(&[1]);
        let _f: FocusMut<'_, i32, P> = x.focus_mut();
    }

    pub fn focus_mut_new<P: SharedPointerKind>() {
        let mut x = v::<P>(&[1, 2]);
        *FocusMut::new(&mut x).index_mut(1) = 5;
        assert_eq!(to_vec(&x), vec![1, 5]);
    }

    pub fn focus_mut_len<P: SharedPointerKind>() {
        let mut x = v::<P>(&[1, 2, 3]);
        assert_eq!(x.focus_mut().narrow(1..).len(), 2);
    }

    pub fn focus_mut_is_empty<P: SharedPointerKind>() {
        assert!(v::<P>(&[]).focus_mut().is_empty());
    }

    pub fn focus_mut_get<P: SharedPointerKind>() {
        let mut x = v::<P>(&[10, 20, 30]);
        let mut f = x.focus_mut();
        assert_eq!(f.get(2), Some(&30));
        assert_eq!(f.get(3), None);
    }

    pub fn focus_mut_get_mut<P: SharedPointerKind>() {
        let mut x = v::<P>(&[10, 20, 30]);
        let mut f = x.focus_mut();
        *f.get_mut(0).unwrap() = 1;
        assert!(f.get_mut(9).is_none());
        assert_eq!(to_vec(&x), vec![1, 20, 30]);
    }

    pub fn focus_mut_index<P: SharedPointerKind>() {
        let mut x = v::<P>(&[10, 20, 30]);
        assert_eq!(*x.focus_mut().index(1), 20);
        assert_eq!(
            panic_msg(|| {
                x.focus_mut().index(9);
            }),
            "index out of bounds"
        );
    }

    pub fn focus_mut_index_mut<P: SharedPointerKind>() {
        let mut x = v::<P>(&[10, 20, 30]);
        assert_eq!(
            panic_msg(|| {
                x.focus_mut().index_mut(9);
            }),
            "index out of bounds"
        );
    }

    pub fn focus_mut_set<P: SharedPointerKind>() {
        let mut x = v::<P>(&[10, 20, 30]);
        let mut f = x.focus_mut();
        assert_eq!(f.set(0, 1), Some(10));
        assert_eq!(f.set(9, 1), None);
        f.swap(1, 2);
        f.pair(0, 1, std::mem::swap);
        assert_eq!(to_vec(&x), vec![30, 1, 20]);
    }

    pub fn focus_mut_swap<P: SharedPointerKind>() {
        let mut x: GenericVector<i32, P> = (0..300).collect();
        let mut f = x.focus_mut();
        f.swap(0, 299);
        f.swap(7, 7);
        f.swap(900, 900);
        assert_eq!(panic_msg(|| f.swap(0, 300)), "index out of bounds");
        assert_eq!((x[0], x[299]), (299, 0));
    }

    pub fn focus_mut_pair<P: SharedPointerKind>() {
        let mut x: GenericVector<i32, P> = (0..300).collect();
        let mut f = x.focus_mut();
        assert_eq!(f.pair(3, 250, |a, b| *a + *b), 253);
        let equal = panic_msg(|| f.pair(9, 9, |_, _| ()));
        assert_eq!(equal, "vector::FocusMut::pair: indices cannot be equal!");
        assert_eq!(
            panic_msg(|| f.pair(0, 300, |_, _| ())),
            "index out of bounds"
        );
    }

    pub fn focus_mut_triplet<P: SharedPointerKind>() {
        let mut x: GenericVector<i32, P> = (0..300).collect();
        let mut f = x.focus_mut();
        f.triplet(299, 0, 128, |a, b, c| *a = std::mem::replace(b, *c));
        let equal = panic_msg(|| f.triplet(0, 1, 0, |_, _, _| ()));
        assert_eq!(equal, "vector::FocusMut::triplet: indices cannot be equal!");
        assert_eq!(
            panic_msg(|| f.triplet(0, 1, 900, |_, _, _| ())),
            "index out of bounds"
        );
        assert_eq!((x[0], x[299]), (128, 0));
    }

    pub fn focus_mut_chunk_at<P: SharedPointerKind>() {
        let mut x: GenericVector<i32, P> = (0..300).collect();
        let mut f = x.focus_mut().narrow(100..150);
        let (r, c) = f.chunk_at(30);
        assert!(r.contains(&30) && c.len() == r.len());
        c.iter_mut().for_each(|e| *e = -1);
        let msg = panic_msg(|| f.chunk_at(50));
        assert_eq!(msg, "vector::FocusMut::chunk_at: index out of bounds");
        assert_eq!(x.iter().filter(|&&e| e == -1).count(), r.len());
    }

    pub fn focus_mut_narrow<P: SharedPointerKind>() {
        let mut x = v::<P>(&[10, 20, 30]);
        *x.focus_mut().narrow(2..).index_mut(0) = 0;
        assert_eq!(to_vec(&x), vec![10, 20, 0]);
        let end = panic_msg(|| x.focus_mut().narrow(1..9));
        assert_eq!(end, "range end index 9 out of range for slice of length 3");
        #[allow(clippy::reversed_empty_ranges)]
        let inverted = panic_msg(|| x.focus_mut().narrow(2..1));
        assert_eq!(inverted, NARROW_MUT);
        let (_, right) = x.focus_mut().split_at(1);
        *right.narrow(1..).index_mut(0) = 7;
        assert_eq!(to_vec(&x), vec![10, 20, 7]);
    }

    pub fn focus_mut_split_at<P: SharedPointerKind>() {
        let mut x = v::<P>(&[10, 20, 30]);
        let (mut a, mut b) = x.focus_mut().split_at(1);
        *a.index_mut(0) = 0;
        *b.index_mut(0) = 0;
        assert_eq!(to_vec(&x), vec![0, 0, 30]);
        let (all, none) = x.focus_mut().split_at(3);
        assert_eq!((all.len(), none.len()), (3, 0));
        let msg = panic_msg(|| x.focus_mut().split_at(4));
        assert_eq!(msg, "vector::FocusMut::split_at: index out of bounds");
        for s in shapes::<P>(2000) {
            let mut s = s;
            let (l, r) = s.focus_mut().split_at(777);
            let (mut l, mut r) = (l.narrow(7..), r.narrow(..1000));
            for i in 0..l.len() {
                *l.index_mut(i) = -1;
            }
            r.swap(0, 999);
            r.pair(1, 998, std::mem::swap);
            let mut want: Vec<i32> = (0..2000).collect();
            want[7..777].iter_mut().for_each(|e| *e = -1);
            want.swap(777, 1776);
            want.swap(778, 1775);
            assert_eq!(to_vec(&s), want);
        }
    }

    pub fn focus_mut_unmut<P: SharedPointerKind>() {
        let mut x = v::<P>(&[10, 20, 30]);
        let mut f = x.focus_mut().narrow(1..).unmut();
        assert_eq!(f.get(0), Some(&20));
    }

    pub fn focus_mut_impl_into_iterator<P: SharedPointerKind>() {
        for s in shapes::<P>(2000) {
            let mut s = s;
            let (_, r) = s.focus_mut().split_at(1000);
            r.into_iter().for_each(|e| *e = 0);
            s.focus_mut()
                .narrow(..10)
                .into_iter()
                .rev()
                .for_each(|e| *e += 1);
            let mut want: Vec<i32> = (0..1000).chain(std::iter::repeat_n(0, 1000)).collect();
            want[..10].iter_mut().for_each(|e| *e += 1);
            assert_eq!(to_vec(&s), want);
        }
    }
}
