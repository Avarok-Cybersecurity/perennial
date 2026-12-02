# Compatibility: OrdMap

Spec: `docs/spec/ordmap-1.md`, `docs/spec/ordmap-2.md`, `docs/spec/set-algebra.md`,
`docs/spec/ordering-and-equality.md`, `docs/spec/00-overview.md` §3. Legend and `01:` labels:
[../COMPAT.md](../COMPAT.md). `GenericOrdMap` rows are in [crate.md](crate.md),
`OrdMapPool` rows in [features.md](features.md).
There is no `HashMap: From<OrdMap>` in the spec.

Lookup bounds follow im (`BK: Ord + ?Sized, K: Borrow<BK>`, 01:bounds). There is no `retain`
and no `iter_mut` on OrdMap in im 15.1 or imbl 7; perennial adds neither.

This page covers the type, construction and methods; the diff types, the entry API, the iterator
types and the trait implementations are in [ordmap-types.md](ordmap-types.md).

## Type and basics (`impl<K, V> OrdMap<K, V>`, no bounds)

| item | im 15.1 | imbl 7 | perennial | status | test |
|---|---|---|---|---|---|
| `OrdMap<K, V>` (type) | struct | alias of `GenericOrdMap<K, V, DefaultSharedPtr>` | alias of `GenericOrdMap<K, V, P>` (01:generic) | same | `tests/compat_ordmap.rs::ord_map_type` |
| `new() -> Self` | O(1) | as im | as im | same | `tests/compat_ordmap.rs::new` |
| `with_pool(pool: &OrdMapPool<K, V>) -> Self` | im-rc `pool` | absent | size-only handle | differs: pool does not pool allocations (01:pools) | `tests/compat_ordmap_features.rs::with_pool` |
| `unit(k: K, v: V) -> Self` | | as im | as im | same | `tests/compat_ordmap.rs::unit` |
| `is_empty(&self) -> bool` | O(1) | as im | as im | same | `tests/compat_ordmap.rs::is_empty` |
| `len(&self) -> usize` | O(1) | as im | as im | same | `tests/compat_ordmap.rs::len` |
| `ptr_eq(&self, other: &Self) -> bool` | clone → true, edited clone → false, two empty → false | two empty → true | two empty → true | differs: empty maps are `ptr_eq` (01:ptr_eq-empty) | `tests/compat_ordmap.rs::ptr_eq` |
| `pool(&self) -> &OrdMapPool<K, V>` | im-rc `pool` | absent | size-only handle | differs: handle only (01:pools) | `tests/compat_ordmap_features.rs::pool` |
| `clear(&mut self)` | O(n) | as im | as im | same | `tests/compat_ordmap.rs::clear` |

## Lookup and navigation (`K: Ord`)

| item | im 15.1 | imbl 7 | perennial | status | test |
|---|---|---|---|---|---|
| `get_max(&self) -> Option<&(K, V)>` | largest entry as a tuple ref | as im | as im | same | `tests/compat_ordmap.rs::get_max` |
| `get_min(&self) -> Option<&(K, V)>` | smallest entry | as im | as im | same | `tests/compat_ordmap.rs::get_min` |
| `get<BK>(&self, k: &BK) -> Option<&V>` | | `Comparable` bounds | as im | same | `tests/compat_ordmap.rs::get` |
| `get_key_value<BK>(&self, k: &BK) -> Option<(&K, &V)>` | | as im | as im | same | `tests/compat_ordmap.rs::get_key_value` |
| `contains_key<BK>(&self, k: &BK) -> bool` | | as im | as im | same | `tests/compat_ordmap.rs::contains_key` |
| `get_prev<BK>(&self, k: &BK) -> Option<(&K, &V)>` | greatest key **≤** `k` (inclusive; docs wording is wrong) | as im | as im | same | `tests/compat_ordmap.rs::get_prev` |
| `get_next<BK>(&self, k: &BK) -> Option<(&K, &V)>` | least key **≥** `k` | as im | as im | same | `tests/compat_ordmap.rs::get_next` |
| `iter(&self) -> Iter<'_, K, V>` | ascending | as im | as im | same | `tests/compat_ordmap.rs::iter` |
| `range<R, BK>(&self, r: R) -> Iter<'_, K, V>` | ascending, double-ended; inverted/empty ranges yield nothing; `len()`/`size_hint` report the whole map | returns `RangedIter`, no `ExactSize`, `size_hint` `(0, Some(n))` | returns `ordmap::Iter` (im's shape) with exact `len()`/`size_hint` (01:range-type) | differs: exact `len`/`size_hint` (01:range-len) | `tests/compat_ordmap.rs::range` |
| `keys(&self) -> Keys<'_, K, V>` | ascending | as im | as im | same | `tests/compat_ordmap.rs::keys` |
| `values(&self) -> Values<'_, K, V>` | ascending by key | as im | as im | same | `tests/compat_ordmap.rs::values` |
| `diff<'a>(&'a self, other: &'a Self) -> DiffIter<'a, K, V>` | ascending edits self→other; skips shared structure | two lifetimes `'a, 'b`; fixed a miss after shared runs (7.0.2) | as im's signature; must not miss edits after shared runs | same | `tests/differential/ordmap.rs` |
| `is_submap_by<B, RM, F>(&self, other: RM, cmp: F) -> bool` | | as im | as im | same | `tests/compat_ordmap.rs::is_submap_by` |
| `is_proper_submap_by<B, RM, F>(&self, other: RM, cmp: F) -> bool` | | as im | as im | same | `tests/compat_ordmap.rs::is_proper_submap_by` |
| `is_submap<RM>(&self, other: RM) -> bool` (`V: PartialEq`) | | as im | as im | same | `tests/compat_ordmap.rs::is_submap` |
| `is_proper_submap<RM>(&self, other: RM) -> bool` | | as im | as im | same | `tests/compat_ordmap.rs::is_proper_submap` |

## Mutation (`K: Ord + Clone, V: Clone`)

| item | im 15.1 | imbl 7 | perennial | status | test |
|---|---|---|---|---|---|
| `get_mut<BK>(&mut self, k: &BK) -> Option<&mut V>` | | as im | as im | same | `tests/compat_ordmap.rs::get_mut` |
| `get_key_value_mut<Q>(&mut self, k: &Q) -> Option<(&K, &mut V)>` | absent | present | provided, im-style bounds (01 "imbl additions kept") | added (imbl API) | `tests/compat_ordmap.rs::get_key_value_mut` |
| `get_prev_mut<BK>(&mut self, k: &BK) -> Option<(&K, &mut V)>` | inclusive | as im | as im | same | `tests/compat_ordmap.rs::get_prev_mut` |
| `get_next_mut<BK>(&mut self, k: &BK) -> Option<(&K, &mut V)>` | inclusive | as im | as im | same | `tests/compat_ordmap.rs::get_next_mut` |
| `insert(&mut self, k: K, v: V) -> Option<V>` | old value; key object replaced too; a panicking `Ord` leaves the map intact | may finish before reaching the panic (fewer comparisons) | as im; map stays valid if `Ord` panics; comparison count not contractual | same | `tests/compat_ordmap.rs::insert` |
| `remove<BK>(&mut self, k: &BK) -> Option<V>` | | as im | as im | same | `tests/compat_ordmap.rs::remove` |
| `remove_with_key<BK>(&mut self, k: &BK) -> Option<(K, V)>` | | as im | as im | same | `tests/compat_ordmap.rs::remove_with_key` |
| `entry(&mut self, k: K) -> Entry<'_, K, V>` | | adds `P` | as im | same | `tests/compat_ordmap.rs::entry` |

## Persistent operations

| item | im 15.1 | imbl 7 | perennial | status | test |
|---|---|---|---|---|---|
| `update(&self, k: K, v: V) -> Self` | | as im | as im | same | `tests/compat_ordmap.rs::update` |
| `update_with(self, k, v, f: FnOnce(V, V) -> V) -> Self` | takes `self` by value (HashMap's takes `&self`) | as im | as im (by value) | same | `tests/compat_ordmap.rs::update_with` |
| `update_with_key(self, k, v, f: FnOnce(&K, V, V) -> V) -> Self` | by value | as im | as im | same | `tests/compat_ordmap.rs::update_with_key` |
| `update_lookup_with_key(self, k, v, f: FnOnce(&K, &V, V) -> V) -> (Option<V>, Self)` | by value; previous value | as im | as im | same | `tests/compat_ordmap.rs::update_lookup_with_key` |
| `alter(&self, f: FnOnce(Option<V>) -> Option<V>, k: K) -> Self` | | as im | as im | same | `tests/compat_ordmap.rs::alter` |
| `without<BK>(&self, k: &BK) -> Self` | | as im | as im | same | `tests/compat_ordmap.rs::without` |
| `extract<BK>(&self, k: &BK) -> Option<(V, Self)>` | | as im | as im | same | `tests/compat_ordmap.rs::extract` |
| `extract_with_key<BK>(&self, k: &BK) -> Option<(K, V, Self)>` | | as im | as im | same | `tests/compat_ordmap.rs::extract_with_key` |

## Combinations (consume both maps; `unions*` have no `S` bound)

| item | im 15.1 | imbl 7 | perennial | status | test |
|---|---|---|---|---|---|
| `union(self, other: Self) -> Self` | larger map's value wins, `self` on a tie | `self` always wins | `self` always wins | differs: `self` wins regardless of size (01:union) | `tests/compat_ordmap.rs::union` |
| `union_with(self, other, f: FnMut(V, V) -> V) -> Self` | `f(self_v, other_v)` | as im | as im | same | `tests/compat_ordmap.rs::union_with` |
| `union_with_key(self, other, f: FnMut(&K, V, V) -> V) -> Self` | | as im | as im | same | `tests/compat_ordmap.rs::union_with_key` |
| `unions(i: impl IntoIterator<Item = Self>) -> Self` | size rule (`{1:b,2:b}` for the spec probe) | leftmost wins (`{1:a,2:b}`) | leftmost wins | differs: follows the `union` rule (01:union) | `tests/compat_ordmap.rs::unions` |
| `unions_with(i, f: Fn(V, V) -> V) -> Self` | folds left | as im | as im | same | `tests/compat_ordmap.rs::unions_with` |
| `unions_with_key(i, f: Fn(&K, V, V) -> V) -> Self` | folds left | as im | as im | same | `tests/compat_ordmap.rs::unions_with_key` |
| `difference(self, other: Self) -> Self` | alias of `symmetric_difference` | deprecated | deprecated, same meaning | differs: deprecation warning only (01:difference) | `tests/compat_ordmap.rs::difference` |
| `symmetric_difference(self, other: Self) -> Self` | | as im | as im | same | `tests/compat_ordmap.rs::symmetric_difference` |
| `difference_with(self, other, f: FnMut(V, V) -> Option<V>) -> Self` | alias | deprecated | deprecated | differs: deprecation warning only (01:difference) | `tests/compat_ordmap.rs::difference_with` |
| `symmetric_difference_with(self, other, f) -> Self` | | as im | as im | same | `tests/compat_ordmap.rs::symmetric_difference_with` |
| `difference_with_key(self, other, f: FnMut(&K, V, V) -> Option<V>) -> Self` | alias | deprecated | deprecated | differs: deprecation warning only (01:difference) | `tests/compat_ordmap.rs::difference_with_key` |
| `symmetric_difference_with_key(self, other, f) -> Self` | | as im | as im | same | `tests/compat_ordmap.rs::symmetric_difference_with_key` |
| `relative_complement(self, other: Self) -> Self` | in self, not in other | as im | as im | same | `tests/compat_ordmap.rs::relative_complement` |
| `intersection(self, other: Self) -> Self` | keeps self's values | as im | as im | same | `tests/compat_ordmap.rs::intersection` |
| `intersection_with<B, C, F>(self, other: OrdMap<K, B>, f: FnMut(V, B) -> C) -> OrdMap<K, C>` | | adds `P2, P3` generics | as im | same | `tests/compat_ordmap.rs::intersection_with` |
| `intersection_with_key<B, C, F>(self, other, f: FnMut(&K, V, B) -> C) -> OrdMap<K, C>` | | adds `P2, P3` | as im | same | `tests/compat_ordmap.rs::intersection_with_key` |

## Splitting and slicing (no panics for out-of-range counts)

| item | im 15.1 | imbl 7 | perennial | status | test |
|---|---|---|---|---|---|
| `split<BK>(&self, k: &BK) -> (Self, Self)` | `< k` and `> k`; equal entry dropped | as im | as im | same | `tests/compat_ordmap.rs::split` |
| `split_lookup<BK>(&self, k: &BK) -> (Self, Option<V>, Self)` | plus the dropped value | as im | as im | same | `tests/compat_ordmap.rs::split_lookup` |
| `take(&self, n: usize) -> Self` | `n` smallest; all if `n >= len` | as im | as im | same | `tests/compat_ordmap.rs::take` |
| `skip(&self, n: usize) -> Self` | all but `n` smallest; empty if `n >= len` | as im | as im | same | `tests/compat_ordmap.rs::skip` |
| `without_min(&self) -> (Option<V>, Self)` | | as im | as im | same | `tests/compat_ordmap.rs::without_min` |
| `without_min_with_key(&self) -> (Option<(K, V)>, Self)` | | as im | as im | same | `tests/compat_ordmap.rs::without_min_with_key` |
| `without_max(&self) -> (Option<V>, Self)` | | as im | as im | same | `tests/compat_ordmap.rs::without_max` |
| `without_max_with_key(&self) -> (Option<(K, V)>, Self)` | | as im | as im | same | `tests/compat_ordmap.rs::without_max_with_key` |
