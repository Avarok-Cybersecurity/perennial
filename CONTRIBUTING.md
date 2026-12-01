# Contributing to perennial

Thanks for helping. Bug reports with a minimal program, benchmark results from other machines,
and fixes are all welcome.

## Ground rules

- **Clean room.** perennial is an independent implementation. Do not copy, paraphrase or
  consult the source code of im, im-rc, imbl, sized-chunks, bitmaps, rpds, archery or any other
  copyleft collection library when writing code here. Their public documentation and
  black-box behaviour are fine. If you have read their source recently, say so in the PR and
  limit yourself to tests and documentation.
- **No `unsafe`.** Every crate has `#![forbid(unsafe_code)]`; CI checks it.
- **Files stay at or under 250 lines.** Split along a real seam.
- **Tests first.** A bug fix starts with a failing test. A new check is shown to fail once
  (break the code, watch the test go red, restore) and the PR says how.
- **Compatibility.** Behaviour follows `docs/spec/` and `docs/COMPAT.md`. A deliberate
  difference from im-rc 15.1 needs a row in `docs/design/01-interface.md` and a named test.

## Before you open a pull request

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo test --workspace --no-default-features --lib
bash scripts/guards.sh
```

Benchmarks (`bench/`) are optional for most changes; if you claim a speed-up, include the
JSON lines from `bench/` for before and after, run on the same idle machine.

## Licence

perennial is licensed under either of MIT or Apache-2.0 at your option. Unless you explicitly
state otherwise, any contribution intentionally submitted for inclusion in perennial by you,
as defined in the Apache-2.0 licence, shall be dual licensed as above, without any additional
terms or conditions.
