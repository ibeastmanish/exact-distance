# exact_distance

Exact comparison of planar distances for `f64` points in Rust.

`compare_distance(p, a, b)` tells you whether `a` or `b` is closer to `p`, and the answer is mathematically correct for every finite `f64` input. Plain floating point arithmetic can give the wrong answer when the two distances are very close.

```rust
use exact_distance::{compare_distance, Point};
use std::cmp::Ordering;

let o = Point::new(0.0, 0.0);
let a = Point::new(1342177295.0, 1.0);          // (5k, 1),   k = 2^28 + 3
let b = Point::new(805306377.0, 1073741836.0);  // (3k, 4k)
assert_eq!(compare_distance(o, a, b), Some(Ordering::Greater)); // b is closer
```

The comparison uses the exact values represented by the input floats. An
exact tie returns `Some(Ordering::Equal)`. Any NaN or infinite coordinate
returns `None`.

## Why

With `p = (0, 0)`, `a = (5k, 1)` and `b = (3k, 4k)`, the squared distances are `25k² + 1` and `25k²`, so `b` is always strictly closer. For 100,000 consecutive `k` starting at 2^28, comparing squared distances in `f64` gives:

| result | cases |
|---|---:|
| correct (b closer) | 13,279 |
| tie | 73,441 |
| wrong (a closer) | 13,280 |

`compare_distance` is correct on all 100,000. Run `cargo run --release --example experiment` to reproduce.

These inputs deliberately stress rounding. The percentages describe only
this family.

## How it works

1. Compare squared distances in floating point. Accept a sign only when it
   lies outside a conservative error bound. At extreme magnitudes, try one
   reversible change of scale.
2. If the result is uncertain, map the original coordinates to a common
   integer grid. When all six magnitudes fit in 62 bits, use `i128` for
   the squared distances, with no heap allocation.
3. Otherwise use `BigInt` for the entire comparison.

`compare_distance_with_path` reports `Path::Fast` for a decision by the
floating-point filter and `Path::Exact` for either integer implementation.
The [numerical notes](docs/numerics.md) explain the error bound, scaling
checks and integer limits. The derivation has not been machine checked.

## Reproduce the checks

Use stable Rust with edition 2024 support and Python 3. The checker uses
only the Python standard library.

```sh
cargo test --locked --release
cargo run --locked --release --example experiment
cargo run --locked --release --example dump_cases > cases.txt
python3 verify/check.py cases.txt --expected 100000
python3 -m unittest discover -s verify
```

The million-case Rust suite checks the 100,000 known answers above, then
compares 400,000 reflected and perturbed cases, 200,000 integer-grid cases
and 300,000 random triples against the BigInt path. Additional tests check
ties and adjacent floats across all 2,098 binary exponent positions,
signed zeros, invalid inputs, scaling and integer width boundaries.

The Python checker independently reconstructs exact rational distances
from the six binary64 bit patterns per row. It exits unsuccessfully on a
mismatch, malformed input, empty input or a count different from
`--expected`. These checks provide empirical evidence of correctness.

## Performance

Run `cargo run --release --locked --example bench`. Each run times five
passes over 200,000 inputs per dataset. These are median times per call
across three alternating baseline and revised runs on the same x86-64
Linux environment with rustc 1.100.1. Timing varies by machine and load.

| Dataset | Baseline [c7d20ff](https://github.com/ibeastmanish/exact-distance/commit/c7d20ff40f59740fcfdd6cdaffe00edb93bb811f) | Revised | Revised integer fallback |
|---|---:|---:|---:|
| Ordinary points | 15.7 ns | 16.0 ns | 0.00% |
| Near ties | 272.5 ns | 31.2 ns | 99.41% |
| Extreme magnitudes | 1160.3 ns | 1040.0 ns | 77.02% |

Near ties still need exact arithmetic almost every time. The smaller
integer grid lets many of them avoid BigInt. Extreme inputs with widely
separated exponents can still require arbitrary precision.

## Related work and attribution

This implementation applies existing ideas from
[Shewchuk's adaptive predicates](https://www.cs.cmu.edu/~quake/robust.html),
[GeoRust's robust predicates](https://github.com/georust/robust) and
[CGAL's distance comparison](https://doc.cgal.org/latest/Kernel_23/group__compare__distance__to__point__grp.html).
See also [GeoRust issue 36](https://github.com/georust/robust/issues/36).

Claude Code generated the original implementation. OpenAI Codex contributed
the bounded integer path, rescaling, verification improvements and documentation.

## License

MIT OR Apache-2.0
