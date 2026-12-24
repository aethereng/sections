//! The winding of an outline's loops: an outer loop counter-clockwise and a hole clockwise, so
//! [`aether_sections::Outline::properties`] subtracts a hole with no case for one.

use aether_sections::{Shape, outline};

/// For one shape of each kind; a hole wound the wrong way adds its area instead of subtracting it.
#[test]
fn an_outer_loop_runs_counter_clockwise_and_a_hole_clockwise() {
    let signed = |points: &[[f64; 2]]| {
        let mut a = 0.0;
        for (i, p) in points.iter().enumerate() {
            let q = points[(i + 1) % points.len()];
            a += p[0] * q[1] - q[0] * p[1];
        }
        a / 2.0
    };
    let kinds = [
        Shape::Rect { b: 0.2, h: 0.4 },
        Shape::Circle { d: 0.2 },
        Shape::Chs { d: 0.2, t: 0.01 },
        Shape::I {
            h: 0.3,
            b: 0.15,
            t_w: 0.0071,
            t_f: 0.0107,
            r: 0.015,
        },
        Shape::Rhs {
            b: 0.2,
            h: 0.1,
            t: 0.008,
            r: 0.016,
            built_up: false,
        },
        Shape::U {
            h: 0.2,
            b: 0.075,
            t_w: 0.0085,
            t_f: 0.0115,
        },
        Shape::C {
            h: 0.1,
            b: 0.06,
            t: 0.0012,
            g: 0.012,
        },
        Shape::L {
            h: 0.1,
            b: 0.07,
            t: 0.01,
            r: 0.01,
        },
    ];
    let mut holes = 0;
    for k in &kinds {
        let o = outline(k).unwrap();
        assert!(signed(&o.outer) > 0.0, "{k:?}");
        for hole in &o.holes {
            assert!(signed(hole) < 0.0, "{k:?}");
            holes += 1;
        }
    }
    assert_eq!(holes, 2, "the chs and the rhs");

    // a hole wound the wrong way
    let mut wrong = outline(&Shape::Chs { d: 0.2, t: 0.01 }).unwrap();
    let area = wrong.properties().area;
    let hole = -signed(&wrong.holes[0]);
    wrong.holes[0].reverse();
    let reversed = wrong.properties().area;
    assert!(
        ((reversed - (area + 2.0 * hole)) / (area + 2.0 * hole)).abs() < 1e-12,
        "{reversed} against {}",
        area + 2.0 * hole
    );
}
