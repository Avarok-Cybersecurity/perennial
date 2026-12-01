# Vector — part 1: type, constructors, inherent methods

`pub struct Vector<A>` (im/im-rc; module `vector`, re-exported at root). imbl:
`GenericVector<A, P: SharedPointerKind>` + `type Vector<A>`.

Purpose (own words): a persistent sequence in insertion order, cheap to clone, with O(log n)
random access, split and concatenation, and amortised O(1) push/pop at both ends. Per public
docs: tree nodes hold up to 64 elements; until roughly 128 elements are pushed on one side the
vector behaves like a few plain arrays; very small vectors are stored inline without heap
allocation. Every impl block below is `impl<A: Clone> Vector<A>` unless stated (the docs.rs page
puts even `len`/`iter` under `A: Clone` in im 15.1).

Observed example used throughout: `v = vector![10, 20, 30]`.

## Construction and size

| signature | behaviour | time |
|---|---|---|
| `pub fn new() -> Self` | empty vector | O(1) |
| `pub fn unit(a: A) -> Self` | one-element vector | O(1) |
| `pub fn with_pool(pool: &RRBPool<A>) -> Self` [im-rc, `pool` feature] | empty, uses pool | |
| `pub fn pool(&self) -> &RRBPool<A>` [im-rc] | pool in use (size-0 pool if none) | |
| `pub fn len(&self) -> usize` | element count | O(1) |
| `pub fn is_empty(&self) -> bool` | `len() == 0` | O(1) |
| `pub fn is_inline(&self) -> bool` [both] | true while contents live inside the struct itself (no heap chunks) | O(1) |
| `pub fn ptr_eq(&self, other: &Self) -> bool` [both] | structural identity (see below) | O(1) |
| `pub fn clear(&mut self)` | drop all elements, becomes empty | O(n) |

`is_inline` capacity is implementation-defined. Observed (im-rc and imbl agree, 64-bit):
`Vector<i32>` is inline for lengths 0..=12 and not at 13; a 2-element `Vector<u64>` and a
1-element `Vector<String>` are inline; a 1-element `Vector<[u8; 64]>` is not; empty is inline.

`ptr_eq` rules (docs): true when both are the same vector, or both are single-chunk vectors
sharing the chunk, or both are trees sharing the same chunks. Never true for inline vectors.
Observed: 300-element vector vs its clone → true; 1-element vector vs its clone → false;
two `Vector::new()` → false (im-rc and imbl).

## Element access

| signature | behaviour | time |
|---|---|---|
| `pub fn get(&self, index: usize) -> Option<&A>` | `None` when `index >= len` | O(log n) |
| `pub fn get_mut(&mut self, index: usize) -> Option<&mut A>` | CoW; `None` out of range | O(log n) |
| `pub fn front(&self) -> Option<&A>` / `pub fn head(&self) -> Option<&A>` | first element; `head` is an alias | O(log n) |
| `pub fn front_mut(&mut self) -> Option<&mut A>` | | O(log n) |
| `pub fn back(&self) -> Option<&A>` / `pub fn last(&self) -> Option<&A>` | last element; `last` is an alias | O(log n) |
| `pub fn back_mut(&mut self) -> Option<&mut A>` | | O(log n) |
| `pub fn index_of(&self, value: &A) -> Option<usize> where A: PartialEq` | first position equal to `value` | O(n) |
| `pub fn contains(&self, value: &A) -> bool where A: PartialEq` | linear search | O(n) |

Observed: `v.get(3)` → `None`; `vector![5,5].index_of(&5)` → `Some(0)`; empty `front()` → `None`.

## Searching sorted vectors

- `pub fn binary_search(&self, value: &A) -> Result<usize, usize> where A: Ord`
- `pub fn binary_search_by<F>(&self, f: F) -> Result<usize, usize> where F: FnMut(&A) -> Ordering`
- `pub fn binary_search_by_key<B, F>(&self, b: &B, f: F) -> Result<usize, usize> where F: FnMut(&A) -> B, B: Ord`

Same contract as the slice methods: `Ok(i)` on a match, `Err(i)` = insertion point keeping
order. O(log n). Observed: on `v`: 20→`Ok(1)`, 25→`Err(2)`, 5→`Err(0)`, 99→`Err(3)`;
`vector![1,2,2,2,3].binary_search(&2)` → `Ok(3)` (any matching index may be returned; this one is
the observed value in both crates). `v.binary_search_by_key(&2, |x| x/10)` → `Ok(1)`.

## Writing single elements

| signature | behaviour | panics |
|---|---|---|
| `pub fn set(&mut self, index: usize, value: A) -> A` | replace, return previous | index ≥ len: `"Vector::index_mut: index out of bounds"` |
| `pub fn update(&self, index: usize, value: A) -> Self` | persistent set | same message |
| `pub fn swap(&mut self, i: usize, j: usize)` | swap two positions | same message if either ≥ len |
| `pub fn insert(&mut self, index: usize, value: A)` | shift later elements right; `index == len` appends | index > len: `"assertion failed: index < self.len()"` |
| `pub fn remove(&mut self, index: usize) -> A` | remove and shift left | index ≥ len (also on empty): `"assertion failed: index < self.len()"` |
| `pub fn insert_ord(&mut self, item: A) where A: Ord` | insert keeping sorted order | — |
| `pub fn insert_ord_by<F>(&mut self, item: A, f: F) where F: FnMut(&A, &A) -> Ordering` [imbl] | as above with comparator | — |
| `pub fn insert_ord_by_key<B, F>(&mut self, item: A, f: F) where B: Ord, F: FnMut(&A) -> B` [imbl] | as above with key fn | — |

All O(log n). Observed: `set(1, 0)` on `v` → returns 20, vector `[10, 0, 30]`;
`insert(3, 99)` → `[10, 20, 30, 99]`; inserting into an empty vector at 0 works.
`insert_ord` places an element *after* existing equal elements: `[(1,"a"),(2,"a")]` +
`(1,"b")` → `[(1,"a"),(1,"b"),(2,"a")]`. The docs advise building a separate vector and using
split/append rather than many middle inserts.

## Ends (deque operations)

| signature | behaviour | time |
|---|---|---|
| `pub fn push_front(&mut self, value: A)` | prepend | O(1)* |
| `pub fn push_back(&mut self, value: A)` | append one | O(1)* |
| `pub fn pop_front(&mut self) -> Option<A>` | `None` when empty | O(1)* |
| `pub fn pop_back(&mut self) -> Option<A>` | `None` when empty | O(1)* |

## Whole-vector operations

| signature | behaviour | time / panics |
|---|---|---|
| `pub fn append(&mut self, other: Self)` | concatenate `other` after self | O(log n) |
| `pub fn split_at(self, index: usize) -> (Self, Self)` | consume; left = `[0, index)`, right = rest | O(log n); index > len: `"assertion failed: index <= self.len()"` |
| `pub fn split_off(&mut self, index: usize) -> Self` | keep left part in self, return right part | O(log n); same panic |
| `pub fn skip(&self, count: usize) -> Self` | drop first `count` | O(log n); im: count > len panics `"assertion failed: index <= self.len()"`; imbl: returns empty |
| `pub fn take(&self, count: usize) -> Self` | keep first `count` | O(log n); count > len panics with the same message (both crates) |
| `pub fn truncate(&mut self, len: usize)` | drop elements beyond `len` | O(log n); im: len > current panics `"assertion failed: index <= self.len()"`; imbl (≥2.0.3): no-op |
| `pub fn slice<R>(&mut self, range: R) -> Self where R: RangeBounds<usize>` | *remove* the range from self and return it | O(log n) |
| `pub fn retain<F>(&mut self, f: F) where F: FnMut(&A) -> bool` | keep elements for which `f` is true, in order | O(n) |
| `pub fn sort(&mut self) where A: Ord` | sort ascending | O(n log n) |
| `pub fn sort_by<F>(&mut self, cmp: F) where F: Fn(&A, &A) -> Ordering` | sort by comparator (note `Fn`, not `FnMut`) | O(n log n) |

`slice` edge cases (observed, both crates): `slice(1..2)` on `v` → returns `[20]`, self
`[10, 30]`; `slice(..)` → returns everything, self empty; `slice(1..=2)` → `[20, 30]`, self
`[10]`; `slice(2..1)` → returns empty, self unchanged; `slice(5..)` (start ≥ len) → returns
empty; `slice(1..5)` (end > len) panics `"assertion failed: index <= self.len()"`.

Sorting is **not stable** (observed in both crates): sorting 300 pairs `(i % 3, i)` by the first
field produced `(0,3), (0,228), (0,279), ...`; a 5000-element stability check failed. A
compatible implementation may be stable (stability is a valid refinement) but must not promise
the original's exact order of equal elements.

`split_at(0)` on an empty vector → `([], [])`. `split_off(len)` → returns empty.
`skip(len)` → empty, `take(len)` → whole vector.

## Bulk iteration and views (details in vector-2.md)

- `pub fn iter(&self) -> Iter<'_, A>` — O(1) to create.
- `pub fn iter_mut(&mut self) -> IterMut<'_, A>` — CoW of shared parts as visited.
- `pub fn leaves(&self) -> Chunks<'_, A>` / `pub fn leaves_mut(&mut self) -> ChunksMut<'_, A>`
  — iterate contiguous slices that together cover the vector in order. Docs say this is for
  parallelising work, not plain iteration. Observed: a 200-element vector built by `collect`
  yielded slices of lengths `[64, 64, 64, 8]`; `vector![10,20,30]` yielded one slice. Slice
  lengths are implementation-defined; only order and coverage are contractual.
- `pub fn focus(&self) -> Focus<'_, A>` / `pub fn focus_mut(&mut self) -> FocusMut<'_, A>`.

## Debug-feature methods

- `pub fn assert_invariants(&self)` (feature `debug`): panics if the internal tree is
  inconsistent. A reimplementation may implement its own consistency check under this name.
- `pub fn dot<W: Write>(&self, write: W) -> Result<()>` [imbl, `debug`]: writes a graphviz
  dump of the internal tree. Output format is not part of the contract.
