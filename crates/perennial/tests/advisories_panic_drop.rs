//! RUSTSEC-2026-0255 class: an element whose `Drop` panics while a collection clears, truncates,
//! retains or is dropped. No element may be dropped twice (Miri also checks for use after free),
//! on a uniquely owned collection and on a shared clone.

mod advisories_support;
use advisories_support::*;

use perennial::{HashMap, HashSet, OrdMap, OrdSet, Vector};

/// The keys whose `Drop` panics: first, middle, last.
fn victims() -> [i64; 3] {
    [0, N / 2, N - 1]
}

/// Runs `op` on a fresh collection and, separately, on a clone of one (then dropping the
/// original, so the victim's last owner is reached either way), with `victim`'s `Drop`
/// panicking, then checks the drop ledger.
fn probe<C: Clone>(build: impl Fn() -> C, op: impl Fn(C)) {
    for victim in victims() {
        reset();
        let fresh = build();
        panic_on_drop_of(victim);
        expect_panic(|| op(fresh));
        assert_no_double_drop();

        reset();
        let original = build();
        let copy = original.clone();
        panic_on_drop_of(victim);
        expect_panic(|| {
            op(copy);
            drop(original);
        });
        assert_no_double_drop();
    }
}

#[test]
fn vector_drop_panics() {
    let build = || elements(N).collect::<Vector<E>>();
    probe(build, drop);
    probe(build, |mut v| v.clear());
    probe(build, |mut v| v.truncate(0));
    probe(build, |mut v| drop(v.split_off(0)));
    probe(build, |mut v| v.retain(|_| false));
}

#[test]
fn ordmap_drop_panics() {
    let build = || elements(N).map(|e| (e.key, e)).collect::<OrdMap<i64, E>>();
    probe(build, drop);
    probe(build, |mut m| m.clear());
    probe(build, |m| drop(m.split(&(N / 3))));
    probe(build, |m| drop(m.without(&(N / 2)).skip(1)));
}

#[test]
fn ordset_drop_panics() {
    let build = || elements(N).collect::<OrdSet<E>>();
    probe(build, drop);
    probe(build, |mut s| s.clear());
    probe(build, |s| drop(s.skip(1).take(N as usize)));
    probe(build, |s| drop(s.split(&E::new(N / 3))));
}

#[test]
fn hashmap_drop_panics() {
    let build = || elements(N).map(|e| (e.key, e)).collect::<HashMap<i64, E>>();
    probe(build, drop);
    probe(build, |mut m| m.clear());
    probe(build, |mut m| m.retain(|_, _| false));
}

#[test]
fn hashset_drop_panics() {
    let build = || elements(N).collect::<HashSet<E>>();
    probe(build, drop);
    probe(build, |mut s| s.clear());
    probe(build, |mut s| s.retain(|_| false));
}
