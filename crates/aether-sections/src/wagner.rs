//! What a shape gives a buckling solve beyond its area and second moments: Wagner's coefficients
//! about a stated shear centre, and the warping constant of a rectangular hollow section.
//!
//! Every kind but the angle is symmetric about its y axis (z = 0 through the centroid), so its shear
//! centre lies on that axis: `z0 = 0`, and `beta_z` about it is 0. An angle has neither axis. y runs
//! along the flange width `b` and z along the depth `h`, as in [`crate::fibre_moment`].

use crate::exact::Exact;
use crate::fibre::Area;
use crate::shape::Shape;
use crate::validity::{a_point, check};

/// `shape`'s Wagner coefficients `[beta_y, beta_z]` about the shear centre `[y0, z0]` from its
/// centroid: `beta_y = ∫ y (y² + z²) dA / I_z − 2 y0` and `beta_z = ∫ z (y² + z²) dA / I_y − 2 z0`,
/// the integrals about the centroid, `I_z = ∫ y² dA` and `I_y = ∫ z² dA`, in the shape's own length
/// unit. Exact, each rounded once. The shear centre is the caller's: this reads none, and a section's is
/// `[-y_o, -z_o]`, 0 where it states no such offset. Refuses a shape [`check`] refuses, in its words, and a
/// shear centre that is not finite.
///
/// An angle has a product of inertia `I_yz`, so a moment about one of these axes stresses it along
/// both, and its coefficients are the vector `J⁻¹ ∫ (y, z) (y² + z²) dA − 2 (y0, z0)`,
/// `J = ∫ (y, z) ⊗ (y, z) dA`: the form above on any axes where `I_yz` is 0. A vector turns with the
/// axes, so [`crate::principal_wagner`] gives the pair about the principal axes, where each
/// is the form above.
pub fn wagner(shape: &Shape, shear_centre: [f64; 2]) -> Result<[f64; 2], String> {
    check(shape)?;
    a_point("shear centre", shear_centre)?;
    let area = Area::of(shape);
    let centroid = [Exact::int(0), Exact::int(0)];
    let [y0, z0] = shear_centre.map(Exact::of);
    let two = Exact::int(2);
    let [by, bz] = if matches!(shape, Shape::L { .. }) {
        angle_ratios(&area)
    } else {
        // each integral held at one scale, which a ratio of two cancels
        let i = |m, k| area.about(&centroid, m, k).scaled();
        [(i(3, 0) + i(1, 2)) / i(2, 0), (i(0, 3) + i(2, 1)) / i(0, 2)]
    };
    let (beta_y, beta_z) = (by - &two * y0, bz - two * z0);
    Ok([beta_y.to_f64(), beta_z.to_f64()])
}

/// An angle's `J⁻¹ ∫ (y, z) (y² + z²) dA` about its centroid: the third moments are held times A³ and
/// the second times A², so a ratio of theirs is held times A.
fn angle_ratios(area: &Area) -> [Exact; 2] {
    let i = area.raised(&[Exact::int(0), Exact::int(0)], 3);
    let along_y = i.times_area(3, 0) + i.times_area(1, 2);
    let along_z = i.times_area(0, 3) + i.times_area(2, 1);
    let (i_z, i_y, i_yz) = (i.times_area(2, 0), i.times_area(0, 2), i.times_area(1, 1));
    let det = (&i_z * &i_y - &i_yz * &i_yz) * &i.area;
    [
        (&along_y * &i_y - &along_z * &i_yz) / &det,
        (&along_z * &i_z - &along_y * &i_yz) / &det,
    ]
}

/// The warping constant of a rectangular hollow section of outer width `b`, outer depth `h` and wall
/// `t`, about its centre, from Bredt's shear flow on its sharp mid-line of width `bm = b − t` and
/// depth `hm = h − t`: each corner warps by `bm hm (bm − hm) / (4 (bm + hm))` per unit twist rate,
/// linearly along each wall, so `I_w = t bm² hm² (bm − hm)² / (24 (bm + hm))`. A corner radius does
/// not enter, as it does not enter the shear areas. A square tube does not warp. Exact, rounded
/// once.
pub fn rhs_warping(b: f64, h: f64, t: f64) -> f64 {
    let (b, h, t) = (Exact::of(b), Exact::of(h), Exact::of(t));
    let (bm, hm) = (&b - &t, &h - &t);
    let skew = &bm - &hm;
    let num = t * &bm * &bm * &hm * &hm * &skew * &skew;
    (num / (Exact::int(24) * (bm + hm))).to_f64()
}
