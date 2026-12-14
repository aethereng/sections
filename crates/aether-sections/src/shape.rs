//! The shape vocabulary: the seven kinds of section, each with its plate dimensions, and the
//! section a builder makes of one. Lengths are in mm here; [`crate::length_to_mm`] converts the
//! units a dimension may arrive in.

use serde::{Deserialize, Serialize};

/// A section's kind and its nominal plate dimensions (mm). The `kind` tags and the field names are
/// the ones a request carries, so a shape reads from and writes to JSON as `{"kind": "i", ...}`.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Shape {
    /// A doubly symmetric I: depth `h`, flange width `b`, web `t_w`, flange `t_f`, root fillet
    /// radius `r` (0 for a welded plate I).
    I {
        h: f64,
        b: f64,
        t_w: f64,
        t_f: f64,
        #[serde(default)]
        r: f64,
    },
    /// A solid rectangle: width `b`, depth `h`.
    Rect { b: f64, h: f64 },
    /// A solid round bar of diameter `d`.
    Circle { d: f64 },
    /// A circular hollow section: outer diameter `d`, wall `t`.
    Chs { d: f64, t: f64 },
    /// A rectangular hollow section: outer width `b`, outer depth `h`, wall `t`, outside corner
    /// radius `r` (0 for sharp corners), and `box`: built up of plates, sharp corners only.
    Rhs {
        b: f64,
        h: f64,
        t: f64,
        #[serde(default)]
        r: f64,
        #[serde(default, rename = "box")]
        built_up: bool,
    },
    /// A plain channel: depth `h`, flange width `b`, web `t_w`, flange `t_f`. The web occupies
    /// x in `[0, t_w]` and both flanges span x in `[0, b]`.
    U { h: f64, b: f64, t_w: f64, t_f: f64 },
    /// A cold-formed lipped channel, symmetric top and bottom: depth `h`, flange width `b`, wall
    /// `t`, lip length `g`.
    C { h: f64, b: f64, t: f64, g: f64 },
}

impl Shape {
    /// The kind's tag: `i`, `rect`, `circle`, `chs`, `rhs`, `u` or `c`.
    pub fn kind(&self) -> &'static str {
        match self {
            Shape::I { .. } => "i",
            Shape::Rect { .. } => "rect",
            Shape::Circle { .. } => "circle",
            Shape::Chs { .. } => "chs",
            Shape::Rhs { .. } => "rhs",
            Shape::U { .. } => "u",
            Shape::C { .. } => "c",
        }
    }

    /// The same shape with every length multiplied by `k`, one multiplication each.
    pub fn scaled(&self, k: f64) -> Shape {
        match *self {
            Shape::I { h, b, t_w, t_f, r } => Shape::I {
                h: h * k,
                b: b * k,
                t_w: t_w * k,
                t_f: t_f * k,
                r: r * k,
            },
            Shape::Rect { b, h } => Shape::Rect { b: b * k, h: h * k },
            Shape::Circle { d } => Shape::Circle { d: d * k },
            Shape::Chs { d, t } => Shape::Chs { d: d * k, t: t * k },
            Shape::Rhs {
                b,
                h,
                t,
                r,
                built_up,
            } => Shape::Rhs {
                b: b * k,
                h: h * k,
                t: t * k,
                r: r * k,
                built_up,
            },
            Shape::U { h, b, t_w, t_f } => Shape::U {
                h: h * k,
                b: b * k,
                t_w: t_w * k,
                t_f: t_f * k,
            },
            Shape::C { h, b, t, g } => Shape::C {
                h: h * k,
                b: b * k,
                t: t * k,
                g: g * k,
            },
        }
    }
}

/// How a section's walls are arranged, the property a design check routes by.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GeometryType {
    /// An I.
    OpenThinWalled,
    /// A circular or rectangular hollow section.
    ClosedHollow,
    /// A solid rectangle or round bar.
    Solid,
    /// A plain channel: mono-symmetric, its shear centre off its centroid.
    Channel,
    /// A cold-formed lipped channel.
    ColdFormedC,
}

impl GeometryType {
    pub fn as_str(self) -> &'static str {
        match self {
            GeometryType::OpenThinWalled => "open_thin_walled",
            GeometryType::ClosedHollow => "closed_hollow",
            GeometryType::Solid => "solid",
            GeometryType::Channel => "channel",
            GeometryType::ColdFormedC => "cold_formed_c",
        }
    }
}

/// A section's properties, in mm, mm², mm³, mm⁴ and mm⁶. `None`: the kind does not have the
/// property. The cold-formed C holds its gross A, I_y, I_z and W_el_y in `a`, `i_y`, `i_z` and
/// `w_el_y`, and 0.0 in the three moduli it does not compute.
#[derive(Clone, Debug)]
pub struct Section {
    pub id: String,
    pub geometry_type: GeometryType,
    pub shape: Shape,
    pub a: f64,
    pub i_y: f64,
    pub i_z: f64,
    pub w_el_y: f64,
    pub w_el_z: f64,
    pub w_pl_y: f64,
    pub w_pl_z: f64,
    /// St-Venant torsion constant.
    pub i_t: Option<f64>,
    /// Warping constant (I, channel, cold-formed C).
    pub i_w: Option<f64>,
    /// Web shear area h_w·t_w (I, channel).
    pub a_vz: Option<f64>,
    /// Flange shear area 2·b·t_f (I, channel).
    pub a_vy: Option<f64>,
    /// Web area by the overall depth, h·t_w (I, channel).
    pub a_w: Option<f64>,
    /// Distance from the centroid to the shear centre (channel, cold-formed C).
    pub y_o: Option<f64>,
    /// Timoshenko shear area for a shear force along y, the area a beam element's shear
    /// deformation takes (shear stiffness `G·A_s_y`); every kind ([`crate::timoshenko`]). Distinct
    /// from EN 1993-1-1 6.2.6(3)'s `a_vy`, which a check's shear resistance reads.
    pub a_s_y: f64,
    /// Timoshenko shear area for a shear force along z (shear stiffness `G·A_s_z`); every kind.
    /// Distinct from EN 1993-1-1 6.2.6(3)'s `a_vz`.
    pub a_s_z: f64,
}

impl Section {
    /// The properties this kind has, by the names the reference writes them under, in its order,
    /// then the Timoshenko shear areas `A_s_y` and `A_s_z`, which every kind has.
    pub fn named(&self) -> Vec<(&'static str, f64)> {
        let cold = self.geometry_type == GeometryType::ColdFormedC;
        let mut out = if cold {
            vec![
                ("A_gross", self.a),
                ("I_y_gross", self.i_y),
                ("I_z_gross", self.i_z),
                ("W_el_y_gross", self.w_el_y),
            ]
        } else {
            vec![
                ("A", self.a),
                ("I_y", self.i_y),
                ("I_z", self.i_z),
                ("W_el_y", self.w_el_y),
                ("W_el_z", self.w_el_z),
                ("W_pl_y", self.w_pl_y),
                ("W_pl_z", self.w_pl_z),
            ]
        };
        let optional = [
            ("I_T", self.i_t),
            ("I_w", self.i_w),
            ("A_vz", self.a_vz),
            ("A_vy", self.a_vy),
            ("A_w", self.a_w),
            ("y_o", self.y_o),
        ];
        out.extend(optional.into_iter().filter_map(|(k, v)| v.map(|v| (k, v))));
        out.extend([("A_s_y", self.a_s_y), ("A_s_z", self.a_s_z)]);
        out
    }
}
