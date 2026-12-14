//! The WebAssembly build of `aether-sections`. One call, JSON in and JSON out: the logic is the
//! core crate's, so the numbers are its numbers.

use wasm_bindgen::prelude::*;

/// The properties of the section `shape_json` describes (`{"kind": "i", "h": ..., ...}`), its
/// lengths in `unit` (`mm`, `cm`, `m`, `in` or `ft`), as JSON:
/// `{"kind", "geometry_type", "properties": {name: value, ...}}`, the values in mm units under the
/// names the reference writes them by. A refusal is thrown as an `Error` carrying its words.
#[wasm_bindgen]
pub fn section_properties(shape_json: &str, unit: &str) -> Result<String, JsError> {
    properties_text(shape_json, unit).map_err(|e| JsError::new(&e))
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
