//! COMPAT rows of docs/compat/vector.md: construction, element access, search, single
//! writes and the ends. Every body runs for both pointer kinds.

mod compat_vector_common;
use compat_vector_common::*;

both!(
    vector_type,
    new,
    unit,
    len,
    is_empty,
    is_inline,
    ptr_eq,
    clear,
    get,
    get_mut,
    front,
    head,
    front_mut,
    back,
    last,
    back_mut,
    index_of,
    contains,
    binary_search,
    binary_search_by,
    binary_search_by_key,
    assert_invariants,
);

mod bodies {
    use super::*;

    pub fn vector_type<P: SharedPointerKind>() {
        let v: GenericVector<String, P> = GenericVector::new();
        assert!(v.is_empty());
    }

    pub fn new<P: SharedPointerKind>() {
        let v: GenericVector<i32, P> = GenericVector::new();
        assert_eq!((v.len(), v.iter().count()), (0, 0));
    }

    pub fn unit<P: SharedPointerKind>() {
        assert_eq!(to_vec(&GenericVector::<_, P>::unit(7)), vec![7]);
    }

    pub fn len<P: SharedPointerKind>() {
        for n in [0, 1, 63, 64, 65, 300, 5000] {
            for s in shapes::<P>(n) {
                assert_eq!(s.len(), n as usize);
            }
        }
    }

    pub fn is_empty<P: SharedPointerKind>() {
        assert!(v::<P>(&[]).is_empty());
        assert!(!v::<P>(&[1]).is_empty());
    }

    pub fn is_inline<P: SharedPointerKind>() {
        assert!(v::<P>(&[]).is_inline());
        assert!(!(0..300).collect::<GenericVector<i32, P>>().is_inline());
    }

    pub fn ptr_eq<P: SharedPointerKind>() {
        let big: GenericVector<i32, P> = (0..300).collect();
        assert!(big.ptr_eq(&big.clone()));
        assert!(!v::<P>(&[]).ptr_eq(&v::<P>(&[])));
        let mut changed = big.clone();
        changed.set(299, 0);
        assert!(!big.ptr_eq(&changed));
        assert!(!big.ptr_eq(&(0..300).collect()));
    }

    pub fn clear<P: SharedPointerKind>() {
        let mut v: GenericVector<i32, P> = (0..300).collect();
        v.clear();
        assert!(v.is_empty());
        v.push_back(1);
        assert_eq!(to_vec(&v), vec![1]);
    }

    pub fn get<P: SharedPointerKind>() {
        for n in [0, 1, 64, 65, 300, 9000] {
            for s in shapes::<P>(n) {
                for i in 0..n {
                    assert_eq!(s.get(i as usize), Some(&i));
                }
                assert_eq!(s.get(n as usize), None);
            }
        }
    }

    pub fn get_mut<P: SharedPointerKind>() {
        for s in shapes::<P>(500) {
            let orig = s.clone();
            let mut s = s;
            for i in 0..500 {
                *s.get_mut(i).unwrap() += 1;
            }
            assert!(s.get_mut(500).is_none());
            assert_eq!(to_vec(&s), (1..501).collect::<Vec<_>>());
            assert_eq!(to_vec(&orig), (0..500).collect::<Vec<_>>());
        }
    }

    pub fn front<P: SharedPointerKind>() {
        assert_eq!(v::<P>(&[10, 20, 30]).front(), Some(&10));
        assert_eq!(v::<P>(&[]).front(), None);
    }

    pub fn head<P: SharedPointerKind>() {
        assert_eq!(v::<P>(&[10, 20, 30]).head(), Some(&10));
    }

    pub fn front_mut<P: SharedPointerKind>() {
        let mut x = v::<P>(&[10, 20]);
        *x.front_mut().unwrap() = 1;
        assert_eq!(to_vec(&x), vec![1, 20]);
        assert!(v::<P>(&[]).front_mut().is_none());
    }

    pub fn back<P: SharedPointerKind>() {
        assert_eq!(v::<P>(&[10, 20, 30]).back(), Some(&30));
        assert_eq!(v::<P>(&[]).back(), None);
    }

    pub fn last<P: SharedPointerKind>() {
        assert_eq!(v::<P>(&[10, 20, 30]).last(), Some(&30));
    }

    pub fn back_mut<P: SharedPointerKind>() {
        let mut x = v::<P>(&[10, 20]);
        *x.back_mut().unwrap() = 1;
        assert_eq!(to_vec(&x), vec![10, 1]);
        assert!(v::<P>(&[]).back_mut().is_none());
    }

    pub fn index_of<P: SharedPointerKind>() {
        assert_eq!(v::<P>(&[5, 5]).index_of(&5), Some(0));
        assert_eq!(v::<P>(&[1, 2]).index_of(&3), None);
    }

    pub fn contains<P: SharedPointerKind>() {
        assert!(v::<P>(&[1, 2]).contains(&2));
        assert!(!v::<P>(&[1, 2]).contains(&3));
    }

    pub fn binary_search<P: SharedPointerKind>() {
        let x = v::<P>(&[10, 20, 30]);
        assert_eq!(x.binary_search(&20), Ok(1));
        assert_eq!(x.binary_search(&25), Err(2));
        assert_eq!(x.binary_search(&5), Err(0));
        assert_eq!(x.binary_search(&99), Err(3));
        assert_eq!(v::<P>(&[]).binary_search(&1), Err(0));
        let dup = v::<P>(&[1, 2, 2, 2, 3]);
        assert!(matches!(dup.binary_search(&2), Ok(1..=3)));
        for s in shapes::<P>(3000) {
            for i in (0..3000).step_by(7) {
                assert_eq!(s.binary_search(&i), Ok(i as usize));
            }
        }
    }

    pub fn binary_search_by<P: SharedPointerKind>() {
        let x = v::<P>(&[10, 20, 30]);
        assert_eq!(x.binary_search_by(|e| e.cmp(&30)), Ok(2));
        assert_eq!(x.binary_search_by(|e| e.cmp(&0)), Err(0));
    }

    pub fn binary_search_by_key<P: SharedPointerKind>() {
        assert_eq!(
            v::<P>(&[10, 20, 30]).binary_search_by_key(&2, |x| x / 10),
            Ok(1)
        );
    }

    pub fn assert_invariants<P: SharedPointerKind>() {
        for n in [0, 1, 64, 4097, 70_000] {
            for s in shapes::<P>(n) {
                s.assert_invariants();
            }
        }
    }
}
