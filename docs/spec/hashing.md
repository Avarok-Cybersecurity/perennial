# Hashing: hasher parameter, iteration order, Hash/Eq of hash collections

## Hasher type

- `HashMap<K, V, S = RandomState>` and `HashSet<A, S = RandomState>` in im/im-rc;
  `RandomState` is `std::collections::hash_map::RandomState`. imbl's aliases fix
  `S = RandomState`; use `GenericHashMap<K, V, S, P>` / `GenericHashSet<A, S, P>` for others.
- `S: BuildHasher` is required for lookups and mutation; `S: BuildHasher + Default` for
  `Default`, `FromIterator`, `From<..>`, `Sum`, `unions*`, Deserialize, Arbitrary.
  imbl ≥6 also requires `S: Clone` in places ("BuildHasher is now required to be Clone").
- The map stores its builder behind the shared pointer: im-rc `Rc<S>`, im `Arc<S>`
  (`hasher()` returns `&Rc<S>`/`&Arc<S>`; `with_hasher` accepts anything convertible into it,
  e.g. `S` or an existing `Rc<S>`). imbl stores `S` and returns `&S`.
- `new()` creates a **fresh `RandomState` per map** (observed: two `HashMap::new()` maps hash the
  same input differently). `clone()` and `new_from()` share the builder.
- The builder is used for every key hash; maps work with any deterministic or even constant
  hasher (observed: a hasher that always returns 42 gives correct get/insert/remove on 50 keys;
  all keys then collide).

## Iteration order

1. Unspecified: not insertion order, not sorted (observed for keys 0..12:
   `[3, 11, 8, 7, 6, 1, 9, 2, 5, 0, 10, 4]` in one run).
2. Stable for a given map value: repeated iteration, `keys()`, `values()`, `iter_mut()`,
   `into_iter()`, `Debug` output and serialisation all use the same order; a clone has the same
   order (observed).
3. Determined by the hash values, not by insertion history: with a deterministic hasher,
   inserting 0..10 ascending or descending gave the same order (observed `[0, 9, 8, ..., 1]` with
   a byte-mixing test hasher in both im-rc and imbl). A reimplementation is not required to
   reproduce that particular order — only properties 1–5 here are contractual.
4. Keys whose full 64-bit hashes are equal keep **insertion order** among themselves (observed
   with a constant hasher: ascending insertion iterated ascending, descending insertion iterated
   descending).
5. Two maps with different `RandomState` instances generally iterate in different orders.

## Equality across hasher instances

- `PartialEq` compares contents: maps with the same entries are equal even when built with
  different `RandomState`s and insertion orders (observed true for keys 0..12 forward vs reverse,
  im-rc, im, imbl). Requires the same `S` *type* in im (`impl PartialEq for HashMap<K, V, S>`);
  imbl allows different hasher and pointer types (`PartialEq<GenericHashMap<K, V, S2, P2>>`,
  observed true between a `RandomState` map and a custom-hasher map).
- Set operations (`union`, `intersection`, ...) between maps with different hasher instances
  produce correct contents (observed: union of 0..10 and 5..15 → 15 correct entries). The result
  carries the hasher of whichever operand the implementation kept (im: the larger one).

## `Hash` for HashMap / HashSet (im/im-rc only; removed in imbl 2.0)

- Bounds: map `K: Hash + Eq, V: Hash, S: BuildHasher`; set `A: Hash + Eq, S: BuildHasher + Default`.
- Behaviour (observed): feeds each entry, in the map's own iteration order, into the outer
  hasher — exactly equivalent to hashing `k` then `v` for every `(k, v)` of `iter()`; no length
  prefix.
- Consequence: **equal maps can hash differently**. Observed: two equal 12-entry maps built with
  different `RandomState` instances produced different `DefaultHasher` digests (both for HashMap
  and HashSet), while maps sharing a hasher instance (via `new_from`) hash equally regardless of
  insertion order. This violates the `Hash`/`Eq` consistency rule; the defect is the reason imbl
  removed the impl. A reimplementation that wants im source compatibility must provide `Hash`;
  making it order-independent (e.g. combining per-entry hashes commutatively) would fix the
  defect while keeping the API.

## `PartialOrd`/`Ord` for HashMap / HashSet (im only)

Lexicographic comparison of the two iteration sequences (observed: agreed with
`a.iter().cmp(b.iter())` in 200/200 random trials; agreed with a sorted comparison only ~55–65%
of the time). Since iteration order depends on each map's hasher, two *equal* maps with
different hashers can compare `Less` or `Greater` (observed both). `partial_cmp` agrees with
`cmp`. imbl removed these impls.

## Debug

Printed in iteration order (`{k: v, ...}` / `{a, b, ...}`), not sorted, on stable Rust.
