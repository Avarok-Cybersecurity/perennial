//! The public paths of a crate, written once and stamped out per pointer kind.
//!
//! `perennial` invokes [`__facade!`](crate::__facade) with [`ArcK`](crate::shared_ptr::ArcK)
//! and `perennial-rc` with [`RcK`](crate::shared_ptr::RcK). The macro emits the root aliases and
//! the modules `hashmap`, `hashset`, `ordmap`, `ordset`, `vector`, `iter` and (feature
//! `proptest`) `proptest`, each fixing the pointer kind of every public generic type. Items
//! passed after `vector:` are added to the `vector` module (the `rayon` module of `perennial`).

/// Emits the root aliases and the collection modules for one pointer kind.
#[doc(hidden)]
#[macro_export]
macro_rules! __facade {
    ($P:ty; vector: { $($vector_extra:item)* }) => {
        pub use self::hashmap::{GenericHashMap, HashMap};
        pub use self::hashset::{GenericHashSet, HashSet};
        pub use self::ordmap::{GenericOrdMap, OrdMap};
        pub use self::ordset::{GenericOrdSet, OrdSet};
        pub use self::vector::{GenericVector, Vector};
        #[cfg(feature = "pool")]
        pub use $crate::feature::pool::PoolHandle;

        $crate::__facade_hash!($P);
        $crate::__facade_ord!($P);

        /// A persistent vector (an RRB tree) and its iterators and cursors.
        pub mod vector {
            pub use $crate::generic::vector::GenericVector;
            #[cfg(feature = "pool")]
            pub use $crate::feature::pool::RRBPool;

            /// A persistent vector with O(1) clone, O(log n) access, split and concatenation.
            pub type Vector<A> = GenericVector<A, $P>;
            /// A borrowing iterator over a [`Vector`].
            pub type Iter<'a, A> = $crate::generic::vector::Iter<'a, A, $P>;
            /// A mutably borrowing iterator over a [`Vector`].
            pub type IterMut<'a, A> = $crate::generic::vector::IterMut<'a, A, $P>;
            /// A consuming iterator over a [`Vector`].
            pub type ConsumingIter<A> = $crate::generic::vector::ConsumingIter<A, $P>;
            /// An iterator over the contiguous slices of a [`Vector`].
            pub type Chunks<'a, A> = $crate::generic::vector::Chunks<'a, A, $P>;
            /// An iterator over the contiguous mutable slices of a [`Vector`].
            pub type ChunksMut<'a, A> = $crate::generic::vector::ChunksMut<'a, A, $P>;
            /// A read cursor over a [`Vector`] or a range of it.
            pub type Focus<'a, A> = $crate::generic::vector::Focus<'a, A, $P>;
            /// A write cursor over a [`Vector`] or a range of it.
            pub type FocusMut<'a, A> = $crate::generic::vector::FocusMut<'a, A, $P>;

            $($vector_extra)*
        }

        /// Iterator helpers.
        pub mod iter {
            pub use $crate::__private::unfold;
        }

        $crate::__facade_proptest!($P);
    };
}

/// Emits the `hashmap` and `hashset` modules for one pointer kind.
#[doc(hidden)]
#[macro_export]
macro_rules! __facade_hash {
    ($P:ty) => {
        /// An unordered persistent map (a hash array mapped trie) and its iterators and entries.
        pub mod hashmap {
            #[cfg(feature = "pool")]
            pub use $crate::feature::pool::HashMapPool;
            pub use $crate::generic::hashmap::GenericHashMap;

            /// A persistent hash map with O(1) clone.
            #[cfg(feature = "std")]
            pub type HashMap<K, V, S = $crate::__private::RandomState> =
                GenericHashMap<K, V, S, $P>;
            /// A persistent hash map with O(1) clone (no default hasher without `std`).
            #[cfg(not(feature = "std"))]
            pub type HashMap<K, V, S> = GenericHashMap<K, V, S, $P>;
            /// A borrowing iterator over a [`HashMap`]'s entries.
            pub type Iter<'a, K, V> = $crate::generic::hashmap::Iter<'a, K, V, $P>;
            /// An iterator over a [`HashMap`]'s entries with mutable values.
            pub type IterMut<'a, K, V> = $crate::generic::hashmap::IterMut<'a, K, V, $P>;
            /// A borrowing iterator over a [`HashMap`]'s keys.
            pub type Keys<'a, K, V> = $crate::generic::hashmap::Keys<'a, K, V, $P>;
            /// A borrowing iterator over a [`HashMap`]'s values.
            pub type Values<'a, K, V> = $crate::generic::hashmap::Values<'a, K, V, $P>;
            /// A consuming iterator over a [`HashMap`]'s `(K, V)` entries.
            pub type ConsumingIter<A> = $crate::generic::hashmap::ConsumingIter<A, $P>;
            /// A view into one entry of a [`HashMap`].
            pub type Entry<'a, K, V, S> = $crate::generic::hashmap::Entry<'a, K, V, S, $P>;
            /// A view into an occupied entry of a [`HashMap`].
            pub type OccupiedEntry<'a, K, V, S> =
                $crate::generic::hashmap::OccupiedEntry<'a, K, V, S, $P>;
            /// A view into a vacant entry of a [`HashMap`].
            pub type VacantEntry<'a, K, V, S> =
                $crate::generic::hashmap::VacantEntry<'a, K, V, S, $P>;
        }

        /// An unordered persistent set (a hash array mapped trie) and its iterators.
        pub mod hashset {
            #[cfg(feature = "pool")]
            pub use $crate::feature::pool::HashSetPool;
            pub use $crate::generic::hashset::GenericHashSet;

            /// A persistent hash set with O(1) clone.
            #[cfg(feature = "std")]
            pub type HashSet<A, S = $crate::__private::RandomState> = GenericHashSet<A, S, $P>;
            /// A persistent hash set with O(1) clone (no default hasher without `std`).
            #[cfg(not(feature = "std"))]
            pub type HashSet<A, S> = GenericHashSet<A, S, $P>;
            /// A borrowing iterator over a [`HashSet`].
            pub type Iter<'a, A> = $crate::generic::hashset::Iter<'a, A, $P>;
            /// A consuming iterator over a [`HashSet`].
            pub type ConsumingIter<A> = $crate::generic::hashset::ConsumingIter<A, $P>;
        }
    };
}

/// Emits the `ordmap` and `ordset` modules for one pointer kind.
#[doc(hidden)]
#[macro_export]
macro_rules! __facade_ord {
    ($P:ty) => {
        /// An ordered persistent map (a B+tree) and its iterators, entries and diffs.
        pub mod ordmap {
            #[cfg(feature = "pool")]
            pub use $crate::feature::pool::OrdMapPool;
            pub use $crate::generic::ordmap::{DiffItem, GenericOrdMap};

            /// A persistent map sorted by key, with O(1) clone.
            pub type OrdMap<K, V> = GenericOrdMap<K, V, $P>;
            /// A borrowing iterator over an [`OrdMap`]'s entries, or a range of them.
            pub type Iter<'a, K, V> = $crate::generic::ordmap::Iter<'a, K, V, $P>;
            /// The iterator [`OrdMap::range`] returns: the same type as [`Iter`].
            pub type RangedIter<'a, K, V> = Iter<'a, K, V>;
            /// A borrowing iterator over an [`OrdMap`]'s keys.
            pub type Keys<'a, K, V> = $crate::generic::ordmap::Keys<'a, K, V, $P>;
            /// A borrowing iterator over an [`OrdMap`]'s values.
            pub type Values<'a, K, V> = $crate::generic::ordmap::Values<'a, K, V, $P>;
            /// A consuming iterator over an [`OrdMap`]'s `(K, V)` entries.
            pub type ConsumingIter<A> = $crate::generic::ordmap::ConsumingIter<A, $P>;
            /// The edits that turn one [`OrdMap`] into another.
            pub type DiffIter<'a, K, V> = $crate::generic::ordmap::DiffIter<'a, K, V, $P>;
            /// A view into one entry of an [`OrdMap`].
            pub type Entry<'a, K, V> = $crate::generic::ordmap::Entry<'a, K, V, $P>;
            /// A view into an occupied entry of an [`OrdMap`].
            pub type OccupiedEntry<'a, K, V> = $crate::generic::ordmap::OccupiedEntry<'a, K, V, $P>;
            /// A view into a vacant entry of an [`OrdMap`].
            pub type VacantEntry<'a, K, V> = $crate::generic::ordmap::VacantEntry<'a, K, V, $P>;
        }

        /// An ordered persistent set (a B+tree) and its iterators and diffs.
        pub mod ordset {
            #[cfg(feature = "pool")]
            pub use $crate::feature::pool::OrdSetPool;
            pub use $crate::generic::ordset::{DiffItem, GenericOrdSet};

            /// A persistent sorted set with O(1) clone.
            pub type OrdSet<A> = GenericOrdSet<A, $P>;
            /// A borrowing iterator over an [`OrdSet`], or a range of it.
            pub type Iter<'a, A> = $crate::generic::ordset::Iter<'a, A, $P>;
            /// The iterator [`OrdSet::range`] returns: the same type as [`Iter`].
            pub type RangedIter<'a, A> = Iter<'a, A>;
            /// A consuming iterator over an [`OrdSet`].
            pub type ConsumingIter<A> = $crate::generic::ordset::ConsumingIter<A, $P>;
            /// The edits that turn one [`OrdSet`] into another.
            pub type DiffIter<'a, A> = $crate::generic::ordset::DiffIter<'a, A, $P>;
        }
    };
}

/// Emits the `proptest` module (feature `proptest`) for one pointer kind.
#[doc(hidden)]
#[macro_export]
macro_rules! __facade_proptest {
    ($P:ty) => {
        /// proptest strategies that generate the collections (feature `proptest`).
        ///
        /// A generated collection's length lies in `size`, lower bound inclusive.
        #[cfg(feature = "proptest")]
        pub mod proptest {
            use ::core::ops::Range;
            use $crate::feature::proptest::{Boxed, Value};

            /// Vectors of `element` with a length in `size`.
            pub fn vector<A>(element: A, size: Range<usize>) -> Boxed<super::Vector<Value<A>>>
            where
                A: $crate::feature::proptest::Strategy + 'static,
                Value<A>: Clone,
            {
                $crate::feature::proptest::vector(element, size)
            }

            /// Hash maps from `key` to `value` with a length in `size`.
            pub fn hash_map<K, V>(
                key: K,
                value: V,
                size: Range<usize>,
            ) -> Boxed<super::HashMap<Value<K>, Value<V>>>
            where
                K: $crate::feature::proptest::Strategy + 'static,
                V: $crate::feature::proptest::Strategy + 'static,
                Value<K>: ::core::hash::Hash + Eq + Clone,
                Value<V>: Clone,
            {
                $crate::feature::proptest::hash_map(key, value, size)
            }

            /// Hash sets of `element` with a length in `size`.
            pub fn hash_set<A>(element: A, size: Range<usize>) -> Boxed<super::HashSet<Value<A>>>
            where
                A: $crate::feature::proptest::Strategy + 'static,
                Value<A>: ::core::hash::Hash + Eq + Clone,
            {
                $crate::feature::proptest::hash_set(element, size)
            }

            /// Ordered maps from `key` to `value` with a length in `size`.
            pub fn ord_map<K, V>(
                key: K,
                value: V,
                size: Range<usize>,
            ) -> Boxed<super::OrdMap<Value<K>, Value<V>>>
            where
                K: $crate::feature::proptest::Strategy + 'static,
                V: $crate::feature::proptest::Strategy + 'static,
                Value<K>: Ord + Clone,
                Value<V>: Clone,
            {
                $crate::feature::proptest::ord_map(key, value, size)
            }

            /// Ordered sets of `element` with a length in `size`.
            pub fn ord_set<A>(element: A, size: Range<usize>) -> Boxed<super::OrdSet<Value<A>>>
            where
                A: $crate::feature::proptest::Strategy + 'static,
                Value<A>: Ord + Clone,
            {
                $crate::feature::proptest::ord_set(element, size)
            }
        }
    };
}
