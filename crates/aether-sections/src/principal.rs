//! A shape and its section on their principal axes, as a beam element takes them that has two second
//! moments and no product of inertia: local y the shape's own y, and for an angle its major axis u;
//! local z the shape's own z, and for an angle its minor axis v.
//!
//! Every kind but the angle has its own axes for principal ones, and each call here gives it what
//! the call on its own axes gives, bit for bit. An angle's lie turned from its legs ([`Turn`]).

use crate::angle::turn_of;
use crate::fibre::{Area, fibre_moment};
use crate::outline::{Outline, outline};
use crate::shape::{Section, Shape};
use crate::validity::check;
use crate::wagner::wagner;

/// The turn from a shape's own axes to its principal ones, turning y towards z: its cosine and its
/// sine, each rounded once from its exact value.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Turn {
    pub cos: f64,
    pub sin: f64,
}

impl Turn {
    /// The turn of every kind but the angle.
    pub const NONE: Turn = Turn { cos: 1.0, sin: 0.0 };

    /// The point (or vector) `[y, z]` of the shape's own axes in the principal ones.
    pub fn to_principal(&self, [y, z]: [f64; 2]) -> [f64; 2] {
        [self.cos * y + self.sin * z, self.cos * z - self.sin * y]
    }

    /// The point (or vector) of the principal axes in the shape's own `[y, z]`.
    pub fn to_shape(&self, [u, v]: [f64; 2]) -> [f64; 2] {
        [self.cos * u - self.sin * v, self.sin * u + self.cos * v]
    }
}

/// The turn from `shape`'s own axes to its principal ones. It builds no section, so an angle whose
/// torsion constant [`crate::build`] refuses still has it. Refuses a shape [`check`] refuses, in its
/// words.
pub fn principal_turn(shape: &Shape) -> Result<Turn, String> {
    check(shape)?;
    Ok(match shape {
        Shape::L { .. } => turn_of(&Area::of(shape)),
        _ => Turn::NONE,
    })
}

/// [`outline()`] on the principal axes.
pub fn principal_outline(shape: &Shape) -> Result<Outline, String> {
    let mut drawn = outline(shape)?;
    if let Shape::L { .. } = shape {
        let turn = principal_turn(shape)?;
        for p in &mut drawn.outer {
            *p = turn.to_principal(*p);
        }
    }
    Ok(drawn)
}

/// [`fibre_moment`] about the pole given on the principal axes.
pub fn principal_fibre_moment(shape: &Shape, pole: [f64; 2]) -> Result<f64, String> {
    match shape {
        Shape::L { .. } => fibre_moment(shape, principal_turn(shape)?.to_shape(pole)),
        _ => fibre_moment(shape, pole),
    }
}

/// [`wagner`]'s pair about the shear centre, both on the principal axes.
pub fn principal_wagner(shape: &Shape, shear_centre: [f64; 2]) -> Result<[f64; 2], String> {
    match shape {
        Shape::L { .. } => {
            let turn = principal_turn(shape)?;
            Ok(turn.to_principal(wagner(shape, turn.to_shape(shear_centre))?))
        }
        _ => wagner(shape, shear_centre),
    }
}

/// What a beam element on the principal axes takes of a section beside its area and its torsion and
/// warping constants, in mm⁴, mm² and mm.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OnPrincipalAxes {
    /// Second moment of area about local y: an angle's `I_u`, any other kind's `I_y`.
    pub i_y: f64,
    /// Second moment of area about local z: an angle's `I_v`, any other kind's `I_z`.
    pub i_z: f64,
    /// Timoshenko shear area for a shear force along local y.
    pub a_s_y: f64,
    /// Timoshenko shear area for a shear force along local z.
    pub a_s_z: f64,
    /// The shear centre from the centroid, `[y, z]`; `None` for a kind symmetric about both axes.
    pub shear_centre: Option<[f64; 2]>,
}

impl Section {
    /// The section's values on its principal axes.
    pub fn on_principal_axes(&self) -> OnPrincipalAxes {
        let towards = |offset: Option<f64>| offset.map_or(0.0, |o| -o);
        let shear_centre = (self.y_o.is_some() || self.z_o.is_some())
            .then(|| [towards(self.y_o), towards(self.z_o)]);
        match &self.axes {
            Some(p) => OnPrincipalAxes {
                i_y: p.i_u,
                i_z: p.i_v,
                a_s_y: p.a_s_u,
                a_s_z: p.a_s_v,
                shear_centre: shear_centre.map(|s| p.turn.to_principal(s)),
            },
            None => OnPrincipalAxes {
                i_y: self.i_y,
                i_z: self.i_z,
                a_s_y: self.a_s_y,
                a_s_z: self.a_s_z,
                shear_centre,
            },
        }
    }
}
