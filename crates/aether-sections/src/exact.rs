//! Exact rational arithmetic on `f64` inputs, rounded once to the nearest double.
//!
//! The reference implementation (etere's `etere/core/properties.py`) builds section properties in
//! 60-digit decimal from each plate dimension's exact binary value (`decimal.Decimal(x)`, not its
//! shortest repr) and rounds each property to a double once; float64 rounds at every operation and
//! can land an ulp or more away.
//! Here every finite double is the rational `m * 2^e` and `+ - * /` are exact, so the one rounding
//! is `Exact::to_f64`'s: to nearest, ties to even, as `float(Decimal)` rounds.
//!
//! The two agree wherever the reference's 60-digit rounding cannot reach the 53rd bit: every input
//! but one whose exact value lies within about `1e-58` (relative) of a midpoint between two doubles
//! without being on it.
//!
//! A division by zero, or a non-finite input, gives NaN rather than a panic: the reference raises
//! there, and the wire refuses a dim that is not above zero before a builder runs.

use std::cmp::Ordering;

/// An unsigned integer: little-endian 32-bit limbs, no zero limb at the top (zero is empty).
#[derive(Clone, Debug, PartialEq, Eq)]
struct Nat(Vec<u32>);

impl Nat {
    fn from_u64(x: u64) -> Nat {
        let mut v = vec![x as u32, (x >> 32) as u32];
        trim(&mut v);
        Nat(v)
    }

    fn is_zero(&self) -> bool {
        self.0.is_empty()
    }

    /// The number of significant bits (0 for zero).
    fn bits(&self) -> u64 {
        match self.0.last() {
            None => 0,
            Some(&top) => (self.0.len() as u64 - 1) * 32 + u64::from(32 - top.leading_zeros()),
        }
    }

    fn trailing_zeros(&self) -> u64 {
        let mut n = 0u64;
        for &limb in &self.0 {
            if limb == 0 {
                n += 32;
            } else {
                return n + u64::from(limb.trailing_zeros());
            }
        }
        n
    }

    fn cmp(&self, o: &Nat) -> Ordering {
        if self.0.len() != o.0.len() {
            return self.0.len().cmp(&o.0.len());
        }
        for (a, b) in self.0.iter().rev().zip(o.0.iter().rev()) {
            if a != b {
                return a.cmp(b);
            }
        }
        Ordering::Equal
    }

    fn add(&self, o: &Nat) -> Nat {
        let n = self.0.len().max(o.0.len());
        let mut v = Vec::with_capacity(n + 1);
        let mut carry = 0u64;
        for i in 0..n {
            let s = u64::from(*self.0.get(i).unwrap_or(&0))
                + u64::from(*o.0.get(i).unwrap_or(&0))
                + carry;
            v.push(s as u32);
            carry = s >> 32;
        }
        v.push(carry as u32);
        trim(&mut v);
        Nat(v)
    }

    /// `self - o`, for `self >= o`.
    fn sub(&self, o: &Nat) -> Nat {
        debug_assert!(self.cmp(o) != Ordering::Less, "Nat::sub underflow");
        let mut v = Vec::with_capacity(self.0.len());
        let mut borrow = 0i64;
        for i in 0..self.0.len() {
            let mut d = i64::from(self.0[i]) - i64::from(*o.0.get(i).unwrap_or(&0)) - borrow;
            borrow = 0;
            if d < 0 {
                d += 1 << 32;
                borrow = 1;
            }
            v.push(d as u32);
        }
        trim(&mut v);
        Nat(v)
    }

    fn mul(&self, o: &Nat) -> Nat {
        if self.is_zero() || o.is_zero() {
            return Nat(Vec::new());
        }
        let mut v = vec![0u32; self.0.len() + o.0.len()];
        for (i, &a) in self.0.iter().enumerate() {
            let mut carry = 0u64;
            for (j, &b) in o.0.iter().enumerate() {
                let t = u64::from(a) * u64::from(b) + u64::from(v[i + j]) + carry;
                v[i + j] = t as u32;
                carry = t >> 32;
            }
            let mut k = i + o.0.len();
            while carry != 0 {
                let t = u64::from(v[k]) + carry;
                v[k] = t as u32;
                carry = t >> 32;
                k += 1;
            }
        }
        trim(&mut v);
        Nat(v)
    }

    fn shl(&self, n: u64) -> Nat {
        if self.is_zero() {
            return Nat(Vec::new());
        }
        let (limbs, bits) = ((n / 32) as usize, (n % 32) as u32);
        let mut v = vec![0u32; limbs];
        let mut carry = 0u32;
        for &a in &self.0 {
            if bits == 0 {
                v.push(a);
            } else {
                v.push((a << bits) | carry);
                carry = a >> (32 - bits);
            }
        }
        v.push(carry);
        trim(&mut v);
        Nat(v)
    }

    fn shr(&self, n: u64) -> Nat {
        let (limbs, bits) = ((n / 32) as usize, (n % 32) as u32);
        if limbs >= self.0.len() {
            return Nat(Vec::new());
        }
        let src = &self.0[limbs..];
        let mut v = Vec::with_capacity(src.len());
        for i in 0..src.len() {
            let lo = src[i] >> bits;
            let hi = if bits == 0 {
                0
            } else {
                src.get(i + 1).map_or(0, |&h| h << (32 - bits))
            };
            v.push(lo | hi);
        }
        trim(&mut v);
        Nat(v)
    }
}

fn trim(v: &mut Vec<u32>) {
    while v.last() == Some(&0) {
        v.pop();
    }
}

/// A rational number held exactly, or NaN. `den` is never zero; zero is `+0/1`.
#[derive(Clone, Debug)]
pub struct Exact {
    neg: bool,
    num: Nat,
    den: Nat,
    nan: bool,
}

impl Exact {
    fn nan() -> Exact {
        Exact {
            neg: false,
            num: Nat(Vec::new()),
            den: Nat::from_u64(1),
            nan: true,
        }
    }

    /// Strip the common power of two, and give zero one sign.
    fn make(neg: bool, num: Nat, den: Nat) -> Exact {
        if num.is_zero() {
            return Exact {
                neg: false,
                num,
                den: Nat::from_u64(1),
                nan: false,
            };
        }
        let tz = num.trailing_zeros().min(den.trailing_zeros());
        Exact {
            neg,
            num: num.shr(tz),
            den: den.shr(tz),
            nan: false,
        }
    }

    /// The exact value of a double: `m * 2^e`.
    pub fn of(x: f64) -> Exact {
        if !x.is_finite() {
            return Exact::nan();
        }
        let bits = x.to_bits();
        let neg = bits >> 63 == 1;
        let exp = ((bits >> 52) & 0x7ff) as i64;
        let frac = bits & ((1u64 << 52) - 1);
        let (m, e) = if exp == 0 {
            (frac, -1074i64)
        } else {
            (frac | (1u64 << 52), exp - 1075)
        };
        let m = Nat::from_u64(m);
        if e >= 0 {
            Exact::make(neg, m.shl(e as u64), Nat::from_u64(1))
        } else {
            Exact::make(neg, m, Nat::from_u64(1).shl((-e) as u64))
        }
    }

    /// A small integer, exactly.
    pub fn int(n: i64) -> Exact {
        Exact::make(n < 0, Nat::from_u64(n.unsigned_abs()), Nat::from_u64(1))
    }

    fn signed_add(&self, o: &Exact, o_neg: bool) -> Exact {
        if self.nan || o.nan {
            return Exact::nan();
        }
        let x = self.num.mul(&o.den);
        let y = o.num.mul(&self.den);
        let den = self.den.mul(&o.den);
        if self.neg == o_neg {
            return Exact::make(self.neg, x.add(&y), den);
        }
        match x.cmp(&y) {
            Ordering::Less => Exact::make(o_neg, y.sub(&x), den),
            _ => Exact::make(self.neg, x.sub(&y), den),
        }
    }

    fn plus(&self, o: &Exact) -> Exact {
        self.signed_add(o, o.neg)
    }

    fn minus(&self, o: &Exact) -> Exact {
        self.signed_add(o, !o.neg)
    }

    fn times(&self, o: &Exact) -> Exact {
        if self.nan || o.nan {
            return Exact::nan();
        }
        Exact::make(
            self.neg != o.neg,
            self.num.mul(&o.num),
            self.den.mul(&o.den),
        )
    }

    fn over(&self, o: &Exact) -> Exact {
        if self.nan || o.nan || o.num.is_zero() {
            return Exact::nan();
        }
        Exact::make(
            self.neg != o.neg,
            self.num.mul(&o.den),
            self.den.mul(&o.num),
        )
    }

    /// The order of two values; `None` when either is NaN.
    pub fn partial_cmp(&self, o: &Exact) -> Option<Ordering> {
        if self.nan || o.nan {
            return None;
        }
        let mag = self.num.mul(&o.den).cmp(&o.num.mul(&self.den));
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
        let (mut rem, den) = if s >= 0 {
            (self.num.shl(s as u64), self.den.clone())
        } else {
            (self.num.clone(), self.den.shl((-s) as u64))
        };
        let mut q = 0u64;
        for k in (0..=56u64).rev() {
            let d = den.shl(k);
            if rem.cmp(&d) != Ordering::Less {
                rem = rem.sub(&d);
                q |= 1u64 << k;
            }
        }
        debug_assert!(
            q >> 54 != 0 && q >> 56 == 0,
            "quotient outside [2^54, 2^56)"
        );
        let sticky = !rem.is_zero();
        let qbits = 64 - u64::from(q.leading_zeros());
        // The value is (q + a fraction below one) * 2^-s, so its binary exponent is qbits - 1 - s.
        let e_val = qbits as i64 - 1 - s;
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
        // (mant * 2^drop) * 2^-s, with mant now possibly one bit longer after the carry
        let e2 = drop as i64 - s;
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
}

/// `+ - * /` on `Exact`, owned or borrowed on either side, each exact.
macro_rules! exact_op {
    ($op:ident, $f:ident, $m:ident) => {
        impl std::ops::$op<&Exact> for &Exact {
            type Output = Exact;
            fn $f(self, o: &Exact) -> Exact {
                self.$m(o)
            }
        }
        impl std::ops::$op<Exact> for &Exact {
            type Output = Exact;
            fn $f(self, o: Exact) -> Exact {
                self.$m(&o)
            }
        }
        impl std::ops::$op<&Exact> for Exact {
            type Output = Exact;
            fn $f(self, o: &Exact) -> Exact {
                (&self).$m(o)
            }
        }
        impl std::ops::$op<Exact> for Exact {
            type Output = Exact;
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
mod tests {
    use super::*;

    fn x(v: f64) -> Exact {
        Exact::of(v)
    }

    /// Every double reads back as itself, across magnitudes, signs and subnormals.
    #[test]
    fn a_double_round_trips() {
        for v in [
            0.0,
            1.0,
            -1.0,
            0.1,
            7.1,
            144588.0,
            1978.0600000000002,
            1e300,
            -2.5e-300,
            5e-324,
            2.2250738585072014e-308,
            2.225073858507201e-308,
            f64::MAX,
            f64::MIN_POSITIVE,
        ] {
            assert_eq!(x(v).to_f64().to_bits(), v.to_bits(), "{v:e}");
        }
    }

    /// One rounding, to nearest: agrees with a single IEEE operation, which is also rounded once.
    #[test]
    fn one_operation_agrees_with_ieee() {
        let vals = [
            7.1,
            0.1,
            278.6,
            3.0,
            1e-3,
            25.4,
            123456.789,
            1e10 + 0.5,
            2.0f64.powi(-40),
        ];
        for &a in &vals {
            for &b in &vals {
                assert_eq!((x(a) + x(b)).to_f64(), a + b, "{a} + {b}");
                assert_eq!((x(a) - x(b)).to_f64(), a - b, "{a} - {b}");
                assert_eq!((x(a) * x(b)).to_f64(), a * b, "{a} * {b}");
                assert_eq!((x(a) / x(b)).to_f64(), a / b, "{a} / {b}");
            }
        }
    }

    /// Ties go to even, and a remainder past the tie rounds up: 2^53 + 1 is a tie between 2^53
    /// and 2^53 + 2 (goes down, to even), 2^53 + 3 a tie between +2 and +4 (goes up, to even),
    /// and 2^53 + 1 + 2^-40 is past the tie (goes up).
    #[test]
    fn ties_go_to_even_and_the_sticky_bit_is_read() {
        let two53 = Exact::of(9007199254740992.0);
        let one = Exact::int(1);
        assert_eq!((&two53 + &one).to_f64(), 9007199254740992.0);
        assert_eq!((&two53 + Exact::int(3)).to_f64(), 9007199254740996.0);
        let past = &two53 + &one + Exact::of(2.0f64.powi(-40));
        assert_eq!(past.to_f64(), 9007199254740994.0);
        // the exact sum is not what two float additions give
        assert_eq!(
            9007199254740992.0 + 1.0 + 2.0f64.powi(-40),
            9007199254740992.0
        );
    }

    /// Where float64 loses what the exact sum keeps: on the doubles' own values 0.1 + 0.2 - 0.3 is
    /// 2^-55 exactly, and float64 gives 2^-54.
    #[test]
    fn a_cancellation_float64_gets_wrong() {
        let exact = (x(0.1) + x(0.2) - x(0.3)).to_f64();
        assert_eq!(exact, 2.0f64.powi(-55));
        assert_eq!(0.1 + 0.2 - 0.3, 2.0f64.powi(-54));
    }

    #[test]
    fn nan_where_the_reference_raises() {
        assert!((x(1.0) / x(0.0)).to_f64().is_nan());
        assert!((x(f64::INFINITY) + x(1.0)).to_f64().is_nan());
        assert!(x(1.0).partial_cmp(&x(f64::NAN)).is_none());
    }

    #[test]
    fn order_and_max() {
        assert_eq!(x(-2.0).partial_cmp(&x(1.0)), Some(Ordering::Less));
        assert_eq!(x(-2.0).partial_cmp(&x(-3.0)), Some(Ordering::Greater));
        assert_eq!(x(0.0).partial_cmp(&x(-0.0)), Some(Ordering::Equal));
        assert_eq!(x(1.5).greatest(&x(2.5)).to_f64(), 2.5);
    }
}
