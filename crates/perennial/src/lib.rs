//! Persistent collections with O(1) clone and structural sharing.
//!
//! `HashMap`, `HashSet`, `OrdMap`, `OrdSet` and `Vector`, API-compatible with im 15.1.
//! The aliases in this crate use [`Arc`](alloc::sync::Arc); the `perennial-rc` crate
//! offers the same API on [`Rc`](alloc::rc::Rc). The `Generic*` types take the pointer
//! kind as their last parameter, as imbl's do.
//!
//! # Variance
//!
//! The collections are invariant in their type parameters (the node pointer is a generic
//! associated type), where im's and imbl's are covariant. A lifetime cannot be shortened by
//! coercion; name the shorter lifetime when the collection is built instead:
//!
//! ```compile_fail
//! fn shorten<'a>(v: perennial::Vector<&'static str>) -> perennial::Vector<&'a str> {
//!     v
//! }
//! ```
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;
#[cfg(feature = "std")]
extern crate std;

mod convert;
mod facade;
#[doc(hidden)]
pub mod feature;
pub mod generic;
mod macros;
pub mod shared_ptr;
mod unfold;
mod user_macros;

#[doc(hidden)]
pub mod __private {
    pub use crate::unfold::unfold;
    #[cfg(feature = "std")]
    pub use std::collections::hash_map::RandomState;
}

__facade!(crate::shared_ptr::DefaultSharedPtr; vector: {
    #[cfg(feature = "rayon")]
    pub use crate::feature::rayon;
});
__user_macros!($ crate, perennial);
