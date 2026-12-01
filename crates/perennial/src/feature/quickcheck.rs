//! `quickcheck::Arbitrary` for the collections (feature `quickcheck`): generation and
//! shrinking go through a `Vec` of elements (or `(key, value)` pairs).

use alloc::boxed::Box;
use alloc::vec::Vec;
use core::hash::{BuildHasher, Hash};

use quickcheck::{Arbitrary, Gen};

use crate::generic::hashmap::GenericHashMap;
use crate::generic::hashset::GenericHashSet;
use crate::generic::ordmap::GenericOrdMap;
use crate::generic::ordset::GenericOrdSet;
use crate::generic::vector::GenericVector;
use crate::shared_ptr::SharedPointerKind;

macro_rules! quickcheck_impl {
    ($t:ty, $item:ty, $to_item:expr, [$($param:tt)*], [$($bound:tt)*]) => {
        impl<$($param)*> Arbitrary for $t
        where
            $($bound)*
        {
            fn arbitrary(g: &mut Gen) -> Self {
                Vec::<$item>::arbitrary(g).into_iter().collect()
            }

            fn shrink(&self) -> Box<dyn Iterator<Item = Self>> {
                let items: Vec<$item> = self.iter().map($to_item).collect();
                Box::new(items.shrink().map(|v| v.into_iter().collect()))
            }
        }
    };
}

quickcheck_impl!(GenericVector<A, P>, A, A::clone, [A, P],
    [A: Arbitrary, P: SharedPointerKind]);
quickcheck_impl!(GenericOrdSet<A, P>, A, A::clone, [A, P],
    [A: Arbitrary + Ord, P: SharedPointerKind]);
quickcheck_impl!(GenericHashSet<A, S, P>, A, A::clone, [A, S, P],
    [A: Arbitrary + Hash + Eq, S: BuildHasher + Default + Clone + 'static, P: SharedPointerKind]);
quickcheck_impl!(GenericOrdMap<K, V, P>, (K, V), |(k, v): (&K, &V)| (k.clone(), v.clone()),
    [K, V, P], [K: Arbitrary + Ord, V: Arbitrary, P: SharedPointerKind]);
quickcheck_impl!(GenericHashMap<K, V, S, P>, (K, V), |(k, v): (&K, &V)| (k.clone(), v.clone()),
    [K, V, S, P], [K: Arbitrary + Hash + Eq, V: Arbitrary, S: BuildHasher + Default + Clone + 'static,
     P: SharedPointerKind]);
