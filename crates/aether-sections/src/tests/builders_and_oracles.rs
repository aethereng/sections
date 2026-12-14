use super::*;

const IN: f64 = 25.4;

/// The welded I-400 anchor: etere tests/test_properties.py::test_synthetic_properties_exact.
#[test]
fn synthetic_i400_exact() {
    let s = build_i_section("I-400", 400.0, 180.0, 10.0, 14.0, 0.0);
    assert_eq!(s.a, 8760.0);
    assert_eq!(s.w_pl_y, 1_318_680.0);
    assert_eq!(s.w_pl_z, 236_100.0);
    assert!((s.i_z - 13_639_293.0).abs() / 13_639_293.0 < 1e-3);
    assert_eq!(s.a_vz.unwrap(), 3720.0);
    assert_eq!(s.a_vy.unwrap(), 5040.0);
    assert_eq!(s.a_w.unwrap(), 4000.0);
}

/// The rolled-fillet anchors: IPE 300 (r=15) matches the published catalogue to <0.3%, and its
/// fillet-included W_pl_z of 125219 mm³ is above the r=0 plates' 123886 mm³ (etere
/// test_properties.py::test_rolled_fillets_close_the_gap_IPE300).
#[test]
fn ipe300_rolled_fillets() {
    let s = build_i_section("IPE 300", 300.0, 150.0, 7.1, 10.7, 15.0);
    assert!((s.a - 5381.0).abs() / 5381.0 < 3e-3, "A={}", s.a);
    assert!((s.i_y - 8.356e7).abs() / 8.356e7 < 3e-3, "I_y={}", s.i_y);
    assert!(
        (s.w_pl_y - 628_400.0).abs() / 628_400.0 < 3e-3,
        "W_pl_y={}",
        s.w_pl_y
    );
    assert!(
        (s.w_pl_z - 125_219.0).abs() / 125_219.0 < 1e-3,
        "W_pl_z={}",
        s.w_pl_z
    );
    // and r=0 gives the filletless value 123886 mm³
    let s0 = build_i_section("IPE 300", 300.0, 150.0, 7.1, 10.7, 0.0);
    assert!(
        (s0.w_pl_z - 123_886.0).abs() < 1.0,
        "W_pl_z(r=0)={}",
        s0.w_pl_z
    );
}

/// HEB 200 (r=20) vs British Steel's printed HE 200 B, CEHSD:ENG:072026 (etere
/// test_properties.py::test_rolled_fillets_close_the_gap_HEB200).
#[test]
fn heb200_rolled_fillets() {
    let s = build_i_section("HEB 200", 200.0, 200.0, 9.0, 15.0, 20.0);
    assert!((s.a - 7870.0).abs() / 7870.0 < 3e-3, "A={}", s.a);
    assert!((s.i_y - 5.737e7).abs() / 5.737e7 < 3e-3, "I_y={}", s.i_y);
    assert!(
        (s.w_pl_y - 648_000.0).abs() / 648_000.0 < 3e-3,
        "W_pl_y={}",
        s.w_pl_y
    );
}

/// Inch-unit canonicalisation: the W18x50 dims in inches equal the same build in mm
/// (etere test_properties.py::test_section_input_unit_inches_matches_mm's discipline).
#[test]
fn inches_match_mm() {
    let shape = Shape::I {
        h: 18.0,
        b: 7.5,
        t_w: 0.355,
        t_f: 0.570,
        r: 0.402,
    };
    let a = build_in("W18x50", &shape, "in").unwrap();
    let b = build_i_section(
        "W18x50",
        18.0 * IN,
        7.5 * IN,
        0.355 * IN,
        0.570 * IN,
        0.402 * IN,
    );
    assert_eq!(a.a, b.a);
    assert_eq!(a.w_pl_y, b.w_pl_y);
    // and the magnitudes of the computed A_g and Z_x, as regression bands (the published Z_x is
    // cited in etere's benchmarks/aisc_cross_section/case.yaml)
    assert!(
        (a.a / (IN * IN) - 14.7).abs() < 0.2,
        "A_g={} in²",
        a.a / (IN * IN)
    );
    assert!(
        (a.w_pl_y / (IN * IN * IN) - 101.0).abs() < 1.5,
        "Z_x={} in³",
        a.w_pl_y / (IN * IN * IN)
    );
}

/// The CHS oracle: etere's own first-principles HSS6.625x0.500 registry entry
/// (D=6.625 in; DESIGN wall t=0.465 in = 0.93×nominal is the documented transcription trap).
#[test]
fn chs_hss6625_oracle() {
    let s = build_chs("HSS6.625X0.500", 6.625 * IN, 0.465 * IN);
    let in2 = IN * IN;
    let in3 = in2 * IN;
    let in4 = in3 * IN;
    assert!((s.a / in2 - 9.00).abs() < 0.01, "A={} in²", s.a / in2);
    assert!((s.i_y / in4 - 42.93).abs() < 0.01, "I={} in⁴", s.i_y / in4);
    assert!(
        (s.w_el_y / in3 - 12.96).abs() < 0.01,
        "S={} in³",
        s.w_el_y / in3
    );
    // the registry records 17.69 (2-dp rounding of the exact 17.6782, the same delta the
    // Python builder gives against this entry)
    assert!(
        (s.w_pl_y / in3 - 17.69).abs() < 0.02,
        "Z={} in³",
        s.w_pl_y / in3
    );
    assert!(
        (s.i_t.unwrap() / in4 - 85.85).abs() < 0.01,
        "J={} in⁴",
        s.i_t.unwrap() / in4
    );
}

/// Square RHS symmetry + the reference's values for a 200 x 200 x 10 tube with 20 mm outside
/// corners, each the double `build_RHS_section` authors (tests/fixtures/builder-parity/rhs.json
/// holds the rest of the population bit for bit).
#[test]
fn rhs_square_symmetry() {
    let s = build_rhs("SHS200x10", 200.0, 200.0, 10.0, 2.0 * 10.0, false);
    assert_eq!(s.a, 7342.477796076938, "7600 less (4 - pi)(20^2 - 10^2)");
    assert_eq!(s.i_y, s.i_z);
    assert_eq!(s.i_y, 43376334.286068685);
    assert_eq!(s.w_el_y, 433763.3428606869);
    assert_eq!(s.w_pl_y, 516731.55701948836);
    // A closed_hollow bag carries no shear areas (AUTHORED_PROPERTY_KEYS); both are None,
    // and both engines must agree on that or a supplied bag is refused at the seam.
    assert!(s.a_vz.is_none() && s.a_vy.is_none());
    // Bredt on the midline contour with its corners rounded to r - t/2 = 15 mm
    assert_eq!(s.i_t.unwrap(), 70238004.78059532);
}

/// The seven moduli and I_T of a tube, in the order `moduli_section` takes them.
fn tube_values(s: &Section) -> [f64; 8] {
    [
        s.a,
        s.i_y,
        s.i_z,
        s.w_el_y,
        s.w_el_z,
        s.w_pl_y,
        s.w_pl_z,
        s.i_t.expect("a tube has I_T"),
    ]
}

/// A box section is a sharp-cornered tube marked `built_up` in its shape, with no radius; a tube
/// carries its outside corner radius and holds less material for it.
#[test]
fn a_box_is_the_tube_with_its_mark() {
    let (tube, boxed) = (
        build_rhs("B", 200.0, 300.0, 10.0, 2.0 * 10.0, false),
        build_rhs("B", 200.0, 300.0, 10.0, 0.0, true),
    );
    assert!(matches!(
        tube.shape,
        Shape::Rhs { built_up: false, r, .. } if r == 20.0
    ));
    assert!(matches!(
        boxed.shape,
        Shape::Rhs { built_up: true, r, .. } if r == 0.0
    ));
    // the box is the sharp 200 x 300 x 10 box
    assert_eq!(boxed.a, 200.0 * 300.0 - 180.0 * 280.0);
    assert_eq!(
        boxed.i_y,
        (200.0 * (300.0 * 300.0 * 300.0) - 180.0 * (280.0 * 280.0 * 280.0)) / 12.0
    );
    let (b, t) = (tube_values(&boxed), tube_values(&tube));
    for k in 0..7 {
        assert!(
            b[k] > t[k],
            "a tube with rounded corners holds less than the box of the same plates: {k}"
        );
    }
    // Bredt on the sharp midline contour: 2 t Bm^2 Hm^2 / (Bm + Hm), Bm = B - t, Hm = H - t
    assert_eq!(
        b[7],
        (2.0 * 10.0 * (190.0 * 190.0) * (290.0 * 290.0)) / (190.0 + 290.0)
    );
    assert_ne!(
        b[7], t[7],
        "the rounded midline contour changes the torsion constant"
    );
    for s in [&boxed, &tube] {
        assert_eq!(
            (s.i_w, s.a_vz, s.a_vy, s.a_w, s.y_o),
            (None, None, None, None, None)
        );
    }
}

/// A tube with no radius has the section of the box of the same B, H and t, bit for bit: both
/// are the closed forms at zero radii, evaluated exactly. Only the mark differs.
#[test]
fn a_tube_with_no_radius_has_the_boxs_section_and_no_mark() {
    let (sharp, boxed) = (
        build_rhs("S", 200.0, 300.0, 10.0, 0.0, false),
        build_rhs("S", 200.0, 300.0, 10.0, 0.0, true),
    );
    assert!(matches!(
        sharp.shape,
        Shape::Rhs { built_up: false, r, .. } if r == 0.0
    ));
    assert!(matches!(boxed.shape, Shape::Rhs { built_up: true, .. }));
    let bits = |s: &Section| tube_values(s).map(f64::to_bits);
    assert_eq!(bits(&sharp), bits(&boxed));
}

/// The refusals of a rectangular tube's radius, in the reference's words (`RHS_*` in
/// properties_parts/hollow.py): a radius below the wall, a radius that leaves no flat, and a box
/// with one. The positive arms are built, including a tube with r of 0 (sharp corners) and the
/// boundaries r = t and 2 r just under the short side.
#[test]
fn a_tubes_radius_is_refused_in_the_references_words() {
    let rhs = |is_box: bool, r: f64| {
        let shape: Shape = serde_json::from_value(serde_json::json!(
            {"kind": "rhs", "b": 200.0, "h": 300.0, "t": 10.0, "r": r, "box": is_box}
        ))
        .expect("a shape");
        build("T", &shape)
    };
    assert!(
        rhs(false, 0.0).is_ok(),
        "r of 0 is a tube with sharp corners"
    );
    assert_eq!(
        rhs(false, 9.99).err(),
        Some(RHS_RADIUS_BELOW_WALL.to_string())
    );
    assert_eq!(
        rhs(false, 100.0).err(),
        Some(RHS_RADIUS_NO_FLAT.to_string())
    );
    assert_eq!(rhs(true, 20.0).err(), Some(RHS_BOX_RADIUS.to_string()));
    assert!(
        rhs(false, 10.0).is_ok(),
        "r = t leaves a sharp inside corner"
    );
    assert!(rhs(false, f64::from_bits(100.0_f64.to_bits() - 1)).is_ok());
    assert!(rhs(true, 0.0).is_ok());
}

/// A cold-formed C with h at or below t has no web and is refused in the reference's words; one
/// just above it builds.
#[test]
fn a_cold_formed_c_with_h_at_or_below_t_is_refused_by_name() {
    let c = |h: f64| {
        build(
            "C",
            &Shape::C {
                h,
                b: 74.0,
                t: 1.96,
                g: 20.8,
            },
        )
    };
    assert_eq!(c(1.96).err(), Some(COLD_FORMED_C_NO_WEB.to_string()));
    assert_eq!(c(1.0).err(), Some(COLD_FORMED_C_NO_WEB.to_string()));
    assert!(c(200.0).is_ok());
}

/// The closed forms at zero radii are the sharp box's, as the reference's
/// `_tube_closed_forms` is (etere's tests/test_tube_corner.py): the tube formulas, evaluated exactly,
/// give the box builder's doubles to within rounding.
#[test]
fn the_tube_closed_forms_at_zero_radii_are_the_sharp_box() {
    let (b, h, t, zero) = (
        Exact::of(200.0),
        Exact::of(300.0),
        Exact::of(10.0),
        Exact::int(0),
    );
    let got = tube_closed_forms(&b, &h, &t, &zero, &zero, &zero).map(|x| x.to_f64());
    let boxed = build_rhs("B", 200.0, 300.0, 10.0, 0.0, true);
    let want = [
        boxed.a,
        boxed.i_y,
        boxed.i_z,
        boxed.w_el_y,
        boxed.w_el_z,
        boxed.w_pl_y,
        boxed.w_pl_z,
        boxed.i_t.expect("I_T"),
    ];
    for (k, (g, w)) in got.iter().zip(want).enumerate() {
        assert!(
            (g - w).abs() <= 1e-12 * w.abs(),
            "property {k}: {g} against {w}"
        );
    }
}

/// Circle: area + the textbook shape factor 16/(3π).
#[test]
fn circle_shape_factor() {
    let s = build_circle("bar100", 100.0);
    assert!((s.a - PI * 2500.0).abs() < 1e-9);
    let sf = s.w_pl_y / s.w_el_y;
    assert!((sf - 16.0 / (3.0 * PI)).abs() < 1e-12, "shape factor {sf}");
}

/// Position invariance: a channel of the same h/b/t_w/t_f as an I has IDENTICAL A/I_y/W_el_y/
/// W_pl_y/A_vz/A_vy/I_T (etere tests/test_properties.py::
/// test_channel_position_invariant_properties_match_the_doubly_symmetric_i_exactly); I_z is
/// position-dependent and must differ. I_w and y_o are not comparable (the channel's shear centre
/// is off its centroid, and `channel_warping_properties` is another formula than
/// `doubly_symmetric_I`'s I_w = I_z·(h−t_f)²/4), so they are only asserted computed;
/// `channel_warping_properties_hand_calc_oracle` below is their anchor.
#[test]
fn channel_position_invariant_matches_i_section() {
    let i = build_i_section("SYN-I", 400.0, 180.0, 10.0, 14.0, 0.0);
    let u = build_u_section("SYN-U", 400.0, 180.0, 10.0, 14.0);
    assert_eq!(u.a, i.a);
    assert_eq!(u.i_y, i.i_y);
    assert_eq!(u.w_el_y, i.w_el_y);
    assert_eq!(u.w_pl_y, i.w_pl_y);
    assert_eq!(u.a_vz, i.a_vz);
    assert_eq!(u.a_vy, i.a_vy);
    assert_eq!(u.i_t, i.i_t);
    assert!(
        (u.i_z - i.i_z).abs() / i.i_z > 1e-2,
        "I_z must differ (position-dependent)"
    );
    assert!(u.i_w.is_some(), "channel I_w is computed");
    assert!(u.y_o.is_some(), "channel y_o is computed");
}

/// etere tests/test_channel_axial_buckling.py::test_new_section_properties_hand_calc_oracle /
/// test_channel_warping_properties_e0_and_y_o_hand_calc_oracle /
/// test_build_channel_section_i_w_y_o_match_the_standalone_helper: reference fixture
/// "UZ-104T7012B" (h=104mm, b=70mm, t_w=t_f=1.2mm): I_w=2.8153e8 mm^6, y_o=47.765mm
/// (e0=27.830mm). The Section-builder path and the standalone helper must agree exactly.
#[test]
fn channel_warping_properties_hand_calc_oracle() {
    let (e0, y_o, i_w) = channel_warping_properties(104.0, 70.0, 1.2, 1.2);
    assert!((e0 - 27.830).abs() < 1e-3, "e0={e0}");
    assert!((y_o - 47.765).abs() < 1e-3, "y_o={y_o}");
    assert!((i_w - 2.8153e8).abs() / 2.8153e8 < 1e-3, "I_w={i_w}");

    let sec = build_u_section("UZ-104T7012B", 104.0, 70.0, 1.2, 1.2);
    assert_eq!(sec.i_w.unwrap(), i_w); // Section-builder path must agree EXACTLY, no drift
    assert_eq!(sec.y_o.unwrap(), y_o);
}

/// AISC C15x33.9 nominal plate dims (in): h=15.0, b=3.40, t_w=0.400, t_f=0.650. The position-
/// invariant properties match the catalogue (Ix=315in⁴, Sx=42.0in³, Zx=50.8in³ to <1%; A~10.0in²
/// to 2%) (etere tests/test_properties.py::
/// test_channel_matches_aisc_c15x33_9_position_invariant_to_1pct); I_z and W_pl_z run over 2% off
/// the REAL tapered channel (asserted below): a disclosed limit of the uniform-thickness model, not
/// a formula error.
#[test]
fn channel_c15x33_9_benchmark() {
    let s = build_u_section("C15x33.9", 15.0 * IN, 3.40 * IN, 0.400 * IN, 0.650 * IN);
    let in2 = IN * IN;
    let in3 = in2 * IN;
    let in4 = in3 * IN;
    assert!((s.a / in2 - 9.90).abs() < 1e-6, "A={} in²", s.a / in2); // this module's own formula
    assert!(
        (s.a / in2 - 10.0).abs() / 10.0 < 0.02,
        "A={} in² vs catalogue",
        s.a / in2
    );
    assert!(
        (s.i_y / in4 - 315.0).abs() / 315.0 < 0.01,
        "I_y={} in⁴",
        s.i_y / in4
    );
    assert!(
        (s.w_el_y / in3 - 42.0).abs() / 42.0 < 0.01,
        "W_el_y={} in³",
        s.w_el_y / in3
    );
    assert!(
        (s.w_pl_y / in3 - 50.8).abs() / 50.8 < 0.01,
        "W_pl_y={} in³",
        s.w_pl_y / in3
    );
    // position-dependent, this module's own formula: no other test or script re-derives it, so
    // this assertion pins the value
    assert!(
        (s.i_z / in4 - 9.836).abs() < 1e-3,
        "I_z={} in⁴",
        s.i_z / in4
    );
    assert!(
        (s.w_pl_z / in3 - 6.977).abs() < 1e-3,
        "W_pl_z={} in³",
        s.w_pl_z / in3
    );
    // vs the real (tapered) catalogue value, outside 2% as disclosed and expected:
    assert!((s.i_z / in4 - 8.07).abs() / 8.07 > 0.02);
    assert!((s.w_pl_z / in3 - 6.19).abs() / 6.19 > 0.02);
}

/// The equal-area PNA split leaves A/2 on each side, whether the PNA lies in the web or in the
/// flanges only; no catalogue value is involved (etere tests/test_properties.py::
/// test_channel_w_pl_z_pna_split_is_area_self_consistent).
#[test]
fn channel_pna_split_is_area_self_consistent() {
    for (h, b, t_w, t_f) in [
        (15.0 * IN, 3.40 * IN, 0.400 * IN, 0.650 * IN),
        (200.0, 75.0, 8.5, 11.5),
        (100.0, 50.0, 4.0, 6.0),
    ] {
        let h_w = h - 2.0 * t_f;
        let a = 2.0 * b * t_f + h_w * t_w;
        let x_pna = if h * t_w >= a / 2.0 {
            a / (2.0 * h)
        } else {
            t_w + (a / 2.0 - h * t_w) / (2.0 * t_f)
        };
        let mut left = h * if x_pna < t_w { x_pna } else { t_w };
        if x_pna > t_w {
            left += 2.0 * t_f * (x_pna - t_w);
        }
        assert!(
            (left - a / 2.0).abs() < 1e-9,
            "left={left} vs A/2={}",
            a / 2.0
        );
    }
}

/// The dispatcher's 'u' arm reproduces `build_u_section` exactly (mirrors `inches_match_mm`).
#[test]
fn dispatched_u_matches_build_u_section() {
    let shape = Shape::U {
        h: 0.4,
        b: 0.18,
        t_w: 0.01,
        t_f: 0.014,
    };
    let a = build_in("chan", &shape, "m").unwrap();
    let b = build_u_section("chan", 400.0, 180.0, 10.0, 14.0);
    assert_eq!(a.a, b.a);
    assert_eq!(a.i_z, b.i_z);
    assert!(matches!(a.geometry_type, GeometryType::Channel));
}
