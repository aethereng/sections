//! The properties beyond the reference's: each shape of the parametric set (`vectors/parametric.json`)
//! through [`check`], [`fibre_moment`], [`wagner`], [`outline`] and [`rhs_warping`], held bit for
//! bit in `vectors/beyond.json`.
//!
//! The reference builder has none of these properties, so the file is written by this crate, and
//! what holds the values to the truth is the closed-form and convergence tests beside this one. The
//! file freezes them, so a change that moves one is seen, and carries them to the WebAssembly
//! build's test (`tests/wasm.test.mjs`), which reads every entry through the module.
//!
//! Each entry is taken to mm as the module takes it: every length of the shape and of the pole
//! multiplied by the unit's factor once. The pole is `(0.13 b, −0.07 h)` in the entry's unit, `d`
//! standing for both on a round section.
//!
//!     AETHER_SECTIONS_WRITE_BEYOND=1 cargo test -p aether-sections --test beyond    writes the file

use aether_sections::{Shape, check, fibre_moment, length_to_mm, outline, rhs_warping, wagner};
use serde_json::{Value as J, json};
use std::collections::BTreeMap;

const BEYOND: &str = "vectors/beyond.json";

fn path(rel: &str) -> String {
    format!("{}/../../{rel}", env!("CARGO_MANIFEST_DIR"))
}

fn read(rel: &str) -> J {
    let bytes = std::fs::read(path(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"));
    serde_json::from_slice(&bytes).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

fn hex(x: f64) -> J {
    J::String(format!("{:016x}", x.to_bits()))
}

/// The pole of an entry, in its own unit: `(0.13 b, −0.07 h)`, `d` for both on a round section.
fn pole(shape: &Shape) -> [f64; 2] {
    let (b, h) = match *shape {
        Shape::Circle { d } | Shape::Chs { d, .. } => (d, d),
        Shape::I { h, b, .. } | Shape::U { h, b, .. } | Shape::C { h, b, .. } => (b, h),
        Shape::Rect { b, h } | Shape::Rhs { b, h, .. } => (b, h),
    };
    [0.13 * b, -0.07 * h]
}

/// One entry's properties, computed: its id, unit, shape and pole, and either the check's refusal
/// or every property as its bits.
fn entry(source: &J) -> J {
    let shape: Shape = serde_json::from_value(source["shape"].clone()).expect("a shape");
    let unit = source["unit"].as_str().expect("unit");
    let k = length_to_mm(unit).expect("a length unit");
    let local = pole(&shape);
    let (mm, at) = (shape.scaled(k), local.map(|v| v * k));
    let mut e = json!({
        "id": source["id"], "unit": unit, "shape": source["shape"], "pole": local,
    });
    if let Err(words) = check(&mm) {
        e["check"] = J::String(words);
        return e;
    }
    let drawn = outline(&mm).expect("a checked shape has an outline");
    e["I_n"] = hex(fibre_moment(&mm, [0.0, 0.0]).expect("checked"));
    e["I_n_pole"] = hex(fibre_moment(&mm, at).expect("checked"));
    e["beta_pole"] = J::Array(wagner(&mm, at).expect("checked").map(hex).to_vec());
    e["outline_area"] = hex(drawn.properties().area);
    let loops: Vec<usize> = std::iter::once(&drawn.outer)
        .chain(&drawn.holes)
        .map(Vec::len)
        .collect();
    e["outline_points"] = json!(loops);
    if let Shape::Rhs { b, h, t, .. } = mm {
        e["I_w_rhs"] = hex(rhs_warping(b, h, t));
    }
    e
}

fn computed() -> Vec<J> {
    let source = read("vectors/parametric.json");
    source["entries"]
        .as_array()
        .expect("entries")
        .iter()
        .map(entry)
        .collect()
}

/// The file's text: a header, then one entry per line.
fn written(entries: &[J]) -> String {
    let lines: Vec<String> = entries.iter().map(|e| format!("  {e}")).collect();
    format!(
        "{{\n \"format\": \"aether-sections.beyond/1\",\n \"producer\": \"crates/aether-sections/tests/beyond.rs\",\n \"shapes\": \"vectors/parametric.json\",\n \"entries\": [\n{}\n ]\n}}\n",
        lines.join(",\n")
    )
}

/// The entries that differ from the file's, by id, and the properties compared by kind.
fn compare(held: &[J], now: &[J]) -> (Vec<String>, BTreeMap<String, usize>) {
    let mut bad = Vec::new();
    let mut kinds = BTreeMap::new();
    if held.len() != now.len() {
        bad.push(format!(
            "{} entries held, {} computed",
            held.len(),
            now.len()
        ));
    }
    for (h, n) in held.iter().zip(now) {
        if h != n {
            bad.push(format!("{}: held {h}, computed {n}", n["id"]));
        } else if n.get("I_n").is_some() {
            let kind = n["shape"]["kind"].as_str().expect("kind").to_string();
            *kinds.entry(kind).or_insert(0) += 1;
        }
    }
    (bad, kinds)
}

#[test]
fn every_property_beyond_the_reference_holds_its_bits() {
    let now = computed();
    if std::env::var("AETHER_SECTIONS_WRITE_BEYOND").as_deref() == Ok("1") {
        std::fs::write(path(BEYOND), written(&now)).expect("write vectors/beyond.json");
        println!("wrote {BEYOND}: {} entries", now.len());
        return;
    }
    let held = read(BEYOND);
    let held = held["entries"].as_array().expect("entries");
    let (bad, kinds) = compare(held, &now);
    assert!(
        bad.is_empty(),
        "{} entries differ:\n{}",
        bad.len(),
        bad.join("\n")
    );
    for kind in ["i", "rect", "circle", "chs", "rhs", "u", "c"] {
        assert!(
            kinds.get(kind).copied().unwrap_or(0) >= 30,
            "{kind}: {kinds:?}"
        );
    }
    let refused = held.iter().filter(|e| e.get("check").is_some()).count();
    assert!(refused >= 1, "no entry of the set is refused by the check");
}

#[test]
fn every_catalogue_section_passes_the_check() {
    let doc = read("vectors/catalogue.json");
    let entries = doc["entries"].as_array().expect("entries");
    let refused: Vec<String> = entries
        .iter()
        .filter_map(|e| {
            let shape: Shape = serde_json::from_value(e["shape"].clone()).expect("a shape");
            let k = length_to_mm(e["unit"].as_str().expect("unit")).expect("a length unit");
            check(&shape.scaled(k))
                .err()
                .map(|w| format!("{}: {w}", e["id"]))
        })
        .collect();
    assert!(entries.len() >= 2005, "{} catalogue entries", entries.len());
    assert!(
        refused.is_empty(),
        "{} refused:\n{}",
        refused.len(),
        refused.join("\n")
    );
}

#[test]
fn the_comparison_sees_one_ulp_and_a_refusal() {
    let held = read(BEYOND);
    let held = held["entries"].as_array().expect("entries").clone();
    let (bad, _) = compare(&held, &held);
    assert!(bad.is_empty(), "the file against itself: {bad:?}");
    let k = held
        .iter()
        .position(|e| e.get("I_n_pole").is_some())
        .expect("a built entry");
    let mut moved = held.clone();
    let bits = u64::from_str_radix(moved[k]["I_n_pole"].as_str().expect("hex"), 16).expect("hex");
    moved[k]["I_n_pole"] = hex(f64::from_bits(bits + 1));
    assert_eq!(
        compare(&held, &moved).0.len(),
        1,
        "one ulp on {}",
        held[k]["id"]
    );
    let r = held
        .iter()
        .position(|e| e.get("check").is_some())
        .expect("a refused entry");
    let mut words = held.clone();
    words[r]["check"] = J::String("another refusal".into());
    assert_eq!(
        compare(&held, &words).0.len(),
        1,
        "a refusal's words on {}",
        held[r]["id"]
    );
}
