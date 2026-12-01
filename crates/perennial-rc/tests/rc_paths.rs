//! perennial-rc: every alias fixes the pointer kind to `RcK`, the collections are `!Send` and
//! `!Sync`, and the macros build this crate's types.

use perennial_rc::shared_ptr::{DefaultSharedPtr, RcK};
use perennial_rc::{get_in, hashmap, hashset, ordmap, ordset, update_in, vector};
use perennial_rc::{HashMap, HashSet, OrdMap, OrdSet, Vector};
use std::collections::hash_map::RandomState;

/// True when `T` is `Send`: autoref specialisation picks the inherent-like impl when it holds.
macro_rules! is_send {
    ($t:ty) => {{
        #[allow(dead_code)]
        trait No {
            fn send(&self) -> bool {
                false
            }
        }
        impl<T: ?Sized> No for core::marker::PhantomData<T> {}
        struct Probe<T: ?Sized>(core::marker::PhantomData<T>);
        impl<T: ?Sized + Send> Probe<T> {
            #[allow(dead_code)]
            fn send(&self) -> bool {
                true
            }
        }
        impl<T: ?Sized> core::ops::Deref for Probe<T> {
            type Target = core::marker::PhantomData<T>;
            fn deref(&self) -> &Self::Target {
                &self.0
            }
        }
        Probe::<$t>(core::marker::PhantomData).send()
    }};
}

macro_rules! is_sync {
    ($t:ty) => {
        is_send!(&'static $t)
    };
}

#[test]
fn default_shared_ptr_is_rc() {
    let v: perennial::GenericVector<i32, RcK> = Vector::<i32>::new();
    let _: perennial::GenericVector<i32, DefaultSharedPtr> = v;
    let _: perennial::GenericHashMap<i32, i32, RandomState, RcK> = HashMap::<i32, i32>::new();
    let _: perennial::GenericHashSet<i32, RandomState, RcK> = HashSet::<i32>::new();
    let _: perennial::GenericOrdMap<i32, i32, RcK> = OrdMap::<i32, i32>::new();
    let _: perennial::GenericOrdSet<i32, RcK> = OrdSet::<i32>::new();
}

#[test]
fn collections_are_not_send_or_sync() {
    assert!(!is_send!(Vector<i32>) && !is_sync!(Vector<i32>));
    assert!(!is_send!(HashMap<i32, i32>) && !is_sync!(HashMap<i32, i32>));
    assert!(!is_send!(HashSet<i32>) && !is_sync!(HashSet<i32>));
    assert!(!is_send!(OrdMap<i32, i32>) && !is_sync!(OrdMap<i32, i32>));
    assert!(!is_send!(OrdSet<i32>) && !is_sync!(OrdSet<i32>));
    assert!(!is_send!(perennial_rc::vector::Iter<'static, i32>));
    assert!(is_send!(perennial::Vector<i32>) && is_sync!(perennial::Vector<i32>));
    assert!(
        is_send!(perennial::HashMap<i32, i32>),
        "the probe tells Send apart"
    );
}

#[test]
fn macros_build_rc_collections() {
    let v: perennial::GenericVector<i32, RcK> = vector![1, 2, 3];
    let hm: perennial::GenericHashMap<i32, i32, RandomState, RcK> = hashmap! {1 => 2};
    let hs: perennial::GenericHashSet<i32, RandomState, RcK> = hashset![1];
    let om: perennial::GenericOrdMap<i32, i32, RcK> = ordmap! {1 => 2};
    let os: perennial::GenericOrdSet<i32, RcK> = ordset![1];
    assert_eq!(
        (v.len(), hm.len(), hs.len(), om.len(), os.len()),
        (3, 1, 1, 1, 1)
    );
    let nested = vector![vector![1, 2], vector![3]];
    assert_eq!(get_in![nested, 1 => 0], Some(&3));
    assert_eq!(
        update_in![nested, 1 => 0, 7],
        vector![vector![1, 2], vector![7]]
    );
}

#[test]
fn module_paths() {
    let mut m: perennial_rc::hashmap::HashMap<i32, i32> = hashmap! {1 => 1};
    let _: perennial_rc::hashmap::Iter<'_, i32, i32> = m.iter();
    let _: Option<perennial_rc::hashmap::Entry<'_, i32, i32, RandomState>> = Some(m.entry(1));
    let o: perennial_rc::ordmap::OrdMap<i32, i32> = ordmap! {1 => 1};
    let _: perennial_rc::ordmap::RangedIter<'_, i32, i32> = o.range(..);
    let s: perennial_rc::ordset::OrdSet<i32> = ordset![1];
    let _: perennial_rc::ordset::RangedIter<'_, i32> = s.range(..);
    let v: perennial_rc::vector::Vector<i32> = vector![1];
    let _: perennial_rc::vector::Focus<'_, i32> = v.focus();
    let it = perennial_rc::iter::unfold(0, |s| (s < 2).then_some((s, s + 1)));
    assert_eq!(it.collect::<Vec<_>>(), [0, 1]);
}
