//! The WebAssembly build of `aether-sections`: a section's properties (JSON in, JSON out), a shape's
//! check, its fibre moment and its Wagner coefficients, every number the core crate's.

use wasm_bindgen::prelude::*;

/// The properties of a section, as JSON text: `{"kind", "geometry_type", "properties": {name: value, ...}}`, always
/// in mm, mm², mm³, mm⁴, mm⁶ and radians. `unit`, the unit of the shape's lengths: `mm`, `cm`, `m`, `in` or `ft`.
///
/// `shape_json`, JSON text, by kind (a radius `r` left out is 0):
/// - `{"kind": "i", h, b, t_w, t_f, r}` a doubly symmetric I
/// - `{"kind": "rect", b, h}`, `{"kind": "circle", d}` solid
/// - `{"kind": "chs", d, t}`, `{"kind": "rhs", b, h, t, r, "box"}` hollow
/// - `{"kind": "u", h, b, t_w, t_f}` a plain channel, `{"kind": "c", h, b, t, g}` a lipped one
/// - `{"kind": "l", h, b, t, r}` a plain angle
///
/// The names of the properties: `A`, `I_y`, `I_z`, `W_el_y`, `W_el_z`, `W_pl_y`, `W_pl_z`, `I_T`, `I_w`, the shear areas
/// for stiffness `A_s_y`, `A_s_z` and for a design check `A_vy`, `A_vz`, `A_w`, and `y_o`, `z_o`, how far the shear
/// centre lies from the centroid towards -y and -z. README.md says which kind has which, and what a lipped channel
/// and an angle have in their place. A refusal is thrown as an `Error` that names the reason.
#[wasm_bindgen]
pub fn section_properties(shape_json: &str, unit: &str) -> Result<String, JsError> {
    properties_text(shape_json, unit).map_err(|e| JsError::new(&e))
}

/// Whether the shape `shape_json`, its lengths in `unit`, makes a section. One that does not is thrown as an `Error`
/// that names the dimension, its lengths in mm.
#[wasm_bindgen]
pub fn shape_check(shape_json: &str, unit: &str) -> Result<(), JsError> {
    let (shape, _) = shape_in_mm(shape_json, unit).map_err(|e| JsError::new(&e))?;
    aether_sections::check(&shape).map_err(|e| JsError::new(&e))
}

/// The fibre moment `I_n` of the shape `shape_json` about a pole, in mm⁶. The pole is a point from the centroid, in the
/// shape's `unit`. The shear centre is at `pole_y = -y_o`, `pole_z = -z_o`, which `section_properties` gives in mm. A
/// refusal is thrown as an `Error` that names the reason.
#[wasm_bindgen]
pub fn fibre_moment(
    shape_json: &str,
    unit: &str,
    pole_y: f64,
    pole_z: f64,
) -> Result<f64, JsError> {
    let (shape, k) = shape_in_mm(shape_json, unit).map_err(|e| JsError::new(&e))?;
    aether_sections::fibre_moment(&shape, [pole_y * k, pole_z * k]).map_err(|e| JsError::new(&e))
}

/// Wagner's coefficients `[beta_y, beta_z]` of the shape `shape_json`, in mm. The shear centre is a point from the
/// centroid, in the shape's `unit`: `y0 = -y_o` and `z0 = -z_o`, which `section_properties` gives in mm. A refusal is
/// thrown as an `Error` that names the reason.
#[wasm_bindgen]
pub fn wagner(shape_json: &str, unit: &str, y0: f64, z0: f64) -> Result<Vec<f64>, JsError> {
    let (shape, k) = shape_in_mm(shape_json, unit).map_err(|e| JsError::new(&e))?;
    let betas = aether_sections::wagner(&shape, [y0 * k, z0 * k]).map_err(|e| JsError::new(&e))?;
    Ok(betas.to_vec())
}

/// The shape `shape_json` describes, its lengths taken from `unit` to mm by one multiplication
/// each, and the factor that took them.
pub fn shape_in_mm(shape_json: &str, unit: &str) -> Result<(aether_sections::Shape, f64), String> {
    let shape: aether_sections::Shape =
        serde_json::from_str(shape_json).map_err(|e| format!("not a section shape: {e}"))?;
    let k = aether_sections::length_to_mm(unit)?;
    Ok((shape.scaled(k), k))
}

/// [`section_properties`], its refusal as text a native test can read.
pub fn properties_text(shape_json: &str, unit: &str) -> Result<String, String> {
    let shape: aether_sections::Shape =
        serde_json::from_str(shape_json).map_err(|e| format!("not a section shape: {e}"))?;
    let s = aether_sections::build_in("", &shape, unit)?;
    let mut props = serde_json::Map::new();
    for (name, value) in s.named() {
        props.insert(name.into(), value.into());
    }
    let out = serde_json::json!({
        "kind": shape.kind(),
        "geometry_type": s.geometry_type.as_str(),
        "properties": props,
    });
    Ok(out.to_string())
}
