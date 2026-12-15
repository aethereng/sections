//! The WebAssembly build of `aether-sections`: a section's properties (JSON in, JSON out), a shape's
//! check, its fibre moment and its Wagner coefficients, every number the core crate's.

use wasm_bindgen::prelude::*;

/// The properties of the section `shape_json` describes (`{"kind": "i", "h": ..., ...}`), its
/// lengths in `unit` (`mm`, `cm`, `m`, `in` or `ft`), as JSON:
/// `{"kind", "geometry_type", "properties": {name: value, ...}}`, the values in mm units under the
/// names the reference writes them by. A refusal is thrown as an `Error` carrying its words.
#[wasm_bindgen]
pub fn section_properties(shape_json: &str, unit: &str) -> Result<String, JsError> {
    properties_text(shape_json, unit).map_err(|e| JsError::new(&e))
}

/// Whether the shape `shape_json` describes, its lengths in `unit`, makes a section. A shape that
/// does not is thrown as an `Error` carrying the words that name the dimension.
#[wasm_bindgen]
pub fn shape_check(shape_json: &str, unit: &str) -> Result<(), JsError> {
    let (shape, _) = shape_in_mm(shape_json, unit).map_err(|e| JsError::new(&e))?;
    aether_sections::check(&shape).map_err(|e| JsError::new(&e))
}

/// The fibre moment `I_n` of the shape `shape_json` about the pole `(pole_y, pole_z)` from its
/// centroid, the shape's lengths and the pole's in `unit`, in mm⁶. A refusal is thrown as an
/// `Error` carrying its words.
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

/// Wagner's coefficients `[beta_y, beta_z]` of the shape `shape_json` about the shear centre
/// `(y0, z0)` from its centroid, the shape's lengths and the shear centre's in `unit`, in mm. A
/// refusal is thrown as an `Error` carrying its words.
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
