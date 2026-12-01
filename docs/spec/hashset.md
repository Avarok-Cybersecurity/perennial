# HashSet

`pub struct HashSet<A, S = RandomState>` (im/im-rc, module `hashset`, root re-export). imbl:
`GenericHashSet<A, S, P>` and `type HashSet<A>`. An unordered persistent set with the same
trie structure, iteration-order rules and hasher rules as `HashMap` (see `hashing.md`).

## Constructors / hasher

- `impl<A> HashSet<A, RandomState>`: `pub fn new() -> Self`; im-rc `pool`:
  `pub fn with_pool(pool: &HashSetPool<A>) -> Self`.
- `impl<A> HashSet<A, RandomState> where A: Hash + Eq + Clone`: `pub fn unit(a: A) -> Self`.
- `impl<A, S> HashSet<A, S>`:
  - `pub fn with_hasher<RS>(hasher: RS) -> Self where Rc<S>: From<RS>` (im: `Arc<S>`; imbl:
    `pub fn with_hasher(hasher: S) -> Self`)
  - `pub fn with_pool_hasher<RS>(pool: &HashSetPool<A>, hasher: RS) -> Self where Rc<S>: From<RS>` [im-rc]
  - `pub fn hasher(&self) -> &Rc<S>` (im `&Arc<S>`, imbl `&S`)
  - `pub fn new_from<A1>(&self) -> HashSet<A1, S> where A1: Hash + Eq + Clone` — empty set sharing
    the hasher (imbl names the parameter `A2`)
  - `pub fn pool(&self) -> &HashSetPool<A>` [im-rc]
  - `pub fn is_empty(&self) -> bool`, `pub fn len(&self) -> usize` — O(1)
  - `pub fn ptr_eq(&self, other: &Self) -> bool` — O(1); observed two empty sets → false in im,
    true in imbl
  - `pub fn clear(&mut self)` — O(n)
  - `pub fn iter(&self) -> Iter<'_, A>` — order as described in hashing.md

There is **no** `iter_mut` (removed in im 15.0 because mutating hashed values would corrupt the
set) and no `get` method in any of the three crates.

## Queries — `impl<A, S> HashSet<A, S> where A: Hash + Eq, S: BuildHasher`

- `pub fn contains<BA>(&self, a: &BA) -> bool where BA: Hash + Eq + ?Sized, A: Borrow<BA>` —
  O(log n). imbl: `contains<Q>(&self, value: &Q) where Q: Hash + Equivalent<A> + ?Sized`.
- `pub fn is_subset<RS>(&self, other: RS) -> bool where RS: Borrow<Self>` — O(n log n).
- `pub fn is_proper_subset<RS>(&self, other: RS) -> bool where RS: Borrow<Self>` — subset and
  strictly smaller. Observed `{1}.is_subset({1,2})` → true; `{1,2}.is_proper_subset({1,2})` →
  false.

## Mutation and persistent ops — `impl<A, S> HashSet<A, S> where A: Hash + Eq + Clone, S: BuildHasher`

| signature | behaviour |
|---|---|
| `pub fn insert(&mut self, a: A) -> Option<A>` | returns the previously stored equal value, if any, and stores the **new** value in its place (observed: inserting `T(1,"first")` then `T(1,"second")` returns `Some(T(1,"first"))` and the set holds `T(1,"second")`); plain `Some(1)` for ints |
| `pub fn remove<BA>(&mut self, a: &BA) -> Option<A> where BA: Hash + Eq + ?Sized, A: Borrow<BA>` | removed value or `None` |
| `pub fn update(&self, a: A) -> Self` | persistent insert |
| `pub fn without<BA>(&self, a: &BA) -> Self` (same bounds as remove) | persistent remove |
| `pub fn retain<F>(&mut self, f: F) where F: FnMut(&A) -> bool` | O(n log n) |
| `pub fn union(self, other: Self) -> Self` | O(n log n) |
| `pub fn unions<I>(i: I) -> Self where I: IntoIterator<Item = Self>, S: Default` | |
| `pub fn difference(self, other: Self) -> Self` | **symmetric difference** (alias); imbl: deprecated |
| `pub fn symmetric_difference(self, other: Self) -> Self` | |
| `pub fn relative_complement(self, other: Self) -> Self` | elements of self not in other; O(m log n) |
| `pub fn intersection(self, other: Self) -> Self` | |

Insert/remove/update/without are O(log n). Observed with `a = {1,2,3}`, `b = {3,4}`:
`difference` → `{1,2,4}`, `relative_complement` → `{1,2}`, `a * b` → `{3}`.
Which of two equal-but-distinguishable elements survives `union`/`intersection` is described in
`set-algebra.md`.

## Iterators

- `hashset::Iter<'a, A>`: Item `&'a A`; Iterator, ExactSizeIterator, FusedIterator (imbl + Clone).
- `hashset::ConsumingIter<A>`: Item `A`; Iterator, ExactSizeIterator, FusedIterator (imbl 7.0.2 +
  Clone). Not double-ended.

## Trait implementations (im 15.1)

- `Clone where A: Clone` (O(1)); `Default where S: BuildHasher + Default`.
- `Debug` — set format `{8, 2, 10, ...}` in iteration (hash) order; empty `{}`. Stable-Rust bound
  `A: Hash + Eq + Debug, S: BuildHasher` (a nightly-only specialised impl requiring `Ord`
  exists on docs.rs only). imbl: `A: Debug`.
- `PartialEq where A: Hash + Eq, S: BuildHasher + Default`, `Eq` — content equality.
  imbl: `PartialEq<GenericHashSet<A, S2, P2>>`.
- `PartialOrd`/`Ord` [im only] (`A: Hash + Eq + Clone + (Partial)Ord`, `S: BuildHasher + Default`)
  — lexicographic over iteration order (hasher-dependent). Removed in imbl.
- `Hash` [im only] (`A: Hash + Eq`, `S: BuildHasher + Default`) — hashes elements in iteration
  order. Removed in imbl.
- `Add` (union) and `Mul` (intersection), each for `HashSet<A, S>` and `&HashSet<A, S>`,
  Output = `HashSet<A, S>`.
- `Sum where S: BuildHasher + Default` — union of all.
- `Extend<R> where A: Hash + Eq + Clone + From<R>` — converts each item with `From`.
- `FromIterator<RA> where A: Hash + Eq + Clone + From<RA>, S: BuildHasher + Default`.
  Duplicates: the **last** equal item is kept (observed `from(vec![T(1,"a"),T(1,"b")])` →
  `{T(1,"b")}`).
- `IntoIterator for HashSet<A, S>` (Item `A`) and `for &'a HashSet<A, S>` (Item `&'a A`).
- `From` (target `S: BuildHasher + Default`): `Vec<A>`, `&Vec<A>`, `&[A]`, `BTreeSet<A>`
  (by ref only in im: `From<&BTreeSet<A>>`), `std::collections::HashSet<A>` and `&` of it,
  `Vector<A>` and `&Vector<A>`, `OrdSet<A>` and `&OrdSet<A>` (needs `A: Ord`),
  `From<&HashSet<&A, SA>> for HashSet<OA, SB>` (owning copy via `ToOwned`); into OrdSet:
  `OrdSet<A>: From<HashSet<A, S>>`, `From<&HashSet<A, S>>`. imbl adds `From<[A; N]>`.
- Feature impls: `Serialize` as a sequence, `Deserialize` from a sequence (duplicates collapse,
  observed `[1,1,2]` → 2 elements); `Arbitrary<'a>`; quickcheck (im, imbl); bincode (imbl).

## Pool type [im-rc `pool`]

`HashSetPool<A>`: `new(size: usize)`, `fill(&self)`, `pool_size(&self) -> usize`, Clone, Default.

Method count (distinct inherent names on docs.rs): im-rc 27, im 24, imbl 24.
