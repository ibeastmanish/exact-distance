//! Differential tests: the robust predicate must agree with the exact
//! big integer reference on every case.

use exact_distance::{Point, compare_distance, compare_distance_exact};
use rand::{Rng, SeedableRng, rngs::StdRng};
use std::cmp::Ordering;

fn next_up(x: f64) -> f64 {
    if x.is_nan() || x == f64::INFINITY {
        return x;
    }
    if x == 0.0 {
        return f64::from_bits(1);
    }
    let b = x.to_bits();
    f64::from_bits(if x > 0.0 { b + 1 } else { b - 1 })
}

fn random_f64(rng: &mut StdRng) -> f64 {
    // Generate subnormals explicitly, and include the largest finite binade.
    let exponent = rng.gen_range(-1074i32..=1023);
    let fraction = rng.gen_range(0u64..1 << 52);
    let bits = if exponent < -1022 {
        // Force the leading 1 to the requested subnormal position.
        let leading = 1u64 << (exponent + 1074);
        leading | (fraction & (leading - 1))
    } else {
        ((exponent + 1023) as u64) << 52 | fraction
    };
    let value = f64::from_bits(bits);
    if rng.gen_bool(0.5) { value } else { -value }
}

fn check(p: Point, a: Point, b: Point) {
    assert_eq!(
        compare_distance(p, a, b),
        compare_distance_exact(p, a, b),
        "p={p:?} a={a:?} b={b:?}"
    );
}

#[test]
fn pythagorean_family_100k() {
    let o = Point::new(0.0, 0.0);
    for k in (1u64 << 28)..(1u64 << 28) + 100_000 {
        let k = k as f64;
        let a = Point::new(5.0 * k, 1.0);
        let b = Point::new(3.0 * k, 4.0 * k);
        assert_eq!(compare_distance(o, a, b), Some(Ordering::Greater));
    }
}

#[test]
fn near_ties_by_symmetry_400k() {
    // b is a reflection of a through p, so the distances are exactly equal;
    // then nudge one coordinate by a single ulp.
    let mut rng = StdRng::seed_from_u64(1);
    for _ in 0..400_000 {
        let scale = 2f64.powi(rng.gen_range(-60..60));
        let p = Point::new(
            rng.gen_range(-1.0..1.0) * scale,
            rng.gen_range(-1.0..1.0) * scale,
        );
        let dx: f64 = rng.gen_range(-1.0..1.0) * scale;
        let dy: f64 = rng.gen_range(-1.0..1.0) * scale;
        let a = Point::new(p.x + dx, p.y + dy);
        let mut b = Point::new(p.x - dx, p.y - dy);
        match rng.gen_range(0..3) {
            0 => {}
            1 => b.x = next_up(b.x),
            _ => b.y = next_up(b.y),
        }
        check(p, a, b);
    }
}

#[test]
fn integer_grid_ties_200k() {
    // Integer coordinates make exact ties common: (x, y) vs (y, x) and
    // Pythagorean rearrangements, at magnitudes where squares exceed 2^53.
    let mut rng = StdRng::seed_from_u64(2);
    for _ in 0..200_000 {
        let big = 1i64 << rng.gen_range(20..40);
        let x = rng.gen_range(-big..big) as f64;
        let y = rng.gen_range(-big..big) as f64;
        let p = Point::new(0.0, 0.0);
        let a = Point::new(x, y);
        let b = match rng.gen_range(0..3) {
            0 => Point::new(y, x),
            1 => Point::new(-y, x + 1.0),
            _ => Point::new(x, y + 1.0),
        };
        check(p, a, b);
    }
}

#[test]
fn random_full_range_300k() {
    let mut rng = StdRng::seed_from_u64(3);
    for _ in 0..300_000 {
        let p = Point::new(random_f64(&mut rng), random_f64(&mut rng));
        let a = Point::new(random_f64(&mut rng), random_f64(&mut rng));
        let b = Point::new(random_f64(&mut rng), random_f64(&mut rng));
        check(p, a, b);
    }
}
