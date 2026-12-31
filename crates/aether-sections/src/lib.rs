//! Section properties from a section's nominal plate dimensions, for eight kinds of section.
//!
//! - [`shape`]: the shape vocabulary ([`Shape`], eight kinds) and the [`Section`] a builder makes.
//! - [`exact`]: exact rational arithmetic on `f64` inputs, rounded once to the nearest double.
//! - `shape_builders`: the I, rectangle, circle, CHS, RHS and channel builders.
//! - `cold_formed`: the thin-line segments, their composite section and the cold-formed C builder.
//! - `angle`: the plain angle's builder, with its principal axes ([`PrincipalAxes`]).
//! - [`timoshenko`]: the Timoshenko shear areas `A_s_y` and `A_s_z` of each kind, which every
//!   builder fills.
//! - `validity`: whether a shape's dimensions make a section ([`check`]).
//! - `fibre`: a shape's exact area integrals and its fibre moment ([`fibre_moment`]).
//! - `wagner`: Wagner's coefficients about a stated shear centre ([`wagner`]) and a rectangular
//!   hollow section's warping constant ([`rhs_warping`]).
//! - `outline`: the closed loops a host draws a section from ([`outline()`]).
//! - `principal`: a shape and its section on their principal axes, as a beam element takes them.
//!
//! [`build`] and [`build_in`] refuse dimensions that make no section. The builders they call,
//! [`build_i_section`] and the others, take their dimensions as they are.
//!
//! [`check`], [`fibre_moment`], [`wagner`] and [`outline()`] each take one property from a shape
//! and build no [`Section`]: a rolled I outside the catalogue's span, whose torsion constant
//! [`build`] refuses, still has them.
//!
//! Every builder evaluates each property exactly from the binary values of the dimensions and
//! rounds it to a double once, so the result does not depend on the order of the arithmetic or on
//! the platform. Two terms no rational holds are taken in fixed point before that rounding: the
//! exponential sum in a solid rectangle's torsion constant to within `2^-238`, and the square roots
//! of an angle's principal axes and inscribed circle to within `2^-250`. The angle between its legs
//! and those axes is `libm`'s arctangent of two values so rounded. docs/theory.md states every form
//! and its source.
//!
//! "The reference" in these pages is a second implementation, in Python, that evaluates the same
//! forms in 60-digit decimal. It belongs to Etere, a sister project; its values stand in
//! `vectors/`, and `tests/golden.rs` holds every property of every catalogue section and of a
//! parametric set to them, bit for bit. The reference has no angle: `tests/angle.rs` holds its
//! values.

// `!(a < b)` is true when either side is NaN: these comparisons refuse a NaN with the bound.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

pub mod exact;
pub mod shape;
pub mod timoshenko;

mod angle;
mod cold_formed;
mod fibre;
mod outline;
mod principal;
mod shape_builders;
mod validity;
mod wagner;

pub use angle::{ANGLE_R_OUT_OF_SPAN, ANGLE_R_OVER_T, build_l_section};
pub use cold_formed::{
    build_cold_formed_c, build_cold_formed_c_gross_segments, build_cold_formed_c_x_segments,
    cold_formed_c_notional_widths, cold_formed_c_warping_properties, composite_section,
    horizontal_segment, neumaier_sum, vertical_segment,
};
pub use fibre::fibre_moment;
pub use outline::{
    ARC_SEGMENTS, Outline, OutlineProperties, ROUND_SEGMENTS, outline, outline_with,
};
pub use principal::{
    OnPrincipalAxes, Turn, principal_fibre_moment, principal_outline, principal_turn,
    principal_wagner,
};
pub use shape::{GeometryType, PrincipalAxes, Section, Shape};
pub use shape_builders::{
    RHS_BOX_RADIUS, RHS_RADIUS_BELOW_WALL, RHS_RADIUS_NO_FLAT, build_chs, build_circle,
    build_circle_without_torsion, build_i_section, build_rectangle,
    build_rectangle_without_torsion, build_rhs, build_u_section, channel_warping_properties,
    circle_torsion, rectangle_torsion,
};
pub use validity::check;
pub use wagner::{rhs_warping, wagner};

/// The refusal of a cold-formed C whose `h` is not above `t`: its flat web height is not above 0.
pub const COLD_FORMED_C_NO_WEB: &str =
    "a lipped channel with h at or below t has no web: its flat height h - t is not above zero";

/// The span of t_w/t_f over which a rolled I's torsion constant is taken: the least and the
/// greatest ratio, as doubles in mm, over the rolled I sections of the catalogue (`catalogue/` he,
/// ipe, ub, uc and w). The torsion formula states no range of its own.
pub const ROLLED_I_T_W_OVER_T_F: (f64, f64) = (0.5161290322580645, 0.9047619047619048);

/// The span of r/t_f, taken as [`ROLLED_I_T_W_OVER_T_F`] is.
pub const ROLLED_I_R_OVER_T_F: (f64, f64) = (0.10707803992740472, 2.076923076923077);

/// How far past an end of its span a ratio is still taken, as a part of that end. A section at the
/// end itself, `W14X873` for the least r/t_f, has another last digit in its ratio in another unit.
const SPAN_SLACK: f64 = 1e-12;

/// The refusal of a rolled I whose t_w/t_f is outside [`ROLLED_I_T_W_OVER_T_F`], the reference's
/// words.
pub const ROLLED_I_T_W_OUT_OF_SPAN: &str = "a rolled I's t_w/t_f is outside 0.516 to 0.905, the span of the rolled I sections in the section catalogue, over which its torsion constant is taken";

/// The refusal of a rolled I whose r/t_f is outside [`ROLLED_I_R_OVER_T_F`], the reference's words.
pub const ROLLED_I_R_OUT_OF_SPAN: &str = "a rolled I's r/t_f is outside 0.107 to 2.077, the span of the rolled I sections in the section catalogue, over which its torsion constant is taken";

/// The length units a dimension may arrive in, each with its factor to mm.
pub const LENGTH_UNITS: [(&str, f64); 5] = [
    ("mm", 1.0),
    ("cm", 10.0),
    ("m", 1000.0),
    ("in", 25.4),
    ("ft", 304.8),
];

/// The factor that takes a length in `unit` to mm, or the refusal of a unit that is not a length.
pub fn length_to_mm(unit: &str) -> Result<f64, String> {
    LENGTH_UNITS
        .iter()
        .find(|(u, _)| *u == unit)
        .map(|(_, k)| *k)
        .ok_or_else(|| format!("unknown unit {unit:?} for a length"))
}

/// The section `shape` describes, its dimensions in mm, named `id`. Refuses dimensions that make no
/// section ([`check`]), and a shape outside what its constants are taken over: a rolled I whose
/// proportions no rolled section has, and an angle whose root radius is above [`ANGLE_R_OVER_T`].
pub fn build(id: &str, shape: &Shape) -> Result<Section, String> {
    within_reach(shape)?;
    check(shape)?;
    Ok(match *shape {
        Shape::I { h, b, t_w, t_f, r } => build_i_section(id, h, b, t_w, t_f, r),
        Shape::Rect { b, h } => build_rectangle(id, b, h),
        Shape::Circle { d } => build_circle(id, d),
        Shape::Chs { d, t } => build_chs(id, d, t),
        Shape::Rhs {
            b,
            h,
            t,
            r,
            built_up,
        } => build_rhs(id, b, h, t, r, built_up),
        Shape::U { h, b, t_w, t_f } => build_u_section(id, h, b, t_w, t_f),
        Shape::C { h, b, t, g } => build_cold_formed_c(id, h, b, t, g),
        Shape::L { h, b, t, r } => build_l_section(id, h, b, t, r),
    })
}

/// What [`build`] refuses ahead of [`check`], in the reference's words where it has the kind.
fn within_reach(shape: &Shape) -> Result<(), String> {
    match *shape {
        Shape::I { t_w, t_f, r, .. } => rolled_i_span(t_w, t_f, r),
        Shape::Rhs {
            b,
            h,
            t,
            r,
            built_up,
        } => tube_radius(b, h, t, r, built_up),
        Shape::C { h, t, .. } if !(h > t) => Err(COLD_FORMED_C_NO_WEB.to_string()),
        Shape::L { t, r, .. } if r != 0.0 && !(r / t <= ANGLE_R_OVER_T * (1.0 + SPAN_SLACK)) => {
            Err(ANGLE_R_OUT_OF_SPAN.to_string())
        }
        _ => Ok(()),
    }
}

/// [`build`] for a shape whose dimensions are in `unit`: each length is taken to mm by one
/// multiplication first, as the reference converts it.
pub fn build_in(id: &str, shape: &Shape, unit: &str) -> Result<Section, String> {
    build(id, &shape.scaled(length_to_mm(unit)?))
}

/// The reference's refusal of a rolled I (r not 0) whose t_w/t_f or r/t_f, each divided as a
/// double, lies outside the catalogue's span, in the words of the first ratio that is out. A NaN
/// ratio is outside; a welded I (r = 0) is not read.
fn rolled_i_span(t_w: f64, t_f: f64, r: f64) -> Result<(), String> {
    if r == 0.0 {
        return Ok(());
    }
    for ((lo, hi), ratio, words) in [
        (ROLLED_I_T_W_OVER_T_F, t_w / t_f, ROLLED_I_T_W_OUT_OF_SPAN),
        (ROLLED_I_R_OVER_T_F, r / t_f, ROLLED_I_R_OUT_OF_SPAN),
    ] {
        if !(lo * (1.0 - SPAN_SLACK)..=hi * (1.0 + SPAN_SLACK)).contains(&ratio) {
            return Err(words.to_string());
        }
    }
    Ok(())
}

/// The reference's refusals of a tube radius: a box takes none, and a tube states none (sharp
/// corners) or one at least its wall that leaves a flat on each wall.
fn tube_radius(b: f64, h: f64, t: f64, r: f64, built_up: bool) -> Result<(), String> {
    if built_up {
        if r != 0.0 {
            return Err(RHS_BOX_RADIUS.to_string());
        }
    } else if r != 0.0 {
        if r < t {
            return Err(RHS_RADIUS_BELOW_WALL.to_string());
        }
        // the lesser of the two, or NaN where either is: a NaN dimension refuses
        let least = if b.is_nan() || h.is_nan() || h < b {
            h
        } else {
            b
        };
        let least = if b.is_nan() { b } else { least };
        if !(2.0 * r < least) {
            return Err(RHS_RADIUS_NO_FLAT.to_string());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
