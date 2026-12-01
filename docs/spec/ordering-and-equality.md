# Equality, ordering, hashing and Debug format of every collection

All results below were observed on stable Rust 1.100 with im-rc 15.1.0 (im identical) and
imbl 7.0.2 unless a difference is stated. "Lexicographic" means: compare element by element in
iteration order; the first difference decides; if one sequence is a prefix of the other, the
shorter is `Less` — the same rule as `Iterator::cmp` / slices.

## Vector

- `PartialEq`/`Eq`: same length and element-wise `==`. No identity short-cut: a 300-element
  vector of `f64::NAN` is `!=` its own clone even though `ptr_eq` is true (observed in both
  crates); small vectors likewise.
- `PartialOrd`/`Ord`: lexicographic. Observed `[1,2] < [1,2,0]`; `[2] > [1,9]`;
  `[1.0, NaN].partial_cmp([1.0, 2.0])` → `None`.
- `Hash`: hashes each element in order with **no length prefix** — `hash(vector![1,2,3])` equals
  hashing `1`, `2`, `3` in sequence into the same hasher, and differs from `Vec`/slice hashing
  (observed). Empty vector hashes nothing (digest = fresh hasher's `finish()`). Same in imbl.
- `Debug`: `[10, 20, 30]`, `[]`; `{:#?}` prints one element per line with trailing commas,
  identical to `Vec`.

## OrdMap

- `PartialEq`: same keys (by `Ord`) with `==` values. **Shared structure is treated as equal
  without comparing the values inside it** (equality is computed from a diff that skips shared
  nodes): observed with `f64::NAN` values — a 300-entry map `==` its clone → true; a 1-entry map
  `==` its clone → true; but after `update(0, NAN)` on a clone the two are `!=` (the edited part is
  compared and NaN ≠ NaN). imbl behaves the same in these probes. A reimplementation should keep
  "a clone is always equal to its original" (reflexivity via shared structure).
- `PartialOrd`/`Ord`: lexicographic over ascending `(key, value)` pairs (observed identical to
  `a.iter().cmp(b.iter())`): `{1:9} > {0:0, 1:2}` (first pair 1 vs 0);
  `{1:1} < {1:2}`.
- `Hash` (`K: Ord + Hash, V: Hash`): feeds `(k, v)` for every entry in ascending order, no length
  prefix; differs from `BTreeMap`'s hash (which includes the length). Consistent with `Eq`.
- `Debug`: `{1: "a", 2: "b"}`, `{}`; pretty form like `BTreeMap`.

## OrdSet

- `PartialEq`: im 15.1 — equal when the sorted element sequences are pairwise equal under the
  element's `PartialEq` (with structure sharing short-cut as for OrdMap). imbl 7 — compares with
  `Ord` only. Observed difference with `U(i32,&str)` ordered by the number and derived `PartialEq`:
  `{U(1,"x")} == {U(1,"z")}` → false in im, true in imbl.
- `PartialOrd`/`Ord`: lexicographic ascending. Observed `{1,9} < {2}`; `{1} > {0,1}`
  (first elements 1 vs 0).
- `Hash` (`A: Ord + Hash`): elements in ascending order, no length prefix (≠ `BTreeSet` hash).
- `Debug`: `{1, 2, 3}`, `{}`.

## HashMap / HashSet

- `PartialEq`/`Eq`: content equality, independent of hasher instance and insertion order. No
  identity short-cut: a HashMap with NaN values is `!=` its own clone (observed, small and large,
  both crates).
- `PartialOrd`/`Ord`/`Hash` exist only in im/im-rc, follow the map's own iteration order, and are
  therefore inconsistent with `Eq` across hasher instances — see `hashing.md`.
- `Debug`: iteration order, `{3: 30, 11: 110, ...}` / `{8, 2, 10, ...}`, `{}` when empty.

## Diff and Entry types

- `ordmap::DiffItem` Debug: `Add(40, "d")`, `Remove(30, "c")`,
  `Update { old: (20, "b"), new: (20, "B") }`.
- `ordset::DiffItem` Debug: `Add(25)`, `Remove(20)`, `Update { old: U(1, "x"), new: U(1, "z") }`.
- `DiffItem`s implement `PartialEq`/`Eq` structurally (observed `==` true for identical items).
- Entry types, iterators and Focus types have no `Debug` in im 15.1 (imbl: `ordmap::RangedIter`
  has `Debug`).

## Serde representation (feature `serde`)

- Vector, OrdSet, HashSet: JSON array (sets in iteration order). Observed `[3,1,2]`, `[1,2,3]`.
- OrdMap, HashMap: JSON object / serde map; keys serialised by serde as usual
  (`{"1":"a","2":"b"}` for integer keys through serde_json).
- Deserialising maps: duplicate keys → last wins (`{"1":2,"1":3}` → `{1: 3}`, OrdMap, HashMap,
  imbl). Sets: duplicates collapse. Wrong shape errors (serde_json text observed):
  Vector from an object → `invalid type: map, expected a sequence`; OrdMap from an array →
  `invalid type: sequence, expected a sequence` (im's visitor describes itself as "a sequence"
  even for maps).
