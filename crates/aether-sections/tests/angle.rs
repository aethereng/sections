//! The plain angle, which the reference has none of: its area, centroid, second moments and principal
//! axes against the tables of EN 10056-1, its torsion constant and mono-symmetry index against a
//! producer's tables, and its moduli, shear areas, fibre moment and Wagner coefficients against
//! closed forms and sums in doubles.
//!
//! A tabulated angle has toes rounded to half its root radius, which the shape does not: the test
//! takes the two toes off the shape's values by their closed forms and then holds the printed digits.
//!
//! `cargo test -p aether-sections --test angle -- --nocapture` prints the tables.

use aether_sections::{
    ANGLE_R_OUT_OF_SPAN, ANGLE_R_OVER_T, PrincipalAxes, Section, Shape, build, fibre_moment,
    outline, wagner,
};
use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI};

fn angle(h: f64, b: f64, t: f64, r: f64) -> Section {
    build("angle", &Shape::L { h, b, t, r }).expect("an angle")
}

fn axes(s: &Section) -> PrincipalAxes {
    s.axes.expect("an angle has its principal axes")
}

/// The shear centre from the centroid, in the axes along the legs.
fn shear_centre(s: &Section) -> [f64; 2] {
    [-s.y_o.expect("y_o"), -s.z_o.expect("z_o")]
}

fn relative(got: f64, want: f64) -> f64 {
    ((got - want) / want).abs()
}

/// Area integrals `∫ 1, y, z, y², z², y z` from the outside of the corner.
#[derive(Clone, Copy)]
struct Sums([f64; 6]);

impl Sums {
    /// The built section's, moved from its centroid.
    fn of(s: &Section, t: f64) -> Sums {
        let [y, z] = shear_centre(s).map(|v| t / 2.0 - v);
        let a = s.a;
        Sums([
            a,
            a * y,
            a * z,
            s.i_z + a * y * y,
            s.i_y + a * z * z,
            axes(s).i_yz + a * y * z,
        ])
    }

    /// Less what a radius `r` cuts off the square toe whose faces are `y = y1` and `z = z1`, the
    /// material below both: the r × r square less its quarter disc, by its integrals from the faces.
    fn less_toe(self, y1: f64, z1: f64, r: f64) -> Sums {
        let r2 = r * r;
        let a = r2 * (1.0 - FRAC_PI_4);
        let first = r2 * r * (5.0 / 6.0 - FRAC_PI_4);
        let second = r2 * r2 * (1.0 - 5.0 * PI / 16.0);
        let product = r2 * r2 * (19.0 / 24.0 - FRAC_PI_4);
        let cut = [
            a,
            a * y1 - first,
            a * z1 - first,
            a * y1 * y1 - 2.0 * y1 * first + second,
            a * z1 * z1 - 2.0 * z1 * first + second,
            a * y1 * z1 - (y1 + z1) * first + product,
        ];
        Sums(std::array::from_fn(|k| self.0[k] - cut[k]))
    }

    /// `(A, z_c, y_c, I_y, I_z, I_u, I_v, tan α)`.
    fn tabulated(self) -> [f64; 8] {
        let [a, sy, sz, syy, szz, syz] = self.0;
        let (y, z) = (sy / a, sz / a);
        let (i_z, i_y, p) = (syy - a * y * y, szz - a * z * z, a * y * z - syz);
        let (mean, d) = ((i_y + i_z) / 2.0, (i_y - i_z) / 2.0);
        let root = (d * d + p * p).sqrt();
        let tan = libm::tan(libm::atan2(p, d) / 2.0);
        [a, z, y, i_y, i_z, mean + root, mean - root, tan]
    }
}

/// A row of the tables: h, b, t, r in mm, then A (cm²), the centroid along h and along b (cm), I
/// about the axis across h and across b, I_u, I_v (cm⁴) and tan α, each as printed.
type Row = ([f64; 4], [&'static str; 8]);

/// EN 10056-1, tables 1 and 2: 45 x 45 x 5 from the 2017 edition, which added it, and the others as
/// DIN EN 10056-1 (10.1998) prints them. The standard has no 100 x 70 x 10: the two unequal angles
/// beside it stand here.
const EN_10056_1: [Row; 7] = [
    (
        [45.0, 45.0, 5.0, 7.0],
        ["4.30", "1.28", "1.28", "7.84", "7.84", "12.5", "3.24", "1"],
    ),
    (
        [100.0, 100.0, 10.0, 12.0],
        ["19.2", "2.82", "2.82", "177", "177", "280", "73.0", "1"],
    ),
    (
        [100.0, 65.0, 10.0, 10.0],
        [
            "15.6", "3.36", "1.63", "154", "51.0", "175", "30.1", "0.410",
        ],
    ),
    (
        [100.0, 75.0, 10.0, 10.0],
        [
            "16.6", "3.19", "1.95", "162", "77.6", "197", "42.2", "0.544",
        ],
    ),
    (
        [200.0, 100.0, 10.0, 15.0],
        [
            "29.2", "6.93", "2.01", "1220", "210", "1290", "135", "0.263",
        ],
    ),
    (
        [150.0, 90.0, 12.0, 12.0],
        ["27.5", "5.08", "2.12", "627", "171", "694", "104", "0.358"],
    ),
    (
        [60.0, 40.0, 6.0, 6.0],
        [
            "5.68", "2.00", "1.01", "20.1", "7.12", "23.1", "4.16", "0.431",
        ],
    ),
];

/// What a printed value may be off by: half its last digit, three figures being printed.
fn half_a_digit(printed: &str) -> f64 {
    let decimals = printed.split('.').nth(1).map_or(0, str::len);
    let whole = printed.parse::<f64>().expect("a number") >= 1000.0;
    let step = if whole { 10.0 } else { 1.0 };
    0.5 * (0..decimals).fold(step, |s, _| s / 10.0) * (1.0 + 1e-9)
}

/// Every printed digit, but for the principal moments of 45 x 45 x 5: the table's pair sums to 15.74
/// where twice its I_y is 15.68, and `I_u + I_v = I_y + I_z` on any axes. Those two are held to 1 %.
#[test]
fn the_tabulated_angles_less_their_toes() {
    let units = [1e2, 1e1, 1e1, 1e4, 1e4, 1e4, 1e4, 1.0];
    let names = ["A", "z_c", "y_c", "I_y", "I_z", "I_u", "I_v", "tan"];
    let mut off = Vec::new();
    for ([h, b, t, r], printed) in EN_10056_1 {
        let square = Sums::of(&angle(h, b, t, r), t);
        let got = square
            .less_toe(b, t, r / 2.0)
            .less_toe(t, h, r / 2.0)
            .tabulated();
        let whole = square.tabulated();
        println!("{h} x {b} x {t}, r {r}");
        for k in 0..8 {
            let want: f64 = printed[k].parse().expect("a number");
            let (value, plain) = (got[k] / units[k], whole[k] / units[k]);
            println!(
                "  {:<4}{value:>10.4}  printed {:>6}  square toes {plain:>10.4} ({:+.2} %)",
                names[k],
                printed[k],
                100.0 * (plain / value - 1.0)
            );
            let slack = if h == 45.0 && (k == 5 || k == 6) {
                0.01 * want
            } else {
                half_a_digit(printed[k])
            };
            if (value - want).abs() > slack {
                off.push(format!("{h}x{b}x{t} {}: {value} against {want}", names[k]));
            }
        }
    }
    assert!(off.is_empty(), "{}", off.join("\n"));
}

/// h, b, t, r in mm; the torsional constant J in cm⁴ and, for unequal legs, the size of the
/// mono-symmetry index `ψa = (2 v0 − ∫ v (u² + v²) dA / I_u) / t`, whose sign goes with the sense of
/// v, as British Steel's datasheets of equal and unequal angles to EN 10056-1 print them.
const BRITISH_STEEL: [([f64; 4], &str, Option<f64>); 18] = [
    ([120.0, 120.0, 8.0, 13.0], "4.44", None),
    ([120.0, 120.0, 10.0, 13.0], "8.41", None),
    ([120.0, 120.0, 12.0, 13.0], "14.21", None),
    ([120.0, 120.0, 15.0, 13.0], "27.04", None),
    ([150.0, 150.0, 10.0, 16.0], "10.80", None),
    ([150.0, 150.0, 12.0, 16.0], "18.21", None),
    ([150.0, 150.0, 15.0, 16.0], "34.62", None),
    ([150.0, 150.0, 18.0, 16.0], "58.57", None),
    ([200.0, 200.0, 16.0, 18.0], "56.09", None),
    ([200.0, 200.0, 18.0, 18.0], "78.95", None),
    ([200.0, 200.0, 20.0, 18.0], "107.19", None),
    ([200.0, 200.0, 24.0, 18.0], "181.89", None),
    ([200.0, 100.0, 10.0, 15.0], "10.7", Some(13.90)),
    ([200.0, 100.0, 12.0, 15.0], "18.0", Some(11.50)),
    ([200.0, 100.0, 15.0, 15.0], "34.3", Some(9.19)),
    ([200.0, 150.0, 12.0, 15.0], "20.9", Some(6.97)),
    ([200.0, 150.0, 15.0, 15.0], "39.9", Some(5.55)),
    ([200.0, 150.0, 18.0, 15.0], "67.9", Some(4.60)),
];

/// The torsion constant to every printed digit, which the toes do not enter; and Wagner's
/// coefficient along v about the shear centre over the thickness, to 1 % with its toes square.
#[test]
fn the_torsion_constant_and_the_mono_symmetry_index_are_the_producers() {
    for ([h, b, t, r], j, index) in BRITISH_STEEL {
        let s = angle(h, b, t, r);
        let got = s.i_t.expect("I_T") / 1e4;
        let want: f64 = j.parse().expect("a number");
        assert!(
            (got - want).abs() <= half_a_digit(j),
            "{h}x{b}x{t}: J {got} against {j}"
        );
        let betas = wagner(&s.shape, shear_centre(&s)).unwrap();
        let [_, beta_v] = axes(&s).turn.to_principal(betas);
        println!("{h} x {b} x {t}: J {got:.3} ({j}), index {:.3}", beta_v / t);
        match index {
            Some(index) => assert!(
                relative(beta_v / t, index) < 0.01,
                "{h}x{b}x{t}: {} against {index}",
                beta_v / t
            ),
            // equal legs are symmetric about u
            None => assert_eq!(beta_v, 0.0, "{h}x{b}x{t}"),
        }
    }
}

/// A sharp root takes the open walls' `Σ l t³ / 3`, as the channel does. A fillet past r/t 2 is
/// refused by `build` in its words, while the outline still draws it.
#[test]
fn the_torsion_constant_has_a_span() {
    let sharp = angle(100.0, 70.0, 10.0, 0.0).i_t.expect("I_T");
    assert_eq!(sharp, 160.0 * 1000.0 / 3.0);
    let at = |r: f64| Shape::L {
        h: 100.0,
        b: 70.0,
        t: 10.0,
        r,
    };
    assert_eq!(ANGLE_R_OVER_T, 2.0);
    build("angle", &at(20.0)).expect("at the span's end");
    let refused = build("angle", &at(20.5)).expect_err("past the span");
    assert_eq!(refused, ANGLE_R_OUT_OF_SPAN);
    outline(&at(20.5)).expect("the outline reads no torsion constant");
}

/// Equal legs: the major axis is the angle's own axis of symmetry, at 45 degrees to the bit, the
/// shear centre lies on it, and the axes are the sum and the difference along the legs.
#[test]
fn equal_legs_turn_by_an_eighth_of_a_circle() {
    for (l, t, r) in [(100.0, 10.0, 12.0), (45.0, 5.0, 7.0), (90.0, 9.0, 0.0)] {
        let s = angle(l, l, t, r);
        let p = axes(&s);
        assert_eq!(p.alpha, FRAC_PI_4);
        assert_eq!(p.turn.cos.to_bits(), p.turn.sin.to_bits());
        assert_eq!(p.turn.cos, std::f64::consts::FRAC_1_SQRT_2);
        assert_eq!(s.i_y.to_bits(), s.i_z.to_bits());
        assert!(relative(p.i_u, s.i_y - p.i_yz) < 1e-15);
        assert!(relative(p.i_v, s.i_y + p.i_yz) < 1e-15);
        let [u0, v0] = p.turn.to_principal(shear_centre(&s));
        assert_eq!(v0, 0.0);
        assert!(u0 < 0.0, "the corner lies towards -u");
        // the tips are furthest from u, the corner's outside or the legs' inner edges from v
        assert!(relative(p.w_el_u, p.i_u * std::f64::consts::SQRT_2 / l) < 1e-14);
    }
}

/// The two legs exchanged: the mirror image across the bisector, so the same principal moments,
/// moduli and shear areas to the bit, and the angle's complement.
#[test]
fn the_legs_exchanged_are_the_mirror_image() {
    let (s, m) = (
        angle(100.0, 65.0, 10.0, 10.0),
        angle(65.0, 100.0, 10.0, 10.0),
    );
    let (p, q) = (axes(&s), axes(&m));
    assert!(p.alpha < FRAC_PI_4 && q.alpha > FRAC_PI_4);
    assert!((p.alpha + q.alpha - FRAC_PI_2).abs() < 1e-15);
    for (what, a, b) in [
        ("A", s.a, m.a),
        ("I", s.i_y, m.i_z),
        ("I_yz", p.i_yz, q.i_yz),
        ("I_u", p.i_u, q.i_u),
        ("I_v", p.i_v, q.i_v),
        ("cos", p.turn.cos, q.turn.sin),
        ("W_el_u", p.w_el_u, q.w_el_u),
        ("W_el_v", p.w_el_v, q.w_el_v),
        ("I_T", s.i_t.unwrap(), m.i_t.unwrap()),
        ("shear centre", s.y_o.unwrap(), m.z_o.unwrap()),
        ("A_s", s.a_s_y, m.a_s_z),
        ("A_s_u", p.a_s_u, q.a_s_u),
        ("A_s_v", p.a_s_v, q.a_s_v),
    ] {
        assert_eq!(a.to_bits(), b.to_bits(), "{what}: {a} against {b}");
    }
}

/// The principal axes against the outline turned onto them: no product of inertia, the two second
/// moments, and each modulus the second moment over the furthest point. Sharp roots, whose polygon is
/// the shape.
#[test]
fn the_turned_outline_has_no_product_of_inertia() {
    for (h, b, t) in [
        (100.0, 70.0, 10.0),
        (70.0, 100.0, 10.0),
        (45.0, 45.0, 5.0),
        (300.0, 40.0, 3.0),
    ] {
        let s = angle(h, b, t, 0.0);
        let p = axes(&s);
        let mut drawn = outline(&s.shape).unwrap();
        for at in &mut drawn.outer {
            *at = p.turn.to_principal(*at);
        }
        let turned = drawn.properties();
        assert!(relative(turned.area, s.a) < 1e-13);
        assert!(
            turned.iyz.abs() < 1e-12 * p.i_u,
            "{h}x{b}: {} beside {}",
            turned.iyz,
            p.i_u
        );
        assert!(relative(turned.iy, p.i_u) < 1e-12);
        assert!(relative(turned.iz, p.i_v) < 1e-12);
        let far = |k: usize| drawn.outer.iter().map(|q| q[k].abs()).fold(0.0, f64::max);
        assert!(relative(p.w_el_u, p.i_u / far(1)) < 1e-12);
        assert!(relative(p.w_el_v, p.i_v / far(0)) < 1e-12);
        assert!(relative(libm::cos(p.alpha), p.turn.cos) < 1e-15);
        assert!(relative(libm::sin(p.alpha), p.turn.sin) < 1e-15);
    }
}

/// The shear flow's energy per unit wall, `∫ q² ds / t`, of a unit force along `n` on the centreline
/// of legs `lh` and `lb`, by the midpoint rule from each free end: `(F, the flow left at the crossing)`.
fn flow_energy(lh: f64, lb: f64, t: f64, n: [f64; 2]) -> (f64, [f64; 2]) {
    const PIECES: usize = 20_000;
    let (yc, zc) = (lb * lb / (2.0 * (lb + lh)), lh * lh / (2.0 * (lb + lh)));
    // per leg: its free end and the way to the crossing
    let legs = [
        ([lb - yc, -zc], [-1.0, 0.0], lb),
        ([-yc, lh - zc], [0.0, -1.0], lh),
    ];
    let points = |k: usize| {
        let (end, way, length) = legs[k];
        let ds = length / PIECES as f64;
        (0..PIECES).map(move |i| {
            let s = (i as f64 + 0.5) * ds;
            ([end[0] + way[0] * s, end[1] + way[1] * s], ds)
        })
    };
    let (mut jy, mut jz, mut jyz) = (0.0, 0.0, 0.0);
    for ([y, z], ds) in points(0).chain(points(1)) {
        jy += y * y * t * ds;
        jz += z * z * t * ds;
        jyz += y * z * t * ds;
    }
    let det = jy * jz - jyz * jyz;
    let slope = [
        (jz * n[0] - jyz * n[1]) / det,
        (jy * n[1] - jyz * n[0]) / det,
    ];
    let mut energy = 0.0;
    let left = [0, 1].map(|k| {
        let mut q = 0.0;
        for ([y, z], ds) in points(k) {
            let dq = (y * slope[0] + z * slope[1]) * t * ds;
            let mid = q + dq / 2.0;
            energy += mid * mid / t * ds;
            q += dq;
        }
        q
    });
    (energy, left)
}

/// The four shear areas against the flow summed along the walls, whose two legs meet with no flow
/// left over; and equal legs' closed form, `5/6 · t · (b − t/2)` whichever way the force runs.
#[test]
fn the_shear_areas_are_the_flows() {
    for (h, b, t) in [(100.0, 70.0, 10.0), (80.0, 80.0, 8.0), (60.0, 150.0, 9.0)] {
        let s = angle(h, b, t, 0.0);
        let p = axes(&s);
        let along = |n: [f64; 2]| {
            let (energy, left) = flow_energy(h - t / 2.0, b - t / 2.0, t, n);
            assert!(
                (left[0] + left[1]).abs() < 1e-6 / t,
                "the flows meet at the crossing: {left:?}"
            );
            1.0 / energy
        };
        for (what, got, n) in [
            ("y", s.a_s_y, [1.0, 0.0]),
            ("z", s.a_s_z, [0.0, 1.0]),
            ("u", p.a_s_u, [p.turn.cos, p.turn.sin]),
            ("v", p.a_s_v, [-p.turn.sin, p.turn.cos]),
        ] {
            let want = along(n);
            println!("{h} x {b} x {t}: A_s_{what} {got:.6} against {want:.6}");
            assert!(relative(got, want) < 1e-6, "{what}: {got} against {want}");
        }
        // 1/A_s is a quadratic form's value along the force: the sum over two axes is the same
        let (legs, principal) = (1.0 / s.a_s_y + 1.0 / s.a_s_z, 1.0 / p.a_s_u + 1.0 / p.a_s_v);
        assert!(relative(legs, principal) < 1e-14);
        if h == b {
            let closed = 5.0 / 6.0 * t * (b - t / 2.0);
            for got in [s.a_s_y, s.a_s_z, p.a_s_u, p.a_s_v] {
                assert!(relative(got, closed) < 1e-15, "{got} against {closed}");
            }
        }
    }
}

/// `∫ f dA` over the sharp angle about its centroid by Gauss' three points per side of each leg,
/// exact to the fifth degree.
fn over_the_legs(s: &Section, f: impl Fn([f64; 2]) -> f64) -> f64 {
    let Shape::L { h, b, t, r } = s.shape else {
        panic!("an angle");
    };
    assert_eq!(r, 0.0, "precondition: a sharp root");
    let [y0, z0] = shear_centre(s).map(|v| v - t / 2.0);
    let node = (0.6f64).sqrt();
    let rule = [(-node, 5.0 / 9.0), (0.0, 8.0 / 9.0), (node, 5.0 / 9.0)];
    let mut sum = 0.0;
    for [a0, a1, c0, c1] in [[0.0, b, 0.0, t], [0.0, t, t, h]] {
        let (ha, hc) = ((a1 - a0) / 2.0, (c1 - c0) / 2.0);
        for (p, wp) in rule {
            for (q, wq) in rule {
                let at = [y0 + a0 + ha * (1.0 + p), z0 + c0 + hc * (1.0 + q)];
                sum += wp * wq * ha * hc * f(at);
            }
        }
    }
    sum
}

/// Wagner's coefficients turned onto the principal axes against their form there,
/// `∫ u (u² + v²) dA / I_v − 2 u0` and `∫ v (u² + v²) dA / I_u − 2 v0`; and the fibre moment about the
/// shear centre, the same on any axes.
#[test]
fn the_wagner_coefficients_turn_with_the_axes() {
    for (h, b, t) in [(100.0, 70.0, 10.0), (60.0, 150.0, 9.0), (80.0, 80.0, 8.0)] {
        let s = angle(h, b, t, 0.0);
        let p = axes(&s);
        let pole = shear_centre(&s);
        let [beta_u, beta_v] = p.turn.to_principal(wagner(&s.shape, pole).unwrap());
        let [u0, v0] = p.turn.to_principal(pole);
        let third = |k: usize| {
            over_the_legs(&s, |at| {
                let q = p.turn.to_principal(at);
                q[k] * (q[0] * q[0] + q[1] * q[1])
            })
        };
        let (along_u, along_v) = (third(0), third(1));
        assert!(relative(beta_u, along_u / p.i_v - 2.0 * u0) < 1e-12);
        let want = along_v / p.i_u - 2.0 * v0;
        assert!(
            (beta_v - want).abs() < 1e-11 * beta_u.abs(),
            "{h}x{b}: {beta_v} against {want}"
        );
        // the same form about the legs' axes leaves the product of inertia out, and is another value
        let plain = over_the_legs(&s, |[y, z]| y * (y * y + z * z)) / s.i_z - 2.0 * pole[0];
        let [beta_y, _] = wagner(&s.shape, pole).unwrap();
        assert!(relative(plain, beta_y) > 0.01);

        let r2 = |[y, z]: [f64; 2]| {
            let (dy, dz) = (y - pole[0], z - pole[1]);
            dy * dy + dz * dz
        };
        let polar = over_the_legs(&s, r2);
        let want = over_the_legs(&s, |at| r2(at) * r2(at)) - polar * polar / s.a;
        let got = fibre_moment(&s.shape, pole).unwrap();
        assert!(relative(got, want) < 1e-11, "{got} against {want}");
    }
}

/// The middle lines of both legs pass through the shear centre, so the centreline does not warp.
#[test]
fn an_angle_does_not_warp_on_its_centreline() {
    let s = angle(100.0, 70.0, 10.0, 10.0);
    assert_eq!(s.i_w, Some(0.0));
    let [y0, z0] = shear_centre(&s);
    let drawn = outline(&s.shape).unwrap();
    let least = |k: usize| drawn.outer.iter().map(|p| p[k]).fold(f64::MAX, f64::min);
    assert!((y0 - least(0) - 5.0).abs() < 1e-13);
    assert!((z0 - least(1) - 5.0).abs() < 1e-13);
}
