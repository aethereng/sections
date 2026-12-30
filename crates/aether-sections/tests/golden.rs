//! The golden vectors: every property of every catalogue section and of a seeded parametric set
//! of the reference's seven kinds, as its builder computes it, held bit for bit.
//!
//! `vectors/*.json` are written by `scripts/gen_vectors.py` from a checkout of the reference at the
//! commit each file names. Each entry is built through `build_in`, the unit conversion included,
//! and every property the reference wrote is compared by its IEEE-754 bits; an entry the reference
//! refused holds its words, and this crate must refuse it in the same words. The catalogue's own
//! stored values are held to the same builder, so the catalogue and the calculator give the same
//! numbers.

use aether_sections::{LENGTH_UNITS, Section, Shape, build_in, length_to_mm};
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

fn built(e: &J) -> Result<Section, String> {
    let shape: Shape = serde_json::from_value(e["shape"].clone()).expect("a shape");
    build_in("v", &shape, e["unit"].as_str().expect("unit"))
}

/// (entry id, property or `refusal`, the reference's outcome, this crate's), as text.
type Mismatch = (String, String, String, String);

/// What the vectors hold and what was compared: the mismatches, the built entries counted by
/// kind, the properties compared, the refusals compared and the built entries whose vector holds
/// both Timoshenko shear areas.
struct Compared {
    bad: Vec<Mismatch>,
    kinds: BTreeMap<String, usize>,
    properties: usize,
    refusals: usize,
    shear_areas: usize,
}

/// Every entry against the reference's outcome: each property compared by bits, each refusal
/// word for word.
fn compare(doc: &J) -> Compared {
    let mut c = Compared {
        bad: Vec::new(),
        kinds: BTreeMap::new(),
        properties: 0,
        refusals: 0,
        shear_areas: 0,
    };
    for e in doc["entries"].as_array().expect("entries") {
        let id = e["id"].as_str().expect("id").to_string();
        if let Some(words) = e.get("refusal") {
            c.refusals += 1;
            let want = words.as_str().expect("a refusal is its words");
            match built(e) {
                Err(got) if got == want => {}
                got => c.bad.push((
                    id,
                    "refusal".into(),
                    want.into(),
                    format!("{:?}", got.map(|s| s.named())),
                )),
            }
            continue;
        }
        let s = built(e).unwrap_or_else(|err| panic!("{id}: {err}"));
        *c.kinds.entry(s.shape.kind().to_string()).or_insert(0) += 1;
        let got: BTreeMap<&str, f64> = s.named().into_iter().collect();
        let want = e["properties"].as_object().expect("properties");
        if want.contains_key("A_s_y") && want.contains_key("A_s_z") {
            c.shear_areas += 1;
        }
        for (k, v) in want {
            c.properties += 1;
            let g = got.get(k.as_str()).copied();
            if g.map(f64::to_bits) != Some(from_hex(v).to_bits()) {
                c.bad.push((
                    id.clone(),
                    k.clone(),
                    format!("{:?}", from_hex(v)),
                    format!("{g:?}"),
                ));
            }
        }
        // a property this crate writes that the reference does not is a mismatch too
        for k in got.keys().filter(|k| !want.contains_key(**k)) {
            c.bad.push((
                id.clone(),
                k.to_string(),
                "none".into(),
                format!("{:?}", got.get(k)),
            ));
        }
    }
    c
}

/// `refused`: whether the vectors must hold a refusal (the parametric set) or none (the catalogue).
fn assert_bit_for_bit(rel: &str, min_entries: usize, kinds_needed: &[&str], refused: bool) {
    let doc = read(rel);
    let Compared {
        bad,
        kinds,
        properties: compared,
        refusals,
        shear_areas,
    } = compare(&doc);
    let entries: usize = kinds.values().copied().sum();
    println!(
        "{rel}: {entries} sections {kinds:?}, {compared} properties, {refusals} refusals, {} differ",
        bad.len()
    );
    assert!(
        entries + refusals >= min_entries,
        "precondition: {rel} holds its sections"
    );
    for k in kinds_needed {
        assert!(kinds.contains_key(*k), "precondition: {rel} holds a {k}");
    }
    assert_eq!(
        shear_areas, entries,
        "precondition: every built entry of {rel} holds A_s_y and A_s_z"
    );
    assert_eq!(
        refusals > 0,
        refused,
        "precondition: {rel} holds a refusal only where one is expected"
    );
    if let Some((id, k, want, got)) = bad.first() {
        panic!(
            "{} propert(ies) differ from the reference; the first: {id} / {k}: reference {want:?}, here {got:?}",
            bad.len()
        );
    }
}

#[test]
fn every_catalogue_section_matches_the_reference_bit_for_bit() {
    assert_bit_for_bit("vectors/catalogue.json", 2005, &["i", "chs", "rhs"], false);
}

#[test]
fn the_parametric_set_of_each_kind_matches_the_reference_bit_for_bit() {
    let all = ["i", "rect", "circle", "chs", "rhs", "u", "c"];
    assert_bit_for_bit("vectors/parametric.json", 7 * 40, &all, true);
}

/// A section is built in whatever unit its dimensions are typed: every catalogue section, those
/// that set the ends of the rolled I's span among them, in each length unit.
#[test]
fn every_catalogue_section_is_built_in_every_unit() {
    let doc = read("vectors/catalogue.json");
    for e in doc["entries"].as_array().expect("entries") {
        let shape: Shape = serde_json::from_value(e["shape"].clone()).expect("a shape");
        let own = length_to_mm(e["unit"].as_str().expect("unit")).expect("a unit");
        for (unit, to_mm) in LENGTH_UNITS {
            let typed = shape.scaled(own / to_mm);
            if let Err(why) = build_in("v", &typed, unit) {
                panic!("{} in {unit}: {why}", e["id"]);
            }
        }
    }
}

/// A refusal row whose words differ from this crate's, or one this crate builds, is reported,
/// and nothing else.
#[test]
fn the_comparison_sees_a_refusal() {
    let doc = read("vectors/parametric.json");
    let entries = doc["entries"].as_array().expect("entries");
    let at = entries
        .iter()
        .position(|e| e.get("refusal").is_some())
        .expect("precondition: a refusal row");
    let built_at = entries
        .iter()
        .position(|e| e.get("refusal").is_none())
        .expect("a built row");
    for (row, change) in [(at, "words"), (built_at, "built")] {
        let mut doc = doc.clone();
        let e = &mut doc["entries"][row];
        let id = e["id"].as_str().expect("id").to_string();
        if change == "words" {
            e["refusal"] = J::String(format!("{} ", e["refusal"].as_str().expect("words")));
        } else {
            e.as_object_mut().expect("an entry").remove("properties");
            e["refusal"] = J::String("refused".into());
        }
        let seen: Vec<(String, String)> = compare(&doc)
            .bad
            .into_iter()
            .map(|(i, k, _, _)| (i, k))
            .collect();
        assert_eq!(seen, vec![(id, "refusal".to_string())], "{change}");
    }
}

/// One ulp moved in one property of one entry is reported, and nothing else.
#[test]
fn the_comparison_sees_one_ulp() {
    for (rel, at, name) in [
        ("vectors/parametric.json", 300, "W_pl_z"),
        ("vectors/catalogue.json", 2000, "I_T"),
        ("vectors/parametric.json", 350, "A_s_y"),
        ("vectors/catalogue.json", 1000, "A_s_z"),
    ] {
        let mut doc = read(rel);
        let target = &mut doc["entries"][at]["properties"][name];
        let bumped = from_hex(target).to_bits() + 1;
        *target = J::String(format!("{bumped:016x}"));
        let id = doc["entries"][at]["id"].as_str().expect("id").to_string();
        let seen: Vec<(String, String)> = compare(&doc)
            .bad
            .into_iter()
            .map(|(i, k, _, _)| (i, k))
            .collect();
        assert_eq!(seen, vec![(id, name.to_string())], "{rel}");
    }
}

/// The catalogue's stored values are the builder's: each family file's properties, read as the
/// nearest doubles, equal what this crate computes from the same plate dims, bit for bit. A file
/// holds the reference's property bag, which carries no Timoshenko shear area, so only the keys a
/// file holds are compared; every section's `A_s_y` and `A_s_z` are counted as not in its file.
#[test]
fn the_catalogue_files_hold_the_builders_values() {
    let manifest = read("catalogue/SOURCE.json");
    let (mut sections, mut compared, mut not_in_file) = (0usize, 0usize, 0usize);
    for name in manifest["files"].as_object().expect("files").keys() {
        if !name.ends_with(".json") {
            continue;
        }
        let family = read(&format!("catalogue/{name}"));
        for e in family["sections"].as_array().expect("sections") {
            let d = &e["plate_dims"];
            let g = |k: &str| d.get(k).and_then(J::as_f64).unwrap_or(0.0);
            let shape = match e["kind"].as_str() {
                Some("i") => Shape::I {
                    h: g("h"),
                    b: g("b"),
                    t_w: g("t_w"),
                    t_f: g("t_f"),
                    r: g("r"),
                },
                Some("chs") => Shape::Chs {
                    d: g("D"),
                    t: g("t"),
                },
                Some("rhs") => Shape::Rhs {
                    b: g("B"),
                    h: g("H"),
                    t: g("t"),
                    r: g("r"),
                    built_up: false,
                },
                other => panic!("no shape for catalogue kind {other:?}"),
            };
            let s = build_in("c", &shape, e["unit"].as_str().expect("unit")).expect("builds");
            let got: BTreeMap<&str, f64> = s.named().into_iter().collect();
            let stated = e["properties"].as_object().expect("properties");
            for k in ["A_s_y", "A_s_z"] {
                assert!(
                    got.contains_key(k) && !stated.contains_key(k),
                    "{} {k}",
                    e["id"]
                );
                not_in_file += 1;
            }
            for (k, v) in stated {
                let want = v["value"].as_f64().expect("a value");
                assert_eq!(
                    got.get(k.as_str()).map(|x| x.to_bits()),
                    Some(want.to_bits()),
                    "{} {k}",
                    e["id"]
                );
                compared += 1;
            }
            sections += 1;
        }
    }
    println!(
        "catalogue files: {sections} sections, {compared} properties, {not_in_file} shear areas not in a file"
    );
    assert_eq!(sections, 2005, "precondition: the catalogue's sections");
    assert_eq!(not_in_file, 2 * sections);
}
