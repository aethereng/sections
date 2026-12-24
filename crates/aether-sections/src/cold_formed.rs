//! composite_section, the thin-line segments and the cold-formed C builder (EN 1993-1-3 5.1).
//! The reference is etere's `etere/core/properties_parts/thin_line.py` and `cold_formed_c.py`.
//! The f64 helpers are the reference's float path, which an effective-width section runs on; the
//! gross builder evaluates the same forms exactly, as the reference evaluates them in decimal.

use crate::exact::Exact;
use crate::shape::{GeometryType, Section, Shape};

// ── composite thin-line-segment assembly, in f64 (the effective-width sections' path) ──

/// Neumaier's compensated sum, the loop of the reference's `neumaier_sum`. A plain left-to-right
/// sum (`Iterator::sum`) is one ulp off the reference's `z_bar` of a cold-formed C's effective
/// section.
///
/// As in the reference, the compensation is added only when non-zero and finite: an infinite sum
/// stays +inf. A sum that is not finite is returned as it is, for the caller to refuse.
pub fn neumaier_sum(xs: impl Iterator<Item = f64>) -> f64 {
    let (mut sum, mut c) = (0.0f64, 0.0f64);
    for x in xs {
        let t = sum + x;
        c += if sum.abs() >= x.abs() {
            (sum - t) + x
        } else {
            (x - t) + sum
        };
        sum = t;
    }
    if c != 0.0 && c.is_finite() {
        sum + c
    } else {
        sum
    }
}

/// `(A_total, z_bar, I_about_centroid)` for `(area, z_center, own_I)` segments: the area-weighted
/// centroid, then each segment's own inertia plus its parallel-axis term about that centroid.
/// A total area of 0 returns `(0, 0, 0)` before the division by it. Every sum is
/// [`neumaier_sum`].
pub fn composite_section(segments: &[(f64, f64, f64)]) -> (f64, f64, f64) {
    let a_total: f64 = neumaier_sum(segments.iter().map(|s| s.0));
    if a_total == 0.0 {
        return (0.0, 0.0, 0.0);
    }
    let q: f64 = neumaier_sum(segments.iter().map(|s| s.0 * s.1));
    let z_bar = q / a_total;
    let i: f64 = neumaier_sum(
        segments
            .iter()
            .map(|s| s.2 + s.0 * ((s.1 - z_bar) * (s.1 - z_bar))),
    );
    (a_total, z_bar, i)
}

/// A thin line segment running in z (the web, or a lip): own inertia about a horizontal axis
/// through its own centroid is t*length^3/12.
pub fn vertical_segment(length: f64, t: f64, z_center: f64) -> (f64, f64, f64) {
    (length * t, z_center, t * (length * length * length) / 12.0)
}

/// A thin line segment running in x (a flange): own inertia is length*t^3/12, small but kept, as
/// `vertical_segment` keeps its own.
pub fn horizontal_segment(length: f64, t: f64, z_center: f64) -> (f64, f64, f64) {
    (length * t, z_center, length * (t * t * t) / 12.0)
}

/// The EN1993-1-3 §5.1 / Fig.5.3 notional flat widths for a symmetric lipped channel at r=0.
pub fn cold_formed_c_notional_widths(h: f64, b: f64, t: f64, g: f64) -> (f64, f64, f64) {
    (h - t, b - t, g - t / 2.0)
}

/// The 5 centreline segments (web, top/bottom flange, top/bottom lip) of a symmetric lipped
/// channel. z = 0 at the web's mid-height; each flange's centreline is at z = ±h_p/2, and each lip
/// runs from its flange's tip toward mid-height.
pub fn build_cold_formed_c_gross_segments(h: f64, b: f64, t: f64, g: f64) -> Vec<(f64, f64, f64)> {
    let (h_p, b_p, c_p) = cold_formed_c_notional_widths(h, b, t, g);
    vec![
        vertical_segment(h_p, t, 0.0),
        horizontal_segment(b_p, t, h_p / 2.0),
        horizontal_segment(b_p, t, -h_p / 2.0),
        vertical_segment(c_p, t, h_p / 2.0 - c_p / 2.0),
        vertical_segment(c_p, t, -h_p / 2.0 + c_p / 2.0),
    ]
}

/// The same 5 centreline segments for the x (flange-width) direction that I_z_gross, x_c and y_o
/// need: x = 0 at the web's centreline, positive toward the flange tips and lips. The helpers swap
/// roles from the z (I_y) assembly: the web and lips sit at one x each (`horizontal_segment`, own
/// inertia `length*t^3/12` with `length` their z-run), and each flange spans x from 0 to b_p
/// (`vertical_segment`, own inertia `t*b_p^3/12`).
pub fn build_cold_formed_c_x_segments(
    h_p: f64,
    b_p: f64,
    c_p: f64,
    t: f64,
) -> Vec<(f64, f64, f64)> {
    vec![
        horizontal_segment(h_p, t, 0.0),
        vertical_segment(b_p, t, b_p / 2.0),
        vertical_segment(b_p, t, b_p / 2.0),
        horizontal_segment(c_p, t, b_p),
        horizontal_segment(c_p, t, b_p),
    ]
}

/// `(e_sc, I_T, I_w)` for the symmetric lipped channel: the shear-centre offset behind the web
/// midline, the St-Venant torsion constant, and the warping constant, by the reference's closed
/// forms, in its names a=h_p, b=b_p, c=c_p.
pub fn cold_formed_c_warping_properties(h_p: f64, b_p: f64, c_p: f64, t: f64) -> (f64, f64, f64) {
    let (a, b, c) = (h_p, b_p, c_p);
    let d = (a * a * a) + 6.0 * (a * a) * b + 6.0 * (a * a) * c - 12.0 * a * (c * c)
        + 8.0 * (c * c * c);
    let e_sc = b * (3.0 * (a * a) * b + 6.0 * (a * a) * c - 8.0 * (c * c * c)) / d;
    let i_t = ((t * t * t) / 3.0) * (a + 2.0 * b + 2.0 * c);
    let i_w = ((a * a)
        * (b * b)
        * t
        * (2.0 * (a * a * a) * b
            + 6.0 * (a * a * a) * c
            + 3.0 * (a * a) * (b * b)
            + 12.0 * (a * a) * b * c
            + 12.0 * (a * a) * (c * c)
            + 48.0 * a * b * (c * c)
            + 8.0 * a * (c * c * c)
            + 112.0 * b * (c * c * c)
            + 48.0 * (c * c * c * c)))
        / (12.0 * d);
    (e_sc, i_t, i_w)
}

/// A segment `(area, centre, own second moment)` held exactly.
type ExactSegment = (Exact, Exact, Exact);

/// [`vertical_segment`] held exactly: `(length·t, z, t·length³/12)`.
fn vertical_exact(length: &Exact, t: &Exact, z: Exact) -> ExactSegment {
    (length * t, z, t * length * length * length / Exact::int(12))
}

/// [`horizontal_segment`] held exactly: `(length·t, z, length·t³/12)`.
fn horizontal_exact(length: &Exact, t: &Exact, z: Exact) -> ExactSegment {
    (length * t, z, length * t * t * t / Exact::int(12))
}

/// [`composite_section`] held exactly: `(A, centroid, I about it)`, every sum exact. The own
/// second moments and the parallel-axis terms are summed apart and then added: the terms of each
/// sum share one denominator, so neither sum widens it.
fn composite_exact(segments: &[ExactSegment]) -> (Exact, Exact, Exact) {
    let zero = || Exact::int(0);
    let a = segments.iter().fold(zero(), |s, x| s + &x.0);
    let q = segments.iter().fold(zero(), |s, x| s + &x.0 * &x.1);
    let bar = &q / &a;
    let own = segments.iter().fold(zero(), |s, x| s + &x.2);
    let shift = segments.iter().fold(zero(), |s, x| {
        let d = &x.1 - &bar;
        s + &x.0 * &d * &d
    });
    (a, bar, own + shift)
}

/// [`cold_formed_c_warping_properties`] held exactly: `(e_sc, I_T, I_w)`, the same forms.
fn warping_exact(a: &Exact, b: &Exact, c: &Exact, t: &Exact) -> (Exact, Exact, Exact) {
    let n = Exact::int;
    let (a2, b2, c2) = (a * a, b * b, c * c);
    let (a3, c3) = (&a2 * a, &c2 * c);
    let d = &a3 + n(6) * &a2 * b + n(6) * &a2 * c - n(12) * a * &c2 + n(8) * &c3;
    let e_sc = b * (n(3) * &a2 * b + n(6) * &a2 * c - n(8) * &c3) / &d;
    let i_t = t * t * t / n(3) * (a + n(2) * b + n(2) * c);
    let sum = n(2) * &a3 * b
        + n(6) * &a3 * c
        + n(3) * &a2 * &b2
        + n(12) * &a2 * b * c
        + n(12) * &a2 * &c2
        + n(48) * a * b * &c2
        + n(8) * a * &c3
        + n(112) * b * &c3
        + n(48) * &c2 * &c2;
    let i_w = &a2 * &b2 * t * sum / (n(12) * &d);
    (e_sc, i_t, i_w)
}

/// `build_cold_formed_c_section`: the gross (unreduced) properties only, from dims in mm, on the
/// sharp-corner centreline model of [`cold_formed_c_notional_widths`], and the Timoshenko shear
/// areas. The segments, the composite sums and the closed forms are this module's, evaluated
/// exactly and rounded once per property, as the reference evaluates them in 60-digit decimal.
/// `w_el_z`, `w_pl_y` and `w_pl_z` hold 0.0: not computed for this kind. [`crate::build`] refuses
/// `h` at or below `t` before this runs.
pub fn build_cold_formed_c(id: &str, h: f64, b: f64, t: f64, g: f64) -> Section {
    let n = Exact::int;
    let (hd, bd, td, gd) = (Exact::of(h), Exact::of(b), Exact::of(t), Exact::of(g));
    let (h_p, b_p, c_p) = (&hd - &td, &bd - &td, &gd - &td / n(2));
    let half = &h_p / n(2);
    let lip = &half - &c_p / n(2);
    let z_segments = [
        vertical_exact(&h_p, &td, n(0)),
        horizontal_exact(&b_p, &td, half.clone()),
        horizontal_exact(&b_p, &td, n(0) - &half),
        vertical_exact(&c_p, &td, lip.clone()),
        vertical_exact(&c_p, &td, n(0) - &lip),
    ];
    let (a_gross, _z_bar, i_y) = composite_exact(&z_segments);
    let w_el_y = &i_y / &half;
    let x_segments = [
        horizontal_exact(&h_p, &td, n(0)),
        vertical_exact(&b_p, &td, &b_p / n(2)),
        vertical_exact(&b_p, &td, &b_p / n(2)),
        horizontal_exact(&c_p, &td, b_p.clone()),
        horizontal_exact(&c_p, &td, b_p.clone()),
    ];
    let (_a_check, x_c, i_z) = composite_exact(&x_segments);
    let (e_sc, i_t, i_w) = warping_exact(&h_p, &b_p, &c_p, &td);
    let (a_s_y, a_s_z) = crate::timoshenko::cold_formed_c_centreline(&h_p, &b_p, &c_p, &td);
    Section {
        id: id.to_string(),
        geometry_type: GeometryType::ColdFormedC,
        shape: Shape::C { h, b, t, g },
        a: a_gross.to_f64(),
        i_y: i_y.to_f64(),
        i_z: i_z.to_f64(),
        w_el_y: w_el_y.to_f64(),
        w_el_z: 0.0,
        w_pl_y: 0.0,
        w_pl_z: 0.0,
        i_t: Some(i_t.to_f64()),
        i_w: Some(i_w.to_f64()),
        a_vz: None,
        a_vy: None,
        a_w: None,
        y_o: Some((x_c + e_sc).to_f64()),
        z_o: None,
        axes: None,
        a_s_y,
        a_s_z,
    }
}
