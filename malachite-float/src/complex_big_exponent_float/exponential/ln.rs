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
use crate::complex_big_exponent_float::exponential::exp_x_minus_1::{
    power_series_terms, real_part_from_series, series_is_fast, subtract_from_series,
};
use crate::complex_big_exponent_float::rounding::{refine, working_prec};
use alloc::vec;
use alloc::vec::Vec;
use core::cmp::Ordering::{self, *};
use core::cmp::max;
use core::iter::once;
use malachite_base::num::arithmetic::traits::{Abs, DivExact, Parity, Square};
use malachite_base::num::basic::traits::{Infinity, NaN, NegativeInfinity, NegativeOne, One, Zero};
use malachite_base::num::number_theory::traits::Factorial;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::integer::Integer;
use malachite_nz::natural::Natural;

// n! and the terms of n! times the real part of the sum of (-1)^(k + 1) (x + yi)^k / k for 1 <= k
// <= n.
fn ln_series_terms(
    x: &BigExponentFloat,
    y: &BigExponentFloat,
    n: u64,
) -> (BigExponentFloat, Vec<BigExponentFloat>) {
    let factorial = Integer::from(Natural::factorial(n));
    let coefficients: Vec<Integer> = (1..=n)
        .map(|k| {
            let c = (&factorial).div_exact(Integer::from(k));
            if k.odd() { c } else { -c }
        })
        .collect();
    (
        BigExponentFloat::from(factorial),
        power_series_terms(x, y, &coefficients),
    )
}

// A number that rounds to `prec` bits, with any rounding mode, in the same way as ln|w|, for a
// complex number w: ln|w| itself if it is 0 or -Infinity, and otherwise a number that rounds in the
// same way as it.
//
// |w|^2 is the sum of `terms`. If w is close to 1, -1, i, or -i, then w is that number times 1 + x
// + yi or its conjugate, for one of the pairs (x, y) in `offsets`.
//
// ln|w| is ln(|w|^2) / 2. |w|^2 is a dyadic rational, so if it isn't 0 or 1 its logarithm is
// irrational, and the loops end. But if w is extremely close to 1, for example, then ln|w| may be
// extremely close to a number with few bits: for example, ln|1 + yi| = y^2/2 - y^4/4 + .... So the
// series for the real part of ln(1 + x + yi), which is ln|w|, is used instead; see
// `real_part_from_series`. Otherwise, neither part of w is tiny if w is close to the unit circle,
// so that |w|^2 is no closer to 1 than the length of the input allows.
//
// This has been proved correct in Lean, as part of the Azurite project, except that there the
// approximations are replaced by intervals.
pub(crate) fn unrounded_ln_abs(
    terms: &[BigExponentFloat],
    offsets: &[(BigExponentFloat, BigExponentFloat)],
    prec: u64,
) -> BigExponentFloat {
    // An approximation of |w|^2 - 1 with a relative error of at most 2^-w
    let u = |w| {
        let minus_1 = BigExponentFloat::NEGATIVE_ONE;
        sum_helper(terms.iter().chain(once(&minus_1)), w, Nearest).0
    };
    if sum_helper(terms.iter(), 1, Nearest).0 == 0u32 {
        return BigExponentFloat::NEGATIVE_INFINITY;
    }
    let first_u = u(10);
    if first_u == 0u32 {
        return BigExponentFloat::ZERO;
    }
    for (x, y) in offsets {
        // |x + yi| < 2^g. At least one of x and y is nonzero.
        let g = max(x.get_exponent(), y.get_exponent()).unwrap() + Integer::ONE;
        if series_is_fast(&g, prec) {
            return real_part_from_series(
                &g,
                prec,
                |n| ln_series_terms(x, y, n),
                subtract_from_series,
            );
        }
    }
    // Let u be |w|^2 - 1. If |u| < 1/4, then ln(1 + u) is computed from an approximation of u with
    // a relative error of at most 2^(-w - 1). That gives a relative error of at most 2^-w.
    // Otherwise, |w|^2 is approximated instead, and since |ln(|w|^2)| >= ln(5/4) > 0.22, that gives
    // a relative error of at most 2.3 * 2^-w. Rounding the logarithm adds 2^-w.
    let is_close_to_1 = first_u.get_exponent().is_some_and(|e| *e < -1i32);
    let approximate = |w| {
        if is_close_to_1 {
            u(w + 1).ln_1_plus_x_prec(w).0
        } else {
            sum_helper(terms.iter(), w + 1, Nearest).0.ln_prec(w).0
        }
    };
    let w = working_prec(prec);
    refine(approximate(w), prec, w, approximate) >> 1u32
}

// Whether 1/2 <= |x| < 2.
fn is_near_1(x: &BigExponentFloat) -> bool {
    x.get_exponent().is_some_and(|e| *e == 0u32 || *e == 1u32)
}

// The arguments of `unrounded_ln_abs` for w = a + bi. a and b are finite.
pub(crate) fn abs_squared_terms(
    a: &BigExponentFloat,
    b: &BigExponentFloat,
) -> (
    Vec<BigExponentFloat>,
    Vec<(BigExponentFloat, BigExponentFloat)>,
) {
    let mut offsets = Vec::new();
    for (x, y) in [(a, b), (b, a)] {
        if is_near_1(x) {
            offsets.push((x.abs() - BigExponentFloat::ONE, y.clone()));
        }
    }
    (vec![a.square(), b.square()], offsets)
}

// A number that rounds to `prec` bits, with any rounding mode, in the same way as ln|a + bi|. a and
// b are finite.
pub(crate) fn unrounded_ln_abs_of_parts(
    a: &BigExponentFloat,
    b: &BigExponentFloat,
    prec: u64,
) -> BigExponentFloat {
    let (terms, offsets) = abs_squared_terms(a, b);
    unrounded_ln_abs(&terms, &offsets, prec)
}

// The real part of the logarithm of a complex number, one of whose parts is infinite or NaN.
pub(crate) const fn special_real_part(x: &ComplexBigExponentFloat) -> BigExponentFloat {
    if x.real.is_infinite() || x.imaginary.is_infinite() {
        BigExponentFloat::INFINITY
    } else {
        BigExponentFloat::NAN
    }
}

fn ln_helper(
    x: &ComplexBigExponentFloat,
    (prec_re, prec_im): (u64, u64),
    (rm_re, rm_im): (RoundingMode, RoundingMode),
) -> (ComplexBigExponentFloat, Ordering, Ordering) {
    assert_ne!(prec_re, 0);
    assert_ne!(prec_im, 0);
    let (a, b) = (&x.real, &x.imaginary);
    let (real, o_re) = if a.is_finite() && b.is_finite() {
        unrounded_ln_abs_of_parts(a, b, prec_re).round_to_prec_round(prec_re, rm_re)
    } else {
        (special_real_part(x), Equal)
    };
    let (imaginary, o_im) = x.arg_prec_round_ref(prec_im, rm_im);
    (ComplexBigExponentFloat { real, imaginary }, o_re, o_im)
}

impl ComplexBigExponentFloat {
    /// Computes $\ln x$, where $x$ is a [`ComplexBigExponentFloat`], rounding each part of the
    /// result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im`
    /// bits with `rm_im`. The [`ComplexBigExponentFloat`] is taken by value. Two [`Ordering`]s are
    /// also returned, indicating whether the real and imaginary parts of the rounded value are less
    /// than, equal to, or greater than those of the exact value. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = \ln x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\ln x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(\ln x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(\ln x)|\rfloor-p_r+1}$.
    /// - If $\Re(\ln x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\ln x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\ln x)$, $p_i$, and $m_i$ in place of
    ///   $\Re(\ln x)$, $p_r$, and $m_r$.
    ///
    /// If $x=a+bi$, the result is $\ln|x|+\arg(x)i$, where the argument is in $(-\pi,\pi]$: this is
    /// the principal logarithm, whose branch cut is the negative real axis. The real part is
    /// accurate even if $|x|$ is close to 1. Each part is rounded only once.
    ///
    /// Special cases:
    /// - If $x$ is zero, the real part is $-\infty$
    /// - If a part of $x$ is infinite, the real part is $\infty$, even if the other part is NaN
    /// - Otherwise, if a part of $x$ is NaN, both parts are NaN
    /// - The special cases of the imaginary part are those of
    ///   [`ComplexBigExponentFloat::arg_prec_round`]. In particular, it is $\pi$ if $x$ is real and
    ///   negative
    ///
    /// The result never overflows or underflows.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::ln_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`.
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
    /// let (z, o_re, o_im) = x.clone().ln_prec_round(5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "1.0-1.4487782i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.ln_prec_round(20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "1.0074635-1.44i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn ln_prec_round(
        self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        ln_helper(&self, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes $\ln x$, where $x$ is a [`ComplexBigExponentFloat`], rounding each part of the
    /// result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im`
    /// bits with `rm_im`. The [`ComplexBigExponentFloat`] is taken by reference. Two [`Ordering`]s
    /// are also returned, indicating whether the real and imaginary parts of the rounded value are
    /// less than, equal to, or greater than those of the exact value. Whenever a part of the result
    /// is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = \ln x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\ln x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(\ln x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(\ln x)|\rfloor-p_r+1}$.
    /// - If $\Re(\ln x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\ln x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\ln x)$, $p_i$, and $m_i$ in place of
    ///   $\Re(\ln x)$, $p_r$, and $m_r$.
    ///
    /// If $x=a+bi$, the result is $\ln|x|+\arg(x)i$, where the argument is in $(-\pi,\pi]$: this is
    /// the principal logarithm, whose branch cut is the negative real axis. The real part is
    /// accurate even if $|x|$ is close to 1. Each part is rounded only once.
    ///
    /// Special cases:
    /// - If $x$ is zero, the real part is $-\infty$
    /// - If a part of $x$ is infinite, the real part is $\infty$, even if the other part is NaN
    /// - Otherwise, if a part of $x$ is NaN, both parts are NaN
    /// - The special cases of the imaginary part are those of
    ///   [`ComplexBigExponentFloat::arg_prec_round`]. In particular, it is $\pi$ if $x$ is real and
    ///   negative
    ///
    /// The result never overflows or underflows.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::ln_prec_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`.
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
    /// let (z, o_re, o_im) = x.ln_prec_round_ref(5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "1.0-1.4487782i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.ln_prec_round_ref(20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "1.0074635-1.44i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn ln_prec_round_ref(
        &self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        ln_helper(self, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Replaces a [`ComplexBigExponentFloat`] $x$ with $\ln x$, rounding each part of the result:
    /// the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with
    /// `rm_im`. Two [`Ordering`]s are returned, indicating whether the real and imaginary parts of
    /// the rounded value are less than, equal to, or greater than those of the exact value.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \ln x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\ln x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(\ln x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(\ln x)|\rfloor-p_r+1}$.
    /// - If $\Re(\ln x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\ln x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\ln x)$, $p_i$, and $m_i$ in place of
    ///   $\Re(\ln x)$, $p_r$, and $m_r$.
    ///
    /// See [`ComplexBigExponentFloat::ln_prec_round`] for the special cases.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::ln_prec_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`.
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
    /// let (o_re, o_im) = x.ln_prec_round_assign(5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "1.0-1.4487782i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.ln_prec_round_assign(20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "1.0074635-1.44i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    pub fn ln_prec_round_assign(
        &mut self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) = ln_helper(self, (prec_re, prec_im), (rm_re, rm_im));
        (o_re, o_im)
    }

    /// Computes $\ln x$, where $x$ is a [`ComplexBigExponentFloat`], rounding the real part of the
    /// result to the nearest value with `prec_re` bits, and the imaginary part to the nearest value
    /// with `prec_im` bits. The [`ComplexBigExponentFloat`] is taken by value. Two [`Ordering`]s
    /// are also returned, indicating whether the real and imaginary parts of the rounded value are
    /// less than, equal to, or greater than those of the exact value. Whenever a part of the result
    /// is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,p_r,p_i) = \ln x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\ln x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(\ln x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\ln x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\ln x)$ and $p_i$ in place of $\Re(\ln x)$
    ///   and $p_r$.
    ///
    /// See [`ComplexBigExponentFloat::ln_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::ln_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`.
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
    /// let (z, o_re, o_im) = x.clone().ln_prec(5, 20);
    /// assert_eq!(z.to_string(), "1.0-1.4487782i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.ln_prec(20, 5);
    /// assert_eq!(z.to_string(), "1.0074635-1.44i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn ln_prec(self, prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        ln_helper(&self, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes $\ln x$, where $x$ is a [`ComplexBigExponentFloat`], rounding the real part of the
    /// result to the nearest value with `prec_re` bits, and the imaginary part to the nearest value
    /// with `prec_im` bits. The [`ComplexBigExponentFloat`] is taken by reference. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded value are less than, equal to, or greater than those of the exact value. Whenever a
    /// part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,p_r,p_i) = \ln x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\ln x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(\ln x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\ln x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\ln x)$ and $p_i$ in place of $\Re(\ln x)$
    ///   and $p_r$.
    ///
    /// See [`ComplexBigExponentFloat::ln_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::ln_prec_round_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`.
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
    /// let (z, o_re, o_im) = x.ln_prec_ref(5, 20);
    /// assert_eq!(z.to_string(), "1.0-1.4487782i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.ln_prec_ref(20, 5);
    /// assert_eq!(z.to_string(), "1.0074635-1.44i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn ln_prec_ref(&self, prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        ln_helper(self, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Replaces a [`ComplexBigExponentFloat`] $x$ with $\ln x$, rounding the real part of the
    /// result to the nearest value with `prec_re` bits, and the imaginary part to the nearest value
    /// with `prec_im` bits. Two [`Ordering`]s are returned, indicating whether the real and
    /// imaginary parts of the rounded value are less than, equal to, or greater than those of the
    /// exact value. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// x \gets \ln x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\ln x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(\ln x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\ln x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\ln x)$ and $p_i$ in place of $\Re(\ln x)$
    ///   and $p_r$.
    ///
    /// See [`ComplexBigExponentFloat::ln_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::ln_prec_round_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`.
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
    /// let (o_re, o_im) = x.ln_prec_assign(5, 20);
    /// assert_eq!(x.to_string(), "1.0-1.4487782i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.ln_prec_assign(20, 5);
    /// assert_eq!(x.to_string(), "1.0074635-1.44i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    pub fn ln_prec_assign(&mut self, prec_re: u64, prec_im: u64) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) = ln_helper(self, (prec_re, prec_im), (Nearest, Nearest));
        (o_re, o_im)
    }
}
