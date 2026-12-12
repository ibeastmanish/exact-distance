//! Reproduces the stress test: p = (0, 0), a = (5k, 1), b = (3k, 4k) for
//! 100,000 consecutive k starting at 2^28. b is always strictly closer.
//! Also times the naive, robust and exact versions.

use exact_distance::*;
use std::cmp::Ordering;
use std::time::Instant;

fn main() {
    let o = Point::new(0.0, 0.0);
    let start = 1u64 << 28;
    let n = 100_000u64;
    let (mut right, mut tie, mut wrong, mut exact_path) = (0, 0, 0, 0);
    for k in start..start + n {
        let k = k as f64;
        let a = Point::new(5.0 * k, 1.0);
        let b = Point::new(3.0 * k, 4.0 * k);
        match compare_distance_naive(o, a, b) {
            Ordering::Greater => right += 1,
            Ordering::Equal => tie += 1,
            Ordering::Less => wrong += 1,
        }
        let (r, path) = compare_distance_with_path(o, a, b).unwrap();
        assert_eq!(r, Ordering::Greater);
        if path == Path::Exact {
            exact_path += 1;
        }
    }
    println!("Stress family, {n} cases, b is always closer:");
    println!("  naive f64: correct {right}, tie {tie}, wrong (picked a) {wrong}");
    println!("  compare_distance: correct {n}, exact fallback used {exact_path} times");

    // Timing on ordinary random inputs.
    let mut s = 0x2545F4914F6CDD1Du64;
    let mut rnd = || {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        (s >> 11) as f64 / (1u64 << 53) as f64 * 2000.0 - 1000.0
    };
    let pts: Vec<[Point; 3]> = (0..1_000_000)
        .map(|_| {
            [
                Point::new(rnd(), rnd()),
                Point::new(rnd(), rnd()),
                Point::new(rnd(), rnd()),
            ]
        })
        .collect();
    let time = |name: &str, f: &dyn Fn(Point, Point, Point) -> Ordering| {
        let t = Instant::now();
        let mut c = 0usize;
        for [p, a, b] in &pts {
            c += (f(*p, *a, *b) == Ordering::Less) as usize;
        }
        let ns = t.elapsed().as_nanos() as f64 / pts.len() as f64;
        println!("  {name:<18} {ns:6.1} ns per call (checksum {c})");
    };
    println!("Timing on 1,000,000 random points in [-1000, 1000]^2:");
    time("naive f64", &|p, a, b| compare_distance_naive(p, a, b));
    time("compare_distance", &|p, a, b| {
        compare_distance(p, a, b).unwrap()
    });
    time("exact only", &|p, a, b| {
        compare_distance_exact(p, a, b).unwrap()
    });
}
