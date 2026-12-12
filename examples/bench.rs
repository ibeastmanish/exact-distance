//! Timing and fallback rate on three input sets, measured separately.
//! Usage: cargo run --release --example bench

use exact_distance::*;
use std::cmp::Ordering;
use std::hint::black_box;
use std::time::Instant;

fn rng(seed: u64) -> impl FnMut() -> f64 {
    let mut s = seed;
    move || {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        (s >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0
    }
}

fn ordinary(n: usize) -> Vec<[Point; 3]> {
    let mut r = rng(1);
    (0..n)
        .map(|_| [(); 3].map(|_| Point::new(r() * 1000.0, r() * 1000.0)))
        .collect()
}

fn near_ties(n: usize) -> Vec<[Point; 3]> {
    let mut r = rng(2);
    (0..n)
        .map(|_| {
            let p = Point::new(r() * 1000.0, r() * 1000.0);
            let (dx, dy) = (r() * 1000.0, r() * 1000.0);
            let mut b = Point::new(p.x - dx, p.y - dy);
            b.x = f64::from_bits(b.x.to_bits() + 1);
            [p, Point::new(p.x + dx, p.y + dy), b]
        })
        .collect()
}

fn extreme(n: usize) -> Vec<[Point; 3]> {
    let mut r = rng(3);
    let mut e = rng(4);
    let mut v = move || r() * 2f64.powi((e() * 1000.0) as i32);
    (0..n)
        .map(|_| [(); 3].map(|_| Point::new(v(), v())))
        .collect()
}

fn time(set: &[[Point; 3]], f: impl Fn(Point, Point, Point) -> Ordering) -> f64 {
    let t = Instant::now();
    for _ in 0..5 {
        for [p, a, b] in set {
            black_box(f(black_box(*p), black_box(*a), black_box(*b)));
        }
    }
    t.elapsed().as_nanos() as f64 / (5 * set.len()) as f64
}

fn main() {
    let n = 200_000;
    println!("| input set | naive f64 | compare_distance | exact only | exact fallback rate |");
    println!("|---|---:|---:|---:|---:|");
    for (name, set) in [
        ("ordinary", ordinary(n)),
        ("near ties", near_ties(n)),
        ("extreme magnitudes", extreme(n)),
    ] {
        let fallback = set
            .iter()
            .filter(|[p, a, b]| compare_distance_with_path(*p, *a, *b).unwrap().1 == Path::Exact)
            .count();
        let naive = time(&set, compare_distance_naive);
        let robust = time(&set, |p, a, b| compare_distance(p, a, b).unwrap());
        let exact = time(&set, |p, a, b| compare_distance_exact(p, a, b).unwrap());
        println!(
            "| {name} | {naive:.1} ns | {robust:.1} ns | {exact:.1} ns | {:.2}% |",
            100.0 * fallback as f64 / n as f64
        );
    }
}
