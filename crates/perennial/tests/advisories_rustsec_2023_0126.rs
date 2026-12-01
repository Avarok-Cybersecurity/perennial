//! RUSTSEC-2023-0126: inserting into im's OrdSet broke the aliasing rules (Miri flags collecting
//! eleven Strings). The same collect, and String inserts in three orders into OrdSet and OrdMap,
//! must be clean under Miri (CI: `cargo miri test --test 'advisories*'`).

use perennial::shared_ptr::{ArcK, RcK, SharedPointerKind};
use perennial::{GenericOrdMap, GenericOrdSet};

const MAX: usize = if cfg!(miri) { 60 } else { 200 };

fn collect_strings<P: SharedPointerKind>() {
    let s: GenericOrdSet<String, P> = (0..11).map(|x| x.to_string()).collect();
    assert_eq!(s.len(), 11);
    let mut sorted: Vec<String> = (0..11).map(|x| x.to_string()).collect();
    sorted.sort();
    assert!(s.iter().eq(sorted.iter()));
}

#[test]
fn ordset_collects_eleven_strings() {
    collect_strings::<ArcK>();
    collect_strings::<RcK>();
}

/// Ascending, descending and interleaved (even keys up, then odd keys down).
fn orders() -> [Vec<usize>; 3] {
    let up: Vec<usize> = (1..=MAX).collect();
    let down: Vec<usize> = (1..=MAX).rev().collect();
    let mixed = (1..=MAX)
        .filter(|k| k % 2 == 0)
        .chain((1..=MAX).filter(|k| k % 2 == 1).rev());
    [up, down, mixed.collect()]
}

fn inserts<P: SharedPointerKind>() {
    for order in orders() {
        let mut set = GenericOrdSet::<String, P>::new();
        let mut map = GenericOrdMap::<String, String, P>::new();
        for k in &order {
            set.insert(format!("{k:04}"));
            map.insert(format!("{k:04}"), k.to_string());
        }
        assert_eq!((set.len(), map.len()), (MAX, MAX));
        assert!(set.iter().zip(set.iter().skip(1)).all(|(a, b)| a < b));
        assert!(map.keys().eq(set.iter()));
    }
}

#[test]
fn string_inserts_in_three_orders() {
    inserts::<ArcK>();
    inserts::<RcK>();
}
