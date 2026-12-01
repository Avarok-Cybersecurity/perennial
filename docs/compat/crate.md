# Compatibility: crate-level items

Spec: `docs/spec/00-overview.md` §2–§4, `docs/spec/macros-and-iter.md`. Legend and `01:`
labels: [../COMPAT.md](../COMPAT.md). Rows here cover macros, modules, `iter::unfold`,
`shared_ptr`, the `Generic*` structs, proptest strategies, Cargo features and the pool types.

## Macros (exported at the root, also documented under their modules)

| item | im 15.1 | imbl 7 | perennial | status | test |
|---|---|---|---|---|---|
| `vector![]` | arms: empty, list, list with trailing comma | as im (builds the alias type) | as im | same | `tests/compat_crate.rs::vector_macro` |
| `hashmap!{k => v, ...}` | trailing comma allowed; later duplicate keys overwrite; default hasher | as im | as im | same | `tests/compat_crate.rs::hashmap_macro` |
| `hashset![]` | trailing comma allowed | as im | as im | same | `tests/compat_crate.rs::hashset_macro` |
| `ordmap!{k => v, ...}` | no trailing-comma arm in docs; empty form needs a type annotation | as im | as im | same | `tests/compat_crate.rs::ordmap_macro` |
| `ordset![]` | no trailing-comma arm in docs | as im | as im | same | `tests/compat_crate.rs::ordset_macro` |
| `get_in![target, k1 => k2 => ...]` | `Option<&T>` over nested Vector/OrdMap/HashMap; `None` on any missing step; map steps are `&key`, vector steps `usize` | as im | as im | same | `tests/compat_crate.rs::get_in_macro` |
| `update_in![target, k1 => ... , value]` | persistent `update` per level; final map step inserts a missing key (docs say panic); a missing intermediate step panics `update_in! macro: key not found in target` (observed black-box in im-rc; the spec's index_mut text holds only for the final vector index); recursive arms call the macro by its bare name, so a multi-step `im_rc::update_in!`/`get_in!` needs the macro imported | as im | as im (observed behaviour, not the docs sentence); multi-step calls also work through the full path | same | `tests/compat_crate.rs::update_in_macro` |

## Modules and root re-exports

| item | im 15.1 | imbl 7 | perennial | status | test |
|---|---|---|---|---|---|
| root re-exports `HashMap`, `HashSet`, `OrdMap`, `OrdSet`, `Vector` | structs | aliases | aliases (01:generic) | same | `tests/compat_crate.rs::root_reexports` |
| `hashmap` module (`HashMap`, `Entry`, `OccupiedEntry`, `VacantEntry`, `Iter`, `IterMut`, `Keys`, `Values`, `ConsumingIter`, `HashMapPool`) | yes; pool type im-rc only | no pool type | as im; pool type behind feature `pool` | same | `tests/compat_crate.rs::hashmap_module` |
| `hashset` module (`HashSet`, `Iter`, `ConsumingIter`, `HashSetPool`) | yes | no pool type | as im | same | `tests/compat_crate.rs::hashset_module` |
| `ordmap` module (`OrdMap`, `Entry`, `OccupiedEntry`, `VacantEntry`, `Iter`, `Keys`, `Values`, `ConsumingIter`, `DiffIter`, `DiffItem`, `RangedIter`, `NodeDiffIter`, `NodeDiffItem`, `OrdMapPool`) | yes | no pool, no node-diff re-exports | as im, except `RangedIter` is an alias of `Iter` (01:range-type) and the node-diff re-exports are absent (01:no-node-diff) | same | `tests/compat_crate.rs::ordmap_module` |
| `ordset` module (`OrdSet`, `Iter`, `RangedIter`, `ConsumingIter`, `DiffIter`, `DiffItem`, `OrdSetPool`) | yes | no pool type | as im | same | `tests/compat_crate.rs::ordset_module` |
| `vector` module (`Vector`, `Iter`, `IterMut`, `ConsumingIter`, `Chunks`, `ChunksMut`, `Focus`, `FocusMut`, `RRBPool`) | yes | no pool type | as im | same | `tests/compat_crate.rs::vector_module` |
| `vector::rayon` module (feature `rayon`) | im only | yes | `perennial` only; Rc is not `Send` (01:features) | same | `tests/compat_crate_features.rs::vector_rayon_module` |
| `iter` module | `unfold` | as im | as im | same | `tests/compat_crate.rs::iter_module` |
| `proptest` module (feature `proptest`) | five strategy functions | as im | as im | same | `tests/compat_crate_features.rs::proptest_module` |
| `shared_ptr` module | absent | re-exports archery's pointer-kind items | perennial's own trait and markers | same (imbl) | `tests/compat_crate_generic.rs::shared_ptr_module` |

## `iter::unfold`

| item | im 15.1 | imbl 7 | perennial | status | test |
|---|---|---|---|---|---|
| `unfold<F, S, A>(value: S, f: F) -> impl Iterator<Item = A>` (`F: Fn(S) -> Option<(A, S)>`) | yields until `f` returns `None`; `Fn`, not `FnMut` | as im | as im | same | `tests/compat_crate.rs::unfold` |

## `shared_ptr` items and `Generic*` structs

| item | im 15.1 | imbl 7 | perennial | status | test |
|---|---|---|---|---|---|
| `shared_ptr::SharedPointerKind` (trait) | absent | archery's trait | perennial's own trait, implemented by `RcK` and `ArcK` | same (imbl) | `tests/compat_crate_generic.rs::shared_pointer_kind` |
| `shared_ptr::RcK` | absent | marker | marker | same (imbl) | `tests/compat_crate_generic.rs::rc_k` |
| `shared_ptr::ArcK` | absent | marker | marker | same (imbl) | `tests/compat_crate_generic.rs::arc_k` |
| `shared_ptr::ArcTK` (triomphe) | absent | marker, feature `triomphe` | not provided | not provided: imbl-only, not in im's API; not in 0.1 (01:imbl-only) | — |
| `shared_ptr::SharedPointer` (struct) | absent | archery re-export | not provided | not provided: imbl-only, not in im's API; not in 0.1 (01:imbl-only) | — |
| `shared_ptr::DefaultSharedPtr` | absent | `ArcK` (`ArcTK` with `triomphe`) | `ArcK` in `perennial`, `RcK` in `perennial-rc` | same (imbl) | `tests/compat_crate_generic.rs::default_shared_ptr` |
| `GenericVector<A, P>` | absent | yes | yes | same (imbl) | `tests/compat_crate_generic.rs::generic_vector` |
| `GenericHashMap<K, V, S, P>` | absent | yes | yes | same (imbl) | `tests/compat_crate_generic.rs::generic_hash_map` |
| `GenericHashSet<A, S, P>` | absent | yes | yes | same (imbl) | `tests/compat_crate_generic.rs::generic_hash_set` |
| `GenericOrdMap<K, V, P>` | absent | yes | yes | same (imbl) | `tests/compat_crate_generic.rs::generic_ord_map` |
| `GenericOrdSet<A, P>` | absent | yes | yes | same (imbl) | `tests/compat_crate_generic.rs::generic_ord_set` |
| variance of the collections' type parameters | covariant (e.g. `Vector<&'static str>` coerces to `Vector<&'a str>`) | covariant | invariant: the node pointer is the generic associated type `P::Pointer<T>`, which the compiler treats as invariant | differs: no subtyping coercion of a collection's element, key or value lifetimes (01:invariance) | doctest `src/lib.rs` (Variance, `compile_fail`) |

## proptest strategies (feature `proptest`; length within `size`, lower inclusive, upper exclusive, per docs examples; not verified black-box by the spec agent)

| item | im 15.1 | imbl 7 | perennial | status | test |
|---|---|---|---|---|---|
| `proptest::vector(element, size: Range<usize>) -> BoxedStrategy<Vector<_>>` | | as im | as im | same | `tests/compat_crate_features.rs::proptest_vector` |
| `proptest::hash_map(key, value, size) -> BoxedStrategy<HashMap<_, _>>` | | as im | as im | same | `tests/compat_crate_features.rs::proptest_hash_map` |
| `proptest::hash_set(element, size) -> BoxedStrategy<HashSet<_>>` | | as im | as im | same | `tests/compat_crate_features.rs::proptest_hash_set` |
| `proptest::ord_map(key, value, size) -> BoxedStrategy<OrdMap<_, _>>` | | as im | as im | same | `tests/compat_crate_features.rs::proptest_ord_map` |
| `proptest::ord_set(element, size) -> BoxedStrategy<OrdSet<_>>` | | as im | as im | same | `tests/compat_crate_features.rs::proptest_ord_set` |

## Cargo features (none on by default in the references)

| item | im 15.1 | imbl 7 | perennial | status | test |
|---|---|---|---|---|---|
| feature `serde` | Serialize/Deserialize for all five | yes | yes | same | `tests/compat_crate_features.rs::feature_serde` |
| feature `proptest` | strategies module | yes | yes | same | `tests/compat_crate_features.rs::feature_proptest` |
| feature `quickcheck` | im; listed but unavailable in im-rc | yes | both crates (01:features) | same | `tests/compat_crate_features.rs::feature_quickcheck` |
| feature `arbitrary` | `arbitrary::Arbitrary` impls | yes | yes | same | `tests/compat_crate_features.rs::feature_arbitrary` |
| feature `rayon` | im; listed but unavailable in im-rc | yes | `perennial` only; Rc is not `Send` (01:features) | same | `tests/compat_crate_features.rs::feature_rayon` |
| feature `debug` | `Vector::assert_invariants` | also `Vector::dot` | `assert_invariants` only | same | `tests/compat_crate_features.rs::feature_debug` |
| feature `pool` | im-rc only (refpool) | absent | pool types and methods, size-only handles | differs: no pooled allocation (01:pools) | `tests/compat_crate_features.rs::feature_pool` |
| feature `refpool` (optional dependency) | im and im-rc | removed in 7.0 | alias of feature `pool`; no refpool dependency | differs: names the pool feature, pulls in no allocator (01:pool-sizes) | `tests/compat_crate_features.rs::feature_refpool` |
| feature `bincode` | absent | bincode 2 impls | not provided | not provided: imbl-only, not in im's API; not in 0.1 (01:imbl-only) | — |
| feature `triomphe` | absent | `DefaultSharedPtr = ArcTK` | not provided | not provided: imbl-only, not in im's API; not in 0.1 (01:imbl-only) | — |
| feature `small-chunks` | absent | tuning knob, no public API | not provided | not provided: imbl-only, not in im's API; not in 0.1 (01:imbl-only) | — |
| feature `std` (default on) | absent | absent | supplies `RandomState`; without it, hash types need an explicit hasher | differs: perennial-only, on by default, `no_std` + `alloc` otherwise (DESIGN.md) | `tests/compat_crate_features.rs::feature_std` |

## Pool types (feature `pool`; im-rc upstream; im docs list the structs without the methods)

| item | im 15.1 | imbl 7 | perennial | status | test |
|---|---|---|---|---|---|
| `HashMapPool<K, V>` (type; Clone, Default) | im-rc | absent | size-only handle | differs: no pooled allocation (01:pools) | `tests/compat_crate_pool.rs::hash_map_pool` |
| `HashMapPool::new(size: usize)` | | absent | records `size` | differs: handle only (01:pools) | `tests/compat_crate_pool.rs::hash_map_pool_new` |
| `HashMapPool::fill(&self)` | pre-fills the pool | absent | no allocation effect | differs: no-op on memory (01:pools) | `tests/compat_crate_pool.rs::hash_map_pool_fill` |
| `HashMapPool::pool_size(&self) -> usize` | im-rc value semantics not specified | absent | size passed to `new` | differs: reports the requested size, pools nothing (01:pool-sizes) | `tests/compat_crate_pool.rs::hash_map_pool_pool_size` |
| `HashSetPool<A>` (type; Clone, Default) | im-rc | absent | size-only handle | differs: no pooled allocation (01:pools) | `tests/compat_crate_pool.rs::hash_set_pool` |
| `HashSetPool::new(size: usize)` | | absent | records `size` | differs: handle only (01:pools) | `tests/compat_crate_pool.rs::hash_set_pool_new` |
| `HashSetPool::fill(&self)` | | absent | no allocation effect | differs: no-op on memory (01:pools) | `tests/compat_crate_pool.rs::hash_set_pool_fill` |
| `HashSetPool::pool_size(&self) -> usize` | not specified | absent | size passed at construction | differs: reports the requested size, pools nothing (01:pool-sizes) | `tests/compat_crate_pool.rs::hash_set_pool_pool_size` |
| `OrdMapPool<K, V>` (type; Clone, Default) | im-rc | absent | size-only handle | differs: no pooled allocation (01:pools) | `tests/compat_crate_pool.rs::ord_map_pool` |
| `OrdMapPool::new(size: usize)` | | absent | records `size` | differs: handle only (01:pools) | `tests/compat_crate_pool.rs::ord_map_pool_new` |
| `OrdMapPool::fill(&self)` | | absent | no allocation effect | differs: no-op on memory (01:pools) | `tests/compat_crate_pool.rs::ord_map_pool_fill` |
| `OrdMapPool::pool_size(&self) -> usize` | not specified | absent | size passed at construction | differs: reports the requested size, pools nothing (01:pool-sizes) | `tests/compat_crate_pool.rs::ord_map_pool_pool_size` |
| `OrdSetPool<A>` (type; Clone, Default) | im-rc | absent | size-only handle | differs: no pooled allocation (01:pools) | `tests/compat_crate_pool.rs::ord_set_pool` |
| `OrdSetPool::new(size: usize)` | | absent | records `size` | differs: handle only (01:pools) | `tests/compat_crate_pool.rs::ord_set_pool_new` |
| `OrdSetPool::fill(&self)` | | absent | no allocation effect | differs: no-op on memory (01:pools) | `tests/compat_crate_pool.rs::ord_set_pool_fill` |
| `OrdSetPool::pool_size(&self) -> usize` | not specified | absent | size passed at construction | differs: reports the requested size, pools nothing (01:pool-sizes) | `tests/compat_crate_pool.rs::ord_set_pool_pool_size` |
| `RRBPool<A>` (type; Clone, Default) | im-rc | absent | size-only handle | differs: no pooled allocation (01:pools) | `tests/compat_crate_pool.rs::rrb_pool` |
| `RRBPool::new(size: usize)` | | absent | records `size` | differs: handle only (01:pools) | `tests/compat_crate_pool.rs::rrb_pool_new` |
| `RRBPool::with_sizes(node, leaf, size_table)` | three pool sizes | absent | records the sizes | differs: handle only (01:pools) | `tests/compat_crate_pool.rs::rrb_pool_with_sizes` |
| `RRBPool::fill(&self)` | | absent | no allocation effect | differs: no-op on memory (01:pools) | `tests/compat_crate_pool.rs::rrb_pool_fill` |
| `RRBPool::node_pool_size(&self) -> usize` | not specified | absent | size passed at construction | differs: reports the requested size, pools nothing (01:pool-sizes) | `tests/compat_crate_pool.rs::rrb_pool_node_pool_size` |
| `RRBPool::leaf_pool_size(&self) -> usize` | not specified | absent | size passed at construction | differs: reports the requested size, pools nothing (01:pool-sizes) | `tests/compat_crate_pool.rs::rrb_pool_leaf_pool_size` |
| `RRBPool::size_table_pool_size(&self) -> usize` | not specified | absent | size passed at construction | differs: reports the requested size, pools nothing (01:pool-sizes) | `tests/compat_crate_pool.rs::rrb_pool_size_table_pool_size` |
