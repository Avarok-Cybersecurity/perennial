//! Vector workloads over every contender, through one small trait.

use crate::keys::{keys, permutation};
use crate::maps::Prepare;
use std::hint::black_box;
use std::rc::Rc;

pub trait Seq: Clone + 'static {
    fn empty() -> Self;
    fn push(&mut self, v: u64);
    fn at(&self, i: usize) -> u64;
    fn size(&self) -> usize;
    fn sum(&self) -> u64;
    /// `None` when the contender has no concatenation of its own.
    fn concat(&mut self, other: Self) -> Option<()>;
    /// `None` when the contender has no split of its own.
    fn split(&mut self, at: usize) -> Option<Self>;
}

macro_rules! seq_impl {
    ($ty:ty, $new:expr, push: $push:ident, at: |$s:ident, $i:ident| $at:expr,
     concat: |$a:ident, $b:ident| $cat:expr, split: |$x:ident, $p:ident| $split:expr) => {
        impl Seq for $ty {
            fn empty() -> Self {
                $new
            }
            fn push(&mut self, v: u64) {
                self.$push(v);
            }
            fn at(&self, $i: usize) -> u64 {
                let $s = self;
                $at
            }
            fn size(&self) -> usize {
                self.len()
            }
            fn sum(&self) -> u64 {
                self.iter().fold(0u64, |a, v| a.wrapping_add(*v))
            }
            fn concat(&mut self, $b: Self) -> Option<()> {
                let $a = self;
                $cat
            }
            fn split(&mut self, $p: usize) -> Option<Self> {
                let $x = self;
                $split
            }
        }
    };
}

macro_rules! rrb {
    ($ty:ty) => {
        seq_impl!($ty, <$ty>::new(), push: push_back, at: |s, i| s[i],
            concat: |a, b| { a.append(b); Some(()) }, split: |x, p| Some(x.split_off(p)));
    };
}

rrb!(perennial::Vector<u64>);
rrb!(perennial_rc::Vector<u64>);
rrb!(imbl::Vector<u64>);
rrb!(im::Vector<u64>);
rrb!(im_rc::Vector<u64>);
seq_impl!(Vec<u64>, Vec::new(), push: push, at: |s, i| s[i],
    concat: |a, b| { let mut b = b; a.append(&mut b); Some(()) }, split: |x, p| Some(x.split_off(p)));
seq_impl!(rpds::Vector<u64>, rpds::Vector::new(), push: push_back_mut, at: |s, i| s[i],
    concat: |a, b| { let _ = (a, b); None }, split: |x, p| { let _ = (x, p); None });
seq_impl!(rpds::VectorSync<u64>, rpds::Vector::new_sync(), push: push_back_mut, at: |s, i| s[i],
    concat: |a, b| { let _ = (a, b); None }, split: |x, p| { let _ = (x, p); None });

pub const WORKLOADS: [&str; 6] = ["push-back", "index-seq", "index-random", "iterate", "concat", "split-join"];

/// Pieces appended by `concat`, and split/join rounds in `split-join`.
pub const ROUNDS: usize = 1000;

fn build<V: Seq>(ks: &[u64]) -> V {
    let mut v = V::empty();
    for &k in ks {
        v.push(k);
    }
    v
}

/// Operations a cell counts: elements for whole-vector workloads, rounds for the others.
pub fn ops(name: &str, n: usize) -> usize {
    match name {
        "concat" | "split-join" => ROUNDS,
        _ => n,
    }
}

pub fn workload<V: Seq>(name: &str, n: usize) -> Option<Prepare> {
    let ks = Rc::new(keys(n));
    let built: V = build(&ks);
    if name == "concat" && built.clone().concat(V::empty()).is_none() {
        return None;
    }
    if name == "split-join" && built.clone().split(0).is_none() {
        return None;
    }
    let order = Rc::new(permutation(n));
    Some(match name {
        "push-back" => Box::new(move || {
            let ks = ks.clone();
            Box::new(move || {
                black_box(build::<V>(&ks));
            })
        }),
        "index-seq" | "index-random" => {
            let random = name == "index-random";
            Box::new(move || {
                let (v, order) = (built.clone(), order.clone());
                Box::new(move || {
                    let mut s = 0u64;
                    for i in 0..v.size() {
                        let j = if random { order[i] } else { i };
                        s = s.wrapping_add(v.at(j));
                    }
                    black_box(s);
                })
            })
        }
        "iterate" => Box::new(move || {
            let v = built.clone();
            Box::new(move || {
                black_box(v.sum());
            })
        }),
        "concat" => Box::new(move || {
            let pieces: Vec<V> = ks.chunks(ks.len().div_ceil(ROUNDS).max(1)).map(build).collect();
            Box::new(move || {
                let mut acc = V::empty();
                for p in pieces {
                    let _ = acc.concat(p);
                }
                black_box(acc);
            })
        }),
        "split-join" => Box::new(move || {
            let (mut v, order) = (built.clone(), order.clone());
            Box::new(move || {
                for r in 0..ROUNDS {
                    let at = order[r % order.len()] % (v.size() + 1);
                    if let Some(tail) = v.split(at) {
                        let _ = v.concat(tail);
                    }
                }
                black_box(v);
            })
        }),
        _ => return None,
    })
}
