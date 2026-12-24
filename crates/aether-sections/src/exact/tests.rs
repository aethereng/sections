use super::nat::Nat;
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
    assert_eq!(x(1e300).partial_cmp(&x(1e-300)), Some(Ordering::Greater));
    assert_eq!(
        (x(1.0) / x(3.0)).partial_cmp(&(x(2.0) / x(6.0))),
        Some(Ordering::Equal)
    );
}

/// Values wider than the inline limbs take the heap and stay exact: 1e300 + 1e-300 spans about
/// 2,000 bits, and the 1e300 cancels exactly; ten divisions by 7.1 make a denominator of ten odd
/// 53-bit mantissas, and ten multiplications by 7.1 bring it back to one.
#[test]
fn a_value_past_the_inline_width_stays_exact() {
    let wide = x(1e300) + x(1e-300);
    assert!(
        wide.num.limbs().len() > 8,
        "precondition: the sum takes the heap"
    );
    assert_eq!((&wide - x(1e300)).to_f64(), 1e-300);
    let mut p = Exact::int(1);
    for _ in 0..10 {
        p = p / x(7.1);
    }
    assert!(
        p.den.limbs().len() > 8,
        "precondition: the denominator takes the heap"
    );
    for _ in 0..10 {
        p = p * x(7.1);
    }
    assert_eq!(p.to_f64(), 1.0);
}

/// The quotient by long division one bit at a time, the rounding's own definition: the check
/// [`quotient`]'s estimate is held to.
fn long_division(n: &Nat, d: &Nat) -> (u64, bool) {
    let mut rem = n.clone();
    let mut q = 0u64;
    for k in (0..=56u64).rev() {
        let dk = d.shl(k);
        if rem.cmp(&dk) != Ordering::Less {
            rem = rem.sub(&dk);
            q |= 1u64 << k;
        }
    }
    (q, !rem.is_zero())
}

/// A deterministic stream of 64-bit words.
fn words(seed: u64) -> impl FnMut() -> u64 {
    let mut s = seed;
    move || {
        s = s
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        s ^ (s >> 29)
    }
}

/// The estimated quotient equals long division's, with its remainder flag, for denominators of 1
/// to 20 limbs and remainders at zero, one, and one short of the denominator, where an estimate
/// from the top 64 bits lands one above and is corrected.
#[test]
fn the_quotient_is_long_divisions() {
    let mut next = words(7);
    let (mut cases, mut corrected) = (0, 0);
    for limbs in 1..=20usize {
        for _ in 0..40 {
            let mut d = Nat::from_u64(next() | 1);
            for _ in 1..limbs {
                d = d.shl(64).add(&Nat::from_u64(next()));
            }
            let q = (1u64 << 54) | (next() >> 9);
            for rem in [Nat::from_u64(0), Nat::from_u64(1), d.sub(&Nat::from_u64(1))] {
                let n = d.mul_limb(q).add(&rem);
                let got = quotient(&n, &d);
                assert_eq!(got, long_division(&n, &d), "{limbs} limbs");
                assert_eq!(got.0, q);
                let estimate = if d.bits() > 64 {
                    let j = d.bits() - 64;
                    (n.bits_from(j) / d.bits_from(j)) as u64
                } else {
                    q
                };
                corrected += usize::from(estimate != q);
                cases += 1;
            }
        }
    }
    assert!(
        corrected > 0,
        "precondition: some estimate was one above ({cases} cases)"
    );
}

/// An odd number of `limbs` limbs from the stream, its top limb shortened by `cut` bits.
fn odd(next: &mut impl FnMut() -> u64, limbs: usize, cut: u32) -> Nat {
    let mut v = Nat::from_u64((next() >> cut) | 1);
    for _ in 1..limbs {
        v = v.shl(64).add(&Nat::from_u64(next()));
    }
    v.add(&Nat::from_u64(1 - (v.limbs()[0] & 1)))
}

/// The square root squared is its argument to within `2^-250`, over magnitudes, odd and even powers
/// of two and denominators; √2 is its 50 decimals; the root of a square rounds to the double it is,
/// and of a double to the one IEEE's square root gives.
#[test]
fn a_square_root_squares_back() {
    let bound = Exact::of(2.0f64.powi(-250));
    let (seventh, wide) = (Exact::int(1) / Exact::int(7), x(0.1) / x(12.7) / x(0.3));
    for v in [
        x(2.0),
        x(3.0),
        x(0.1),
        x(1e300),
        x(2.5e-300),
        x(5e-324),
        x(f64::MAX),
        seventh.clone(),
        wide,
        x(1.0) + x(2.0f64.powi(-60)),
    ] {
        let root = v.sqrt();
        let off = (&root * &root - &v) / &v;
        let size = off.greatest(&(Exact::int(0) - &off));
        assert_eq!(
            size.partial_cmp(&bound),
            Some(Ordering::Less),
            "{:e}: off by {:e}",
            v.to_f64(),
            size.to_f64()
        );
    }
    let digits = "141421356237309504880168872420969807856967187537694";
    let (mut num, mut den) = (Exact::int(0), Exact::int(1));
    for (k, c) in digits.chars().enumerate() {
        num = num * Exact::int(10) + Exact::int(i64::from(c.to_digit(10).expect("a digit")));
        if k > 0 {
            den = den * Exact::int(10);
        }
    }
    let off = Exact::int(2).sqrt() - num / den;
    assert!(off.to_f64().abs() < 1e-50, "{:e}", off.to_f64());
    for v in [0.0, 1.0, 0.5, 3.0, 7.1, 1e150, 2.0f64.powi(-300)] {
        assert_eq!((x(v) * x(v)).sqrt().to_f64().to_bits(), v.to_bits());
        assert_eq!(x(v).sqrt().to_f64().to_bits(), v.sqrt().to_bits(), "{v:e}");
    }
    assert!(x(-1.0).sqrt().to_f64().is_nan());
    assert!((&seventh / Exact::int(0)).sqrt().to_f64().is_nan());
}

/// Each path of the rounding's quotient (a denominator of one, one limb, or more; scaled up or
/// down) equals long division's on odd numerators and denominators, where the value is
/// `num * 2^s / den`.
#[test]
fn every_rounding_path_is_long_divisions() {
    let mut next = words(11);
    let mut paths = [0usize; 3];
    for _ in 0..400 {
        let (nl, dl) = (1 + (next() % 12) as usize, 1 + (next() % 6) as usize);
        let (num_cut, den_cut) = ((next() % 64) as u32, (next() % 64) as u32);
        let num = odd(&mut next, nl, num_cut);
        let den = match next() % 3 {
            0 => Nat::from_u64(1),
            _ => odd(&mut next, dl, den_cut),
        };
        let s = 55 - (num.bits() as i64 - den.bits() as i64);
        let want = if s >= 0 {
            long_division(&num.shl(s as u64), &den)
        } else {
            long_division(&num, &den.shl((-s) as u64))
        };
        assert_eq!(
            scaled_quotient(&num, &den, s),
            want,
            "{num:?} / {den:?} at 2^{s}"
        );
        paths[if den.is_one() {
            0
        } else if den.bits() <= 64 {
            1
        } else {
            2
        }] += 1;
    }
    assert!(
        paths.iter().all(|&n| n > 20),
        "precondition: every path is reached {paths:?}"
    );
}
