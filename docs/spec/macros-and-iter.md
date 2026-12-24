# Macros, `iter::unfold`, proptest strategies

All macros are `#[macro_export]`ed at the crate root (`im_rc::vector!` etc.) and also documented
under their modules. Matcher arms below are copied from the docs.rs signatures (interface).

## Constructor macros

| macro | arms | expansion behaviour |
|---|---|---|
| `vector!` | `()`, `( $($x:expr),* )`, `( $($x:expr ,)* )` | `Vector` with the elements in order; trailing comma allowed |
| `hashmap!` | `()`, `( $( $key:expr => $value:expr ),* )`, `( $( $key:expr => $value:expr ,)* )` | `HashMap` (default hasher); later duplicate keys overwrite |
| `hashset!` | `()`, `( $($x:expr),* )`, `( $($x:expr ,)* )` | `HashSet` |
| `ordmap!` | `()`, `( $( $key:expr => $value:expr ),* )` | `OrdMap`; **no trailing-comma arm** in docs |
| `ordset!` | `()`, `( $($x:expr),* )` | `OrdSet`; **no trailing-comma arm** in docs |

Observed: `vector![1, 2,]`, `hashmap!{1 => 2,}`, `hashset![1,]` compile; `ordmap!{}` and
`ordset![]` need a type annotation when nothing else fixes the types. Braces or brackets may be
used with any macro (Rust macro rules). Generated collections use the crate's own default types
(in imbl: the aliases, i.e. default pointer kind and `RandomState`).

## `get_in!` and `update_in!`

```
macro_rules! get_in {
    ($target:expr, $path:expr => $($tail:tt) => * ) => { ... };
    ($target:expr, $path:expr) => { ... };
}
macro_rules! update_in {
    ($target:expr, $path:expr => $($tail:tt) => *, $value:expr ) => { ... };
    ($target:expr, $path:expr, $value:expr) => { ... };
}
```

- Work over nested `Vector`, `OrdMap`, `HashMap` values. Each path step is a single token tree
  after the first (wrap complex expressions in parentheses).
- `get_in![target, k1 => k2 => ...]` returns `Option<&T>`, `None` if any step is missing. Each
  step is passed to the container's `get`, so map steps are references (`&key`) and vector steps
  are `usize`. Observed: `get_in![vector![vector![1,2,3], vector![4,5,6]], 1 => 2]` → `Some(&6)`;
  index 5 at the first level → `None`; `get_in![m, &1]` on `ordmap!{1=>1}` → `Some(&1)`;
  `get_in![hm, &"a" => 0]` → `Some(&1)`.
- `update_in![target, k1 => k2 => ..., value]` returns a new top-level collection with the value
  at the path replaced, by applying the persistent `update` at each level. The final step uses
  `update(key, value)`, so for a map it **inserts** when the key is missing (observed
  `update_in![ordmap!{1=>1}, 5, 9]` → `{1:1, 5:9}`) even though the docs say missing keys panic.
  Intermediate steps must exist: a missing intermediate vector index panics
  `"Vector::index_mut: index out of bounds"`; an out-of-range final vector index panics with the
  same message. Map keys used in intermediate steps are used both as a lookup borrow and as an
  owned key, which in practice works for `&str`-like keys (observed
  `update_in![hm, "a" => 0, 5]` → `{"a": [5]}`; `update_in![v, 0 => "k" => 0, 9]` →
  `[{"k": [9, 2]}]`). Example from docs: `update_in![vec_inside_vec, 1 => 2, 1337]`.

## `iter::unfold`

`pub fn unfold<F, S, A>(value: S, f: F) -> impl Iterator<Item = A> where F: Fn(S) -> Option<(A, S)>`

Produces values by repeatedly calling `f` on an owned state: `Some((item, next_state))` yields
`item` and continues with `next_state`; `None` ends the iterator. Note `Fn`, not `FnMut`.
Observed: `unfold(1, |s| if s > 20 { None } else { Some((s, s*2)) })` → `[1, 2, 4, 8, 16]`.

## proptest strategies (feature `proptest`, module `proptest`)

- `pub fn vector<A: Strategy + 'static>(element: A, size: Range<usize>) -> BoxedStrategy<Vector<<A::Tree as ValueTree>::Value>> where <A::Tree as ValueTree>::Value: Clone`
- `pub fn hash_map<K: Strategy + 'static, V: Strategy + 'static>(key: K, value: V, size: Range<usize>) -> BoxedStrategy<HashMap<<K::Tree as ValueTree>::Value, <V::Tree as ValueTree>::Value>> where <K::Tree as ValueTree>::Value: Hash + Eq + Clone, <V::Tree as ValueTree>::Value: Clone`
- `pub fn hash_set<A: Strategy + 'static>(element: A, size: Range<usize>) -> BoxedStrategy<HashSet<<A::Tree as ValueTree>::Value>> where <A::Tree as ValueTree>::Value: Hash + Eq + Clone`
- `pub fn ord_map<K: Strategy + 'static, V: Strategy + 'static>(key: K, value: V, size: Range<usize>) -> BoxedStrategy<OrdMap<<K::Tree as ValueTree>::Value, <V::Tree as ValueTree>::Value>> where <K::Tree as ValueTree>::Value: Ord + Clone, <V::Tree as ValueTree>::Value: Clone`
- `pub fn ord_set<A: Strategy + 'static>(element: A, size: Range<usize>) -> BoxedStrategy<OrdSet<<A::Tree as ValueTree>::Value>> where <A::Tree as ValueTree>::Value: Ord + Clone`

Contract (from the docs' examples, which assert `len() >= 10 && len() < 100` for `10..100`,
including for maps/sets): generated collections have a length within `size` (lower bound
inclusive, upper exclusive). Not verified black-box by the spec author. The 14.3 changelog says older per-module locations (e.g. `im::vector::proptest`) were
deprecated in favour of `im::proptest`; they do not appear on docs.rs for 15.1.
