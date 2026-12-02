//! COMPAT rows of docs/compat/vector-types.md: iterator types and trait implementations.

mod compat_vector_common;
use compat_vector_common::*;

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use perennial::generic::vector::{ConsumingIter, Iter};

both!(
    impl_clone,
    impl_default,
    impl_debug,
    impl_eq,
    impl_ord,
    impl_hash,
    impl_index,
    impl_index_mut,
    impl_add,
    impl_add_ref,
    impl_sum,
    impl_extend,
    impl_from_iterator,
    impl_into_iterator,
    impl_into_iterator_ref,
    impl_into_iterator_mut,
    impl_from_vec,
    impl_from_vec_ref,
    impl_from_slice,
    impl_from_vector_of_refs,
    impl_from_array,
);

#[test]
fn auto_traits() {
    fn send_sync<T: Send + Sync>() {}
    send_sync::<GenericVector<i32, ArcK>>();
    send_sync::<Iter<'static, i32, ArcK>>();
    send_sync::<ConsumingIter<i32, ArcK>>();
}

fn hash_of<T: Hash>(t: &T) -> u64 {
    let mut h = DefaultHasher::new();
    t.hash(&mut h);
    h.finish()
}

mod bodies {
    use super::*;

    pub fn impl_clone<P: SharedPointerKind>() {
        for s in shapes::<P>(1000) {
            let mut c = s.clone();
            c.push_back(-1);
            c.set(0, -2);
            c.push_front(-3);
            assert_eq!(to_vec(&s), (0..1000).collect::<Vec<_>>());
            assert_eq!(c.len(), 1002);
        }
    }

    pub fn impl_default<P: SharedPointerKind>() {
        assert!(GenericVector::<i32, P>::default().is_empty());
    }

    pub fn impl_debug<P: SharedPointerKind>() {
        assert_eq!(format!("{:?}", v::<P>(&[10, 20, 30])), "[10, 20, 30]");
        assert_eq!(format!("{:?}", v::<P>(&[])), "[]");
        assert_eq!(
            format!("{:#?}", v::<P>(&[1, 2])),
            format!("{:#?}", vec![1, 2])
        );
    }

    pub fn impl_eq<P: SharedPointerKind>() {
        let all = shapes::<P>(3000);
        for a in &all {
            for b in &all {
                assert_eq!(a, b);
            }
        }
        let mut other = all[0].clone();
        other.set(2999, 0);
        assert_ne!(all[1], other);
        assert_ne!(v::<P>(&[1, 2]), v::<P>(&[1, 2, 3]));
        let nan: GenericVector<f64, P> = std::iter::repeat_n(f64::NAN, 300).collect();
        assert_ne!(nan, nan.clone(), "no identity short-cut");
    }

    pub fn impl_ord<P: SharedPointerKind>() {
        assert!(v::<P>(&[1, 2]) < v::<P>(&[1, 2, 0]));
        assert!(v::<P>(&[2]) > v::<P>(&[1, 9]));
        let a: GenericVector<f64, P> = [1.0, f64::NAN].into();
        let b: GenericVector<f64, P> = [1.0, 2.0].into();
        assert_eq!(a.partial_cmp(&b), None);
    }

    pub fn impl_hash<P: SharedPointerKind>() {
        let mut h = DefaultHasher::new();
        for i in [1, 2, 3] {
            i.hash(&mut h);
        }
        assert_eq!(hash_of(&v::<P>(&[1, 2, 3])), h.finish(), "no length prefix");
        let all = shapes::<P>(2000);
        assert!(all.iter().all(|s| hash_of(s) == hash_of(&all[0])));
    }

    pub fn impl_index<P: SharedPointerKind>() {
        let x = v::<P>(&[10, 20, 30]);
        assert_eq!(x[2], 30);
        assert_eq!(
            panic_msg(|| x[3]),
            "Vector::index: index out of bounds: 3 < 3"
        );
        let big: GenericVector<i32, P> = (0..1000).collect();
        assert_eq!(
            panic_msg(|| big[1000]),
            "Vector::index: index out of bounds: 1000 < 1000"
        );
    }

    pub fn impl_index_mut<P: SharedPointerKind>() {
        let mut x = v::<P>(&[10, 20, 30]);
        x[1] = 0;
        assert_eq!(to_vec(&x), vec![10, 0, 30]);
        assert_eq!(
            panic_msg(|| x[3] = 1),
            "Vector::index_mut: index out of bounds"
        );
    }

    pub fn impl_add<P: SharedPointerKind>() {
        assert_eq!(to_vec(&(v::<P>(&[1]) + v::<P>(&[2, 3]))), vec![1, 2, 3]);
    }

    pub fn impl_add_ref<P: SharedPointerKind>() {
        let (a, b) = (v::<P>(&[1]), v::<P>(&[2]));
        assert_eq!(to_vec(&(&a + &b)), vec![1, 2]);
        assert_eq!(to_vec(&a), vec![1]);
    }

    pub fn impl_sum<P: SharedPointerKind>() {
        let total: GenericVector<i32, P> =
            (0..50).map(|k| (k * 100..k * 100 + 100).collect()).sum();
        assert_eq!(to_vec(&total), (0..5000).collect::<Vec<_>>());
    }

    pub fn impl_extend<P: SharedPointerKind>() {
        let mut x = v::<P>(&[1]);
        x.extend(vec![2, 3]);
        assert_eq!(to_vec(&x), vec![1, 2, 3]);
    }

    pub fn impl_from_iterator<P: SharedPointerKind>() {
        let x: GenericVector<i32, P> = (0..10).collect();
        assert_eq!(to_vec(&x), (0..10).collect::<Vec<_>>());
    }

    pub fn impl_into_iterator<P: SharedPointerKind>() {
        let x = v::<P>(&[10, 20, 30]);
        assert_eq!(x.into_iter().rev().collect::<Vec<_>>(), vec![30, 20, 10]);
    }

    pub fn impl_into_iterator_ref<P: SharedPointerKind>() {
        let x = v::<P>(&[10, 20, 30]);
        assert_eq!((&x).into_iter().count(), 3);
    }

    pub fn impl_into_iterator_mut<P: SharedPointerKind>() {
        let mut x = v::<P>(&[10, 20, 30]);
        for e in &mut x {
            *e += 1;
        }
        assert_eq!(to_vec(&x), vec![11, 21, 31]);
    }

    pub fn impl_from_vec<P: SharedPointerKind>() {
        for n in [0, 1, 63, 64, 65, 128, 4097] {
            let x: GenericVector<i32, P> = (0..n).collect::<Vec<_>>().into();
            x.assert_invariants();
            assert_eq!(to_vec(&x), (0..n).collect::<Vec<_>>());
        }
    }

    pub fn impl_from_vec_ref<P: SharedPointerKind>() {
        let x: GenericVector<i32, P> = (&vec![1, 2]).into();
        assert_eq!(to_vec(&x), vec![1, 2]);
    }

    pub fn impl_from_slice<P: SharedPointerKind>() {
        let x: GenericVector<i32, P> = (&[1, 2][..]).into();
        assert_eq!(to_vec(&x), vec![1, 2]);
    }

    pub fn impl_from_vector_of_refs<P: SharedPointerKind>() {
        let words = ["a".to_string(), "b".to_string()];
        let refs: GenericVector<&String, P> = words.iter().collect();
        let owned: GenericVector<String, P> = (&refs).into();
        assert_eq!(to_vec(&owned), words.to_vec());
    }

    pub fn impl_from_array<P: SharedPointerKind>() {
        let x: GenericVector<i32, P> = [1, 2, 3].into();
        assert_eq!(to_vec(&x), vec![1, 2, 3]);
    }
}
