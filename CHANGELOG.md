# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project uses
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- `perennial` (Arc) and `perennial-rc` (Rc): `HashMap`, `HashSet`, `OrdMap`, `OrdSet` and
  `Vector`, API-compatible with im / im-rc 15.1.0 and the shared API of imbl 7.0.2.
- Generic types over a pointer kind (`GenericVector<A, P>`, …) with `RcK` and `ArcK`.
- Differential tests against im-rc, im, imbl and std; panic-safety and advisory regression
  tests; cargo's test suite run with perennial-rc in place of im-rc.

### Documentation

- Every shown install line pins the exact version, and [docs/DEPENDENCIES.md](docs/DEPENDENCIES.md) counts the
  dependencies on all levels beside those of im. CI checks the pins.

[Unreleased]: https://github.com/Avarok-Cybersecurity/perennial/commits/main
