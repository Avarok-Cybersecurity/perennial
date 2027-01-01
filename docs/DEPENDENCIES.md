# Dependencies

Every other package that reaches your machine with perennial 0.1.0: all levels, run-time and build-time, default features,
64-bit Linux. Both counted in the same way on 1 January 2027:

| | packages besides itself |
|---|---:|
| perennial 0.1.0 | 0 |
| im 15.1.0 | 6 |

perennial has none. `perennial-rc`, the variant with `Rc`, has one: perennial itself. im-rc 15.1.0 has 6, as im does.

The features `serde`, `rayon`, `proptest`, `quickcheck` and `arbitrary` each add the crate of that name and what it
needs. All are off unless you turn them on.

An exact pin (`"=0.1.0"`) means that no later version reaches you before you choose it.
