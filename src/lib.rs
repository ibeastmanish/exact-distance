//! Exact comparison of distances between points in the plane.
//!
//! `compare_distance(p, a, b)` answers "is `a` or `b` closer to `p`?" with the
//! mathematically correct answer for every finite `f64` input. Plain floating
//! point arithmetic can get this wrong when the two distances are very close,
//! for example `p = (0, 0)`, `a = (5k, 1)`, `b = (3k, 4k)` for large `k`.
//!
//! The function first evaluates the difference of squared distances in `f64`
//! together with a forward error bound. If the computed value is larger than
//! the bound, its sign is guaranteed correct and is returned. Otherwise the
//! comparison uses exact integers, first trying a bounded `i128` calculation
//! and then arbitrary precision if needed.
//!
//! ```
//! use exact_distance::{Point, compare_distance};
//! use std::cmp::Ordering;
//!
//! let p = Point::new(0.0, 0.0);
//! let k = 268_435_459.0;
//! let a = Point::new(5.0 * k, 1.0);
//! let b = Point::new(3.0 * k, 4.0 * k);
//! // The squared distances differ by exactly one.
//! assert_eq!(compare_distance(p, a, b), Some(Ordering::Greater));
//! ```

use num_bigint::BigInt;
use num_traits::Zero;
use std::cmp::Ordering;

/// A point in the plane.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

impl Point {
    pub const fn new(x: f64, y: f64) -> Self {
        Point { x, y }
    }

    fn is_finite(&self) -> bool {
        self.x.is_finite() && self.y.is_finite()
    }
}

/// Unit roundoff for f64 (half a unit in the last place of 1.0).
const U: f64 = f64::EPSILON / 2.0;

/// Conservative relative allowance for the filter (see docs/numerics.md).
const REL_BOUND: f64 = 8.0 * U;

/// Absolute slack covering underflow in the four products (each loses at most
/// half of the smallest subnormal) and in the additions.
const ABS_BOUND: f64 = f64::from_bits(64); // 64 * 2^-1074

/// How the answer was obtained. Useful for measuring how often the exact path
/// is needed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Path {
    /// The error filter decided, possibly after exact power-of-two scaling.
    Fast,
    /// Integer arithmetic decided, using either i128 or BigInt.
    Exact,
}

/// Compares the distances from `p` to `a` and from `p` to `b`.
///
/// Returns `Some(Ordering::Less)` if `a` is strictly closer to `p`,
/// `Some(Ordering::Greater)` if `b` is strictly closer, and
/// `Some(Ordering::Equal)` if they are exactly equally far.
/// Returns `None` if any coordinate is NaN or infinite.
pub fn compare_distance(p: Point, a: Point, b: Point) -> Option<Ordering> {
    compare_distance_with_path(p, a, b).map(|(o, _)| o)
}

/// Same as [`compare_distance`], also reporting which path produced the answer.
pub fn compare_distance_with_path(p: Point, a: Point, b: Point) -> Option<(Ordering, Path)> {
    if !(p.is_finite() && a.is_finite() && b.is_finite()) {
        return None;
    }
    if let Some(o) = fast_sign(p, a, b) {
        return Some((o, Path::Fast));
    }
    let order = compact_compare(p, a, b).unwrap_or_else(|| exact_compare(p, a, b));
    Some((order, Path::Exact))
}

fn squared_distances(p: Point, a: Point, b: Point) -> (f64, f64) {
    let dx = a.x - p.x;
    let dy = a.y - p.y;
    let ex = b.x - p.x;
    let ey = b.y - p.y;
    (dx * dx + dy * dy, ex * ex + ey * ey)
}

// Retry extreme cases once. Scaling all six inputs by the same power of
// two preserves order. Round-trip each coordinate to catch overflow and
// lost bits, including a subnormal result rounded up to MIN_POSITIVE.
fn rescaled(p: Point, a: Point, b: Point, overflow: bool) -> Option<(f64, f64)> {
    // 2^-564 maps MAX below 2^460. In the other direction, 2^564
    // maps the smallest subnormal to 2^-510, whose square is normal.
    let exponent = if overflow { 1023 - 564 } else { 1023 + 564 };
    let factor = f64::from_bits(exponent << 52);
    let inverse = factor.recip();
    let scale = |v: f64| {
        let scaled = v * factor;
        (scaled * inverse == v).then_some(scaled)
    };
    let point = |q: Point| Some(Point::new(scale(q.x)?, scale(q.y)?));
    Some(squared_distances(point(p)?, point(a)?, point(b)?))
}

// The rounded coordinate difference occurs twice in each square. Together
// with rounding the product and sum this gives four factors (1 + delta),
// |delta| <= u. Including the final subtraction costs about 5u in total.
// See docs/numerics.md for the bound, including subnormal terms.
fn fast_sign(p: Point, a: Point, b: Point) -> Option<Ordering> {
    let (mut da, mut db) = squared_distances(p, a, b);
    let mut sum = da + db;
    if !sum.is_finite() || sum < f64::MIN_POSITIVE {
        (da, db) = rescaled(p, a, b, !sum.is_finite())?;
        sum = da + db;
        if !sum.is_finite() {
            return None;
        }
    }
    let det = da - db;
    let bound = REL_BOUND * sum + ABS_BOUND;
    if det > bound {
        Some(Ordering::Greater)
    } else if det < -bound {
        Some(Ordering::Less)
    } else {
        None
    }
}

/// Splits a finite f64 into (m, e) with value = m * 2^e exactly.
fn decompose(x: f64) -> (i64, i32) {
    let bits = x.to_bits();
    let sign = if bits >> 63 == 1 { -1 } else { 1 };
    let exp_bits = ((bits >> 52) & 0x7ff) as i32;
    let frac = (bits & ((1u64 << 52) - 1)) as i64;
    if exp_bits == 0 {
        (sign * frac, -1074) // zero or subnormal
    } else {
        (sign * (frac | (1i64 << 52)), exp_bits - 1075)
    }
}

// Express each input as an odd integer times a power of two. Removing
// trailing zeros lets ordinary integer coordinates share a small grid.
fn compact_compare(p: Point, a: Point, b: Point) -> Option<Ordering> {
    let coords = [p.x, p.y, a.x, a.y, b.x, b.y].map(|v| {
        let (m, e) = decompose(v);
        if m == 0 {
            return (0, i32::MAX);
        }
        let zeros = m.trailing_zeros();
        (m >> zeros, e + zeros as i32)
    });
    let emin = coords.iter().map(|&(_, e)| e).min()?;
    let mut grid = [0i128; 6];
    for (out, (m, e)) in grid.iter_mut().zip(coords) {
        if m == 0 {
            continue;
        }
        let shift = (e - emin) as u32;
        // |coord| < 2^62 implies |delta| < 2^63, hence the sum of
        // two squared differences is strictly less than 2^127.
        let bits = u64::BITS - m.unsigned_abs().leading_zeros();
        if bits + shift > 62 {
            return None;
        }
        *out = i128::from(m) << shift;
    }
    let [px, py, ax, ay, bx, by] = grid;
    let sq = |v: i128| v * v;
    Some((sq(ax - px) + sq(ay - py)).cmp(&(sq(bx - px) + sq(by - py))))
}

/// Exact comparison using big integers.
fn exact_compare(p: Point, a: Point, b: Point) -> Ordering {
    let coords = [p.x, p.y, a.x, a.y, b.x, b.y].map(decompose);
    let emin = coords
        .iter()
        .filter(|(m, _)| *m != 0)
        .map(|(_, e)| *e)
        .min()
        .unwrap_or(0);
    // Every coordinate becomes an exact integer after scaling by 2^-emin.
    let [px, py, ax, ay, bx, by] = coords.map(|(m, e)| {
        if m == 0 {
            BigInt::zero()
        } else {
            BigInt::from(m) << ((e - emin) as usize)
        }
    });
    let sq = |v: BigInt| &v * &v;
    let da = sq(&ax - &px) + sq(&ay - &py);
    let db = sq(&bx - &px) + sq(&by - &py);
    da.cmp(&db)
}

/// BigInt reference that bypasses both optimizations, used by tests and benchmarks.
#[doc(hidden)]
pub fn compare_distance_exact(p: Point, a: Point, b: Point) -> Option<Ordering> {
    if !(p.is_finite() && a.is_finite() && b.is_finite()) {
        return None;
    }
    Some(exact_compare(p, a, b))
}

/// Plain f64 comparison, shown for contrast. Not robust.
#[doc(hidden)]
pub fn compare_distance_naive(p: Point, a: Point, b: Point) -> Ordering {
    let da = (a.x - p.x) * (a.x - p.x) + (a.y - p.y) * (a.y - p.y);
    let db = (b.x - p.x) * (b.x - p.x) + (b.y - p.y) * (b.y - p.y);
    da.partial_cmp(&db).unwrap_or(Ordering::Equal)
}

#[cfg(test)]
mod tests {
    use super::*;

    const O: Point = Point::new(0.0, 0.0);

    #[test]
    fn rounded_scaling_must_retry_with_original_inputs() {
        // Just below 2^-458. Multiplying by 2^-564 rounds up to
        // MIN_POSITIVE, so testing is_normal() alone would miss it.
        let x = f64::from_bits(2f64.powi(-458).to_bits() - 1);
        assert_eq!(x * 2f64.powi(-564), f64::MIN_POSITIVE);
        assert_eq!(rescaled(O, Point::new(x, 0.0), O, true), None);
    }

    #[test]
    fn compact_grid_limits() {
        // 1 keeps the grid spacing at one. Both squared differences
        // approach 2^126 on the same side of the comparison.
        let edge = 2f64.powi(62);
        let inside = f64::from_bits(edge.to_bits() - 1);
        let p = Point::new(-inside, -inside);
        let a = Point::new(inside, inside);
        let b = Point::new(1.0, 0.0);
        assert_eq!(compact_compare(p, a, b), Some(Ordering::Greater));
        assert_eq!(compact_compare(O, O, O), Some(Ordering::Equal));
        for v in [edge, -edge, f64::MAX] {
            assert_eq!(compact_compare(p, Point::new(v, inside), b), None);
        }
        let tiny = f64::from_bits(1);
        let a = Point::new(edge, tiny);
        let b = Point::new(edge, 0.0);
        assert_eq!(compact_compare(O, a, b), None);
        assert_eq!(compare_distance(O, a, b), Some(Ordering::Greater));
    }

    #[test]
    fn simple_cases() {
        assert_eq!(
            compare_distance(O, Point::new(1.0, 0.0), Point::new(2.0, 0.0)),
            Some(Ordering::Less)
        );
        assert_eq!(
            compare_distance(O, Point::new(3.0, 4.0), Point::new(5.0, 0.0)),
            Some(Ordering::Equal)
        );
        assert_eq!(compare_distance(O, Point::new(f64::NAN, 0.0), O), None);
    }

    #[test]
    fn subnormal_and_huge() {
        let t = f64::from_bits(1); // smallest subnormal
        assert_eq!(
            compare_distance(O, Point::new(t, 0.0), Point::new(0.0, t)),
            Some(Ordering::Equal)
        );
        assert_eq!(
            compare_distance(O, Point::new(t, t), Point::new(t, 0.0)),
            Some(Ordering::Greater)
        );
        let m = f64::MAX;
        assert_eq!(
            compare_distance(O, Point::new(m, 0.0), Point::new(0.0, m)),
            Some(Ordering::Equal)
        );
        assert_eq!(
            compare_distance(Point::new(-m, 0.0), Point::new(m, 0.0), Point::new(0.0, m)),
            Some(Ordering::Greater)
        );
    }
}
