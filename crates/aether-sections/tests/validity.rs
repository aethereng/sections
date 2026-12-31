//! Shapes whose dimensions make no section, refused by [`check`] and by [`outline`] in the same
//! words, which name the dimension, and by [`build`]; and shapes just inside a limit, which all
//! three take.

use aether_sections::{Shape, build, check, fibre_moment, outline, wagner};

/// Shapes at or past a limit are refused by the named dimension; shapes just inside some limits draw.
#[test]
fn a_shape_with_no_section_in_it_is_refused_by_its_dimensions() {
    let i = |h, b, t_w, t_f, r| Shape::I { h, b, t_w, t_f, r };
    let rhs = |b, h, t, r| Shape::Rhs {
        b,
        h,
        t,
        r,
        built_up: false,
    };
    let l = |h, b, t, r| Shape::L { h, b, t, r };
    let refused: [(Shape, &str); 17] = [
        (l(0.1, 0.1, 0.1, 0.0), "its thickness t plus its radius r"),
        (
            l(0.1, 0.07, 0.03, 0.04),
            "its thickness t plus its radius r 0.07 is not below its leg b 0.07",
        ),
        (l(0.1, 0.07, 0.01, -0.01), "its r is -0.01"),
        (l(0.1, 0.07, 0.0, 0.0), "its t is 0"),
        (Shape::Rect { b: 0.0, h: 0.4 }, "its b is 0"),
        (Shape::Circle { d: -1.0 }, "its d is -1"),
        (
            Shape::Rect {
                b: f64::NAN,
                h: 0.4,
            },
            "its b is NaN",
        ),
        (Shape::Chs { d: 0.2, t: 0.1 }, "twice its wall t"),
        (
            i(0.3, 0.15, 0.15, 0.01, 0.0),
            "its web t_w plus two radii r",
        ),
        (
            i(0.3, 0.15, 0.05, 0.01, 0.05),
            "its web t_w plus two radii r",
        ),
        (
            i(0.3, 0.15, 0.007, 0.15, 0.0),
            "two flanges t_f plus two radii r",
        ),
        (i(0.3, 0.15, 0.007, 0.01, -0.001), "its r is -0.001"),
        (rhs(0.2, 0.1, 0.05, 0.0), "twice its wall t"),
        (rhs(0.2, 0.1, 0.008, 0.005), "below its wall t"),
        (rhs(0.2, 0.1, 0.008, 0.05), "twice its corner radius r"),
        (
            Shape::U {
                h: 0.2,
                b: 0.008,
                t_w: 0.008,
                t_f: 0.01,
            },
            "its web t_w",
        ),
        (
            Shape::C {
                h: 0.1,
                b: 0.06,
                t: 0.0012,
                g: 0.0012,
            },
            "its wall t",
        ),
    ];
    for (shape, words) in &refused {
        let Err(why) = outline(shape) else {
            panic!("{shape:?} drew an outline");
        };
        assert!(why.contains(words), "{shape:?}: {why}");
        assert_eq!(check(shape), Err(why), "{shape:?}");
        assert!(build("s", shape).is_err(), "{shape:?} was built");
    }
    // just inside a limit
    for shape in [
        Shape::Chs { d: 0.2, t: 0.0999 },
        i(0.3, 0.15, 0.05, 0.01, 0.0499),
        rhs(0.2, 0.1, 0.008, 0.008),
        rhs(0.2, 0.1, 0.008, 0.0499),
        Shape::U {
            h: 0.2,
            b: 0.0081,
            t_w: 0.008,
            t_f: 0.0999,
        },
        Shape::C {
            h: 0.1,
            b: 0.06,
            t: 0.0012,
            g: 0.0013,
        },
        l(0.1, 0.07, 0.0699, 0.0),
        l(0.1, 0.07, 0.03, 0.0399),
    ] {
        check(&shape).unwrap_or_else(|why| panic!("{shape:?} is refused: {why}"));
        outline(&shape).unwrap_or_else(|why| panic!("{shape:?} is refused: {why}"));
    }
}

/// A pole and a shear centre with a coordinate that is no number are refused, not answered with one.
#[test]
fn a_point_that_is_not_finite_is_refused() {
    let shape = Shape::U {
        h: 200.0,
        b: 80.0,
        t_w: 6.0,
        t_f: 10.0,
    };
    for at in [[f64::NAN, 0.0], [0.0, f64::INFINITY]] {
        let pole = fibre_moment(&shape, at).unwrap_err();
        assert!(pole.starts_with("the pole ["), "{pole}");
        let centre = wagner(&shape, at).unwrap_err();
        assert!(centre.starts_with("the shear centre ["), "{centre}");
    }
}
