# OrdMap — part 2: persistent ops, splitting, diff, entry, traits

## Persistent operations — `impl<K, V> OrdMap<K, V> where K: Ord + Clone, V: Clone`

| signature | behaviour |
|---|---|
| `pub fn update(&self, key: K, value: V) -> Self` | persistent insert |
| `pub fn update_with<F>(self, k: K, v: V, f: F) -> Self where F: FnOnce(V, V) -> V` | **takes `self` by value** (HashMap's takes `&self`); `f(old, new)` when present |
| `pub fn update_with_key<F>(self, k: K, v: V, f: F) -> Self where F: FnOnce(&K, V, V) -> V` | by value |
| `pub fn update_lookup_with_key<F>(self, k: K, v: V, f: F) -> (Option<V>, Self) where F: FnOnce(&K, &V, V) -> V` | by value; returns previous value |
| `pub fn alter<F>(&self, f: F, k: K) -> Self where F: FnOnce(Option<V>) -> Option<V>` | as HashMap |
| `pub fn without<BK>(&self, k: &BK) -> Self` | |
| `pub fn extract<BK>(&self, k: &BK) -> Option<(V, Self)>` | |
| `pub fn extract_with_key<BK>(&self, k: &BK) -> Option<(K, V, Self)>` | |

Observed: `{1:"old"}.update_with(1, "new", f)` calls `f("old", "new")`; with absent key 2 →
`{1:"old", 2:"new"}` without calling `f`. `update_lookup_with_key(1, 5, |k,o,n| k*1000+o*10+n)`
on `{1:10}` → `(Some(10), {1: 1105})`; absent → `(None, {1:10, 2:5})`.
`alter(|v| Some(7), 2)` on `{1:1}` → `{1:1, 2:7}`; `alter(|_| None, 1)` → `{}`.
`extract(&1)` on `{1:1,2:2}` → `Some((1, {2:2}))`; absent → `None`.
`extract_with_key(&2)` → `Some((2, 2, {1:1}))`. `without(&9)` on `{1:1}` → `{1:1}`.

## Combinations

Same names and closure shapes as HashMap (`union`, `union_with`, `union_with_key`, `unions`,
`unions_with`, `unions_with_key`, `difference`(alias), `symmetric_difference`,
`difference_with`(alias), `symmetric_difference_with`, `difference_with_key`(alias),
`symmetric_difference_with_key`, `relative_complement`, `intersection`, `intersection_with`,
`intersection_with_key`), all taking `self` and `other: Self` by value; `unions*` have no
`S: Default` bound. Intersection variants:
- `pub fn intersection_with<B, C, F>(self, other: OrdMap<K, B>, f: F) -> OrdMap<K, C> where B: Clone, C: Clone, F: FnMut(V, B) -> C`
- `pub fn intersection_with_key<B, C, F>(self, other: OrdMap<K, B>, f: F) -> OrdMap<K, C> where B: Clone, C: Clone, F: FnMut(&K, V, B) -> C`
  (imbl adds pointer-kind generics `P2, P3`, so callers often need a type annotation.)

Observed with `m1 = {1:1, 3:4}`, `m2 = {2:2, 3:5}`: `difference` = `symmetric_difference` →
`{1:1, 2:2}`; `relative_complement` → `{1:1}`; `intersection` → `{3:4}`;
`intersection_with(|a,b| (a,b))` → `{3:(4,5)}`; `symmetric_difference_with(|_,_| None)` →
`{1:1, 2:2}`; `symmetric_difference_with_key(|k,a,b| Some(k*100+a*10+b))` → `{1:1, 2:2, 3:345}`.
Value-priority rules for `union` differ between im and imbl: see `set-algebra.md`.

## Splitting and slicing (same impl block)

| signature | behaviour |
|---|---|
| `pub fn split<BK>(&self, split: &BK) -> (Self, Self)` | keys `< split` and keys `> split`; an entry equal to `split` is dropped |
| `pub fn split_lookup<BK>(&self, split: &BK) -> (Self, Option<V>, Self)` | as split, plus the dropped value |
| `pub fn take(&self, n: usize) -> Self` | the `n` smallest entries (all if `n ≥ len`) |
| `pub fn skip(&self, n: usize) -> Self` | all but the `n` smallest (empty if `n ≥ len`) |
| `pub fn without_min(&self) -> (Option<V>, Self)` | |
| `pub fn without_min_with_key(&self) -> (Option<(K, V)>, Self)` | |
| `pub fn without_max(&self) -> (Option<V>, Self)` | |
| `pub fn without_max_with_key(&self) -> (Option<(K, V)>, Self)` | |

Observed on `om`: `split(&20)` → `({10:"a"}, {30:"c"})`; `split_lookup(&20)` →
`({10:"a"}, Some("b"), {30:"c"})`; `split_lookup(&25)` → `({10:"a",20:"b"}, None, {30:"c"})`;
`take(2)` → `{10,20}`, `skip(2)` → `{30}`, `take(9)` → all, `skip(9)` → `{}`;
`without_min()` → `(Some("a"), {20,30})`; `without_max_with_key()` → `(Some((30,"c")), {10,20})`;
`without_min()` on empty → `(None, {})`. No panics for out-of-range counts.

## Diff

`pub enum DiffItem<'a, K, V> { Add(&'a K, &'a V), Update { old: (&'a K, &'a V), new: (&'a K, &'a V) }, Remove(&'a K, &'a V) }`
— Debug, PartialEq, Eq. `DiffIter<'a, K, V>`: Iterator<Item = DiffItem<'a, K, V>> (imbl:
`DiffIter<'a, 'b, K, V, P>` with separate lifetimes).

`self.diff(&other)` yields, in ascending key order, the edits that turn `self` into `other`:
`Add` for keys only in other, `Remove` for keys only in self, `Update` for keys in both whose
values differ (`V: PartialEq` required by the iterator impl). Equal entries produce nothing.
Docs: skips structure shared between the two maps, so diffing a map against a lightly edited
clone is cheap.
Observed: `om.diff(&ordmap!{10=>"a", 20=>"B", 40=>"d"})` →
`Update { old: (20, "b"), new: (20, "B") }`, `Remove(30, "c")`, `Add(40, "d")` (exact Debug
text). imbl 7.0.2 changelog: fixed diff dropping differences right after shared runs.

## Entry

`pub enum Entry<'a, K, V> where K: Ord + Clone, V: Clone { Occupied(OccupiedEntry<'a, K, V>), Vacant(VacantEntry<'a, K, V>) }`
with exactly the same methods as HashMap's Entry/OccupiedEntry/VacantEntry (`or_insert`,
`or_insert_with`, `or_default`, `key`, `and_modify`; `key`, `remove_entry`, `get`, `get_mut`,
`into_mut`, `insert`, `remove`; `key`, `into_key`, `insert`). Observed: starting `{1:1}`,
`*entry(2).or_insert(20) += 1`, `entry(1).and_modify(+100).or_insert(0)`,
`entry(3).and_modify(+100).or_default()` → `{1:101, 2:21, 3:0}`. Occupied on `{1:1,2:2}` key 1:
`insert(5)` → 1, then `get()` → 5, `key()` → 1, `remove_entry()` → `(1,5)`; map `{2:2}`.

## Iterators

| type | Item | traits |
|---|---|---|
| `ordmap::Iter<'a, K, V>` | `(&'a K, &'a V)` | Iterator, DoubleEndedIterator, ExactSizeIterator (imbl + Clone) |
| `ordmap::Keys<'a, K, V>` / `Values<'a, K, V>` | `&'a K` / `&'a V` | Iterator, DoubleEndedIterator, ExactSizeIterator |
| `ordmap::ConsumingIter<A>` (A = `(K, V)`; imbl `ConsumingIter<K, V, P>`) | `(K, V)` | Iterator, DoubleEndedIterator, ExactSizeIterator (imbl + Clone) |
| `ordmap::RangedIter` [imbl, returned by `range`] | `(&K, &V)` | Iterator, DoubleEndedIterator, Clone, Debug |

There is no `iter_mut` on OrdMap. Not `FusedIterator` in im docs.

## Trait implementations (im 15.1)

- `Clone` (O(1), no bounds), `Default`, `AsRef<OrdMap<K, V>>`.
- `Debug where K: Ord + Debug, V: Debug` — `{1: "a", 2: "b"}` ascending; `{}`; `{:#?}` multi-line
  like `BTreeMap`.
- `PartialEq where K: Ord + PartialEq, V: PartialEq` (stable), `Eq where K: Ord + Eq, V: Eq`,
  `PartialOrd where K: Ord, V: PartialOrd`, `Ord where K: Ord, V: Ord`,
  `Hash where K: Ord + Hash, V: Hash` — see `ordering-and-equality.md` (equality can be
  short-circuited by shared structure).
- `Index<&BK>` (Output V; `BK: Ord + ?Sized, K: Ord + Borrow<BK>`) — missing key panics
  `"OrdMap::index: invalid key"`. `IndexMut<&BK>` (adds Clone bounds) — missing key panics with
  the **same** text `"OrdMap::index: invalid key"`.
- `Add` for `OrdMap<K, V>` and `&OrdMap<K, V>` = union; `Sum` = union of all.
- `Extend<(RK, RV)> where K: Ord + Clone + From<RK>, V: Clone + From<RV>`;
  `FromIterator<(RK, RV)>` with the same conversion bounds (later duplicates win).
- `IntoIterator` for `OrdMap<K, V>` (ConsumingIter, Item `(K, V)`) and `&'a OrdMap<K, V>` (Iter).
- `From`: `Vec<(RK, RV)>`, `&Vec<(RK, RV)>`, `&[(RK, RV)]`, `BTreeMap<RK, RV>`, `&BTreeMap<RK, RV>`,
  `std::collections::HashMap<RK, RV>`, `&std HashMap<RK, RV>`, im `HashMap<K, V, S>` and `&` of it,
  `From<&OrdMap<&K, &V>> for OrdMap<OK, OV>`. The by-value forms convert with `K: From<RK>`; the
  by-reference forms go through `RK: ToOwned<Owned = OK>`, `K: From<OK>`.
- Feature impls: Serialize as map / Deserialize from map (last duplicate wins; observed error text
  for a JSON array input: `invalid type: sequence, expected a sequence`); Arbitrary; quickcheck;
  bincode (imbl).

Pool type [im-rc `pool`]: `OrdMapPool<K, V>`: `new(size)`, `fill`, `pool_size`, Clone, Default.
