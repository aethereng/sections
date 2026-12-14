//! The Timoshenko shear areas `A_s_y` and `A_s_z` of each kind, in mm². A beam element's shear
//! deformation takes them: its shear stiffness is `G·A_s_y` for a shear force along y (the width
//! `b`) and `G·A_s_z` for one along z (the depth `h`). They are distinct from EN 1993-1-1
//! 6.2.6(3)'s shear areas `A_vy` and `A_vz`, which a design check's shear resistance reads: on an
//! I, `A_s_y` is 5/6 of `A_vy`.
//!
//! The reference is etere's `etere/core/properties_parts/timoshenko_shear.py`. Each area is
//! evaluated exactly from the dims' binary values ([`Exact`], with the circle's and the CHS's pi
//! the reference's 51-digit decimal) and rounded to a double once. Each function returns
//! `(A_s_y, A_s_z)`.

use crate::exact::Exact;
use crate::shape_builders::pi_decimal;

/// A solid `b × h` rectangle: `5/6·b·h` in both planes.
pub fn rectangle(b: f64, h: f64) -> (f64, f64) {
    let n = Exact::int;
    let a_s = (n(5) * Exact::of(b) * Exact::of(h) / n(6)).to_f64();
    (a_s, a_s)
}

/// A solid round bar of diameter `d`: `0.9·A` in both planes, `A = π·d²/4`.
pub fn circle(d: f64) -> (f64, f64) {
    let (dd, n) = (Exact::of(d), Exact::int);
    let a_s = (n(9) * pi_decimal() * &dd * &dd / n(40)).to_f64();
    (a_s, a_s)
}

/// A round tube, outer diameter `d` and wall `t`: `0.5·A` in both planes,
/// `A = π·(d² − (d − 2t)²)/4`.
pub fn chs(d: f64, t: f64) -> (f64, f64) {
    let (dd, n) = (Exact::of(d), Exact::int);
    let di = &dd - n(2) * Exact::of(t);
    let a_s = (pi_decimal() * (&dd * &dd - &di * &di) / n(8)).to_f64();
    (a_s, a_s)
}

/// An I or a plain channel: the flanges `5/6·2·b·t_f` along y, the clear web `(h − 2·t_f)·t_w`
/// along z. A root radius does not enter.
pub fn i_section(h: f64, b: f64, t_w: f64, t_f: f64) -> (f64, f64) {
    let (tfd, n) = (Exact::of(t_f), Exact::int);
    let a_s_y = n(10) * Exact::of(b) * &tfd / n(6);
    let a_s_z = (Exact::of(h) - n(2) * &tfd) * Exact::of(t_w);
    (a_s_y.to_f64(), a_s_z.to_f64())
}

/// A rectangular tube or box, outer `b × h`, wall `t`: the two walls parallel to each shear force,
/// each between the other two, `2·(b − 2t)·t` along y and `2·(h − 2t)·t` along z. A corner radius
/// does not enter.
pub fn rhs(b: f64, h: f64, t: f64) -> (f64, f64) {
    let (td, n) = (Exact::of(t), Exact::int);
    let a_s_y = n(2) * (Exact::of(b) - n(2) * &td) * &td;
    let a_s_z = n(2) * (Exact::of(h) - n(2) * &td) * &td;
    (a_s_y.to_f64(), a_s_z.to_f64())
}

/// A cold-formed lipped channel, wall `t`: the flanges `5/6·2·(b − t)·t` along y, the web `h·t`
/// along z. The lip does not enter.
pub fn cold_formed_c(h: f64, b: f64, t: f64) -> (f64, f64) {
    let (td, n) = (Exact::of(t), Exact::int);
    let a_s_y = n(10) * (Exact::of(b) - &td) * &td / n(6);
    let a_s_z = Exact::of(h) * &td;
    (a_s_y.to_f64(), a_s_z.to_f64())
}
