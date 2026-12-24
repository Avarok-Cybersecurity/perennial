# SOURCES — everything the spec author consulted

Spec author (dirty side) for perennial. All access dates: **2026-12-01**. No implementation
source file of im, im-rc, imbl, sized-chunks, bitmaps, rpds or archery was opened, and no
docs.rs `/src/` view was fetched (the HTML-to-text converter used dropped every `/src/` link and
none was followed). Cargo downloaded the crates into `~/.cargo/registry` to build the
experiments; those files were not opened. Compiler and Miri diagnostics occasionally quoted file
paths/lines of the dependencies; they were not used for the spec beyond the error category.

## docs.rs API pages (rendered rustdoc; prose, signatures, trait lists)

For each of the three crate versions, the "All Items" page and every item page it links:
- `https://docs.rs/im-rc/15.1.0/im_rc/all.html` and `.../im_rc/index.html`
- `https://docs.rs/im/15.1.0/im/all.html` and `.../im/index.html`
- `https://docs.rs/imbl/7.0.2/imbl/all.html` and `.../imbl/index.html`

Item pages fetched for im-rc 15.1.0 (same set for im 15.1.0 plus `vector/rayon/struct.ParIter.html`
and `vector/rayon/struct.ParIterMut.html`), under `https://docs.rs/im-rc/15.1.0/im_rc/`:
module indexes `hashmap/`, `hashset/`, `ordmap/`, `ordset/`, `vector/`, `iter/`, `proptest/`;
`hashmap/{struct.HashMap, struct.HashMapPool, struct.Iter, struct.IterMut, struct.Keys,
struct.Values, struct.ConsumingIter, struct.OccupiedEntry, struct.VacantEntry, enum.Entry,
macro.hashmap}.html`; `hashset/{struct.HashSet, struct.HashSetPool, struct.Iter,
struct.ConsumingIter, macro.hashset}.html`; `ordmap/{struct.OrdMap, struct.OrdMapPool,
struct.Iter, struct.Keys, struct.Values, struct.ConsumingIter, struct.DiffIter,
struct.RangedIter, struct.NodeDiffIter, struct.OccupiedEntry, struct.VacantEntry, enum.Entry,
enum.DiffItem, enum.NodeDiffItem, macro.ordmap}.html`; `ordset/{struct.OrdSet,
struct.OrdSetPool, struct.Iter, struct.RangedIter, struct.ConsumingIter, struct.DiffIter,
enum.DiffItem, macro.ordset}.html`; `vector/{struct.Vector, struct.RRBPool, struct.Iter,
struct.IterMut, struct.ConsumingIter, struct.Chunks, struct.ChunksMut, enum.Focus,
enum.FocusMut}.html`; `iter/fn.unfold.html`; `proptest/{fn.vector, fn.hash_map, fn.hash_set,
fn.ord_map, fn.ord_set}.html`; root `macro.{vector, hashmap, hashset, ordmap, ordset, get_in,
update_in}.html`.

Item pages fetched for imbl 7.0.2 under `https://docs.rs/imbl/7.0.2/imbl/`: the same modules,
with `struct.GenericHashMap`, `struct.GenericHashSet`, `struct.GenericOrdMap`,
`struct.GenericOrdSet`, `struct.GenericVector` and `type.{HashMap, HashSet, OrdMap, OrdSet,
Vector}` pages in their modules and at the root, no pool pages, plus
`shared_ptr/{trait.SharedPointerKind, struct.SharedPointer, struct.RcK, struct.ArcK,
struct.ArcTK, type.DefaultSharedPtr}.html` and `vector/rayon/struct.{ParIter, ParIterMut}.html`.

Feature pages: `https://docs.rs/crate/im-rc/15.1.0/features`,
`https://docs.rs/crate/im/15.1.0/features`, `https://docs.rs/crate/imbl/7.0.2/features`.

## Registry metadata (JSON, no source)

- `https://crates.io/api/v1/crates/im-rc`, `.../im`, `.../imbl` (licence field, rust-version,
  edition, publish date, repository URL).
- `https://crates.io/api/v1/crates/im-rc/15.1.0/dependencies`, `.../im/15.1.0/dependencies`,
  `.../imbl/7.0.2/dependencies`.

## READMEs and changelogs (non-code project documents)

- `https://raw.githubusercontent.com/bodil/im-rs/master/README.md`
- `https://raw.githubusercontent.com/bodil/im-rs/master/CHANGELOG.md` (read sections 14.1–15.1)
- `https://raw.githubusercontent.com/jneem/imbl/main/README.md`
- `https://raw.githubusercontent.com/jneem/imbl/main/CHANGELOG.md` (all of it, 1.0.0–7.0.2)

## Advisories and issues

- `https://rustsec.org/advisories/RUSTSEC-2023-0126.html`
- `https://rustsec.org/advisories/RUSTSEC-2026-0248.html`
- `https://rustsec.org/advisories/RUSTSEC-2026-0250.html`
- `https://rustsec.org/advisories/RUSTSEC-2026-0251.html`
- `https://rustsec.org/advisories/RUSTSEC-2026-0255.html`
- `https://rustsec.org/advisories/RUSTSEC-2020-0041.html`
- GitHub issue bodil/im-rs#207 (title and body via `gh api repos/bodil/im-rs/issues/207`): a user
  report with a 3-line reproduction and Miri output; used only for the trigger pattern.

## Black-box experiments (spec author's private lab, `/Users/nologik/avarok/perennial-speclab`)

Toolchains: stable rustc 1.100.0 (2026-11-09); nightly with Miri 0.1.0 (2026-08-23).
Dependencies: `im-rc = "=15.1.0"`, `im = "=15.1.0"`, `imbl = "=7.0.2"` (each with `serde`),
`serde_json = "1"`. Built with `CARGO_BUILD_JOBS=4`.

| file | what it probes |
|---|---|
| `src/lib.rs` | helper: run a closure, print result or exact panic message |
| `src/bin/e01_fmt_cmp_hash.rs` | Debug formats, hash-map iteration order, eq/hash across hashers, cmp of every type, serde shapes |
| `src/bin/e02_ord_hash_semantics.rs` | what `Hash` feeds; HashMap/HashSet `Ord` vs iteration order (200 random trials) |
| `src/bin/e03_maps.rs` | union priority, set algebra, update/alter/extract, get_prev/next, range, split, take/skip, diff, Index panics, Entry, retain, ptr_eq, Sum/Extend/From, get_in/update_in |
| `src/bin/e04_macros.rs` | get_in!/update_in! path forms, trailing commas |
| `src/bin/e05_sets.rs` | which element survives insert/union/intersection, set ops, OrdSet navigation/split/diff |
| `src/bin/e06_vector.rs` | every Vector panic, slice/skip/take/truncate edges, binary search, insert_ord, sort stability, is_inline, ptr_eq, Focus/FocusMut |
| `src/bin/e07_eq_hasher.rs` | NaN equality short-cuts, constant/deterministic hashers, union across hashers |
| `src/bin/e08_auto_traits.rs` | Send/Sync requirements, struct sizes |
| `src/bin/e09_panic_safety.rs` | panicking Drop/Clone/Ord probes with per-instance drop counting (native and Miri) |
| `src/bin/e10_ordset_collect.rs` | RUSTSEC-2023-0126 reproduction under Miri |
| `src/bin/e11_imbl_extras.rs` | imbl-only APIs |
| `src/bin/e12_imrc_misc.rs` | remaining im-rc behaviours (HashMap persistent ops, conversions, unfold, iterators) |
| `src/bin/e13_sort_miri.rs` | Vector::sort under Miri (40 vs 140 elements) |
| `src/bin/e14_serde.rs` | serde duplicates and error texts |
| `src/bin/e15_set_diff_update.rs` | OrdSet diff `Update` and equality with Ord≠PartialEq elements |
| `tools/h2t.py`, `tools/condense.py` | HTML-to-text for docs.rs pages (drops `/src/` links) |
| `miri_e09_*.log`, `miri_e10.log`, `miri_e13.log` | Miri outputs referenced in advisories.md |

## Papers / standards

None were needed; the spec describes behaviour only.
