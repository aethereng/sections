//! The torsion-free builders and the torsion constants on demand, over every solid rectangle and
//! circle of `vectors/parametric.json`: `build_rectangle_without_torsion` and
//! `build_circle_without_torsion` give every property [`build_in`] gives but `I_T`, bit for bit,
//! and `rectangle_torsion` and `circle_torsion` give the vectors' `I_T`, bit for bit.

use aether_sections::{
    Section, Shape, build_circle_without_torsion, build_in, build_rectangle_without_torsion,
    circle_torsion, length_to_mm, rectangle_torsion,
};
use serde_json::Value as J;

fn parametric() -> J {
    let path = format!(
        "{}/../../vectors/parametric.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    serde_json::from_slice(&bytes).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn from_hex(v: &J) -> f64 {
    let hex = v.as_str().expect("a property is its hex bits");
    f64::from_bits(u64::from_str_radix(hex, 16).expect("hex"))
}

/// (name, bits) of every property but `I_T`.
fn bits_but_i_t(s: &Section) -> Vec<(&'static str, u64)> {
    s.named()
        .into_iter()
        .filter(|(k, _)| *k != "I_T")
        .map(|(k, v)| (k, v.to_bits()))
        .collect()
}

#[test]
fn the_solids_without_torsion_and_their_torsion_constants_match_the_vectors() {
    let (mut rects, mut circles) = (0usize, 0usize);
    for e in parametric()["entries"].as_array().expect("entries") {
        let id = e["id"].as_str().expect("id");
        let unit = e["unit"].as_str().expect("unit");
        let shape: Shape = serde_json::from_value(e["shape"].clone()).expect("a shape");
        let (without, i_t) = match shape.scaled(length_to_mm(unit).expect("a unit")) {
            Shape::Rect { b, h } => {
                rects += 1;
                (
                    build_rectangle_without_torsion(id, b, h),
                    rectangle_torsion(b, h),
                )
            }
            Shape::Circle { d } => {
                circles += 1;
                (build_circle_without_torsion(id, d), circle_torsion(d))
            }
            _ => continue,
        };
        let full = build_in(id, &shape, unit).expect("a solid builds");
        assert!(without.i_t.is_none(), "{id}: no torsion constant");
        assert_eq!(bits_but_i_t(&without), bits_but_i_t(&full), "{id}");
        let want = from_hex(&e["properties"]["I_T"]);
        assert_eq!(i_t.to_bits(), want.to_bits(), "{id}: I_T");
    }
    assert!(
        rects >= 40 && circles >= 40,
        "precondition: the vectors hold the solids ({rects} rectangles, {circles} circles)"
    );
}
