//! The exponential sum in Saint-Venant's series for a solid rectangle's torsion constant
//! (`shape_builders::rectangle_torsion`), the one term in this crate that no rational holds: taken in
//! fixed point, a value `n · 2^-256` with `n` a [`Nat`], and handed back as an exact dyadic.

use super::nat::Nat;
use super::{Exact, PI_DIGITS};

/// The fraction bits of a fixed-point value.
const P: u64 = 256;

/// `a · b` in fixed point, rounded down.
fn mul(a: &Nat, b: &Nat) -> Nat {
    a.mul(b).shr(P)
}

/// One in fixed point.
fn one() -> Nat {
    Nat::from_u64(1).shl(P)
}

/// `π · l / s` in fixed point, rounded down, for `1 ≤ l / s ≤ 200`: π is the rational
/// [`PI_DIGITS`] / 10^50, and `10^50 = 5^25 · 5^25 · 2^50`, so it takes three divisions by one limb.
fn pi_ratio(l: f64, s: f64) -> Nat {
    static DIGITS: std::sync::OnceLock<Nat> = std::sync::OnceLock::new();
    let d = DIGITS.get_or_init(|| {
        PI_DIGITS.bytes().fold(Nat::from_u64(0), |d, c| {
            d.mul_limb(10).add(&Nat::from_u64(u64::from(c - b'0')))
        })
    });
    let (l, s) = (Exact::of(l), Exact::of(s));
    // l = l.num · 2^l.exp and s alike, each num odd and below 2^53
    let shift = P as i64 + l.exp - s.exp - 50;
    let x = d.mul(&l.num).shl(shift as u64);
    let five25 = 5u64.pow(25);
    x.div_limb(five25)
        .div_limb(five25)
        .div_limb(s.num.limbs()[0])
}

/// `e^-x` in fixed point for `x ≥ 0`: Taylor's series at `y = x / 2^k`, below one half, its terms
/// of each sign summed apart, then squared `k` times.
fn exp_neg(x: &Nat) -> Nat {
    let k = (x.bits() + 1).saturating_sub(P);
    let y = x.shr(k);
    let (mut even, mut odd, mut t, mut j) = (one(), Nat::from_u64(0), one(), 1u64);
    loop {
        t = mul(&t, &y).div_limb(j);
        if t.is_zero() {
            break;
        }
        if j % 2 == 1 {
            odd = odd.add(&t);
        } else {
            even = even.add(&t);
        }
        j += 1;
    }
    let mut e = even.sub(&odd);
    for _ in 0..k {
        e = mul(&e, &e);
    }
    e
}

/// `C = Σ over odd n of 2 q^n / (n^5 (1 + q^n))`, `q = e^(-π l / s)`, for `l ≥ s > 0` and π the
/// rational [`PI_DIGITS`] / 10^50, as an exact dyadic within about `2^-238` of its value. Each
/// `q^n / (1 + q^n)` is taken as `Σ_{m ≥ 1} (−1)^(m−1) q^(nm)`, which `q ≤ e^-π` makes converge; the
/// sums stop where the powers of `q` reach zero. Above `l / s = 200`, `q < 2^-906` and `C` is zero.
pub(crate) fn tanh_tail(l: f64, s: f64) -> Exact {
    if l / s > 200.0 {
        return Exact::int(0);
    }
    let q = exp_neg(&pi_ratio(l, s));
    // powers[p] = q^p, the last one zero
    let mut powers = vec![one()];
    while let Some(last) = powers.last().filter(|p| !p.is_zero()) {
        let next = mul(last, &q);
        powers.push(next);
    }
    let mut sum = Nat::from_u64(0);
    for n in (1..powers.len()).step_by(2) {
        // q^n − q^2n + q^3n − ..., not below zero as the powers do not rise
        let (mut plus, mut minus) = (Nat::from_u64(0), Nat::from_u64(0));
        for (m, p) in (n..powers.len()).step_by(n).enumerate() {
            if m % 2 == 0 {
                plus = plus.add(&powers[p]);
            } else {
                minus = minus.add(&powers[p]);
            }
        }
        sum = sum.add(&plus.sub(&minus).div_limb((n as u64).pow(5)));
    }
    Exact::make(false, sum.shl(1), Nat::from_u64(1), -(P as i64))
}
