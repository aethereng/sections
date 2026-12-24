//! The plain angle's builder. Its area, centroid and second moments are the shape's exact integrals
//! ([`Area`]), its root fillet included, about axes along its legs, `y` along `b` and `z` along `h`;
//! its principal axes lie turned from those by an angle the builder gives. The toes are square: over
//! the sizes of EN 10056-1, whose toes are rounded to `r/2`, the area here is 0.2 to 1.5 % and the
//! second moments 0.6 to 5.2 % above the rolled angle's.
//!
//! The reference has no angle, so what holds these values is `tests/angle.rs`: the tables of
//! EN 10056-1 less the toes, the outline's own integrals and closed forms.

use crate::exact::Exact;
use crate::fibre::Area;
use crate::principal::Turn;
use crate::shape::{GeometryType, PrincipalAxes, Section, Shape};
use crate::timoshenko;

/// The greatest r/t at which an angle's torsion constant is taken. Against Saint-Venant's torsion
/// solved numerically on legs of 4 to 10 times the thickness, `angle_torsion` is 1 to 5 % high from
/// r/t 0.05 to 2 and parts from it above, 27 % high at 5. The rolled angles of EN 10056-1 run from
/// 0.51 to 1.75, and over their sizes it is 0.9 to 2.7 % high.
pub const ANGLE_R_OVER_T: f64 = 2.0;

/// The refusal of an angle whose r/t is above [`ANGLE_R_OVER_T`].
pub const ANGLE_R_OUT_OF_SPAN: &str =
    "an angle's r/t is above 2, the span over which its torsion constant is taken";

/// √2, built once.
fn root_two() -> &'static Exact {
    static ROOT: std::sync::OnceLock<Exact> = std::sync::OnceLock::new();
    ROOT.get_or_init(|| Exact::int(2).sqrt())
}

/// An angle's St-Venant torsion constant. With a sharp root, the open walls' `Σ l t³ / 3`, the legs
/// `b` and `h − t` long. With a fillet, the SCI Blue Book's form for a rolled angle
/// (steelforlifebluebook.co.uk, Eurocode 3 UK NA notes, section 3.2.6), as `build_i_section` takes a
/// rolled I's: `I_T = Σ l t³ / 3 + α3·D3⁴ − 0.21·t⁴`, with `α3 = 0.0768 + 0.0479·r/t` and
/// `D3 = 2·(3r + 2t − √2·(2r + t))` the diameter of the circle inscribed at the root. The last term is
/// the two toes', and at r = 0 the junction term does not vanish.
fn angle_torsion(h: &Exact, b: &Exact, t: &Exact, r: &Exact) -> Exact {
    let n = Exact::int;
    let t3 = t * t * t;
    let walls = (h + b - t) * &t3 / n(3);
    if r.is_zero() {
        return walls;
    }
    let d3 = n(2) * (n(3) * r + n(2) * t - root_two() * (n(2) * r + t));
    let d3_2 = &d3 * &d3;
    let alpha3 = n(768) / n(10000) + n(479) / n(10000) * r / t;
    walls + alpha3 * &d3_2 * &d3_2 - n(21) / n(100) * &t3 * t
}

/// An angle's integrals from the outside of its root, and its principal axes, the second moments
/// times the area `a`: a fillet puts π in the area, so a value divided by it early grows long.
struct Principal {
    a: Exact,
    /// The first moments `∫ y dA` and `∫ z dA`.
    first: [Exact; 2],
    /// `A·I_y`, `A·I_z` and `A·I_yz` about the centroid.
    about_legs: [Exact; 3],
    /// `A·(I_y − I_z)/2` and `−A·I_yz`.
    d: Exact,
    p: Exact,
    /// `A·I_u` and `A·I_v`.
    about_axes: [Exact; 2],
    /// The cosine and the sine of the angle from y to u.
    cos: Exact,
    sin: Exact,
}

impl Principal {
    fn of(area: &Area) -> Principal {
        let n = Exact::int;
        let about = |m, k| area.about_origin(m, k);
        let (a, sy, sz) = (about(0, 0), about(1, 0), about(0, 1));
        let a_iy = &a * about(0, 2) - &sz * &sz;
        let a_iz = &a * about(2, 0) - &sy * &sy;
        let a_iyz = &a * about(1, 1) - &sy * &sz;
        let (mean, d) = ((&a_iy + &a_iz) / n(2), (&a_iy - &a_iz) / n(2));
        let p = n(0) - &a_iyz;
        let root = if d.is_zero() {
            p.clone()
        } else {
            (&d * &d + &p * &p).sqrt()
        };
        let (cos, sin) = turn(&d, &p, &root);
        Principal {
            a,
            first: [sy, sz],
            about_legs: [a_iy, a_iz, a_iyz],
            about_axes: [&mean + &root, &mean - &root],
            d,
            p,
            cos,
            sin,
        }
    }

    fn turn(&self) -> Turn {
        Turn {
            cos: self.cos.to_f64(),
            sin: self.sin.to_f64(),
        }
    }
}

/// The turn from the legs' axes of the angle `area` is of to its principal ones.
pub(crate) fn turn_of(area: &Area) -> Turn {
    Principal::of(area).turn()
}

/// The cosine and the sine of the angle from y to the major axis, from `d = (I_y − I_z) / 2`, the
/// product of inertia's magnitude `p` and `root = √(d² + p²)`, the three at one scale:
/// `cos² α = (root + d) / (2 root)` and `sin² α = (root − d) / (2 root)`, the one that would cancel
/// taken as `p² / (2 root (root ± d))`.
fn turn(d: &Exact, p: &Exact, root: &Exact) -> (Exact, Exact) {
    let n = Exact::int;
    if d.is_zero() {
        let c = (n(1) / n(2)).sqrt();
        return (c.clone(), c);
    }
    let below = d.partial_cmp(&n(0)) == Some(std::cmp::Ordering::Less);
    let twice = n(2) * root;
    let sum = if below { root - d } else { root + d };
    let larger = (&sum / &twice).sqrt();
    let smaller = (p * p / (twice * sum)).sqrt();
    if below {
        (smaller, larger)
    } else {
        (larger, smaller)
    }
}

/// The greatest distance of an angle's corners from its major and from its minor axis, on axes turned
/// by `(cos, sin)`, times its area `a`: the corners from the outside of the root, `first` the first
/// moments about it.
fn reach(
    corners: &[[&Exact; 2]],
    a: &Exact,
    first: &[Exact; 2],
    (cos, sin): (&Exact, &Exact),
) -> (Exact, Exact) {
    let zero = Exact::int(0);
    let size = |x: Exact| x.greatest(&(&zero - &x));
    corners
        .iter()
        .fold((zero.clone(), zero.clone()), |(v, u), p| {
            let (y, z) = (a * p[0] - &first[0], a * p[1] - &first[1]);
            (
                v.greatest(&size(cos * &z - sin * &y)),
                u.greatest(&size(cos * &y + sin * &z)),
            )
        })
}

/// A plain angle, dims in mm: the leg `h` along z, the leg `b` along y, both of thickness `t`, the
/// root radius `r` (0 for a sharp root), its corner at the lower left. Exact and rounded once per
/// property, the square roots of the principal axes and of the inscribed circle taken to within
/// `2^-250` first ([`Exact::sqrt`]); `alpha` is `libm`'s arctangent of two values so rounded.
///
/// The shear centre is the crossing of the legs' middle lines, `y_o` and `z_o` from the centroid
/// towards the corner. Both middle lines pass through it, so on the centreline, where a channel's
/// warping constant is taken, an angle does not warp: `i_w` is 0. [`crate::build`] refuses an r/t
/// above [`ANGLE_R_OVER_T`] before this runs.
pub fn build_l_section(id: &str, h: f64, b: f64, t: f64, r: f64) -> Section {
    let n = Exact::int;
    let shape = Shape::L { h, b, t, r };
    let axes = Principal::of(&Area::of(&shape));
    let (hd, bd, td, rd) = (Exact::of(h), Exact::of(b), Exact::of(t), Exact::of(r));
    let ([sy, sz], [a_iy, a_iz, a_iyz]) = (&axes.first, &axes.about_legs);
    let [a_iu, a_iv] = &axes.about_axes;
    let (a, cos, sin) = (&axes.a, &axes.cos, &axes.sin);
    let zero = n(0);
    let corners = [
        [&zero, &zero],
        [&bd, &zero],
        [&bd, &td],
        [&td, &hd],
        [&zero, &hd],
    ];
    let (from_u, from_v) = reach(&corners, a, &axes.first, (cos, sin));
    let shear = timoshenko::angle(h, b, t, cos, sin);
    let per_area = |x: &Exact| (x / a).to_f64();
    let half = &td / n(2);
    Section {
        id: id.to_string(),
        geometry_type: GeometryType::Angle,
        shape,
        a: a.to_f64(),
        i_y: per_area(a_iy),
        i_z: per_area(a_iz),
        w_el_y: 0.0,
        w_el_z: 0.0,
        w_pl_y: 0.0,
        w_pl_z: 0.0,
        i_t: Some(angle_torsion(&hd, &bd, &td, &rd).to_f64()),
        i_w: Some(0.0),
        a_vz: None,
        a_vy: None,
        a_w: None,
        y_o: Some((sy / a - &half).to_f64()),
        z_o: Some((sz / a - &half).to_f64()),
        axes: Some(PrincipalAxes {
            i_yz: per_area(a_iyz),
            i_u: per_area(a_iu),
            i_v: per_area(a_iv),
            alpha: libm::atan2(per_area(&axes.p), per_area(&axes.d)) / 2.0,
            turn: axes.turn(),
            w_el_u: (a_iu / from_u).to_f64(),
            w_el_v: (a_iv / from_v).to_f64(),
            a_s_u: shear.a_s_u,
            a_s_v: shear.a_s_v,
        }),
        a_s_y: shear.a_s_y,
        a_s_z: shear.a_s_z,
    }
}
