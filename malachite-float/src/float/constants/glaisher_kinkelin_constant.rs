// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::Float;
use crate::big_exponent_float::BigExponentFloat;
use crate::big_exponent_float::bracket::*;
use crate::big_exponent_float::conversion::float_from_big_exponent_float::*;
use crate::big_exponent_float::exponential::exp::power_of_2_integer;
use crate::big_exponent_float::gamma::gamma::LnGammaState;
use core::cmp::{Ordering, max};
use core::iter::Product;
use malachite_base::num::arithmetic::traits::{Parity, PowerOf2};
use malachite_base::num::basic::traits::{One, Zero};
use malachite_base::num::conversion::traits::SaturatingFrom;
use malachite_base::num::exponential::traits::CeilingLogBase2;
use malachite_base::num::logic::traits::BitAccess;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::integer::Integer;
use malachite_nz::natural::Natural;

// The product of k^k for 1 <= k < 2^`m`. It is found by Horner's rule on the bits of the exponents:
// the factor for the ith bit is the product of the numbers k whose ith bit is set.
fn hyperfactorial_encl(m: u64, prec: u64) -> Bracket {
    let mut product = encl_exact(BigExponentFloat::ONE);
    for i in (0..m).rev() {
        let factor = Natural::product((1..u64::power_of_2(m)).filter(|k| k.get_bit(i)));
        product = encl_mul(prec, &product, &product);
        product = encl_mul(prec, &product, &natural_encl(&factor, prec));
    }
    product
}

// The Glaisher-Kinkelin constant at the Ziv level `w`. By the Euler-Maclaurin formula,
//
// A = 1^1 * 2^2 * ... * n^n * n^(-n^2 / 2 - n / 2 - 1/12) * e^(n^2 / 4 - s),
//
// where s has the asymptotic expansion t_1 - t_2 + t_3 - ..., and t_k = |B_(2k + 2)| / (2k(2k +
// 1)(2k + 2) * n^(2k)). The remainder of the expansion is between 0 and the first term that is left
// out. Here n = 2^m, so that the powers of n are shifts, except for n^(1/12). No logarithm is
// needed. And t_k = a_(k + 1) / (2k * n^(2k)), where the a_k are the coefficients of Stirling's
// series.
//
// n is about `w`, so the terms become less than 2^(-`w` - 16) long before they begin to increase,
// which is at k = pi * n. The logarithms of the product and of n^(-n^2 / 2) are less than n^3, and
// Horner's rule multiplies an error by n at most, so 2m + 32 additional bits are enough.
//
// This is equivalent to `glaisherKinkelinCore` and the functions that it uses from
// `AzBigExpFloat/GlaisherKinkelin.lean`, Azurite, which use an n that isn't a power of 2, and
// logarithms.
fn glaisher_kinkelin_constant_encl(w: u64, state: &LnGammaState) -> Option<Bracket> {
    let m = w.ceiling_log_base_2();
    let prec = w + (m << 1) + 32;
    let tolerance = power_of_2_integer(-Integer::from(w + 16));
    let mut s = encl_exact(BigExponentFloat::ZERO);
    let mut term_prec = w + 32;
    let mut k = 1u64;
    loop {
        let (lo, hi) = state.stirling_coefficient(k + 1, term_prec);
        // t_k
        let shift = ((m * k) << 1) + 1;
        let (lo, hi) = encl_div(
            term_prec,
            &(lo >> shift, hi >> shift),
            &encl_exact(BigExponentFloat::from(k)),
        );
        if hi <= tolerance {
            if k.odd() {
                s.1.add_prec_round_assign(hi, prec, Ceiling);
            } else {
                s.0.sub_prec_round_assign(hi, prec, Floor);
            }
            break;
        }
        // The terms decrease, so if this one is less than 2^-e, the next one needs e fewer bits.
        let e = u64::saturating_from(&-hi.get_exponent().unwrap());
        term_prec = max(BOUND_PREC, (w + 32).saturating_sub(e));
        s = if k.odd() {
            encl_add(prec, &s, &(lo, hi))
        } else {
            encl_sub(prec, &s, &(lo, hi))
        };
        k += 1;
    }
    // n^2 / 4
    let quarter_square = encl_exact(BigExponentFloat::power_of_2((m << 1) - 2));
    let exp = exp_encl(prec, &encl_sub(prec, &quarter_square, &s))?;
    // n^(1/12)
    let root = floor_bracket(
        BigExponentFloat::power_of_2(m)
            .root_u_prec_round(12, prec, Floor)
            .0,
        prec,
    );
    let (lo, hi) = encl_div(
        prec,
        &encl_mul(prec, &hyperfactorial_encl(m, prec), &exp),
        &root,
    );
    // The factor n^n of the product isn't in `hyperfactorial_encl`, so the remaining power of n is
    // n^(-(n^2 - n) / 2).
    let shift = m * ((u64::power_of_2(m << 1) - u64::power_of_2(m)) >> 1);
    Some((lo >> shift, hi >> shift))
}

impl Float {
    /// Returns an approximation of the Glaisher–Kinkelin constant $A$, with the given precision
    /// and rounded using the given [`RoundingMode`]. An [`Ordering`] is also returned, indicating
    /// whether the rounded value is less than or greater than the exact value of the constant. (The
    /// rounded value is never equal to the exact value.)
    ///
    /// $$
    /// x = A+\varepsilon=
    /// \lim_{n\to\infty}\frac{1^1 2^2\cdots n^n}{n^{n^2/2+n/2+1/12}e^{-n^2/4}}+\varepsilon.
    /// $$
    /// - If $m$ is not `Nearest`, then $|\varepsilon| < 2^{-p+1}$.
    /// - If $m$ is `Nearest`, then $|\varepsilon| < 2^{-p}$.
    ///
    /// It isn't known whether the constant is irrational. Finding the result takes it not to be a
    /// rounding boundary, which is a number with at most `prec + 1` significant bits. It isn't one
    /// for any `prec` up to 100,000, and nothing suggests that it ever is; but this function would
    /// not terminate if it were.
    ///
    /// The output has precision `prec`.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `prec`.
    ///
    /// # Panics
    /// Panics if `prec` is zero or if `rm` is `Exact`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use std::cmp::Ordering::*;
    ///
    /// let (glaisher_kinkelin_constant, o) =
    ///     Float::glaisher_kinkelin_constant_prec_round(100, Floor);
    /// assert_eq!(
    ///     glaisher_kinkelin_constant.to_string(),
    ///     "1.2824271291006226368753425688683"
    /// );
    /// assert_eq!(o, Less);
    ///
    /// let (glaisher_kinkelin_constant, o) =
    ///     Float::glaisher_kinkelin_constant_prec_round(100, Ceiling);
    /// assert_eq!(
    ///     glaisher_kinkelin_constant.to_string(),
    ///     "1.2824271291006226368753425688699"
    /// );
    /// assert_eq!(o, Greater);
    /// ```
    pub fn glaisher_kinkelin_constant_prec_round(prec: u64, rm: RoundingMode) -> (Self, Ordering) {
        assert_ne!(prec, 0);
        assert_ne!(rm, Exact, "Inexact Glaisher-Kinkelin constant");
        let state = LnGammaState::new(false);
        let (a, o) = ziv_loop_certified_from(
            &|w| strict_bracket(glaisher_kinkelin_constant_encl(w, &state), w),
            prec,
            rm,
            max(64, prec + 32),
        );
        float_from_rounded_big_exponent_float(a, o, prec, rm)
    }

    /// Returns an approximation of the Glaisher–Kinkelin constant $A$, with the given precision
    /// and rounded to the nearest [`Float`] of that precision. An [`Ordering`] is also returned,
    /// indicating whether the rounded value is less than or greater than the exact value of the
    /// constant. (The rounded value is never equal to the exact value.)
    ///
    /// $$
    /// x = A+\varepsilon=
    /// \lim_{n\to\infty}\frac{1^1 2^2\cdots n^n}{n^{n^2/2+n/2+1/12}e^{-n^2/4}}+\varepsilon.
    /// $$
    /// - $|\varepsilon| < 2^{-p}$.
    ///
    /// It isn't known whether the constant is irrational. Finding the result takes it not to be a
    /// rounding boundary, which is a number with at most `prec + 1` significant bits. It isn't one
    /// for any `prec` up to 100,000, and nothing suggests that it ever is; but this function would
    /// not terminate if it were.
    ///
    /// The output has precision `prec`.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `prec`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use malachite_float::Float;
    /// use std::cmp::Ordering::*;
    ///
    /// let (glaisher_kinkelin_constant, o) = Float::glaisher_kinkelin_constant_prec(1);
    /// assert_eq!(glaisher_kinkelin_constant.to_string(), "1.0");
    /// assert_eq!(o, Less);
    ///
    /// let (glaisher_kinkelin_constant, o) = Float::glaisher_kinkelin_constant_prec(10);
    /// assert_eq!(glaisher_kinkelin_constant.to_string(), "1.2832");
    /// assert_eq!(o, Greater);
    ///
    /// let (glaisher_kinkelin_constant, o) = Float::glaisher_kinkelin_constant_prec(100);
    /// assert_eq!(
    ///     glaisher_kinkelin_constant.to_string(),
    ///     "1.2824271291006226368753425688699"
    /// );
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn glaisher_kinkelin_constant_prec(prec: u64) -> (Self, Ordering) {
        Self::glaisher_kinkelin_constant_prec_round(prec, Nearest)
    }
}
