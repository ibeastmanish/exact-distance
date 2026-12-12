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

## Speed

On 1,000,000 random points in [-1000, 1000]² (Apple M3, `--release`):

| version | time per call |
|---|---:|
| naive `f64` | 3.0 ns |
| `compare_distance` | 8.3 ns |
| exact only | 206 ns |

These are rough single run timings from the example, not a rigorous benchmark.

## Related work

Shewchuk's adaptive predicates (https://www.cs.cmu.edu/~quake/robust.html), the Rust `robust` crate (orient2d, incircle and others), and CGAL's `compare_distance_to_point`. This crate does not claim a new algorithm; it is a small, tested planar `compare_distance` for Rust, which `robust` does not have (see georust/robust#36).

## Limits

* The exact path uses `num-bigint` and is slow; adaptive expansion arithmetic in Shewchuk's style would be faster.
* The error bound is derived by hand and tested, not machine checked.

## License

MIT OR Apache-2.0
