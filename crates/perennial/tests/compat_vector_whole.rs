//! COMPAT rows of docs/compat/vector.md: whole-vector operations and the iteration entry
//! points. Every body runs for both pointer kinds.

mod compat_vector_common;
use compat_vector_common::*;

const OOB_SPLIT: &str = "assertion failed: index <= self.len()";

both!(append, split_at, split_off, skip, take, truncate, slice, retain, sort, sort_by,);

mod bodies {
    use super::*;

    pub fn append<P: SharedPointerKind>() {
        for (a, b) in [
            (0, 5),
            (5, 0),
            (3, 300),
            (300, 3),
            (1000, 1000),
            (70_000, 5000),
            (5000, 70_000),
        ] {
            for left in shapes::<P>(a) {
                for right in shapes::<P>(b) {
                    let right: GenericVector<i32, P> = right.iter().map(|x| x + a).collect();
                    let mut joined = left.clone();
                    joined.append(right.clone());
                    joined.assert_invariants();
                    assert_eq!(to_vec(&joined), (0..a + b).collect::<Vec<_>>());
                    assert_eq!(to_vec(&left), (0..a).collect::<Vec<_>>(), "left unchanged");
                }
            }
        }
        let mut chain = v::<P>(&[]);
        for k in 0..300 {
            chain.append((k * 100..k * 100 + 100).collect());
        }
        chain.assert_invariants();
        assert_eq!(to_vec(&chain), (0..30_000).collect::<Vec<_>>());
    }

    pub fn split_at<P: SharedPointerKind>() {
        let (l, r) = v::<P>(&[]).split_at(0);
        assert!(l.is_empty() && r.is_empty());
        for n in [1, 64, 65, 5000] {
            for s in shapes::<P>(n) {
                for at in [0, 1, n / 2, n - 1, n] {
                    let (l, r) = s.clone().split_at(at as usize);
                    l.assert_invariants();
                    r.assert_invariants();
                    assert_eq!(to_vec(&l), (0..at).collect::<Vec<_>>());
                    assert_eq!(to_vec(&r), (at..n).collect::<Vec<_>>());
                }
            }
        }
        assert_eq!(panic_msg(|| v::<P>(&[1, 2, 3]).split_at(4)), OOB_SPLIT);
    }

    pub fn split_off<P: SharedPointerKind>() {
        for s in shapes::<P>(9000) {
            for at in [0usize, 1, 63, 64, 65, 4096, 4097, 8999, 9000] {
                let mut l = s.clone();
                let r = l.split_off(at);
                l.assert_invariants();
                r.assert_invariants();
                assert_eq!(to_vec(&l), (0..at as i32).collect::<Vec<_>>());
                assert_eq!(to_vec(&r), (at as i32..9000).collect::<Vec<_>>());
                assert_eq!(s.len(), 9000);
            }
        }
        let mut x = v::<P>(&[1, 2, 3]);
        assert!(x.split_off(3).is_empty());
        assert_eq!(panic_msg(|| x.split_off(4)), OOB_SPLIT);
    }

    pub fn skip<P: SharedPointerKind>() {
        let x = v::<P>(&[10, 20, 30]);
        assert_eq!(to_vec(&x.skip(1)), vec![20, 30]);
        assert!(x.skip(3).is_empty());
        assert!(
            x.skip(4).is_empty(),
            "past the end: empty, as imbl (01:skip-truncate-split)"
        );
        assert_eq!(to_vec(&x.skip(0)), vec![10, 20, 30]);
    }

    pub fn take<P: SharedPointerKind>() {
        let x = v::<P>(&[10, 20, 30]);
        assert_eq!(to_vec(&x.take(2)), vec![10, 20]);
        assert_eq!(to_vec(&x.take(3)), vec![10, 20, 30]);
        assert_eq!(panic_msg(|| x.take(4)), OOB_SPLIT);
    }

    pub fn truncate<P: SharedPointerKind>() {
        let mut x: GenericVector<i32, P> = (0..1000).collect();
        x.truncate(1001);
        assert_eq!(
            x.len(),
            1000,
            "past the end: no-op, as imbl (01:skip-truncate-split)"
        );
        x.truncate(100);
        x.assert_invariants();
        assert_eq!(to_vec(&x), (0..100).collect::<Vec<_>>());
        x.truncate(0);
        assert!(x.is_empty());
    }

    pub fn slice<P: SharedPointerKind>() {
        let base = v::<P>(&[10, 20, 30]);
        type Cut<P> = Box<dyn Fn(&mut GenericVector<i32, P>) -> GenericVector<i32, P>>;
        let cases: [(Cut<P>, Vec<i32>, Vec<i32>); 5] = [
            (Box::new(|x| x.slice(1..2)), vec![20], vec![10, 30]),
            (Box::new(|x| x.slice(..)), vec![10, 20, 30], vec![]),
            (Box::new(|x| x.slice(1..=2)), vec![20, 30], vec![10]),
            #[allow(clippy::reversed_empty_ranges)]
            (Box::new(|x| x.slice(2..1)), vec![], vec![10, 20, 30]),
            (Box::new(|x| x.slice(5..)), vec![], vec![10, 20, 30]),
        ];
        for (f, got, left) in cases {
            let mut x = base.clone();
            assert_eq!(to_vec(&f(&mut x)), got);
            assert_eq!(to_vec(&x), left);
        }
        let mut x = base.clone();
        assert_eq!(panic_msg(|| x.slice(1..5)), OOB_SPLIT);
        assert_eq!(
            to_vec(&x),
            vec![10, 20, 30],
            "a failed slice leaves the vector intact"
        );
        for s in shapes::<P>(5000) {
            let mut s = s;
            let mid = s.slice(1000..4000);
            assert_eq!(to_vec(&mid), (1000..4000).collect::<Vec<_>>());
            assert_eq!(to_vec(&s), (0..1000).chain(4000..5000).collect::<Vec<_>>());
            s.assert_invariants();
        }
    }

    pub fn retain<P: SharedPointerKind>() {
        for s in shapes::<P>(3000) {
            let keep = s.clone();
            let mut s = s;
            s.retain(|x| x % 3 == 0);
            s.assert_invariants();
            assert_eq!(
                to_vec(&s),
                (0..3000).filter(|x| x % 3 == 0).collect::<Vec<_>>()
            );
            assert_eq!(keep.len(), 3000);
        }
    }

    pub fn sort<P: SharedPointerKind>() {
        for n in [0usize, 1, 2, 63, 64, 65, 128, 129, 140, 1000] {
            let desc: GenericVector<i64, P> = (0..n as i64).rev().collect();
            let mut sorted = desc.clone();
            sorted.sort();
            assert_eq!(to_vec(&sorted), (0..n as i64).collect::<Vec<_>>());
            assert_eq!(desc.len(), n);
        }
        let mut pairs: GenericVector<(i32, i32), P> = (0..300).map(|i| (i % 3, i)).collect();
        pairs.sort_by(|a, b| a.0.cmp(&b.0));
        let mut want: Vec<(i32, i32)> = (0..300).map(|i| (i % 3, i)).collect();
        want.sort_by_key(|p| p.0);
        assert_eq!(to_vec(&pairs), want, "stable (01:sort)");
    }

    pub fn sort_by<P: SharedPointerKind>() {
        let mut x: GenericVector<i32, P> = (0..5000).map(|i| (i * 7919) % 5000).collect();
        x.sort_by(|a, b| b.cmp(a));
        x.assert_invariants();
        assert_eq!(to_vec(&x), (0..5000).rev().collect::<Vec<_>>());
    }
}
