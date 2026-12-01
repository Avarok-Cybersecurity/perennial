# OrdMap — part 1: type, queries, ordered navigation

`pub struct OrdMap<K, V>` (im/im-rc, module `ordmap`, root re-export). imbl:
`GenericOrdMap<K, V, P>` + `type OrdMap<K, V>`. A persistent map kept sorted by `K: Ord`;
iteration is always ascending by key. Docs: most operations O(log n); described as a B-tree
in im (a B+ tree in imbl ≥6).

Example map used below: `om = ordmap!{10 => "a", 20 => "b", 30 => "c"}`.

## Basics — `impl<K, V> OrdMap<K, V>` (no bounds)

| signature | behaviour | time |
|---|---|---|
| `pub fn new() -> Self` | empty | O(1) |
| `pub fn with_pool(pool: &OrdMapPool<K, V>) -> Self` [im-rc `pool`] | | |
| `pub fn unit(key: K, value: V) -> Self` | one mapping | |
| `pub fn is_empty(&self) -> bool`, `pub fn len(&self) -> usize` | | O(1) |
| `pub fn ptr_eq(&self, other: &Self) -> bool` | same root; observed clone → true, changed clone → false, two empty maps → false (imbl true) | O(1) |
| `pub fn pool(&self) -> &OrdMapPool<K, V>` [im-rc] | | |
| `pub fn clear(&mut self)` | | O(n) |

## Lookup and navigation — `impl<K, V> OrdMap<K, V> where K: Ord`

All key-taking lookups have the shape `<BK>(&self, key: &BK) where BK: Ord + ?Sized,
K: Borrow<BK>` in im; imbl uses `<Q>(&self, key: &Q) where Q: Comparable<K> + ?Sized`
(`equivalent` crate).

| signature | behaviour | time |
|---|---|---|
| `pub fn get_max(&self) -> Option<&(K, V)>` | largest entry as a tuple reference | O(log n) |
| `pub fn get_min(&self) -> Option<&(K, V)>` | smallest entry | O(log n) |
| `pub fn get<BK>(&self, key: &BK) -> Option<&V>` | | O(log n) |
| `pub fn get_key_value<BK>(&self, key: &BK) -> Option<(&K, &V)>` | | O(log n) |
| `pub fn contains_key<BK>(&self, k: &BK) -> bool` | | O(log n) |
| `pub fn get_prev<BK>(&self, key: &BK) -> Option<(&K, &V)>` | greatest entry with key **≤** `key` | not stated |
| `pub fn get_next<BK>(&self, key: &BK) -> Option<(&K, &V)>` | least entry with key **≥** `key` | not stated |
| `pub fn iter(&self) -> Iter<'_, K, V>` | ascending `(&K, &V)` | |
| `pub fn range<R, BK>(&self, range: R) -> Iter<'_, K, V> where R: RangeBounds<BK>, K: Borrow<BK>, BK: Ord + ?Sized` | entries whose keys lie in `range`, ascending | |
| `pub fn keys(&self) -> Keys<'_, K, V>`, `pub fn values(&self) -> Values<'_, K, V>` | ascending by key | |
| `pub fn diff<'a>(&'a self, other: &'a Self) -> DiffIter<'a, K, V>` | changes turning self into other (ordmap-2.md) | O(n) minus shared |
| `pub fn is_submap_by<B, RM, F>(&self, other: RM, cmp: F) -> bool where F: FnMut(&V, &B) -> bool, RM: Borrow<OrdMap<K, B>>` | | O(n log n) |
| `pub fn is_proper_submap_by<B, RM, F>(&self, other: RM, cmp: F) -> bool` | | O(n log n) |
| `pub fn is_submap<RM>(&self, other: RM) -> bool where V: PartialEq, RM: Borrow<Self>` | | O(n log n) |
| `pub fn is_proper_submap<RM>(&self, other: RM) -> bool where V: PartialEq, RM: Borrow<Self>` | | O(n log n) |

The docs of `get_prev`/`get_next` call them "closest smaller/larger" and wrongly mention a
mutable reference; the observed (and imbl-documented) semantics are inclusive:

| key | get_prev | get_next |
|---|---|---|
| 5 | None | (10,"a") |
| 10 | (10,"a") | (10,"a") |
| 15 | (10,"a") | (20,"b") |
| 30 | (30,"c") | (30,"c") |
| 35 | (30,"c") | None |

`get_min`/`get_max` on `om` → `(10,"a")`/`(30,"c")`; on empty → `None`.

### `range` observations (both crates unless noted)
- `range(15..30)` → `[(20,"b")]`; `range(..=20).rev()` → `[(20,"b"),(10,"a")]` (double-ended).
- Empty or inverted ranges yield nothing and do **not** panic: `range(30..10)`, `range(20..20)`,
  `range((Excluded(10), Excluded(10)))` → `[]` (std BTreeMap would panic on the inverted and the
  equal-excluded forms).
- im 15.1 returns the full-map `Iter` type, whose `ExactSizeIterator::len()` and `size_hint()`
  report the **whole map's** length, not the range's: `om.range(15..30).len()` → 3 although it
  yields one item; `size_hint()` → `(3, Some(3))`. imbl 4.0 removed `ExactSizeIterator` for
  ranges (returns `RangedIter`; observed `size_hint` `(0, Some(3))`). A compatible
  implementation should keep `len()` callable on the range iterator (im code may call it) but
  is free to report the correct count; record this as an intentional bug fix.

## Mutation — `impl<K, V> OrdMap<K, V> where K: Ord + Clone, V: Clone`

| signature | behaviour | time |
|---|---|---|
| `pub fn get_mut<BK>(&mut self, key: &BK) -> Option<&mut V>` | | O(log n) |
| `pub fn get_key_value_mut<Q>(&mut self, key: &Q) -> Option<(&K, &mut V)>` [imbl] | | O(log n) |
| `pub fn get_prev_mut<BK>(&mut self, key: &BK) -> Option<(&K, &mut V)>` | inclusive, like `get_prev` | not stated |
| `pub fn get_next_mut<BK>(&mut self, key: &BK) -> Option<(&K, &mut V)>` | inclusive, like `get_next` | not stated |
| `pub fn insert(&mut self, key: K, value: V) -> Option<V>` | returns previous value; an existing equal key is **replaced by the new key object** too (observed) | O(log n) |
| `pub fn remove<BK>(&mut self, k: &BK) -> Option<V>` | | O(log n) |
| `pub fn remove_with_key<BK>(&mut self, k: &BK) -> Option<(K, V)>` | | O(log n) |
| `pub fn entry(&mut self, key: K) -> Entry<'_, K, V>` | as HashMap's Entry (ordmap-2.md) | O(log n) |

Observed: `insert(1,2)` on `{1:1}` → `Some(1)`; `insert(3,3)` → `None`; result `{1:2, 3:3}`.
`remove_with_key(&1)` → `Some((1,1))`, again → `None`. `get_prev_mut(&25)` edits key 20,
`get_next_mut(&25)` edits key 30.

There is **no `retain`** on OrdMap in im 15.1 or imbl 7 (compile error observed).

Method count (distinct inherent names on docs.rs): im-rc 63, im 61, imbl 62.
