# Documented performance and complexity claims

Every claim the targets make about speed or complexity, with where it is stated. Paraphrased;
short figures quoted. "crate docs" = the crate-root page on docs.rs (identical text in im and
im-rc 15.1.0; imbl 7.0.2 carries the same text unless noted).

## Speed comparisons

| claim | where |
|---|---|
| OrdMap "currently tends to run 2-3x slower" than its std counterpart (BTreeMap) on basic operations | crate docs, "Why would I want this?" |
| HashMap is "almost neck and neck" with std HashMap on basic operations | crate docs, same paragraph |
| The maps generally perform similarly to std but "a bit slower" on basic operations; the payoff is cheap copies and structural sharing | crate docs |
| `Vec` beats `Vector` at memory use, indexing and back-of-list operations; `Vector` never matches `Vec` at what `Vec` is best at, but every operation stays reasonable, including copying and concatenation | crate docs |
| At small sizes `Vec` beats `Vector` even at Vector's strongest operations; the crossover is "usually in the vicinity of several hundred elements" | crate docs |
| `Vector` is "equivalent to `Vec`" until it outgrows a single chunk; vectors start as single chunks and "perform identically to Vec at small sizes" | crate docs; Vector struct docs |
| Until about 2 × 64 = 128 elements are pushed on one side, Vector is "a handful of arrays" with Vec/VecDeque-like performance; it preallocates four 64-element chunks ("equivalent to a Vec with an initial capacity of 256") | Vector struct docs, Performance Notes |
| Vector push/pop on both ends "blindingly fast, nearly on par with the native VecDeque" | Vector struct docs |
| In-place copy-on-write mutation of an unshared structure is "about an order of magnitude faster than immutable operations, almost as fast as std::collections's mutable data structures" | crate docs, "In-place Mutation" |
| im-rc (Rc) gives "approximately a 20-25% increase in general performance" over im (Arc) | crate docs, "Thread Safety" |
| If a structure is never cloned its data is never cloned, and it behaves like a mutable structure "with minimal performance differences (but still non-zero)" | crate docs, "When does cloning happen?" |
| A `Focus` over indices near each other runs "nearly an order of magnitude faster" than plain index lookups at length 1000; same speed as `Iter`, which is built on it; never faster than indexing below length 64 | Focus docs |
| `HashMap` `Entry` hashes the key once; entry ops never rehash; otherwise similar speed to `contains_key` + `insert` | hashmap::Entry docs |
| `HashMap::retain` / `HashSet::retain` are "slightly more efficient" than filtering through an iterator (no rehash) but still rebuild the tree | method docs |
| `Vector::insert`/`remove` in the middle cost a split, a push/pop and an append; for many inserts at one place build a vector and split/append instead; for many removals use `slice` | method docs |
| `diff` skips nodes shared between the two maps/sets, so diffing large mostly-shared structures is fast | OrdMap/OrdSet `diff` docs |
| Vector `sort` became approximately 2x faster in 15.0.0 | im CHANGELOG 15.0.0 |
| imbl: B-tree and HashMap performance improvements (7.0.0); lower HashMap/HashSet memory and faster iteration (6.1.0); OrdMap/OrdSet rewritten as a B+ tree "with significant performance improvements", no allocation for empty maps/sets (6.0.0); HashMap iterators avoid allocation (6.0.0) | imbl CHANGELOG |

## Complexity model stated by the docs

- O(log n) in this library is "generally" log base 64 ("64 times bigger to need one extra
  step"), so near O(1) in practice. Nodes hold up to 64 values (crate docs).
- `O(1)*` means amortised O(1); `Vector::push_back` in sequence is O(1) most of the time and
  O(log n) every 64th time.
- O(n log n) is the most expensive complexity in the library.

Collection summary table (crate docs):

| type | algorithm | constraints | order | insert/push | remove/pop | split | append | lookup |
|---|---|---|---|---|---|---|---|---|
| `Vector<A>` | RRB tree | Clone | insertion | O(1)* | O(1)* | O(log n) | O(log n) | O(log n) |
| `HashMap<K, V>` | HAMT | Clone + Hash + Eq | undefined | O(log n) | O(log n) | — | — | O(log n) |
| `OrdMap<K, V>` | B-tree | Clone + Ord | sorted | O(log n) | O(log n) | — | — | O(log n) |
| `HashSet<A>` | HAMT | Clone + Hash + Eq | undefined | O(log n) | O(log n) | — | — | O(log n) |
| `OrdSet<A>` | B-tree | Clone + Ord | sorted | O(log n) | O(log n) | — | — | O(log n) |

## Per-method complexity as documented (selection; full lists in the per-type files)

- O(1): `len`, `is_empty`, `ptr_eq`, `clone` (Vector: "O(1), or O(n) with a very small, bounded n
  for an inline vector"), `Vector::iter`, `iter_mut`, `leaves`, `focus`, `focus_mut`,
  `is_inline`.
- O(1)*: Vector `push_front`, `push_back`, `pop_front`, `pop_back`.
- O(log n): all single-key map/set ops (`get`, `insert`, `remove`, `update`, `without`, `alter`,
  `extract`, `entry`, `get_min`/`get_max`, `remove_min`/`remove_max`, `without_min/max`);
  Vector `get`, `set`, `update`, `swap`, `front`/`back`, `insert`, `remove`, `insert_ord`,
  `append`, `split_at`, `split_off`, `skip`, `take`, `truncate`, `slice`, `binary_search*`,
  `Index`, `IndexMut`, `Add`.
- O(n): `clear`, Vector `index_of`, `contains`, `retain`, `Extend`, `FromIterator`, `From<Vec>`;
  OrdSet `split`, `split_member`, `take`, `skip`; OrdMap/OrdSet `diff` (n = unshared elements).
- O(n log n): map/set `union*`, `unions*`, `intersection*`, `difference*`,
  `symmetric_difference*`, `is_submap*`, HashSet `is_subset`, HashMap/HashSet `retain`,
  Vector `sort`, `sort_by`.
- O(m log n), m = size of other: `relative_complement`; OrdSet `is_subset` O(n log m).
- Not stated: OrdMap `split`, `split_lookup`, `take`, `skip`, `range`, `get_prev/next`.

## Claims made in the project's planning notes (not by the targets)

None of the targets publishes benchmark numbers against rpds or imbl; the only quantitative
claims are the ratios above. Speed claims for perennial must be measured, not inherited.
