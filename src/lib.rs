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
//! inputs are converted to exact integers (every finite `f64` is an integer
//! times a power of two) and the comparison is done with big integers.

use num_bigint::BigInt;
use num_traits::{Signed, Zero};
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

/// Relative error coefficient for the fast filter. The analysis in
/// `fast_sign` shows the error is below `(5u + 30u^2)(A' + B')`; 8u leaves a
/// margin.
const REL_BOUND: f64 = 8.0 * U;

/// Absolute slack covering underflow in the four products (each loses at most
/// half of the smallest subnormal) and in the additions.
const ABS_BOUND: f64 = 64.0 * 4.9406564584124654e-324; // 64 * 2^-1074

/// How the answer was obtained. Useful for measuring how often the exact path
/// is needed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Path {
    Fast,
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
    Some((exact_compare(p, a, b), Path::Exact))
}

/// Floating point evaluation of |a - p|^2 - |b - p|^2 with an error filter.
///
/// Error analysis (u = unit roundoff; each operation has relative error at
/// most u when no overflow or underflow occurs):
///   dx = fl(ax - px) = (ax - px)(1 + d1), so fl(dx * dx) = (ax - px)^2 (1+d1)^2 (1+d2).
///   A' = fl(dx^2 + dy^2) satisfies |A' - A| <= ((1+u)^4 - 1) A <= (4u + 7u^2) A,
///   and likewise for B'. With det' = fl(A' - B'):
///   |det' - (A - B)| <= (4u + 7u^2)(A + B) + u |A' - B'|
///                    <= (5u + 30u^2)(A' + B')   for u = 2^-53.
/// So if |det'| > 8u (A' + B') + abs_slack, the sign of det' is the true sign.
fn fast_sign(p: Point, a: Point, b: Point) -> Option<Ordering> {
    let adx = a.x - p.x;
    let ady = a.y - p.y;
    let bdx = b.x - p.x;
    let bdy = b.y - p.y;
    let da = adx * adx + ady * ady;
    let db = bdx * bdx + bdy * bdy;
    let det = da - db;
    let sum = da + db;
    if !sum.is_finite() {
        return None; // overflow somewhere: let the exact path decide
    }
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
    let det = da - db;
    if det.is_zero() {
        Ordering::Equal
    } else if det.is_positive() {
        Ordering::Greater
    } else {
        Ordering::Less
    }
}

/// Exact reference with no fast path, used by tests and benchmarks.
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
