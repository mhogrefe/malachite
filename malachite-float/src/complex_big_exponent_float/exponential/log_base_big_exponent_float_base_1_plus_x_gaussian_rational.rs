// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::exponential::log_base_gaussian_rational::*;
use core::cmp::Ordering;
use malachite_base::num::basic::traits::One;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_q::gaussian_rational::GaussianRational;

impl ComplexBigExponentFloat {
    /// Computes $\log_b(1+x)$, where $x$ is a [`GaussianRational`] and $b$ is a
    /// [`BigExponentFloat`], rounding each part of the result: the real part to `prec_re` bits with
    /// `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`, and returning the result as
    /// a [`ComplexBigExponentFloat`]. The [`GaussianRational`] is taken by value. Two [`Ordering`]s
    /// are also returned, indicating whether the real and imaginary parts of the rounded result are
    /// less than, equal to, or greater than those of the exact result.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,b,p_r,p_i,m_r,m_i) = \log_b(1+x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\log_b(1+x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed
    ///   to be 0.
    /// - If $\Re(\log_b(1+x))$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\log_b(1+x))|\rfloor-p_r+1}$.
    /// - If $\Re(\log_b(1+x))$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re(\log_b(1+x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\log_b(1+x))$, $p_i$, and $m_i$ in place of
    ///   $\Re(\log_b(1+x))$, $p_r$, and $m_r$.
    ///
    /// The [`GaussianRational`] is not rounded first, so each part of the result is rounded only
    /// once. If $x=c+di$, the result is $\log_b|1+x|+(\arg(1+x)/\ln b)i$, where the argument is in
    /// $(-\pi,\pi]$: this is the principal logarithm of $1+x$ divided by $\ln b$, and its branch
    /// cut is the part of the real axis to the left of -1. The result is accurate even if $x$ is
    /// close to 0 or $|1+x|$ is close to 1. If $x$ is -1, the real part is $-\infty$ if $b>1$, and
    /// $\infty$ if $b<1$, and the imaginary part is 0.
    ///
    /// The real part is rational if and only if $|1+x|^2$ is a rational power of $b$: for example,
    /// the real part of $\log_{10}(3+i)$ is 1/2. The imaginary part is irrational unless it is
    /// zero.
    ///
    /// If $b$ is 1, negative, or NaN, both parts of the result are NaN. If $b$ is 0 or $\infty$,
    /// both parts are zero, except that the real part is NaN if $1+x$ is zero.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec`]
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of `base` and of the parts of `x`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the result cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::{BigExponentFloat, ComplexBigExponentFloat as Complex};
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let base = BigExponentFloat::from_str("2.500").unwrap();
    /// let x = GaussianRational::from_str("3/5-4i/7").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     Complex::log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_round(
    ///         x.clone(),
    ///         &base,
    ///         5,
    ///         20,
    ///         Floor,
    ///         Ceiling,
    ///     );
    /// assert_eq!(z.to_string(), "0.562-0.3743610i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) =
    ///     Complex::log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_round(
    ///         x, &base, 20, 5, Nearest, Nearest,
    ///     );
    /// assert_eq!(z.to_string(), "0.5784492-0.38i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_round(
        x: GaussianRational,
        base: &BigExponentFloat,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        log_gaussian_rational_float_base_helper(
            &(&x + GaussianRational::ONE),
            base,
            (prec_re, prec_im),
            (rm_re, rm_im),
        )
    }

    /// Computes $\log_b(1+x)$, where $x$ is a [`GaussianRational`] and $b$ is a
    /// [`BigExponentFloat`], rounding each part of the result: the real part to `prec_re` bits with
    /// `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`, and returning the result as
    /// a [`ComplexBigExponentFloat`]. The [`GaussianRational`] is taken by reference. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded result are less than, equal to, or greater than those of the exact result.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,b,p_r,p_i,m_r,m_i) = \log_b(1+x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\log_b(1+x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed
    ///   to be 0.
    /// - If $\Re(\log_b(1+x))$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\log_b(1+x))|\rfloor-p_r+1}$.
    /// - If $\Re(\log_b(1+x))$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re(\log_b(1+x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\log_b(1+x))$, $p_i$, and $m_i$ in place of
    ///   $\Re(\log_b(1+x))$, $p_r$, and $m_r$.
    ///
    /// The [`GaussianRational`] is not rounded first, so each part of the result is rounded only
    /// once. If $x=c+di$, the result is $\log_b|1+x|+(\arg(1+x)/\ln b)i$, where the argument is in
    /// $(-\pi,\pi]$: this is the principal logarithm of $1+x$ divided by $\ln b$, and its branch
    /// cut is the part of the real axis to the left of -1. The result is accurate even if $x$ is
    /// close to 0 or $|1+x|$ is close to 1. If $x$ is -1, the real part is $-\infty$ if $b>1$, and
    /// $\infty$ if $b<1$, and the imaginary part is 0.
    ///
    /// The real part is rational if and only if $|1+x|^2$ is a rational power of $b$: for example,
    /// the real part of $\log_{10}(3+i)$ is 1/2. The imaginary part is irrational unless it is
    /// zero.
    ///
    /// If $b$ is 1, negative, or NaN, both parts of the result are NaN. If $b$ is 0 or $\infty$,
    /// both parts are zero, except that the real part is NaN if $1+x$ is zero.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec`]
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of `base` and of the parts of `x`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the result cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::{BigExponentFloat, ComplexBigExponentFloat as Complex};
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let base = BigExponentFloat::from_str("2.500").unwrap();
    /// let x = GaussianRational::from_str("3/5-4i/7").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     Complex::log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_round_ref(
    ///         &x, &base, 5, 20, Floor, Ceiling,
    ///     );
    /// assert_eq!(z.to_string(), "0.562-0.3743610i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) =
    ///     Complex::log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_round_ref(
    ///         &x, &base, 20, 5, Nearest, Nearest,
    ///     );
    /// assert_eq!(z.to_string(), "0.5784492-0.38i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_round_ref(
        x: &GaussianRational,
        base: &BigExponentFloat,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        log_gaussian_rational_float_base_helper(
            &(x + GaussianRational::ONE),
            base,
            (prec_re, prec_im),
            (rm_re, rm_im),
        )
    }

    /// Computes $\log_b(1+x)$, where $x$ is a [`GaussianRational`] and $b$ is a
    /// [`BigExponentFloat`], rounding the real part of the result to the nearest value with
    /// `prec_re` bits, and the imaginary part to the nearest value with `prec_im` bits, and
    /// returning the result as a [`ComplexBigExponentFloat`]. The [`GaussianRational`] is taken by
    /// value. Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts
    /// of the rounded result are less than, equal to, or greater than those of the exact result.
    ///
    /// $$
    /// f(x,b,p_r,p_i) = \log_b(1+x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\log_b(1+x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed
    ///   to be 0.
    /// - If $\Re(\log_b(1+x))$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\log_b(1+x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\log_b(1+x))$ and $p_i$ in place of
    ///   $\Re(\log_b(1+x))$ and $p_r$.
    ///
    /// The [`GaussianRational`] is not rounded first, so each part of the result is rounded only
    /// once. If $x=c+di$, the result is $\log_b|1+x|+(\arg(1+x)/\ln b)i$, where the argument is in
    /// $(-\pi,\pi]$: this is the principal logarithm of $1+x$ divided by $\ln b$, and its branch
    /// cut is the part of the real axis to the left of -1. The result is accurate even if $x$ is
    /// close to 0 or $|1+x|$ is close to 1. If $x$ is -1, the real part is $-\infty$ if $b>1$, and
    /// $\infty$ if $b<1$, and the imaginary part is 0.
    ///
    /// The real part is rational if and only if $|1+x|^2$ is a rational power of $b$: for example,
    /// the real part of $\log_{10}(3+i)$ is 1/2. The imaginary part is irrational unless it is
    /// zero.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_round`]
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of `base` and of the parts of `x`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::{BigExponentFloat, ComplexBigExponentFloat as Complex};
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let base = BigExponentFloat::from_str("2.500").unwrap();
    /// let x = GaussianRational::from_str("3/5-4i/7").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     Complex::log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec(
    ///         x.clone(),
    ///         &base,
    ///         5,
    ///         20,
    ///     );
    /// assert_eq!(z.to_string(), "0.594-0.37436152i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) =
    ///     Complex::log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec(
    ///         x, &base, 20, 5,
    ///     );
    /// assert_eq!(z.to_string(), "0.5784492-0.38i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec(
        x: GaussianRational,
        base: &BigExponentFloat,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        log_gaussian_rational_float_base_helper(
            &(&x + GaussianRational::ONE),
            base,
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }

    /// Computes $\log_b(1+x)$, where $x$ is a [`GaussianRational`] and $b$ is a
    /// [`BigExponentFloat`], rounding the real part of the result to the nearest value with
    /// `prec_re` bits, and the imaginary part to the nearest value with `prec_im` bits, and
    /// returning the result as a [`ComplexBigExponentFloat`]. The [`GaussianRational`] is taken by
    /// reference. Two [`Ordering`]s are also returned, indicating whether the real and imaginary
    /// parts of the rounded result are less than, equal to, or greater than those of the exact
    /// result.
    ///
    /// $$
    /// f(x,b,p_r,p_i) = \log_b(1+x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\log_b(1+x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed
    ///   to be 0.
    /// - If $\Re(\log_b(1+x))$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\log_b(1+x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\log_b(1+x))$ and $p_i$ in place of
    ///   $\Re(\log_b(1+x))$ and $p_r$.
    ///
    /// The [`GaussianRational`] is not rounded first, so each part of the result is rounded only
    /// once. If $x=c+di$, the result is $\log_b|1+x|+(\arg(1+x)/\ln b)i$, where the argument is in
    /// $(-\pi,\pi]$: this is the principal logarithm of $1+x$ divided by $\ln b$, and its branch
    /// cut is the part of the real axis to the left of -1. The result is accurate even if $x$ is
    /// close to 0 or $|1+x|$ is close to 1. If $x$ is -1, the real part is $-\infty$ if $b>1$, and
    /// $\infty$ if $b<1$, and the imaginary part is 0.
    ///
    /// The real part is rational if and only if $|1+x|^2$ is a rational power of $b$: for example,
    /// the real part of $\log_{10}(3+i)$ is 1/2. The imaginary part is irrational unless it is
    /// zero.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_round`]
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of `base` and of the parts of `x`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::{BigExponentFloat, ComplexBigExponentFloat as Complex};
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let base = BigExponentFloat::from_str("2.500").unwrap();
    /// let x = GaussianRational::from_str("3/5-4i/7").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     Complex::log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_ref(
    ///         &x, &base, 5, 20,
    ///     );
    /// assert_eq!(z.to_string(), "0.594-0.37436152i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) =
    ///     Complex::log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_ref(
    ///         &x, &base, 20, 5,
    ///     );
    /// assert_eq!(z.to_string(), "0.5784492-0.38i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_ref(
        x: &GaussianRational,
        base: &BigExponentFloat,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        log_gaussian_rational_float_base_helper(
            &(x + GaussianRational::ONE),
            base,
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }
}
