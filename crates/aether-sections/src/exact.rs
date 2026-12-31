//! Exact rational arithmetic on `f64` inputs, rounded once to the nearest double.
//!
//! The reference implementation builds section properties in 60-digit decimal from each plate
//! dimension's exact binary value (`decimal.Decimal(x)`, not its shortest repr) and rounds each
//! property to a double once; float64 rounds at every operation and can land an ulp or more away.
//!
//! Here every finite double is the rational `m * 2^e` and `+ - * /` are exact, so the one rounding
//! is `Exact::to_f64`'s: to nearest, ties to even, as `float(Decimal)` rounds.
//!
//! The two agree wherever the reference's 60-digit rounding cannot reach the 53rd bit: every input
//! but one whose exact value lies within about `1e-58` (relative) of a midpoint between two doubles
//! without being on it.
//!
//! A division by zero, or a non-finite input, gives NaN rather than a panic where the reference
//! raises. [`crate::check`] refuses a dimension that is not above zero before one reaches this module; a
//! single builder, as [`crate::build_u_section`], takes its dimensions as they are.
//!
//! A value is held as `±(num / den) * 2^exp` with `num` odd (or zero) and `den` odd, so the power of
//! two every double carries stays in `exp`: a sum of doubles aligns exponents by a shift and
//! multiplies no denominators, and a denominator grows only by a division.

use std::borrow::Cow;
use std::cmp::Ordering;

mod nat;
mod root;
mod saint_venant;

use nat::Nat;
pub(crate) use saint_venant::tanh_tail;

/// The 51 digits of π that the reference takes, the point after the first.
pub(crate) const PI_DIGITS: &str = "314159265358979323846264338327950288419716939937510";

/// A rational number held exactly, or NaN: `±(num / den) * 2^exp`, `num` odd or zero, `den` odd.
/// Zero is `+0 / 1 * 2^0`.
#[derive(Clone, Debug)]
pub struct Exact {
    neg: bool,
    num: Nat,
    den: Nat,
    exp: i64,
    nan: bool,
}

impl Exact {
    fn nan() -> Exact {
        Exact {
            nan: true,
            ..Exact::int(0)
        }
    }

    /// `±num / den * 2^exp`, the trailing zeros of `num` moved into `exp`, and zero given one sign.
    /// `den` is odd.
    #[inline]
    fn make(neg: bool, num: Nat, den: Nat, exp: i64) -> Exact {
        if num.is_zero() {
            return Exact::int(0);
        }
        let tz = num.trailing_zeros();
        let num = if tz == 0 { num } else { num.shr(tz) };
        Exact {
            neg,
            num,
            den,
            exp: exp + tz as i64,
            nan: false,
        }
    }

    /// `±m * 2^e`, exactly.
    #[inline]
    fn dyadic(neg: bool, m: u64, e: i64) -> Exact {
        if m == 0 {
            return Exact {
                neg: false,
                num: Nat::from_u64(0),
                den: Nat::from_u64(1),
                exp: 0,
                nan: false,
            };
        }
        let tz = m.trailing_zeros();
        Exact {
            neg,
            num: Nat::from_u64(m >> tz),
            den: Nat::from_u64(1),
            exp: e + i64::from(tz),
            nan: false,
        }
    }

    /// The exact value of a double: `m * 2^e`.
    #[inline]
    pub fn of(x: f64) -> Exact {
        if !x.is_finite() {
            return Exact::nan();
        }
        let bits = x.to_bits();
        let neg = bits >> 63 == 1;
        let exp = ((bits >> 52) & 0x7ff) as i64;
        let frac = bits & ((1u64 << 52) - 1);
        if exp == 0 {
            Exact::dyadic(neg, frac, -1074)
        } else {
            Exact::dyadic(neg, frac | (1u64 << 52), exp - 1075)
        }
    }

    /// A small integer, exactly.
    #[inline]
    pub fn int(n: i64) -> Exact {
        Exact::dyadic(n < 0, n.unsigned_abs(), 0)
    }

    /// Whether the value is zero (NaN is not).
    pub fn is_zero(&self) -> bool {
        !self.nan && self.num.is_zero()
    }

    /// The numerators of `self` and `o` over one odd denominator and one exponent:
    /// `(x, y, den, exp)` with `self = x / den * 2^exp` and `o = y / den * 2^exp` in magnitude.
    /// Over one denominator already, and at one exponent, nothing is copied.
    #[inline]
    fn common<'a>(&'a self, o: &'a Exact) -> (Cow<'a, Nat>, Cow<'a, Nat>, Cow<'a, Nat>, i64) {
        let (x, y, den) = if self.den == o.den {
            (
                Cow::Borrowed(&self.num),
                Cow::Borrowed(&o.num),
                Cow::Borrowed(&self.den),
            )
        } else {
            let den = Cow::Owned(self.den.mul(&o.den));
            (
                Cow::Owned(self.num.mul(&o.den)),
                Cow::Owned(o.num.mul(&self.den)),
                den,
            )
        };
        let exp = self.exp.min(o.exp);
        let up = |v: Cow<'a, Nat>, by: i64| {
            if by == 0 {
                v
            } else {
                Cow::Owned(v.shl(by as u64))
            }
        };
        (up(x, self.exp - exp), up(y, o.exp - exp), den, exp)
    }

    #[inline]
    fn signed_add(&self, o: &Exact, o_neg: bool) -> Exact {
        if self.nan || o.nan {
            return Exact::nan();
        }
        if o.num.is_zero() {
            return self.clone();
        }
        if self.num.is_zero() {
            return Exact {
                neg: o_neg,
                ..o.clone()
            };
        }
        let (x, y, den, exp) = self.common(o);
        let den = den.into_owned();
        if self.neg == o_neg {
            return Exact::make(self.neg, x.add(&y), den, exp);
        }
        match x.cmp(&y) {
            Ordering::Less => Exact::make(o_neg, y.sub(&x), den, exp),
            _ => Exact::make(self.neg, x.sub(&y), den, exp),
        }
    }

    #[inline]
    fn plus(&self, o: &Exact) -> Exact {
        self.signed_add(o, o.neg)
    }

    #[inline]
    fn minus(&self, o: &Exact) -> Exact {
        self.signed_add(o, !o.neg)
    }

    #[inline]
    fn times(&self, o: &Exact) -> Exact {
        if self.nan || o.nan {
            return Exact::nan();
        }
        if self.num.is_zero() || o.num.is_zero() {
            return Exact::int(0);
        }
        let num = self.num.mul(&o.num);
        Exact::make(
            self.neg != o.neg,
            num,
            self.den.mul(&o.den),
            self.exp + o.exp,
        )
    }

    #[inline]
    fn over(&self, o: &Exact) -> Exact {
        if self.nan || o.nan || o.num.is_zero() {
            return Exact::nan();
        }
        if self.num.is_zero() {
            return Exact::int(0);
        }
        let num = self.num.mul(&o.den);
        Exact::make(
            self.neg != o.neg,
            num,
            self.den.mul(&o.num),
            self.exp - o.exp,
        )
    }

    /// The order of two values; `None` when either is NaN.
    pub fn partial_cmp(&self, o: &Exact) -> Option<Ordering> {
        if self.nan || o.nan {
            return None;
        }
        let (x, y, _, _) = self.common(o);
        let mag = x.cmp(&y);
        let zero = |e: &Exact| e.num.is_zero();
        Some(match (self.neg && !zero(self), o.neg && !zero(o)) {
            (false, false) => mag,
            (true, true) => mag.reverse(),
            (false, true) => {
                if zero(self) && zero(o) {
                    Ordering::Equal
                } else {
                    Ordering::Greater
                }
            }
            (true, false) => Ordering::Less,
        })
    }

    /// The larger of two values, `self` on a tie; NaN when either is.
    pub fn greatest(&self, o: &Exact) -> Exact {
        match self.partial_cmp(o) {
            None => Exact::nan(),
            Some(Ordering::Less) => o.clone(),
            Some(_) => self.clone(),
        }
    }

    /// The nearest double, ties to even: the one rounding this module makes.
    pub fn to_f64(&self) -> f64 {
        if self.nan {
            return f64::NAN;
        }
        if self.num.is_zero() {
            return 0.0;
        }
        let sign = if self.neg { 1u64 << 63 } else { 0 };
        // Scale so the quotient carries 55 or 56 bits: num * 2^s / den in [2^54, 2^56).
        let s: i64 = 55 - (self.num.bits() as i64 - self.den.bits() as i64);
        let (q, sticky) = scaled_quotient(&self.num, &self.den, s);
        // The value is (q + a fraction below one) * 2^(exp - s).
        round_to_f64(sign, q, sticky, s - self.exp)
    }
}

/// `(floor(num * 2^s / den), whether a remainder is left)` for an odd `num` and `den` and a
/// quotient in `[2^54, 2^56)`.
fn scaled_quotient(num: &Nat, den: &Nat, s: i64) -> (u64, bool) {
    if den.is_one() {
        // num * 2^s itself; num is odd, so a shift to the right drops a set bit
        return if s >= 0 {
            ((num.bits_from(0) as u64) << s, false)
        } else {
            (num.bits_from((-s) as u64) as u64, true)
        };
    }
    if den.bits() <= 64 {
        // One u128 division: num * 2^s has 55 + den.bits() bits, at most 119. Below s = 0,
        // floor(num / (den * 2^-s)) is floor((num >> -s) / den), and the bits shifted out hold
        // num's lowest, which is set, so the remainder is not zero.
        let n = if s >= 0 {
            num.bits_from(0) << s
        } else {
            num.bits_from((-s) as u64)
        };
        let d = den.bits_from(0);
        return ((n / d) as u64, s < 0 || n % d != 0);
    }
    if s >= 0 {
        quotient(&num.shl(s as u64), den)
    } else {
        quotient(num, &den.shl((-s) as u64))
    }
}

/// `(floor(n / d), n mod d != 0)` for a quotient in `[2^54, 2^56)`. One estimate from the top 64
/// bits of `d` (at most one above the quotient, as `d`'s dropped bits are less than one unit of its
/// top 64), then one product to correct it and read the remainder.
fn quotient(n: &Nat, d: &Nat) -> (u64, bool) {
    let db = d.bits();
    if db <= 64 {
        let (n, d) = (n.bits_from(0), d.bits_from(0));
        return ((n / d) as u64, n % d != 0);
    }
    let j = db - 64;
    let d_top = d.bits_from(j);
    let mut q = (n.bits_from(j) / d_top) as u64;
    let mut p = d.mul_limb(q);
    while p.cmp(n) == Ordering::Greater {
        q -= 1;
        p = p.sub(d);
    }
    (q, p.cmp(n) != Ordering::Equal)
}

/// The nearest double, ties to even, to `(q + f) * 2^-t` with `f` in `[0, 1)` non-zero when
/// `sticky`, `q` in `[2^54, 2^56)`, its sign bit `sign`.
fn round_to_f64(sign: u64, q: u64, sticky: bool, t: i64) -> f64 {
    debug_assert!(
        q >> 54 != 0 && q >> 56 == 0,
        "quotient outside [2^54, 2^56)"
    );
    let qbits = 64 - u64::from(q.leading_zeros());
    // The binary exponent of the value.
    let e_val = qbits as i64 - 1 - t;
    // Bits a double keeps at that exponent: 53 when normal, fewer below 2^-1022.
    let keep: i64 = if e_val >= -1022 {
        53
    } else {
        53 - (-1022 - e_val)
    };
    if keep <= 0 {
        // below half the smallest subnormal, or at it: rounds to zero, or to the smallest
        // subnormal when strictly above the half-way point
        let above_half = keep == 0 && (q > (1u64 << (qbits - 1)) || sticky);
        return f64::from_bits(sign | u64::from(above_half));
    }
    let drop = qbits - keep as u64;
    let mut mant = q >> drop;
    let dropped = q & ((1u64 << drop) - 1);
    let half = 1u64 << (drop - 1);
    if dropped > half || (dropped == half && (sticky || mant & 1 == 1)) {
        mant += 1;
    }
    // (mant * 2^drop) * 2^-t, with mant now possibly one bit longer after the carry
    let e2 = drop as i64 - t;
    let mbits = 64 - i64::from(mant.leading_zeros());
    let top = e2 + mbits - 1; // the binary exponent of the rounded value
    if top > 1023 {
        return f64::from_bits(sign | 0x7ff0_0000_0000_0000);
    }
    if top >= -1022 {
        // normal: shift the mantissa so its leading bit sits at bit 52
        let m52 = if mbits > 53 {
            mant >> (mbits - 53)
        } else {
            mant << (53 - mbits)
        };
        let biased = (top + 1023) as u64;
        return f64::from_bits(sign | (biased << 52) | (m52 & ((1u64 << 52) - 1)));
    }
    // subnormal: the value is mant * 2^e2 with e2 >= -1074 by construction of `keep`
    let shift = e2 + 1074;
    f64::from_bits(sign | (mant << shift))
}

/// `+ - * /` on `Exact`, owned or borrowed on either side, each exact.
macro_rules! exact_op {
    ($op:ident, $f:ident, $m:ident) => {
        impl std::ops::$op<&Exact> for &Exact {
            type Output = Exact;
            #[inline]
            fn $f(self, o: &Exact) -> Exact {
                self.$m(o)
            }
        }
        impl std::ops::$op<Exact> for &Exact {
            type Output = Exact;
            #[inline]
            fn $f(self, o: Exact) -> Exact {
                self.$m(&o)
            }
        }
        impl std::ops::$op<&Exact> for Exact {
            type Output = Exact;
            #[inline]
            fn $f(self, o: &Exact) -> Exact {
                (&self).$m(o)
            }
        }
        impl std::ops::$op<Exact> for Exact {
            type Output = Exact;
            #[inline]
            fn $f(self, o: Exact) -> Exact {
                (&self).$m(&o)
            }
        }
    };
}
exact_op!(Add, add, plus);
exact_op!(Sub, sub, minus);
exact_op!(Mul, mul, times);
exact_op!(Div, div, over);

#[cfg(test)]
mod tests;
