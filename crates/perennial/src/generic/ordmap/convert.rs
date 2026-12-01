//! `From` conversions. By-value sources convert with `From`; by-reference
//! sources copy through `ToOwned` first.

use alloc::borrow::ToOwned;
use alloc::collections::BTreeMap;
use alloc::vec::Vec;
use core::borrow::Borrow;

use super::GenericOrdMap;
use crate::shared_ptr::SharedPointerKind;

impl<K, V, P> GenericOrdMap<K, V, P>
where
    K: Ord + Clone,
    V: Clone,
    P: SharedPointerKind,
{
    /// Builds a map from borrowed pairs, owning each through `ToOwned`.
    fn from_borrowed<'a, RK, RV, OK, OV, I>(pairs: I) -> Self
    where
        I: Iterator<Item = (&'a RK, &'a RV)>,
        RK: ToOwned<Owned = OK> + ?Sized + 'a,
        RV: ToOwned<Owned = OV> + ?Sized + 'a,
        K: From<OK>,
        V: From<OV>,
    {
        pairs
            .map(|(k, v)| (K::from(k.to_owned()), V::from(v.to_owned())))
            .collect()
    }
}

macro_rules! from_by_value {
    ($($src:ty),*) => {$(
        impl<K, V, RK, RV, P> From<$src> for GenericOrdMap<K, V, P>
        where
            K: Ord + Clone + From<RK>,
            V: Clone + From<RV>,
            P: SharedPointerKind,
        {
            fn from(src: $src) -> Self {
                src.into_iter().collect()
            }
        }
    )*};
}

from_by_value!(Vec<(RK, RV)>, BTreeMap<RK, RV>);

macro_rules! from_by_ref {
    ($($src:ty),*) => {$(
        impl<'a, K, V, RK, RV, OK, OV, P> From<$src> for GenericOrdMap<K, V, P>
        where
            K: Ord + Clone + From<OK>,
            V: Clone + From<OV>,
            RK: ToOwned<Owned = OK>,
            RV: ToOwned<Owned = OV>,
            P: SharedPointerKind,
        {
            fn from(src: $src) -> Self {
                Self::from_borrowed(src.iter().map(|(k, v)| (k, v)))
            }
        }
    )*};
}

from_by_ref!(&'a Vec<(RK, RV)>, &'a [(RK, RV)], &'a BTreeMap<RK, RV>);

#[cfg(feature = "std")]
impl<K, V, RK, RV, S, P> From<std::collections::HashMap<RK, RV, S>> for GenericOrdMap<K, V, P>
where
    K: Ord + Clone + From<RK>,
    V: Clone + From<RV>,
    P: SharedPointerKind,
{
    fn from(src: std::collections::HashMap<RK, RV, S>) -> Self {
        src.into_iter().collect()
    }
}

#[cfg(feature = "std")]
impl<'a, K, V, RK, RV, OK, OV, S, P> From<&'a std::collections::HashMap<RK, RV, S>>
    for GenericOrdMap<K, V, P>
where
    K: Ord + Clone + From<OK>,
    V: Clone + From<OV>,
    RK: ToOwned<Owned = OK>,
    RV: ToOwned<Owned = OV>,
    P: SharedPointerKind,
{
    fn from(src: &'a std::collections::HashMap<RK, RV, S>) -> Self {
        Self::from_borrowed(src.iter())
    }
}

impl<'a, K, V, OK, OV, P> From<&'a GenericOrdMap<&'a K, &'a V, P>> for GenericOrdMap<OK, OV, P>
where
    K: Ord + ToOwned<Owned = OK> + ?Sized,
    V: ToOwned<Owned = OV> + ?Sized,
    OK: Ord + Clone + Borrow<K>,
    OV: Clone + Borrow<V>,
    P: SharedPointerKind,
{
    /// An owning copy of a map of references.
    fn from(src: &'a GenericOrdMap<&'a K, &'a V, P>) -> Self {
        Self::from_borrowed(src.iter().map(|(k, v)| (*k, *v)))
    }
}
