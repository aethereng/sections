//! A shape's area integrals `∫ y^m z^n dA`, exact, and its fibre moment `I_n`.
//!
//! The section's plane has y along the flange width `b` and z along the depth `h`; a channel's
//! flanges run from its web towards +y. A shape is a signed sum of pieces: axis-aligned rectangles,
//! and quarter discs for a fillet, a rounded corner or a round section. Each piece's integral is a
//! closed form in its dimensions and π, π taken as the reference's 51-digit decimal
//! ([`crate::shape_builders`]), so every integral is exact and a property is rounded to a double
//! once, as the builders round theirs. A root fillet is the r × r square at the web-flange junction
//! (an angle's between its legs) less its quarter disc; a rounded corner of a tube is a square corner
//! less the same.

use crate::exact::Exact;
use crate::shape::Shape;
use crate::shape_builders::pi_decimal;
use crate::validity::{a_point, check};

/// One piece of a shape's area.
enum Piece {
    /// The rectangle `y` in `[y[0], y[1]]`, `z` in `[z[0], z[1]]`.
    Rect { y: [Exact; 2], z: [Exact; 2] },
    /// The quarter disc of radius `r` about the point `c`, on the side `side` (each +1 or -1) of
    /// its centre along y and along z.
    Quarter {
        c: [Exact; 2],
        r: Exact,
        side: [i64; 2],
    },
}

/// A shape's area as signed pieces, laid as [`Area::of`] states, with its centroid.
pub(crate) struct Area {
    pieces: Vec<(bool, Piece)>,
    centroid: [Exact; 2],
}

fn n(k: i64) -> Exact {
    Exact::int(k)
}

fn neg(x: &Exact) -> Exact {
    n(0) - x
}

/// `x` to the power `k`, by products.
fn pow(x: &Exact, k: u32) -> Exact {
    (0..k).fold(n(1), |acc, _| acc * x)
}

/// The binomial coefficient `C(m, i)`, for the degrees an integral here takes.
fn choose(m: u32, i: u32) -> i64 {
    (0..i).fold(1, |acc, k| acc * i64::from(m - k) / i64::from(k + 1))
}

/// The scale every integral here is held at. The odd part of each denominator an integral of degree
/// up to 4 takes, a rectangle's `(m + 1)(n + 1)` and a quarter disc's, divides 45, so on the
/// dimensions of doubles both parts of a [`Moment`] stay dyadic and a sum multiplies no
/// denominators. The value is exact at any scale; the scale only keeps the sums short.
const SCALE: i64 = 45;

/// `(rational + pi · π) / SCALE`, π the reference's 51-digit decimal.
#[derive(Clone)]
pub(crate) struct Moment {
    rational: Exact,
    pi: Exact,
}

impl Moment {
    fn zero() -> Moment {
        Moment {
            rational: n(0),
            pi: n(0),
        }
    }

    /// `self + k · o`.
    fn plus(&self, k: i64, o: &Moment) -> Moment {
        Moment {
            rational: &self.rational + n(k) * &o.rational,
            pi: &self.pi + n(k) * &o.pi,
        }
    }

    /// `SCALE` times the value: a ratio of two of these is the ratio of the values.
    pub(crate) fn scaled(&self) -> Exact {
        &self.rational + &self.pi * pi_decimal()
    }

    /// The value itself.
    pub(crate) fn value(&self) -> Exact {
        self.scaled() / n(SCALE)
    }
}

/// `SCALE · num / den` for a fraction whose denominator's odd part divides `SCALE · num`, so the
/// result is dyadic (exact either way).
fn at_scale(num: i64, den: i64) -> Exact {
    let gcd = |mut a: i64, mut b: i64| {
        while b != 0 {
            (a, b) = (b, a % b);
        }
        a.abs()
    };
    let g = gcd(SCALE * num, den);
    n(SCALE * num / g) / n(den / g)
}

/// `∫₀^{π/2} cos^i θ sin^j θ dθ / (i + j + 2)`, the quarter disc's weight, as `(num, den, π)`: the
/// fraction, times π where the flag is set. The integral by the reduction `(i - 1)/(i + j)` on
/// either power.
fn quarter_weight(i: u32, j: u32) -> (i64, i64, bool) {
    fn turn(i: u32, j: u32) -> (i64, i64, bool) {
        let (i64i, i64j) = (i64::from(i), i64::from(j));
        if i >= 2 {
            let (a, b, p) = turn(i - 2, j);
            return (a * (i64i - 1), b * (i64i + i64j), p);
        }
        if j >= 2 {
            let (a, b, p) = turn(i, j - 2);
            return (a * (i64j - 1), b * (i64i + i64j), p);
        }
        match (i, j) {
            (0, 0) => (1, 2, true),
            (1, 1) => (1, 2, false),
            _ => (1, 1, false),
        }
    }
    let (a, b, p) = turn(i, j);
    (a, b * i64::from(i + j + 2), p)
}

/// The interval from `lo` to `hi` on the side `s` of 0: `[lo, hi]`, or `[-hi, -lo]` for `s` -1.
fn span(s: i64, lo: &Exact, hi: &Exact) -> [Exact; 2] {
    if s > 0 {
        [lo.clone(), hi.clone()]
    } else {
        [neg(hi), neg(lo)]
    }
}

impl Piece {
    /// `∫ (y - at_y)^m (z - at_z)^n dA` over the piece.
    fn moment(&self, at: &[Exact; 2], m: u32, k: u32) -> Moment {
        match self {
            Piece::Rect { y, z } => {
                let side = |v: &[Exact; 2], a: &Exact, p: u32| {
                    pow(&(&v[1] - a), p + 1) - pow(&(&v[0] - a), p + 1)
                };
                let weight = at_scale(1, i64::from((m + 1) * (k + 1)));
                Moment {
                    rational: side(y, &at[0], m) * side(z, &at[1], k) * weight,
                    pi: n(0),
                }
            }
            Piece::Quarter { c, r, side } => {
                let powers = |x: &Exact, top: u32| -> Vec<Exact> {
                    let mut out = vec![n(1)];
                    for p in 0..top {
                        let next = &out[p as usize] * x;
                        out.push(next);
                    }
                    out
                };
                let (py, pz) = (powers(&(&c[0] - &at[0]), m), powers(&(&c[1] - &at[1]), k));
                let pr = powers(r, m + k + 2);
                let mut sum = Moment::zero();
                for i in 0..=m {
                    for j in 0..=k {
                        let sign = side[0].pow(i) * side[1].pow(j);
                        let (num, den, with_pi) = quarter_weight(i, j);
                        let coef = choose(m, i) * choose(k, j) * sign * num;
                        let term = at_scale(coef, den)
                            * &pr[(i + j + 2) as usize]
                            * &py[(m - i) as usize]
                            * &pz[(k - j) as usize];
                        if with_pi {
                            sum.pi = sum.pi + term;
                        } else {
                            sum.rational = sum.rational + term;
                        }
                    }
                }
                sum
            }
        }
    }
}

/// The four quarters of the disc of radius `r` about `c`, signed `add`.
fn disc(out: &mut Vec<(bool, Piece)>, add: bool, c: [Exact; 2], r: &Exact) {
    for side in [[1, 1], [-1, 1], [-1, -1], [1, -1]] {
        let (c, r) = (c.clone(), r.clone());
        out.push((add, Piece::Quarter { c, r, side }));
    }
}

/// A `b` by `h` rectangle about the origin with corners of radius `r`, signed `add`: the rectangle,
/// less each corner's square, with the corner's quarter disc put back.
fn rounded(out: &mut Vec<(bool, Piece)>, add: bool, b: &Exact, h: &Exact, r: &Exact) {
    let (y, z) = (b / n(2), h / n(2));
    out.push((
        add,
        Piece::Rect {
            y: [neg(&y), y.clone()],
            z: [neg(&z), z.clone()],
        },
    ));
    if r.is_zero() {
        return;
    }
    let (yc, zc) = (&y - r, &z - r);
    for side in [[1, 1], [-1, 1], [-1, -1], [1, -1]] {
        let square = Piece::Rect {
            y: span(side[0], &yc, &y),
            z: span(side[1], &zc, &z),
        };
        out.push((!add, square));
        let c = [n(side[0]) * &yc, n(side[1]) * &zc];
        out.push((
            add,
            Piece::Quarter {
                c,
                r: r.clone(),
                side,
            },
        ));
    }
}

/// An I's flanges and web about its centre, and its four root fillets: each the r × r square in
/// the junction's corner less the quarter disc of radius r beyond it.
fn i_pieces(out: &mut Vec<(bool, Piece)>, [h, b, t_w, t_f, r]: [Exact; 5]) {
    let (face, tip, web) = (&h / n(2), &b / n(2), &t_w / n(2));
    let inner = &face - &t_f;
    for s in [1, -1] {
        let flange = Piece::Rect {
            y: [neg(&tip), tip.clone()],
            z: span(s, &inner, &face),
        };
        out.push((true, flange));
    }
    out.push((
        true,
        Piece::Rect {
            y: [neg(&web), web.clone()],
            z: [neg(&inner), inner.clone()],
        },
    ));
    if r.is_zero() {
        return;
    }
    let (reach, foot) = (&web + &r, &inner - &r);
    for side in [[1, 1], [-1, 1], [-1, -1], [1, -1]] {
        let square = Piece::Rect {
            y: span(side[0], &web, &reach),
            z: span(side[1], &foot, &inner),
        };
        out.push((true, square));
        let c = [n(side[0]) * &reach, n(side[1]) * &foot];
        let side = [-side[0], side[1]];
        out.push((
            false,
            Piece::Quarter {
                c,
                r: r.clone(),
                side,
            },
        ));
    }
}

/// An angle's two legs from the outside of its corner, and its root fillet: the r × r square in the
/// corner between them less the quarter disc of radius r beyond it.
fn l_pieces(out: &mut Vec<(bool, Piece)>, [h, b, t, r]: [Exact; 4]) {
    rects(
        out,
        vec![[n(0), b, n(0), t.clone()], [n(0), t.clone(), t.clone(), h]],
    );
    if r.is_zero() {
        return;
    }
    let reach = &t + &r;
    rects(out, vec![[t.clone(), reach.clone(), t, reach.clone()]]);
    out.push((
        false,
        Piece::Quarter {
            c: [reach.clone(), reach],
            r,
            side: [-1, -1],
        },
    ));
}

/// Rectangles `[y0, y1] × [z0, z1]`, each added.
fn rects(out: &mut Vec<(bool, Piece)>, list: Vec<[Exact; 4]>) {
    for [y0, y1, z0, z1] in list {
        out.push((
            true,
            Piece::Rect {
                y: [y0, y1],
                z: [z0, z1],
            },
        ));
    }
}

impl Area {
    /// `shape`'s pieces. A rectangle, a round section, an I and a tube lie about their centre; a
    /// channel and a lipped channel stand with the web's back on y = 0 and are symmetric about
    /// z = 0; an angle stands with its corner's outside on the origin. The shape is not checked
    /// here: [`check`] it first.
    pub(crate) fn of(shape: &Shape) -> Area {
        let e = Exact::of;
        let mut p = Vec::new();
        match *shape {
            Shape::Rect { b, h } => rounded(&mut p, true, &e(b), &e(h), &n(0)),
            Shape::Circle { d } => disc(&mut p, true, [n(0), n(0)], &(e(d) / n(2))),
            Shape::Chs { d, t } => {
                let r = e(d) / n(2);
                disc(&mut p, true, [n(0), n(0)], &r);
                disc(&mut p, false, [n(0), n(0)], &(&r - e(t)));
            }
            Shape::I { h, b, t_w, t_f, r } => i_pieces(&mut p, [h, b, t_w, t_f, r].map(e)),
            Shape::Rhs { b, h, t, r, .. } => {
                let (b, h, t, r) = (e(b), e(h), e(t), e(r));
                let inside = if r.is_zero() { n(0) } else { &r - &t };
                rounded(&mut p, true, &b, &h, &r);
                let wall = n(2) * &t;
                rounded(&mut p, false, &(&b - &wall), &(&h - &wall), &inside);
            }
            Shape::U { h, b, t_w, t_f } => {
                let (face, b, t_w) = (e(h) / n(2), e(b), e(t_w));
                let inner = &face - e(t_f);
                rects(
                    &mut p,
                    vec![
                        [n(0), t_w.clone(), neg(&face), face.clone()],
                        [t_w.clone(), b.clone(), inner.clone(), face.clone()],
                        [t_w, b, neg(&face), neg(&inner)],
                    ],
                );
            }
            Shape::C { h, b, t, g } => {
                let (f, b, t, g) = (e(h) / n(2), e(b), e(t), e(g));
                let (lip, wall, back) = (&f - &g, &f - &t, &b - &t);
                rects(
                    &mut p,
                    vec![
                        [n(0), t.clone(), neg(&f), f.clone()],
                        [t.clone(), b.clone(), wall.clone(), f.clone()],
                        [t.clone(), b.clone(), neg(&f), neg(&wall)],
                        [back.clone(), b.clone(), lip.clone(), wall.clone()],
                        [back, b, neg(&wall), neg(&lip)],
                    ],
                );
            }
            Shape::L { h, b, t, r } => l_pieces(&mut p, [h, b, t, r].map(e)),
        }
        let origin = [n(0), n(0)];
        let sum = |m, k| signed_sum(&p, &origin, m, k).scaled();
        let area = sum(0, 0);
        let centroid = [sum(1, 0) / &area, sum(0, 1) / &area];
        Area {
            pieces: p,
            centroid,
        }
    }

    /// The centroid, from the origin [`Area::of`] lays the pieces about.
    pub(crate) fn centroid(&self) -> &[Exact; 2] {
        &self.centroid
    }

    /// `∫ y^m z^n dA` about the point `offset` from the centroid.
    pub(crate) fn about(&self, offset: &[Exact; 2], m: u32, k: u32) -> Moment {
        let at = [
            &self.centroid[0] + &offset[0],
            &self.centroid[1] + &offset[1],
        ];
        signed_sum(&self.pieces, &at, m, k)
    }

    /// `∫ y^m z^n dA` about the origin [`Area::of`] lays the pieces about, itself.
    pub(crate) fn about_origin(&self, m: u32, k: u32) -> Exact {
        signed_sum(&self.pieces, &[n(0), n(0)], m, k).value()
    }

    /// The integrals about the point `offset` from the centroid up to `degree`, held as [`Raised`]
    /// states.
    pub(crate) fn raised(&self, offset: &[Exact; 2], degree: u32) -> Raised {
        let raw: Vec<Vec<Exact>> = (0..=degree)
            .map(|m| (0..=degree - m).map(|k| self.about_origin(m, k)).collect())
            .collect();
        let area = raw[0][0].clone();
        let at = [
            neg(&(&raw[1][0] + &area * &offset[0])),
            neg(&(&raw[0][1] + &area * &offset[1])),
        ];
        Raised { area, at, raw }
    }
}

/// A shape's integrals about a point, each times a power of its area `A`: `A^(m+n) ∫ y^m z^n dA`.
/// The centroid is the first moments over the area, and a fillet puts π in both, so an integral about
/// it holds a denominator that grows with each power. Times `A^(m+n)` it is a sum of products of the
/// integrals about the origin, and a property takes one division at its end. An angle, which has a
/// fillet and a centroid off the origin, is read so.
pub(crate) struct Raised {
    pub(crate) area: Exact,
    /// The point, from the origin, times `-A`.
    at: [Exact; 2],
    /// `∫ y^m z^n dA` about the origin, by `m` and `n`.
    raw: Vec<Vec<Exact>>,
}

impl Raised {
    /// `A^(m+n) ∫ y^m z^n dA` about the point.
    pub(crate) fn times_area(&self, m: u32, k: u32) -> Exact {
        let mut sum = n(0);
        for i in 0..=m {
            for j in 0..=k {
                let term = n(choose(m, i) * choose(k, j))
                    * pow(&self.at[0], m - i)
                    * pow(&self.at[1], k - j)
                    * pow(&self.area, i + j)
                    * &self.raw[i as usize][j as usize];
                sum = sum + term;
            }
        }
        sum
    }
}

fn signed_sum(pieces: &[(bool, Piece)], at: &[Exact; 2], m: u32, k: u32) -> Moment {
    pieces.iter().fold(Moment::zero(), |acc, (add, piece)| {
        acc.plus(if *add { 1 } else { -1 }, &piece.moment(at, m, k))
    })
}

/// `shape`'s fibre moment `I_n = ∫ r⁴ dA − I_p² / A` about the pole `[y0, z0]` from its centroid,
/// `r` the distance from the pole and `I_p = ∫ r² dA`, in the shape's own length unit to the sixth
/// power: a twist rate `τ` stretches a fibre by `r² τ² / 2`, and `E I_n τ⁴ / 8` is what that
/// stretch stores once the axial strain has settled at its mean. Exact, rounded once. The pole is
/// the caller's: it reads no shear centre. Refuses a shape [`check`] refuses, in its words, and a pole
/// that is not finite.
pub fn fibre_moment(shape: &Shape, pole: [f64; 2]) -> Result<f64, String> {
    check(shape)?;
    a_point("pole", pole)?;
    let area = Area::of(shape);
    let pole = pole.map(Exact::of);
    if matches!(shape, Shape::L { .. }) {
        let i = area.raised(&pole, 4);
        let r4 = i.times_area(4, 0) + n(2) * i.times_area(2, 2) + i.times_area(0, 4);
        let polar = i.times_area(2, 0) + i.times_area(0, 2);
        // r4 is held times A⁴ and polar times A²
        let value = (&i.area * r4 - &polar * &polar) / pow(&i.area, 5);
        return Ok(value.to_f64());
    }
    let i = |m, k| area.about(&pole, m, k);
    let polar = i(2, 0).plus(1, &i(0, 2)).scaled();
    let r4 = i(4, 0).plus(2, &i(2, 2)).plus(1, &i(0, 4)).scaled();
    // each held at SCALE: r4 − polar² / A is (R4 − P² / A') / SCALE
    let value = (r4 - &polar * &polar / i(0, 0).scaled()) / n(SCALE);
    Ok(value.to_f64())
}
