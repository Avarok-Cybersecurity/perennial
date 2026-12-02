# Compatibility: HashMap: entries, iterators and traits

The second half of [hashmap.md](hashmap.md), with the same spec sources, legend and `01:` labels
([../COMPAT.md](../COMPAT.md)). Rows here cover the entry API, the iterator types, the trait implementations and the behaviour covered by the model tests.

## Entry API (module `hashmap`; imbl adds a trailing `P` to all three types)

| item | im 15.1 | imbl 7 | perennial | status | test |
|---|---|---|---|---|---|
| `Entry<'a, K, V, S>` (enum `Occupied`, `Vacant`) | key hashed once at creation; no Debug | adds `P` | as im (01:generic) | same | `tests/compat_hashmap.rs::entry_type` |
| `Entry::or_insert(self, d: V) -> &'a mut V` | | as im | as im | same | `tests/compat_hashmap.rs::entry_or_insert` |
| `Entry::or_insert_with(self, f: FnOnce() -> V) -> &'a mut V` | | as im | as im | same | `tests/compat_hashmap.rs::entry_or_insert_with` |
| `Entry::or_default(self) -> &'a mut V` (`V: Default`) | | as im | as im | same | `tests/compat_hashmap.rs::entry_or_default` |
| `Entry::key(&self) -> &K` | stored key if occupied, given key if vacant; never inserts | as im | as im | same | `tests/compat_hashmap.rs::entry_key` |
| `Entry::and_modify(self, f: FnOnce(&mut V)) -> Self` | runs only if occupied | as im | as im | same | `tests/compat_hashmap.rs::entry_and_modify` |
| `OccupiedEntry<'a, K, V, S>` (type) | | adds `P` | as im | same | `tests/compat_hashmap.rs::occupied_entry_type` |
| `OccupiedEntry::key(&self) -> &K` | | as im | as im | same | `tests/compat_hashmap.rs::occupied_entry_key` |
| `OccupiedEntry::get(&self) -> &V` | | as im | as im | same | `tests/compat_hashmap.rs::occupied_entry_get` |
| `OccupiedEntry::get_mut(&mut self) -> &mut V` | | as im | as im | same | `tests/compat_hashmap.rs::occupied_entry_get_mut` |
| `OccupiedEntry::into_mut(self) -> &'a mut V` | | as im | as im | same | `tests/compat_hashmap.rs::occupied_entry_into_mut` |
| `OccupiedEntry::insert(&mut self, v: V) -> V` | old value; key unchanged | as im | as im | same | `tests/compat_hashmap.rs::occupied_entry_insert` |
| `OccupiedEntry::remove(self) -> V` | | as im | as im | same | `tests/compat_hashmap.rs::occupied_entry_remove` |
| `OccupiedEntry::remove_entry(self) -> (K, V)` | | as im | as im | same | `tests/compat_hashmap.rs::occupied_entry_remove_entry` |
| `VacantEntry<'a, K, V, S>` (type) | | adds `P` | as im | same | `tests/compat_hashmap.rs::vacant_entry_type` |
| `VacantEntry::key(&self) -> &K` | | as im | as im | same | `tests/compat_hashmap.rs::vacant_entry_key` |
| `VacantEntry::into_key(self) -> K` | | as im | as im | same | `tests/compat_hashmap.rs::vacant_entry_into_key` |
| `VacantEntry::insert(self, v: V) -> &'a mut V` | | as im | as im | same | `tests/compat_hashmap.rs::vacant_entry_insert` |

## Iterator types (none double-ended; `size_hint` exact)

| item | im 15.1 | imbl 7 | perennial | status | test |
|---|---|---|---|---|---|
| `hashmap::Iter<'a, K, V>` (Item `(&K, &V)`) | Iterator, ExactSize, Fused | adds Clone | as im plus Clone | same | `tests/compat_hashmap.rs::iter_type` |
| `impl Clone for hashmap::Iter` | absent | present | provided (01 "imbl additions kept") | added (imbl API) | `tests/compat_hashmap.rs::iter_impl_clone` |
| `hashmap::IterMut<'a, K, V>` (Item `(&K, &mut V)`) | Iterator, ExactSize, Fused | as im | as im | same | `tests/compat_hashmap.rs::iter_mut_type` |
| `hashmap::Keys<'a, K, V>` (Item `&K`) | Iterator, ExactSize, Fused | as im | as im | same | `tests/compat_hashmap.rs::keys_type` |
| `hashmap::Values<'a, K, V>` (Item `&V`) | Iterator, ExactSize, Fused | as im | as im | same | `tests/compat_hashmap.rs::values_type` |
| `hashmap::ConsumingIter<A>` (Item `(K, V)`) | Iterator, ExactSize, Fused; declared with an internal bound | adds Clone (7.0.2) | usable as the `IntoIter` type, plus Clone; internal bound not reproduced (spec permits) | same | `tests/compat_hashmap.rs::consuming_iter_type` |
| `impl Clone for hashmap::ConsumingIter` | absent | present | provided (01 "imbl additions kept") | added (imbl API) | `tests/compat_hashmap.rs::consuming_iter_impl_clone` |

## Trait implementations

| item | im 15.1 | imbl 7 | perennial | status | test |
|---|---|---|---|---|---|
| `impl Clone` | O(1), shares hasher | as im | as im | same | `tests/compat_hashmap.rs::impl_clone` |
| `impl Default` (`S: BuildHasher + Default`) | | as im | as im | same | `tests/compat_hashmap.rs::impl_default` |
| `impl Debug` | `{k: v, ...}` in iteration order; stable bound `K: Hash + Eq + Debug, V: Debug, S: BuildHasher` | bound `K: Debug, V: Debug` | format as im; bound loosened to imbl's `K: Debug, V: Debug` (01:loose-bounds) | same | `tests/differential/hashmap.rs` |
| `impl PartialEq` (same `S`) | content equality across hasher instances; NaN map `!=` its clone | as im | as im | same | `tests/differential/hashmap.rs` |
| `impl PartialEq<GenericHashMap<K, V, S2, P2>>` | absent | present | provided (01 "imbl additions kept") | added (imbl API) | `tests/compat_hashmap.rs::impl_partial_eq_other_hasher` |
| `impl Eq` (`V: Eq`) | | as im | as im | same | `tests/compat_hashmap.rs::impl_eq` |
| `impl PartialOrd` | lexicographic over iteration order (hasher-dependent) | removed | kept; compares sorted contents | differs: order-independent comparison (01:ord) | `tests/compat_hashmap.rs::impl_partial_ord` |
| `impl Ord` | as `PartialOrd` | removed | kept; compares sorted contents | differs: order-independent comparison (01:ord) | `tests/compat_hashmap.rs::impl_ord` |
| `impl Hash` | entries in iteration order, no length prefix; equal maps can hash differently | removed | kept; order-independent, equal maps hash equally | differs: consistent with `Eq` (01:hash) | `tests/compat_hashmap.rs::impl_hash` |
| `impl Index<&BK>` | missing key panics `HashMap::index: invalid key` | as im | as im | same | `tests/compat_hashmap.rs::impl_index` |
| `impl IndexMut<&BK>` | missing key panics `HashMap::index_mut: invalid key` | as im | as im | same | `tests/compat_hashmap.rs::impl_index_mut` |
| `impl Add for HashMap<K, V, S>` | `union` (size rule) | `union` (self wins) | `union` (self wins) | differs: follows `union` (01:union) | `tests/compat_hashmap.rs::impl_add` |
| `impl Add for &HashMap<K, V, S>` | `union` | `union` | `union` (self wins) | differs: follows `union` (01:union) | `tests/compat_hashmap.rs::impl_add_ref` |
| `impl Sum` (`S: BuildHasher + Default`) | unions all (size rule) | leftmost wins | leftmost wins | differs: follows `union` (01:union) | `tests/compat_hashmap.rs::impl_sum` |
| `impl Extend<(RK, RV)>` (`K: From<RK>, V: From<RV>`) | later items overwrite | as im | as im | same | `tests/compat_hashmap.rs::impl_extend` |
| `impl FromIterator<(K, V)>` | later duplicates overwrite | as im | as im | same | `tests/compat_hashmap.rs::impl_from_iterator` |
| `impl IntoIterator for HashMap` | `ConsumingIter`, same order as `iter` | as im | as im | same | `tests/compat_hashmap.rs::impl_into_iterator` |
| `impl IntoIterator for &HashMap` | `Iter` | as im | as im | same | `tests/compat_hashmap.rs::impl_into_iterator_ref` |
| `impl AsRef<HashMap<K, V, S>>` | itself | as im | as im | same | `tests/compat_hashmap.rs::impl_as_ref` |
| `impl From<Vec<(K, V)>>` | | as im | as im | same | `tests/compat_hashmap.rs::impl_from_vec` |
| `impl From<&Vec<(K, V)>>` | | as im | as im | same | `tests/compat_hashmap.rs::impl_from_vec_ref` |
| `impl From<&[(K, V)]>` | | as im | as im | same | `tests/compat_hashmap.rs::impl_from_slice` |
| `impl From<BTreeMap<K, V>>` | | as im | as im | same | `tests/compat_hashmap.rs::impl_from_btree_map` |
| `impl From<&BTreeMap<K, V>>` | | as im | as im | same | `tests/compat_hashmap.rs::impl_from_btree_map_ref` |
| `impl From<std::collections::HashMap<K, V>>` | | as im | as im | same | `tests/compat_hashmap.rs::impl_from_std_hash_map` |
| `impl From<&std::collections::HashMap<K, V>>` | | as im | as im | same | `tests/compat_hashmap.rs::impl_from_std_hash_map_ref` |
| `impl From<&HashMap<&K, &V, SA>> for HashMap<OK, OV, SB>` | owning copy via `ToOwned` | as im | as im | same | `tests/compat_hashmap.rs::impl_from_map_of_refs` |
| `impl Serialize` (feature `serde`) | as a map, iteration order | as im | as im | same | `tests/compat_hashmap_features.rs::impl_serialize` |
| `impl Deserialize` (feature `serde`) | from a map; duplicate keys: last wins | as im | as im | same | `tests/compat_hashmap_features.rs::impl_deserialize` |
| `impl arbitrary::Arbitrary<'a>` (feature `arbitrary`) | yes | yes | yes | same | `tests/compat_hashmap_features.rs::impl_arbitrary` |
| `impl quickcheck::Arbitrary` (feature `quickcheck`) | im only | yes | both crates (01:features) | same | `tests/compat_hashmap_features.rs::impl_quickcheck_arbitrary` |
| `impl bincode::Encode / Decode` (feature `bincode`) | absent | yes | not provided | not provided: imbl-only, not in im's API; not in 0.1 (01:imbl-only) | — |
| auto traits `Send` / `Sync` | im-rc neither; im when contents are | as im | `perennial-rc` neither; `perennial` when contents are | same | `tests/compat_hashmap.rs::auto_traits` |

## Behaviour covered by the model tests (not separate items)

Iteration-order contract (hashing.md properties 1–5), hasher sharing through `clone` and
`new_from`, equality across hasher instances, and correct set operations between maps with
different hasher instances are checked in `tests/differential/hashmap.rs`; the exact hash
order observed in im is not reproduced and is not a compatibility claim.
