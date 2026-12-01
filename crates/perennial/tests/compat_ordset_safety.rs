//! Panic safety of the set: `Ord`, `Clone` and `Drop` panic on the n-th call
//! during every mutating method, on owned and shared sets; see
//! compat_ordmap_safety.rs for the map and the element type.

#[path = "compat_ordmap_safety_support/mod.rs"]
mod compat_ordmap_safety_support;
use compat_ordmap_safety_support::*;

use perennial::generic::ordset::GenericOrdSet;
use perennial::shared_ptr::RcK;

type Set = GenericOrdSet<E, RcK>;

const SIZES: [u32; 4] = [5, 140, 300, 3000];

/// Calls per arm to try: every n for small sets, a spread for large ones.
fn budgets(n: u32) -> Vec<usize> {
    if n <= 300 {
        (0..64).collect()
    } else {
        (0..400).step_by(13).collect()
    }
}

type SetOp = fn(&mut Set, u32);

fn set_ops() -> Vec<(&'static str, SetOp)> {
    vec![
        ("insert", |s, n| {
            let old = s.insert(E::new(n | 1));
            drop(old);
        }),
        ("insert existing", |s, n| {
            let old = s.insert(E::new(n & !1));
            drop(old);
        }),
        ("remove", |s, n| {
            let p = E::new(n & !1);
            let old = s.remove(&p);
            drop((old, p));
        }),
        ("remove_min", |s, _| {
            let old = s.remove_min();
            drop(old);
        }),
        ("remove_max", |s, _| {
            let old = s.remove_max();
            drop(old);
        }),
        ("split", |s, n| {
            let p = E::new(n);
            let (l, r) = std::mem::take(s).split(&p);
            *s = l;
            drop((r, p));
        }),
        ("union", |s, n| {
            let o: Set = (0..n / 4 + 1).map(E::new).collect();
            *s = std::mem::take(s).union(o);
        }),
        ("intersection", |s, n| {
            let o: Set = (0..n).map(E::new).collect();
            *s = std::mem::take(s).intersection(o);
        }),
        ("collect", |s, n| *s = (0..n).rev().map(E::new).collect()),
    ]
}

#[test]
fn set_survives_panicking_ord_clone_and_drop() {
    for n in SIZES {
        for (name, op) in set_ops() {
            let arms = budgets(n)
                .into_iter()
                .flat_map(|b| [Arm::Cmp(b), Arm::Clone(b)]);
            for arm in arms.chain([Arm::Drop(0), Arm::Drop(n)]) {
                for shared in [false, true] {
                    reset();
                    {
                        let mut s: Set = (0..n).map(|k| E::new(2 * k)).collect();
                        let keep = shared.then(|| s.clone());
                        armed(arm, || op(&mut s, n));
                        let ctx = format!("set {name} n={n} {arm:?}");
                        let keys: Vec<u32> = s.iter().map(|e| e.key).collect();
                        assert!(
                            keys.len() == s.len() && keys.windows(2).all(|w| w[0] < w[1]),
                            "{ctx}"
                        );
                        assert!(
                            keep.is_none_or(|k| k.len() == n as usize),
                            "{ctx}: clone changed"
                        );
                    }
                    assert_all_dropped_once(&format!("set {name} n={n} {arm:?}"));
                }
            }
        }
    }
}
