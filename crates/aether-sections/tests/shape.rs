//! A shape as a file writes it, and its lengths through a change of unit.

use aether_sections::Shape;

#[test]
fn a_kind_reads_the_names_written_in_a_file_and_refuses_another() {
    let read = |text: &str| serde_json::from_str::<Shape>(text);
    let i = read(r#"{"kind":"i","h":0.3,"b":0.15,"t_w":0.0071,"t_f":0.0107,"r":0.015}"#).unwrap();
    assert!(matches!(i, Shape::I { r, .. } if r == 0.015));
    // an absent radius reads as a sharp junction, written back as 0; a stated one stays stated
    let plain = read(r#"{"kind":"i","h":0.3,"b":0.15,"t_w":0.0071,"t_f":0.0107}"#).unwrap();
    assert_eq!(
        serde_json::to_string(&plain).unwrap(),
        r#"{"kind":"i","h":0.3,"b":0.15,"t_w":0.0071,"t_f":0.0107,"r":0.0}"#
    );
    assert_eq!(
        serde_json::to_string(&i).unwrap(),
        r#"{"kind":"i","h":0.3,"b":0.15,"t_w":0.0071,"t_f":0.0107,"r":0.015}"#
    );
    let l = read(r#"{"kind":"l","h":0.1,"b":0.07,"t":0.01}"#).unwrap();
    assert_eq!(l.kind(), "l");
    assert_eq!(
        serde_json::to_string(&l).unwrap(),
        r#"{"kind":"l","h":0.1,"b":0.07,"t":0.01,"r":0.0}"#
    );
    for (text, why) in [
        (r#"{"kind":"z","h":0.3}"#, "unknown variant"),
        (
            r#"{"kind":"rect","b":0.2,"h":0.4,"t":0.1}"#,
            "unknown field",
        ),
        (r#"{"kind":"rect","b":0.2}"#, "missing field"),
    ] {
        let e = read(text).expect_err(text).to_string();
        assert!(e.contains(why), "{text}: {e}");
    }
}

#[test]
fn a_scale_reaches_every_length() {
    let f = 0.0254;
    let cases = [
        Shape::Rect { b: 2.0, h: 4.0 },
        Shape::Circle { d: 2.0 },
        Shape::Chs { d: 2.0, t: 0.1 },
        Shape::I {
            h: 8.5,
            b: 8.11,
            t_w: 0.4,
            t_f: 0.685,
            r: 0.395,
        },
        Shape::Rhs {
            b: 8.0,
            h: 4.0,
            t: 0.3,
            r: 0.6,
            built_up: false,
        },
        Shape::U {
            h: 8.0,
            b: 3.0,
            t_w: 0.3,
            t_f: 0.4,
        },
        Shape::C {
            h: 4.0,
            b: 2.4,
            t: 0.05,
            g: 0.5,
        },
        Shape::L {
            h: 4.0,
            b: 3.0,
            t: 0.4,
            r: 0.38,
        },
    ];
    for shape in cases {
        let authored = serde_json::to_value(shape).unwrap();
        let written = serde_json::to_value(shape.scaled(f)).unwrap();
        let mut seen = 0;
        for (k, v) in authored.as_object().unwrap() {
            // the kind, and whether a tube is a box, are not lengths
            if k == "kind" || k == "box" {
                assert_eq!(&written[k], v, "{shape:?}.{k}");
                continue;
            }
            assert_eq!(
                written[k].as_f64().unwrap().to_bits(),
                (v.as_f64().unwrap() * f).to_bits(),
                "{shape:?}.{k}"
            );
            seen += 1;
        }
        assert!(seen >= 1, "{shape:?} had no length to read");
    }
}
