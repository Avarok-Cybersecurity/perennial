//! Clone-then-mutate independence (the RUSTSEC-2023-0126 class): after a clone, writes to
//! either copy never show in the other, for every collection and both pointer kinds.

use perennial::shared_ptr::{ArcK, RcK, SharedPointerKind};
use perennial::{GenericHashMap, GenericHashSet, GenericOrdMap, GenericOrdSet, GenericVector};
use std::collections::hash_map::RandomState;

const N: usize = if cfg!(miri) { 140 } else { 1000 };

fn strings(n: usize) -> impl Iterator<Item = String> {
    (0..n).map(|i| format!("{i:05}"))
}

fn vector<P: SharedPointerKind>() {
    let a: GenericVector<String, P> = strings(N).collect();
    let mut b = a.clone();
    b.set(N / 2, "changed".into());
    b.push_front("front".into());
    b.remove(N - 1);
    assert!(
        a.iter().eq(strings(N).collect::<Vec<_>>().iter()),
        "the original is unchanged"
    );
    let mut a = a;
    a.push_back("back".into());
    assert_eq!(
        (b.len(), b[N / 2 + 1].as_str(), b[0].as_str()),
        (N, "changed", "front")
    );
}

fn ord<P: SharedPointerKind>() {
    let a: GenericOrdMap<String, usize, P> = strings(N).zip(0usize..).collect();
    let s: GenericOrdSet<String, P> = strings(N).collect();
    let (mut b, mut t) = (a.clone(), s.clone());
    b.insert("zzz".into(), 0);
    b.remove("00000");
    *b.get_mut("00001").expect("present") = 99;
    t.insert("zzz".into());
    t.remove("00000");
    assert_eq!((a.len(), a.get("00001"), a.get("zzz")), (N, Some(&1), None));
    assert_eq!(
        (s.len(), s.contains("00000"), s.contains("zzz")),
        (N, true, false)
    );
    assert_eq!((b.len(), b.get("00001"), t.len()), (N, Some(&99), N));
}

fn hash<P: SharedPointerKind>() {
    let a: GenericHashMap<String, usize, RandomState, P> = strings(N).zip(0usize..).collect();
    let s: GenericHashSet<String, RandomState, P> = strings(N).collect();
    let (mut b, mut t) = (a.clone(), s.clone());
    b.insert("zzz".into(), 0);
    b.remove("00000");
    *b.get_mut("00001").expect("present") = 99;
    t.insert("zzz".into());
    t.remove("00000");
    assert_eq!((a.len(), a.get("00001"), a.get("zzz")), (N, Some(&1), None));
    assert_eq!(
        (s.len(), s.contains("00000"), s.contains("zzz")),
        (N, true, false)
    );
    assert_eq!((b.len(), b.get("00001"), t.len()), (N, Some(&99), N));
}

#[test]
fn vector_clones_are_independent() {
    vector::<ArcK>();
    vector::<RcK>();
}

#[test]
fn ordmap_and_ordset_clones_are_independent() {
    ord::<ArcK>();
    ord::<RcK>();
}

#[test]
fn hashmap_and_hashset_clones_are_independent() {
    hash::<ArcK>();
    hash::<RcK>();
}
