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
//! values ([`Exact`]) and rounded to a double once. Each function returns `(A_s_y, A_s_z)`.
//!
//! The rectangle, the circle and the CHS take a fraction of the section's area, so they take the
//! exact area `A` their builder has already formed (the circle's and the CHS's with the reference's
//! 51-digit pi). The value is the one the dims give, so its rounding is the same. The CHS's `A/2`
//! is the thin tube's integral: its centreline's area `π·(d − t)·t` is the tube's exact area.

use crate::exact::Exact;

/// A web of length `d` and area `w` along the shear force, with walls of total area `f` across it
/// at its two ends, each of length `l` from its free end (or from the symmetry axis) to the web:
/// `I = d²·(w + 3f)/12` and `A_s = I² / ∫S²/t ds`, `S` the first moment from the free end, is
/// `5·w·(w + 3f)²·d² / (d²·(6w² + 30fw + 45f²) + 60fw·l²)`.
fn web_and_flanges(d: &Exact, w: &Exact, f: &Exact, l: &Exact) -> Exact {
    let n = Exact::int;
    let (dd, fw) = (d * d, f * w);
    let w3f = w + n(3) * f;
    let num = n(5) * w * &w3f * &w3f * &dd;
    let den = &dd * (n(6) * w * w + n(30) * &fw + n(45) * f * f) + n(60) * &fw * l * l;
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

/// `(J, K)` per unit wall of a lipped channel along z: the flow runs from each lip's tip along the
/// flange to the web; `s1`, `s2` are the first moments at the lip's and the flange's end.
fn lipped_c_z(hp: &Exact, bp: &Exact, cp: &Exact) -> (Exact, Exact) {
    let n = Exact::int;
    let a = hp / n(2);
    let p = hp - n(2) * cp;
    let s1 = cp * (hp - cp) / n(2);
    let s2 = &s1 + &a * bp;
    let (cp2, bp2, a2) = (cp * cp, bp * bp, &a * &a);
    let cp3 = &cp2 * cp;
    let lip = (&p * &p * &cp3 / n(3) + &p * &cp3 * cp / n(2) + &cp3 * &cp2 / n(5)) / n(4);
    let flange = &s1 * &s1 * bp + &s1 * &a * &bp2 + &a2 * &bp2 * bp / n(3);
    let web = n(2) * &a * &s2 * &s2 + n(4) * &a2 * &a * &s2 / n(3) + n(4) * &a2 * &a2 * &a / n(15);
    let hp2 = hp * hp;
    let j =
        &hp2 * hp / n(12) + bp * &hp2 / n(2) + &hp2 * cp / n(2) - hp * &cp2 + n(2) * &cp3 / n(3);
    (j, n(2) * lip + n(2) * flange + web)
}

/// `(J, K)` per unit wall of a lipped channel along y: `yc` is the centroid's distance from the web
/// and `e = b_p − yc` the lips' offset from it; the web's flow runs linearly from `s2` to `−s2`.
fn lipped_c_y(hp: &Exact, bp: &Exact, cp: &Exact) -> (Exact, Exact) {
    let n = Exact::int;
    let lam = hp + n(2) * bp + n(2) * cp;
    let yc = bp * (bp + n(2) * cp) / &lam;
    let e = bp - &yc;
    let s1 = &e * cp;
    let (bp2, e2, yc2) = (bp * bp, &e * &e, &yc * &yc);
    let bp3 = &bp2 * bp;
    let lip = &e2 * cp * cp * cp / n(3);
    let flange = &s1 * &s1 * bp + &s1 * &e * &bp2 - &s1 * &bp3 / n(3) + &e2 * &bp3 / n(3)
        - &e * &bp3 * bp / n(4)
        + &bp3 * &bp2 / n(20);
    let web = hp * hp * hp * &yc2 / n(12);
    let j = n(2) * &bp3 / n(3) + n(2) * cp * &bp2 - &lam * &yc2;
    (j, n(2) * lip + n(2) * flange + web)
}

/// A cold-formed lipped channel, wall `t`, on the builder's notional widths `h − t`, `b − t` and
/// `g − t/2`: `A_s = t·J²/K` in each direction, `J` the centreline's second moment and `K` the
/// flow's integral, the lips included.
pub fn cold_formed_c(h: f64, b: f64, t: f64, g: f64) -> (f64, f64) {
    let (td, n) = (Exact::of(t), Exact::int);
    let (hp, bp) = (Exact::of(h) - &td, Exact::of(b) - &td);
    let cp = Exact::of(g) - &td / n(2);
    let (jy, ky) = lipped_c_y(&hp, &bp, &cp);
    let (jz, kz) = lipped_c_z(&hp, &bp, &cp);
    let a_s_y = &td * &jy * &jy / ky;
    let a_s_z = &td * &jz * &jz / kz;
    (a_s_y.to_f64(), a_s_z.to_f64())
}
