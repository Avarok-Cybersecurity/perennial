//! `arbitrary::Arbitrary` for the collections (feature `arbitrary`): each draws a sequence
//! of elements (or `(key, value)` pairs) and collects it, so maps and sets keep the last of
//! several equal keys.

use core::hash::{BuildHasher, Hash};

use arbitrary::{size_hint, Arbitrary, Result, Unstructured};

use crate::generic::hashmap::GenericHashMap;
use crate::generic::hashset::GenericHashSet;
use crate::generic::ordmap::GenericOrdMap;
use crate::generic::ordset::GenericOrdSet;
use crate::generic::vector::GenericVector;
use crate::shared_ptr::SharedPointerKind;

macro_rules! arbitrary_impl {
    ($t:ty, $item:ty, [$($param:tt)*], [$($bound:tt)*]) => {
        impl<'a, $($param)*> Arbitrary<'a> for $t
        where
            $($bound)*
        {
            fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self> {
                u.arbitrary_iter::<$item>()?.collect()
            }

            fn arbitrary_take_rest(u: Unstructured<'a>) -> Result<Self> {
                u.arbitrary_take_rest_iter::<$item>()?.collect()
            }

            fn size_hint(depth: usize) -> (usize, Option<usize>) {
                size_hint::and(<usize as Arbitrary>::size_hint(depth), (0, None))
            }
        }
    };
}

arbitrary_impl!(GenericVector<A, P>, A, [A, P],
    [A: Arbitrary<'a> + Clone, P: SharedPointerKind]);
arbitrary_impl!(GenericOrdSet<A, P>, A, [A, P],
    [A: Arbitrary<'a> + Ord + Clone, P: SharedPointerKind]);
arbitrary_impl!(GenericHashSet<A, S, P>, A, [A, S, P],
    [A: Arbitrary<'a> + Hash + Eq + Clone, S: BuildHasher + Default, P: SharedPointerKind]);
arbitrary_impl!(GenericOrdMap<K, V, P>, (K, V), [K, V, P],
    [K: Arbitrary<'a> + Ord + Clone, V: Arbitrary<'a> + Clone, P: SharedPointerKind]);
arbitrary_impl!(GenericHashMap<K, V, S, P>, (K, V), [K, V, S, P],
    [K: Arbitrary<'a> + Hash + Eq + Clone, V: Arbitrary<'a> + Clone, S: BuildHasher + Default,
     P: SharedPointerKind]);
