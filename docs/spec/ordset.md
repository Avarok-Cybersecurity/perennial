# OrdSet

`pub struct OrdSet<A>` (im/im-rc, module `ordset`, root re-export). imbl: `GenericOrdSet<A, P>`
+ `type OrdSet<A>`. A persistent sorted set; iteration ascending. Docs: O(log n) for most ops.

Example: `s = ordset![10, 20, 30]`.

## `impl<A> OrdSet<A>` (no bounds)

- `pub fn new() -> Self`; `pub fn with_pool(pool: &OrdSetPool<A>) -> Self` [im-rc `pool`]
- `pub fn unit(a: A) -> Self`
- `pub fn is_empty(&self) -> bool`, `pub fn len(&self) -> usize` — O(1)
- `pub fn ptr_eq(&self, other: &Self) -> bool` — O(1); two empty sets: im false, imbl true
- `pub fn pool(&self) -> &OrdSetPool<A>` [im-rc]
- `pub fn clear(&mut self)` — O(n)

## `impl<A> OrdSet<A> where A: Ord`

| signature | behaviour | time |
|---|---|---|
| `pub fn get_min(&self) -> Option<&A>` / `pub fn get_max(&self) -> Option<&A>` | `None` if empty | O(log n) |
| `pub fn iter(&self) -> Iter<'_, A>` | ascending | |
| `pub fn range<R, BA>(&self, range: R) -> RangedIter<'_, A> where R: RangeBounds<BA>, A: Borrow<BA>, BA: Ord + ?Sized` | elements inside `range` | |
| `pub fn diff<'a>(&'a self, other: &'a Self) -> DiffIter<'_, A>` | edits turning self into other | O(n) minus shared |
| `pub fn contains<BA>(&self, a: &BA) -> bool where BA: Ord + ?Sized, A: Borrow<BA>` | | O(log n) |
| `pub fn get<Q>(&self, value: &Q) -> Option<&A> where Q: Comparable<A> + ?Sized` [imbl ≥2.0.3] | stored element equal to `value` | O(log n) |
| `pub fn get_prev(&self, key: &A) -> Option<&A>` | greatest element **≤** key (im takes `&A`; imbl ≥3.0: `get_prev<Q>(&self, value: &Q)` generic) | not stated |
| `pub fn get_next(&self, key: &A) -> Option<&A>` | least element **≥** key (same signature notes) | not stated |
| `pub fn is_subset<RS>(&self, other: RS) -> bool where RS: Borrow<Self>` | | O(n log m) |
| `pub fn is_proper_subset<RS>(&self, other: RS) -> bool where RS: Borrow<Self>` | subset and strictly smaller | O(n log m) |

Observed: `get_prev/get_next`: 5 → `(None, Some(10))`, 10 → `(Some(10), Some(10))`,
15 → `(Some(10), Some(20))`, 35 → `(Some(30), None)`. `range(15..)` → `[20, 30]`;
`range(..20).rev()` → `[10]`. `ordset![1].is_subset(ordset![1,2])` → true,
`ordset![1].is_proper_subset(ordset![1])` → false, `ordset![1,2].is_subset(&ordset![1])` → false.
Inverted/empty ranges yield nothing (no panic), like OrdMap.

## `impl<A> OrdSet<A> where A: Ord + Clone`

| signature | behaviour | time |
|---|---|---|
| `pub fn insert(&mut self, a: A) -> Option<A>` | returns the previously stored equal element and stores the new one in its place (observed `T(1,"first")` → `T(1,"second")`) | O(log n) |
| `pub fn remove<BA>(&mut self, a: &BA) -> Option<A> where BA: Ord + ?Sized, A: Borrow<BA>` | | O(log n) |
| `pub fn remove_min(&mut self) -> Option<A>` / `pub fn remove_max(&mut self) -> Option<A>` | `None` when empty | O(log n) |
| `pub fn update(&self, a: A) -> Self` | persistent insert | O(log n) |
| `pub fn without<BA>(&self, a: &BA) -> Self` | persistent remove | O(log n) |
| `pub fn without_min(&self) -> (Option<A>, Self)` / `pub fn without_max(&self) -> (Option<A>, Self)` | | O(log n) |
| `pub fn union(self, other: Self) -> Self` | | O(n log n) |
| `pub fn unions<I>(i: I) -> Self where I: IntoIterator<Item = Self>` | | O(n log n) |
| `pub fn difference(self, other: Self) -> Self` | **symmetric difference** alias (imbl: deprecated) | O(n log n) |
| `pub fn symmetric_difference(self, other: Self) -> Self` | | O(n log n) |
| `pub fn relative_complement(self, other: Self) -> Self` | in self, not in other | O(m log n) |
| `pub fn intersection(self, other: Self) -> Self` | | O(n log n) |
| `pub fn split<BA>(self, split: &BA) -> (Self, Self)` | elements `< split`, elements `> split` (equal one dropped); consumes self | O(n) |
| `pub fn split_member<BA>(self, split: &BA) -> (Self, bool, Self)` | plus whether `split` was present | O(n) |
| `pub fn take(&self, n: usize) -> Self` / `pub fn skip(&self, n: usize) -> Self` | n smallest / all but n smallest | O(n) |

Observed: `insert(1)` twice on empty → `(None, Some(1))`; `remove(&1)` twice → `(Some(1), None)`.
`remove_min`, `remove_max` on `s` → `Some(10)`, `Some(30)`, leaving `{20}`; on empty → `None`.
`without_min()` → `(Some(10), {20,30})`. `split(&20)` → `({10},{30})`;
`split_member(&20)` → `({10}, true, {30})`; `split_member(&25)` → `({10,20}, false, {30})`;
`take(1)` → `{10}`, `skip(1)` → `{20,30}`, `take(10)` → all, `skip(10)` → `{}`.
With `a = {1,2,3}`, `b = {3,4}`: `difference` = `symmetric_difference` → `{1,2,4}`;
`relative_complement` → `{1,2}`; `intersection` → `{3}`; `a + b` → `{1,2,3,4}`; `a * b` → `{3}`.

## Diff

`pub enum DiffItem<'a, A> { Add(&'a A), Update { old: &'a A, new: &'a A }, Remove(&'a A) }` —
Debug, PartialEq, Eq. `DiffIter<'a, A>`: Iterator<Item = DiffItem<'a, A>> (imbl:
`DiffIter<'a, 'b, A, P>`, also FusedIterator). Ascending order. Observed:
`s.diff(&ordset![10, 25, 30, 40])` → `Remove(20)`, `Add(25)`, `Add(40)`. `Update` appears for
elements that are equal under `Ord` but unequal under `PartialEq`: with `U(i32,&str)` ordered by
the number only and a derived `PartialEq`, `{U(1,"x"),U(2,"y")}.diff({U(1,"z"),U(2,"y")})` →
`[Update { old: U(1, "x"), new: U(1, "z") }]` in im; imbl 7 reports nothing (it compares with
`Ord` only) — and correspondingly `==` is false in im, true in imbl.

## Iterators

| type | Item | traits (im 15.1) |
|---|---|---|
| `ordset::Iter<'a, A>` | `&'a A` | Iterator, DoubleEndedIterator, ExactSizeIterator (imbl + Clone) |
| `ordset::RangedIter<'a, A>` | `&'a A` | Iterator, DoubleEndedIterator (no ExactSize) |
| `ordset::ConsumingIter<A>` | `A` | **Iterator only** in im (no `rev`, no `len`); imbl 7.0.2: also DoubleEndedIterator, ExactSizeIterator, FusedIterator, Clone |

Observed: `s.iter().rev()` → `[30,20,10]`, `iter().len()` → 3; `into_iter()` ascending.

## Trait implementations (im 15.1)

- `Clone` (no bounds, O(1)), `Default`.
- `Debug where A: Ord + Debug` — `{1, 2, 3}`, `{}`.
- `PartialEq where A: Ord` (note: uses `Ord` only), `Eq where A: Ord + Eq`, `PartialOrd where A: Ord`,
  `Ord where A: Ord`, `Hash where A: Ord + Hash` — see `ordering-and-equality.md`.
- `Add` (union) and `Mul` (intersection) for `OrdSet<A>` and `&OrdSet<A>` (`A: Ord + Clone`).
- `Sum` (union of all). Observed `[{T(1,"a")}, {T(1,"b")}].sum()` → `{T(1,"b")}`.
- `Extend<R> where A: Ord + Clone + From<R>`; `FromIterator<R>` (same bounds; last duplicate kept,
  observed `from(vec![T(1,"a"),T(1,"b")])` → `{T(1,"b")}`).
- `IntoIterator` for `OrdSet<A>` (ConsumingIter) and `&'a OrdSet<A>` (Iter, `A: 'a + Ord`).
- `From`: `Vec<A>`, `&Vec<A>`, `&[A]`, `BTreeSet<A>`, `&BTreeSet<A>`, `std HashSet<A>` and `&` of it,
  im `HashSet<A, S>` and `&` of it, `From<&OrdSet<&A>> for OrdSet<OA>` (via ToOwned); into HashSet:
  `HashSet<A, S>: From<OrdSet<A>>`, `From<&OrdSet<A>>`.
- Feature impls: Serialize as a sequence, Deserialize from a sequence (duplicates collapse, order
  irrelevant); Arbitrary; quickcheck; bincode (imbl).

Pool type [im-rc `pool`]: `OrdSetPool<A>`: `new(size)`, `fill`, `pool_size`, Clone, Default.

Method count (distinct inherent names on docs.rs): im-rc 36, im 34, imbl 35.
