//! Persistent collections on [`Rc`](alloc::rc::Rc), API-compatible with im-rc 15.1.
//!
//! Every type is an alias of a `perennial` collection with the pointer kind fixed to
//! [`RcK`](shared_ptr::RcK), so the collections are neither `Send` nor `Sync`.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

#[doc(hidden)]
pub use perennial::{__get_in, __map, __private, __set, __update_in, __vector};

/// The shared-pointer kinds a collection can be built on; this crate's aliases use
/// [`RcK`](crate::shared_ptr::RcK).
pub mod shared_ptr {
    pub use perennial::shared_ptr::{ArcK, RcK, SharedPointerKind};

    /// The pointer kind of this crate's non-generic aliases.
    pub type DefaultSharedPtr = RcK;
}

perennial::__facade!(crate::shared_ptr::DefaultSharedPtr; vector: {});
perennial::__user_macros!($ crate, perennial_rc);
