//! A shape's `I_n = ∫ r⁴ dA − I_p² / A` about its shear centre ([`fibre_moment`]): against an I summed
//! rectangle by rectangle in doubles. Also against the stand-in `I_p² / A` about the centroid, which a
//! nonlinear solve uses where a section gives no shape and no `i_n`: `I_n` is below it on every kind
//! here but the angle, whose `I_n` is about twice it.

use aether_sections::{Outline, Shape, fibre_moment, outline};

/// `x` to the power `k`, by products.
fn pow(x: f64, k: i32) -> f64 {
    (0..k).fold(1.0, |a, _| a * x)
}

/// `(∫ r⁴, ∫ r², A)` over a rectangle `[y0, y1] x [z0, z1]` about the origin.
fn rectangle(y0: f64, y1: f64, z0: f64, z1: f64) -> (f64, f64, f64) {
    let m = |a: f64, b: f64, k: i32| (pow(b, k + 1) - pow(a, k + 1)) / f64::from(k + 1);
    let (y, z) = (|k| m(y0, y1, k), |k| m(z0, z1, k));
    (
        y(4) * z(0) + 2.0 * y(2) * z(2) + y(0) * z(4),
        y(2) * z(0) + y(0) * z(2),
        y(0) * z(0),
    )
}

#[test]
fn an_i_reads_its_fibre_moment_rectangle_by_rectangle() {
    let (h, b, t_w, t_f) = (0.2, 0.1, 0.0056, 0.0085);
    let parts = [
        rectangle(-b / 2.0, b / 2.0, h / 2.0 - t_f, h / 2.0),
        rectangle(-b / 2.0, b / 2.0, -h / 2.0, -h / 2.0 + t_f),
        rectangle(-t_w / 2.0, t_w / 2.0, -h / 2.0 + t_f, h / 2.0 - t_f),
    ];
    let (r4, ip, a) = parts
        .iter()
        .fold((0.0, 0.0, 0.0), |s, p| (s.0 + p.0, s.1 + p.1, s.2 + p.2));
    let want = r4 - ip * ip / a;
    // symmetric about both axes: the shear centre is the centroid
    let got = fibre_moment(
        &Shape::I {
            h,
            b,
            t_w,
            t_f,
            r: 0.0,
        },
        [0.0, 0.0],
    )
    .unwrap();
    assert!(((got - want) / want).abs() < 1e-12, "{got} {want}");
    // by hand: E I_n / (2 G J) is about 1.0e6 mm^2 with E / G = 2.6
    let j = (2.0 * b * pow(t_f, 3) + (h - 2.0 * t_f) * pow(t_w, 3)) / 3.0;
    assert!((2.6 * got / (2.0 * j) * 1e6 / 1.0e6 - 1.0).abs() < 0.05);
}

/// The stand-in `I_p² / A` about the centroid, from the outline.
fn stand_in(drawn: &Outline) -> f64 {
    let p = drawn.properties();
    pow(p.iy + p.iz, 2) / p.area
}

/// The distance a lipped channel's shear centre lies behind its web's mid-line, the cold-formed
/// design form on the mid-line: `a` the web, `b` a flange and `c` a lip.
fn lipped_channel_behind(h: f64, b: f64, t: f64, g: f64) -> f64 {
    let (a, bb, c) = (h - t, b - t, g - t / 2.0);
    let ix = t
        * (a * a * a / 12.0
            + 2.0 * bb * (a / 2.0) * (a / 2.0)
            + 2.0 * (c * c * c / 12.0 + c * (a / 2.0 - c / 2.0) * (a / 2.0 - c / 2.0)));
    bb * t * (3.0 * a * a * bb + c * (6.0 * a * a - 8.0 * c * c)) / (12.0 * ix)
}

/// The shear centre from the centroid: the centroid for a kind symmetric about both axes, and for a
/// channel and a lipped channel the thin-walled closed form on the mid-line, behind the web's
/// mid-line (Timoshenko and Gere's for the channel, the cold-formed design form for the lipped
/// channel), with the web's back read from the outline; for an angle, the crossing of its legs'
/// mid-lines.
fn shear_centre(shape: &Shape) -> [f64; 2] {
    let back = outline(shape)
        .unwrap()
        .outer
        .iter()
        .map(|p| p[0])
        .fold(f64::INFINITY, f64::min);
    match *shape {
        Shape::U { h, b, t_w, t_f } => {
            let (bm, hm) = (b - t_w / 2.0, h - t_f);
            let behind = 3.0 * bm * bm * t_f / (6.0 * bm * t_f + hm * t_w);
            [back + t_w / 2.0 - behind, 0.0]
        }
        Shape::C { h, b, t, g } => [back + t / 2.0 - lipped_channel_behind(h, b, t, g), 0.0],
        Shape::L { t, .. } => {
            let points = outline(shape).unwrap().outer;
            let foot = points.iter().map(|p| p[1]).fold(f64::INFINITY, f64::min);
            [back + t / 2.0, foot + t / 2.0]
        }
        _ => [0.0, 0.0],
    }
}

#[test]
fn the_stand_in_bounds_the_fibre_moment_of_every_shape_but_an_angle() {
    let shapes = [
        Shape::I {
            h: 0.2,
            b: 0.1,
            t_w: 0.0056,
            t_f: 0.0085,
            r: 0.012,
        },
        Shape::I {
            h: 0.6,
            b: 0.3,
            t_w: 0.012,
            t_f: 0.024,
            r: 0.0,
        },
        Shape::U {
            h: 0.2,
            b: 0.075,
            t_w: 0.0085,
            t_f: 0.0115,
        },
        Shape::C {
            h: 0.2,
            b: 0.075,
            t: 0.003,
            g: 0.02,
        },
        Shape::Rhs {
            b: 0.2,
            h: 0.1,
            t: 0.008,
            r: 0.016,
            built_up: false,
        },
        Shape::Rhs {
            b: 0.1,
            h: 0.1,
            t: 0.005,
            r: 0.0,
            built_up: false,
        },
        Shape::Chs { d: 0.2, t: 0.008 },
        Shape::Circle { d: 0.05 },
        Shape::Rect { b: 0.3, h: 0.01 },
    ];
    for shape in shapes {
        let pole = shear_centre(&shape);
        let got = fibre_moment(&shape, pole).unwrap();
        let bound = stand_in(&outline(&shape).unwrap());
        assert!(
            got > 0.0 && got < bound,
            "{shape:?} about {pole:?}: I_n {got} against the stand-in {bound}"
        );
    }
}

/// An angle's shear centre lies so far from its centroid that its fibre moment is about twice the
/// stand-in: of equal thin legs `l` long on their mid-lines, `8/45 t l⁵` against `25/288 t l⁵`.
#[test]
fn an_angles_fibre_moment_is_above_the_stand_in() {
    let (leg, t) = (0.1, 0.001);
    let thin = |r| Shape::L {
        h: leg,
        b: leg,
        t,
        r,
    };
    let shape = thin(0.0);
    let l = leg - t / 2.0;
    let got = fibre_moment(&shape, shear_centre(&shape)).unwrap();
    let want = 8.0 / 45.0 * t * pow(l, 5);
    assert!(((got - want) / want).abs() < 0.03, "{got} against {want}");
    let bound = stand_in(&outline(&shape).unwrap());
    let want = 25.0 / 288.0 * t * pow(l, 5);
    assert!(
        ((bound - want) / want).abs() < 0.03,
        "{bound} against {want}"
    );
    for shape in [
        thin(0.002),
        Shape::L {
            h: 0.1,
            b: 0.1,
            t: 0.01,
            r: 0.012,
        },
        Shape::L {
            h: 0.2,
            b: 0.1,
            t: 0.01,
            r: 0.0,
        },
    ] {
        let got = fibre_moment(&shape, shear_centre(&shape)).unwrap();
        let bound = stand_in(&outline(&shape).unwrap());
        assert!(got > 1.5 * bound, "{shape:?}: {got} against {bound}");
    }
}
