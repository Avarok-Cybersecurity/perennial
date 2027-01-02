//! `HashSet` and `OrdSet`, side by side: any sequence of calls on three sets of each leaves what a
//! `BTreeSet` holds after the same calls.
#![no_main]
use arbitrary::Arbitrary;
use libfuzzer_sys::fuzz_target;
use perennial::{HashSet, OrdSet};
use std::collections::BTreeSet;

#[derive(Arbitrary, Debug)]
enum Op {
    Insert(u16),
    Remove(u16),
    Update(u16),
    Without(u16),
    Fill(u16, u8, u16),
    RemoveMany(u16, u8, u16),
    Copy(u8),
    Union(u8),
    Symmetric(u8),
    Complement(u8),
    Intersection(u8),
    Near(u16, u16),
    Split(u16),
    Take(u16),
    Skip(u16),
    Ends,
    Clear,
}

#[derive(Clone, Default)]
struct Sets {
    hash: HashSet<u16>,
    ord: OrdSet<u16>,
    model: BTreeSet<u16>,
}

fn items(from: u16, step: u8, count: u16) -> impl Iterator<Item = u16> {
    (0..count % 3000).map(move |i| from.wrapping_add(i.wrapping_mul(u16::from(step) + 1)))
}

impl Sets {
    fn compare(&self) {
        assert_eq!(
            (self.hash.len(), self.ord.len()),
            (self.model.len(), self.model.len())
        );
        assert!(
            self.ord.iter().eq(&self.model) && self.ord.iter().rev().eq(self.model.iter().rev())
        );
        let listed: BTreeSet<u16> = self.hash.iter().copied().collect();
        assert!(listed == self.model, "the same elements");
        assert_eq!(self.ord.get_min(), self.model.first());
        assert_eq!(self.ord.get_max(), self.model.last());
    }

    /// Puts the same new contents in all three.
    fn become_ordered(&mut self, ord: OrdSet<u16>, model: BTreeSet<u16>) {
        self.hash = ord.iter().copied().collect();
        (self.ord, self.model) = (ord, model);
    }

    fn with(&mut self, other: Sets, op: &Op) {
        let Sets { hash, ord, model } = std::mem::take(self);
        let theirs = &other.model;
        (self.hash, self.ord, self.model) = match op {
            Op::Union(_) => (
                hash.union(other.hash),
                ord.union(other.ord),
                &model | theirs,
            ),
            Op::Symmetric(_) => (
                hash.symmetric_difference(other.hash),
                ord.symmetric_difference(other.ord),
                &model ^ theirs,
            ),
            Op::Complement(_) => (
                hash.relative_complement(other.hash),
                ord.relative_complement(other.ord),
                &model - theirs,
            ),
            _ => (
                hash.intersection(other.hash),
                ord.intersection(other.ord),
                &model & theirs,
            ),
        };
    }

    fn step(&mut self, op: Op) {
        let Sets { hash, ord, model } = self;
        match op {
            Op::Insert(a) => {
                let old = model.replace(a);
                assert_eq!((hash.insert(a), ord.insert(a)), (old, old));
            }
            Op::Remove(a) => {
                let old = model.take(&a);
                assert_eq!((hash.remove(&a), ord.remove(&a)), (old, old));
            }
            Op::Update(a) => {
                (*hash, *ord) = (hash.update(a), ord.update(a));
                model.insert(a);
            }
            Op::Without(a) => {
                (*hash, *ord) = (hash.without(&a), ord.without(&a));
                model.remove(&a);
            }
            Op::Fill(from, step, count) => {
                hash.extend(items(from, step, count));
                ord.extend(items(from, step, count));
                model.extend(items(from, step, count));
            }
            Op::RemoveMany(from, step, count) => items(from, step, count).for_each(|a| {
                let old = model.take(&a);
                assert_eq!((hash.remove(&a), ord.remove(&a)), (old, old));
            }),
            Op::Near(a, b) => {
                assert_eq!(
                    (hash.contains(&a), ord.get(&a)),
                    (model.contains(&a), model.get(&a))
                );
                assert_eq!(ord.get_prev(&a), model.range(..=a).next_back());
                assert_eq!(ord.get_next(&a), model.range(a..).next());
                let (a, b) = (a.min(b), a.max(b));
                assert!(ord.range(a..b).eq(model.range(a..b)), "{a}..{b}");
            }
            Op::Split(a) => {
                let (below, there, above) = ord.clone().split_member(&a);
                assert_eq!(there, model.remove(&a));
                let upper = model.split_off(&a);
                assert!(below.iter().eq(model.iter()), "below {a}");
                self.become_ordered(above, upper);
            }
            Op::Take(n) => {
                let (ord, n) = (ord.take(usize::from(n)), usize::from(n));
                let model = model.iter().copied().take(n).collect();
                self.become_ordered(ord, model);
            }
            Op::Skip(n) => {
                let (ord, n) = (ord.skip(usize::from(n)), usize::from(n));
                let model = model.iter().copied().skip(n).collect();
                self.become_ordered(ord, model);
            }
            Op::Ends => {
                let ends = (ord.remove_min(), ord.remove_max());
                assert_eq!(ends, (model.pop_first(), model.pop_last()));
                [ends.0, ends.1]
                    .into_iter()
                    .flatten()
                    .for_each(|a| _ = hash.remove(&a));
            }
            Op::Clear => {
                hash.clear();
                ord.clear();
                model.clear();
            }
            _ => unreachable!("needs a second set"),
        }
    }
}

fuzz_target!(|ops: Vec<(u8, Op)>| {
    let mut sets: [Sets; 3] = Default::default();
    for (at, op) in ops.into_iter().take(48) {
        let at = usize::from(at) % 3;
        match op {
            Op::Copy(to) => sets[usize::from(to) % 3] = sets[at].clone(),
            Op::Union(with)
            | Op::Symmetric(with)
            | Op::Complement(with)
            | Op::Intersection(with) => {
                let other = sets[usize::from(with) % 3].clone();
                sets[at].with(other, &op);
            }
            op => sets[at].step(op),
        }
        sets[at].compare();
    }
    for (a, b) in [(0, 1), (1, 2), (2, 0)] {
        let (a, b) = (&sets[a], &sets[b]);
        a.compare();
        assert_eq!(a.hash == b.hash, a.model == b.model);
        assert_eq!(a.ord.cmp(&b.ord), a.model.cmp(&b.model));
        assert_eq!(a.hash.is_subset(&b.hash), a.model.is_subset(&b.model));
        assert_eq!(a.ord.is_subset(&b.ord), a.model.is_subset(&b.model));
    }
});
