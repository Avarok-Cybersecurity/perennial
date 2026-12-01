//! A panicking `Clone`, `Ord::cmp` or `Hash::hash` part-way through a write to a shared
//! collection: the panic propagates, both copies stay valid (`len()` equals what iteration
//! yields), and every element is dropped at most once (Miri checks the memory).

mod advisories_support;
use advisories_support::*;

use perennial::{HashMap, HashSet, OrdMap, OrdSet, Vector};

/// After a caught panic, a collection's length agrees with its iteration.
fn consistent(len: usize, iterated: usize) {
    assert_eq!(len, iterated, "len() and iteration disagree");
}

/// Builds a collection, clones it, makes the `n`th clone or comparison panic during `write`,
/// then checks both copies and the drop ledger.
fn probe<C: Clone>(build: impl Fn() -> C, check: impl Fn(&C), write: impl Fn(&mut C), cmp: bool) {
    let mut panics = 0;
    for n in [0, 1, 5, 40] {
        reset();
        let original = build();
        let mut copy = original.clone();
        if cmp {
            panic_after_cmps(n);
        } else {
            panic_after_clones(n);
        }
        let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| write(&mut copy)));
        clear_switches();
        panics += usize::from(caught.is_err());
        check(&original);
        check(&copy);
        drop((original, copy));
        assert_no_double_drop();
    }
    assert!(panics > 0, "the switch never fired");
}

#[test]
fn vector_panics_while_writing_a_clone() {
    let build = || elements(N).collect::<Vector<E>>();
    let check = |v: &Vector<E>| consistent(v.len(), v.iter().count());
    probe(
        build,
        check,
        |v| drop(v.set(N as usize / 2, E::new(-1))),
        false,
    );
    probe(
        build,
        check,
        |v| v.insert(N as usize / 2, E::new(-1)),
        false,
    );
    probe(
        build,
        check,
        |v| v.iter_mut().for_each(|e| e.key += 1),
        false,
    );
    probe(build, check, |v| v.sort(), true);
    probe(build, check, |v| v.sort(), false);
    probe(build, check, |v| v.sort_by(|a, b| b.cmp(a)), true);
}

#[test]
fn ordmap_panics_while_writing_a_clone() {
    let build = || {
        elements(N)
            .map(|e| (E::new(e.key), e))
            .collect::<OrdMap<E, E>>()
    };
    let check = |m: &OrdMap<E, E>| consistent(m.len(), m.iter().count());
    probe(
        build,
        check,
        |m| drop(m.insert(E::new(N / 2), E::new(0))),
        false,
    );
    probe(
        build,
        check,
        |m| drop(m.insert(E::new(N / 2), E::new(0))),
        true,
    );
    probe(build, check, |m| drop(m.remove(&E::new(N / 3))), true);
}

#[test]
fn ordset_panics_while_writing_a_clone() {
    let build = || elements(N).collect::<OrdSet<E>>();
    let check = |s: &OrdSet<E>| consistent(s.len(), s.iter().count());
    probe(build, check, |s| drop(s.insert(E::new(N + 1))), false);
    probe(build, check, |s| drop(s.insert(E::new(N / 2))), true);
    probe(build, check, |s| drop(s.remove(&E::new(N / 3))), true);
}

#[test]
fn hashmap_panics_while_writing_a_clone() {
    let build = || {
        elements(N)
            .map(|e| (E::new(e.key), e))
            .collect::<HashMap<E, E>>()
    };
    let check = |m: &HashMap<E, E>| consistent(m.len(), m.iter().count());
    probe(
        build,
        check,
        |m| drop(m.insert(E::new(N / 2), E::new(0))),
        false,
    );
    probe(
        build,
        check,
        |m| drop(m.insert(E::new(N + 1), E::new(0))),
        true,
    );
    probe(build, check, |m| drop(m.remove(&E::new(N / 3))), true);
}

#[test]
fn hashset_panics_while_writing_a_clone() {
    let build = || elements(N).collect::<HashSet<E>>();
    let check = |s: &HashSet<E>| consistent(s.len(), s.iter().count());
    probe(build, check, |s| drop(s.insert(E::new(N + 1))), false);
    probe(build, check, |s| drop(s.insert(E::new(N / 2))), true);
    probe(build, check, |s| drop(s.remove(&E::new(N / 3))), true);
}
