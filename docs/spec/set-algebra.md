# Set algebra on maps and sets: exact observed semantics

Applies to `HashMap`, `HashSet`, `OrdMap`, `OrdSet`. All binary operations consume both
operands (`self`, `other: Self`). For hash collections the two operands should share a hasher
type `S`; their hasher *instances* may differ (results are correct either way; see hashing.md).

## 1. Names (the surprising part)

| method | meaning in im 15.1 / imbl 7 | std equivalent |
|---|---|---|
| `union` | keys/elements in either | `union` |
| `intersection` | in both | `intersection` |
| `relative_complement(other)` | in self but not in other | std `difference` |
| `symmetric_difference(other)` | in exactly one of the two | `symmetric_difference` |
| `difference(other)` | **same as `symmetric_difference`** (documented alias) | — (NOT std difference) |
| `*_with`, `*_with_key` | maps only: closure decides the value for keys in both | — |

imbl ≥2.0.1 keeps `difference`, `difference_with`, `difference_with_key` but marks them
`#[deprecated]` ("since 2.0.1"), pointing users to the clearer names, because std uses
`difference` for the relative complement. Observed (identical in im-rc and imbl):
- maps `{1:1, 3:4}` vs `{2:2, 3:5}`: `difference` → `{1:1, 2:2}`, `symmetric_difference` →
  `{1:1, 2:2}`, `relative_complement` → `{1:1}`, `intersection` → `{3:4}`.
- sets `{1,2,3}` vs `{3,4}`: `difference` → `{1,2,4}`, `relative_complement` → `{1,2}`,
  `intersection` → `{3}`.
- `symmetric_difference_with(other, f)` / `_with_key`: keys in exactly one map are kept; for a
  key in both, `f(self_v, other_v)` (or `f(&k, self_v, other_v)`) returning `Some(x)` keeps `x`,
  `None` drops the key. Observed `|k,a,b| Some(k*100+a*10+b)` → `{1:1, 2:2, 3:345}`.

Operators: `a + b` = `a.union(b)` (all four types, owned and `&`); `a * b` =
`a.intersection(b)` (sets only, owned and `&`). `Sum` = `unions`.

## 2. Which value wins in `union` (maps) — differs between im and imbl

im/im-rc 15.1 (changelog: "union now prefers to mutate the larger set"): **the value from the
larger map wins; on equal sizes the receiver (`self`) wins.** Observed (OrdMap and HashMap
agree):

| self | other | `self.union(other)` |
|---|---|---|
| `{3:"self"}` (1 entry) | 100 entries incl. `3:"other"` | `3 → "other"` |
| 100 entries `"other"` | `{3:"self"}` | `3 → "other"` |
| `{1:"self",2:"self"}` | `{1:"other",3:"other"}` | `1 → "self"` |
| `{1:"self",2:"self"}` | `{1:"other",3:"other",4:"other"}` | `1 → "other"` |
| `{1:"self",3:"self",4:"self"}` | `{1:"other",3:"other"}` | `1,3 → "self"` |

This contradicts the docs sentence "keeping the values in the current map". Consequences in im:
`unions([{1:"a"}, {1:"b",2:"b"}, {1:"c"}])` → `{1:"b", 2:"b"}` (docs promise leftmost);
`Sum` of `[{1:1}, {1:2,2:2}]` → `{1:2, 2:2}`; `{1:"self"} + {1:"other"}` → `{1:"self"}`.

imbl ≥1.0.1 ("values in self should always win"): **self always wins.** Same table in imbl:
`"self"`, `"other"`, `"self"`, `"self"`, `"self"`; `unions` → `{1:"a", 2:"b"}` (leftmost);
`Sum` of `[{1:1},{1:2,2:2}]` → `{1:1, 2:2}`.

For a HashMap union with different hasher instances, the result uses the hasher of the map
that was larger (observed in im-rc: iteration order of the result matched a map built with the
larger operand's hasher).

`union_with(self, other, f)` and `union_with_key`: in both crates `f` always receives
`(self_value, other_value)` in that order regardless of sizes (observed `[("self","other")]` for
1-vs-100). `unions_with(maps, f)` folds left: observed `["a","b","c"]` with
`|a,b| format!("({a}+{b})")` → `"((a+b)+c)"` (both crates, both map kinds).

Recommendation for perennial (decision for the implementer, recorded here only as fact): the
two upstreams disagree; matching im-rc 15.1 exactly requires the size rule.

## 3. Which *key/element object* survives (sets, and map keys)

Using a type `T(i32, &str)` whose `Eq`/`Ord`/`Hash` look only at the number:
- `insert` on all four types replaces the stored key/element with the new one (and returns the old
  element for sets / old value for maps).
- Set `union` (im-rc and imbl agree): the element from the **smaller** operand ends up stored;
  on equal sizes the element from `other` is stored. Observed: `{T(3,"self")}.union(big)` and
  `big.union({T(3,"self")})` both store `T(3,"self")`; equal-size
  `{T(1,"self"),T(2,"self")}.union({T(1,"other"),T(3,"other")})` →
  `{T(1,"other"), T(2,"self"), T(3,"other")}`.
- Set `intersection` stored `T(1,"other")` for that equal-size pair (OrdSet and HashSet).
- Set `unions([{T1a}, {T1b,T2b}, {T1c}])` → `{T(1,"c"), T(2,"b")}`.
- Map `intersection` keeps self's *values* (observed for 1-vs-2 and 3-vs-2 sizes, both crates).

## 4. Complexity as documented

`union`, `intersection`, `symmetric_difference`, `difference` and the `*_with*` forms:
O(n log n). `relative_complement`: O(m log n), m = size of `other`. `unions*`: O(n log n).
OrdSet `is_subset`: O(n log m); HashSet `is_subset`, map `is_submap*`: O(n log n).
