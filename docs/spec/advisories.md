# Security advisories and the negative tests they imply

Texts summarised in the spec author's own words from rustsec.org (accessed 2026-12-01). For each,
a black-box recipe that perennial's negative tests must show is safe (no UB under Miri, no
double drop, no use-after-free, no abort), plus what the spec author actually reproduced.

Test harness used for the recipes (describe, do not copy): an element type `E` carrying a
unique serial number per instance (fresh on `new` and on every `clone`); a per-thread table
counts drops per serial; switches make `Drop` panic for one chosen key, `Clone` panic after N
calls, or `Ord::cmp` panic after N calls. Each probe runs inside `catch_unwind`, then drops the
collection(s), then asserts **no serial was dropped twice** (leaks are tolerated but reported).
Run natively and under `cargo +nightly miri run` with both the default (stacked borrows) and
`-Zmiri-tree-borrows` models.

## RUSTSEC-2023-0126 — im: aliasing violation in OrdSet insertion (unsound, INFO)

Advisory (reported 2023-02-04 as im-rs issue #207, issued 2026-08-10, no patch): inserting into
an `im::OrdSet` — e.g. collecting an iterator into one — breaks Rust's aliasing rules; Miri's
stacked-borrows checker flags a read through a shared borrow that a unique borrow had already
invalidated, inside the element-shifting step of insertion in the chunk dependency. Reachable
from safe code.

Reproduced black-box (spec-lab program `e10_ordset_collect`): collecting `(0..11).map(|x|
x.to_string())` into `im::OrdSet<String>` under `cargo +nightly miri run` → Miri reports
"Undefined Behavior: attempting a read access ... but that tag does not exist in the borrow
stack". Same result for `im_rc::OrdSet<String>`. `imbl::OrdSet<String>` passes (len 11).
Negative test for perennial: the same collect (and inserts of 1..=200 Strings in ascending,
descending and interleaved order into OrdSet and OrdMap) must pass Miri in both borrow models.

## RUSTSEC-2026-0248 — im is unmaintained; RUSTSEC-2026-0250 — im-rc is unmaintained (INFO)

Reported 2026-05-03, issued 2026-08-10, all versions, no patch: the upstream repository was
archived by its owner on 2026-05-03. For im, the advisory names imbl as the maintained fork; for
im-rc it states that no maintained alternative is known. No code-level trigger; the negative
test is simply that perennial does not depend on im, im-rc, sized-chunks or bitmaps.

## RUSTSEC-2026-0251 — sized-chunks is unmaintained (INFO)

Reported 2026-05-03, issued 2026-08-10: repository archived; advisory suggests the
`imbl-sized-chunks` fork. im/im-rc 15.1.0 depend on `sized-chunks ^0.6.4` (crates.io
dependency list), so every im user inherits RUSTSEC-2026-0255 below. imbl 7.0.2 depends on
`imbl-sized-chunks ^0.2.0` instead, and 7.0.2 also dropped `bitmaps` (RUSTSEC-2026-0247
unmaintained, RUSTSEC-2025-0167 unsound — named in the imbl changelog).

## RUSTSEC-2026-0255 — sized-chunks: panic-safety unsoundness (use-after-free / double free)

Advisory (reported 2026-08-11, issued 2026-08-12, affects sized-chunks ≤ 0.7.0, no patch;
CWE-415, CWE-416): several container methods of the chunk library — clearing, and dropping a
prefix or suffix of elements — destroy elements *before* updating their length/boundary
bookkeeping. If an element's destructor panics part-way, the bookkeeping is never updated, the
container still believes the already-destroyed elements are alive, and its own destructor later
destroys them again: a double free / use-after-free reachable from safe code via
`catch_unwind` with a panicking `Drop`. Affected function names listed by the advisory: the
`clear`, `drop_left` and `drop_right` methods of the fixed-size chunk, ring buffer and inline
array types (ring buffer needs a non-default feature). Distinct from the 2020 advisory below.

Black-box recipes for perennial (each with element counts 5, 140 and 300, and with the
panicking element at the first, middle and last position; for Vector also at chunk-boundary
positions 63, 64, 127, 128):
1. Vector `clear()` with one panicking `Drop`, then drop the vector.
2. Vector `truncate(1)` and `split_off(1)`-then-drop-right-part with one panicking `Drop`.
3. Vector `remove(0)` / `pop_front` / `pop_back` where the removed element's `Drop` panics.
4. Dropping a whole Vector / OrdMap / OrdSet / HashMap / HashSet whose element `Drop` panics.
5. OrdSet/OrdMap `clear()`, `remove`, `without_min`, `split`, `take`, `skip` with a panicking
   `Drop` in the removed part.
6. HashMap/HashSet `clear()` and `remove` with a panicking `Drop`.
7. The same operations on a *shared* collection (clone first, then mutate one copy), so that
   copy-on-write paths are exercised.

What the spec author observed with im-rc 15.1.0 and imbl 7.0.2 (programs `e09_panic_safety`,
native n = 5 and 300; Miri tree-borrows n = 5 and 140): **no double drop was detected** through
the public collection API in any of recipes 1–6 — the vulnerable chunk methods were not reached
by these call paths (or the panic propagated before bookkeeping mattered). HashMap `clear()` with
a panicking `Drop` **leaks** the not-yet-dropped elements (observed 2–109 leaked elements
depending on size; Miri reports the leaked allocations). Leaking is memory-safe, but perennial
should prefer dropping the remaining elements. The advisory is therefore not reproduced
black-box at the im API level; perennial's tests must still cover the recipes, because they are
exactly the pattern the advisory describes.

## Panic-safety of Clone and Ord (no advisory; same family)

Recipes (all observed safe in im-rc and imbl, no double drops, collection still usable):
- Clone the collection, set `Clone` to panic after N calls, then mutate the copy
  (`Vector::set`/`IndexMut`/`insert` in the middle, `OrdSet::insert`, `HashMap::insert`).
  Observed: the panic propagates; both copies remain valid with their original lengths.
- `Ord::cmp` panics during `OrdMap::insert` / `remove`: map remains valid with the old contents
  (observed len and iteration count unchanged).
- `Ord::cmp` panics during `Vector::sort` of a shared clone: both vectors keep all elements.
Negative tests must assert, after the caught panic: `len()` equals the number of elements
iteration yields, every element is dropped exactly once at the end, and Miri is clean.

## RUSTSEC-2020-0041 — sized-chunks (fixed in 0.6.3; background)

Several soundness bugs in the chunk/inline-array types: missing array-size checks on some
constructors and `Clone`/`insert_from` not being panic-safe with a panicking iterator. Fixed
before im 15.1's minimum dependency version (`^0.6.4`). Included because it shows the same
panic-safety pattern; recipe: build collections from iterators whose `next()` panics midway
(`FromIterator`, `Extend`, `append` of a lazily produced vector) and check drop counts.

## Additional finding (no advisory): Vector::sort is flagged by Miri

Program `e13_sort_miri`: `let mut v: Vector<i64> = (0..140).rev().collect(); v.sort();`
- im-rc 15.1.0: Miri reports Undefined Behavior (stacked borrows: "trying to retag ... for
  SharedReadOnly permission ... tag does not exist in the borrow stack"; tree borrows: "write
  access through <tag> ... is forbidden").
- imbl 7.0.2: the same two reports.
- 40 elements: clean in both crates and both models. The difference is size-related (the
  140-element vector no longer fits in a single chunk).
Negative test: sorting (`sort`, `sort_by`) vectors of 0, 1, 2, 63, 64, 65, 128, 129, 140, 1000
elements, ascending/descending/random, must pass Miri in both models.
