//! The unsigned integers [`super::Exact`] holds its numerators and denominators in: 64-bit limbs,
//! little-endian, with no zero limb at the top (zero has none). A value of up to [`INLINE`] limbs
//! is held in the struct itself; a wider one takes the heap.

use std::cmp::Ordering;

/// The limbs a value holds without the heap: 512 bits.
const INLINE: usize = 8;

#[derive(Clone, Debug)]
pub(super) struct Nat {
    len: usize,
    small: [u64; INLINE],
    /// The limbs of a value wider than [`INLINE`]; empty otherwise.
    big: Vec<u64>,
}

/// The length of `v` without its zero limbs at the top.
fn trimmed(v: &[u64]) -> usize {
    v.iter().rposition(|&x| x != 0).map_or(0, |i| i + 1)
}

impl Nat {
    /// The value `fill` writes into `cap` zeroed limbs, inline when `cap` allows.
    #[inline]
    fn with(cap: usize, fill: impl FnOnce(&mut [u64])) -> Nat {
        if cap <= INLINE {
            let mut small = [0u64; INLINE];
            fill(&mut small[..cap]);
            let len = trimmed(&small[..cap]);
            return Nat {
                len,
                small,
                big: Vec::new(),
            };
        }
        let mut big = vec![0u64; cap];
        fill(&mut big);
        let len = trimmed(&big);
        if len <= INLINE {
            let mut small = [0u64; INLINE];
            small[..len].copy_from_slice(&big[..len]);
            return Nat {
                len,
                small,
                big: Vec::new(),
            };
        }
        big.truncate(len);
        Nat {
            len,
            small: [0; INLINE],
            big,
        }
    }

    #[inline]
    pub(super) fn limbs(&self) -> &[u64] {
        if self.len <= INLINE {
            &self.small[..self.len]
        } else {
            &self.big
        }
    }

    #[inline]
    pub(super) fn from_u64(x: u64) -> Nat {
        let mut small = [0u64; INLINE];
        small[0] = x;
        Nat {
            len: usize::from(x != 0),
            small,
            big: Vec::new(),
        }
    }

    #[inline]
    pub(super) fn is_zero(&self) -> bool {
        self.len == 0
    }

    #[inline]
    pub(super) fn is_one(&self) -> bool {
        self.len == 1 && self.small[0] == 1
    }

    /// The number of significant bits (0 for zero).
    #[inline]
    pub(super) fn bits(&self) -> u64 {
        match self.limbs().last() {
            None => 0,
            Some(&top) => (self.len as u64 - 1) * 64 + u64::from(64 - top.leading_zeros()),
        }
    }

    #[inline]
    pub(super) fn trailing_zeros(&self) -> u64 {
        let v = self.limbs();
        match v.iter().position(|&x| x != 0) {
            None => 0,
            Some(i) => i as u64 * 64 + u64::from(v[i].trailing_zeros()),
        }
    }

    #[inline]
    pub(super) fn cmp(&self, o: &Nat) -> Ordering {
        let (a, b) = (self.limbs(), o.limbs());
        a.len()
            .cmp(&b.len())
            .then_with(|| a.iter().rev().cmp(b.iter().rev()))
    }

    #[inline]
    pub(super) fn add(&self, o: &Nat) -> Nat {
        let (a, b) = (self.limbs(), o.limbs());
        let n = a.len().max(b.len());
        Nat::with(n + 1, |v| {
            let mut carry = false;
            for (i, out) in v.iter_mut().take(n).enumerate() {
                let (s, c1) = a
                    .get(i)
                    .copied()
                    .unwrap_or(0)
                    .overflowing_add(b.get(i).copied().unwrap_or(0));
                let (s, c2) = s.overflowing_add(u64::from(carry));
                *out = s;
                carry = c1 || c2;
            }
            v[n] = u64::from(carry);
        })
    }

    /// `self - o`, for `self >= o`.
    #[inline]
    pub(super) fn sub(&self, o: &Nat) -> Nat {
        debug_assert!(self.cmp(o) != Ordering::Less, "Nat::sub underflow");
        let (a, b) = (self.limbs(), o.limbs());
        Nat::with(a.len(), |v| {
            let mut borrow = false;
            for (i, out) in v.iter_mut().enumerate() {
                let (d, b1) = a[i].overflowing_sub(b.get(i).copied().unwrap_or(0));
                let (d, b2) = d.overflowing_sub(u64::from(borrow));
                *out = d;
                borrow = b1 || b2;
            }
        })
    }

    #[inline]
    pub(super) fn mul(&self, o: &Nat) -> Nat {
        if self.is_one() {
            return o.clone();
        }
        if o.is_one() {
            return self.clone();
        }
        let (a, b) = (self.limbs(), o.limbs());
        if a.is_empty() || b.is_empty() {
            return Nat::with(0, |_| {});
        }
        Nat::with(a.len() + b.len(), |v| {
            for (i, &x) in a.iter().enumerate() {
                let mut carry = 0u64;
                for (j, &y) in b.iter().enumerate() {
                    let t =
                        u128::from(x) * u128::from(y) + u128::from(v[i + j]) + u128::from(carry);
                    v[i + j] = t as u64;
                    carry = (t >> 64) as u64;
                }
                v[i + b.len()] = carry;
            }
        })
    }

    /// `self * k` for one limb `k`.
    pub(super) fn mul_limb(&self, k: u64) -> Nat {
        let a = self.limbs();
        Nat::with(a.len() + 1, |v| {
            let mut carry = 0u64;
            for (i, &x) in a.iter().enumerate() {
                let t = u128::from(x) * u128::from(k) + u128::from(carry);
                v[i] = t as u64;
                carry = (t >> 64) as u64;
            }
            v[a.len()] = carry;
        })
    }

    /// `floor(self / k)` for one limb `k` above zero. A `k` below 2^32 takes each limb in two
    /// halves, so every step is a 64-bit division rather than a 128-bit one.
    pub(super) fn div_limb(&self, k: u64) -> Nat {
        let a = self.limbs();
        if k >> 32 == 0 {
            return Nat::with(a.len(), |v| {
                let mut rem = 0u64;
                for i in (0..a.len()).rev() {
                    let hi = (rem << 32) | (a[i] >> 32);
                    let lo = ((hi % k) << 32) | (a[i] & 0xffff_ffff);
                    v[i] = ((hi / k) << 32) | (lo / k);
                    rem = lo % k;
                }
            });
        }
        Nat::with(a.len(), |v| {
            let (k, mut rem) = (u128::from(k), 0u128);
            for i in (0..a.len()).rev() {
                let cur = (rem << 64) | u128::from(a[i]);
                v[i] = (cur / k) as u64;
                rem = cur % k;
            }
        })
    }

    #[inline]
    pub(super) fn shl(&self, n: u64) -> Nat {
        let a = self.limbs();
        if a.is_empty() || n == 0 {
            return self.clone();
        }
        let (limbs, bits) = ((n / 64) as usize, (n % 64) as u32);
        Nat::with(a.len() + limbs + 1, |v| {
            for (i, &x) in a.iter().enumerate() {
                v[i + limbs] |= x << bits;
                if bits != 0 {
                    v[i + limbs + 1] = x >> (64 - bits);
                }
            }
        })
    }

    pub(super) fn shr(&self, n: u64) -> Nat {
        let a = self.limbs();
        let (limbs, bits) = ((n / 64) as usize, (n % 64) as u32);
        if limbs >= a.len() {
            return Nat::with(0, |_| {});
        }
        let src = &a[limbs..];
        Nat::with(src.len(), |v| {
            for (i, out) in v.iter_mut().enumerate() {
                let hi = match (bits, src.get(i + 1)) {
                    (0, _) | (_, None) => 0,
                    (_, Some(&h)) => h << (64 - bits),
                };
                *out = (src[i] >> bits) | hi;
            }
        })
    }

    /// `self >> j` as a `u128`, for a `self` below `2^(j + 128)`.
    pub(super) fn bits_from(&self, j: u64) -> u128 {
        debug_assert!(
            self.bits() <= j + 128,
            "Nat::bits_from: wider than 128 bits"
        );
        let v = self.limbs();
        let limb = |i: usize| u128::from(v.get(i).copied().unwrap_or(0));
        let (k, b) = ((j / 64) as usize, (j % 64) as u32);
        let low = limb(k) | (limb(k + 1) << 64);
        if b == 0 {
            low
        } else {
            (low >> b) | (limb(k + 2) << (128 - b))
        }
    }
}

impl PartialEq for Nat {
    #[inline]
    fn eq(&self, o: &Nat) -> bool {
        self.len == o.len && self.limbs().iter().zip(o.limbs()).all(|(a, b)| a == b)
    }
}
