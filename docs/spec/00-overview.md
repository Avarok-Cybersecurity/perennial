# 00 — Overview of the target API (im / im-rc 15.1.0, imbl 7.0.2)

Clean-room behavioural specification. Written by the spec author from public docs.rs API pages,
crate READMEs/CHANGELOGs, RustSec advisories, crates.io metadata and black-box experiments.
No implementation source of the targets was read. Sources: `SOURCES.md`.

Conventions used in every file:
- "im" means both `im` 15.1.0 and `im-rc` 15.1.0 (they have the same API apart from the pointer
  kind and a few feature-gated items listed below). "imbl" means `imbl` 7.0.2.
- `[both]` = present in im 15.1 and imbl 7; `[im]` = im/im-rc only; `[imbl]` = imbl only.
- "Observed:" lines are outputs of programs the spec author ran (Rust 1.100 stable, aarch64
  macOS). Example programs live only in the spec author's private lab and are named in SOURCES.md.
- Complexity strings are quoted as the target documents them (`O(1)*` = amortised O(1)).

## 1. Crates, versions, licences, MSRV

| crate | version | released | licence field | rust-version | edition |
|---|---|---|---|---|---|
| im | 15.1.0 | 2022-04-29 | MPL-2.0+ | 1.46.0 | 2018 |
| im-rc | 15.1.0 | 2022-04-29 | MPL-2.0+ | 1.46.0 | 2018 |
| imbl | 7.0.2 | 2026-09-09 | MPL-2.0+ | 1.85 | 2018 |

All three are flagged by RustSec (see `advisories.md`). imbl is the maintained fork of im; it
declared itself fully compatible with im 15.0.0 at its 1.0 release and has diverged since
(`imbl-differences.md`).

## 2. Flavours (shared-pointer kind)

- **im-rc**: every collection uses non-atomic reference counting. Every collection type is
  `!Send` and `!Sync` (docs.rs auto-trait list). The hasher accessor returns `&Rc<S>`.
- **im**: identical API but atomically reference counted. Collections are `Send`/`Sync` when
  the element types allow it. Observed: `im::Vector<Cell<i32>>` is *not* `Send` (the element
  must be `Send + Sync` for the collection to be `Send`, as with `Arc<T>`). The hasher accessor
  returns `&Arc<S>`.
- The im crate docs state that im-rc is "approximately 20–25%" faster because of the cheaper
  counter (see `performance-claims.md`).
- **imbl**: one crate; each collection is a generic struct with an extra pointer-kind
  parameter `P: SharedPointerKind`, plus a type alias fixing the default:
  `GenericVector<A, P>` / `type Vector<A> = GenericVector<A, DefaultSharedPtr>`;
  `GenericHashMap<K, V, S, P>` / `type HashMap<K, V> = GenericHashMap<K, V, RandomState, DefaultSharedPtr>`
  (note: the alias has only two parameters, so `imbl::HashMap<K, V, S>` does not compile);
  `GenericHashSet<A, S, P>` / `type HashSet<A>`; `GenericOrdMap<K, V, P>` / `type OrdMap<K, V>`;
  `GenericOrdSet<A, P>` / `type OrdSet<A>`.
  Module `imbl::shared_ptr` re-exports the pointer-kind abstraction of the `archery` crate:
  trait `SharedPointerKind`, marker structs `RcK`, `ArcK`, `ArcTK` (triomphe Arc),
  struct `SharedPointer`, and `type DefaultSharedPtr` = `ArcK`, or `ArcTK` when the `triomphe`
  feature is on. `GenericVector<i32, shared_ptr::RcK>` gives im-rc-like behaviour (observed to
  compile and work).

## 3. Module paths and re-exports (im 15.1 / im-rc 15.1)

Crate root re-exports the five collections: `HashMap`, `HashSet`, `OrdMap`, `OrdSet`, `Vector`.
Modules:
- `hashmap`: `HashMap`, `Entry` (enum), `OccupiedEntry`, `VacantEntry`, `Iter`, `IterMut`,
  `Keys`, `Values`, `ConsumingIter`, `HashMapPool`, macro `hashmap!`.
- `hashset`: `HashSet`, `Iter`, `ConsumingIter`, `HashSetPool`, macro `hashset!`.
- `ordmap`: `OrdMap`, `Entry`, `OccupiedEntry`, `VacantEntry`, `Iter`, `Keys`, `Values`,
  `ConsumingIter`, `DiffIter`, `DiffItem` (enum), `RangedIter`, `NodeDiffIter`, `NodeDiffItem`
  (enum), `OrdMapPool`, macro `ordmap!`. `RangedIter`/`NodeDiffIter`/`NodeDiffItem` are
  re-exports of set-flavoured internal types that leak into the docs; `OrdMap::range` actually
  returns `ordmap::Iter` in im 15.1.
- `ordset`: `OrdSet`, `Iter`, `RangedIter`, `ConsumingIter`, `DiffIter`, `DiffItem` (enum),
  `OrdSetPool`, macro `ordset!`.
- `vector`: `Vector`, `Iter`, `IterMut`, `ConsumingIter`, `Chunks`, `ChunksMut`, `Focus`
  (enum, variants hidden), `FocusMut` (enum, variants hidden), `RRBPool`; in `im` with the
  `rayon` feature also `vector::rayon::{ParIter, ParIterMut}`.
- `iter`: function `unfold`.
- `proptest` (feature `proptest`): functions `vector`, `hash_map`, `hash_set`, `ord_map`,
  `ord_set`.
- Macros exported at the crate root: `vector!`, `hashmap!`, `hashset!`, `ordmap!`, `ordset!`,
  `get_in!`, `update_in!` (also reachable through the module paths above).

imbl 7 has the same module layout, with `Generic*` structs plus aliases in both the root and
the modules (`imbl::hashmap::HashMap` is the alias), no pool types, `shared_ptr` module, and
`vector::rayon` with the `rayon` feature.

## 4. Feature flags

| feature | im | im-rc | imbl | what it adds publicly |
|---|---|---|---|---|
| `serde` | yes | yes | yes (via `serde_core`) | `Serialize`/`Deserialize` for all five collections |
| `proptest` | yes | yes | yes | the `proptest` module of strategies |
| `quickcheck` | yes | listed, docs say "not available in im-rc" | yes | `quickcheck::Arbitrary` impls |
| `arbitrary` | yes | yes | yes | `arbitrary::Arbitrary<'a>` impls |
| `rayon` | yes | listed, docs say "not available in im-rc" | yes | `IntoParallelRefIterator` / `IntoParallelRefMutIterator` for Vector |
| `refpool` | yes (dep only) | yes | removed in 7.0 | optional dependency |
| `pool` | no | yes (= refpool + sized-chunks/refpool) | no | pool types and `with_pool`/`pool` methods (see below) |
| `debug` | yes | yes | yes | `Vector::assert_invariants()`; imbl also `Vector::dot()` |
| `bincode` | no | no | yes | bincode 2 `Encode`/`Decode` impls |
| `triomphe` | no | no | yes | `DefaultSharedPtr = ArcTK` |
| `small-chunks` | no | no | yes | no public API (documented elsewhere as a node-size tuning knob) |

No feature is on by default in any of the three. Pool API (im-rc docs.rs build): each of
`HashMapPool<K,V>`, `HashSetPool<A>`, `OrdMapPool<K,V>`, `OrdSetPool<A>` has `new(size: usize)`,
`fill(&self)`, `pool_size(&self) -> usize`, `Clone`, `Default`. `RRBPool<A>` has `new(size)`,
`with_sizes(node_pool_size, leaf_pool_size, size_table_pool_size)`, `fill`, `node_pool_size`,
`leaf_pool_size`, `size_table_pool_size`, `Clone`, `Default`. Each collection gains
`with_pool(pool: &XPool) -> Self` and `pool(&self) -> &XPool` (and `with_pool_hasher` for the
hash types). The `pool()` docs say a collection not built with a pool reports a pool of size 0.
docs.rs for `im` lists the pool structs but not the `with_pool`/`pool` methods. Pools are a
pure performance device; observable behaviour of collections is identical.

## 5. Naming conventions (applies to all collections)

- **Mutating methods** take `&mut self` and change the receiver in place (copy-on-write of any
  shared structure): `insert`, `remove`, `push_back`, `set`, `append`, `retain`, `clear`, ...
- **Persistent ("immutable") variants** take `&self` (sometimes `self`) and return a new
  collection, leaving the receiver unchanged:
  - `update(..)` = persistent insert / persistent set-at-index;
  - `without(..)` = persistent remove;
  - `alter(f, key)` = persistent insert-or-remove decided by a closure over `Option<V>`;
  - `extract(..)` = persistent remove that also returns the removed value;
  - `*_with` variants take a combining closure; `*_with_key` variants also pass the key.
- `unit(x)` builds a one-element collection. `unions(iter)` folds `union` over an iterator.
- Set algebra names: in im 15.1 **`difference` is an alias of `symmetric_difference`** (not the
  std meaning); `relative_complement` is the std-style difference. imbl keeps the alias but marks
  it deprecated since imbl 2.0.1. See `set-algebra.md`.
- `ptr_eq(&self, &other) -> bool` is an O(1) structural-identity test, not equality.

## 6. Values must be Clone

Every structure-modifying operation requires the element (or key and value) types to be
`Clone`, because shared nodes are copied before being changed. The crate docs recommend
wrapping expensive-to-clone values in `Rc`/`Arc`. The number of `Clone` calls an operation makes
is not specified; observed: ordered collections clone keys even when nothing is shared
(building a 300-entry OrdMap from fresh keys made roughly 235 `Clone` calls in im-rc and roughly
35 in imbl), so code must not rely on clone counts.

## 7. File map of this spec

`vector-1.md`, `vector-2.md`, `hashmap-1.md`, `hashmap-2.md`, `hashset.md`, `ordmap-1.md`,
`ordmap-2.md`, `ordset.md`, `macros-and-iter.md`, `set-algebra.md`, `hashing.md`,
`ordering-and-equality.md`, `imbl-differences.md`, `advisories.md`, `performance-claims.md`,
`SOURCES.md`.
