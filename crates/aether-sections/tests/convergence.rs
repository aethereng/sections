//! The exact integrals against the outline's polygon as its chords are refined: on every kind with
//! an arc (a filleted I or angle, a round bar, a round tube, a tube with rounded corners), its area,
//! second moments and fibre moment at fine chords reach the exact values, and at the drawn chords
//! they stand off by the slivers between chord and arc. On a kind with no arc the polygon is the
//! shape, and the two agree to rounding: the fibre moment and Wagner's coefficients.

use aether_sections::{Outline, Shape, build, fibre_moment, outline, outline_with, wagner};

/// `∫ y^m z^n dA` over the polygon about the point `c`, by Green's theorem on each edge:
/// `∮ y^(m+1) z^n / (m + 1) dz`, a polynomial along the edge that three Gauss points integrate
/// exactly up to degree five. A hole's clockwise run subtracts it.
fn polygon(o: &Outline, c: [f64; 2], m: i32, n: i32) -> f64 {
    let r = (0.6f64).sqrt() / 2.0;
    let gauss = [
        (0.5 - r, 5.0 / 18.0),
        (0.5, 8.0 / 18.0),
        (0.5 + r, 5.0 / 18.0),
    ];
    let mut sum = 0.0;
    for points in std::iter::once(&o.outer).chain(&o.holes) {
        for (i, p) in points.iter().enumerate() {
            let q = points[(i + 1) % points.len()];
            let (dy, dz) = (q[0] - p[0], q[1] - p[1]);
            for (s, w) in gauss {
                let (y, z) = (p[0] - c[0] + s * dy, p[1] - c[1] + s * dz);
                sum += w * y.powi(m + 1) * z.powi(n) / f64::from(m + 1) * dz;
            }
        }
    }
    sum
}

/// The polygon's fibre moment about the pole `[y0, z0]` from its centroid.
fn polygon_fibre(o: &Outline, pole: [f64; 2]) -> f64 {
    let c = o.properties().centroid;
    let at = [c[0] + pole[0], c[1] + pole[1]];
    let i = |m, n| polygon(o, at, m, n);
    let polar = i(2, 0) + i(0, 2);
    i(4, 0) + 2.0 * i(2, 2) + i(0, 4) - polar * polar / i(0, 0)
}

fn relative(got: f64, want: f64) -> f64 {
    ((got - want) / want).abs()
}

/// `(name, shape, pole)`: each kind with an arc, in mm, about the centroid and off it.
fn arcs() -> Vec<(&'static str, Shape, [f64; 2])> {
    vec![
        (
            "HE 200 A",
            Shape::I {
                h: 190.0,
                b: 200.0,
                t_w: 6.5,
                t_f: 10.0,
                r: 18.0,
            },
            [0.0, 0.0],
        ),
        (
            "IPE 300 off its centre",
            Shape::I {
                h: 300.0,
                b: 150.0,
                t_w: 7.1,
                t_f: 10.7,
                r: 15.0,
            },
            [-31.0, 12.5],
        ),
        ("round bar", Shape::Circle { d: 120.0 }, [0.0, 0.0]),
        (
            "round tube off its centre",
            Shape::Chs { d: 168.3, t: 7.1 },
            [9.0, -4.0],
        ),
        (
            "rounded tube",
            Shape::Rhs {
                b: 200.0,
                h: 100.0,
                t: 8.0,
                r: 16.0,
                built_up: false,
            },
            [0.0, 0.0],
        ),
        (
            "angle about its shear centre",
            Shape::L {
                h: 100.0,
                b: 75.0,
                t: 10.0,
                r: 10.0,
            },
            [-14.68, -27.02],
        ),
    ]
}

#[test]
fn a_fine_polygon_reaches_the_exact_area_moments_and_fibre_moment() {
    for (name, shape, pole) in arcs() {
        let exact = build(name, &shape).expect("a section");
        let fine = outline_with(&shape, 4096, 1024).expect("an outline");
        let p = fine.properties();
        for (what, got, want) in [
            ("A", p.area, exact.a),
            ("I_y", p.iy, exact.i_y),
            ("I_z", p.iz, exact.i_z),
        ] {
            assert!(
                relative(got, want) < 2e-6,
                "{name}: fine {what} {got} against {want}"
            );
        }
        let i_n = fibre_moment(&shape, pole).expect("a section");
        let got = polygon_fibre(&fine, pole);
        assert!(
            relative(got, i_n) < 5e-6,
            "{name}: fine I_n {got} against {i_n}"
        );
        // at the drawn chords the slivers show, so the comparison is live
        let drawn = polygon_fibre(&outline(&shape).expect("an outline"), pole);
        assert!(
            relative(drawn, i_n) > 1e-5,
            "{name}: drawn I_n {drawn} against {i_n}"
        );
    }
}

#[test]
fn a_shape_with_no_arc_is_its_polygon() {
    let sharp = [
        ("rectangle", Shape::Rect { b: 200.0, h: 400.0 }, [7.0, -3.0]),
        (
            "welded I",
            Shape::I {
                h: 400.0,
                b: 200.0,
                t_w: 10.0,
                t_f: 15.0,
                r: 0.0,
            },
            [0.0, 21.0],
        ),
        (
            "sharp tube",
            Shape::Rhs {
                b: 200.0,
                h: 100.0,
                t: 8.0,
                r: 0.0,
                built_up: true,
            },
            [0.0, 0.0],
        ),
        (
            "channel",
            Shape::U {
                h: 200.0,
                b: 75.0,
                t_w: 8.5,
                t_f: 11.5,
            },
            [-41.0, 0.0],
        ),
        (
            "lipped channel",
            Shape::C {
                h: 300.0,
                b: 100.0,
                t: 10.0,
                g: 20.0,
            },
            [-52.0, 0.0],
        ),
    ];
    for (name, shape, pole) in sharp {
        let i_n = fibre_moment(&shape, pole).expect("a section");
        let got = polygon_fibre(&outline(&shape).expect("an outline"), pole);
        assert!(
            relative(got, i_n) < 1e-12,
            "{name}: polygon I_n {got} against exact {i_n}"
        );
        // Wagner's coefficients about the pole taken as the shear centre, the polygon's about its
        // own centroid
        let drawn = outline(&shape).expect("an outline");
        let c = drawn.properties().centroid;
        let i = |m, n| polygon(&drawn, c, m, n);
        let want = [
            (i(3, 0) + i(1, 2)) / i(2, 0) - 2.0 * pole[0],
            (i(0, 3) + i(2, 1)) / i(0, 2) - 2.0 * pole[1],
        ];
        let got = wagner(&shape, pole).expect("a section");
        for k in 0..2 {
            // a length of the section: its radius of gyration, the pole's reach and the value
            let gyration = (i(2, 0) / i(0, 0)).sqrt();
            let scale = gyration + pole[0].abs() + pole[1].abs() + want[k].abs();
            assert!(
                (got[k] - want[k]).abs() <= 1e-12 * scale,
                "{name}: beta {k} {} against the polygon's {}",
                got[k],
                want[k]
            );
        }
    }
}
