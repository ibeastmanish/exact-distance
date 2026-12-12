//! Writes test cases and this crate's answers as f64 bit patterns, one case
//! per line, for the independent Python checker (verify/check.py).
//! Usage: cargo run --release --example dump_cases > cases.txt

use exact_distance::{Point, compare_distance};
use std::cmp::Ordering;
use std::io::{BufWriter, Write};

fn main() {
    let mut s = 0x9E3779B97F4A7C15u64;
    let mut next = move || {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        s
    };
    let out = std::io::stdout();
    let mut w = BufWriter::new(out.lock());
    let mut emit = |p: Point, a: Point, b: Point| {
        let r = match compare_distance(p, a, b).unwrap() {
            Ordering::Less => -1,
            Ordering::Equal => 0,
            Ordering::Greater => 1,
        };
        let c = [p.x, p.y, a.x, a.y, b.x, b.y].map(|v| format!("{:016x}", v.to_bits()));
        writeln!(w, "{} {}", c.join(" "), r).unwrap();
    };
    for i in 0..100_000u64 {
        let mode = i % 4;
        let raw = |n: u64| f64::from_bits(n);
        let (p, a, b) = match mode {
            // any finite bit pattern
            0 => {
                let mut f = || loop {
                    let v = raw(next());
                    if v.is_finite() {
                        break v;
                    }
                };
                (
                    Point::new(f(), f()),
                    Point::new(f(), f()),
                    Point::new(f(), f()),
                )
            }
            // reflection tie, optionally nudged by one ulp
            1 | 2 => {
                let sc = 2f64.powi((next() % 120) as i32 - 60);
                let u = |n: u64| (n >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0;
                let p = Point::new(u(next()) * sc, u(next()) * sc);
                let (dx, dy) = (u(next()) * sc, u(next()) * sc);
                let mut b = Point::new(p.x - dx, p.y - dy);
                if mode == 2 {
                    b.x = f64::from_bits(b.x.to_bits() + 1);
                }
                (p, Point::new(p.x + dx, p.y + dy), b)
            }
            // stress family
            _ => {
                let k = ((1u64 << 28) + i) as f64;
                (
                    Point::new(0.0, 0.0),
                    Point::new(5.0 * k, 1.0),
                    Point::new(3.0 * k, 4.0 * k),
                )
            }
        };
        emit(p, a, b);
    }
}
