// Crate-level items: the macros, the modules and their type paths, `iter::unfold`, auto traits
// (docs/compat/crate.md), plus the helpers the other body files use.

fn panic_text(f: impl FnOnce()) -> String {
    let err = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).expect_err("a panic");
    match err.downcast_ref::<&str>() {
        Some(s) => (*s).to_string(),
        None => err.downcast_ref::<String>().cloned().expect("a string payload"),
    }
}

fn de<I: DoubleEndedIterator>(_: &I) {}
fn exact<I: ExactSizeIterator>(_: &I) {}
fn fused<I: std::iter::FusedIterator>(_: &I) {}

fn hash_of<T: std::hash::Hash + ?Sized>(t: &T) -> u64 {
    use std::hash::Hasher;
    let mut h = std::collections::hash_map::DefaultHasher::new();
    t.hash(&mut h);
    h.finish()
}

fn hash_seq<T: std::hash::Hash>(items: &[T]) -> u64 {
    use std::hash::Hasher;
    let mut h = std::collections::hash_map::DefaultHasher::new();
    items.iter().for_each(|i| i.hash(&mut h));
    h.finish()
}

fn eq<T: Eq>(_: &T) {}
fn ord<T: Ord>(_: &T) {}

/// True when `$t` is `Send`: autoref specialisation picks the inherent method when it holds.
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

fn crate_macros() {
    let e: cut::Vector<i32> = cut::vector![];
    let v: cut::Vector<i32> = cut::vector![1, 2, 3,];
    assert_eq!((e.len(), v.len()), (0, 3));
    let hm: cut::HashMap<i32, &str> = cut::hashmap! {1 => "a", 1 => "b",};
    assert_eq!((hm.len(), hm.get(&1)), (1, Some(&"b")));
    let he: cut::HashMap<i32, i32> = cut::hashmap! {};
    assert!(he.is_empty());
    let hs: cut::HashSet<i32> = cut::hashset![1, 2, 2,];
    assert_eq!(hs.len(), 2);
    let om: cut::OrdMap<i32, i32> = cut::ordmap! {2 => 20, 1 => 10};
    assert_eq!(om.keys().copied().collect::<Vec<_>>(), [1, 2]);
    let oe: cut::OrdMap<i32, i32> = cut::ordmap! {};
    assert!(oe.is_empty());
    let os: cut::OrdSet<i32> = cut::ordset![3, 1, 2];
    assert_eq!(os.iter().copied().collect::<Vec<_>>(), [1, 2, 3]);

    // im-rc's multi-step arms recurse through the bare macro name, so it must be in scope.
    use cut::{get_in, update_in};
    let nested: cut::Vector<cut::Vector<i32>> = cut::vector![cut::vector![1, 2, 3], cut::vector![4, 5, 6]];
    assert_eq!(get_in![nested, 1 => 2], Some(&6));
    assert_eq!(get_in![nested, 5 => 0], None);
    let m: cut::OrdMap<i32, i32> = cut::ordmap! {1 => 1};
    assert_eq!(cut::get_in![m, &1], Some(&1));
    let hv: cut::HashMap<&str, cut::Vector<i32>> = cut::hashmap! {"a" => cut::vector![1]};
    assert_eq!(get_in![hv, &"a" => 0], Some(&1));
    assert_eq!(get_in![hv, &"z" => 0], None);

    let updated = update_in![nested, 1 => 2, 1337];
    assert_eq!(updated, cut::vector![cut::vector![1, 2, 3], cut::vector![4, 5, 1337]]);
    assert_eq!(cut::update_in![m, 5, 9], cut::ordmap! {1 => 1, 5 => 9});
    let hv2 = update_in![hv, "a" => 0, 5];
    assert_eq!(hv2.get("a"), Some(&cut::vector![5]));
    assert_eq!(
        panic_text(|| {
            let n: cut::Vector<cut::Vector<i32>> = cut::vector![cut::vector![1]];
            let _ = update_in![n, 0 => 5, 1];
        }),
        "Vector::index_mut: index out of bounds"
    );
    assert_eq!(
        panic_text(|| {
            let n: cut::Vector<cut::Vector<i32>> = cut::vector![cut::vector![1]];
            let _ = update_in![n, 3 => 0, 1];
        }),
        "update_in! macro: key not found in target"
    );
}

fn crate_modules_and_iter() {
    let _: cut::vector::Vector<i32> = cut::Vector::<i32>::new();
    let _: cut::hashmap::HashMap<i32, i32> = cut::HashMap::<i32, i32>::new();
    let _: cut::hashset::HashSet<i32> = cut::HashSet::<i32>::new();
    let _: cut::ordmap::OrdMap<i32, i32> = cut::OrdMap::<i32, i32>::new();
    let _: cut::ordset::OrdSet<i32> = cut::OrdSet::<i32>::new();

    let it = cut::iter::unfold(0, |s| if s < 3 { Some((s * 10, s + 1)) } else { None });
    assert_eq!(it.collect::<Vec<i32>>(), [0, 10, 20]);

    assert!(!is_send!(cut::Vector<i32>) && !is_send!(&'static cut::Vector<i32>));
    assert!(!is_send!(cut::HashMap<i32, i32>) && !is_send!(&'static cut::HashMap<i32, i32>));
    assert!(!is_send!(cut::HashSet<i32>) && !is_send!(&'static cut::HashSet<i32>));
    assert!(!is_send!(cut::OrdMap<i32, i32>) && !is_send!(&'static cut::OrdMap<i32, i32>));
    assert!(!is_send!(cut::OrdSet<i32>) && !is_send!(&'static cut::OrdSet<i32>));
    assert!(is_send!(Vec<i32>), "the probe tells Send apart");
}

fn crate_items() {
    crate_macros();
    crate_modules_and_iter();
}
