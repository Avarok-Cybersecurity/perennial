//! Model tests for the set: random operation sequences on perennial (RcK, ArcK, random and
//! colliding hashers), a `BTreeSet` model, and imbl 7.0.2 / im-rc 15.1.0 as oracles.
//! No documented difference applies to plain `u8` elements (set union priority only
//! concerns equal-but-distinguishable elements, covered in compat_hashset.rs::union).
#[path = "compat_hashmap_support.rs"]
mod support;

use perennial::shared_ptr::SharedPointerKind;
use proptest::prelude::*;
use std::collections::BTreeSet;
use std::hash::BuildHasher;
use support::*;

#[derive(Debug, Clone)]
enum Op {
    Insert(u8),
    Remove(u8),
    Contains(u8),
    Retain(u8),
    Snapshot,
    Union(Vec<u8>),
    Intersection(Vec<u8>),
    SymDiff(Vec<u8>),
    Complement(Vec<u8>),
    Subset(Vec<u8>),
}

fn op() -> impl Strategy<Value = Op> {
    let elems = || prop::collection::vec(any::<u8>(), 0..40);
    prop_oneof![
        8 => any::<u8>().prop_map(Op::Insert),
        4 => any::<u8>().prop_map(Op::Remove),
        2 => any::<u8>().prop_map(Op::Contains),
        1 => (2u8..7).prop_map(Op::Retain),
        1 => Just(Op::Snapshot),
        1 => elems().prop_map(Op::Union),
        1 => elems().prop_map(Op::Intersection),
        1 => elems().prop_map(Op::SymDiff),
        1 => elems().prop_map(Op::Complement),
        1 => elems().prop_map(Op::Subset),
    ]
}

type Seen = (Option<u8>, bool, Vec<u8>);

/// One implementation's run; the macro instantiates it per set type.
macro_rules! run {
    ($name:ident, [$($gen:tt)*], $set:ty, $make:expr, $sorted:expr) => {
        fn $name<$($gen)*>(ops: &[Op]) -> Vec<Seen> {
            let make = $make;
            let mut s: $set = make();
            let mut snaps: Vec<($set, Vec<u8>)> = Vec::new();
            let mut seen = Vec::new();
            let other = |p: &[u8]| -> $set {
                let mut o = make();
                for x in p {
                    o.insert(*x);
                }
                o
            };
            for op in ops {
                let (out, flag) = match op {
                    Op::Insert(x) => (s.insert(*x), false),
                    Op::Remove(x) => (s.remove(x), false),
                    Op::Contains(x) => (None, s.contains(x)),
                    Op::Retain(d) => {
                        s.retain(|x| x % d != 0);
                        (None, false)
                    }
                    Op::Snapshot => {
                        snaps.push((s.clone(), $sorted(&s)));
                        (None, false)
                    }
                    Op::Union(p) => (None, { s = s.clone().union(other(p)); false }),
                    Op::Intersection(p) => (None, { s = s.clone().intersection(other(p)); false }),
                    Op::SymDiff(p) => (None, { s = s.clone().symmetric_difference(other(p)); false }),
                    Op::Complement(p) => (None, { s = s.clone().relative_complement(other(p)); false }),
                    Op::Subset(p) => {
                        let o = other(p);
                        (None, s.is_subset(&o) ^ o.is_proper_subset(&s))
                    }
                };
                assert_eq!(s.iter().count(), s.len());
                seen.push((out, flag, $sorted(&s)));
            }
            for (snap, before) in snaps {
                assert_eq!($sorted(&snap), before);
            }
            seen
        }
    };
}

fn sort_any<'a, I: IntoIterator<Item = &'a u8>>(i: I) -> Vec<u8> {
    let mut v: Vec<u8> = i.into_iter().copied().collect();
    v.sort();
    v
}

run!(
    run_perennial,
    [S: BuildHasher + Clone + Default, P: SharedPointerKind],
    GenericHashSet<u8, S, P>,
    || GenericHashSet::<u8, S, P>::default(),
    |s: &GenericHashSet<u8, S, P>| sort_any(s.iter())
);
run!(
    run_imbl,
    [],
    imbl::HashSet<u8>,
    imbl::HashSet::<u8>::new,
    |s: &imbl::HashSet<u8>| sort_any(s.iter())
);
run!(
    run_im_rc,
    [],
    im_rc::HashSet<u8>,
    im_rc::HashSet::<u8>::new,
    |s: &im_rc::HashSet<u8>| sort_any(s.iter())
);
run!(
    run_model,
    [],
    ModelSet,
    ModelSet::default,
    |s: &ModelSet| sort_any(s.iter())
);

/// A `BTreeSet` model speaking the im method names and return types.
#[derive(Clone, Default)]
struct ModelSet(BTreeSet<u8>);
impl ModelSet {
    fn insert(&mut self, x: u8) -> Option<u8> {
        (!self.0.insert(x)).then_some(x)
    }
    fn remove(&mut self, x: &u8) -> Option<u8> {
        self.0.remove(x).then_some(*x)
    }
    fn contains(&self, x: &u8) -> bool {
        self.0.contains(x)
    }
    fn retain<F: FnMut(&u8) -> bool>(&mut self, f: F) {
        self.0.retain(f)
    }
    fn iter(&self) -> impl Iterator<Item = &u8> {
        self.0.iter()
    }
    fn len(&self) -> usize {
        self.0.len()
    }
    fn is_subset(&self, o: &Self) -> bool {
        self.0.is_subset(&o.0)
    }
    fn is_proper_subset(&self, o: &Self) -> bool {
        self.0.is_subset(&o.0) && self.0.len() < o.0.len()
    }
    fn union(self, o: Self) -> Self {
        ModelSet(&self.0 | &o.0)
    }
    fn intersection(self, o: Self) -> Self {
        ModelSet(&self.0 & &o.0)
    }
    fn symmetric_difference(self, o: Self) -> Self {
        ModelSet(&self.0 ^ &o.0)
    }
    fn relative_complement(self, o: Self) -> Self {
        ModelSet(&self.0 - &o.0)
    }
}

proptest! {
    #[test]
    fn matches_model_and_oracles(ops in prop::collection::vec(op(), 1..120)) {
        let model = run_model(&ops);
        prop_assert_eq!(&run_perennial::<RandomState, RcK>(&ops), &model);
        prop_assert_eq!(&run_perennial::<RandomState, ArcK>(&ops), &model);
        prop_assert_eq!(&run_perennial::<Constant, RcK>(&ops), &model);
        prop_assert_eq!(&run_perennial::<Fixed, ArcK>(&ops), &model);
        prop_assert_eq!(&run_imbl(&ops), &model);
        prop_assert_eq!(&run_im_rc(&ops), &model);
    }
}
