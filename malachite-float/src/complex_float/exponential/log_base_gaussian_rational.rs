// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::big_exponent_float::conversion::float_from_big_exponent_float::*;
use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::exponential::log_base::{ComplexLogBase, special_base_log};
use crate::complex_big_exponent_float::exponential::log_base_gaussian_rational as big_exponent;
use crate::{ComplexFloat, Float};
use core::cmp::Ordering::{self, *};
use malachite_base::num::basic::traits::Zero;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_q::gaussian_rational::GaussianRational;

pub(crate) fn log_gaussian_rational_helper(
    x: &GaussianRational,
    base: ComplexLogBase<'_>,
    (prec_re, prec_im): (u64, u64),
    (rm_re, rm_im): (RoundingMode, RoundingMode),
) -> (ComplexFloat, Ordering, Ordering) {
    let (ComplexBigExponentFloat { real, imaginary }, o_re, o_im) =
        big_exponent::log_gaussian_rational_helper(x, base, (prec_re, prec_im), (rm_re, rm_im));
    let (real, o_re) = float_from_rounded_big_exponent_float(real, o_re, prec_re, rm_re);
    let (imaginary, o_im) = float_from_rounded_big_exponent_float(imaginary, o_im, prec_im, rm_im);
    (ComplexFloat { real, imaginary }, o_re, o_im)
}

pub(crate) fn log_gaussian_rational_float_base_helper(
    x: &GaussianRational,
    base: &Float,
    precs: (u64, u64),
    rms: (RoundingMode, RoundingMode),
) -> (ComplexFloat, Ordering, Ordering) {
    let big_base = BigExponentFloat::from(base);
    match ComplexLogBase::from_big_exponent_float(&big_base) {
        Ok(base) => log_gaussian_rational_helper(x, base, precs, rms),
        Err(special) => {
            assert_ne!(precs.0, 0);
            assert_ne!(precs.1, 0);
            const ZERO: BigExponentFloat = BigExponentFloat::ZERO;
            let z = special_base_log((&ZERO, &ZERO), *x == 0u32, special);
            (
                ComplexFloat::from_complex_big_exponent_float_prec(z, 1, 1).0,
                Equal,
                Equal,
            )
        }
    }
}

impl ComplexFloat {
    /// Computes $\log_b x$, where $x$ is a [`GaussianRational`] and $b$ is a [`u64`] greater than
    /// 1, rounding each part of the result: the real part to `prec_re` bits with `rm_re`, and the
    /// imaginary part to `prec_im` bits with `rm_im`, and returning the result as a
    /// [`ComplexFloat`]. The [`GaussianRational`] is taken by value. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded result are less
    /// than, equal to, or greater than those of the exact result.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,b,p_r,p_i,m_r,m_i) = \log_b x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\log_b x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\log_b x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\log_b x)|\rfloor-p_r+1}$.
    /// - If $\Re(\log_b x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re(\log_b x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\log_b x)$, $p_i$, and $m_i$ in place of
    ///   $\Re(\log_b x)$, $p_r$, and $m_r$.
    ///
    /// The [`GaussianRational`] is not rounded first, so each part of the result is rounded only
    /// once. If $x=c+di$, the result is $\log_b|x|+(\arg(x)/\ln b)i$, where the argument is in
    /// $(-\pi,\pi]$: this is the principal logarithm of $x$ divided by $\ln b$, and its branch cut
    /// is the negative real axis. The real part is accurate even if $|x|$ is close to 1. If $x$ is
    /// zero, the real part is $-\infty$ and the imaginary part is 0. Underflow is handled as in
    /// [`ComplexFloat::log_base_prec_round`].
    ///
    /// The real part is rational if and only if $|x|^2$ is a rational power of $b$: for example,
    /// the real part of $\log_{10}(3+i)$ is 1/2. The imaginary part is irrational unless it is
    /// zero.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::log_base_gaussian_rational_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `x`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, if `base` is less than 2, or if a rounding mode is
    /// `Exact` but the corresponding part of the result cannot be represented exactly with the
    /// given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = GaussianRational::from_str("3/5-4i/7").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexFloat::log_base_gaussian_rational_prec_round(
    ///     x.clone(),
    ///     3,
    ///     5,
    ///     20,
    ///     Floor,
    ///     Ceiling,
    /// );
    /// assert_eq!(z.to_string(), "-0.172-0.69270325i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::log_base_gaussian_rational_prec_round(x, 3, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-0.17117262-0.688i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn log_base_gaussian_rational_prec_round(
        x: GaussianRational,
        base: u64,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        log_gaussian_rational_helper(
            &x,
            ComplexLogBase::from_unsigned(base),
            (prec_re, prec_im),
            (rm_re, rm_im),
        )
    }

    /// Computes $\log_b x$, where $x$ is a [`GaussianRational`] and $b$ is a [`u64`] greater than
    /// 1, rounding each part of the result: the real part to `prec_re` bits with `rm_re`, and the
    /// imaginary part to `prec_im` bits with `rm_im`, and returning the result as a
    /// [`ComplexFloat`]. The [`GaussianRational`] is taken by reference. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded result are less
    /// than, equal to, or greater than those of the exact result.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,b,p_r,p_i,m_r,m_i) = \log_b x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\log_b x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\log_b x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\log_b x)|\rfloor-p_r+1}$.
    /// - If $\Re(\log_b x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re(\log_b x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\log_b x)$, $p_i$, and $m_i$ in place of
    ///   $\Re(\log_b x)$, $p_r$, and $m_r$.
    ///
    /// The [`GaussianRational`] is not rounded first, so each part of the result is rounded only
    /// once. If $x=c+di$, the result is $\log_b|x|+(\arg(x)/\ln b)i$, where the argument is in
    /// $(-\pi,\pi]$: this is the principal logarithm of $x$ divided by $\ln b$, and its branch cut
    /// is the negative real axis. The real part is accurate even if $|x|$ is close to 1. If $x$ is
    /// zero, the real part is $-\infty$ and the imaginary part is 0. Underflow is handled as in
    /// [`ComplexFloat::log_base_prec_round`].
    ///
    /// The real part is rational if and only if $|x|^2$ is a rational power of $b$: for example,
    /// the real part of $\log_{10}(3+i)$ is 1/2. The imaginary part is irrational unless it is
    /// zero.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::log_base_gaussian_rational_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `x`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, if `base` is less than 2, or if a rounding mode is
    /// `Exact` but the corresponding part of the result cannot be represented exactly with the
    /// given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = GaussianRational::from_str("3/5-4i/7").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::log_base_gaussian_rational_prec_round_ref(&x, 3, 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-0.172-0.69270325i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::log_base_gaussian_rational_prec_round_ref(&x, 3, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-0.17117262-0.688i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn log_base_gaussian_rational_prec_round_ref(
        x: &GaussianRational,
        base: u64,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        log_gaussian_rational_helper(
            x,
            ComplexLogBase::from_unsigned(base),
            (prec_re, prec_im),
            (rm_re, rm_im),
        )
    }

    /// Computes $\log_b x$, where $x$ is a [`GaussianRational`] and $b$ is a [`u64`] greater than
    /// 1, rounding the real part of the result to the nearest value with `prec_re` bits, and the
    /// imaginary part to the nearest value with `prec_im` bits, and returning the result as a
    /// [`ComplexFloat`]. The [`GaussianRational`] is taken by value. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded result are less
    /// than, equal to, or greater than those of the exact result.
    ///
    /// $$
    /// f(x,b,p_r,p_i) = \log_b x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\log_b x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\log_b x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\log_b x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\log_b x)$ and $p_i$ in place of $\Re(\log_b
    ///   x)$ and $p_r$.
    ///
    /// The [`GaussianRational`] is not rounded first, so each part of the result is rounded only
    /// once. If $x=c+di$, the result is $\log_b|x|+(\arg(x)/\ln b)i$, where the argument is in
    /// $(-\pi,\pi]$: this is the principal logarithm of $x$ divided by $\ln b$, and its branch cut
    /// is the negative real axis. The real part is accurate even if $|x|$ is close to 1. If $x$ is
    /// zero, the real part is $-\infty$ and the imaginary part is 0. Underflow is handled as in
    /// [`ComplexFloat::log_base_prec_round`].
    ///
    /// The real part is rational if and only if $|x|^2$ is a rational power of $b$: for example,
    /// the real part of $\log_{10}(3+i)$ is 1/2. The imaginary part is irrational unless it is
    /// zero.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::log_base_gaussian_rational_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `x`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if `base` is less than 2.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = GaussianRational::from_str("3/5-4i/7").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexFloat::log_base_gaussian_rational_prec(x.clone(), 3, 5, 20);
    /// assert_eq!(z.to_string(), "-0.172-0.69270325i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::log_base_gaussian_rational_prec(x, 3, 20, 5);
    /// assert_eq!(z.to_string(), "-0.17117262-0.688i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn log_base_gaussian_rational_prec(
        x: GaussianRational,
        base: u64,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        log_gaussian_rational_helper(
            &x,
            ComplexLogBase::from_unsigned(base),
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }

    /// Computes $\log_b x$, where $x$ is a [`GaussianRational`] and $b$ is a [`u64`] greater than
    /// 1, rounding the real part of the result to the nearest value with `prec_re` bits, and the
    /// imaginary part to the nearest value with `prec_im` bits, and returning the result as a
    /// [`ComplexFloat`]. The [`GaussianRational`] is taken by reference. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded result are less
    /// than, equal to, or greater than those of the exact result.
    ///
    /// $$
    /// f(x,b,p_r,p_i) = \log_b x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\log_b x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\log_b x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\log_b x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\log_b x)$ and $p_i$ in place of $\Re(\log_b
    ///   x)$ and $p_r$.
    ///
    /// The [`GaussianRational`] is not rounded first, so each part of the result is rounded only
    /// once. If $x=c+di$, the result is $\log_b|x|+(\arg(x)/\ln b)i$, where the argument is in
    /// $(-\pi,\pi]$: this is the principal logarithm of $x$ divided by $\ln b$, and its branch cut
    /// is the negative real axis. The real part is accurate even if $|x|$ is close to 1. If $x$ is
    /// zero, the real part is $-\infty$ and the imaginary part is 0. Underflow is handled as in
    /// [`ComplexFloat::log_base_prec_round`].
    ///
    /// The real part is rational if and only if $|x|^2$ is a rational power of $b$: for example,
    /// the real part of $\log_{10}(3+i)$ is 1/2. The imaginary part is irrational unless it is
    /// zero.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::log_base_gaussian_rational_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `x`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if `base` is less than 2.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = GaussianRational::from_str("3/5-4i/7").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexFloat::log_base_gaussian_rational_prec_ref(&x, 3, 5, 20);
    /// assert_eq!(z.to_string(), "-0.172-0.69270325i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::log_base_gaussian_rational_prec_ref(&x, 3, 20, 5);
    /// assert_eq!(z.to_string(), "-0.17117262-0.688i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn log_base_gaussian_rational_prec_ref(
        x: &GaussianRational,
        base: u64,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        log_gaussian_rational_helper(
            x,
            ComplexLogBase::from_unsigned(base),
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }
}
