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
use alloc::vec::Vec;
use core::cmp::{Ordering, max, min};
use core::iter::{Product, once};
use malachite_base::num::arithmetic::traits::{NextPowerOf2, Parity, PowerOf2, SubMul};
use malachite_base::num::basic::traits::{One, Zero};
use malachite_base::num::conversion::traits::{ExactFrom, SaturatingFrom};
use malachite_base::num::exponential::traits::CeilingLogBase2;
use malachite_base::num::logic::traits::{BitAccess, SignificantBits};
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::integer::Integer;
use malachite_nz::natural::Natural;

// The product of two positive numbers: the exact one if it has at most `prec` bits, and otherwise
// rounded down. Exact products keep the numbers short, so that later products are faster.
fn mul_floor(x: &BigExponentFloat, y: &BigExponentFloat, prec: u64) -> BigExponentFloat {
    let bits = x.get_prec().unwrap() + y.get_prec().unwrap();
    x.mul_prec_round_ref_ref(y, min(bits, prec), Floor).0
}

// The product of one or more positive numbers, by a balanced tree with `mul_floor`
fn product_floor(mut xs: Vec<BigExponentFloat>, prec: u64) -> BigExponentFloat {
    while xs.len() > 1 {
        xs = xs
            .chunks(2)
            .map(|pair| {
                if let [x, y] = pair {
                    mul_floor(x, y, prec)
                } else {
                    pair[0].clone()
                }
            })
            .collect();
    }
    xs.pop().unwrap()
}

// `product_floor` for `u64`s
fn product_of_u64s_floor(xs: &[u64], prec: u64) -> BigExponentFloat {
    let bits = xs.iter().max().unwrap().significant_bits();
    // The product of a chunk has at most `prec` bits, or it is a single number.
    let chunk_len = usize::saturating_from(max(prec / bits, 1));
    let products = xs
        .chunks(chunk_len)
        .map(|chunk| BigExponentFloat::from(Natural::product(chunk.iter())))
        .collect();
    product_floor(products, prec)
}

// The product p of x_k^k for 0 <= k < 2^d is found by pairs: if y_k = x_(2k) * x_(2k + 1), then p
// is the square of the product of the y_k^k, times the product of the x_(2k + 1). This step divides
// the number of bases by 2. There are about 2^(d + 1) multiplications, and most of them are of
// short numbers.
//
// Every operation is exact or rounded down. Let n = 2^d and u = 2^(1 - `prec`), and let each base
// be the result of one rounding at most. Then there are at most n^2 / 2 roundings of the bases
// behind the result (each counted as often as the power says) and at most n^2 / 2 + 2n other
// roundings, together at most 2n^2, and each of them makes the result smaller by a factor of 1 - u
// at most. So the upper bound is 1 + 4 * n^2 * u times as large as the lower one.
//
// This is equivalent to the product by pairs in `AzBigExpFloat/GlaisherKinkelin.lean`, Azurite.
struct PowerProduct {
    // for each step, the product of the bases with odd indices
    factors: Vec<BigExponentFloat>,
    prec: u64,
}

impl PowerProduct {
    fn finish(self) -> Bracket {
        let prec = self.prec;
        let d = u64::exact_from(self.factors.len());
        let mut product = BigExponentFloat::ONE;
        for factor in self.factors.into_iter().rev() {
            product = mul_floor(&mul_floor(&product, &product, prec), &factor, prec);
        }
        let excess = &product >> (prec - (d << 1) - 3);
        let hi = product.add_prec_round_ref_val(excess, prec, Ceiling).0;
        (product, hi)
    }

    // The remaining steps, with more than one base, whose number is a power of 2
    fn floats(mut self, mut xs: Vec<BigExponentFloat>) -> Bracket {
        let prec = self.prec;
        while xs.len() > 1 {
            let odd = xs.iter().skip(1).step_by(2).cloned().collect();
            self.factors.push(product_floor(odd, prec));
            xs = xs
                .as_chunks::<2>()
                .0
                .iter()
                .map(|[x, y]| mul_floor(x, y, prec))
                .collect();
        }
        self.finish()
    }
}

// The product of f(k)^k for 1 <= k <= `count`, where the f(k) are positive. See `PowerProduct`. If
// `count` is small, Horner's rule on the bits of the exponents is faster: the factor for the ith
// bit is the product of f(k) for the numbers k whose ith bit is set.
pub(crate) fn power_product_encl<F: Fn(u64) -> u64>(f: F, count: u64, prec: u64) -> Bracket {
    if count < 256 {
        let mut product = encl_exact(BigExponentFloat::ONE);
        for i in (0..count.significant_bits()).rev() {
            let factor = Natural::product((1..=count).filter(|k| k.get_bit(i)).map(&f));
            product = encl_mul(prec, &product, &product);
            product = encl_mul(prec, &product, &natural_encl(&factor, prec));
        }
        return product;
    }
    let mut xs: Vec<u64> = once(1).chain((1..=count).map(f)).collect();
    xs.resize(xs.len().next_power_of_2(), 1);
    let mut product = PowerProduct {
        factors: Vec::new(),
        prec,
    };
    while xs.len() > 1 {
        let odd: Vec<u64> = xs.iter().skip(1).step_by(2).copied().collect();
        product.factors.push(product_of_u64s_floor(&odd, prec));
        let pairs = xs
            .as_chunks::<2>()
            .0
            .iter()
            .map(|[x, y]| x.checked_mul(*y))
            .collect::<Option<Vec<u64>>>();
        if let Some(pairs) = pairs {
            xs = pairs;
        } else {
            return product.floats(
                xs.as_chunks::<2>()
                    .0
                    .iter()
                    .map(|pair| BigExponentFloat::from(Natural::product(pair.iter())))
                    .collect(),
            );
        }
    }
    product.finish()
}

// The product of x_k^k for 1 <= k <= n, where the x_k are positive and exact. See `PowerProduct`.
pub(crate) fn float_power_product_encl<I: Iterator<Item = BigExponentFloat>>(
    xs: I,
    prec: u64,
) -> Bracket {
    let mut xs: Vec<BigExponentFloat> = once(BigExponentFloat::ONE).chain(xs).collect();
    xs.resize(xs.len().next_power_of_2(), BigExponentFloat::ONE);
    PowerProduct {
        factors: Vec::new(),
        prec,
    }
    .floats(xs)
}

// The Glaisher-Kinkelin constant at the Ziv level `w`. By the Euler-Maclaurin formula,
//
// A = h * n^(-n^2 / 2 + n / 2 - 1/12) * e^(n^2 / 4 - s),
//
// where h is the product of k^k for 1 <= k < n, s has the asymptotic expansion t_1 - t_2 + t_3 -
// ..., and t_k = |B_(2k + 2)| / (2k(2k + 1)(2k + 2) * n^(2k)). The remainder of the expansion is
// between 0 and the first term that is left out. And t_k = a_(k + 1) / (2k * n^(2k)), where the a_k
// are the coefficients of Stirling's series.
//
// Here n = 2^m, so that the divisions by powers of n are shifts. Let 2^e <= h < 2^(e + 1) (it
// doesn't matter if e is a little different). Then
//
// A = h / 2^e * exp(n^2 / 4 - c / 12 * ln(2) - s), where c = 6m(n^2 - n) + m - 12e.
//
// The argument of the exponential function is small, since A and h / 2^e are close to 1. About 2m +
// lg(m) bits are lost in the subtraction.
//
// n is at least about `w`, so the terms become less than 2^(-`w` - 16) long before they begin to
// increase, which is at k = pi * n. At a high precision a greater n is better, since then fewer
// tangent numbers are needed. The choice of m is based on rough timings (2027-01-01).
//
// This is equivalent to `glaisherKinkelinCore` and the functions that it uses from
// `AzBigExpFloat/GlaisherKinkelin.lean`, Azurite.
pub(crate) fn glaisher_kinkelin_constant_encl(w: u64, state: &LnGammaState) -> Option<Bracket> {
    let m = w.ceiling_log_base_2() + if w < 16384 { 0 } else { 2 };
    let prec = w + (m << 1) + m.significant_bits() + 32;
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
    let n = u64::power_of_2(m);
    let (lo, hi) = power_product_encl(|k| k, n - 1, prec);
    let e = lo.get_exponent().unwrap() - Integer::ONE;
    let c = Integer::from(6 * m * n * (n - 1) + m)
        .sub_mul(const { Integer::const_from_unsigned(12) }, &e);
    let ln_2 = floor_bracket(BigExponentFloat::ln_2_prec_round(prec, Floor).0, prec);
    let c_ln_2 = encl_mul(prec, &encl_exact(BigExponentFloat::from(c)), &ln_2);
    let twelve = encl_exact(const { BigExponentFloat::const_from_unsigned(12) });
    // n^2 / 4
    let quarter_square = encl_exact(BigExponentFloat::power_of_2((m << 1) - 2));
    let exponent = encl_sub(
        prec,
        &encl_sub(prec, &quarter_square, &encl_div(prec, &c_ln_2, &twelve)),
        &s,
    );
    let scale = power_of_2_integer(-e);
    Some(encl_mul(
        w + 32,
        &(lo * &scale, hi * scale),
        &exp_encl(w + 32, &exponent)?,
    ))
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
