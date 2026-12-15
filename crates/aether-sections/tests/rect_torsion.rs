//! A solid rectangle's Saint-Venant torsion constant: the square's coefficient, a thin strip's
//! limit and the two sides read either way round. `golden.rs` holds its value on the parametric set
//! to the reference's bits, and `tests/wasm.test.mjs` the WebAssembly build's.

use aether_sections::{Shape, build_in};

fn i_t(b: f64, h: f64) -> f64 {
    let s = build_in("v", &Shape::Rect { b, h }, "mm").expect("a rectangle");
    s.i_t.expect("a rectangle carries its torsion constant")
}

#[test]
fn the_square_coefficient_is_0_1406() {
    for b in [1.0, 100.0, 7.3] {
        let beta = i_t(b, b) / (b * b * b * b);
        assert_eq!((beta * 1e4).round(), 1406.0, "{b}: {beta}");
        // the Wood Handbook's Fig. 9-9 plots phi = 1 / beta at about 7.1 for a square
        assert_eq!((10.0 / beta).round(), 71.0, "{b}: {beta}");
    }
}

#[test]
fn a_thin_strip_tends_to_h_b3_over_3() {
    let (b, h) = (2.0, 2.0e6);
    let ratio = i_t(b, h) / (h * b * b * b / 3.0);
    assert!(1.0 - 1e-6 < ratio && ratio < 1.0, "{ratio}");
    // (1/3 − beta) (h/b) tends to 62 ζ(5) / π⁵ = 0.2100830..., the exponential sum being nothing
    let beta = i_t(1.0, 1000.0) / 1000.0;
    assert!(
        ((1.0 / 3.0 - beta) * 1000.0 - 0.210_083_0).abs() < 1e-7,
        "{beta}"
    );
}

#[test]
fn b_and_h_read_either_way_round_give_the_same_bits() {
    for (b, h) in [
        (30.0, 7.5),
        (241.3, 63.5),
        (0.1, 0.3),
        (12.0, 12.000_000_000_000_002),
    ] {
        assert_eq!(i_t(b, h).to_bits(), i_t(h, b).to_bits(), "{b} x {h}");
    }
}

#[test]
fn the_exponential_sum_moves_a_near_square_and_not_a_strip() {
    // near the square the sum C is about 0.083 of the bracket's 1.005, past 200 it is nothing:
    // beta falls with C taken out, so a near-square sits well above the strip's straight line
    let near_square = i_t(10.0, 10.5) / (10.0f64.powi(3) * 10.5);
    let strip_line = 1.0 / 3.0 - 0.210_083_0 / 1.05;
    assert!(
        near_square > strip_line + 1e-3,
        "{near_square} {strip_line}"
    );
}
