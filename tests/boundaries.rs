use exact_distance::{
    Path, Point, compare_distance, compare_distance_exact, compare_distance_with_path,
};
use std::cmp::Ordering::{Equal, Greater, Less};

const O: Point = Point::new(0.0, 0.0);

#[test]
fn non_finite_in_every_position() {
    for value in [f64::INFINITY, f64::NEG_INFINITY, f64::NAN] {
        for index in 0..6 {
            let mut coords = [0.0; 6];
            coords[index] = value;
            let [x, y, ax, ay, bx, by] = coords;
            let (p, a, b) = (Point::new(x, y), Point::new(ax, ay), Point::new(bx, by));
            assert_eq!(compare_distance(p, a, b), None);
            assert_eq!(compare_distance_exact(p, a, b), None);
            assert_eq!(compare_distance_with_path(p, a, b), None);
        }
    }
    assert_eq!(compare_distance(O, Point::new(-0.0, 0.0), O), Some(Equal));
}

#[test]
fn rescaling_can_certify_distinct_extreme_distances() {
    for v in [f64::from_bits(1), f64::MIN_POSITIVE, f64::MAX] {
        let a = Point::new(v, 0.0);
        let b = Point::new(v, -v);
        assert_eq!(
            compare_distance_with_path(O, a, b),
            Some((Less, Path::Fast))
        );
        assert_eq!(
            compare_distance_with_path(O, b, a),
            Some((Greater, Path::Fast))
        );
    }
    // Even the subtraction overflows before scaling.
    let p = Point::new(-f64::MAX, 0.0);
    let a = Point::new(f64::MAX, 0.0);
    assert_eq!(
        compare_distance_with_path(p, a, O),
        Some((Greater, Path::Fast))
    );
}

#[test]
fn tiny_component_breaks_an_apparent_tie() {
    let tiny = f64::from_bits(1);
    let a = Point::new(f64::MAX, tiny);
    let b = Point::new(f64::MAX, -0.0);
    assert_eq!(
        compare_distance_with_path(O, a, b),
        Some((Greater, Path::Exact))
    );
    assert_eq!(compare_distance(O, b, a), Some(Less));
    // Scaling up would overflow the shared x coordinate.
    let p = Point::new(f64::MAX, 0.0);
    assert_eq!(
        compare_distance_with_path(p, a, b),
        Some((Greater, Path::Exact))
    );
}

#[test]
fn ties_and_neighbours_at_every_binary_scale() {
    for exp in -1074i32..=1023 {
        let bits = if exp < -1022 {
            1u64 << (exp + 1074)
        } else {
            ((exp + 1023) as u64) << 52
        };
        let x = f64::from_bits(bits);
        let p = Point::new(-x, -x);
        let a = Point::new(x, 0.0);
        for (y, expected) in [(bits - 1, Greater), (bits, Equal), (bits + 1, Less)] {
            let b = Point::new(0.0, f64::from_bits(y));
            assert_eq!(compare_distance(p, a, b), Some(expected), "exp={exp}");
            assert_eq!(compare_distance(p, b, a), Some(expected.reverse()));
            assert_eq!(compare_distance(p, a, b), compare_distance_exact(p, a, b));
        }
    }
}
