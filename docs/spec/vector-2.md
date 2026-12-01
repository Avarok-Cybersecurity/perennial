# Vector — part 2: Focus, FocusMut, iterators, trait impls

## Focus<'a, A> (im: `pub enum Focus<'a, A>`, variants hidden; imbl: `Focus<'a, A, P>`)

A read-only cursor over a vector (or a sub-range of one) that remembers the last leaf it
visited so nearby indexed reads are fast. The docs present it as the tool for many
mostly-local index lookups; plain forward/backward iteration should use `iter()` (which the docs
say is itself built on a focus). It is a "view": narrowing or splitting it never changes the
vector. Methods take `&mut self` for reads because the cursor state moves.

`impl<'a, A> Focus<'a, A> where A: Clone + 'a`:
- `pub fn new(vector: &'a Vector<A>) -> Self` — same as `vector.focus()`.
- `pub fn len(&self) -> usize`, `pub fn is_empty(&self) -> bool` — length of the *viewed range*.
- `pub fn get(&mut self, index: usize) -> Option<&A>` — index relative to the view.
- `pub fn index(&mut self, index: usize) -> &A` — panics out of range. Observed message (im and
  imbl): `"index out of bounds"`.
- `pub fn chunk_at(&mut self, index: usize) -> (Range<usize>, &[A])` — the contiguous slice
  containing `index` and the index range (relative to the view) that slice covers. Observed:
  `vector![10,20,30].focus().chunk_at(1)` → `(0..3, [10, 20, 30])`; on a 300-element collected
  vector `chunk_at(130)` → `(128..192, <64 elements>)`. Out of range panics
  `"vector::Focus::chunk_at: index out of bounds"`.
- `pub fn narrow<R>(self, range: R) -> Self where R: RangeBounds<usize>` — restrict the view
  like `&slice[range]`. Panics if the range is not inside the current view. Observed messages:
  im `narrow(1..9)` on len 3 → `"range end index 9 out of range for slice of length 3"`;
  imbl → `"vector::Focus::narrow: range out of bounds"`.
- `pub fn split_at(self, index: usize) -> (Self, Self)` — views `[0, index)` and `[index, len)`.
  Observed: im panics for `index >= len` (even `index == len`) with
  `"vector::Focus::split_at: index out of bounds"`; imbl (fixed in 4.0.1) accepts `index == len`
  (right part empty) and panics only for `index > len` with the same message.
- Traits: `Clone`; `From<FocusMut<'a, A>>`; `IntoIterator` (Item = `&'a A`, iterates the view).

## FocusMut<'a, A> (`pub enum FocusMut<'a, A>`, variants hidden)

A mutable focus. Only one can be created per vector at a time (it holds `&mut Vector`), but it
can be split into non-overlapping sub-foci which each keep the vector borrowed.

`impl<'a, A> FocusMut<'a, A> where A: Clone + 'a`:
- `pub fn new(vector: &'a mut Vector<A>) -> Self`
- `pub fn len(&self) -> usize`, `pub fn is_empty(&self) -> bool`
- `pub fn get(&mut self, index: usize) -> Option<&A>`
- `pub fn get_mut(&mut self, index: usize) -> Option<&mut A>`
- `pub fn index(&mut self, index: usize) -> &A` — panics out of range (`"index out of bounds"`).
- `pub fn index_mut(&mut self, index: usize) -> &mut A` — panics out of range
  (`"index out of bounds"`).
- `pub fn set(&mut self, index: usize, value: A) -> Option<A>` — returns the replaced value, or
  `None` (and does nothing) when out of range. Observed: `set(0,1)` → `Some(10)`, `set(9,1)` →
  `None`.
- `pub fn swap(&mut self, a: usize, b: usize)` — equal indices: no-op. Out of range panics;
  observed messages: im `"index out of bounds"`, imbl `"index out of bounds or overlapping"`.
- `pub fn pair<F, B>(&mut self, a: usize, b: usize, f: F) -> B where F: FnMut(&mut A, &mut A) -> B`
  — two simultaneous mutable references. Equal indices panic
  `"vector::FocusMut::pair: indices cannot be equal!"`; out of range panics (im:
  `"index out of bounds"`, imbl: `"index out of bounds or overlapping"`).
- `pub fn triplet<F, B>(&mut self, a: usize, b: usize, c: usize, f: F) -> B where F: FnMut(&mut A, &mut A, &mut A) -> B`
  — any two equal indices panic `"vector::FocusMut::triplet: indices cannot be equal!"`.
- `pub fn chunk_at(&mut self, index: usize) -> (Range<usize>, &mut [A])`
- `pub fn narrow<R>(self, range: R) -> Self where R: RangeBounds<usize>`
- `pub fn split_at(self, index: usize) -> (Self, Self)` — same bounds rules as `Focus`.
- `pub fn unmut(self) -> Focus<'a, A>`
- Traits: `IntoIterator` (Item = `&'a mut A`); `Focus: From<FocusMut>`.

Observed sequence on `vector![10,20,30]`: `set(0,1)`, `set(9,1)`, `swap(1,2)`,
`pair(0,1, swap)` → vector `[30, 1, 20]`. Splitting `focus_mut().split_at(1)` and writing 0 at
index 0 of each half → `[0, 0, 30]`.

## Iterator types

| type | Item | traits |
|---|---|---|
| `vector::Iter<'a, A>` | `&'a A` | Iterator, DoubleEndedIterator, ExactSizeIterator, FusedIterator; imbl also Clone (im 15.1 iterators implement neither Clone nor Debug) |
| `vector::IterMut<'a, A>` | `&'a mut A` | Iterator, DoubleEndedIterator, ExactSizeIterator, FusedIterator |
| `vector::ConsumingIter<A>` | `A` | Iterator, DoubleEndedIterator, ExactSizeIterator, FusedIterator; imbl 7.0.2 adds Clone |
| `vector::Chunks<'a, A>` | `&'a [A]` | Iterator, DoubleEndedIterator, FusedIterator |
| `vector::ChunksMut<'a, A>` | `&'a mut [A]` | Iterator, DoubleEndedIterator, FusedIterator |
| `vector::rayon::ParIter<'a, A>` / `ParIterMut<'a, A>` [im with `rayon`, imbl] | `&A` / `&mut A` | ParallelIterator, IndexedParallelIterator |

Rayon: `impl<'a, A> IntoParallelRefIterator<'a> for Vector<A>` and
`IntoParallelRefMutIterator<'a>`, so `v.par_iter()` / `v.par_iter_mut()` work; order-preserving
indexed parallel iteration.

Observed: `v.iter().rev()` → `[30,20,10]`; `iter().len()` → 3; `nth_back(0)` → `Some(30)`;
`into_iter().rev()` → `[30,20,10]`; `iter_mut` add 1 → `[11,21,31]`.

## Trait implementations (im 15.1; imbl differences marked)

- `Clone` — O(1); docs: "O(1), or O(n) with a very small, bounded n for an inline vector".
- `Default` — empty. `Debug` (`A: Debug`; im requires `A: Clone + Debug`) — list format
  `[10, 20, 30]`, `[]`, pretty `{:#?}` one element per line (exactly like `Vec`).
- `PartialEq` (`A: Clone + PartialEq`), `Eq`, `PartialOrd`, `Ord` — element-wise lexicographic,
  see `ordering-and-equality.md`.
- `Hash` (`A: Clone + Hash`) — feeds each element in order, **no length prefix** (differs from
  `Vec`/slices); see `ordering-and-equality.md`.
- `Index<usize>` (Output = A) — panics out of range with
  `"Vector::index: index out of bounds: {index} < {len}"`, e.g. `"... 3 < 3"`, `"... 1000 < 1000"`.
- `IndexMut<usize>` — panics `"Vector::index_mut: index out of bounds"`.
- `Add for Vector<A>` and `Add for &Vector<A>` (Output = Vector<A>) — concatenation, O(log n).
- `Sum` — concatenation of all vectors in order.
- `Extend<A>` — push_back each item. `FromIterator<A>` — O(n).
- `IntoIterator for Vector<A>` (ConsumingIter), `for &'a Vector<A>` (Iter);
  [imbl ≥4.0] also `for &'a mut Vector<A>` (IterMut).
- `From<Vec<A>>`, `From<&Vec<A>>`, `From<&[A]>`, `From<&Vector<&A>> for Vector<OA>` where
  `A: ToOwned<Owned = OA>, OA: Borrow<A> + Clone` (clones out of a vector of references);
  [imbl] `From<[A; N]>`.
- Conversions into other collections: `HashSet<A, S>: From<Vector<A>>` and `From<&Vector<A>>`
  (added in im 15.1.0).
- Feature impls: `Serialize` (as a sequence) / `Deserialize` (from a sequence); `Arbitrary<'a>`;
  quickcheck `Arbitrary` (im, imbl); rayon traits above; imbl `Encode`/`Decode` (bincode).
- Auto traits: im-rc `!Send + !Sync`; im/imbl `Send`/`Sync` when `A: Send + Sync`.

## Panic message table (exact strings observed, im-rc 15.1.0 / imbl 7.0.2)

| call | message |
|---|---|
| `v[3]` (len 3) | `Vector::index: index out of bounds: 3 < 3` |
| `v[3] = x`, `update(3,..)`, `set(3,..)`, `swap(0,3)`, `update_in!` past end | `Vector::index_mut: index out of bounds` |
| `insert(4,..)` (len 3), `remove(3)`, `remove(0)` on empty | `assertion failed: index < self.len()` |
| `split_at(4)`, `split_off(4)`, `take(4)`, `slice(1..5)` (len 3) | `assertion failed: index <= self.len()` |
| `skip(4)`, `truncate(4)` (len 3) | im: `assertion failed: index <= self.len()`; imbl: no panic |
| `focus().split_at(i)` out of range | `vector::Focus::split_at: index out of bounds` |
| `focus().chunk_at(9)` | `vector::Focus::chunk_at: index out of bounds` |
| `focus().index(5)`, `focus_mut().index_mut(9)` | `index out of bounds` |
| `focus_mut().pair(1,1,..)` | `vector::FocusMut::pair: indices cannot be equal!` |
| `focus_mut().triplet(0,1,0,..)` | `vector::FocusMut::triplet: indices cannot be equal!` |
