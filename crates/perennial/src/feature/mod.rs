//! Optional integrations, each behind the Cargo feature of the same name.

#[cfg(feature = "proptest")]
#[doc(hidden)]
pub mod proptest;

#[cfg(feature = "arbitrary")]
mod arbitrary;
#[cfg(feature = "pool")]
pub mod pool;
#[cfg(feature = "quickcheck")]
mod quickcheck;
#[cfg(feature = "rayon")]
pub mod rayon;
#[cfg(feature = "serde")]
mod serde;
