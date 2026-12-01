# HashMap — part 1: type and inherent methods

`pub struct HashMap<K, V, S = RandomState>` (im/im-rc, module `hashmap`, root re-export).
imbl: `GenericHashMap<K, V, S, P: SharedPointerKind>` and `type HashMap<K, V>` (RandomState,
default pointer). `RandomState` is `std::collections::hash_map::RandomState`.

Purpose: an unordered persistent map based on a hash array mapped trie. Operations are
documented as O(log n) with a large logarithm base ("nearly O(1)"). Iteration order is
unspecified but deterministic for a given hasher instance and key set (see `hashing.md`).

## Constructors and hasher access

| signature | impl block | behaviour |
|---|---|---|
| `pub fn new() -> Self` | `impl<K, V> HashMap<K, V, RandomState>` | empty map with a fresh `RandomState` |
| `pub fn with_pool(pool: &HashMapPool<K, V>) -> Self` | same, im-rc `pool` feature | |
| `pub fn unit(k: K, v: V) -> HashMap<K, V>` | `impl<K, V> HashMap<K, V, RandomState> where K: Hash + Eq + Clone, V: Clone` | one mapping |
| `pub fn with_hasher<RS>(hasher: RS) -> Self where Rc<S>: From<RS>` | `impl<K, V, S> HashMap<K, V, S>` | empty map using that hasher builder; accepts `S` or `Rc<S>` (im: `Arc<S>`) |
| `pub fn with_pool_hasher<RS>(pool: &HashMapPool<K, V>, hasher: RS) -> Self where Rc<S>: From<RS>` | im-rc | |
| `pub fn hasher(&self) -> &Rc<S>` | same | im-rc `&Rc<S>`, im `&Arc<S>`, imbl `&S` |
| `pub fn new_from<K1, V1>(&self) -> HashMap<K1, V1, S> where K1: Hash + Eq + Clone, V1: Clone` | same | empty map sharing this map's hasher instance |
| `pub fn pool(&self) -> &HashMapPool<K, V>` | im-rc | |

imbl: `pub fn with_hasher(hasher: S) -> Self` (takes `S` directly), `hasher(&self) -> &S`,
`unit` returns `GenericHashMap<K, V, RandomState, P>`. imbl 6.0 requires `S: Clone` for
`BuildHasher` users ("BuildHasher is now required to be Clone").

## Queries — `impl<K, V, S> HashMap<K, V, S>` (some with `K: Hash + Eq, S: BuildHasher`)

| signature | behaviour | time |
|---|---|---|
| `pub fn is_empty(&self) -> bool` | | O(1) |
| `pub fn len(&self) -> usize` | | O(1) |
| `pub fn ptr_eq(&self, other: &Self) -> bool` | same map or same root; observed: clone → true; two empty `new()` maps → false (imbl: true) | O(1) |
| `pub fn iter(&self) -> Iter<'_, K, V>` | `(&K, &V)` pairs | |
| `pub fn keys(&self) -> Keys<'_, K, V>` | | |
| `pub fn values(&self) -> Values<'_, K, V>` | | |
| `pub fn clear(&mut self)` | drop all entries | O(n) |
| `pub fn get<BK>(&self, key: &BK) -> Option<&V> where BK: Hash + Eq + ?Sized, K: Borrow<BK>` | | O(log n) |
| `pub fn get_key_value<BK>(&self, key: &BK) -> Option<(&K, &V)>` (same bounds) | stored key + value | O(log n) |
| `pub fn contains_key<BK>(&self, k: &BK) -> bool` (same bounds) | | O(log n) |
| `pub fn is_submap_by<B, RM, F>(&self, other: RM, cmp: F) -> bool where F: FnMut(&V, &B) -> bool, RM: Borrow<HashMap<K, B, S>>` | every key of self is in other and `cmp(self_v, other_v)` holds | O(n log n) |
| `pub fn is_proper_submap_by<B, RM, F>(&self, other: RM, cmp: F) -> bool` (same bounds) | submap and `self.len() < other.len()` | O(n log n) |
| `pub fn is_submap<RM>(&self, other: RM) -> bool where V: PartialEq, RM: Borrow<Self>` | values compared with `==` | O(n log n) |
| `pub fn is_proper_submap<RM>(&self, other: RM) -> bool where V: PartialEq, RM: Borrow<Self>` | | O(n log n) |

Observed: `{1:1}.is_submap({1:1,2:2})` → true; `{1:1}.is_submap({1:2})` → false;
`{1:1}.is_proper_submap({1:1})` → false; `{1:1}.is_submap_by({1:"x"}, |a,b| *a==1 && *b=="x")`
→ true. imbl: lookups use `Q: Hash + Equivalent<K> + ?Sized` (the `equivalent` crate) instead
of `Borrow`; submap fns gain a `P2: SharedPointerKind` generic.

## Mutation — `impl<K, V, S> HashMap<K, V, S> where K: Hash + Eq + Clone, V: Clone, S: BuildHasher`

| signature | behaviour | time |
|---|---|---|
| `pub fn iter_mut(&mut self) -> IterMut<'_, K, V>` | `(&K, &mut V)`; CoW | |
| `pub fn get_mut<BK>(&mut self, key: &BK) -> Option<&mut V>` | | O(log n) |
| `pub fn get_key_value_mut<Q>(&mut self, key: &Q) -> Option<(&K, &mut V)>` [imbl] | | O(log n) |
| `pub fn insert(&mut self, k: K, v: V) -> Option<V>` | returns previous value; on an existing key **both key and value are replaced** by the new ones (observed with keys that compare equal but are distinguishable) | O(log n) |
| `pub fn remove<BK>(&mut self, k: &BK) -> Option<V>` | | O(log n) |
| `pub fn remove_with_key<BK>(&mut self, k: &BK) -> Option<(K, V)>` | | O(log n) |
| `pub fn entry(&mut self, key: K) -> Entry<'_, K, V, S>` | see hashmap-2.md | O(log n) |
| `pub fn retain<F>(&mut self, f: F) where F: FnMut(&K, &V) -> bool` | keep entries where `f` true | O(n log n) |

Observed: `remove(&123)` on `{123:"123",456:"456"}` → `Some("123")`; missing → `None`.

## Persistent operations (same impl block; return a new map, receiver untouched)

| signature | behaviour |
|---|---|
| `pub fn update(&self, k: K, v: V) -> Self` | insert, overwriting |
| `pub fn update_with<F>(&self, k: K, v: V, f: F) -> Self where F: FnOnce(V, V) -> V` | if key present store `f(old, new)`, else `v` |
| `pub fn update_with_key<F>(&self, k: K, v: V, f: F) -> Self where F: FnOnce(&K, V, V) -> V` | `f(key, old, new)` |
| `pub fn update_lookup_with_key<F>(&self, k: K, v: V, f: F) -> (Option<V>, Self) where F: FnOnce(&K, &V, V) -> V` | returns the previous value (clone) and the new map; `f(key, &old, new)` only when present |
| `pub fn alter<F>(&self, f: F, k: K) -> Self where F: FnOnce(Option<V>) -> Option<V>` | `f(current)`: `Some(x)` stores x, `None` removes (note argument order: closure first) |
| `pub fn without<BK>(&self, k: &BK) -> Self` | copy minus key (unchanged copy if absent) |
| `pub fn extract<BK>(&self, k: &BK) -> Option<(V, Self)>` | `None` if absent |
| `pub fn extract_with_key<BK>(&self, k: &BK) -> Option<(K, V, Self)>` | |

All O(log n). Observed: `{1:10}.update_with(1, 3, |old,new| old*100+new)` → `{1: 1003}`;
`update_with_key(1, 3, |k,o,n| k*1000+o*10+n)` → `{1: 1103}`;
`update_lookup_with_key(1, 5, |k,o,n| k*1000+o*10+n)` on `{1:10}` → `(Some(10), {1: 1105})`;
absent key 2 → `(None, {1:10, 2:5})` and `f` not called. `alter(|v| v.map(|x| x+1), 1)` →
`{1: 11}`; `alter(|_| None, 1)` → `{}`; `alter(|v| v.or(Some(0)), 2)` → `{1:10, 2:0}`.
`extract(&1)` on `{1:1}` → `Some((1, {}))`; `extract(&2)` → `None`.

## Set-like combinations (consume both maps; same impl block)

Signatures (semantics and the surprising points are in `set-algebra.md`):
- `pub fn union(self, other: Self) -> Self`
- `pub fn union_with<F>(self, other: Self, f: F) -> Self where F: FnMut(V, V) -> V`
- `pub fn union_with_key<F>(self, other: Self, f: F) -> Self where F: FnMut(&K, V, V) -> V`
- `pub fn unions<I>(i: I) -> Self where S: Default, I: IntoIterator<Item = Self>`
- `pub fn unions_with<I, F>(i: I, f: F) -> Self where S: Default, I: IntoIterator<Item = Self>, F: Fn(V, V) -> V`
- `pub fn unions_with_key<I, F>(i: I, f: F) -> Self where S: Default, I: IntoIterator<Item = Self>, F: Fn(&K, V, V) -> V`
- `pub fn difference(self, other: Self) -> Self` (alias of symmetric_difference; imbl: deprecated)
- `pub fn symmetric_difference(self, other: Self) -> Self`
- `pub fn difference_with<F>(self, other: Self, f: F) -> Self where F: FnMut(V, V) -> Option<V>` (alias)
- `pub fn symmetric_difference_with<F>(self, other: Self, f: F) -> Self where F: FnMut(V, V) -> Option<V>`
- `pub fn difference_with_key<F>(self, other: Self, f: F) -> Self where F: FnMut(&K, V, V) -> Option<V>` (alias)
- `pub fn symmetric_difference_with_key<F>(self, other: Self, f: F) -> Self where F: FnMut(&K, V, V) -> Option<V>`
- `pub fn relative_complement(self, other: Self) -> Self` — docs: O(m log n), m = other's size
- `pub fn intersection(self, other: Self) -> Self`
- `pub fn intersection_with<B, C, F>(self, other: HashMap<K, B, S>, f: F) -> HashMap<K, C, S> where B: Clone, C: Clone, F: FnMut(V, B) -> C`
- `pub fn intersection_with_key<B, C, F>(self, other: HashMap<K, B, S>, f: F) -> HashMap<K, C, S> where B: Clone, C: Clone, F: FnMut(&K, V, B) -> C`

All documented O(n log n) except `relative_complement`. Observed:
`{1:1,2:2}.intersection_with_key({2:3,3:4}, |k,a,b| k*100+a*10+b)` → `{2: 223}`.

Method count (distinct inherent method names on docs.rs): im-rc 53 (incl. 3 pool fns), im 50,
imbl 51 (adds `get_key_value_mut`, no pool fns).
