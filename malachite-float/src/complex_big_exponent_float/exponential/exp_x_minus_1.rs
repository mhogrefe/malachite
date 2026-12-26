// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::big_exponent_float::arithmetic::sum::sum_helper;
use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::exponential::exp::{
    exp_error_exponent, exp_helper, nudged_imaginary_part,
};
use crate::complex_big_exponent_float::rounding::{
    beside, is_decisive_absolute, refine, refine_absolute, working_prec,
};
use crate::complex_big_exponent_float::trigonometric::from_polar_form::cos_and_sin;
use alloc::vec;
use alloc::vec::Vec;
use core::cmp::Ordering::{self, *};
use core::cmp::max;
use core::iter::once;
use malachite_base::num::arithmetic::traits::{DivExactAssign, Square};
use malachite_base::num::basic::integers::PrimitiveInt;
use malachite_base::num::basic::traits::{NegativeOne, One, Zero};
use malachite_base::num::conversion::traits::SaturatingFrom;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::integer::Integer;
use malachite_nz::platform::Limb;

// Whether the real part of e^z - 1 should be computed using a series, where |z| < 2^g. If so, about
// 8 terms are enough to begin with.
pub(crate) fn series_is_fast(g: &Integer, prec: u64) -> bool {
    *g < -Integer::from((prec + 64) >> 3)
}

// A number that rounds to `prec` bits, with any rounding mode, in the same way as the real part of
// e^z - 1 or ln(1 + z), where |z| < 2^g and `series_is_fast`. The real part must be irrational.
//
// `sum_series(n)` is s_n, the exact sum of the real parts of the terms of the series of degrees 1
// to n, in some form, and `subtract(s_n, t, w)` is s_n - t with a relative error of less than 2^(2
// - w).
//
// The rest of the series is at most 2|z|^(n + 1) / (n + 1)! in absolute value for e^z - 1, or
// 2|z|^(n + 1) / (n + 1) for ln(1 + z). Either is at most 2^(g(n + 1)). At first, n + 1 > w / -g +
// 5, so that this is less than 2^(5g - w). The first few terms may nearly cancel, but usually, as
// when z = b^2/2 + bi, the real part of e^z - 1 is still not much less than 2^(4g). More terms are
// needed when they cancel further: if z = -b^2/2 + bi, the real part of ln(1 + z) is b^4/8 - b^8/64
// + ..., which can only be told apart from b^4/8 using the terms up to degree 8. So n increases
// every time, even if g is so low that w / -g doesn't.
//
// If z is tiny, s_n is often so close to a number t with few bits that they can't be told apart
// using a reasonable precision: for example, if z = bi, s_n is -b^2/2 + b^4/24 - .... But s_n - t
// can be computed accurately, and if it's greater than the rest of the series in absolute value,
// its sign tells on which side of t the real part is.
pub(crate) fn real_part_from_series<
    T,
    F: Fn(u64) -> T,
    G: Fn(&T, &BigExponentFloat, u64) -> BigExponentFloat,
>(
    g: &Integer,
    prec: u64,
    sum_series: F,
    subtract: G,
) -> BigExponentFloat {
    let mut w = working_prec(prec);
    let mut increment = Limb::WIDTH;
    let mut min_n = 5;
    loop {
        let n = w / u64::saturating_from(g.unsigned_abs_ref()) + min_n;
        // The rest of the series is at most 2^`tail_exponent`.
        let tail_exponent = g * Integer::from(n + 1);
        let sum = sum_series(n);
        let q = subtract(&sum, &BigExponentFloat::ZERO, w);
        // It is not known whether the sum can be 0. If it is, try again with more terms.
        if let Some(q_exponent) = q.get_exponent() {
            // q differs from the real part by less than 2^`error_exponent`.
            let error_exponent =
                max(q_exponent - Integer::from(w - 2), tail_exponent.clone()) + Integer::ONE;
            if is_decisive_absolute(&q, prec, &error_exponent) {
                return q;
            }
            // Now t differs from q by less than 2^`error_exponent`, and from the real part by less
            // than twice that. If that is less than the distance between t and the next number with
            // `prec` + 1 bits, which is at least 2^(t's exponent - `prec` - 2), it only remains to
            // find the sign of the difference.
            let t = q.round_to_prec_ref(prec + 1).0;
            if error_exponent < t.get_exponent().unwrap() - Integer::from(prec + 3) {
                let d = subtract(&sum, &t, w);
                if d.get_exponent()
                    .is_some_and(|e| *e > tail_exponent + Integer::ONE)
                {
                    return beside(t, d > 0u32, prec);
                }
            }
        }
        w += increment;
        increment = w >> 1;
        min_n <<= 1;
    }
}

// The terms of the sum of the real parts of c_k (a + bi)^k for 1 <= k <= n, where the c_k are the n
// `coefficients`. The terms are products of powers of a and b and integers, and they are exact.
pub(crate) fn power_series_terms(
    a: &BigExponentFloat,
    b: &BigExponentFloat,
    coefficients: &[Integer],
) -> Vec<BigExponentFloat> {
    let powers = |x: &BigExponentFloat, len: usize| {
        let mut powers = vec![BigExponentFloat::ONE];
        for i in 0..len {
            powers.push(&powers[i] * x);
        }
        powers
    };
    let a_powers = powers(a, coefficients.len());
    // The powers of (bi)^2
    let b_powers = powers(&-b.square(), coefficients.len() >> 1);
    let mut terms = Vec::new();
    for (k, coefficient) in (1..).zip(coefficients) {
        // The coefficients are those of the binomial theorem, times `coefficient`.
        let mut coefficient = coefficient.clone();
        for (b_power, j) in b_powers.iter().zip((0..=k).step_by(2)) {
            let i = k - j;
            terms.push(BigExponentFloat::from(&coefficient) * &a_powers[i] * b_power);
            if i > 1 {
                coefficient *= Integer::from(i) * Integer::from(i - 1);
                coefficient.div_exact_assign(Integer::from(j + 1) * Integer::from(j + 2));
            }
        }
    }
    terms
}

// Subtracts t from the sum of the terms divided by a denominator. The sum is only rounded once, so
// it doesn't matter how much the terms cancel, or how far apart their exponents are.
pub(crate) fn subtract_from_series(
    (denominator, terms): &(BigExponentFloat, Vec<BigExponentFloat>),
    t: &BigExponentFloat,
    w: u64,
) -> BigExponentFloat {
    sum_helper(terms.iter().chain(once(&-(t * denominator))), w, Nearest)
        .0
        .div_prec_val_ref(denominator, w)
        .0
}

// n! and the terms of n! times the real part of the sum of (a + bi)^k / k! for 1 <= k <= n.
fn series_terms(
    a: &BigExponentFloat,
    b: &BigExponentFloat,
    n: u64,
) -> (BigExponentFloat, Vec<BigExponentFloat>) {
    // The coefficients are n! / k!.
    let mut factorial = Integer::ONE;
    let mut coefficients = Vec::new();
    for k in (1..=n).rev() {
        coefficients.push(factorial.clone());
        factorial *= Integer::from(k);
    }
    coefficients.reverse();
    (
        BigExponentFloat::from(factorial),
        power_series_terms(a, b, &coefficients),
    )
}

// An approximation of x - 1, and an e such that the approximation differs from y - 1 by less than
// 2^e, where x is an approximation of y whose relative error is less than 2^(2 - w).
pub(crate) fn subtract_1(x: BigExponentFloat, w: u64) -> (BigExponentFloat, Integer) {
    let x_exponent = x.get_exponent().unwrap().clone();
    let q = x.sub_prec(BigExponentFloat::ONE, w).0;
    let e = match q.get_exponent() {
        Some(e) => max(x_exponent, e.clone()),
        None => x_exponent,
    };
    // The two errors are less than 2^(e + 2 - w) and 2^(e - w).
    (q, e - Integer::from(w - 3))
}

// The parts of e^(a + bi) - 1 = (e^a cos(b) - 1) + e^a sin(b) i, not yet rounded: rounding either
// part of the result to the corresponding precision, with any rounding mode, gives the same value
// and `Ordering` as rounding that part of the exact result. a and b are finite, and b is nonzero.
//
// The imaginary part is that of e^(a + bi): see `unrounded_exp`. The real part is close to 0 near
// the curve a = -ln(cos(b)) = b^2/2 + b^4/12 + ..., so if a and b are tiny it is computed using the
// series for e^z - 1, rather than from e^a and cos(b). If a is very negative, the real part is so
// close to -1 that only the sign of cos(b) matters: |e^a cos(b)| < 2^a <= 2^(-p - 2), where p is
// the precision, and -1 is the only number with p + 1 bits that is within 2^(-p - 1) of -1.
//
// The loops end because the parts are irrational. This and the error bound for the series have been
// proved in Lean, as part of the Azurite project.
pub(crate) fn unrounded_exp_x_minus_1(
    a: &BigExponentFloat,
    b: &BigExponentFloat,
    (prec_re, prec_im): (u64, u64),
) -> ComplexBigExponentFloat {
    let (a_exponent, b_exponent) = (a.get_exponent(), b.get_exponent().unwrap());
    // |a + bi| < 2^g
    let g = a_exponent.map_or(b_exponent, |e| max(e, b_exponent)) + Integer::ONE;
    let real = if series_is_fast(&g, prec_re) {
        Some(real_part_from_series(
            &g,
            prec_re,
            |n| series_terms(a, b, n),
            subtract_from_series,
        ))
    } else {
        None
    };
    let g = exp_error_exponent(a_exponent.cloned(), b_exponent.clone());
    let imaginary = nudged_imaginary_part(a, b, &g, prec_im);
    let (real, imaginary) = match (real, imaginary) {
        (Some(real), Some(imaginary)) => return ComplexBigExponentFloat { real, imaginary },
        parts => parts,
    };
    let w = working_prec(max(prec_re, prec_im));
    let r = a.exp_prec_ref(w).0;
    let [(cos, _), (sin, _)] = cos_and_sin(b, None, w);
    // Three roundings give a relative error of slightly over 3 * 2^-w at most.
    ComplexBigExponentFloat {
        real: real.unwrap_or_else(|| {
            if *a <= -Integer::from(prec_re + 2) {
                return beside(BigExponentFloat::NEGATIVE_ONE, cos > 0u32, prec_re);
            }
            let q = subtract_1(cos.mul_prec_val_ref(&r, w).0, w);
            refine_absolute(q, prec_re, w, |w| {
                subtract_1(b.cos_prec_ref(w).0.mul_prec(a.exp_prec_ref(w).0, w).0, w)
            })
        }),
        imaginary: imaginary.unwrap_or_else(|| {
            refine(sin.mul_prec_val_ref(&r, w).0, prec_im, w, |w| {
                b.sin_prec_ref(w).0.mul_prec(a.exp_prec_ref(w).0, w).0
            })
        }),
    }
}

fn exp_x_minus_1_helper(
    x: &ComplexBigExponentFloat,
    (prec_re, prec_im): (u64, u64),
    (rm_re, rm_im): (RoundingMode, RoundingMode),
) -> (ComplexBigExponentFloat, Ordering, Ordering) {
    assert_ne!(prec_re, 0);
    assert_ne!(prec_im, 0);
    let (a, b) = (&x.real, &x.imaginary);
    if !a.is_finite() || !b.is_finite() {
        let mut z = exp_helper(x, (prec_re, prec_im), (rm_re, rm_im)).0;
        // The real part of the exponential is now infinite, NaN, or 0.
        if z.real == 0u32 {
            z.real = BigExponentFloat::NEGATIVE_ONE;
        }
        return (z, Equal, Equal);
    }
    if *b == 0u32 {
        let (real, o_re) = a.exp_x_minus_1_prec_round_ref(prec_re, rm_re);
        return (
            ComplexBigExponentFloat {
                real,
                imaginary: BigExponentFloat::ZERO,
            },
            o_re,
            Equal,
        );
    }
    unrounded_exp_x_minus_1(a, b, (prec_re, prec_im))
        .round_to_prec_round(prec_re, prec_im, rm_re, rm_im)
}

impl ComplexBigExponentFloat {
    /// Computes $e^x-1$, where $x$ is a [`ComplexBigExponentFloat`], rounding each part of the
    /// result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im`
    /// bits with `rm_im`. The [`ComplexBigExponentFloat`] is taken by value. Two [`Ordering`]s are
    /// also returned, indicating whether the real and imaginary parts of the rounded value are less
    /// than, equal to, or greater than those of the exact value. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = e^x-1+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(e^x-1)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(e^x-1)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(e^x-1)|\rfloor-p_r+1}$.
    /// - If $\Re(e^x-1)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(e^x-1)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(e^x-1)$, $p_i$, and $m_i$ in place of
    ///   $\Re(e^x-1)$, $p_r$, and $m_r$.
    ///
    /// If $x=a+bi$, the result is $(e^a\cos b-1)+e^a\sin(b)i$. The real part is accurate even if
    /// $e^a\cos b$ is close to 1, in which case computing the exponential and then subtracting 1
    /// would lose precision. Each part is rounded only once.
    ///
    /// Special cases:
    /// - $f(a)=e^a-1$, even if $a$ is NaN
    /// - $f(-\infty+bi)=-1$, even if $b$ is NaN or infinite
    /// - $f(\infty+bi)=\pm\infty\pm\infty i$ if $b$ is finite and nonzero, with the signs of $\cos
    ///   b$ and $\sin b$, and $\infty+\text{NaN}i$ if $b$ is NaN or infinite
    /// - $f(a+bi)=\text{NaN}+\text{NaN}i$ in all other cases where $a$ or $b$ is NaN, or $b$ is
    ///   infinite
    ///
    /// The result never overflows or underflows, but the exponent of its parts may be very large.
    ///
    /// Warning: if $a$ or $b$ has an exponent $e > 0$, it is reduced modulo $\log 2$ or $\pi/2$,
    /// which takes about $e$ bits of $\log 2$ or $\pi$. The time and memory needed therefore grow
    /// with the exponent, without any limit.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::exp_x_minus_1_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self`, and $e$ is the maximum of the
    /// exponents of the parts of `self` (0 if they are negative).
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the result cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().exp_x_minus_1_prec_round(5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-2.38-0.57329082i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.exp_x_minus_1_prec_round(20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-2.2724266-0.562i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn exp_x_minus_1_prec_round(
        self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        exp_x_minus_1_helper(&self, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes $e^x-1$, where $x$ is a [`ComplexBigExponentFloat`], rounding each part of the
    /// result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im`
    /// bits with `rm_im`. The [`ComplexBigExponentFloat`] is taken by reference. Two [`Ordering`]s
    /// are also returned, indicating whether the real and imaginary parts of the rounded value are
    /// less than, equal to, or greater than those of the exact value. Whenever a part of the result
    /// is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = e^x-1+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(e^x-1)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(e^x-1)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(e^x-1)|\rfloor-p_r+1}$.
    /// - If $\Re(e^x-1)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(e^x-1)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(e^x-1)$, $p_i$, and $m_i$ in place of
    ///   $\Re(e^x-1)$, $p_r$, and $m_r$.
    ///
    /// If $x=a+bi$, the result is $(e^a\cos b-1)+e^a\sin(b)i$. The real part is accurate even if
    /// $e^a\cos b$ is close to 1, in which case computing the exponential and then subtracting 1
    /// would lose precision. Each part is rounded only once.
    ///
    /// Special cases:
    /// - $f(a)=e^a-1$, even if $a$ is NaN
    /// - $f(-\infty+bi)=-1$, even if $b$ is NaN or infinite
    /// - $f(\infty+bi)=\pm\infty\pm\infty i$ if $b$ is finite and nonzero, with the signs of $\cos
    ///   b$ and $\sin b$, and $\infty+\text{NaN}i$ if $b$ is NaN or infinite
    /// - $f(a+bi)=\text{NaN}+\text{NaN}i$ in all other cases where $a$ or $b$ is NaN, or $b$ is
    ///   infinite
    ///
    /// The result never overflows or underflows, but the exponent of its parts may be very large.
    ///
    /// Warning: if $a$ or $b$ has an exponent $e > 0$, it is reduced modulo $\log 2$ or $\pi/2$,
    /// which takes about $e$ bits of $\log 2$ or $\pi$. The time and memory needed therefore grow
    /// with the exponent, without any limit.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::exp_x_minus_1_prec_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self`, and $e$ is the maximum of the
    /// exponents of the parts of `self` (0 if they are negative).
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the result cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.exp_x_minus_1_prec_round_ref(5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-2.38-0.57329082i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.exp_x_minus_1_prec_round_ref(20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-2.2724266-0.562i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn exp_x_minus_1_prec_round_ref(
        &self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        exp_x_minus_1_helper(self, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Replaces a [`ComplexBigExponentFloat`] $x$ with $e^x-1$, rounding each part of the result:
    /// the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with
    /// `rm_im`. Two [`Ordering`]s are returned, indicating whether the real and imaginary parts of
    /// the rounded value are less than, equal to, or greater than those of the exact value.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets e^x-1+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(e^x-1)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(e^x-1)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(e^x-1)|\rfloor-p_r+1}$.
    /// - If $\Re(e^x-1)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(e^x-1)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(e^x-1)$, $p_i$, and $m_i$ in place of
    ///   $\Re(e^x-1)$, $p_r$, and $m_r$.
    ///
    /// See [`ComplexBigExponentFloat::exp_x_minus_1_prec_round`] for the special cases.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::exp_x_minus_1_prec_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self`, and $e$ is the maximum of the
    /// exponents of the parts of `self` (0 if they are negative).
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the result cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.exp_x_minus_1_prec_round_assign(5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "-2.38-0.57329082i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.exp_x_minus_1_prec_round_assign(20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "-2.2724266-0.562i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    pub fn exp_x_minus_1_prec_round_assign(
        &mut self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) = exp_x_minus_1_helper(self, (prec_re, prec_im), (rm_re, rm_im));
        (o_re, o_im)
    }

    /// Computes $e^x-1$, where $x$ is a [`ComplexBigExponentFloat`], rounding the real part of the
    /// result to the nearest value with `prec_re` bits, and the imaginary part to the nearest value
    /// with `prec_im` bits. The [`ComplexBigExponentFloat`] is taken by value. Two [`Ordering`]s
    /// are also returned, indicating whether the real and imaginary parts of the rounded value are
    /// less than, equal to, or greater than those of the exact value. Whenever a part of the result
    /// is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,p_r,p_i) = e^x-1+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(e^x-1)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(e^x-1)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(e^x-1)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(e^x-1)$ and $p_i$ in place of $\Re(e^x-1)$
    ///   and $p_r$.
    ///
    /// See [`ComplexBigExponentFloat::exp_x_minus_1_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::exp_x_minus_1_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self`, and $e$ is the maximum of the
    /// exponents of the parts of `self` (0 if they are negative).
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().exp_x_minus_1_prec(5, 20);
    /// assert_eq!(z.to_string(), "-2.25-0.5732918i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = x.exp_x_minus_1_prec(20, 5);
    /// assert_eq!(z.to_string(), "-2.2724266-0.562i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn exp_x_minus_1_prec(self, prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        exp_x_minus_1_helper(&self, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes $e^x-1$, where $x$ is a [`ComplexBigExponentFloat`], rounding the real part of the
    /// result to the nearest value with `prec_re` bits, and the imaginary part to the nearest value
    /// with `prec_im` bits. The [`ComplexBigExponentFloat`] is taken by reference. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded value are less than, equal to, or greater than those of the exact value. Whenever a
    /// part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,p_r,p_i) = e^x-1+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(e^x-1)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(e^x-1)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(e^x-1)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(e^x-1)$ and $p_i$ in place of $\Re(e^x-1)$
    ///   and $p_r$.
    ///
    /// See [`ComplexBigExponentFloat::exp_x_minus_1_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::exp_x_minus_1_prec_round_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self`, and $e$ is the maximum of the
    /// exponents of the parts of `self` (0 if they are negative).
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.exp_x_minus_1_prec_ref(5, 20);
    /// assert_eq!(z.to_string(), "-2.25-0.5732918i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = x.exp_x_minus_1_prec_ref(20, 5);
    /// assert_eq!(z.to_string(), "-2.2724266-0.562i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn exp_x_minus_1_prec_ref(&self, prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        exp_x_minus_1_helper(self, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Replaces a [`ComplexBigExponentFloat`] $x$ with $e^x-1$, rounding the real part of the
    /// result to the nearest value with `prec_re` bits, and the imaginary part to the nearest value
    /// with `prec_im` bits. Two [`Ordering`]s are returned, indicating whether the real and
    /// imaginary parts of the rounded value are less than, equal to, or greater than those of the
    /// exact value. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// x \gets e^x-1+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(e^x-1)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(e^x-1)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(e^x-1)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(e^x-1)$ and $p_i$ in place of $\Re(e^x-1)$
    ///   and $p_r$.
    ///
    /// See [`ComplexBigExponentFloat::exp_x_minus_1_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::exp_x_minus_1_prec_round_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self`, and $e$ is the maximum of the
    /// exponents of the parts of `self` (0 if they are negative).
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.exp_x_minus_1_prec_assign(5, 20);
    /// assert_eq!(x.to_string(), "-2.25-0.5732918i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.exp_x_minus_1_prec_assign(20, 5);
    /// assert_eq!(x.to_string(), "-2.2724266-0.562i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    pub fn exp_x_minus_1_prec_assign(
        &mut self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) = exp_x_minus_1_helper(self, (prec_re, prec_im), (Nearest, Nearest));
        (o_re, o_im)
    }
}
