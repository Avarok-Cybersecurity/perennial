# Announcing perennial 0.1.0: a drop-in replacement for im and im-rc, with Vector concatenation 28.7× faster than imbl

perennial 0.1.0 is a set of persistent collections for Rust and a drop-in replacement for im and im-rc 15.1 (cargo's own test suite passes with it in place of im-rc), and its `Vector` concatenates 28.7× faster than imbl 7.0.2 and 41.5× faster than im-rc 15.1.0 (317 ns against 9.09 µs, and 278 ns against 11.5 µs, per append at n = 100,000 on an Apple M3 Max).

By [Thomas Braun](https://thomaspbraun.com), founder of Avarok Cybersecurity and creator of the Citadel Protocol. Published 2026-12-24.

perennial provides `HashMap`, `HashSet`, `OrdMap`, `OrdSet` and `Vector` with O(1) clone and
structural sharing, under the same paths, names and signatures as
[im](https://crates.io/crates/im) and [im-rc](https://crates.io/crates/im-rc) 15.1, and it covers
the shared API of [imbl](https://crates.io/crates/imbl) 7. It ships as two crates:
[`perennial`](https://crates.io/crates/perennial) (`Arc`, like im) and
[`perennial-rc`](https://crates.io/crates/perennial-rc) (`Rc`, like im-rc), documented on
[docs.rs](https://docs.rs/perennial). It needs Rust 1.85 or newer, works as `no_std` + `alloc`,
contains no `unsafe` code and is licensed MIT OR Apache-2.0.

## What is perennial?

perennial is a library of persistent (immutable, structurally shared) collections. Cloning any of
them is one reference-count increment. Changing a clone copies only the nodes on the path it
touches, and a node owned by one handle alone is edited in place, so a loop of edits on an
unshared collection allocates no more than it has to.

perennial is an independent implementation of the public interface of im and im-rc, the crates
written by Bodil Stokke, and of the API that imbl, a maintained fork of im, shares with them. It
was written from a behavioural specification of that interface and from the published algorithm
literature (Bagwell's hash array mapped tries, Steindorfer and Vinju's CHAMP, Bagwell, Rompf,
Stucki and Ureche's RRB vectors, and Bayer and McCreight's B-trees). perennial owes its interface
to im and im-rc and their author.

```rust
use perennial::{vector, OrdMap, Vector};

let mut v: Vector<u32> = (0..1_000).collect();
let snapshot = v.clone();            // O(1)
v.push_back(1_000);
v.append(snapshot.clone());          // O(log n) concatenation
let (left, right) = v.split_at(500); // O(log n) split
assert_eq!(left.len() + right.len(), 2_001);
assert_eq!(snapshot.len(), 1_000);   // the clone never changes

let mut m = OrdMap::new();
m.insert("b", 2);
let before = m.clone();
m.insert("a", 1);
assert_eq!(before.len(), 1);
assert_eq!(vector![1, 2, 3].iter().sum::<i32>(), 6);
```

## Why does perennial exist?

im and im-rc are marked unmaintained in the RustSec advisory database (RUSTSEC-2026-0250 and
RUSTSEC-2026-0248), and sized-chunks, which they are built on, is unmaintained and has an open
panic-safety advisory (RUSTSEC-2026-0255). perennial shares no code with any of them and has no
dependency on them, so a project that uses im-rc's API can keep its code and change one line of
Cargo.toml.

## How do I switch from im or im-rc to perennial?

Rename the dependency in Cargo.toml. No source change is needed:

```diff
 [dependencies]
- im-rc = "15.1"
+ im-rc = { package = "perennial-rc", version = "=0.1.0" }
```

For im, the line is `im = { package = "perennial", version = "=0.1.0" }`. Every public item of im,
im-rc 15.1.0 and imbl 7.0.2 has a row in [the compatibility table](https://perennial.avarok.net/docs/compat/):
582 rows, of which 455 behave the same, 10 take imbl's shape, 23 are imbl additions, 13 are not
provided and 81 differ deliberately. The differences a caller is most likely to notice:

- `union` of two maps keeps `self`'s values, as the documentation of im and imbl says; im 15.1 keeps the larger map's.
- Equal `HashMap`s and `HashSet`s hash and compare equal, whatever their iteration order.
- `OrdMap::range(..).len()` is the range's length, not the whole map's.
- `Vector::sort` is stable, and `skip`/`truncate` past the end behave like `Vec` instead of panicking.
- Type parameters are invariant, where imbl's are covariant.
- The `pool` feature is accepted for compatibility, but allocation is unchanged.

Each difference has its own test and is explained in
[the interface chapter](https://perennial.avarok.net/docs/design/01-interface/).

## How much faster is perennial than im, im-rc and imbl?

For `Vector`, by a wide margin: concatenation is 28.7× faster than imbl and 41.5× faster than im-rc,
split-and-rejoin 14.3× and 16.2×, random indexing 2.67× and 2.57×, and iteration about 5.7×.
`OrdMap` is 1.13× to 1.33× faster than both on insert, lookup and remove and 2.66× to 3.01× faster on
iteration. `HashMap` is faster than im-rc except on lookup, and slower than imbl on insert, lookup
and remove. Every pairing uses the same pointer kind: `perennial-rc` against im-rc (`Rc`), and
`perennial` against imbl (`Arc`). All figures are at n = 100,000.

| `Vector` | perennial-rc 0.1.0 | im-rc 15.1.0 | im-rc ÷ perennial-rc | perennial 0.1.0 | imbl 7.0.2 | imbl ÷ perennial |
|---|---:|---:|---:|---:|---:|---:|
| concat | 278 ns | 11.5 µs | 41.49× | 317 ns | 9.09 µs | 28.66× |
| split-join | 1.39 µs | 22.4 µs | 16.17× | 1.42 µs | 20.2 µs | 14.28× |
| index, in order | 2.80 ns | 6.85 ns | 2.44× | 2.78 ns | 5.83 ns | 2.10× |
| index, random | 2.72 ns | 7.00 ns | 2.57× | 2.72 ns | 7.25 ns | 2.67× |
| push-back | 2.28 ns | 2.98 ns | 1.31× | 2.77 ns | 5.25 ns | 1.90× |
| iterate | 0.15 ns | 0.87 ns | 5.74× | 0.15 ns | 0.86 ns | 5.77× |

| `HashMap` | perennial-rc 0.1.0 | im-rc 15.1.0 | im-rc ÷ perennial-rc | perennial 0.1.0 | imbl 7.0.2 | imbl ÷ perennial |
|---|---:|---:|---:|---:|---:|---:|
| insert | 68.6 ns | 89.6 ns | 1.31× | 68.1 ns | 52.1 ns | 0.76× |
| lookup | 27.1 ns | 23.4 ns | 0.86× | 27.1 ns | 17.3 ns | 0.64× |
| remove | 92.2 ns | 136 ns | 1.47× | 93.5 ns | 72.5 ns | 0.77× |
| iterate | 3.94 ns | 33.1 ns | 8.41× | 4.00 ns | 6.37 ns | 1.59× |
| clone-mutate | 777 ns | 1.47 µs | 1.89× | 798 ns | 1.00 µs | 1.26× |

| `OrdMap` | perennial-rc 0.1.0 | im-rc 15.1.0 | im-rc ÷ perennial-rc | perennial 0.1.0 | imbl 7.0.2 | imbl ÷ perennial |
|---|---:|---:|---:|---:|---:|---:|
| insert | 90.6 ns | 116 ns | 1.28× | 91.0 ns | 108 ns | 1.19× |
| lookup | 31.9 ns | 38.6 ns | 1.21× | 32.0 ns | 42.7 ns | 1.33× |
| remove | 101 ns | 114 ns | 1.13× | 100 ns | 114 ns | 1.13× |
| iterate | 0.88 ns | 2.35 ns | 2.66× | 0.89 ns | 2.68 ns | 3.01× |
| clone-mutate | 493 ns | 870 ns | 1.77× | 535 ns | 491 ns | 0.92× |

| resolver trace | perennial-rc 0.1.0 | im-rc 15.1.0 | im-rc ÷ perennial-rc | perennial 0.1.0 | imbl 7.0.2 | imbl ÷ perennial |
|---|---:|---:|---:|---:|---:|---:|
| backtrack | 339 ns | 494 ns | 1.46× | 340 ns | 391 ns | 1.15× |

Time per operation; a ratio above 1× means perennial is faster. The resolver trace uses `OrdSet` and `HashMap`. The full tables, with im 15.1.0 (Arc),
std's collections and the charts, are on [the project site](https://perennial.avarok.net/#benchmarks).
std is shown there for reference: when nothing is shared, std's collections are faster at almost
everything.

The workloads: `insert`, `lookup` and `remove` are per key, on shuffled `u64` keys; `iterate`,
`push-back` and `index` are per element; `clone-mutate` is per insert (clone, 10 inserts, every
version kept alive); `concat` is per append, with 1,000 vectors appended in turn; `split-join` is
per round, splitting at a random point and appending back, 1,000 rounds; `backtrack` is per step
of a trace shaped like cargo's resolver (an `OrdSet` priority queue, `HashMap` activations, a clone
of both every 4 steps and a restore every 16).

## Why is it faster?

Each collection is a different tree, chosen for the operations persistent code does most:

- **`Vector`** is an RRB tree (relaxed radix balanced, branching 64) with a head buffer and a tail
  leaf. Concatenation and split merge or cut nodes along one path in O(log n), and size tables are
  attached only to the nodes a concat or split made uneven, so the rest of the tree is still
  indexed by shifting. A focus caches the current leaf for sequential access.
- **`OrdMap` and `OrdSet`** are a B+tree (leaves of 64, branches of 32) whose children carry their
  entry counts, so rank, `range(..).len()` and neighbours are O(log n), and iteration walks
  contiguous leaf slices.
- **`HashMap` and `HashSet`** are a CHAMP trie with two 32-bit bitmaps per node, the full hash stored
  with each entry and a canonical shape after removal.
- **Copy on write by ownership.** Every edit goes through `make_mut`: a node owned by one handle is
  edited in place, and a shared node is copied once.

The design is written up in [the design notes](https://perennial.avarok.net/docs/design/).

## How was it measured?

Everything ran on one machine: an Apple M3 Max (16 cores, 64 GB), Darwin 27.2.0 arm64, with rustc
1.100.0. The one-minute load average was 2.64 to 5.73 during the runs; the driver runs only below
a load of 6. The keys come from a fixed-seed generator, and the benchmark crate pins every
contender's version.

Each cell is the median of 5 fresh processes, run in random order, and each process reports the
median of 5 timed runs after a warm-up. A ratio is the other crate's time divided by perennial's.
Sizes 1,000 and 1,000,000 are in the raw data, one JSON line per measurement, in
[`bench/results/2026-12-01-apple-m3-max.jsonl`](https://github.com/Avarok-Cybersecurity/perennial/blob/HEAD/bench/results/2026-12-01-apple-m3-max.jsonl).
`node bench/drive.mjs` reproduces it, CI re-renders the charts and the README table from it and
fails on a difference, and the method is in
[the benchmark chapter](https://perennial.avarok.net/docs/design/06-bench/).

## How do we know it is a drop-in replacement?

im, im-rc and imbl keep their tests inside their source modules, so the claim rests on black-box
checks instead:

- **cargo's own test suite.** CI checks out rust-lang/cargo at a pinned commit and runs its tests
  twice, once with im-rc and once with `perennial-rc` in place of im-rc, changing nothing else in
  cargo. Both runs must pass. cargo uses `OrdMap`, `OrdSet`, `HashMap` with a custom hasher,
  `HashSet` and the Entry API.
- **Differential tests.** For each collection and pointer kind, proptest applies random sequences
  of operations to perennial, to im or im-rc 15.1.0, to imbl 7.0.2 and to a std model, and compares
  return values, lengths, iteration order, `Debug` text, equality and ordering after every step.
- **API compatibility at compile time.** A test crate calls every documented method of im-rc 15.1.0
  by path and signature, and must compile against both `perennial-rc` and im-rc.
- **Panic safety and advisory regressions.** The bug classes behind RUSTSEC-2023-0126 (an `OrdSet`
  of `String`s) and RUSTSEC-2026-0255 (panicking `Clone`, `Ord`, `Hash` or `Drop` elements during
  every mutation) are tested under Miri in CI.

Every new check is shown to fail once on deliberately broken code before it is kept. The details
are in [the proof chapter](https://perennial.avarok.net/docs/design/05-proof/).

## What do these numbers not prove?

- **`HashMap` against imbl.** imbl 7.0.2 is faster at insert (1.31×), lookup (1.57×) and remove
  (1.29×) at n = 100,000, and perennial's lookup is also slower than im-rc's (0.86×). perennial wins
  on `HashMap` iteration and clone-then-mutate only.
- **`OrdMap` clone-then-mutate against imbl is a tie**: 0.92× at 100,000, 0.97× at 1,000 and 1.03×
  at 1,000,000.
- **std is faster whenever no version is kept.** `Vec::append` copies 100,000 elements in 34 ns per
  append, and std's `HashMap` lookup is 2.8× faster than perennial's.
- **One machine.** Every number comes from one Apple M3 Max; other CPUs and allocators will move
  them. The resolver trace is a synthetic workload shaped like cargo's resolver, not cargo itself.
- **One imbl version.** The comparison is with imbl 7.0.2; imbl 7.1.0 was released after these
  measurements and has not been measured.
- **Not covered:** memory use per element, `Arc` contention across threads, and the inline storage
  im-rc and imbl use for small collections, which perennial does not have.
- **Compatibility has limits.** A crate that depends on unspecified behaviour, such as the iteration
  order of a `HashMap`, or on one of the deliberate differences above can still notice the change.

## Who builds perennial?

[perennial](https://perennial.avarok.net) is an open-source project of
[Avarok Cybersecurity](https://avarok.net), written by Thomas Braun. Avarok's main product is
[Citadel Workspace](https://work.avarok.net), a post-quantum, peer-to-peer collaborative workspace
built on the Citadel Protocol. perennial owes its interface to im and im-rc and their author, Bodil
Stokke, and checks itself against them and against imbl.

The source, issues and changelog are on
[GitHub](https://github.com/Avarok-Cybersecurity/perennial). Release notes and benchmark updates are
posted on [X at @tbraun96](https://x.com/tbraun96).
