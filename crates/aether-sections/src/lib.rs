//! Section properties from a section's nominal plate dimensions, for seven kinds of section.
//!
//! - [`shape`]: the shape vocabulary ([`Shape`], seven kinds) and the [`Section`] a builder makes.
//! - [`exact`]: exact rational arithmetic on `f64` inputs, rounded once to the nearest double.
//! - `shape_builders`: the I, rectangle, circle, CHS, RHS and channel builders.
//! - `cold_formed`: the thin-line segments, their composite section and the cold-formed C builder.
//!
//! Every builder evaluates each property exactly from the binary values of the dimensions and
//! rounds it to a double once, so the result does not depend on the order of the arithmetic or on
//! the platform. The reference implementation is the Python section builder of etere
//! (`etere/core/properties_parts/`), which evaluates in 60-digit decimal; `tests/golden.rs` holds
//! every property of every catalogue section and of a parametric set to it, bit for bit.

// `!(a < b)` is true when either side is NaN: these comparisons refuse a NaN with the bound.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

pub mod exact;
pub mod shape;

mod cold_formed;
mod shape_builders;

pub use cold_formed::{
    build_cold_formed_c, build_cold_formed_c_gross_segments, build_cold_formed_c_x_segments,
    cold_formed_c_notional_widths, cold_formed_c_warping_properties, composite_section,
    horizontal_segment, neumaier_sum, vertical_segment,
};
pub use shape::{GeometryType, Section, Shape};
pub use shape_builders::{
    RHS_BOX_RADIUS, RHS_RADIUS_BELOW_WALL, RHS_RADIUS_NO_FLAT, build_chs, build_circle,
    build_i_section, build_rectangle, build_rhs, build_u_section, channel_warping_properties,
};

/// The refusal of a cold-formed C whose `h` is not above `t`: its flat web height is not above 0.
pub const COLD_FORMED_C_NO_WEB: &str =
    "a lipped channel with h at or below t has no web: its flat height h - t is not above zero";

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

/// The section `shape` describes, its dimensions in mm, named `id`. Refuses, in the reference's
/// words, a tube radius the tube cannot take and a cold-formed C with no web.
pub fn build(id: &str, shape: &Shape) -> Result<Section, String> {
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
        } => {
            tube_radius(b, h, t, r, built_up)?;
            build_rhs(id, b, h, t, r, built_up)
        }
        Shape::U { h, b, t_w, t_f } => build_u_section(id, h, b, t_w, t_f),
        Shape::C { h, b, t, g } => {
            if !(h > t) {
                return Err(COLD_FORMED_C_NO_WEB.to_string());
            }
            build_cold_formed_c(id, h, b, t, g)
        }
    })
}

/// [`build`] for a shape whose dimensions are in `unit`: each length is taken to mm by one
/// multiplication first, as the reference converts it.
pub fn build_in(id: &str, shape: &Shape, unit: &str) -> Result<Section, String> {
    build(id, &shape.scaled(length_to_mm(unit)?))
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
        let least = if b.is_nan() || h.is_nan() || h < b { h } else { b };
        let least = if b.is_nan() { b } else { least };
        if !(2.0 * r < least) {
            return Err(RHS_RADIUS_NO_FLAT.to_string());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
