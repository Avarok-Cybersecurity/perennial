//! Defects of the oracles found by the model test; each pins the case perennial gets right.

mod compat_vector_common;
use compat_vector_common::*;

/// Found by `differential_vector::differential_ops`: imbl 7.0.2 scrambles the result of `retain` after an
/// `append` (it returned `[2, 4, 6, 8, 10, 1, 3, …]` here). perennial and im-rc agree with `Vec`.
#[test]
fn imbl_retain_defect() {
    let run = |mut v: Vec<i32>| {
        v.remove(0);
        v.extend(0..53);
        v.retain(|x| x % 2 != 0);
        v
    };
    let want = run((0..13).collect());
    let mut p: GenericVector<i32, RcK> = (0..13).collect();
    p.pop_front();
    p.append((0..53).collect());
    p.retain(|x| x % 2 != 0);
    assert_eq!(p.iter().copied().collect::<Vec<_>>(), want);
    let mut i: imbl::Vector<i32> = (0..13).collect();
    i.pop_front();
    i.append((0..53).collect());
    i.retain(|x| x % 2 != 0);
    assert_ne!(
        i.iter().copied().collect::<Vec<_>>(),
        want,
        "imbl fixed? then re-enable it"
    );
}
