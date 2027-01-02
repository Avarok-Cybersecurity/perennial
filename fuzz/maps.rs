//! The calls `HashMap` and `OrdMap` share, as data, and what each does to the model, a `BTreeMap`.
//! Four maps are kept with a model each, so a change to a map must not show in its copies.

use arbitrary::Arbitrary;
use std::collections::BTreeMap;
use std::hash::{BuildHasher, Hasher};

pub type Model = BTreeMap<u16, u8>;

#[derive(Arbitrary, Debug)]
pub enum Op {
    Insert(u16, u8),
    Remove(u16),
    Fill {
        from: u16,
        step: u8,
        count: u16,
        value: u8,
    },
    RemoveMany {
        from: u16,
        step: u8,
        count: u16,
    },
    Copy(u8),
    Entry(u16, u8),
    Set(u16, u8),
    Update(u16, u8),
    Alter(u16, Option<u8>),
    Without(u16),
    Extract(u16),
    Union(u8),
    Symmetric(u8),
    SymmetricWith(u8),
    Complement(u8),
    Intersection(u8),
    Clear,
    Range(u16, u16),
    Split(u16),
    Take(u16),
    Skip(u16),
    Ends,
    Retain(u8),
}

/// `count` keys, `step` apart, around the end if need be.
pub fn keys(from: u16, step: u8, count: u16) -> impl Iterator<Item = u16> {
    (0..count % 3000).map(move |i| from.wrapping_add(i.wrapping_mul(u16::from(step) + 1)))
}

/// Combines two values; order matters, and some pairs go.
pub fn both(a: u8, b: u8) -> Option<u8> {
    (a % 4 != b % 3).then(|| a.wrapping_mul(3).wrapping_add(b))
}

/// What `symmetric_difference_with(both)` leaves.
pub fn symmetric_with(a: &Model, b: &Model) -> Model {
    let only_b = b
        .iter()
        .filter(|(k, _)| !a.contains_key(k))
        .map(|(&k, &v)| (k, v));
    a.iter()
        .filter_map(|(&k, &v)| match b.get(&k) {
            Some(&w) => both(v, w).map(|v| (k, v)),
            None => Some((k, v)),
        })
        .chain(only_b)
        .collect()
}

/// A hasher that gives many keys the same hash when `bits` is small.
#[derive(Clone, Default)]
pub struct Crowded {
    bits: u8,
    hash: u64,
}

impl Crowded {
    pub fn new(bits: u8) -> Self {
        Crowded {
            bits: bits % 33,
            hash: 0,
        }
    }
}

impl BuildHasher for Crowded {
    type Hasher = Self;
    fn build_hasher(&self) -> Self {
        Crowded {
            bits: self.bits,
            hash: 0,
        }
    }
}

impl Hasher for Crowded {
    fn write(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            self.hash = (self.hash << 8 | u64::from(byte)).wrapping_mul(0x9e37_79b9_7f4a_7c15);
        }
    }
    fn finish(&self) -> u64 {
        (self.hash >> 24) & ((1 << self.bits) - 1)
    }
}

/// Does `op` to the map and the model `at`, in place or by keeping the copy the call returns.
#[macro_export]
macro_rules! step {
    ($maps:expr, $models:expr, $at:expr, $op:expr) => {{
        let at = $at;
        let (map, model) = (&mut $maps[at], &mut $models[at]);
        match $op {
            Op::Insert(k, v) => assert_eq!(map.insert(k, v), model.insert(k, v)),
            Op::Remove(k) => assert_eq!(map.remove_with_key(&k), model.remove_entry(&k)),
            Op::Fill {
                from,
                step,
                count,
                value,
            } => {
                map.extend(maps::keys(from, step, count).map(|k| (k, value)));
                model.extend(maps::keys(from, step, count).map(|k| (k, value)));
            }
            Op::RemoveMany { from, step, count } => {
                for k in maps::keys(from, step, count) {
                    assert_eq!(map.remove(&k), model.remove(&k));
                }
            }
            Op::Copy(to) => {
                let (copy, its_model) = (map.clone(), model.clone());
                assert!(
                    copy == *map && copy.ptr_eq(map),
                    "a copy is equal and shared"
                );
                $maps[usize::from(to) % 4] = copy;
                $models[usize::from(to) % 4] = its_model;
            }
            Op::Entry(k, v) => {
                let ours = *map.entry(k).and_modify(|old| *old ^= v).or_insert(v);
                assert_eq!(
                    ours,
                    *model.entry(k).and_modify(|old| *old ^= v).or_insert(v)
                );
            }
            Op::Set(k, v) => {
                let ours = map.get_mut(&k).map(|old| std::mem::replace(old, v));
                assert_eq!(ours, model.get_mut(&k).map(|old| std::mem::replace(old, v)));
            }
            Op::Update(k, v) => {
                *map = map.update(k, v);
                model.insert(k, v);
            }
            Op::Alter(k, to) => {
                let old = model.get(&k).copied();
                *map = map.alter(
                    |found| {
                        assert_eq!(found, old);
                        to
                    },
                    k,
                );
                match to {
                    Some(v) => model.insert(k, v),
                    None => model.remove(&k),
                };
            }
            Op::Without(k) => {
                *map = map.without(&k);
                model.remove(&k);
            }
            Op::Extract(k) => match map.extract(&k) {
                Some((v, rest)) => {
                    assert_eq!(model.remove(&k), Some(v));
                    *map = rest;
                }
                None => assert!(!model.contains_key(&k)),
            },
            Op::Clear => {
                map.clear();
                model.clear();
            }
            Op::Union(with) => {
                let with = usize::from(with) % 4;
                $maps[at] = $maps[at].clone().union($maps[with].clone());
                let other = $models[with].clone();
                other
                    .into_iter()
                    .for_each(|(k, v)| _ = $models[at].entry(k).or_insert(v));
            }
            Op::Symmetric(with) => {
                let with = usize::from(with) % 4;
                $maps[at] = $maps[at].clone().symmetric_difference($maps[with].clone());
                let (mut a, mut b) = ($models[at].clone(), $models[with].clone());
                a.retain(|k, _| !$models[with].contains_key(k));
                b.retain(|k, _| !$models[at].contains_key(k));
                a.append(&mut b);
                $models[at] = a;
            }
            Op::SymmetricWith(with) => {
                let with = usize::from(with) % 4;
                let (a, b) = ($maps[at].clone(), $maps[with].clone());
                $maps[at] = a.symmetric_difference_with(b, maps::both);
                $models[at] = maps::symmetric_with(&$models[at], &$models[with]);
            }
            Op::Complement(with) => {
                let with = usize::from(with) % 4;
                $maps[at] = $maps[at].clone().relative_complement($maps[with].clone());
                let other = $models[with].clone();
                $models[at].retain(|k, _| !other.contains_key(k));
            }
            Op::Intersection(with) => {
                let with = usize::from(with) % 4;
                let (a, b) = ($maps[at].clone(), $maps[with].clone());
                $maps[at] = a.intersection_with(b, |a, b| a.wrapping_sub(b));
                let other = $models[with].clone();
                $models[at].retain(|k, v| other.get(k).map(|w| *v = v.wrapping_sub(*w)).is_some());
            }
            _ => {}
        }
    }};
}
