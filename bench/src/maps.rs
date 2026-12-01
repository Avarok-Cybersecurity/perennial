//! Map workloads over every contender, through one small trait.

use crate::keys::keys;
use std::hint::black_box;

pub trait Map: Clone {
    fn empty() -> Self;
    fn put(&mut self, k: u64, v: u64);
    fn find(&self, k: &u64) -> Option<u64>;
    fn del(&mut self, k: &u64);
    fn sum(&self) -> u64;
}

macro_rules! map_impl {
    ($ty:ty, $new:expr, put: $put:ident, del: $del:ident, values: $values:ident) => {
        impl Map for $ty {
            fn empty() -> Self {
                $new
            }
            fn put(&mut self, k: u64, v: u64) {
                self.$put(k, v);
            }
            fn find(&self, k: &u64) -> Option<u64> {
                self.get(k).copied()
            }
            fn del(&mut self, k: &u64) {
                self.$del(k);
            }
            fn sum(&self) -> u64 {
                self.$values().fold(0u64, |a, v| a.wrapping_add(*v))
            }
        }
    };
}

map_impl!(perennial::OrdMap<u64, u64>, perennial::OrdMap::new(), put: insert, del: remove, values: values);
map_impl!(perennial_rc::OrdMap<u64, u64>, perennial_rc::OrdMap::new(), put: insert, del: remove, values: values);
map_impl!(imbl::OrdMap<u64, u64>, imbl::OrdMap::new(), put: insert, del: remove, values: values);
map_impl!(im::OrdMap<u64, u64>, im::OrdMap::new(), put: insert, del: remove, values: values);
map_impl!(im_rc::OrdMap<u64, u64>, im_rc::OrdMap::new(), put: insert, del: remove, values: values);
map_impl!(rpds::RedBlackTreeMap<u64, u64>, rpds::RedBlackTreeMap::new(), put: insert_mut, del: remove_mut, values: values);
map_impl!(rpds::RedBlackTreeMapSync<u64, u64>, rpds::RedBlackTreeMap::new_sync(), put: insert_mut, del: remove_mut, values: values);
map_impl!(std::collections::BTreeMap<u64, u64>, std::collections::BTreeMap::new(), put: insert, del: remove, values: values);
map_impl!(perennial::HashMap<u64, u64>, perennial::HashMap::new(), put: insert, del: remove, values: values);
map_impl!(perennial_rc::HashMap<u64, u64>, perennial_rc::HashMap::new(), put: insert, del: remove, values: values);
map_impl!(imbl::HashMap<u64, u64>, imbl::HashMap::new(), put: insert, del: remove, values: values);
map_impl!(im::HashMap<u64, u64>, im::HashMap::new(), put: insert, del: remove, values: values);
map_impl!(im_rc::HashMap<u64, u64>, im_rc::HashMap::new(), put: insert, del: remove, values: values);
map_impl!(rpds::HashTrieMap<u64, u64>, rpds::HashTrieMap::new(), put: insert_mut, del: remove_mut, values: values);
map_impl!(rpds::HashTrieMapSync<u64, u64>, rpds::HashTrieMap::new_sync(), put: insert_mut, del: remove_mut, values: values);
map_impl!(std::collections::HashMap<u64, u64>, std::collections::HashMap::new(), put: insert, del: remove, values: values);

pub const WORKLOADS: [&str; 5] = ["insert", "lookup", "remove", "iterate", "clone-mutate"];

fn build<M: Map>(ks: &[u64]) -> M {
    let mut m = M::empty();
    for &k in ks {
        m.put(k, k);
    }
    m
}

/// A cell: `prepare` runs untimed and returns the timed body, so every sample starts from the
/// same state (a removal never starts from an already-emptied map).
pub type Prepare = Box<dyn Fn() -> Box<dyn FnOnce()>>;

pub fn workload<M: Map + 'static>(name: &str, n: usize) -> Option<Prepare> {
    let ks = std::rc::Rc::new(keys(n));
    let built: M = build(&ks);
    Some(match name {
        "insert" => Box::new(move || {
            let ks = ks.clone();
            Box::new(move || {
                black_box(build::<M>(&ks));
            })
        }),
        "lookup" => Box::new(move || {
            let (ks, m) = (ks.clone(), built.clone());
            Box::new(move || {
                let mut s = 0u64;
                for k in ks.iter() {
                    s = s.wrapping_add(m.find(k).unwrap_or(0));
                }
                black_box(s);
            })
        }),
        "remove" => Box::new(move || {
            let (ks, mut m) = (ks.clone(), built.clone());
            Box::new(move || {
                for k in ks.iter() {
                    m.del(k);
                }
                black_box(m);
            })
        }),
        "iterate" => Box::new(move || {
            let m = built.clone();
            Box::new(move || {
                black_box(m.sum());
            })
        }),
        "clone-mutate" => Box::new(move || {
            let (ks, base) = (ks.clone(), built.clone());
            Box::new(move || {
                let mut versions = Vec::with_capacity(ks.len() / 10 + 1);
                let mut cur = base;
                for chunk in ks.chunks(10) {
                    let mut next = cur.clone();
                    for &k in chunk {
                        next.put(k ^ 1, k);
                    }
                    versions.push(cur);
                    cur = next;
                }
                black_box(versions);
            })
        }),
        _ => return None,
    })
}
