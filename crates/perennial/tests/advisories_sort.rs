//! Miri flagged `Vector::sort` of 140 reversed `i64` in im-rc 15.1 and imbl 7.0.2
//! (docs/spec/advisories.md). perennial's sort must be clean at that size and around the
//! leaf boundaries.

use perennial::Vector;

#[test]
fn sort_of_140_reversed_i64() {
    let mut v: Vector<i64> = (0..140).rev().collect();
    let shared = v.clone();
    v.sort();
    assert!(v.iter().copied().eq(0..140));
    assert!(
        shared.iter().copied().eq((0..140).rev()),
        "the clone is unchanged"
    );
}

#[test]
fn sort_and_sort_by_around_leaf_boundaries() {
    let sizes: &[i64] = if cfg!(miri) {
        &[0, 1, 2, 63, 64, 65, 129]
    } else {
        &[0, 1, 2, 63, 64, 65, 128, 129, 140, 1000]
    };
    for &n in sizes {
        let scrambled = |i: i64| (i * 7919) % n.max(1);
        let mut up: Vector<i64> = (0..n).collect();
        let mut down: Vector<i64> = (0..n).rev().collect();
        let mut mixed: Vector<i64> = (0..n).map(scrambled).collect();
        up.sort();
        down.sort_by(|a, b| b.cmp(a));
        mixed.sort();
        assert!(up.iter().copied().eq(0..n));
        assert!(down.iter().copied().eq((0..n).rev()));
        let mut model: Vec<i64> = (0..n).map(scrambled).collect();
        model.sort();
        assert!(mixed.iter().eq(model.iter()), "n = {n}");
    }
}
