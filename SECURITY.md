# Security Policy

## Supported versions

| Version | Supported |
|---|---|
| default branch (`main`) | yes |
| latest 0.x minor, once released | yes |
| anything else | no |

Security fixes ship in a patch release of the latest minor version.

## Reporting a vulnerability

Please report privately, not in a public issue: open a private security advisory at
<https://github.com/Avarok-Cybersecurity/perennial/security/advisories/new>.

Include the perennial version or commit, the Rust version, and a minimal program that shows
the problem. Expect an acknowledgement within a few days. Fixes are developed privately and
disclosed with the patched release, crediting the reporter unless you prefer otherwise.

## Threat model

perennial is a library of in-memory collections. It performs no I/O and contains no
`unsafe` code (`#![forbid(unsafe_code)]` in every crate, checked in CI). Element types are
the caller's code: their `Clone`, `Eq`, `Ord`, `Hash` and `Drop` implementations may panic
or misbehave.

**In scope**, for any element type, however its trait implementations behave:

- memory unsafety of any kind (none should be possible without `unsafe`; report anything that
  suggests otherwise, including a soundness bug in a dependency we rely on);
- a value dropped twice, or a collection left in a state that breaks a later operation, after
  a panic in a user `Clone`, `Eq`, `Ord`, `Hash` or `Drop` is caught;
- a change made through one handle becoming visible through a clone of it;
- stack overflow when dropping or iterating a large collection;
- unbounded memory growth or a hang on a finite sequence of operations.

**Out of scope:**

- Wrong results when element types break the `Eq`/`Ord`/`Hash` contracts (for example an
  `Ord` that is not a total order). Results are unspecified, but memory safety holds.
- Algorithmic-complexity attacks on `HashMap`/`HashSet` built with a weak, caller-chosen
  hasher; the default `RandomState` is keyed per process.
- Behaviour that matches im-rc 15.1.0 and is documented in `docs/COMPAT.md`.
