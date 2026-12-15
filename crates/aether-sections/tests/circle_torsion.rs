//! A solid circle's torsion constant, its polar moment `π d⁴ / 32`: twice its second moment, bit
//! for bit, as doubling a double is exact. `golden.rs` holds its value on the parametric set to the
//! reference's bits, and `tests/wasm.test.mjs` the WebAssembly build's.

use aether_sections::{Shape, build_in};

#[test]
fn the_torsion_constant_is_twice_the_second_moment() {
    for d in [
        1.0,
        7.1,
        63.5,
        0.3,
        24.000_000_000_000_004,
        1e-3,
        12_345.678,
    ] {
        let s = build_in("v", &Shape::Circle { d }, "mm").expect("a circle");
        let i_t = s.i_t.expect("a circle carries its torsion constant");
        assert_eq!(i_t.to_bits(), (2.0 * s.i_y).to_bits(), "{d}");
    }
}

#[test]
fn the_torsion_constant_is_the_polar_moment() {
    let s = build_in("v", &Shape::Circle { d: 100.0 }, "mm").expect("a circle");
    let polar = std::f64::consts::PI * 1e8 / 32.0;
    let i_t = s.i_t.expect("a circle carries its torsion constant");
    assert!(
        (i_t - polar).abs() <= 2.0 * f64::EPSILON * polar,
        "{i_t} {polar}"
    );
}
