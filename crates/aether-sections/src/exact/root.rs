//! The square root of an exact value, which no rational holds in general: taken in fixed point, `P`
//! fraction bits, and handed back as an exact dyadic, its denominator one, so what is built of it
//! stays short. Integer arithmetic alone, so every platform gives the same bits.

use super::Exact;
use super::nat::Nat;

/// The fraction bits of a fixed-point value.
const P: i64 = 256;

/// `a · b` in fixed point, rounded down.
fn mul(a: &Nat, b: &Nat) -> Nat {
    a.mul(b).shr(P as u64)
}

/// `v · 2^by`, rounded down.
fn shifted(v: &Nat, by: i64) -> Nat {
    if by >= 0 {
        v.shl(by as u64)
    } else {
        v.shr((-by) as u64)
    }
}

/// `1/√f` in fixed point for `f` in `[1/4, 1)`: Newton's iteration `y ← y (3 − f y²) / 2` from a
/// double's own, whose 50 bits double each time.
fn inverse_root(f: &Nat) -> Nat {
    // the top 64 bits, read as a fraction: f is below 1, so they fit a limb
    let top = f.shr(P as u64 - 64).limbs()[0] as f64 / (1u128 << 64) as f64;
    let seed = (1.0 / top.sqrt() * (1u64 << 52) as f64) as u64;
    let three = Nat::from_u64(3).shl(P as u64);
    let mut y = Nat::from_u64(seed).shl(P as u64 - 52);
    for _ in 0..3 {
        y = mul(&y, &three.sub(&mul(f, &mul(&y, &y)))).shr(1);
    }
    y
}

impl Exact {
    /// The square root of a value not below 0, to within `2^-250` of itself; NaN below 0.
    pub fn sqrt(&self) -> Exact {
        if self.nan || self.neg {
            return Exact::nan();
        }
        if self.num.is_zero() {
            return Exact::int(0);
        }
        // √(num / den · 2^exp) = num · 2^exp / √(num · den · 2^exp), with num · den · 2^exp = f · 4^k,
        // f in [1/4, 1), and num = g · 2^bits, g in [1/2, 1)
        let n = self.num.mul(&self.den);
        let top = n.bits() as i64 + self.exp;
        let k = top.div_euclid(2) + top.rem_euclid(2);
        let f = shifted(&n, P + self.exp - 2 * k);
        let bits = self.num.bits() as i64;
        let g = shifted(&self.num, P - bits);
        let root = mul(&g, &inverse_root(&f));
        Exact::make(false, root, Nat::from_u64(1), bits + self.exp - k - P)
    }
}
