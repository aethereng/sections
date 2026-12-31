//! Whether a shape's dimensions make a section: every length above zero, a wall that leaves a void
//! short of its opposite wall, a fillet or a corner radius that leaves a flat beside it, and a lip
//! longer than its wall. [`crate::build`], [`crate::fibre_moment`], [`crate::wagner`] and
//! [`crate::outline()`] call it first.

use crate::shape::Shape;
use crate::shape_builders::RHS_BOX_RADIUS;

/// `Ok` where `shape`'s dimensions make a section, or the refusal of the first dimension that does
/// not, in words that name it.
pub fn check(shape: &Shape) -> Result<(), String> {
    match *shape {
        Shape::Rect { b, h } => above_zero(&[("b", b), ("h", h)]),
        Shape::Circle { d } => above_zero(&[("d", d)]),
        Shape::Chs { d, t } => {
            above_zero(&[("d", d), ("t", t)])?;
            below("twice its wall t", 2.0 * t, "its diameter d", d)
        }
        Shape::I { h, b, t_w, t_f, r } => {
            above_zero(&[("h", h), ("b", b), ("t_w", t_w), ("t_f", t_f)])?;
            radius(r)?;
            below(
                "its web t_w plus two radii r",
                t_w + 2.0 * r,
                "its flange width b",
                b,
            )?;
            below(
                "two flanges t_f plus two radii r",
                2.0 * (t_f + r),
                "its depth h",
                h,
            )
        }
        Shape::Rhs {
            b,
            h,
            t,
            r,
            built_up,
        } => tube(b, h, t, r, built_up),
        Shape::U { h, b, t_w, t_f } => {
            above_zero(&[("h", h), ("b", b), ("t_w", t_w), ("t_f", t_f)])?;
            below("its web t_w", t_w, "its flange width b", b)?;
            below("two flanges t_f", 2.0 * t_f, "its depth h", h)
        }
        Shape::C { h, b, t, g } => {
            above_zero(&[("h", h), ("b", b), ("t", t), ("g", g)])?;
            below("twice its wall t", 2.0 * t, "its flange width b", b)?;
            below("its wall t", t, "its lip g", g)?;
            below("two lips g", 2.0 * g, "its depth h", h)
        }
        Shape::L { h, b, t, r } => {
            above_zero(&[("h", h), ("b", b), ("t", t)])?;
            radius(r)?;
            below("its thickness t plus its radius r", t + r, "its leg h", h)?;
            below("its thickness t plus its radius r", t + r, "its leg b", b)
        }
    }
}

/// A rectangular hollow section's walls and corners: the walls leave a void, and a corner radius
/// is at least the wall and leaves a flat on each wall. A box takes no radius.
fn tube(b: f64, h: f64, t: f64, r: f64, built_up: bool) -> Result<(), String> {
    above_zero(&[("b", b), ("h", h), ("t", t)])?;
    below("twice its wall t", 2.0 * t, "its width b", b)?;
    below("twice its wall t", 2.0 * t, "its depth h", h)?;
    radius(r)?;
    if r > 0.0 {
        if built_up {
            return Err(RHS_BOX_RADIUS.to_string());
        }
        if r < t {
            return Err(format!(
                "its outside corner radius r {r} is below its wall t {t}, which leaves the inside corner a negative radius"
            ));
        }
        below("twice its corner radius r", 2.0 * r, "its width b", b)?;
        below("twice its corner radius r", 2.0 * r, "its depth h", h)?;
    }
    Ok(())
}

/// The first of `named` that is not a finite length above 0, refused by its name.
fn above_zero(named: &[(&str, f64)]) -> Result<(), String> {
    for (name, v) in named {
        if !v.is_finite() || *v <= 0.0 {
            return Err(format!(
                "its {name} is {v}, and a length needs to be above 0"
            ));
        }
    }
    Ok(())
}

/// A point given from the centroid: both its coordinates finite.
pub(crate) fn a_point(what: &str, at: [f64; 2]) -> Result<(), String> {
    match at.iter().all(|v| v.is_finite()) {
        true => Ok(()),
        false => Err(format!(
            "the {what} [{}, {}] needs two finite coordinates",
            at[0], at[1]
        )),
    }
}

/// `what` (`v`) strictly below `limit_what` (`limit`); NaN is not below.
fn below(what: &str, v: f64, limit_what: &str, limit: f64) -> Result<(), String> {
    if v < limit {
        Ok(())
    } else {
        Err(format!("{what} {v} is not below {limit_what} {limit}"))
    }
}

/// A radius: finite and not below 0 (0 is a sharp corner).
fn radius(r: f64) -> Result<(), String> {
    if !r.is_finite() || r < 0.0 {
        Err(format!("its r is {r}, and a radius cannot be below 0"))
    } else {
        Ok(())
    }
}
