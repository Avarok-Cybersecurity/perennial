//! `Serialize` and `Deserialize` for the collections (feature `serde`).
//!
//! Vectors and sets are sequences, maps are maps. Deserializing keeps the last of several
//! equal keys or elements. Every visitor expects "a sequence", as im's do, so the error text
//! for a wrong input shape is the same as im's.

use core::fmt;
use core::hash::{BuildHasher, Hash};
use core::marker::PhantomData;

use serde::de::{Deserialize, Deserializer, MapAccess, SeqAccess, Visitor};
use serde::ser::{Serialize, Serializer};

use crate::generic::hashmap::GenericHashMap;
use crate::generic::hashset::GenericHashSet;
use crate::generic::ordmap::GenericOrdMap;
use crate::generic::ordset::GenericOrdSet;
use crate::generic::vector::GenericVector;
use crate::shared_ptr::SharedPointerKind;

/// A zero-sized stand-in for the types a visitor produces.
type Marker<T> = PhantomData<fn() -> T>;

/// A visitor that builds a collection `C` from a sequence of `A`.
struct Collect<C, A>(Marker<(C, A)>);

impl<C, A> Collect<C, A> {
    fn new() -> Self {
        Collect(PhantomData)
    }
}

impl<'de, C, A> Visitor<'de> for Collect<C, A>
where
    C: Default + Extend<A>,
    A: Deserialize<'de>,
{
    type Value = C;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a sequence")
    }

    fn visit_seq<S: SeqAccess<'de>>(self, mut seq: S) -> Result<C, S::Error> {
        let mut out = C::default();
        while let Some(item) = seq.next_element()? {
            out.extend(Some(item));
        }
        Ok(out)
    }
}

/// The map-shaped counterpart of [`Collect`].
struct CollectMap<C, K, V>(Marker<(C, K, V)>);

impl<'de, C, K, V> Visitor<'de> for CollectMap<C, K, V>
where
    C: Default + Extend<(K, V)>,
    K: Deserialize<'de>,
    V: Deserialize<'de>,
{
    type Value = C;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a sequence")
    }

    fn visit_map<M: MapAccess<'de>>(self, mut map: M) -> Result<C, M::Error> {
        let mut out = C::default();
        while let Some(entry) = map.next_entry()? {
            out.extend(Some(entry));
        }
        Ok(out)
    }
}

macro_rules! seq_impls {
    ($t:ty, [$($bound:tt)*], [$($param:tt)*]) => {
        impl<$($param)*> Serialize for $t
        where
            A: Serialize,
            P: SharedPointerKind,
        {
            fn serialize<Ser: Serializer>(&self, ser: Ser) -> Result<Ser::Ok, Ser::Error> {
                ser.collect_seq(self.iter())
            }
        }

        impl<'de, $($param)*> Deserialize<'de> for $t
        where
            A: Deserialize<'de> + $($bound)*,
            P: SharedPointerKind,
        {
            fn deserialize<D: Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
                de.deserialize_seq(Collect::<Self, A>::new())
            }
        }
    };
}

seq_impls!(GenericVector<A, P>, [Clone], [A, P]);
seq_impls!(GenericOrdSet<A, P>, [Ord + Clone], [A, P]);
seq_impls!(GenericHashSet<A, S, P>, [Hash + Eq + Clone], [A, S: BuildHasher + Default, P]);

macro_rules! map_impls {
    ($t:ty, [$($bound:tt)*], [$($param:tt)*]) => {
        impl<$($param)*> Serialize for $t
        where
            K: Serialize,
            V: Serialize,
            P: SharedPointerKind,
        {
            fn serialize<Ser: Serializer>(&self, ser: Ser) -> Result<Ser::Ok, Ser::Error> {
                ser.collect_map(self.iter())
            }
        }

        impl<'de, $($param)*> Deserialize<'de> for $t
        where
            K: Deserialize<'de> + $($bound)*,
            V: Deserialize<'de> + Clone,
            P: SharedPointerKind,
        {
            fn deserialize<D: Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
                de.deserialize_map(CollectMap::<Self, K, V>(PhantomData))
            }
        }
    };
}

map_impls!(GenericOrdMap<K, V, P>, [Ord + Clone], [K, V, P]);
map_impls!(GenericHashMap<K, V, S, P>, [Hash + Eq + Clone], [K, V, S: BuildHasher + Default, P]);
