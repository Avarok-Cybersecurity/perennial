//! The shared-pointer kinds a collection can be built on.
//!
//! Every collection is generic over a [`SharedPointerKind`]: [`RcK`] uses
//! [`alloc::rc::Rc`] (cheaper counts, not `Send`), [`ArcK`] uses [`alloc::sync::Arc`]
//! (atomic counts, `Send`/`Sync` when the elements are). The trait is sealed.

use alloc::rc::Rc;
use alloc::sync::Arc;
use core::ops::Deref;

mod sealed {
    pub trait Sealed {}
}

/// A family of reference-counted pointers, used for every node of a collection.
pub trait SharedPointerKind: sealed::Sealed + Sized + 'static {
    /// The pointer type for a value of type `T`.
    type Pointer<T>: Deref<Target = T> + Clone;

    /// Moves `value` into a new allocation.
    fn new<T>(value: T) -> Self::Pointer<T>;

    /// Returns a mutable reference, cloning the value first when it is shared.
    fn make_mut<T: Clone>(this: &mut Self::Pointer<T>) -> &mut T;

    /// Returns a mutable reference when the value is not shared.
    fn get_mut<T>(this: &mut Self::Pointer<T>) -> Option<&mut T>;

    /// Takes the value out when the pointer is the only owner.
    fn try_unwrap<T>(this: Self::Pointer<T>) -> Result<T, Self::Pointer<T>>;

    /// True when both pointers address the same allocation.
    fn ptr_eq<T>(a: &Self::Pointer<T>, b: &Self::Pointer<T>) -> bool;
}

/// Non-atomic reference counting ([`Rc`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct RcK;

/// Atomic reference counting ([`Arc`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct ArcK;

impl sealed::Sealed for RcK {}
impl sealed::Sealed for ArcK {}

macro_rules! pointer_kind {
    ($kind:ty, $ptr:ident) => {
        impl SharedPointerKind for $kind {
            type Pointer<T> = $ptr<T>;
            #[inline]
            fn new<T>(value: T) -> $ptr<T> {
                $ptr::new(value)
            }
            #[inline]
            fn make_mut<T: Clone>(this: &mut $ptr<T>) -> &mut T {
                $ptr::make_mut(this)
            }
            #[inline]
            fn get_mut<T>(this: &mut $ptr<T>) -> Option<&mut T> {
                $ptr::get_mut(this)
            }
            #[inline]
            fn try_unwrap<T>(this: $ptr<T>) -> Result<T, $ptr<T>> {
                $ptr::try_unwrap(this)
            }
            #[inline]
            fn ptr_eq<T>(a: &$ptr<T>, b: &$ptr<T>) -> bool {
                $ptr::ptr_eq(a, b)
            }
        }
    };
}

pointer_kind!(RcK, Rc);
pointer_kind!(ArcK, Arc);

/// The pointer kind of this crate's non-generic aliases.
pub type DefaultSharedPtr = ArcK;

#[cfg(test)]
mod tests {
    use super::*;

    fn unshares<P: SharedPointerKind>() {
        let mut a = P::new(1u32);
        let b = a.clone();
        assert!(P::ptr_eq(&a, &b));
        assert!(P::get_mut(&mut a).is_none());
        *P::make_mut(&mut a) = 2;
        assert!(!P::ptr_eq(&a, &b));
        assert_eq!((*a, *b), (2, 1));
        assert!(P::get_mut(&mut a).is_some());
        assert_eq!(P::try_unwrap(a).ok(), Some(2));
    }

    #[test]
    fn rc_kind_copies_on_write() {
        unshares::<RcK>();
    }

    #[test]
    fn arc_kind_copies_on_write() {
        unshares::<ArcK>();
    }
}
