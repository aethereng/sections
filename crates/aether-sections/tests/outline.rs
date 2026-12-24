//! Each kind's outline against its closed forms, at the chord counts a host draws.
//!
//! A quarter arc of radius `r` in `n` chords loses the area `r^2 / 2 * (pi/2 - n sin(pi/2n))`, so the
//! area is held to rounding with that added. The lost area is within the extreme fibre, which bounds
//! the second moments. A round loop is a regular polygon, with its own closed forms. A shape with no
//! arc is its polygon, held to rounding. Shapes with fillets run again at 64 chords per quarter, where
//! the bound is a few 1e-5 and cannot hide a wrong closed form.
//!
//! `cargo test -p aether-sections --test outline -- --nocapture` prints the table.

use aether_sections::{ARC_SEGMENTS, Outline, ROUND_SEGMENTS, Shape, outline, outline_with};
use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI};

const ROUNDING: f64 = 1e-12;

fn i_shape(h: f64, b: f64, t_w: f64, t_f: f64, r: f64) -> Shape {
    Shape::I { h, b, t_w, t_f, r }
}

fn rhs_shape(b: f64, h: f64, t: f64, r: f64) -> Shape {
    Shape::Rhs {
        b,
        h,
        t,
        r,
        built_up: false,
    }
}

/// The area a quarter arc of radius `r` loses in `n` chords.
fn sliver(r: f64, n: usize) -> f64 {
    let n = n as f64;
    r * r / 2.0 * (FRAC_PI_2 - n * libm::sin(FRAC_PI_2 / n))
}

/// The region a corner of radius `r` removes from a square one: its area, and its first and second
/// moments about either face of the corner.
fn corner_region(r: f64) -> (f64, f64, f64) {
    (
        r * r * (1.0 - FRAC_PI_4),
        r * r * r * (5.0 / 6.0 - FRAC_PI_4),
        r * r * r * r * (1.0 - 5.0 * PI / 16.0),
    )
}

/// The region's integral of `(d - s)^2`, `s` from the face, `d` from the axis, towards the axis.
fn towards_axis(d: f64, r: f64) -> f64 {
    let (a, m1, m2) = corner_region(r);
    d * d * a - 2.0 * d * m1 + m2
}

/// The integral of `(d + s)^2`: `s` runs away from the axis.
fn away_from_axis(d: f64, r: f64) -> f64 {
    let (a, m1, m2) = corner_region(r);
    d * d * a + 2.0 * d * m1 + m2
}

struct Closed {
    area: f64,
    iy: f64,
    iz: f64,
}

fn relative(got: f64, want: f64) -> f64 {
    (got - want).abs() / want.abs()
}

/// Holds `o`'s area to `closed`'s plus `area_chord`, its second moments to `closed`'s within `bound_y`
/// and `bound_z`, and its centroid and product of inertia to zero. Prints them.
fn held(name: &str, o: &Outline, closed: &Closed, area_chord: f64, bound_y: f64, bound_z: f64) {
    let p = o.properties();
    println!(
        "{name:<28} {:>3} points  A {:+.3e}  Iy {:+.3e}  Iz {:+.3e}  (bound Iy {:.3e}, Iz {:.3e})",
        o.outer.len() + o.holes.iter().map(Vec::len).sum::<usize>(),
        p.area / closed.area - 1.0,
        p.iy / closed.iy - 1.0,
        p.iz / closed.iz - 1.0,
        bound_y / closed.iy,
        bound_z / closed.iz,
    );
    assert!(
        relative(p.area, closed.area + area_chord) < ROUNDING,
        "{name}: area {} against {}",
        p.area,
        closed.area + area_chord
    );
    assert!(
        (p.iy - closed.iy).abs() <= bound_y + ROUNDING * closed.iy,
        "{name}: iy {} against {}, bound {bound_y}",
        p.iy,
        closed.iy
    );
    assert!(
        (p.iz - closed.iz).abs() <= bound_z + ROUNDING * closed.iz,
        "{name}: iz {} against {}, bound {bound_z}",
        p.iz,
        closed.iz
    );
    assert!(
        p.centroid[0].abs() < ROUNDING && p.centroid[1].abs() < ROUNDING,
        "{name}: the centroid is at {:?}",
        p.centroid
    );
    assert!(p.iyz.abs() < ROUNDING * closed.iy, "{name}: iyz {}", p.iyz);
}

/// An I's closed forms with its fillets.
fn i_closed(h: f64, b: f64, t_w: f64, t_f: f64, r: f64) -> Closed {
    let hw = h - 2.0 * t_f;
    let (a, _, _) = corner_region(r);
    Closed {
        area: 2.0 * b * t_f + hw * t_w + 4.0 * a,
        iy: (b * h * h * h - (b - t_w) * hw * hw * hw) / 12.0 + 4.0 * towards_axis(hw / 2.0, r),
        iz: (2.0 * t_f * b * b * b + hw * t_w * t_w * t_w) / 12.0
            + 4.0 * away_from_axis(t_w / 2.0, r),
    }
}

fn i_arm(name: &str, h: f64, b: f64, t_w: f64, t_f: f64, r: f64) {
    let shape = i_shape(h, b, t_w, t_f, r);
    let closed = i_closed(h, b, t_w, t_f, r);
    for arc in [ARC_SEGMENTS, 64] {
        let lost = 4.0 * sliver(r, arc);
        held(
            &format!("{name} (quarter in {arc})"),
            &outline_with(&shape, ROUND_SEGMENTS, arc).unwrap(),
            &closed,
            lost,
            lost * (h / 2.0) * (h / 2.0),
            lost * (b / 2.0) * (b / 2.0),
        );
    }
}

/// A `b` by `h` rectangle with corners of radius `r`.
fn rounded_closed(b: f64, h: f64, r: f64) -> Closed {
    let (a, _, _) = corner_region(r);
    Closed {
        area: b * h - 4.0 * a,
        iy: b * h * h * h / 12.0 - 4.0 * towards_axis(h / 2.0, r),
        iz: h * b * b * b / 12.0 - 4.0 * towards_axis(b / 2.0, r),
    }
}

fn rhs_arm(name: &str, b: f64, h: f64, t: f64, r: f64) {
    let shape = rhs_shape(b, h, t, r);
    let (o, i) = (
        rounded_closed(b, h, r),
        rounded_closed(b - 2.0 * t, h - 2.0 * t, r - t),
    );
    let closed = Closed {
        area: o.area - i.area,
        iy: o.iy - i.iy,
        iz: o.iz - i.iz,
    };
    for arc in [ARC_SEGMENTS, 64] {
        // the outer polygon lies inside its true corner, and the hole's inside its true hole
        let net = 4.0 * (sliver(r - t, arc) - sliver(r, arc));
        let lost = 4.0 * (sliver(r - t, arc) + sliver(r, arc));
        held(
            &format!("{name} (quarter in {arc})"),
            &outline_with(&shape, ROUND_SEGMENTS, arc).unwrap(),
            &closed,
            net,
            lost * (h / 2.0) * (h / 2.0),
            lost * (b / 2.0) * (b / 2.0),
        );
    }
}

/// A regular `n`-gon inscribed in a circle of radius `r`: its area and its second moment.
fn polygon_of_circle(r: f64, n: usize) -> (f64, f64) {
    let t = 2.0 * PI / n as f64;
    let area = n as f64 / 2.0 * r * r * libm::sin(t);
    (area, area * r * r / 12.0 * (2.0 + libm::cos(t)))
}

#[test]
fn a_kind_with_no_arc_is_its_polygon() {
    let (b, h) = (0.2, 0.4);
    held(
        "rect 200x400",
        &outline(&Shape::Rect { b, h }).unwrap(),
        &Closed {
            area: b * h,
            iy: b * h * h * h / 12.0,
            iz: h * b * b * b / 12.0,
        },
        0.0,
        0.0,
        0.0,
    );

    let (h, b, t_w, t_f) = (0.4, 0.18, 0.0086, 0.0135);
    held(
        "i 400x180x8.6x13.5, no r",
        &outline(&i_shape(h, b, t_w, t_f, 0.0)).unwrap(),
        &i_closed(h, b, t_w, t_f, 0.0),
        0.0,
        0.0,
        0.0,
    );

    let (b, h, t) = (0.2, 0.1, 0.008);
    let (bi, hi) = (b - 2.0 * t, h - 2.0 * t);
    held(
        "rhs 200x100x8, sharp",
        &outline(&rhs_shape(b, h, t, 0.0)).unwrap(),
        &Closed {
            area: b * h - bi * hi,
            iy: (b * h * h * h - bi * hi * hi * hi) / 12.0,
            iz: (h * b * b * b - hi * bi * bi * bi) / 12.0,
        },
        0.0,
        0.0,
        0.0,
    );
}

#[test]
fn a_channel_holds_its_centroid_on_the_line_and_its_web_off_it() {
    let (h, b, t_w, t_f) = (0.2, 0.075, 0.0085, 0.0115);
    let hw = h - 2.0 * t_f;
    let area = 2.0 * b * t_f + hw * t_w;
    let back = (2.0 * b * t_f * b / 2.0 + hw * t_w * t_w / 2.0) / area;
    let closed = Closed {
        area,
        iy: (b * h * h * h - (b - t_w) * hw * hw * hw) / 12.0,
        iz: 2.0 * t_f * b * b * b / 3.0 + hw * t_w * t_w * t_w / 3.0 - area * back * back,
    };
    let o = outline(&Shape::U { h, b, t_w, t_f }).unwrap();
    held("u 200x75x8.5x11.5", &o, &closed, 0.0, 0.0, 0.0);
    let least = o.outer.iter().map(|p| p[0]).fold(f64::INFINITY, f64::min);
    let most = o
        .outer
        .iter()
        .map(|p| p[0])
        .fold(f64::NEG_INFINITY, f64::max);
    assert!(
        relative(-least, back) < ROUNDING,
        "the web's back lies {least} from the line"
    );
    assert!(
        relative(most, b - back) < ROUNDING,
        "the flange tips lie {most} from the line"
    );
}

#[test]
fn a_lipped_channel_measures_its_lip_from_the_flange_outer_face() {
    let (h, b, t, g) = (0.1, 0.06, 0.0012, 0.012);
    // the web, full depth; the flanges beyond it; the lips below the flanges, to g from the outer face
    let parts = [
        (t, h, t / 2.0),
        (b - t, t, t + (b - t) / 2.0),
        (t, g - t, b - t / 2.0),
    ];
    let count = [1.0, 2.0, 2.0];
    let area: f64 = parts.iter().zip(count).map(|(p, n)| n * p.0 * p.1).sum();
    let back: f64 = parts
        .iter()
        .zip(count)
        .map(|(p, n)| n * p.0 * p.1 * p.2)
        .sum::<f64>()
        / area;
    let iz: f64 = parts
        .iter()
        .zip(count)
        .map(|(p, n)| n * (p.1 * p.0 * p.0 * p.0 / 12.0 + p.0 * p.1 * (p.2 - back) * (p.2 - back)))
        .sum();
    let lip_z = h / 2.0 - t - (g - t) / 2.0;
    let iy = t * h * h * h / 12.0
        + 2.0
            * ((b - t) * t * t * t / 12.0
                + (b - t) * t * (h / 2.0 - t / 2.0) * (h / 2.0 - t / 2.0))
        + 2.0 * (t * (g - t) * (g - t) * (g - t) / 12.0 + t * (g - t) * lip_z * lip_z);
    let o = outline(&Shape::C { h, b, t, g }).unwrap();
    held(
        "c 100x60x1.2x12",
        &o,
        &Closed { area, iy, iz },
        0.0,
        0.0,
        0.0,
    );

    // the area is t (h + 2b + 2g - 4t), 287.04 mm2; a lip of length g below the flange would give
    // 289.92, 2 t t more
    let builder = t * (h + 2.0 * b + 2.0 * g - 4.0 * t);
    assert!(relative(o.properties().area, builder) < ROUNDING);
    assert!(relative(builder, 287.04e-6) < ROUNDING);
    let below_the_flange = builder + 2.0 * t * t;
    assert!(relative(below_the_flange, 289.92e-6) < ROUNDING);
    assert!(relative(o.properties().area, below_the_flange) > 1e-3);
}

/// An angle's points lie about its true centroid, the fillet's on the true arc, so at the drawn chords
/// the polygon's own centroid is off the origin by what the chords cut off, and at fine ones on it.
/// The polygon stands outside the arc, which is concave, so its area is larger by the slivers.
#[test]
fn an_angle_stands_about_its_true_centroid() {
    let (h, b, t, r) = (0.1, 0.07, 0.01, 0.01);
    let shape = Shape::L { h, b, t, r };
    // the legs and the fillet, from the outside of the corner
    let (fillet, first, _) = corner_region(r);
    let area = t * (h + b - t) + fillet;
    let y = (b * t * b / 2.0 + t * (h - t) * t / 2.0 + fillet * t + first) / area;
    let z = (t * h * h / 2.0 + (b - t) * t * t / 2.0 + fillet * t + first) / area;
    for arc in [ARC_SEGMENTS, 64] {
        let o = outline_with(&shape, ROUND_SEGMENTS, arc).unwrap();
        assert_eq!((o.outer.len(), o.holes.len()), (6 + arc, 0));
        let p = o.properties();
        let lost = sliver(r, arc);
        assert!(relative(p.area, area + lost) < ROUNDING, "{}", p.area);
        let bound = lost * h / area + ROUNDING;
        assert!(p.centroid.iter().all(|c| c.abs() < bound), "{p:?}");
        // the outside of the corner, the two tips, and the arc about its centre
        let corner = o.outer[0];
        assert!((corner[0] + y).abs() < ROUNDING && (corner[1] + z).abs() < ROUNDING);
        let far = |k: usize| o.outer.iter().map(|q| q[k]).fold(f64::MIN, f64::max);
        assert!((far(0) - (b - y)).abs() < ROUNDING && (far(1) - (h - z)).abs() < ROUNDING);
        for q in &o.outer[3..=3 + arc] {
            let (dy, dz) = (q[0] - (t + r - y), q[1] - (t + r - z));
            assert!(((dy * dy + dz * dz).sqrt() - r).abs() < ROUNDING, "{q:?}");
        }
    }
    // with a sharp root the polygon is the shape
    let sharp = outline(&Shape::L { h, b, t, r: 0.0 }).unwrap();
    assert_eq!(sharp.outer.len(), 6);
    let p = sharp.properties();
    assert!(relative(p.area, t * (h + b - t)) < ROUNDING);
    assert!(p.centroid.iter().all(|c| c.abs() < ROUNDING), "{p:?}");
}

#[test]
fn an_arc_is_held_to_its_chords_and_closes_at_fine_chords() {
    i_arm(
        "i W8X48 from inches",
        0.2159,
        0.205994,
        0.01016,
        0.017399,
        0.010033,
    );
    i_arm("i IPE 300", 0.3, 0.15, 0.0071, 0.0107, 0.015);
    rhs_arm("rhs 200x100x8 r16", 0.2, 0.1, 0.008, 0.016);
    rhs_arm("rhs 100x100x5 r5, sharp inside", 0.1, 0.1, 0.005, 0.005);
}

#[test]
fn a_fine_arc_reaches_the_true_shape() {
    let (h, b, t_w, t_f, r) = (0.3, 0.15, 0.0071, 0.0107, 0.015);
    let closed = i_closed(h, b, t_w, t_f, r);
    let p = outline_with(&i_shape(h, b, t_w, t_f, r), ROUND_SEGMENTS, 64)
        .unwrap()
        .properties();
    for (what, got, want) in [
        ("A", p.area, closed.area),
        ("Iy", p.iy, closed.iy),
        ("Iz", p.iz, closed.iz),
    ] {
        assert!(relative(got, want) < 2e-5, "{what} {}", relative(got, want));
    }
    // the same I with no fillet is further off than the chords account for
    let none = i_closed(h, b, t_w, t_f, 0.0);
    assert!(relative(none.area, closed.area) > 0.03);
}

#[test]
fn a_round_loop_is_its_regular_polygon() {
    let (d, t) = (0.2, 0.01);
    for chords in [ROUND_SEGMENTS, 512] {
        let (poly_a, poly_i) = polygon_of_circle(d / 2.0, chords);
        let p = outline_with(&Shape::Circle { d }, chords, ARC_SEGMENTS)
            .unwrap()
            .properties();
        let (true_a, true_i) = (PI * d * d / 4.0, PI * d * d * d * d / 64.0);
        println!(
            "circle d 200, {chords} chords: A {:+.3e}  I {:+.3e} against the true circle",
            p.area / true_a - 1.0,
            p.iy / true_i - 1.0
        );
        assert!(relative(p.area, poly_a) < ROUNDING);
        assert!(relative(p.iy, poly_i) < ROUNDING);
        assert!(relative(p.iz, poly_i) < ROUNDING);

        let di = d - 2.0 * t;
        let (hole_a, hole_i) = polygon_of_circle(di / 2.0, chords);
        let q = outline_with(&Shape::Chs { d, t }, chords, ARC_SEGMENTS)
            .unwrap()
            .properties();
        let (tube_a, tube_i) = (
            PI * (d * d - di * di) / 4.0,
            PI * (d * d * d * d - di * di * di * di) / 64.0,
        );
        println!(
            "chs 200x10, {chords} chords each loop: A {:+.3e}  I {:+.3e} against the true tube",
            q.area / tube_a - 1.0,
            q.iy / tube_i - 1.0
        );
        assert!(relative(q.area, poly_a - hole_a) < ROUNDING);
        assert!(relative(q.iy, poly_i - hole_i) < ROUNDING);
    }
}
