//! A shape's outline: closed loops of points in the section's plane, y to the right along the flange
//! width `b` and z up along the depth `h`, with the area's centroid at the origin. A host draws a
//! section from it, and clips a polygon by it. An angle's is on the axes along its legs, turned from
//! its principal axes by the angle its builder gives ([`crate::PrincipalAxes`]).
//!
//! An outer loop runs counter-clockwise, a hole clockwise, so [`Outline::properties`] sums the loops
//! with no case for a hole. An arc is a polyline whose points lie on the true arc, and a round loop a
//! regular polygon inscribed in the true circle, so a polygon's area and second moments differ from
//! the true shape's by what those chords cut off: the exact integrals are [`crate::fibre_moment`]'s
//! and the builders'. A point's sine and cosine are rust-lang's `libm`, at the version this crate's
//! `Cargo.toml` pins, so every platform and the WebAssembly build give the same bits.

use crate::fibre::Area;
use crate::shape::Shape;
use crate::validity::check;
use std::f64::consts::{FRAC_PI_2, TAU};

/// Chords in a full circle: a `circle`, and each loop of a `chs`.
pub const ROUND_SEGMENTS: usize = 24;
/// Chords in a quarter circle: a fillet or a rounded corner.
pub const ARC_SEGMENTS: usize = 3;

/// A shape's loops: `[y, z]` points about the centroid, each loop closed by its last point joining
/// its first.
#[derive(Debug, Clone, PartialEq)]
pub struct Outline {
    /// Counter-clockwise.
    pub outer: Vec<[f64; 2]>,
    /// Each clockwise.
    pub holes: Vec<Vec<[f64; 2]>>,
}

/// The integrals over an outline's polygon, in doubles, with no mesh.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OutlineProperties {
    pub area: f64,
    /// `[y, z]` of the area's centroid.
    pub centroid: [f64; 2],
    /// Second moment about the centroidal axis along y: the integral of z squared.
    pub iy: f64,
    /// Second moment about the centroidal axis along z: the integral of y squared.
    pub iz: f64,
    /// The centroidal product: the integral of y times z.
    pub iyz: f64,
}

impl Outline {
    /// Green's theorem over every loop. A hole's clockwise run subtracts it.
    pub fn properties(&self) -> OutlineProperties {
        let (mut a, mut sy, mut sz, mut syy, mut szz, mut syz) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
        for points in std::iter::once(&self.outer).chain(&self.holes) {
            for (i, p) in points.iter().enumerate() {
                let q = points[(i + 1) % points.len()];
                let [y0, z0] = *p;
                let [y1, z1] = q;
                let c = y0 * z1 - y1 * z0;
                a += c;
                sy += (y0 + y1) * c;
                sz += (z0 + z1) * c;
                syy += (y0 * y0 + y0 * y1 + y1 * y1) * c;
                szz += (z0 * z0 + z0 * z1 + z1 * z1) * c;
                syz += (y0 * z1 + 2.0 * y0 * z0 + 2.0 * y1 * z1 + y1 * z0) * c;
            }
        }
        let area = a / 2.0;
        let centroid = [sy / 6.0 / area, sz / 6.0 / area];
        OutlineProperties {
            area,
            centroid,
            iy: szz / 12.0 - area * centroid[1] * centroid[1],
            iz: syy / 12.0 - area * centroid[0] * centroid[0],
            iyz: syz / 24.0 - area * centroid[0] * centroid[1],
        }
    }
}

/// `shape`'s outline at [`ROUND_SEGMENTS`] chords per circle and [`ARC_SEGMENTS`] per quarter
/// circle. Refuses a shape [`check`] refuses, in its words.
pub fn outline(shape: &Shape) -> Result<Outline, String> {
    outline_with(shape, ROUND_SEGMENTS, ARC_SEGMENTS)
}

/// [`outline`] at `round` chords per circle and `arc` chords per quarter circle.
pub fn outline_with(shape: &Shape, round: usize, arc: usize) -> Result<Outline, String> {
    check(shape)?;
    Ok(match *shape {
        Shape::Rect { b, h } => Outline {
            outer: rounded_rectangle(b, h, 0.0, arc),
            holes: vec![],
        },
        Shape::Circle { d } => Outline {
            outer: circle(d / 2.0, round),
            holes: vec![],
        },
        Shape::Chs { d, t } => Outline {
            outer: circle(d / 2.0, round),
            holes: vec![reversed(circle(d / 2.0 - t, round))],
        },
        Shape::I { h, b, t_w, t_f, r } => Outline {
            outer: i_loop(h, b, t_w, t_f, r, arc),
            holes: vec![],
        },
        Shape::Rhs { b, h, t, r, .. } => {
            let inside = if r > 0.0 { r - t } else { 0.0 };
            let hole = rounded_rectangle(b - 2.0 * t, h - 2.0 * t, inside, arc);
            Outline {
                outer: rounded_rectangle(b, h, r, arc),
                holes: vec![reversed(hole)],
            }
        }
        Shape::U { h, b, t_w, t_f } => about_centroid_y(Outline {
            outer: u_loop(h, b, t_w, t_f),
            holes: vec![],
        }),
        Shape::C { h, b, t, g } => about_centroid_y(Outline {
            outer: c_loop(h, b, t, g),
            holes: vec![],
        }),
        Shape::L { h, b, t, r } => {
            // the true shape's centroid, so a point on the fillet's arc is on the true arc: the
            // polygon's own lies off it by what the chords cut off
            let area = Area::of(shape);
            let [yc, zc] = area.centroid().each_ref().map(|c| c.to_f64());
            let mut outer = l_loop(h, b, t, r, arc);
            for p in &mut outer {
                *p = [p[0] - yc, p[1] - zc];
            }
            Outline {
                outer,
                holes: vec![],
            }
        }
    })
}

/// A circle of `radius` about the origin, counter-clockwise, its first point on +y.
fn circle(radius: f64, chords: usize) -> Vec<[f64; 2]> {
    (0..chords)
        .map(|k| {
            let angle = TAU * k as f64 / chords as f64;
            [radius * libm::cos(angle), radius * libm::sin(angle)]
        })
        .collect()
}

fn reversed(mut points: Vec<[f64; 2]>) -> Vec<[f64; 2]> {
    points.reverse();
    points
}

/// Add the corner at `at` between a run along `run_in` and a run along `run_out`, both axis-aligned
/// unit vectors: the point itself where `r` is 0, and otherwise the quarter arc of radius `r`
/// tangent to both runs, whichever way the corner turns.
fn corner(
    out: &mut Vec<[f64; 2]>,
    at: [f64; 2],
    run_in: [f64; 2],
    run_out: [f64; 2],
    r: f64,
    arc: usize,
) {
    if r == 0.0 {
        out.push(at);
        return;
    }
    let centre = [
        at[0] + r * (run_out[0] - run_in[0]),
        at[1] + r * (run_out[1] - run_in[1]),
    ];
    out.push([at[0] - r * run_in[0], at[1] - r * run_in[1]]);
    for k in 1..arc {
        let angle = FRAC_PI_2 * k as f64 / arc as f64;
        let (s, c) = (libm::sin(angle), libm::cos(angle));
        out.push([
            centre[0] + r * (s * run_in[0] - c * run_out[0]),
            centre[1] + r * (s * run_in[1] - c * run_out[1]),
        ]);
    }
    out.push([at[0] + r * run_out[0], at[1] + r * run_out[1]]);
}

const PLUS_Y: [f64; 2] = [1.0, 0.0];
const MINUS_Y: [f64; 2] = [-1.0, 0.0];
const PLUS_Z: [f64; 2] = [0.0, 1.0];
const MINUS_Z: [f64; 2] = [0.0, -1.0];

/// A `b` by `h` rectangle about the origin with corners of radius `r`, counter-clockwise.
fn rounded_rectangle(b: f64, h: f64, r: f64, arc: usize) -> Vec<[f64; 2]> {
    let (y, z) = (b / 2.0, h / 2.0);
    let mut out = Vec::new();
    corner(&mut out, [y, -z], PLUS_Y, PLUS_Z, r, arc);
    corner(&mut out, [y, z], PLUS_Z, MINUS_Y, r, arc);
    corner(&mut out, [-y, z], MINUS_Y, MINUS_Z, r, arc);
    corner(&mut out, [-y, -z], MINUS_Z, PLUS_Y, r, arc);
    out
}

/// A bisymmetric I about the origin, counter-clockwise from its lower right flange tip.
fn i_loop(h: f64, b: f64, t_w: f64, t_f: f64, r: f64, arc: usize) -> Vec<[f64; 2]> {
    let (tip, face, web, inner) = (b / 2.0, h / 2.0, t_w / 2.0, h / 2.0 - t_f);
    let mut out = vec![[tip, -face], [tip, -inner]];
    corner(&mut out, [web, -inner], MINUS_Y, PLUS_Z, r, arc);
    corner(&mut out, [web, inner], PLUS_Z, PLUS_Y, r, arc);
    out.extend([[tip, inner], [tip, face], [-tip, face], [-tip, inner]]);
    corner(&mut out, [-web, inner], PLUS_Y, MINUS_Z, r, arc);
    corner(&mut out, [-web, -inner], MINUS_Z, MINUS_Y, r, arc);
    out.extend([[-tip, -inner], [-tip, -face]]);
    out
}

/// A plain channel, its web's back on y = 0, counter-clockwise.
fn u_loop(h: f64, b: f64, t_w: f64, t_f: f64) -> Vec<[f64; 2]> {
    let (face, inner) = (h / 2.0, h / 2.0 - t_f);
    vec![
        [0.0, -face],
        [b, -face],
        [b, -inner],
        [t_w, -inner],
        [t_w, inner],
        [b, inner],
        [b, face],
        [0.0, face],
    ]
}

/// A lipped channel, its web's back on y = 0, counter-clockwise. A lip's free end lies `g` from the
/// flange's outer face.
fn c_loop(h: f64, b: f64, t: f64, g: f64) -> Vec<[f64; 2]> {
    let face = h / 2.0;
    vec![
        [0.0, -face],
        [b, -face],
        [b, -face + g],
        [b - t, -face + g],
        [b - t, -face + t],
        [t, -face + t],
        [t, face - t],
        [b - t, face - t],
        [b - t, face - g],
        [b, face - g],
        [b, face],
        [0.0, face],
    ]
}

/// A plain angle, its corner's outside on the origin, counter-clockwise: the leg `b` along y, the
/// leg `h` along z, and the root fillet between them.
fn l_loop(h: f64, b: f64, t: f64, r: f64, arc: usize) -> Vec<[f64; 2]> {
    let mut out = vec![[0.0, 0.0], [b, 0.0], [b, t]];
    corner(&mut out, [t, t], MINUS_Y, PLUS_Z, r, arc);
    out.extend([[t, h], [0.0, h]]);
    out
}

/// `shape` moved along y to put its polygon's centroid on the origin. A channel is symmetric about
/// z = 0, so it has nothing to move along z.
fn about_centroid_y(mut shape: Outline) -> Outline {
    let y = shape.properties().centroid[0];
    for p in shape
        .outer
        .iter_mut()
        .chain(shape.holes.iter_mut().flatten())
    {
        p[0] -= y;
    }
    shape
}
