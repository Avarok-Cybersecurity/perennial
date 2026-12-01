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

/// One step of the case below, as the model test generates it (`Insert` index taken modulo len + 1).
#[derive(Clone, Copy)]
enum Step {
    Insert(usize),
    Push,
    Run(i32),
}

const IMRC_INSERT_CASE: [Step; 14] = {
    use Step::*;
    [
        Insert(374_773_331_957),
        Push,
        Push,
        Run(2831),
        Push,
        Run(1388),
        Run(1483),
        Insert(64),
        Push,
        Push,
        Push,
        Insert(163_111_064_970_744_326),
        Insert(8_081_633_587_092_990_996),
        Run(1),
    ]
};

macro_rules! replay {
    ($v:expr, $len:expr) => {
        for step in IMRC_INSERT_CASE {
            match step {
                Step::Insert(i) => $v.insert(i % ($len(&$v) + 1), 0),
                Step::Push => $v.push_back(0),
                Step::Run(n) => $v.append((0..n).collect()),
            }
        }
    };
}

/// Found by `differential_vector::differential_ops`: after these appends and inserts im-rc 15.1.0
/// trips its own internal assertion (`nodes/rrb.rs:119`, `left: 90, right: 4077`) in debug builds.
/// perennial agrees with `Vec`.
#[test]
fn imrc_insert_after_appends_defect() {
    let mut model: Vec<i32> = (0..2500).collect();
    for step in IMRC_INSERT_CASE {
        match step {
            Step::Insert(i) => model.insert(i % (model.len() + 1), 0),
            Step::Push => model.push(0),
            Step::Run(n) => model.extend(0..n),
        }
    }
    let mut p: GenericVector<i32, RcK> = (0..2500).collect();
    replay!(p, |v: &GenericVector<i32, RcK>| v.len());
    assert_eq!(p.iter().copied().collect::<Vec<_>>(), model);
    p.assert_invariants();
    let oracle = std::panic::catch_unwind(|| {
        let mut i: im_rc::Vector<i32> = (0..2500).collect();
        replay!(i, |v: &im_rc::Vector<i32>| v.len());
        i.iter().copied().collect::<Vec<_>>()
    });
    if cfg!(debug_assertions) {
        assert!(
            oracle.is_err(),
            "im-rc fixed? then drop the model-test workaround"
        );
    }
}
