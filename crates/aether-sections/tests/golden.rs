//! The golden vectors: every property of every catalogue section and of a seeded parametric set
//! of the seven kinds, as the reference builder computes it, held bit for bit.
//!
//! `vectors/*.json` are written by `scripts/gen_vectors.py` from an etere checkout at the commit
//! each file names. Each entry is built through `build_in`, the unit conversion included, and every
//! property the reference wrote is compared by its IEEE-754 bits. The catalogue's own stored values
//! are held to the same builder, so the catalogue and the calculator give the same numbers.

use aether_sections::{Section, Shape, build_in};
use serde_json::Value as J;
use std::collections::BTreeMap;

fn read(rel: &str) -> J {
    let path = format!("{}/../../{rel}", env!("CARGO_MANIFEST_DIR"));
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    serde_json::from_slice(&bytes).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn from_hex(v: &J) -> f64 {
    let hex = v.as_str().expect("a property is its hex bits");
    f64::from_bits(u64::from_str_radix(hex, 16).expect("hex"))
}

fn built(e: &J) -> Section {
    let shape: Shape = serde_json::from_value(e["shape"].clone()).expect("a shape");
    let unit = e["unit"].as_str().expect("unit");
    build_in("v", &shape, unit).unwrap_or_else(|err| panic!("{}: {err}", e["id"]))
}

/// (entry id, property, the reference's value, this crate's value).
type Mismatch = (String, String, f64, Option<f64>);

/// Every property of every entry, compared by bits; the entries counted by kind and the
/// properties compared.
fn compare(doc: &J) -> (Vec<Mismatch>, BTreeMap<String, usize>, usize) {
    let (mut bad, mut kinds, mut compared) = (Vec::new(), BTreeMap::new(), 0);
    for e in doc["entries"].as_array().expect("entries") {
        let id = e["id"].as_str().expect("id").to_string();
        let s = built(e);
        *kinds.entry(s.shape.kind().to_string()).or_insert(0) += 1;
        let got: BTreeMap<&str, f64> = s.named().into_iter().collect();
        let want = e["properties"].as_object().expect("properties");
        for (k, v) in want {
            compared += 1;
            let g = got.get(k.as_str()).copied();
            if g.map(f64::to_bits) != Some(from_hex(v).to_bits()) {
                bad.push((id.clone(), k.clone(), from_hex(v), g));
            }
        }
        // a property this crate writes that the reference does not is a mismatch too
        for k in got.keys().filter(|k| !want.contains_key(**k)) {
            bad.push((id.clone(), k.to_string(), f64::NAN, got.get(k).copied()));
        }
    }
    (bad, kinds, compared)
}

fn assert_bit_for_bit(rel: &str, min_entries: usize, kinds_needed: &[&str]) {
    let doc = read(rel);
    let (bad, kinds, compared) = compare(&doc);
    let entries: usize = kinds.values().copied().fold(0, |a, b| a + b);
    println!("{rel}: {entries} sections {kinds:?}, {compared} properties, {} differ", bad.len());
    assert!(entries >= min_entries, "precondition: {rel} holds its sections");
    for k in kinds_needed {
        assert!(kinds.contains_key(*k), "precondition: {rel} holds a {k}");
    }
    if let Some((id, k, want, got)) = bad.first() {
        panic!(
            "{} propert(ies) differ from the reference; the first: {id} / {k}: reference {want:?}, here {got:?}",
            bad.len()
        );
    }
}

#[test]
fn every_catalogue_section_matches_the_reference_bit_for_bit() {
    assert_bit_for_bit("vectors/catalogue.json", 2005, &["i", "chs", "rhs"]);
}

#[test]
fn the_parametric_set_of_each_kind_matches_the_reference_bit_for_bit() {
    let all = ["i", "rect", "circle", "chs", "rhs", "u", "c"];
    assert_bit_for_bit("vectors/parametric.json", 7 * 40, &all);
}

/// One ulp moved in one property of one entry is reported, and nothing else.
#[test]
fn the_comparison_sees_one_ulp() {
    for (rel, at, name) in [
        ("vectors/parametric.json", 300, "W_pl_z"),
        ("vectors/catalogue.json", 2000, "I_T"),
    ] {
        let mut doc = read(rel);
        let target = &mut doc["entries"][at]["properties"][name];
        let bumped = from_hex(target).to_bits() + 1;
        *target = J::String(format!("{bumped:016x}"));
        let id = doc["entries"][at]["id"].as_str().expect("id").to_string();
        let seen: Vec<(String, String)> =
            compare(&doc).0.into_iter().map(|(i, k, _, _)| (i, k)).collect();
        assert_eq!(seen, vec![(id, name.to_string())], "{rel}");
    }
}

/// The catalogue's stored values are the builder's: each family file's properties, read as the
/// nearest doubles, equal what this crate computes from the same plate dims, bit for bit.
#[test]
fn the_catalogue_files_hold_the_builders_values() {
    let manifest = read("catalogue/SOURCE.json");
    let (mut sections, mut compared) = (0usize, 0usize);
    for name in manifest["files"].as_object().expect("files").keys() {
        if !name.ends_with(".json") {
            continue;
        }
        let family = read(&format!("catalogue/{name}"));
        for e in family["sections"].as_array().expect("sections") {
            let d = &e["plate_dims"];
            let g = |k: &str| d.get(k).and_then(J::as_f64).unwrap_or(0.0);
            let shape = match e["kind"].as_str() {
                Some("i") => Shape::I { h: g("h"), b: g("b"), t_w: g("t_w"), t_f: g("t_f"), r: g("r") },
                Some("chs") => Shape::Chs { d: g("D"), t: g("t") },
                Some("rhs") => Shape::Rhs { b: g("B"), h: g("H"), t: g("t"), r: g("r"), built_up: false },
                other => panic!("no shape for catalogue kind {other:?}"),
            };
            let s = build_in("c", &shape, e["unit"].as_str().expect("unit")).expect("builds");
            let got: BTreeMap<&str, f64> = s.named().into_iter().collect();
            for (k, v) in e["properties"].as_object().expect("properties") {
                let want = v["value"].as_f64().expect("a value");
                assert_eq!(got.get(k.as_str()).map(|x| x.to_bits()), Some(want.to_bits()), "{} {k}", e["id"]);
                compared += 1;
            }
            sections += 1;
        }
    }
    println!("catalogue files: {sections} sections, {compared} properties");
    assert_eq!(sections, 2005, "precondition: the catalogue's sections");
}
