//! Persistent collections on [`Rc`](std::rc::Rc), API-compatible with im-rc 15.1.
//!
//! Every type is an alias of a `perennial` collection with the pointer kind fixed to
//! [`RcK`](perennial::shared_ptr::RcK).
#![no_std]
#![forbid(unsafe_code)]
