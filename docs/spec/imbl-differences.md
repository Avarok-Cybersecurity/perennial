# imbl 7.0.2 differences from im / im-rc 15.1.0

Primary compatibility target is im-rc 15.1.0; this file lists every observed or documented
divergence of imbl 7.0.2 so the implementer can decide per item. Sources: imbl CHANGELOG,
docs.rs signature diff, experiments.

## Type shape

- Generic pointer kind `P: SharedPointerKind` on every collection, iterator, entry, focus and
  diff type (`GenericVector<A, P>`, `Iter<'a, A, P>`, `Entry<'a, K, V, S, P>`, ...), with aliases
  `Vector`, `HashMap<K, V>`, `HashSet<A>`, `OrdMap<K, V>`, `OrdSet<A>` using
  `DefaultSharedPtr` (= `ArcK`, or `ArcTK` with feature `triomphe`). See 00-overview.md §2.
- `DiffIter<'a, 'b, ...>` has two lifetimes (`diff<'a, 'b>(&'a self, other: &'b Self)`).
- All containers made covariant in their type parameters (2.0.0).
- No memory-pool API (`with_pool`, `pool`, `*Pool` types, `refpool` feature removed).

## Lookup bounds

- Hash lookups use `Q: Hash + Equivalent<K> + ?Sized` and ordered lookups
  `Q: Comparable<K> + ?Sized` (traits from the `equivalent` crate, which are blanket-implemented
  for `Borrow`-compatible types), instead of `BK: ... , K: Borrow<BK>`.
- `with_hasher(hasher: S)` takes `S`; `hasher()` returns `&S`. `BuildHasher` users need
  `S: Clone` (6.0).

## Added API

- `HashMap::get_key_value_mut`, `OrdMap::get_key_value_mut` → `Option<(&K, &mut V)>`.
- `OrdSet::get<Q>(&self, value: &Q) -> Option<&A>` (2.0.3).
- `OrdSet::get_prev`/`get_next` generic over `Q` instead of `&A` (3.0).
- `Vector::insert_ord_by`, `Vector::insert_ord_by_key` (2.0); observed
  `vector![3,2,1].insert_ord_by(2, |a,b| b.cmp(a))` → `[3, 2, 2, 1]`;
  `[(1,'a'),(3,'c')].insert_ord_by_key((2,'z'), |x| x.0)` → `[(1,'a'),(2,'z'),(3,'c')]`.
- `Vector::dot` (debug feature).
- `From<[A; N]>` for Vector and HashSet (2.0). (OrdMap/HashMap/OrdSet: no array impl listed.)
- `IntoIterator for &mut Vector` (4.0).
- `Clone` for all iterators incl. consuming iterators (7.0.2), `Debug` for `ordmap::RangedIter`.
- `OrdSet` consuming iterator is double-ended and exact-size (im: neither).
- `PartialEq` between hash collections with different hasher/pointer types.
- bincode `Encode`/`Decode` (feature `bincode`), `triomphe`, `small-chunks` features.

## Removed / changed API

- `Hash`, `PartialOrd`, `Ord` for HashMap and HashSet removed (2.0) — they were inconsistent
  with `Eq` (see hashing.md).
- `ExactSizeIterator` removed from `OrdMap::range` (4.0); `range` returns `RangedIter`.
- `difference`, `difference_with`, `difference_with_key` deprecated (2.0.1), still symmetric.
- Debug bounds relaxed (`K: Debug, V: Debug` only).

## Behavioural differences observed (im-rc 15.1.0 → imbl 7.0.2)

| probe | im-rc | imbl |
|---|---|---|
| `{3:"self"}.union(100-entry map with 3:"other")` | "other" | "self" |
| `OrdMap::unions([{1:a},{1:b,2:b},{1:c}])` | `{1:b,2:b}` | `{1:a,2:b}` |
| `Sum` of `[{1:1},{1:2,2:2}]` (OrdMap) | `{1:2,2:2}` | `{1:1,2:2}` |
| `ptr_eq` of two freshly created empty maps/sets | false | true (Vector: false in both) |
| `om.range(15..30).size_hint()` (1 item) | `(3, Some(3))` | `(0, Some(3))` |
| `Vector::skip(4)` on len 3 | panics | `[]` |
| `Vector::truncate(4)` on len 3 | panics | no-op |
| `focus().split_at(len)` | panics | `(all, empty)` |
| `focus().narrow(1..9)` message | `range end index 9 out of range for slice of length 3` | `vector::Focus::narrow: range out of bounds` |
| `focus_mut().swap(0, 9)` / `pair(1, 7, ..)` message | `index out of bounds` | `index out of bounds or overlapping` |
| OrdSet `==` / `diff` with Ord-equal but PartialEq-unequal elements | uses PartialEq (unequal, Update item) | uses Ord (equal, no item) |
| `OrdMap` insert with a panicking `Ord` mid-way (5 entries) | panic propagates, map intact | completed without reaching the panic (fewer comparisons) |
| `OrdSet<String>` collected from 11 items under Miri | UB reported (RUSTSEC-2023-0126) | clean |

Identical in both: all panic texts not listed above, set-algebra names, union-with closure
argument order, inclusive `get_prev`/`get_next`, non-panicking inverted ranges, Debug formats,
Vector hash without length prefix, unstable `Vector::sort`, `Vector::sort` of 140 elements
flagged by Miri (see advisories.md).

## Fixes listed in the imbl changelog that imply im 15.1 bugs (not reproduced black-box here)

- 1.0.0: wrong results when deleting from large OrdMap/OrdSet; iteration over OrdMap/OrdSet
  could skip elements.
- 2.0.0: "several critical bugs in Vector" (imbl PRs #34, #37).
- 4.0.0: stacked-borrows violations in Vector.
- 4.0.1: bounds checks of `Focus::narrow` / `Focus::split_at`.
- 5.0.0: `Vector::skip` corner cases.
- 7.0.1: off-by-one index check that could cause invalid memory access.
- 7.0.2: `OrdSet` consuming iterator `len()` panicked; `OrdMap::diff` (and diff-backed
  `PartialEq`) could miss differences right after shared nodes.
The perennial test suite should include large-collection delete/iterate, Focus bounds and
diff-after-shared-structure cases, since these were real defects in the lineage.
