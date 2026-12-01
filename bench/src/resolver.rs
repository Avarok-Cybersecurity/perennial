//! A trace shaped like a dependency resolver with backtracking: a priority set of pending
//! frames (insert / remove-min), a map of activations (insert-if-absent, lookup), and a clone
//! of the whole context at every decision point, restored on backtrack.

use crate::keys::keys;
use crate::maps::Prepare;
use std::hint::black_box;
use std::rc::Rc;

pub trait Ctx: Clone + 'static {
    fn empty() -> Self;
    fn push(&mut self, frame: (u64, u32));
    fn pop_min(&mut self) -> Option<(u64, u32)>;
    /// Inserts when absent; true when it inserted.
    fn activate(&mut self, k: u64, v: u64) -> bool;
    fn active(&self, k: u64) -> Option<u64>;
}

macro_rules! ctx_impl {
    ($name:ident, $set:ty, $map:ty, $pop:ident) => {
        #[derive(Clone)]
        pub struct $name($set, $map);
        impl Ctx for $name {
            fn empty() -> Self {
                $name(<$set>::new(), <$map>::new())
            }
            fn push(&mut self, frame: (u64, u32)) {
                self.0.insert(frame);
            }
            fn pop_min(&mut self) -> Option<(u64, u32)> {
                self.0.$pop()
            }
            fn activate(&mut self, k: u64, v: u64) -> bool {
                if self.1.contains_key(&k) {
                    return false;
                }
                self.1.insert(k, v);
                true
            }
            fn active(&self, k: u64) -> Option<u64> {
                self.1.get(&k).copied()
            }
        }
    };
}

ctx_impl!(Perennial, perennial::OrdSet<(u64, u32)>, perennial::HashMap<u64, u64>, remove_min);
ctx_impl!(PerennialRc, perennial_rc::OrdSet<(u64, u32)>, perennial_rc::HashMap<u64, u64>, remove_min);
ctx_impl!(Imbl, imbl::OrdSet<(u64, u32)>, imbl::HashMap<u64, u64>, remove_min);
ctx_impl!(Im, im::OrdSet<(u64, u32)>, im::HashMap<u64, u64>, remove_min);
ctx_impl!(ImRc, im_rc::OrdSet<(u64, u32)>, im_rc::HashMap<u64, u64>, remove_min);
ctx_impl!(Std, std::collections::BTreeSet<(u64, u32)>, std::collections::HashMap<u64, u64>, pop_first);

pub const WORKLOADS: [&str; 1] = ["backtrack"];

/// Decisions between snapshots, and snapshots between backtracks.
const SNAPSHOT_EVERY: usize = 4;
const BACKTRACK_EVERY: usize = 16;
/// Snapshots kept at once (oldest dropped first), as a resolver bounds its backtrack depth.
const MAX_SAVED: usize = 64;

pub fn workload<C: Ctx>(name: &str, n: usize) -> Option<Prepare> {
    if name != "backtrack" {
        return None;
    }
    let ks = Rc::new(keys(n + n / 10));
    Some(Box::new(move || {
        let ks = ks.clone();
        Box::new(move || {
            let mut ctx = C::empty();
            for (t, &k) in ks[..ks.len() / 11].iter().enumerate() {
                ctx.push((k, t as u32));
            }
            let mut saved: std::collections::VecDeque<C> = std::collections::VecDeque::new();
            let mut hits = 0u64;
            for (step, &k) in ks.iter().enumerate().take(ks.len() * 10 / 11) {
                if step % SNAPSHOT_EVERY == 0 {
                    if saved.len() == MAX_SAVED {
                        saved.pop_front();
                    }
                    saved.push_back(ctx.clone());
                }
                if step % BACKTRACK_EVERY == BACKTRACK_EVERY - 1 {
                    if let Some(old) = saved.pop_back() {
                        ctx = old;
                    }
                }
                let (frame, t) = ctx.pop_min().unwrap_or((k, 0));
                if ctx.activate(frame % 4096, k) {
                    ctx.push((k, t + 1));
                }
                ctx.push((k.rotate_left(7), step as u32));
                hits = hits.wrapping_add(ctx.active(k % 4096).unwrap_or(0));
            }
            black_box((ctx, saved, hits));
        })
    }))
}
