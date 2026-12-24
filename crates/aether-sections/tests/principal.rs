//! A shape on its principal axes: of every kind but the angle, what the calls on its own axes give, bit
//! for bit; of an angle, its outline, its fibre moment, its Wagner coefficients and its section's values
//! on the axes turned from its legs.

use aether_sections::{
    Shape, Turn, build, fibre_moment, outline, principal_fibre_moment, principal_outline,
    principal_turn, principal_wagner, wagner,
};

fn kinds() -> [Shape; 7] {
    [
        Shape::Rect { b: 200.0, h: 400.0 },
        Shape::Circle { d: 120.0 },
        Shape::Chs { d: 200.0, t: 10.0 },
        Shape::I {
            h: 300.0,
            b: 150.0,
            t_w: 7.1,
            t_f: 10.7,
            r: 15.0,
        },
        Shape::Rhs {
            b: 200.0,
            h: 100.0,
            t: 8.0,
            r: 16.0,
            built_up: false,
        },
        Shape::U {
            h: 200.0,
            b: 75.0,
            t_w: 8.5,
            t_f: 11.5,
        },
        Shape::C {
            h: 200.0,
            b: 75.0,
            t: 2.0,
            g: 20.0,
        },
    ]
}

#[test]
fn every_other_kind_stands_on_its_own_axes() {
    let pole = [-21.0, 3.5];
    for shape in kinds() {
        assert_eq!(principal_turn(&shape), Ok(Turn::NONE));
        assert_eq!(principal_outline(&shape), outline(&shape));
        assert_eq!(
            principal_fibre_moment(&shape, pole),
            fibre_moment(&shape, pole)
        );
        assert_eq!(principal_wagner(&shape, pole), wagner(&shape, pole));
        let s = build("s", &shape).unwrap();
        let on = s.on_principal_axes();
        assert_eq!(
            [on.i_y, on.i_z, on.a_s_y, on.a_s_z],
            [s.i_y, s.i_z, s.a_s_y, s.a_s_z]
        );
        assert_eq!(on.shear_centre, s.y_o.map(|y_o| [-y_o, 0.0]), "{shape:?}");
    }
}

#[test]
fn an_angle_stands_on_its_principal_axes() {
    for (h, b, t, r) in [
        (100.0, 65.0, 10.0, 0.0),
        (65.0, 100.0, 10.0, 0.0),
        (80.0, 80.0, 8.0, 0.0),
        (100.0, 75.0, 10.0, 10.0),
    ] {
        let shape = Shape::L { h, b, t, r };
        let s = build("l", &shape).unwrap();
        let on = s.on_principal_axes();
        let turn = principal_turn(&shape).unwrap();
        assert_eq!(turn, s.axes.unwrap().turn);
        // the outline has the section's second moments and no product; a fillet's chords leave slivers
        let drawn = principal_outline(&shape).unwrap().properties();
        let slack = if r == 0.0 { 1e-12 } else { 5e-3 };
        assert!((drawn.iy / on.i_y - 1.0).abs() < slack);
        assert!((drawn.iz / on.i_z - 1.0).abs() < slack);
        assert!(drawn.iyz.abs() < slack * on.i_y);
        assert!(on.i_y > on.i_z, "local y is the major axis");
        // the corner's outside lies towards -y, whichever leg is longer
        let corner = principal_outline(&shape).unwrap().outer[0];
        assert!(corner[0] < 0.0, "{corner:?}");
        // half the thickness in from the corner along each leg is the shear centre
        let centre = on.shear_centre.unwrap();
        let own = turn.to_shape(corner);
        let back = turn.to_shape(centre);
        for k in 0..2 {
            assert!((back[k] - own[k] - t / 2.0).abs() < 1e-12, "{h}x{b}");
        }
        let pole = turn.to_shape(centre);
        assert_eq!(
            principal_fibre_moment(&shape, centre),
            fibre_moment(&shape, pole)
        );
        let on_legs = wagner(&shape, pole).unwrap();
        assert_eq!(
            principal_wagner(&shape, centre).unwrap(),
            turn.to_principal(on_legs)
        );
    }
}

/// An angle past the span of its torsion constant has a turn and draws, and one whose dimensions make
/// no section is refused in the check's words.
#[test]
fn the_turn_builds_no_section() {
    let past = |r| Shape::L {
        h: 100.0,
        b: 70.0,
        t: 5.0,
        r,
    };
    assert!(build("l", &past(12.0)).is_err());
    let turn = principal_turn(&past(12.0)).unwrap();
    let round = turn.to_shape(turn.to_principal([3.0, -7.0]));
    assert!((round[0] - 3.0).abs() < 1e-14 && (round[1] + 7.0).abs() < 1e-14);
    assert!(principal_outline(&past(12.0)).is_ok());
    let why = principal_turn(&past(66.0)).unwrap_err();
    assert!(why.contains("its leg b"), "{why}");
    assert_eq!(principal_outline(&past(66.0)).unwrap_err(), why);
}
