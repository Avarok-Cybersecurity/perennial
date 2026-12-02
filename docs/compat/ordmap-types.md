# Compatibility: OrdMap: diffs, entries, iterators and traits

The second half of [ordmap.md](ordmap.md), with the same spec sources, legend and `01:` labels
([../COMPAT.md](../COMPAT.md)). Rows here cover the diff types, the entry API, the iterator types and the trait implementations.

## Diff types

| item | im 15.1 | imbl 7 | perennial | status | test |
|---|---|---|---|---|---|
| `ordmap::DiffItem<'a, K, V>` (enum `Add(&K, &V)`, `Update { old, new }`, `Remove(&K, &V)`) | Debug `Update { old: (20, "b"), new: (20, "B") }`; PartialEq, Eq | as im | as im | same | `tests/compat_ordmap.rs::diff_item` |
| `ordmap::DiffIter<'a, K, V>` (Item `DiffItem`; `V: PartialEq`) | one lifetime | `DiffIter<'a, 'b, K, V, P>` | as im's shape | same | `tests/compat_ordmap.rs::diff_iter` |
| `ordmap::NodeDiffIter` (re-export) | set-flavoured internal type leaking into docs | not listed | not provided | not provided: internal type in im's docs by accident (01:no-node-diff) | — |
| `ordmap::NodeDiffItem` (enum, re-export) | as above | not listed | not provided | not provided: internal type in im's docs by accident (01:no-node-diff) | — |

## Entry API (same methods and observed results as HashMap's)

| item | im 15.1 | imbl 7 | perennial | status | test |
|---|---|---|---|---|---|
| `ordmap::Entry<'a, K, V>` (enum `Occupied`, `Vacant`) | no Debug | adds `P` | as im (01:generic) | same | `tests/compat_ordmap.rs::entry_type` |
| `Entry::or_insert(self, d: V) -> &'a mut V` | | as im | as im | same | `tests/compat_ordmap.rs::entry_or_insert` |
| `Entry::or_insert_with(self, f: FnOnce() -> V) -> &'a mut V` | | as im | as im | same | `tests/compat_ordmap.rs::entry_or_insert_with` |
| `Entry::or_default(self) -> &'a mut V` | | as im | as im | same | `tests/compat_ordmap.rs::entry_or_default` |
| `Entry::key(&self) -> &K` | does not insert | as im | as im | same | `tests/compat_ordmap.rs::entry_key` |
| `Entry::and_modify(self, f: FnOnce(&mut V)) -> Self` | | as im | as im | same | `tests/compat_ordmap.rs::entry_and_modify` |
| `ordmap::OccupiedEntry<'a, K, V>` (type) | | adds `P` | as im | same | `tests/compat_ordmap.rs::occupied_entry_type` |
| `OccupiedEntry::key(&self) -> &K` | | as im | as im | same | `tests/compat_ordmap.rs::occupied_entry_key` |
| `OccupiedEntry::get(&self) -> &V` | | as im | as im | same | `tests/compat_ordmap.rs::occupied_entry_get` |
| `OccupiedEntry::get_mut(&mut self) -> &mut V` | | as im | as im | same | `tests/compat_ordmap.rs::occupied_entry_get_mut` |
| `OccupiedEntry::into_mut(self) -> &'a mut V` | | as im | as im | same | `tests/compat_ordmap.rs::occupied_entry_into_mut` |
| `OccupiedEntry::insert(&mut self, v: V) -> V` | | as im | as im | same | `tests/compat_ordmap.rs::occupied_entry_insert` |
| `OccupiedEntry::remove(self) -> V` | | as im | as im | same | `tests/compat_ordmap.rs::occupied_entry_remove` |
| `OccupiedEntry::remove_entry(self) -> (K, V)` | | as im | as im | same | `tests/compat_ordmap.rs::occupied_entry_remove_entry` |
| `ordmap::VacantEntry<'a, K, V>` (type) | | adds `P` | as im | same | `tests/compat_ordmap.rs::vacant_entry_type` |
| `VacantEntry::key(&self) -> &K` | | as im | as im | same | `tests/compat_ordmap.rs::vacant_entry_key` |
| `VacantEntry::into_key(self) -> K` | | as im | as im | same | `tests/compat_ordmap.rs::vacant_entry_into_key` |
| `VacantEntry::insert(self, v: V) -> &'a mut V` | | as im | as im | same | `tests/compat_ordmap.rs::vacant_entry_insert` |

## Iterator types (not `FusedIterator` in im docs)

| item | im 15.1 | imbl 7 | perennial | status | test |
|---|---|---|---|---|---|
| `ordmap::Iter<'a, K, V>` (Item `(&K, &V)`) | Iterator, DoubleEnded, ExactSize | adds Clone | as im plus Clone | same | `tests/compat_ordmap.rs::iter_type` |
| `impl Clone for ordmap::Iter` | absent | present | provided (01 "imbl additions kept") | added (imbl API) | `tests/compat_ordmap.rs::iter_impl_clone` |
| `ordmap::Keys<'a, K, V>` (Item `&K`) | Iterator, DoubleEnded, ExactSize | as im | as im | same | `tests/compat_ordmap.rs::keys_type` |
| `ordmap::Values<'a, K, V>` (Item `&V`) | Iterator, DoubleEnded, ExactSize | as im | as im | same | `tests/compat_ordmap.rs::values_type` |
| `ordmap::ConsumingIter<A>` (Item `(K, V)`) | Iterator, DoubleEnded, ExactSize | `ConsumingIter<K, V, P>`, adds Clone | as im's shape plus Clone | same | `tests/compat_ordmap.rs::consuming_iter_type` |
| `impl Clone for ordmap::ConsumingIter` | absent | present | provided (01 "imbl additions kept") | added (imbl API) | `tests/compat_ordmap.rs::consuming_iter_impl_clone` |
| `ordmap::RangedIter` | re-exported (set-flavoured internal); `range` does not return it | returned by `range`; DoubleEnded, Clone, Debug | type alias of `ordmap::Iter`, so imbl-shaped code compiles | differs: alias of the range iterator, not im's leaked set-flavoured type (01:range-type) | `tests/compat_ordmap.rs::ranged_iter_type` |
| `impl Debug for ordmap::RangedIter` | absent | present | provided (on the aliased iterator) | added (imbl API) | `tests/compat_ordmap.rs::ranged_iter_impl_debug` |

## Trait implementations

| item | im 15.1 | imbl 7 | perennial | status | test |
|---|---|---|---|---|---|
| `impl Clone` | O(1) | as im | as im | same | `tests/compat_ordmap.rs::impl_clone` |
| `impl Default` | | as im | as im | same | `tests/compat_ordmap.rs::impl_default` |
| `impl AsRef<OrdMap<K, V>>` | itself | as im | as im | same | `tests/compat_ordmap.rs::impl_as_ref` |
| `impl Debug` (`K: Ord + Debug, V: Debug`) | `{1: "a", 2: "b"}` ascending; pretty like `BTreeMap` | bound `K: Debug, V: Debug` | format as im; bound loosened to imbl's `K: Debug, V: Debug` (01:loose-bounds) | same | `tests/differential/ordmap.rs` |
| `impl PartialEq` | same keys, `==` values; shared structure counts as equal (NaN map `==` its clone) | as im | as im; a clone always equals its original | same | `tests/differential/ordmap.rs` |
| `impl Eq` | | as im | as im | same | `tests/compat_ordmap.rs::impl_eq` |
| `impl PartialOrd` | lexicographic over ascending `(k, v)` | as im | as im | same | `tests/differential/ordmap.rs` |
| `impl Ord` | lexicographic | as im | as im | same | `tests/differential/ordmap.rs` |
| `impl Hash` | `(k, v)` ascending, no length prefix (≠ `BTreeMap`) | as im | as im | same | `tests/compat_ordmap.rs::impl_hash` |
| `impl Index<&BK>` | missing key panics `OrdMap::index: invalid key` | as im | as im | same | `tests/compat_ordmap.rs::impl_index` |
| `impl IndexMut<&BK>` | missing key panics the same text `OrdMap::index: invalid key` | as im | as im | same | `tests/compat_ordmap.rs::impl_index_mut` |
| `impl Add for OrdMap<K, V>` | `union` (size rule) | `union` (self wins) | `union` (self wins) | differs: follows `union` (01:union) | `tests/compat_ordmap.rs::impl_add` |
| `impl Add for &OrdMap<K, V>` | `union` | `union` | `union` (self wins) | differs: follows `union` (01:union) | `tests/compat_ordmap.rs::impl_add_ref` |
| `impl Sum` | union of all (`{1:2,2:2}` for the spec probe) | `{1:1,2:2}` | leftmost wins | differs: follows `union` (01:union) | `tests/compat_ordmap.rs::impl_sum` |
| `impl Extend<(RK, RV)>` (`K: From<RK>, V: From<RV>`) | | as im | as im | same | `tests/compat_ordmap.rs::impl_extend` |
| `impl FromIterator<(RK, RV)>` | later duplicates win | as im | as im | same | `tests/compat_ordmap.rs::impl_from_iterator` |
| `impl IntoIterator for OrdMap` | `ConsumingIter`, ascending | as im | as im | same | `tests/compat_ordmap.rs::impl_into_iterator` |
| `impl IntoIterator for &OrdMap` | `Iter` | as im | as im | same | `tests/compat_ordmap.rs::impl_into_iterator_ref` |
| `impl From<Vec<(RK, RV)>>` | | as im | as im | same | `tests/compat_ordmap.rs::impl_from_vec` |
| `impl From<&Vec<(RK, RV)>>` | via `ToOwned` | as im | as im | same | `tests/compat_ordmap.rs::impl_from_vec_ref` |
| `impl From<&[(RK, RV)]>` | via `ToOwned` | as im | as im | same | `tests/compat_ordmap.rs::impl_from_slice` |
| `impl From<BTreeMap<RK, RV>>` | | as im | as im | same | `tests/compat_ordmap.rs::impl_from_btree_map` |
| `impl From<&BTreeMap<RK, RV>>` | | as im | as im | same | `tests/compat_ordmap.rs::impl_from_btree_map_ref` |
| `impl From<std::collections::HashMap<RK, RV>>` | | as im | as im | same | `tests/compat_ordmap.rs::impl_from_std_hash_map` |
| `impl From<&std::collections::HashMap<RK, RV>>` | | as im | as im | same | `tests/compat_ordmap.rs::impl_from_std_hash_map_ref` |
| `impl From<HashMap<K, V, S>>` (crate's HashMap) | | as im | as im | same | `tests/compat_ordmap_from_hash_map.rs::impl_from_hash_map` |
| `impl From<&HashMap<K, V, S>>` | | as im | as im | same | `tests/compat_ordmap_from_hash_map.rs::impl_from_hash_map_ref` |
| `impl From<&OrdMap<&K, &V>> for OrdMap<OK, OV>` | owning copy via `ToOwned` | as im | as im | same | `tests/compat_ordmap.rs::impl_from_map_of_refs` |
| `impl Serialize` (feature `serde`) | as a map | as im | as im | same | `tests/compat_ordmap_features.rs::impl_serialize` |
| `impl Deserialize` (feature `serde`) | last duplicate wins; array input → `invalid type: sequence, expected a sequence` | as im | as im, including the error text | same | `tests/compat_ordmap_features.rs::impl_deserialize` |
| `impl arbitrary::Arbitrary<'a>` (feature `arbitrary`) | yes | yes | yes | same | `tests/compat_ordmap_features.rs::impl_arbitrary` |
| `impl quickcheck::Arbitrary` (feature `quickcheck`) | im only | yes | both crates (01:features) | same | `tests/compat_ordmap_features.rs::impl_quickcheck_arbitrary` |
| `impl bincode::Encode / Decode` (feature `bincode`) | absent | yes | not provided | not provided: imbl-only, not in im's API; not in 0.1 (01:imbl-only) | — |
| auto traits `Send` / `Sync` | im-rc neither; im when contents are | as im | `perennial-rc` neither; `perennial` when contents are | same | `tests/compat_ordmap.rs::auto_traits` |
