//! The Timoshenko shear areas `A_s_y` and `A_s_z` of each kind, in mm². A beam element's shear
//! deformation takes them: its shear stiffness is `G·A_s_y` for a shear force along y (the width
//! `b`) and `G·A_s_z` for one along z (the depth `h`). They are distinct from EN 1993-1-1
//! 6.2.6(3)'s shear areas `A_vy` and `A_vz`, which a design check's shear resistance reads: on an
//! I, `A_s_y` is 5/6 of `A_vy`.
//!
//! Every kind takes one theory, the shear correction factor of the shear strain energy at
//! Poisson's ratio 0, `A_s = Q² / ∫τ² dA` (Gruttmann and Wagner 2001, eqs. (20) and (21), p. 5),
//! which at Poisson's ratio 0 equals Cowper's coefficient (Cowper 1966): no material constant
//! enters. A solid takes the closed form, a rectangle `5/6·A` (Cowper eq. (34)) and a round bar
//! `6/7·A` (eq. (32)). A thin-walled kind takes the integral on its wall's centreline,
//! `A_s = Q² / ∫q²/t ds` with `q` the shear flow of equilibrium, in closed form; the I's, the box's
//! and the thin tube's equal Cowper's Fig. 3 at Poisson's ratio 0. A root or corner radius does not
//! enter.
//!
//! The reference is etere's `etere/core/properties_parts/timoshenko_shear.py`, whose docstring
//! states each kind's centreline and form. Each area is evaluated exactly from the dims' binary
//! values ([`Exact`]) and rounded to a double once. Each function returns `(A_s_y, A_s_z)`. The
//! reference has no angle: its form is this module's, and it gives the areas along the principal
//! axes as well.
//!
//! The rectangle, the circle and the CHS take a fraction of the exact area `A` their builder has
//! formed (the circle's and the CHS's with the reference's 51-digit pi), rounded once. The CHS's
//! `A/2` is the thin tube's integral: its centreline's area `π·(d − t)·t` is the tube's exact area.

use crate::exact::Exact;

/// A web of length `d` and area `w` along the shear force, with walls of total area `f` across it
/// at its two ends, each of length `l` from its free end (or from the symmetry axis) to the web:
/// `I = d²·(w + 3f)/12` and `A_s = I² / ∫S²/t ds`, `S` the first moment from the free end, is
/// `5·w·(w + 3f)²·d² / (d²·(6w² + 30fw + 45f²) + 60fw·l²)`, its quadratic taken as
/// `6·(w + 3f)² − 3f·(2w + 3f)` so that `(w + 3f)²` is formed once.
fn web_and_flanges(d: &Exact, w: &Exact, f: &Exact, l: &Exact) -> Exact {
    let n = Exact::int;
    let (dd, f3) = (d * d, n(3) * f);
    let w3f = w + &f3;
    let q = &w3f * &w3f;
    let num = n(5) * w * &q * &dd;
    let quadratic = n(6) * &q - &f3 * (w + &w3f);
    let den = &dd * quadratic + n(60) * f * w * l * l;
    num / den
}

/// A solid `b × h` rectangle: `5/6·A` in both planes, `A = b·h` exact.
pub fn rectangle(a: &Exact) -> (f64, f64) {
    let a_s = (Exact::int(5) * a / Exact::int(6)).to_f64();
    (a_s, a_s)
}

/// A solid round bar: `6/7·A` in both planes, `A = π·d²/4` exact.
pub fn circle(a: &Exact) -> (f64, f64) {
    let a_s = (Exact::int(6) * a / Exact::int(7)).to_f64();
    (a_s, a_s)
}

/// A round tube: `0.5·A` in both planes, `A = π·(d² − (d − 2t)²)/4` exact.
pub fn chs(a: &Exact) -> (f64, f64) {
    let a_s = (a / Exact::int(2)).to_f64();
    (a_s, a_s)
}

/// A doubly symmetric I on its centreline, flanges `b` at `±(h − t_f)/2`: along y the flanges
/// `5/6·2·b·t_f` (the web lies on the axis and carries none of the flow); along z the web, length
/// `h − t_f`, with its four half-flanges.
pub fn i_section(h: f64, b: f64, t_w: f64, t_f: f64) -> (f64, f64) {
    let (bd, tfd, n) = (Exact::of(b), Exact::of(t_f), Exact::int);
    let d = Exact::of(h) - &tfd;
    let a_s_y = n(10) * &bd * &tfd / n(6);
    let a_s_z = web_and_flanges(
        &d,
        &(&d * Exact::of(t_w)),
        &(n(2) * &bd * &tfd),
        &(&bd / n(2)),
    );
    (a_s_y.to_f64(), a_s_z.to_f64())
}

/// A plain channel on its centreline: the web at `t_w/2` from its back, length `d = h − t_f`, and
/// flanges `b_c = b − t_w/2` from the web's centreline to the tip; `W = d·t_w`, `F = 2·b_c·t_f`.
/// Along y the web lies off the centroid and carries part of the flow:
/// `5·F·b_c²·(4W + F)² / (6·b_c²·(16W² + 7WF + F²) + 15FW·d²)`. Along z the web with its two
/// flanges.
pub fn channel(h: f64, b: f64, t_w: f64, t_f: f64) -> (f64, f64) {
    let (twd, tfd, n) = (Exact::of(t_w), Exact::of(t_f), Exact::int);
    let d = Exact::of(h) - &tfd;
    let bc = Exact::of(b) - &twd / n(2);
    let (w, f) = (&d * &twd, n(2) * &bc * &tfd);
    let (bc2, fw) = (&bc * &bc, &f * &w);
    let w4f = n(4) * &w + &f;
    let num = n(5) * &f * &bc2 * &w4f * &w4f;
    let den = n(6) * &bc2 * (n(16) * &w * &w + n(7) * &fw + &f * &f) + n(15) * &fw * &d * &d;
    let a_s_z = web_and_flanges(&d, &w, &f, &bc);
    ((num / den).to_f64(), a_s_z.to_f64())
}

/// A rectangular tube or box, outer `b × h`, wall `t`, on its centreline `(b − t) × (h − t)`:
/// along each shear force its two walls along it, with the two across it. Each closed cell's
/// flow is zero where a symmetry axis crosses its wall.
pub fn rhs(b: f64, h: f64, t: f64) -> (f64, f64) {
    let (td, n) = (Exact::of(t), Exact::int);
    let (bc, hc) = (Exact::of(b) - &td, Exact::of(h) - &td);
    let (bw, hw) = (n(2) * &bc * &td, n(2) * &hc * &td);
    let a_s_y = web_and_flanges(&bc, &bw, &hw, &(&hc / n(2)));
    let a_s_z = web_and_flanges(&hc, &hw, &bw, &(&bc / n(2)));
    (a_s_y.to_f64(), a_s_z.to_f64())
}

/// A plain angle's shear areas: along its legs, `y` and `z`, and along its principal axes, `u` and
/// `v`, turned from them by the angle of cosine `cos` and sine `sin`.
pub(crate) struct AngleShearAreas {
    pub a_s_y: f64,
    pub a_s_z: f64,
    pub a_s_u: f64,
    pub a_s_v: f64,
}

/// A plain angle on its centreline, two walls `b − t/2` and `h − t/2` long from the crossing of
/// their middle lines. With the first moments `S = ∫ (y, z) ds` from a leg's free end, per unit
/// wall, `J = ∫ (y, z) ⊗ (y, z) ds` and `M = ∫ S ⊗ S ds`, a shear force `Q` drives the flow
/// `q = S · J⁻¹ Q`, its bending unsymmetric, and `∫q²/t ds = Q · F Q / t` with `F = J⁻¹ M J⁻¹`. So
/// `A_s = t / F_nn` for a force along the unit vector `n`. On the principal axes of an angle of
/// unequal legs `F` keeps an off-diagonal term, which a beam's two shear areas do not hold; of equal
/// legs it has none there. `J` is held times the legs' total length `λ` and `M` times `λ²`, which the
/// centroid divides by, so every value is a sum of products of the dims and an area takes one
/// division.
pub(crate) fn angle(h: f64, b: f64, t: f64, cos: &Exact, sin: &Exact) -> AngleShearAreas {
    let (td, n) = (Exact::of(t), Exact::int);
    let half = &td / n(2);
    let (lb, lh) = (Exact::of(b) - &half, Exact::of(h) - &half);
    let total = &lb + &lh;
    // times λ: the centroid from the crossing, a leg's length, its free end from the centroid
    let (yc, zc) = (&lb * &lb / n(2), &lh * &lh / n(2));
    let (tb, th) = (&total * &lb, &total * &lh);
    let (ey, ez) = (&tb - &yc, &th - &zc);
    // l³/3 of each leg
    let (b3, h3) = (&lb * &lb * &lb / n(3), &lh * &lh * &lh / n(3));
    let (jy, jz, jyz) = (
        &total * &b3 - &yc * &yc,
        &total * &h3 - &zc * &zc,
        n(0) - &yc * &zc,
    );
    // ∫ (e s − s²/2)² ds and ∫ (e s − s²/2) s ds along a leg of length l, times λ² and λ
    let squared = |e: &Exact, l: &Exact, l3: &Exact| {
        l3 * (e * e - n(3) * e * l / n(4) + n(3) * l * l / n(20))
    };
    let first = |e: &Exact, l: &Exact, l3: &Exact| l3 * (e - n(3) * l / n(8));
    let my = squared(&ey, &tb, &b3) + &yc * &yc * &h3;
    let mz = squared(&ez, &th, &h3) + &zc * &zc * &b3;
    let myz = n(0) - &zc * first(&ey, &tb, &b3) - &yc * first(&ez, &th, &h3);
    let det = &jy * &jz - &jyz * &jyz;
    // the area for a force along (p, q): g = J⁻¹ n · det, and t · det² / (g · M g), λ⁴ over λ⁴
    let along = |p: &Exact, q: &Exact| {
        let (gy, gz) = (&jz * p - &jyz * q, &jy * q - &jyz * p);
        let energy = &my * &gy * &gy + n(2) * &myz * &gy * &gz + &mz * &gz * &gz;
        (&td * &det * &det / energy).to_f64()
    };
    AngleShearAreas {
        a_s_y: along(&n(1), &n(0)),
        a_s_z: along(&n(0), &n(1)),
        a_s_u: along(cos, sin),
        a_s_v: along(&(n(0) - sin), cos),
    }
}

/// A lipped channel's `A_s_z = t·J²/K`, `J` and `K` per unit wall. The flow runs from each lip's
/// tip along the flange to the web; with `a = h_p/2` and `p = h_p − 2c_p`, `s1 = c_p·(h_p − c_p)/2`
/// and `s2 = s1 + a·b_p` are the first moments at the lip's and the flange's end. `J` and `K` are
/// taken as the polynomials `12J = h_p²·(h_p + 6b_p + 6c_p) − 12h_p·c_p² + 8c_p³` and
/// `15K = 30·lip + 30·flange + 15·web`, with `30·lip = c_p³·(10p² + 15p·c_p + 6c_p²)/4`,
/// `30·flange = 10b_p·(3s1² + 3s1·a·b_p + (a·b_p)²)` and `15·web = 2a·(15s2² + 10a²·s2 + 2a⁴)`,
/// so every value is a sum of products of the dims and `A_s_z = 5t·(12J)²/(48·15K)` takes one
/// division.
fn lipped_c_z(hp: &Exact, bp: &Exact, cp: &Exact, t: &Exact) -> Exact {
    let n = Exact::int;
    let a = hp / n(2);
    let p = hp - n(2) * cp;
    let s1 = cp * (hp - cp) / n(2);
    let abp = &a * bp;
    let s2 = &s1 + &abp;
    let (cp2, a2) = (cp * cp, &a * &a);
    let cp3 = &cp2 * cp;
    let lip = &cp3 * (n(10) * (&p * &p) + n(15) * (&p * cp) + n(6) * &cp2) / n(4);
    let flange = n(10) * bp * (n(3) * (&s1 * &s1) + n(3) * (&s1 * &abp) + &abp * &abp);
    let web = n(2) * &a * (n(15) * (&s2 * &s2) + n(10) * (&a2 * &s2) + n(2) * (&a2 * &a2));
    let j = hp * hp * (hp + n(6) * (bp + cp)) - n(12) * (hp * &cp2) + n(8) * &cp3;
    n(5) * t * &j * &j / (n(48) * (lip + flange + web))
}

/// A lipped channel's `A_s_y = t·J²/K`, `J` and `K` per unit wall. With the centreline's length
/// `λ = h_p + 2b_p + 2c_p` and `m = b_p·(b_p + 2c_p)`, the centroid lies `yc = m/λ` from the web and
/// `e = b_p − yc = ε/λ` from the lips, `ε = b_p·λ − m`; a lip's end holds the first moment `e·c_p`,
/// and the web's flow runs linearly from `yc·h_p/2` to `−yc·h_p/2`. `J` and `K` are taken as the
/// polynomials `3λ·J = 2b_p²·λ·(b_p + 3c_p) − 3m²` and
/// `60λ²·K = 40ε²·(b_p + c_p)³ − 10ε·b_p³·λ·(3b_p + 4c_p) + 6b_p⁵·λ² + 5h_p³·m²`, so every value is a
/// sum of products of the dims and `A_s_y = 20t·(3λJ)²/(3·60λ²K)` takes one division. At `λ = 0`,
/// `h_p = −2(b_p + c_p)` makes `60λ²·K` zero as well, and the area is NaN.
fn lipped_c_y(hp: &Exact, bp: &Exact, cp: &Exact, t: &Exact) -> Exact {
    let n = Exact::int;
    let bc = bp + cp;
    let lam = hp + n(2) * &bc;
    let m = bp * (&bc + cp);
    let e = bp * &lam - &m;
    let bp2 = bp * bp;
    let bp3 = &bp2 * bp;
    let m2 = &m * &m;
    let k = n(40) * (&e * &e) * (&bc * &bc * &bc)
        - n(10) * (&e * &bp3 * &lam) * (n(3) * bp + n(4) * cp)
        + n(6) * (&bp3 * &bp2) * (&lam * &lam)
        + n(5) * (hp * hp * hp) * &m2;
    let j = n(2) * (&bp2 * &lam) * (bp + n(3) * cp) - n(3) * &m2;
    n(20) * t * &j * &j / (n(3) * k)
}

/// A cold-formed lipped channel, wall `t`, on the builder's notional widths `h − t`, `b − t` and
/// `g − t/2`: `A_s = t·J²/K` in each direction, `J` the centreline's second moment and `K` the
/// flow's integral, the lips included.
pub fn cold_formed_c(h: f64, b: f64, t: f64, g: f64) -> (f64, f64) {
    let td = Exact::of(t);
    let (hp, bp) = (Exact::of(h) - &td, Exact::of(b) - &td);
    let cp = Exact::of(g) - &td / Exact::int(2);
    cold_formed_c_centreline(&hp, &bp, &cp, &td)
}

/// [`cold_formed_c`] on the notional widths `h_p`, `b_p`, `c_p` and the wall `t`, exactly as the
/// builder holds them.
pub(crate) fn cold_formed_c_centreline(
    hp: &Exact,
    bp: &Exact,
    cp: &Exact,
    t: &Exact,
) -> (f64, f64) {
    (
        lipped_c_y(hp, bp, cp, t).to_f64(),
        lipped_c_z(hp, bp, cp, t).to_f64(),
    )
}
