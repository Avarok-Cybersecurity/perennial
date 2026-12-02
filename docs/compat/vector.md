# Compatibility: Vector

Spec: `docs/spec/vector-1.md`, `docs/spec/vector-2.md`, `docs/spec/ordering-and-equality.md`.
Decisions: `docs/design/01-interface.md`. Legend, status vocabulary and the `01:` labels are
defined in [../COMPAT.md](../COMPAT.md). `GenericVector` rows are in [crate.md](crate.md),
`RRBPool` rows in [features.md](features.md); `HashSet: From<Vector<A>>` rows are in [hashset.md](hashset.md) (the
target type's file owns a conversion).

Unless a row says otherwise, the impl block is `impl<A: Clone> Vector<A>` and every row holds
for `perennial` (Arc) and `perennial-rc` (Rc) alike.

This page covers the type, construction and methods; `Focus`, `FocusMut`, the iterator types and
the trait implementations are in [vector-types.md](vector-types.md).

## Type and construction

| item | im 15.1 | imbl 7 | perennial | status | test |
|---|---|---|---|---|---|
| `Vector<A>` (type) | struct | alias of `GenericVector<A, DefaultSharedPtr>` | alias of `GenericVector<A, P>` with the crate's pointer kind (01:generic) | same | `tests/compat_vector.rs::vector_type` |
| `new() -> Self` | empty, O(1) | as im | as im | same | `tests/compat_vector.rs::new` |
| `unit(a: A) -> Self` | one element | as im | as im | same | `tests/compat_vector.rs::unit` |
| `with_pool(pool: &RRBPool<A>) -> Self` | im-rc, feature `pool` | absent | provided; pool is a size-only handle, allocation unchanged | differs: pool does not pool allocations (01:pools) | `tests/compat_vector_features.rs::with_pool` |
| `pool(&self) -> &RRBPool<A>` | im-rc `pool`; size-0 pool if none given | absent | provided as a size-only handle | differs: handle only, no pooled memory (01:pools) | `tests/compat_vector_features.rs::pool` |
| `len(&self) -> usize` | O(1) | as im | as im | same | `tests/compat_vector.rs::len` |
| `is_empty(&self) -> bool` | `len() == 0` | as im | as im | same | `tests/compat_vector.rs::is_empty` |
| `is_inline(&self) -> bool` | true while held in the struct; capacity implementation-defined (observed 0..=12 for `i32`) | as im | true only when empty: no elements are stored in the struct itself | differs: no inline storage (01:no-inline) | `tests/compat_vector.rs::is_inline` |
| `ptr_eq(&self, other: &Self) -> bool` | O(1) identity; never true for inline; two `new()` → false | as im (Vector: false) | false for empty vectors (01:ptr_eq-empty); true for any non-empty vector and its unmodified clone, small ones included | differs: a small vector shares heap storage with its clone (01:no-inline) | `tests/compat_vector.rs::ptr_eq` |
| `clear(&mut self)` | drop all, O(n) | as im | as im | same | `tests/compat_vector.rs::clear` |

## Element access and search

| item | im 15.1 | imbl 7 | perennial | status | test |
|---|---|---|---|---|---|
| `get(&self, i: usize) -> Option<&A>` | `None` when `i >= len` | as im | as im | same | `tests/compat_vector.rs::get` |
| `get_mut(&mut self, i: usize) -> Option<&mut A>` | copy-on-write; `None` out of range | as im | as im | same | `tests/compat_vector.rs::get_mut` |
| `front(&self) -> Option<&A>` | first element | as im | as im | same | `tests/compat_vector.rs::front` |
| `head(&self) -> Option<&A>` | alias of `front` | as im | as im | same | `tests/compat_vector.rs::head` |
| `front_mut(&mut self) -> Option<&mut A>` | | as im | as im | same | `tests/compat_vector.rs::front_mut` |
| `back(&self) -> Option<&A>` | last element | as im | as im | same | `tests/compat_vector.rs::back` |
| `last(&self) -> Option<&A>` | alias of `back` | as im | as im | same | `tests/compat_vector.rs::last` |
| `back_mut(&mut self) -> Option<&mut A>` | | as im | as im | same | `tests/compat_vector.rs::back_mut` |
| `index_of(&self, v: &A) -> Option<usize>` (`A: PartialEq`) | first equal position, O(n) | as im | as im | same | `tests/compat_vector.rs::index_of` |
| `contains(&self, v: &A) -> bool` (`A: PartialEq`) | linear search | as im | as im | same | `tests/compat_vector.rs::contains` |
| `binary_search(&self, v: &A) -> Result<usize, usize>` (`A: Ord`) | slice contract; which of several equal matches is returned is unspecified | as im | slice contract; equal-match index may differ from the observed one | same | `tests/compat_vector.rs::binary_search` |
| `binary_search_by(&self, f: FnMut(&A) -> Ordering) -> Result<usize, usize>` | slice contract | as im | as im | same | `tests/compat_vector.rs::binary_search_by` |
| `binary_search_by_key(&self, b: &B, f: FnMut(&A) -> B) -> Result<usize, usize>` | slice contract | as im | as im | same | `tests/compat_vector.rs::binary_search_by_key` |

## Writing single elements

| item | im 15.1 | imbl 7 | perennial | status | test |
|---|---|---|---|---|---|
| `set(&mut self, i: usize, v: A) -> A` | returns old; `i >= len` panics `Vector::index_mut: index out of bounds` | as im | as im | same | `tests/compat_vector.rs::set` |
| `update(&self, i: usize, v: A) -> Self` | persistent set; same panic text | as im | as im | same | `tests/compat_vector.rs::update` |
| `swap(&mut self, i: usize, j: usize)` | same panic text if either out of range | as im | as im | same | `tests/compat_vector.rs::swap` |
| `insert(&mut self, i: usize, v: A)` | `i == len` appends; `i > len` panics `assertion failed: index < self.len()` | as im | as im | same | `tests/compat_vector.rs::insert` |
| `remove(&mut self, i: usize) -> A` | `i >= len` (also empty) panics `assertion failed: index < self.len()` | as im | as im | same | `tests/compat_vector.rs::remove` |
| `insert_ord(&mut self, item: A)` (`A: Ord`) | keeps order; goes after existing equal elements | as im | as im | same | `tests/compat_vector.rs::insert_ord` |
| `insert_ord_by(&mut self, item: A, f: FnMut(&A, &A) -> Ordering)` | absent | present | provided (01 "imbl additions kept") | added (imbl API) | `tests/compat_vector.rs::insert_ord_by` |
| `insert_ord_by_key(&mut self, item: A, f: FnMut(&A) -> B)` | absent | present | provided (01 "imbl additions kept") | added (imbl API) | `tests/compat_vector.rs::insert_ord_by_key` |

## Ends

| item | im 15.1 | imbl 7 | perennial | status | test |
|---|---|---|---|---|---|
| `push_front(&mut self, v: A)` | O(1)* | as im | as im | same | `tests/compat_vector.rs::push_front` |
| `push_back(&mut self, v: A)` | O(1)* | as im | as im | same | `tests/compat_vector.rs::push_back` |
| `pop_front(&mut self) -> Option<A>` | `None` when empty | as im | as im | same | `tests/compat_vector.rs::pop_front` |
| `pop_back(&mut self) -> Option<A>` | `None` when empty | as im | as im | same | `tests/compat_vector.rs::pop_back` |

## Whole-vector operations

| item | im 15.1 | imbl 7 | perennial | status | test |
|---|---|---|---|---|---|
| `append(&mut self, other: Self)` | concatenate, O(log n) | as im | as im | same | `tests/compat_vector.rs::append` |
| `split_at(self, i: usize) -> (Self, Self)` | `i > len` panics `assertion failed: index <= self.len()` | as im | as im | same | `tests/compat_vector.rs::split_at` |
| `split_off(&mut self, i: usize) -> Self` | same panic; `split_off(len)` → empty | as im | as im | same | `tests/compat_vector.rs::split_off` |
| `skip(&self, n: usize) -> Self` | `n > len` panics `assertion failed: index <= self.len()` | `n > len` → empty | as imbl: empty, no panic | differs: no panic past the end (01:skip-truncate-split) | `tests/compat_vector.rs::skip` |
| `take(&self, n: usize) -> Self` | `n > len` panics `assertion failed: index <= self.len()` | as im (panics) | as im | same | `tests/compat_vector.rs::take` |
| `truncate(&mut self, len: usize)` | `len > current` panics `assertion failed: index <= self.len()` | no-op (≥ 2.0.3) | as imbl: no-op | differs: no panic past the end (01:skip-truncate-split) | `tests/compat_vector.rs::truncate` |
| `slice(&mut self, r: impl RangeBounds<usize>) -> Self` | removes and returns the range; inverted → empty, self unchanged; start ≥ len → empty; end > len panics `assertion failed: index <= self.len()` | as im | as im | same | `tests/compat_vector.rs::slice` |
| `retain(&mut self, f: FnMut(&A) -> bool)` | keeps order, O(n) | as im | as im | same | `tests/compat_vector.rs::retain` |
| `sort(&mut self)` (`A: Ord`) | unstable; Miri flags it at 140 elements | as im | stable; Miri-clean; a panicking `Clone` while sorting a shared vector leaves that handle empty | differs: stable sort (01:sort); panicking `Clone` empties the handle (01:sort-clone-panic) | `tests/compat_vector.rs::sort` |
| `sort_by(&mut self, cmp: Fn(&A, &A) -> Ordering)` | unstable; note `Fn`, not `FnMut` | as im | stable; same `Fn` bound; panicking `Clone` as `sort` | differs: stable sort (01:sort); panicking `Clone` empties the handle (01:sort-clone-panic) | `tests/compat_vector.rs::sort_by` |

## Views and iteration entry points

| item | im 15.1 | imbl 7 | perennial | status | test |
|---|---|---|---|---|---|
| `iter(&self) -> Iter<'_, A>` | O(1) to create | as im | as im | same | `tests/compat_vector.rs::iter` |
| `iter_mut(&mut self) -> IterMut<'_, A>` | copy-on-write as visited | as im | as im | same | `tests/compat_vector.rs::iter_mut` |
| `leaves(&self) -> Chunks<'_, A>` | contiguous slices in order covering the vector; slice lengths implementation-defined | as im | order and coverage as im; slice lengths are perennial's own | same | `tests/compat_vector.rs::leaves` |
| `leaves_mut(&mut self) -> ChunksMut<'_, A>` | as `leaves`, mutable | as im | as `leaves` | same | `tests/compat_vector.rs::leaves_mut` |
| `focus(&self) -> Focus<'_, A>` | read cursor (Focus section below) | as im | as im | same | `tests/compat_vector.rs::focus` |
| `focus_mut(&mut self) -> FocusMut<'_, A>` | write cursor | as im | as im | same | `tests/compat_vector.rs::focus_mut` |

## Debug-feature methods

| item | im 15.1 | imbl 7 | perennial | status | test |
|---|---|---|---|---|---|
| `assert_invariants(&self)` (feature `debug`) | panics on an inconsistent tree | as im | perennial's own consistency check under this name (spec permits) | same | `tests/compat_vector.rs::assert_invariants` |
| `dot(&self, w: impl Write) -> Result<()>` (feature `debug`) | absent | graphviz dump; format not contractual | not provided | not provided: imbl-only, not in im's API; not in 0.1 (01:imbl-only) | — |
