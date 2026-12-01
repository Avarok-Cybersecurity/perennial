//! Structural invariants of the B+tree, checked after random edits.

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use super::node::{Node, BRANCH_MAX, BRANCH_MIN, LEAF_MAX, LEAF_MIN};
use super::GenericOrdMap;
use crate::shared_ptr::{ArcK, RcK, SharedPointerKind};

/// Checks one subtree; returns its entry count and height.
fn check_node<K: Ord, V, P: SharedPointerKind>(
    node: &Node<K, V, P>,
    lo: Option<&K>,
    hi: Option<&K>,
    root: bool,
) -> (usize, usize) {
    match node {
        Node::Leaf(e) => {
            assert!(
                !e.is_empty() && e.len() <= LEAF_MAX,
                "leaf size {}",
                e.len()
            );
            assert!(root || e.len() >= LEAF_MIN, "under-full leaf {}", e.len());
            assert!(e.windows(2).all(|w| w[0].0 < w[1].0), "leaf out of order");
            assert!(
                lo.is_none_or(|lo| *lo <= e[0].0),
                "leaf below its separator"
            );
            assert!(
                hi.is_none_or(|hi| e[e.len() - 1].0 < *hi),
                "leaf above its separator"
            );
            (e.len(), 0)
        }
        Node::Branch(b) => {
            let n = b.children.len();
            assert_eq!(b.keys.len() + 1, n, "separator count");
            assert!(
                n <= BRANCH_MAX && n >= if root { 2 } else { BRANCH_MIN },
                "branch size {n}"
            );
            assert!(
                b.keys.windows(2).all(|w| w[0] < w[1]),
                "separators out of order"
            );
            let mut total = 0;
            let mut height = None;
            for (i, c) in b.children.iter().enumerate() {
                let clo = if i == 0 { lo } else { Some(&b.keys[i - 1]) };
                let chi = if i + 1 == n { hi } else { Some(&b.keys[i]) };
                let (len, h) = check_node(&c.node, clo, chi, false);
                assert_eq!(len, c.len, "recorded child count");
                assert!(height.is_none_or(|x| x == h), "uneven heights");
                height = Some(h);
                total += len;
            }
            (total, height.unwrap_or(0) + 1)
        }
    }
}

fn check<K: Ord, V, P: SharedPointerKind>(m: &GenericOrdMap<K, V, P>) {
    if let Some(root) = m.root_node() {
        let (len, _) = check_node(root, None, None, true);
        assert_eq!(len, m.len());
    }
}

struct Rng(u64);
impl Rng {
    fn next(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % n
    }
}

fn random_edits<P: SharedPointerKind>(seed: u64, span: u64) {
    let mut rng = Rng(seed);
    let mut map: GenericOrdMap<u64, u64, P> = GenericOrdMap::new();
    let mut model = BTreeMap::new();
    let mut versions = Vec::new();
    for step in 0..6000u64 {
        let k = rng.next(span);
        match rng.next(10) {
            0..=4 => assert_eq!(map.insert(k, step), model.insert(k, step)),
            5..=7 => assert_eq!(map.remove(&k), model.remove(&k)),
            8 => assert_eq!(map.pop_first(), model.pop_first()),
            _ => versions.push((map.clone(), model.clone())),
        }
        check(&map);
    }
    assert!(map.iter().map(|(k, v)| (*k, *v)).eq(model.into_iter()));
    for (old, old_model) in versions {
        check(&old);
        assert!(old.iter().map(|(k, v)| (*k, *v)).eq(old_model.into_iter()));
    }
}

#[test]
fn random_edits_keep_the_invariants_rc() {
    for seed in 1..6 {
        random_edits::<RcK>(seed * 7919, 3000);
        random_edits::<RcK>(seed * 104_729, 200);
    }
}

#[test]
fn random_edits_keep_the_invariants_arc() {
    random_edits::<ArcK>(42, 5000);
}

#[test]
fn bulk_build_meets_the_invariants() {
    for n in [0usize, 1, 31, 64, 65, 129, 2048, 2049, 70_000] {
        let m: GenericOrdMap<usize, (), RcK> = (0..n).map(|i| (i, ())).collect();
        check(&m);
        assert_eq!(m.len(), n);
        for (lo, hi) in [(0, n / 3), (n / 3, n), (1, n.saturating_sub(1))] {
            let s = m.slice(lo, hi.max(lo));
            check(&s);
            assert!(s.keys().copied().eq(lo..hi.max(lo)));
        }
    }
}

#[test]
fn draining_from_both_ends_keeps_the_invariants() {
    let mut m: GenericOrdMap<u32, u32, RcK> = (0..5000u32).map(|i| (i, i)).collect();
    let keep = m.clone();
    while m.len() > 1 {
        m.pop_last();
        m.pop_first();
        check(&m);
    }
    check(&keep);
    assert_eq!(keep.len(), 5000);
}
