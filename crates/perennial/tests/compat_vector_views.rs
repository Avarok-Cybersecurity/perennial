//! COMPAT rows of docs/compat/vector.md: the iteration and cursor entry points.

mod compat_vector_common;
use compat_vector_common::*;

both!(iter, iter_mut, leaves, leaves_mut, focus, focus_mut,);

mod bodies {
    use super::*;

    pub fn iter<P: SharedPointerKind>() {
        for s in shapes::<P>(3000) {
            assert_eq!(
                s.iter().copied().collect::<Vec<_>>(),
                (0..3000).collect::<Vec<_>>()
            );
            assert_eq!(
                s.iter().rev().copied().collect::<Vec<_>>(),
                (0..3000).rev().collect::<Vec<_>>()
            );
            assert_eq!(s.iter().sum::<i32>(), (0..3000).sum());
            let mut it = s.iter();
            let mut model = 0..3000;
            for k in 0..3000 {
                assert_eq!(it.len(), model.len());
                let (a, b) = if k % 3 == 0 {
                    (it.next_back(), model.next_back())
                } else {
                    (it.next(), model.next())
                };
                assert_eq!(a.copied(), b);
            }
            assert_eq!((it.next(), it.next_back()), (None, None));
        }
        let x = v::<P>(&[10, 20, 30]);
        assert_eq!(x.iter().nth_back(0), Some(&30));
    }

    pub fn iter_mut<P: SharedPointerKind>() {
        for s in shapes::<P>(3000) {
            let orig = s.clone();
            let mut s = s;
            s.iter_mut().for_each(|x| *x += 1);
            assert_eq!(to_vec(&s), (1..3001).collect::<Vec<_>>());
            assert_eq!(to_vec(&orig), (0..3000).collect::<Vec<_>>());
            let mut it = s.iter_mut();
            assert_eq!(it.len(), 3000);
            *it.next_back().unwrap() = 0;
            assert_eq!(it.len(), 2999);
            assert_eq!(s.back(), Some(&0));
        }
    }

    pub fn leaves<P: SharedPointerKind>() {
        for s in shapes::<P>(3000) {
            let flat: Vec<i32> = s.leaves().flatten().copied().collect();
            assert_eq!(flat, (0..3000).collect::<Vec<_>>());
            let back: Vec<i32> = s
                .leaves()
                .rev()
                .flat_map(|c| c.iter().rev())
                .copied()
                .collect();
            assert_eq!(back, (0..3000).rev().collect::<Vec<_>>());
            assert!(s.leaves().all(|c| !c.is_empty()));
        }
        assert_eq!(v::<P>(&[10, 20, 30]).leaves().count(), 1);
    }

    pub fn leaves_mut<P: SharedPointerKind>() {
        for s in shapes::<P>(3000) {
            let mut s = s;
            for run in s.leaves_mut() {
                run.iter_mut().for_each(|x| *x *= 2);
            }
            assert_eq!(to_vec(&s), (0..3000).map(|x| x * 2).collect::<Vec<_>>());
        }
    }

    pub fn focus<P: SharedPointerKind>() {
        for s in shapes::<P>(3000) {
            let mut f = s.focus();
            assert_eq!(f.len(), 3000);
            for i in (0..3000).rev() {
                assert_eq!(f.get(i), Some(&(i as i32)));
            }
            assert_eq!(f.get(3000), None);
        }
    }

    pub fn focus_mut<P: SharedPointerKind>() {
        for s in shapes::<P>(3000) {
            let orig = s.clone();
            let mut s = s;
            let mut f = s.focus_mut();
            for i in 0..3000 {
                *f.index_mut(i) *= 3;
            }
            assert_eq!(to_vec(&s), (0..3000).map(|x| x * 3).collect::<Vec<_>>());
            assert_eq!(to_vec(&orig), (0..3000).collect::<Vec<_>>());
        }
    }
}
