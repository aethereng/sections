//! Wagner's coefficients ([`wagner`]) and a rectangular hollow section's warping constant
//! ([`rhs_warping`]) against closed forms: an I and a round section, symmetric about both axes, have
//! none; Timoshenko and Gere's channel, about its shear centre, against a sum by rectangles in
//! doubles; the cold-formed lipped channel, symmetric about y, has none along z; and Bredt's box.

use aether_sections::{Shape, outline, rhs_warping, wagner};

fn relative(got: f64, want: f64) -> f64 {
    ((got - want) / want).abs()
}

/// `∫ y^3` and `∫ y z^2` over a rectangle `[y0, y1] x [z0, z1]`.
fn rectangle_moments(y0: f64, y1: f64, z0: f64, z1: f64) -> (f64, f64) {
    let p = |x: f64, k: i32| (0..k).fold(1.0, |a, _| a * x);
    (
        (p(y1, 4) - p(y0, 4)) / 4.0 * (z1 - z0),
        (p(y1, 2) - p(y0, 2)) / 2.0 * (p(z1, 3) - p(z0, 3)) / 3.0,
    )
}

/// The least y of `shape`'s outline: a channel's web back, from the centroid.
fn back(shape: &Shape) -> f64 {
    outline(shape)
        .unwrap()
        .outer
        .iter()
        .map(|p| p[0])
        .fold(f64::INFINITY, f64::min)
}

/// An I (IPE 200: h 200, b 100, t_w 5.6, t_f 8.5 mm, r 12 mm) is symmetric about both axes: its
/// shear centre is the centroid, and there is no Wagner coefficient.
#[test]
fn an_i_has_no_wagner_coefficient() {
    let shape = Shape::I {
        h: 0.2,
        b: 0.1,
        t_w: 0.0056,
        t_f: 0.0085,
        r: 0.012,
    };
    assert_eq!(wagner(&shape, [0.0, 0.0]).unwrap(), [0.0; 2]);
}

/// A plain channel, Timoshenko and Gere's thin-walled form on the mid-lines, `b'` the flange from the
/// web's mid-line, `h'` the depth: the shear centre is `3 b'^2 t_f / (6 b' t_f + h' t_w)` behind the
/// web's mid-line. Its Wagner coefficient along y, about that shear centre, against a sum by
/// rectangles; symmetric about y, so none along z.
#[test]
fn a_channels_wagner_coefficient_about_timoshenko_and_geres_shear_centre() {
    for (h, b, t_w, t_f) in [
        (0.2_f64, 0.075_f64, 0.0085_f64, 0.0115_f64),
        (0.2, 0.075, 0.002, 0.002),
    ] {
        let shape = Shape::U { h, b, t_w, t_f };
        let (bm, hm) = (b - t_w / 2.0, h - t_f);
        let behind = 3.0 * bm * bm * t_f / (6.0 * bm * t_f + hm * t_w);
        // the web's back, from the centroid
        let back = back(&shape);
        let y0 = back + t_w / 2.0 - behind;
        let [beta_y, beta_z] = wagner(&shape, [y0, 0.0]).unwrap();
        // exactly zero
        assert_eq!(beta_z, 0.0);
        // by rectangles about the centroid: the web and two flanges
        let props = outline(&shape).unwrap().properties();
        let (web, flange) = (
            rectangle_moments(back, back + t_w, -h / 2.0, h / 2.0),
            rectangle_moments(back + t_w, back + b, h / 2.0 - t_f, h / 2.0),
        );
        let integral = web.0 + web.1 + 2.0 * (flange.0 + flange.1);
        let want = integral / props.iz - 2.0 * y0;
        assert!(
            relative(beta_y, want) < 1e-12,
            "beta_y {beta_y} against {want}"
        );
    }
}

/// A lipped channel of wall `t`, on its mid-line, `a` the web, `b` a flange and `c` a lip: about the
/// cold-formed design form's shear centre, `b t (3 a^2 b + c (6 a^2 - 8 c^2)) / (12 I_x)` behind the
/// web's mid-line, it is symmetric about y and has no Wagner coefficient along z.
#[test]
fn a_lipped_channels_wagner_coefficient_along_z_is_zero() {
    for (h, b, t, g) in [
        (0.2_f64, 0.075_f64, 0.002_f64, 0.02_f64),
        (0.15, 0.06, 0.0015, 0.015),
    ] {
        let shape = Shape::C { h, b, t, g };
        let (a, bb, c) = (h - t, b - t, g - t / 2.0);
        let ix = t
            * (a * a * a / 12.0
                + 2.0 * bb * (a / 2.0) * (a / 2.0)
                + 2.0 * (c * c * c / 12.0 + c * (a / 2.0 - c / 2.0) * (a / 2.0 - c / 2.0)));
        let behind = bb * t * (3.0 * a * a * bb + c * (6.0 * a * a - 8.0 * c * c)) / (12.0 * ix);
        let y0 = back(&shape) + t / 2.0 - behind;
        let [_, beta_z] = wagner(&shape, [y0, 0.0]).unwrap();
        assert_eq!(beta_z, 0.0);
    }
}

/// Bredt's box on its mid-line of width `bm` and depth `hm`, in doubles.
fn mid_line_bredt(bm: f64, hm: f64, t: f64) -> f64 {
    t * bm * bm * hm * hm * (bm - hm) * (bm - hm) / (24.0 * (bm + hm))
}

/// The squared warping coordinate of a box of mid-line `bm` by `hm` and wall `t`, its mean taken
/// out, summed over short pieces of the mid-line: the swept area less the share of Bredt's flow
/// `q = 2 A_0 G theta' / ∮ ds/t`.
fn swept(bm: f64, hm: f64, t: f64) -> f64 {
    let pieces = 4000;
    let (perimeter, area) = (2.0 * (bm + hm), bm * hm);
    let psi = 2.0 * area / perimeter;
    // counter-clockwise from the middle of the right wall, where the warping is 0
    let route = [
        [bm / 2.0, hm / 2.0],
        [-bm / 2.0, hm / 2.0],
        [-bm / 2.0, -hm / 2.0],
        [bm / 2.0, -hm / 2.0],
        [bm / 2.0, 0.0],
    ];
    let mut omega = 0.0;
    let (mut sum, mut sum_sq, mut length) = (0.0, 0.0, 0.0);
    let mut at = [bm / 2.0, 0.0];
    for to in route {
        let ds = [
            (to[0] - at[0]) / f64::from(pieces),
            (to[1] - at[1]) / f64::from(pieces),
        ];
        let step = (ds[0] * ds[0] + ds[1] * ds[1]).sqrt();
        for k in 0..pieces {
            let p = [
                at[0] + (f64::from(k) + 0.5) * ds[0],
                at[1] + (f64::from(k) + 0.5) * ds[1],
            ];
            let r = p[0] * ds[1] - p[1] * ds[0];
            let mid = omega + (r - psi * step) / 2.0;
            sum += mid * t * step;
            sum_sq += mid * mid * t * step;
            length += step;
            omega += r - psi * step;
        }
        at = to;
    }
    assert!(
        omega.abs() < 1e-12,
        "the coordinate closes round the cell: {omega}"
    );
    let mean = sum / (t * length);
    sum_sq - mean * mean * t * length
}

/// A box's warping constant, from its outer width and depth, against the swept sum on its mid-line,
/// each side less one wall. A square box does not warp.
#[test]
fn a_boxs_warping_is_bredts() {
    for (bm, hm, t) in [
        (0.2_f64, 0.1_f64, 0.006_f64),
        (0.3, 0.15, 0.01),
        (0.15, 0.15, 0.005),
    ] {
        let numeric = swept(bm, hm, t);
        let closed = rhs_warping(bm + t, hm + t, t);
        assert!(
            (closed - numeric).abs() <= 1e-6 * closed.max(1e-12),
            "box {closed} against {numeric}"
        );
    }
    assert_eq!(rhs_warping(0.2, 0.2, 0.01), 0.0);
    // on the mid-lines: each side less one wall
    let oblong = rhs_warping(0.2, 0.1, 0.006);
    let want = mid_line_bredt(0.2 - 0.006, 0.1 - 0.006, 0.006);
    assert!(relative(oblong, want) < 1e-15, "{oblong} against {want}");
}

/// A circle and a circular hollow section, symmetric about both axes, have no Wagner coefficient
/// about their centre.
#[test]
fn a_round_section_has_no_wagner_coefficient() {
    for shape in [Shape::Circle { d: 0.1 }, Shape::Chs { d: 0.2, t: 0.01 }] {
        assert_eq!(wagner(&shape, [0.0, 0.0]).unwrap(), [0.0; 2], "{shape:?}");
    }
}
