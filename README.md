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

## Why

With `p = (0, 0)`, `a = (5k, 1)` and `b = (3k, 4k)`, the squared distances are `25k² + 1` and `25k²`, so `b` is always strictly closer. For 100,000 consecutive `k` starting at 2^28, comparing squared distances in `f64` gives:

| result | cases |
|---|---:|
| correct (b closer) | 13,279 |
| tie | 73,441 |
| wrong (a closer) | 13,280 |

`compare_distance` is correct on all 100,000. Run `cargo run --release --example experiment` to reproduce.

This is a deliberately hard family. On ordinary inputs the naive comparison is almost always right; the point is that "almost" is not "always".

## How it works

1. **Fast path.** Evaluate `|a - p|² - |b - p|²` in `f64` with a forward error bound (derivation in the source of `fast_sign`). If the computed value is larger than the bound, its sign is guaranteed and is returned.
2. **Exact path.** Otherwise, every finite `f64` is an integer times a power of two, so the six coordinates are scaled to exact big integers and the comparison is done exactly.

Overflow, underflow and subnormals fall through to the exact path or are covered by an absolute slack term. NaN or infinite input returns `None`.

## Testing

Differential tests compare the result with the exact big integer reference on 1,000,000 cases (`cargo test --release`):

* 100,000 cases from the stress family above
* 400,000 exact ties made by reflecting a point through `p`, two thirds of them nudged by one ulp, at scales from 2^-60 to 2^60
* 200,000 integer ties and near ties with squares beyond 2^53
* 300,000 random points across the full finite `f64` range, including subnormals

No disagreements.

An independent checker in Python (`verify/check.py`) recomputes 100,000 cases with `fractions.Fraction`, which is exact for every float and shares no code with the Rust side. It mixes arbitrary finite bit patterns, reflection ties, ties nudged by one ulp and the stress family:

```
cargo run --release --example dump_cases > cases.txt
python3 verify/check.py cases.txt     # checked 100000 cases, 0 mismatches
```

The checker was itself tested by flipping one answer in `cases.txt`; it reported 1 mismatch.

Passing tests is strong evidence, not a proof.

## Speed

`cargo run --release --example bench` times 200,000 cases per set, measured separately (Apple M3; single runs, so treat as rough):

| input set | naive f64 | compare_distance | exact only | exact fallback rate |
|---|---:|---:|---:|---:|
| ordinary points in [-1000, 1000]² | 1.6 ns | 11.8 ns | 204.1 ns | 0.00% |
| near ties (exact tie nudged by one ulp) | 0.8 ns | 198.9 ns | 196.7 ns | 99.41% |
| extreme magnitudes (up to 2^1000) | 0.8 ns | 968.0 ns | 1097.2 ns | 86.78% |

On ordinary input the fast path almost always decides, so the cost is about 17 times cheaper than always exact. On genuine near ties it falls back, as it must. On extreme magnitudes most squares overflow `f64`, so it falls back too; that is the main room for improvement (see Limits).

## Related work

Shewchuk's adaptive predicates (https://www.cs.cmu.edu/~quake/robust.html), the Rust `robust` crate (orient2d, incircle and others), and CGAL's `compare_distance_to_point`. This crate does not claim a new algorithm; it is a small, tested planar `compare_distance` for Rust, which `robust` does not have (see georust/robust#36).

## Limits

* The exact path uses `num-bigint` and is slow; adaptive expansion arithmetic in Shewchuk's style would be faster.
* The error bound is derived by hand and tested, not machine checked.
* Inputs whose squared distances overflow `f64` always take the slow exact path. Scaling the inputs by a power of two first would keep many of them on the fast path.

## License

MIT OR Apache-2.0
