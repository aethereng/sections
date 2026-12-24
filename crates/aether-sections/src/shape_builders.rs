//! The I, rectangle, circle, CHS, RHS and U builders, and their closed forms. The reference is
//! etere's `etere/core/properties_parts` (i_section, solid, hollow, channel): each property is
//! evaluated exactly from the dims' binary values and rounded to a double once, as it evaluates in
//! 60-digit decimal.

use crate::exact::{Exact, PI_DIGITS, tanh_tail};
use crate::shape::{GeometryType, Section, Shape};
use crate::timoshenko;

/// The 51 digits of properties_parts/exact_decimal.py's zeta(5), `_ZETA5_D`, its point after the
/// first.
const ZETA5_DIGITS: &str = "103692775514336992633136548645703416805708091950191";

/// The rational a string of decimal digits is with its point after the first digit.
fn decimal(digits: &str) -> Exact {
    let (mut num, mut den) = (Exact::int(0), Exact::int(1));
    for (k, c) in digits.chars().enumerate() {
        num = num * Exact::int(10) + Exact::int(i64::from(c.to_digit(10).expect("a digit")));
        if k > 0 {
            den = den * Exact::int(10);
        }
    }
    num / den
}

/// The pi of properties_parts/exact_decimal.py, `_PI_D`, as the rational its 51 digits over 10^50
/// are, built once.
pub(crate) fn pi_decimal() -> &'static Exact {
    static PI_D: std::sync::OnceLock<Exact> = std::sync::OnceLock::new();
    PI_D.get_or_init(|| decimal(PI_DIGITS))
}

/// `192 / π⁵` and `λ(5) = (31/32) ζ(5)`, the sum of `1/n⁵` over odd n, with the reference's pi and
/// zeta(5), built once.
fn saint_venant_constants() -> &'static (Exact, Exact) {
    static C: std::sync::OnceLock<(Exact, Exact)> = std::sync::OnceLock::new();
    C.get_or_init(|| {
        let pi = pi_decimal();
        let pi2 = pi * pi;
        let n = Exact::int;
        (
            n(192) / (&pi2 * &pi2 * pi),
            decimal(ZETA5_DIGITS) * n(31) / n(32),
        )
    })
}

/// properties_parts/solid.py's `torsion_constant_rectangle`: Saint-Venant's torsion constant of a
/// solid rectangle with short side `s` and long side `l`, the Wood Handbook's `K = h b³ / φ`
/// (FPL-GTR-282, eq. 9-11), `I_T = (s³ l / 3) [1 − (192 / π⁵) (s / l) (λ(5) − C)]`: the sum of
/// `tanh(n π l / 2s) / n⁵` over odd n taken as `λ(5)` less the exponential sum `C` of
/// [`tanh_tail`], as `1 − tanh x = 2 e^(-2x) / (1 + e^(-2x))`. b and h are read either way round.
fn rectangle_torsion_exact(b: f64, h: f64) -> Exact {
    let (s, l) = if b <= h { (b, h) } else { (h, b) };
    let (sd, ld, n) = (Exact::of(s), Exact::of(l), Exact::int);
    let (k, lambda5) = saint_venant_constants();
    let bracket = n(1) - k * &sd * (lambda5 - tanh_tail(l, s)) / &ld;
    &sd * &sd * &sd * &ld * bracket / n(3)
}

/// properties_parts/i_section.py's `_fillet_decimal` and `_fillet_own_decimal`, exactly: one rolled
/// root fillet (the r × r corner square less its quarter-disk), its centroid `(y_c, z_c)` (mm), its
/// area `(1 − π/4)·r²` and its second moment about its own centroidal axis, ≈ 0.00755·r⁴, the same
/// parallel to the flange as to the web (the shape is symmetric about its diagonal).
fn fillet_exact(h: &Exact, t_w: &Exact, t_f: &Exact, r: &Exact) -> (Exact, Exact, Exact, Exact) {
    let n = Exact::int;
    let pi = pi_decimal();
    let quarter = pi / n(4);
    let rest = n(1) - &quarter;
    let e = n(5) / n(6) - &quarter;
    let area = &rest * r * r;
    let off = &e / &rest * r;
    let y_c = t_w / n(2) + &off;
    let z_c = (h / n(2) - t_f) - &off;
    let own = r * r * r * r * ((n(1) - n(5) * pi / n(16)) - &e * &e / &rest);
    (y_c, z_c, area, own)
}

/// properties_parts/i_section.py's `_rolled_i_torsion_decimal`: SCI P057's St-Venant torsion
/// constant of a ROLLED I, as the SCI Blue Book explanatory notes state it
/// (steelforlifebluebook.co.uk, Eurocode 3 UK NA notes, section 3.2.6):
/// `I_T = (2/3)·b·t_f³ + (1/3)·(h − 2·t_f)·t_w³ + 2·a1·D1⁴ − 0.420·t_f⁴`, with
/// `a1 = −0.042 + 0.2204·t_w/t_f + 0.1355·r/t_f − 0.0865·r·t_w/t_f² − 0.0725·t_w²/t_f²` and
/// `D1 = ((t_f + r)² + (r + 0.25·t_w)·t_w) / (2·r + t_f)`. Evaluated exactly and rounded once, as the
/// reference's decimal is ([`Exact`]). Rolled sections only: at r = 0 the junction term does not
/// vanish, so `build_i_section` calls this on its `r != 0.0` branch alone.
fn rolled_i_torsion(h: f64, b: f64, t_w: f64, t_f: f64, r: f64) -> f64 {
    let (h, b, t_w, t_f, r) = (
        Exact::of(h),
        Exact::of(b),
        Exact::of(t_w),
        Exact::of(t_f),
        Exact::of(r),
    );
    let n = Exact::int;
    let coef = |num: i64, den: i64| n(num) / n(den); // a printed decimal coefficient, exactly
    let tf2 = &t_f * &t_f;
    let a1 = coef(-42, 1000) + coef(2204, 10000) * &t_w / &t_f + coef(1355, 10000) * &r / &t_f
        - coef(865, 10000) * &r * &t_w / &tf2
        - coef(725, 10000) * &t_w * &t_w / &tf2;
    let tf_r = &t_f + &r;
    let d1 = (&tf_r * &tf_r + (&r + coef(25, 100) * &t_w) * &t_w) / (n(2) * &r + &t_f);
    let d1_2 = &d1 * &d1;
    let thin = (n(2) * &b * &tf2 * &t_f + (&h - n(2) * &t_f) * &t_w * &t_w * &t_w) / n(3);
    (thin + n(2) * &a1 * &d1_2 * &d1_2 - coef(420, 1000) * &tf2 * &tf2).to_f64()
}

/// `build_I_section`: dims in mm; r = 0 is the welded I. The reference's property bag, with the
/// AISC `A_w = h·t_w` (the overall-depth web area, distinct from EN 1993-1-1's clear-web
/// `A_vz = h_w·t_w`), and the Timoshenko shear areas. Each property is exact and rounded once, the
/// reference's pi (`pi_decimal`) included; `A_w` is one float product, as the reference's is.
pub fn build_i_section(id: &str, h: f64, b: f64, t_w: f64, t_f: f64, r: f64) -> Section {
    let (hd, bd, twd, tfd) = (Exact::of(h), Exact::of(b), Exact::of(t_w), Exact::of(t_f));
    let n = Exact::int;
    let h_w = &hd - n(2) * &tfd;
    let mut a = n(2) * &bd * &tfd + &h_w * &twd;
    let mut i_y = &bd * &hd * &hd * &hd / n(12) - (&bd - &twd) * &h_w * &h_w * &h_w / n(12);
    let mut i_z = n(2) * &tfd * &bd * &bd * &bd / n(12) + &h_w * &twd * &twd * &twd / n(12);
    let mut w_pl_y = &bd * &tfd * (&hd - &tfd) + &twd / n(4) * &h_w * &h_w;
    let mut w_pl_z = &tfd * &bd * &bd / n(2) + &h_w * &twd * &twd / n(4);
    let a_vz = &h_w * &twd;
    let a_vy = n(2) * &bd * &tfd;
    let i_t = if r != 0.0 {
        let (y_c, z_c, fa, own) = fillet_exact(&hd, &twd, &tfd, &Exact::of(r));
        a = a + n(4) * &fa;
        i_y = i_y + n(4) * (&fa * &z_c * &z_c + &own);
        i_z = i_z + n(4) * (&fa * &y_c * &y_c + &own);
        w_pl_y = w_pl_y + n(4) * &fa * &z_c;
        w_pl_z = w_pl_z + n(4) * &fa * &y_c;
        rolled_i_torsion(h, b, t_w, t_f, r)
    } else {
        ((n(2) * &bd * &tfd * &tfd * &tfd + &h_w * &twd * &twd * &twd) / n(3)).to_f64()
    };
    // I_w reads the rolled i_z, fillets and their own second moments included, as
    // properties_parts/i_section.py does: it is assigned after the fillet block in both engines.
    let i_w = &i_z * (&hd - &tfd) * (&hd - &tfd) / n(4);
    let w_el_y = &i_y / (&hd / n(2)); // fillets included, as the reference's
    let w_el_z = &i_z / (&bd / n(2));
    let (a_s_y, a_s_z) = timoshenko::i_section(h, b, t_w, t_f);
    Section {
        id: id.to_string(),
        geometry_type: GeometryType::OpenThinWalled,
        shape: Shape::I { h, b, t_w, t_f, r },
        a: a.to_f64(),
        i_y: i_y.to_f64(),
        i_z: i_z.to_f64(),
        w_el_y: w_el_y.to_f64(),
        w_el_z: w_el_z.to_f64(),
        w_pl_y: w_pl_y.to_f64(),
        w_pl_z: w_pl_z.to_f64(),
        i_t: Some(i_t),
        i_w: Some(i_w.to_f64()),
        a_vz: Some(a_vz.to_f64()),
        a_vy: Some(a_vy.to_f64()),
        a_w: Some(h * t_w), // AISC G2.1 web area: overall depth × web thickness
        y_o: None,
        z_o: None,
        axes: None,
        a_s_y,
        a_s_z,
    }
}

/// A section with the seven moduli `[A, I_y, I_z, W_el_y, W_el_z, W_pl_y, W_pl_z]`, each rounded
/// once from its exact value, `I_T` where the kind has one, and the Timoshenko shear areas
/// `(A_s_y, A_s_z)`; no EN 1993-1-1 shear area, warping constant or shear-centre offset.
fn moduli_section(
    id: &str,
    geometry_type: GeometryType,
    shape: Shape,
    m: [Exact; 7],
    i_t: Option<Exact>,
    (a_s_y, a_s_z): (f64, f64),
) -> Section {
    let [a, i_y, i_z, w_el_y, w_el_z, w_pl_y, w_pl_z] = m.map(|x| x.to_f64());
    Section {
        id: id.to_string(),
        geometry_type,
        shape,
        a,
        i_y,
        i_z,
        w_el_y,
        w_el_z,
        w_pl_y,
        w_pl_z,
        i_t: i_t.map(|x| x.to_f64()),
        i_w: None,
        a_vz: None,
        a_vy: None,
        a_w: None,
        y_o: None,
        z_o: None,
        axes: None,
        a_s_y,
        a_s_z,
    }
}

/// `build_rectangle`: a solid b×h rectangle, the major axis y along b, with Saint-Venant's torsion
/// constant ([`rectangle_torsion`], which the reference keeps beside its bag) and no EN 1993-1-1
/// shear area or warping constant. Exact and rounded once per property.
pub fn build_rectangle(id: &str, b: f64, h: f64) -> Section {
    Section {
        i_t: Some(rectangle_torsion(b, h)),
        ..build_rectangle_without_torsion(id, b, h)
    }
}

/// [`build_rectangle`] with no torsion constant: every other property the same, bit for bit, for a
/// caller that does not read `i_t` and need not take the exponential sum.
pub fn build_rectangle_without_torsion(id: &str, b: f64, h: f64) -> Section {
    let (bd, hd, n) = (Exact::of(b), Exact::of(h), Exact::int);
    let a = &bd * &hd;
    // b·h² and h·b², each formed once
    let (bhh, hbb) = (&a * &hd, &a * &bd);
    let m = [
        a,
        &bhh * &hd / n(12),
        &hbb * &bd / n(12),
        &bhh / n(6),
        &hbb / n(6),
        &bhh / n(4),
        &hbb / n(4),
    ];
    let a_s = timoshenko::rectangle(&m[0]);
    moduli_section(id, GeometryType::Solid, Shape::Rect { b, h }, m, None, a_s)
}

/// A solid b×h rectangle's Saint-Venant torsion constant, the `i_t` of [`build_rectangle`]: exact
/// to within the exponential sum's `2^-238` and rounded once. b and h are read either way round.
pub fn rectangle_torsion(b: f64, h: f64) -> f64 {
    rectangle_torsion_exact(b, h).to_f64()
}

/// `build_circle_section`: a solid round bar of diameter d, with the reference's 51-digit pi, and
/// its torsion constant, the polar moment `π d⁴ / 32` (`torsion_constant_circle`, which the
/// reference keeps beside its bag). Exact and rounded once per property, `W_pl = d³/6` included.
pub fn build_circle(id: &str, d: f64) -> Section {
    Section {
        i_t: Some(circle_torsion(d)),
        ..build_circle_without_torsion(id, d)
    }
}

/// A solid circle's torsion constant `π d⁴ / 32`, the `i_t` of [`build_circle`], with the
/// reference's 51-digit pi: exact and rounded once.
pub fn circle_torsion(d: f64) -> f64 {
    let dd = Exact::of(d);
    let d2 = &dd * &dd;
    (pi_decimal() * &d2 * &d2 / Exact::int(32)).to_f64()
}

/// [`build_circle`] with no torsion constant: every other property the same, bit for bit.
pub fn build_circle_without_torsion(id: &str, d: f64) -> Section {
    let (dd, n) = (Exact::of(d), Exact::int);
    let pi = pi_decimal();
    let d2 = &dd * &dd;
    let i = pi * &d2 * &d2 / n(64);
    let w_el = &i / (&dd / n(2));
    let w_pl = &d2 * &dd / n(6);
    let area = pi * &d2 / n(4);
    let a_s = timoshenko::circle(&area);
    let m = [area, i.clone(), i, w_el.clone(), w_el, w_pl.clone(), w_pl];
    moduli_section(id, GeometryType::Solid, Shape::Circle { d }, m, None, a_s)
}

/// `build_CHS_section`: a round tube, outer D, wall t, Di = D − 2t. Exact for a uniform wall;
/// `I_T = 2·I` (the polar moment is the exact torsion constant of a solid of revolution). The
/// shear area of EN 1993-1-1 §6.2.6(3)(g) is not part of the reference's bag.
pub fn build_chs(id: &str, d: f64, t: f64) -> Section {
    let (dd, td, n) = (Exact::of(d), Exact::of(t), Exact::int);
    let pi = pi_decimal();
    let di = &dd - n(2) * &td;
    let (d2, di2) = (&dd * &dd, &di * &di);
    let i = pi * (&d2 * &d2 - &di2 * &di2) / n(64);
    let w_el = &i / (&dd / n(2));
    let w_pl = (&d2 * &dd - &di2 * &di) / n(6);
    let i_t = n(2) * &i;
    let area = pi * (&d2 - &di2) / n(4);
    let a_s = timoshenko::chs(&area);
    let m = [area, i.clone(), i, w_el.clone(), w_el, w_pl.clone(), w_pl];
    let shape = Shape::Chs { d, t };
    moduli_section(id, GeometryType::ClosedHollow, shape, m, Some(i_t), a_s)
}

/// The words a rectangular hollow section is refused in, the reference's `RHS_BOX_RADIUS`,
/// `RHS_RADIUS_BELOW_WALL` and `RHS_RADIUS_NO_FLAT` (properties_parts/hollow.py), word for word.
pub const RHS_BOX_RADIUS: &str = "a box section is built up of plates and takes no corner radius r";

pub const RHS_RADIUS_BELOW_WALL: &str = "the outside corner radius r is below the wall t, which leaves the inside corner a negative radius r - t";

pub const RHS_RADIUS_NO_FLAT: &str =
    "the outside corner radius r leaves no flat on a wall: 2*r must be below both B and H";

/// The reference's `_rounded_rect_moments`: A, I about the width axis (strong, along the depth h),
/// I about the depth axis, and the first moments of the half above each centroidal axis, of a
/// b x h rectangle with a corner radius r on all four corners, evaluated exactly. The corner is the
/// square r x r less its quarter disc; the rectangle loses four of them.
fn rounded_rect_moments(b: &Exact, h: &Exact, r: &Exact) -> (Exact, Exact, Exact, Exact, Exact) {
    let n = Exact::int;
    let area = b * h;
    // b·h² and h·b², each formed once
    let (bhh, hbb) = (&area * h, &area * b);
    let sharp = (
        area,
        &bhh * h / n(12),
        &hbb * b / n(12),
        &bhh / n(8),
        &hbb / n(8),
    );
    if r.is_zero() {
        // every corner term carries a factor r, so each is zero
        return sharp;
    }
    let pi = pi_decimal();
    let (hh, bh) = (h / n(2), b / n(2));
    let (a, c) = (&bh - r, &hh - r);
    let q = pi * r * r / n(4); // the quarter disc's area
    let r3 = r * r * r;
    let r4 = &r3 * r;
    let cube = |x: &Exact| x * x * x;
    let sp_y2 = r * (cube(&hh) / n(3) - cube(&c) / n(3))
        - (&c * &c * &q + n(2) * &c * &r3 / n(3) + pi * &r4 / n(16));
    let sp_x2 = r * (cube(&bh) / n(3) - cube(&a) / n(3))
        - (&a * &a * &q + n(2) * &a * &r3 / n(3) + pi * &r4 / n(16));
    let sp_y1 = r * (&hh * &hh / n(2) - &c * &c / n(2)) - (&c * &q + &r3 / n(3));
    let sp_x1 = r * (&bh * &bh / n(2) - &a * &a / n(2)) - (&a * &q + &r3 / n(3));
    (
        sharp.0 - (n(4) - pi) * r * r,
        sharp.1 - n(4) * sp_y2,
        sharp.2 - n(4) * sp_x2,
        sharp.3 - n(2) * sp_y1,
        sharp.4 - n(2) * sp_x1,
    )
}

/// The reference's `_tube_closed_forms`: A, I_y, I_z, W_el_y, W_el_z, W_pl_y, W_pl_z and I_T of a
/// rectangular tube for outer corners of radius `r_out`, inner corners of `r_in` and a midline
/// corner of `r_mid`, each evaluated exactly. The area and moments are the rounded outer rectangle
/// less the rounded inner one; I_T is Bredt's 4 A_m^2 t / p_m on the midline contour.
pub(super) fn tube_closed_forms(
    b: &Exact,
    h: &Exact,
    t: &Exact,
    r_out: &Exact,
    r_in: &Exact,
    r_mid: &Exact,
) -> [Exact; 8] {
    let n = Exact::int;
    let pi = pi_decimal();
    let (ao, iyo, izo, myo, mzo) = rounded_rect_moments(b, h, r_out);
    let (bi, hi) = (b - n(2) * t, h - n(2) * t);
    let (ai, iyi, izi, myi, mzi) = rounded_rect_moments(&bi, &hi, r_in);
    let (a, i_y, i_z) = (ao - ai, iyo - iyi, izo - izi);
    let (bm, hm) = (b - t, h - t);
    let a_m = &bm * &hm - (n(4) - pi) * r_mid * r_mid;
    let p_m = n(2) * (&bm + &hm) - (n(8) - n(2) * pi) * r_mid;
    let i_t = n(4) * &a_m * &a_m * t / &p_m;
    [
        a,
        i_y.clone(),
        i_z.clone(),
        &i_y / (h / n(2)),
        &i_z / (b / n(2)),
        n(2) * (myo - myi),
        n(2) * (mzo - mzi),
        i_t,
    ]
}

/// `build_RHS_section`: a rectangular/square hollow section, outer B (width) x H (depth), uniform
/// wall t. A tube's outside corner radius `r` is at least the wall and short of the flat on each
/// wall, or 0 for sharp corners; a box section (`built_up`) has sharp corners and takes `r` 0. A
/// tube is the rounded outer rectangle less the rounded inner one (inner radius r - t), exact and
/// rounded once per property ([`Exact`]); I_T is Bredt on the midline contour (radius r - t/2).
/// A box, and a tube with no radius, is the same closed forms at zero radii: the sharp
/// solid-minus-void box, with Bredt torsion `2 t Bm^2 Hm^2 / (Bm + Hm)`. Shear areas per
/// EN 1993-1-1 6.2.6(3)(f) are not part of the reference's bag. [`crate::build`] refuses a radius
/// the shape cannot take before this runs.
pub fn build_rhs(id: &str, b: f64, h: f64, t: f64, r: f64, built_up: bool) -> Section {
    let n = Exact::int;
    let (bd, hd, td, rd) = (Exact::of(b), Exact::of(h), Exact::of(t), Exact::of(r));
    // with no radius the corners are sharp at the outside, the inside and the midline
    let (r_in, r_mid) = if r == 0.0 {
        (n(0), n(0))
    } else {
        (&rd - &td, &rd - &td / n(2))
    };
    let [a, i_y, i_z, w_el_y, w_el_z, w_pl_y, w_pl_z, i_t] =
        tube_closed_forms(&bd, &hd, &td, &rd, &r_in, &r_mid);
    let shape = Shape::Rhs {
        b,
        h,
        t,
        r,
        built_up,
    };
    let m = [a, i_y, i_z, w_el_y, w_el_z, w_pl_y, w_pl_z];
    let a_s = timoshenko::rhs(b, h, t);
    moduli_section(id, GeometryType::ClosedHollow, shape, m, Some(i_t), a_s)
}

/// `(e0, y_o, I_w)` for a plain (unlipped) channel, t_w and t_f independent: centreline
/// (thin-wall, Vlasov) closed forms, exact and rounded once per output ([`Exact`]). e0 agrees with
/// Trahair, Bradford, Nethercot & Gardner, *Behaviour and Design of Steel Structures to EC3*, 4th
/// ed., §5.12.8, p. 213, by a hand comparison that no test or script runs. The centreline model is
/// not the plate model of `build_u_section`'s A, I_y, I_z and W_pl (h_w = h − 2·t_f, full outer
/// width b): the two agree to within about 0.01% on thin walls.
///
/// ```text
/// a       = h - t_f                                     (web centreline height)
/// b_line  = b - t_w/2                                   (flange centreline projection)
/// e0      = 3*t_f*b_line^2 / (6*t_f*b_line + t_w*a)      (web midline -> shear centre, mm)
/// x_c     = t_f*b_line^2 / (t_w*a + 2*t_f*b_line)        (web midline -> centroid, mm)
/// y_o     = x_c + e0                                     (centroid -> shear centre, mm)
/// I_w     = t_f*a^2*b_line^3*(3*t_f*b_line + 2*t_w*a) / (12*(6*t_f*b_line + t_w*a))   (mm^6)
/// ```
///
/// For a torsional-flexural buckling mode (EN1993-1-3 eq 6.33a/6.33b/6.35). A channel's LTB
/// (M_cr) needs the web-loaded-beam method of Snijder et al. (2008), which this I_w does not
/// resolve.
pub fn channel_warping_properties(h: f64, b: f64, t_w: f64, t_f: f64) -> (f64, f64, f64) {
    let (h, b, t_w, t_f) = (Exact::of(h), Exact::of(b), Exact::of(t_w), Exact::of(t_f));
    let n = Exact::int;
    let a = &h - &t_f;
    let b_line = &b - &t_w / n(2);
    let denom = n(6) * &t_f * &b_line + &t_w * &a;
    let e0 = n(3) * &t_f * &b_line * &b_line / &denom;
    let x_c = &t_f * &b_line * &b_line / (&t_w * &a + n(2) * &t_f * &b_line);
    let y_o = &x_c + &e0;
    let i_w =
        &t_f * &a * &a * &b_line * &b_line * &b_line * (n(3) * &t_f * &b_line + n(2) * &t_w * &a)
            / (n(12) * &denom);
    (e0.to_f64(), y_o.to_f64(), i_w.to_f64())
}

/// `build_channel_section`: a mono-symmetric channel (U-profile: European UPN/PFC, AISC
/// C-shape). Web occupies x∈`[0,t_w]` (one edge, not centered); both flanges span the FULL width
/// x∈`[0,b]`. h_w = h − 2·t_f. A, I_y, W_el_y, W_pl_y, A_vz, A_vy and I_T take `build_i_section`'s
/// form (they depend only on the width of material at each height); I_z, W_el_z and W_pl_z are the
/// off-centre web's own. Exact and rounded once per property ([`Exact`]); `A_w` is one float
/// product, as the reference's is. `tests/golden.rs` holds every property bit for bit.
/// `i_w` and `y_o` are [`channel_warping_properties`]'s.
pub fn build_u_section(id: &str, h: f64, b: f64, t_w: f64, t_f: f64) -> Section {
    let (hd, bd, twd, tfd) = (Exact::of(h), Exact::of(b), Exact::of(t_w), Exact::of(t_f));
    let n = Exact::int;
    let h_w = &hd - n(2) * &tfd;
    let a = n(2) * &bd * &tfd + &h_w * &twd;
    // the I's forms, as the doc above states
    let i_y = &bd * &hd * &hd * &hd / n(12) - (&bd - &twd) * &h_w * &h_w * &h_w / n(12);
    let w_pl_y = &bd * &tfd * (&hd - &tfd) + &twd / n(4) * &h_w * &h_w;
    let w_el_y = &i_y / (&hd / n(2));
    let i_t = (n(2) * &bd * &tfd * &tfd * &tfd + &h_w * &twd * &twd * &twd) / n(3);
    // the off-centre web's own
    let x_bar = (&twd * &twd * &h_w / n(2) + &bd * &bd * &tfd) / &a;
    let i_z0 = &h_w * &twd * &twd * &twd / n(3) + n(2) * &bd * &bd * &bd * &tfd / n(3); // about x=0 (web's outer face)
    let i_z = &i_z0 - &a * &x_bar * &x_bar;
    let w_el_z = &i_z / x_bar.greatest(&(&bd - &x_bar)); // web-face / flange-tip fibre: the governing one
    let w_pl_z = if (&hd * &twd).partial_cmp(&(&a / n(2))) != Some(std::cmp::Ordering::Less) {
        // Case A: PNA inside the web
        let x_pna = &a / (n(2) * &hd);
        &hd * &x_pna * &x_pna / n(2)
            + &h_w * (&twd - &x_pna) * (&twd - &x_pna) / n(2)
            + &tfd * (&bd - &x_pna) * (&bd - &x_pna)
    } else {
        // Case B: PNA in the flange-only region
        let x_pna = &twd + (&a / n(2) - &hd * &twd) / (n(2) * &tfd);
        &hd * &twd * (&x_pna - &twd / n(2))
            + &tfd * (&x_pna - &twd) * (&x_pna - &twd)
            + &tfd * (&bd - &x_pna) * (&bd - &x_pna)
    };
    let (_e0, y_o, i_w) = channel_warping_properties(h, b, t_w, t_f);
    let (a_s_y, a_s_z) = timoshenko::channel(h, b, t_w, t_f);
    Section {
        id: id.to_string(),
        geometry_type: GeometryType::Channel,
        shape: Shape::U { h, b, t_w, t_f },
        a: a.to_f64(),
        i_y: i_y.to_f64(),
        i_z: i_z.to_f64(),
        w_el_y: w_el_y.to_f64(),
        w_el_z: w_el_z.to_f64(),
        w_pl_y: w_pl_y.to_f64(),
        w_pl_z: w_pl_z.to_f64(),
        i_t: Some(i_t.to_f64()),
        i_w: Some(i_w),
        a_vz: Some((&h_w * &twd).to_f64()),
        a_vy: Some((n(2) * &bd * &tfd).to_f64()),
        a_w: Some(h * t_w), // AISC web shear area d·t_w, same convention as build_i_section
        y_o: Some(y_o),
        z_o: None,
        axes: None,
        a_s_y,
        a_s_z,
    }
}
