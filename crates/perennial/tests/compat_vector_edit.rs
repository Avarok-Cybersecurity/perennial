//! COMPAT rows of docs/compat/vector.md: single-element writes and the ends.

mod compat_vector_common;
use compat_vector_common::*;

both!(
    set,
    update,
    swap,
    insert,
    remove,
    insert_ord,
    insert_ord_by,
    insert_ord_by_key,
    push_front,
    push_back,
    pop_front,
    pop_back,
);

mod bodies {
    use super::*;

    pub fn set<P: SharedPointerKind>() {
        let mut x = v::<P>(&[10, 20, 30]);
        assert_eq!(x.set(1, 0), 20);
        assert_eq!(to_vec(&x), vec![10, 0, 30]);
        let msg = panic_msg(|| {
            x.set(3, 0);
        });
        assert_eq!(msg, "Vector::index_mut: index out of bounds");
    }

    pub fn update<P: SharedPointerKind>() {
        let x = v::<P>(&[10, 20, 30]);
        assert_eq!(to_vec(&x.update(0, 1)), vec![1, 20, 30]);
        assert_eq!(to_vec(&x), vec![10, 20, 30]);
        let msg = panic_msg(|| x.update(3, 0));
        assert_eq!(msg, "Vector::index_mut: index out of bounds");
    }

    pub fn swap<P: SharedPointerKind>() {
        for s in shapes::<P>(700) {
            let mut s = s;
            s.swap(0, 699);
            s.swap(100, 101);
            s.swap(5, 5);
            let mut want: Vec<i32> = (0..700).collect();
            want.swap(0, 699);
            want.swap(100, 101);
            assert_eq!(to_vec(&s), want);
            s.swap(900, 900);
            let msg = panic_msg(|| s.swap(0, 700));
            assert_eq!(msg, "Vector::index_mut: index out of bounds");
        }
    }

    pub fn insert<P: SharedPointerKind>() {
        let mut x = v::<P>(&[10, 20, 30]);
        x.insert(3, 99);
        x.insert(1, 15);
        assert_eq!(to_vec(&x), vec![10, 15, 20, 30, 99]);
        let mut e = v::<P>(&[]);
        e.insert(0, 1);
        assert_eq!(to_vec(&e), vec![1]);
        assert_eq!(
            panic_msg(|| x.insert(9, 0)),
            "assertion failed: index < self.len()"
        );
        for s in shapes::<P>(1000) {
            let mut s = s;
            let mut want: Vec<i32> = (0..1000).collect();
            for (k, at) in [0usize, 1000, 500, 63, 64, 65, 129, 999]
                .into_iter()
                .enumerate()
            {
                s.insert(at, -(k as i32));
                want.insert(at, -(k as i32));
                s.assert_invariants();
            }
            assert_eq!(to_vec(&s), want);
        }
    }

    pub fn remove<P: SharedPointerKind>() {
        let mut x = v::<P>(&[10, 20, 30]);
        assert_eq!(x.remove(1), 20);
        assert_eq!(to_vec(&x), vec![10, 30]);
        assert_eq!(
            panic_msg(|| {
                x.remove(2);
            }),
            "assertion failed: index < self.len()"
        );
        let msg = panic_msg(|| {
            v::<P>(&[]).remove(0);
        });
        assert_eq!(msg, "assertion failed: index < self.len()");
        for s in shapes::<P>(1000) {
            let mut s = s;
            let mut want: Vec<i32> = (0..1000).collect();
            for at in [0usize, 998, 500, 63, 64, 65, 129, 0] {
                assert_eq!(s.remove(at), want.remove(at));
                s.assert_invariants();
            }
            assert_eq!(to_vec(&s), want);
        }
    }

    pub fn insert_ord<P: SharedPointerKind>() {
        let mut x: GenericVector<(i32, &str), P> = [(1, "a"), (2, "a")].into();
        x.insert_ord((1, "b"));
        assert_eq!(to_vec(&x), vec![(1, "a"), (1, "b"), (2, "a")]);
        let mut s = v::<P>(&[]);
        for i in [5, 1, 9, 1, 3, 7, 7, 0] {
            s.insert_ord(i);
        }
        assert_eq!(to_vec(&s), vec![0, 1, 1, 3, 5, 7, 7, 9]);
    }

    pub fn insert_ord_by<P: SharedPointerKind>() {
        let mut x = v::<P>(&[3, 2, 1]);
        x.insert_ord_by(2, |a, b| b.cmp(a));
        assert_eq!(to_vec(&x), vec![3, 2, 2, 1]);
    }

    pub fn insert_ord_by_key<P: SharedPointerKind>() {
        let mut x: GenericVector<(i32, char), P> = [(1, 'a'), (3, 'c')].into();
        x.insert_ord_by_key((2, 'z'), |p| p.0);
        assert_eq!(to_vec(&x), vec![(1, 'a'), (2, 'z'), (3, 'c')]);
        x.insert_ord_by_key((1, 'y'), |p| p.0);
        assert_eq!(x[1], (1, 'y'));
    }

    pub fn push_front<P: SharedPointerKind>() {
        let mut x = v::<P>(&[]);
        for i in 0..5000 {
            x.push_front(i);
        }
        x.assert_invariants();
        assert_eq!(to_vec(&x), (0..5000).rev().collect::<Vec<_>>());
    }

    pub fn push_back<P: SharedPointerKind>() {
        let mut x = v::<P>(&[]);
        for i in 0..5000 {
            x.push_back(i);
        }
        x.assert_invariants();
        assert_eq!(to_vec(&x), (0..5000).collect::<Vec<_>>());
    }

    pub fn pop_front<P: SharedPointerKind>() {
        assert_eq!(v::<P>(&[]).pop_front(), None);
        for s in shapes::<P>(700) {
            let mut s = s;
            for i in 0..700 {
                assert_eq!(s.pop_front(), Some(i));
            }
            assert_eq!(s.pop_front(), None);
        }
    }

    pub fn pop_back<P: SharedPointerKind>() {
        assert_eq!(v::<P>(&[]).pop_back(), None);
        for s in shapes::<P>(700) {
            let mut s = s;
            for i in (0..700).rev() {
                assert_eq!(s.pop_back(), Some(i));
            }
            assert_eq!(s.pop_back(), None);
        }
    }
}
