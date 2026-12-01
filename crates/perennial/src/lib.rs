//! Persistent collections with O(1) clone and structural sharing.
//!
//! `HashMap`, `HashSet`, `OrdMap`, `OrdSet` and `Vector`, API-compatible with im 15.1.
//! The aliases in this crate use [`Arc`](alloc::sync::Arc); the `perennial-rc` crate
//! offers the same API on [`Rc`](alloc::rc::Rc).
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;
#[cfg(feature = "std")]
extern crate std;

pub mod generic;
pub mod shared_ptr;
