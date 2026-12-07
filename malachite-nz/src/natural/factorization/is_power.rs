// Copyright © 2026 William Youmans
//
// Uses code adopted from the GNU MP Library.
//
//      Contributed to the GNU project by Martin Boij.
//
//      Copyright © 2009, 2010, 2012, 2014 Free Software Foundation, Inc.
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::natural::InnerNatural::{Large, Small};
use crate::natural::Natural;
use crate::natural::arithmetic::div_exact::{
    limbs_modular_invert, limbs_modular_invert_limb, limbs_modular_invert_scratch_len,
};
use crate::natural::arithmetic::pow::limbs_pow;
use crate::natural::arithmetic::shr::limbs_slice_shr_in_place;
use crate::natural::factorization::is_square::limbs_is_square;
use crate::natural::factorization::remove_power::limbs_remove;
use crate::natural::factorization::trial_divide::limbs_trial_divide;
use crate::natural::logic::significant_bits::limbs_significant_bits;
use crate::natural::logic::trailing_zeros::limbs_trailing_zeros;
use crate::natural::modular::eq_mod::limbs_mod_exact_odd_limb;
use crate::natural::modular::mod_power_of_2_pow::limbs_pow_low;
use crate::natural::modular::mod_power_of_2_root_inverse::limbs_root_inverse_mod_power_of_2;
use crate::platform::Limb;
use alloc::vec::Vec;
use core::cmp::min;
use malachite_base::num::arithmetic::traits::{FloorRoot, FloorRootAssign, Parity, WrappingPow};
use malachite_base::num::basic::integers::PrimitiveInt;
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::factorization::traits::{ExpressAsPower, IsPower, IsPrime, Primes};
use malachite_base::num::modular::traits::ModPowerOf2Assign;
use malachite_base::num::number_theory::traits::Gcd;

// This is equivalent to `POW2_P` from `gmp-impl.h`, GMP 6.3.0. Note that it is true for 0.
const fn pow_2_p(n: Limb) -> bool {
    n & n.wrapping_sub(1) == 0
}

// Returns whether `xs` ^ `k` equals `ns`, which has `f` significant bits, for odd `k`. The `k`th
// powers are first compared modulo B, B ^ 2, B ^ 4, ..., which rejects most candidates cheaply,
// before the full power is computed.
//
// This is equivalent to `pow_equals` from `mpn/perfpow.c`, GMP 6.3.0, with two differences:
// - The comparison modulo B uses a single-limb power, as Azurite's `oddRootWord?` does, rather than
//   `limbs_pow_low`.
// - GMP also estimates the size of `xs` ^ `k` from the index of the most significant bit of `xs`
//   and rejects `xs` if the estimate exceeds the index of the most significant bit of `ns`. That
//   never happens here: every `xs` passed in by `is_kth_power` is reduced modulo 2 ^ b, where b = 1
//   + floor((f - 1) / k), so that `k` times the index of its most significant bit is less than `f`.
fn pow_equals(ns: &[Limb], xs: &[Limb], k: Limb, f: u64, scratch: &mut [Limb]) -> bool {
    let n = ns.len();
    let xn = xs.len();
    assert!((n, ns[0]) > (1, 1));
    assert_ne!(ns[n - 1], 0);
    assert_ne!(xn, 0);
    if xn == 1 && xs[0] == 1 || WrappingPow::wrapping_pow(xs[0], u64::exact_from(k)) != ns[0] {
        return false;
    }
    let z = 1 + (n >> 1);
    let mut bn = 2;
    while bn < z {
        let (tp, tp_hi) = scratch.split_at_mut(bn);
        // mpn_powlo reads bn limbs of xs; the limbs above xn are zero.
        let copy_len = min(xn, bn);
        tp[..copy_len].copy_from_slice(&xs[..copy_len]);
        tp[copy_len..].fill(0);
        limbs_pow_low(tp, &[k], tp_hi);
        if tp[..bn] != ns[..bn] {
            return false;
        }
        bn <<= 1;
    }
    debug_assert!(u64::exact_from(k) * (limbs_significant_bits(xs) - 1) < f);
    limbs_pow(xs, u64::exact_from(k)) == ns
}

// Returns whether `ns` is a `k`th power, for odd `k` >= 3. `is` must be the inverse of `ns` modulo
// 2 ^ b, where b = 1 + floor((`f` - 1) / `k`) and `f` is the number of significant bits of `ns`;
// and the limbs of `rs` must be zero; they are zero again on return.
//
// This is equivalent to `is_kth_power` from `mpn/perfpow.c`, GMP 6.3.0, where `k` is odd.
fn is_kth_power(
    rs: &mut [Limb],
    ns: &[Limb],
    k: Limb,
    is: &[Limb],
    f: u64,
    scratch: &mut [Limb],
) -> bool {
    assert_ne!(ns.len(), 0);
    assert!(k.odd() && k > 1);
    assert!(ns[0].odd());
    let b = 1 + (f - 1) / u64::exact_from(k);
    let mut rn = 1 + usize::exact_from((b - 1) >> Limb::LOG_WIDTH);
    limbs_root_inverse_mod_power_of_2(rs, is, rn, k, scratch);
    if b & Limb::WIDTH_MASK != 0 {
        rs[rn - 1].mod_power_of_2_assign(b & Limb::WIDTH_MASK);
    }
    while rn > 0 && rs[rn - 1] == 0 {
        rn -= 1;
    }
    if pow_equals(ns, &rs[..rn], k, f, scratch) {
        return true;
    }
    // Untrash rp
    rs[..rn].fill(0);
    false
}

// Returns the smallest prime k less than `ub` (and dividing `g`, if `g` is nonzero; and odd, if
// `neg` is `true`) such that the odd number `ns`, which has `f` significant bits, is a `k`th power;
// or 0 if there is none.
//
// This is equivalent to `perfpow` from `mpn/perfpow.c`, GMP 6.3.0, except that it returns the
// exponent rather than a `bool`, and that it tests for squares with `limbs_is_square`, as Azurite's
// `primeRoot?` does, rather than with a 2-adic square root. Only odd exponents are then tested with
// 2-adic roots, so the inverse of `ns` is only needed modulo 2 ^ (1 + floor((f - 1) / 3)) rather
// than modulo 2 ^ floor((f + 3) / 2).
fn perfpow(ns: &[Limb], mut ub: Limb, g: Limb, f: u64, neg: bool) -> Limb {
    let n = ns.len();
    assert_ne!(n, 0);
    assert!(ns[0].odd());
    assert_ne!(ub, 0);
    if g > 0 {
        ub = min(ub, g + 1);
    }
    if !neg && ub > 2 && g.even() && limbs_is_square(ns) {
        return 2;
    }
    if ub <= 3 {
        return 0;
    }
    let b = 1 + (f - 1) / 3;
    let mut buffer = vec![0; 7 * n];
    split_into_chunks_mut!(buffer, n, [is, rs], scratch);
    // FIXME: It seems the inverse in ninv is needed only to get non-inverted roots. I.e.,
    // is_kth_power computes n^{1/k} as (n^{-1})^{-1/k}. It should be more efficient to switch to an
    // iteration converging to n^{1/k - 1}, and we can then eliminate this binvert call.
    let in_len = 1 + usize::exact_from((b - 1) >> Limb::LOG_WIDTH);
    let mut invert_scratch = vec![0; limbs_modular_invert_scratch_len(in_len)];
    limbs_modular_invert(&mut is[..in_len], &ns[..in_len], &mut invert_scratch);
    if b & Limb::WIDTH_MASK != 0 {
        is[in_len - 1].mod_power_of_2_assign(b & Limb::WIDTH_MASK);
    }
    for k in Limb::primes().skip(1) {
        if k >= ub {
            break;
        }
        if (g == 0 || g.is_multiple_of(k)) && is_kth_power(rs, ns, k, is, f, scratch) {
            return k;
        }
    }
    0
}

const SMALL: usize = 20;
const MEDIUM: usize = 100;

const NRTRIAL: [usize; 3] = [100, 500, 1000];

// Table of (log_{p_i} 2) values, where p_i is the (nrtrial[i] + 1)'th prime number.
const LOGS: [f64; 3] = [0.109945722819362, 0.0847016403115322, 0.0772048195144415];

// Returns `e` with its factors of 2 removed if `neg` is `true`, and `e` itself otherwise; or 0 if
// that is 1.
const fn admissible_exponent(e: u64, neg: bool) -> u64 {
    let e = if neg { e >> e.trailing_zeros() } else { e };
    if e == 1 { 0 } else { e }
}

// Returns whether the odd prime `d` divides `ns` exactly once.
fn divides_exactly_once(ns: &[Limb], d: Limb) -> bool {
    // d < 2 ^ 13, so d ^ 2 fits in a limb
    let d_squared = d * d;
    let r = limbs_mod_exact_odd_limb(ns, d_squared, 0);
    r != 0 && r != d_squared
}

// Returns the prime `q` if the odd number `ns`, negated if `neg` is `true`, is a `q`th power, and 0
// otherwise.
fn prime_power_exponent(ns: &[Limb], q: u64, neg: bool) -> u64 {
    let q = Limb::exact_from(q);
    u64::exact_from(perfpow(ns, q + 1, q, limbs_significant_bits(ns), neg))
}

// Returns an exponent e > 1 such that the number x whose absolute value is `xs`, and which is
// negative if `neg` is `true`, is an `e`th power; or 0 if x is not a perfect power. If `neg` is
// `true`, e is odd. The absolute value of x must be greater than 1.
//
// The exponent is not necessarily the largest one, but the `e`th root of x is a perfect power (an
// odd one, if `neg` is `true`) exactly when x has a larger exponent, so repeating this on the root
// eventually yields the largest exponent.
//
// This is equivalent to `mpn_perfect_power_p` from `mpn/perfpow.c`, GMP 6.3.0, where the sign of
// the size is passed as `neg`, except that it returns an exponent rather than a `bool`, and that it
// takes two shortcuts, both taken from FLINT's `fmpz_is_perfect_power`:
// - When a prime p found by trial division divides x only once, x is rejected without dividing out
//   p.
// - When the gcd of the exponents found so far is a prime q, trial division stops, since only `q`th
//   powers remain possible.
crate_test_fn! {limbs_power_exponent(xs: &[Limb], neg: bool) -> u64 {
    let mut n = xs.len();
    assert!((n, xs[0]) > (1, 1));
    let mut np: Vec<Limb>;
    let twos = limbs_trailing_zeros(xs);
    if twos != 0 {
        if twos == 1 {
            return 0;
        }
        let s = usize::exact_from(twos >> Limb::LOG_WIDTH);
        if s + 1 == n && pow_2_p(xs[s]) {
            return admissible_exponent(twos, neg);
        }
        let count = twos & Limb::WIDTH_MASK;
        n -= s;
        np = xs[s..].to_vec();
        if count > 0 {
            limbs_slice_shr_in_place(&mut np, count);
            if np[n - 1] == 0 {
                n -= 1;
                np.truncate(n);
            }
        }
    } else {
        np = xs.to_vec();
    }
    let mut g = twos;
    if g.is_prime() {
        return prime_power_exponent(&np, g, neg);
    }
    let trial = usize::from(n > SMALL) + usize::from(n > MEDIUM);
    let mut where_ = 0;
    let mut factor = limbs_trial_divide(&np, NRTRIAL[trial], &mut where_);
    if factor != 0 {
        // Remove factors found by trialdiv. Optimization: If remove define _itch, we can allocate
        // its scratch just once
        loop {
            let d = limbs_modular_invert_limb::<Limb>(factor);
            if divides_exactly_once(&np, d) {
                return 0;
            }
            let mut nc = Vec::new();
            let exp = u64::exact_from(limbs_remove(&mut nc, &np, &[d], usize::MAX));
            g = if g == 0 { exp } else { g.gcd(exp) };
            if g == 1 {
                return 0;
            }
            if nc.len() == 1 && nc[0] == 1 {
                return admissible_exponent(g, neg);
            }
            if g.is_prime() {
                return prime_power_exponent(&nc, g, neg);
            }
            np = nc;
            factor = limbs_trial_divide(&np, NRTRIAL[trial], &mut where_);
            if factor == 0 {
                break;
            }
        }
    }
    // log (np) + 1
    let count = limbs_significant_bits(&np);
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let d = ((count as f64) * LOGS[trial] + 1e-9) as Limb + 1;
    u64::exact_from(perfpow(&np, d, Limb::exact_from(g), count, neg))
}}

// Returns whether the number whose absolute value is `xs`, and which is negative if `neg` is
// `true`, is a perfect power.
//
// This is equivalent to `mpn_perfect_power_p` from `mpn/perfpow.c`, GMP 6.3.0, where the sign of
// the size is passed as `neg`.
crate_test_fn! {limbs_is_power(xs: &[Limb], neg: bool) -> bool {
    xs.is_empty() || (xs.len() == 1 && xs[0] == 1) || limbs_power_exponent(xs, neg) != 0
}}

fn power_exponent(x: &Natural, neg: bool) -> u64 {
    match x {
        Natural(Small(x)) => limbs_power_exponent(&[*x], neg),
        Natural(Large(xs)) => limbs_power_exponent(xs, neg),
    }
}

// Returns whether `x`, negated if `neg` is `true`, is a perfect power. `x` must be greater than 1.
pub(crate) fn is_power_with_sign(x: &Natural, neg: bool) -> bool {
    power_exponent(x, neg) != 0
}

// Expresses `x`, negated if `neg` is `true`, as r ^ e (or -r ^ e) with the largest possible e (the
// largest possible odd e, if `neg` is `true`). `x` must be greater than 1.
pub(crate) fn express_as_power_with_sign(x: &Natural, neg: bool) -> Option<(Natural, u64)> {
    let mut exp = power_exponent(x, neg);
    if exp == 0 {
        return None;
    }
    let mut root = x.floor_root(exp);
    loop {
        let e = power_exponent(&root, neg);
        if e == 0 {
            return Some((root, exp));
        }
        root.floor_root_assign(e);
        exp *= e;
    }
}

impl ExpressAsPower for Natural {
    /// Expresses a [`Natural`] as a perfect power if possible.
    ///
    /// Returns `Some((root, exponent))` where `root ^ exponent = self` and `exponent > 1`, or
    /// `None` if the number cannot be expressed as a perfect power.
    ///
    /// The exponent is the largest possible one, so the root is not itself a perfect power,
    /// except when `self` is 0 or 1, in which case `Some((self, 2))` is returned.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `self.significant_bits()`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::basic::traits::Two;
    /// use malachite_base::num::factorization::traits::ExpressAsPower;
    /// use malachite_base::strings::ToDebugString;
    /// use malachite_nz::natural::Natural;
    ///
    /// assert_eq!(
    ///     Natural::from(8u32).express_as_power(),
    ///     Some((Natural::TWO, 3))
    /// );
    /// assert_eq!(
    ///     Natural::from(16u32).express_as_power(),
    ///     Some((Natural::TWO, 4))
    /// );
    /// assert_eq!(Natural::from(6u32).express_as_power(), None);
    /// assert_eq!(
    ///     Natural::from_str("1000000000000000000000000000000")
    ///         .unwrap()
    ///         .express_as_power()
    ///         .to_debug_string(),
    ///     "Some((10, 30))"
    /// );
    /// assert_eq!(
    ///     Natural::from_str("1000000000000000000000000000001")
    ///         .unwrap()
    ///         .express_as_power(),
    ///     None
    /// );
    /// ```
    fn express_as_power(&self) -> Option<(Self, u64)> {
        match self {
            // use the single-limb express_as_power impl for primitive integers
            Self(Small(small)) => small
                .express_as_power()
                .map(|(root, exp)| (Self::from(root), exp)),
            Self(Large(_)) => express_as_power_with_sign(self, false),
        }
    }
}

impl IsPower for Natural {
    /// Determines whether a [`Natural`] is a perfect power.
    ///
    /// A perfect power is any number of the form $a^x$ where $x > 1$, with $a$ and $x$ both
    /// integers. In particular, 0 and 1 are considered perfect powers.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `self.significant_bits()`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::basic::traits::{One, Zero};
    /// use malachite_base::num::factorization::traits::IsPower;
    /// use malachite_nz::natural::Natural;
    ///
    /// assert_eq!(Natural::ZERO.is_power(), true);
    /// assert_eq!(Natural::ONE.is_power(), true);
    /// assert_eq!(Natural::from(4u32).is_power(), true);
    /// assert_eq!(Natural::from(6u32).is_power(), false);
    /// assert_eq!(Natural::from(8u32).is_power(), true);
    /// assert_eq!(
    ///     Natural::from_str("1000000000000000000000000000000")
    ///         .unwrap()
    ///         .is_power(),
    ///     true
    /// );
    /// assert_eq!(
    ///     Natural::from_str("1000000000000000000000000000001")
    ///         .unwrap()
    ///         .is_power(),
    ///     false
    /// );
    /// ```
    fn is_power(&self) -> bool {
        match self {
            // use the single-limb is_power impl for primitive integers
            Self(Small(small)) => small.is_power(),
            Self(Large(xs)) => limbs_is_power(xs, false),
        }
    }
}
