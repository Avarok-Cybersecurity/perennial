# HashMap — part 2: Entry API, iterators, trait impls

## Entry API (module `hashmap`)

```
pub enum Entry<'a, K, V, S> where K: Hash + Eq + Clone, V: Clone, S: BuildHasher {
    Occupied(OccupiedEntry<'a, K, V, S>),
    Vacant(VacantEntry<'a, K, V, S>),
}
```
(imbl adds a trailing `P` parameter to all three types.) Docs note: the key is hashed once
when the entry is created; entry operations never rehash.

`impl<'a, K, V, S> Entry<'a, K, V, S> where K: 'a + Hash + Eq + Clone, V: 'a + Clone, S: 'a + BuildHasher`
- `pub fn or_insert(self, default: V) -> &'a mut V`
- `pub fn or_insert_with<F>(self, default: F) -> &'a mut V where F: FnOnce() -> V`
- `pub fn or_default(self) -> &'a mut V where V: Default`
- `pub fn key(&self) -> &K` — for Occupied the stored key, for Vacant the key passed to `entry`.
- `pub fn and_modify<F>(self, f: F) -> Self where F: FnOnce(&mut V)` — runs `f` only if occupied.

`pub struct OccupiedEntry<'a, K, V, S>` (same bounds):
- `pub fn key(&self) -> &K`
- `pub fn get(&self) -> &V`, `pub fn get_mut(&mut self) -> &mut V`
- `pub fn into_mut(self) -> &'a mut V`
- `pub fn insert(&mut self, value: V) -> V` — overwrite, return old value (key unchanged)
- `pub fn remove(self) -> V`, `pub fn remove_entry(self) -> (K, V)`

`pub struct VacantEntry<'a, K, V, S>`:
- `pub fn key(&self) -> &K`, `pub fn into_key(self) -> K`
- `pub fn insert(self, value: V) -> &'a mut V`

Observed (same results for OrdMap entries): `*m.entry(1).or_insert_with(|| 0) += 1` on `{1:1}`
→ value 2; `m.entry(9).key()` → `9` and does not insert (len stays 1). Entry types implement no
Debug in im 15.1.

## Iterator types

| type | Item | traits (im 15.1) |
|---|---|---|
| `hashmap::Iter<'a, K, V>` | `(&'a K, &'a V)` | Iterator, ExactSizeIterator, FusedIterator (imbl + Clone) |
| `hashmap::IterMut<'a, K, V>` | `(&'a K, &'a mut V)` | Iterator, ExactSizeIterator, FusedIterator |
| `hashmap::Keys<'a, K, V>` | `&'a K` | Iterator, ExactSizeIterator, FusedIterator |
| `hashmap::Values<'a, K, V>` | `&'a V` | Iterator, ExactSizeIterator, FusedIterator |
| `hashmap::ConsumingIter<A>` (A = `(K, V)`) | `(K, V)` | Iterator, ExactSizeIterator, FusedIterator (imbl 7.0.2 + Clone) |

None are double-ended. `size_hint` is exact (observed: 10-entry map after one `next()` →
`(9, Some(9))`). All of `iter`, `keys`, `values`, `iter_mut`, `into_iter` visit entries in the
same order for a given map (observed: `into_iter` order == `iter` order; a clone iterates in the
same order). In im the `ConsumingIter` struct is declared `ConsumingIter<A: HashValue>` with an
internal bound leaking into the docs; a reimplementation only needs it usable as the
`IntoIter` type.

## Trait implementations (im 15.1)

- `Clone where K: Clone, V: Clone` — O(1) (shares structure; also shares the hasher).
- `Default where S: BuildHasher + Default`.
- `Debug` — map format `{k: v, k: v}` in **iteration (hash) order**, e.g. observed
  `{3: 30, 11: 110, 8: 80, ...}`; empty `{}`. On stable Rust the bound is
  `K: Hash + Eq + Debug, V: Debug, S: BuildHasher` (docs.rs shows two impls gated on a
  nightly-only `has_specialisation` cfg, one requiring `K: Ord` — on stable only the general one
  exists, and output is not sorted). imbl: `K: Debug, V: Debug`.
- `PartialEq where K: Hash + Eq, V: PartialEq, S: BuildHasher`; `Eq where V: Eq`. Content
  equality independent of hasher instance. Details and the NaN behaviour in
  `ordering-and-equality.md`. imbl: `PartialEq<GenericHashMap<K, V, S2, P2>>` — may compare maps
  with different hasher types (observed true for equal contents).
- `PartialOrd`/`Ord` [im only] (`K: Hash + Eq + Clone + Ord`, `V: Ord + Clone`, `S: BuildHasher`)
  — lexicographic over **iteration order**, so hasher-dependent. Removed in imbl 2.0.
- `Hash` [im only] (`K: Hash + Eq, V: Hash, S: BuildHasher`) — hashes entries in iteration
  order; equal maps with different hasher instances hash differently. Removed in imbl 2.0.
- `Index<&BK>` (Output = V) where `BK: Hash + Eq + ?Sized, K: Hash + Eq + Borrow<BK>` — panics
  on a missing key with `"HashMap::index: invalid key"`.
- `IndexMut<&BK>` (adds `K: Clone, V: Clone`) — missing key panics
  `"HashMap::index_mut: invalid key"`.
- `Add for HashMap<K, V, S>` and `Add for &HashMap<K, V, S>` (Output = HashMap) — `union`.
  Observed `{1:"self"} + {1:"other"}` → `{1: "self"}` (equal sizes; see set-algebra.md).
- `Sum where S: BuildHasher + Default` — unions all maps. Observed `[{1:"a"},{1:"b"}]` → `{1:"a"}`.
- `Extend<(RK, RV)> where K: Hash + Eq + Clone + From<RK>, V: Clone + From<RV>` — inserts each,
  converting key/value with `From` (later items overwrite).
- `FromIterator<(K, V)> where S: BuildHasher + Default` — later duplicates overwrite earlier
  (observed `from(vec![(1,"a"),(1,"b")])` → `{1: "b"}`).
- `IntoIterator for HashMap` (Item `(K, V)`, IntoIter `ConsumingIter<(K, V)>`) and
  `for &'a HashMap` (Item `(&'a K, &'a V)`, IntoIter `Iter`). No `&mut` impl.
- `AsRef<HashMap<K, V, S>>` for itself.
- `From` conversions (all with `S: BuildHasher + Default` on the target):
  `From<Vec<(K, V)>>`, `From<&Vec<(K, V)>>`, `From<&[(K, V)]>`,
  `From<BTreeMap<K, V>>`, `From<&BTreeMap<K, V>>`,
  `From<std::collections::HashMap<K, V>>`, `From<&std::collections::HashMap<K, V>>`,
  `From<&HashMap<&K, &V, SA>> for HashMap<OK, OV, SB>` (owning copy of a map of references, via
  `ToOwned`), plus into `OrdMap<K, V>`: `From<HashMap<K, V, S>>` and `From<&HashMap<K, V, S>>`
  (requires `K: Ord`). imbl adds no array impl for maps.
- Feature impls: `Serialize` as a map (`K: Serialize + Hash + Eq + Clone`), `Deserialize` from a
  map (duplicate keys: last wins); `Arbitrary<'a>`; quickcheck `Arbitrary` (im, imbl); imbl
  bincode `Encode`/`Decode`.
- Auto traits: im-rc `!Send`/`!Sync`; im/imbl thread-safe when contents are.

## Iteration-order contract (summary; full detail in hashing.md)

1. Order is not insertion order and not sorted.
2. For one map value, every iteration yields the same order; a clone yields the same order.
3. Two maps with the same hasher instance (e.g. via `new_from`) and the same keys iterate in the
   same order regardless of insertion order (observed), except possibly among keys whose full
   hashes collide, which keep insertion order (observed with a constant hasher).
4. Maps built by separate `new()` calls have different `RandomState`s and different orders.
