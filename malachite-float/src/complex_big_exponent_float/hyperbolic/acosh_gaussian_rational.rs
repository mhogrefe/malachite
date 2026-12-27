// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::trigonometric::inverse_parts::InverseFunction::Acosh;
use crate::complex_big_exponent_float::trigonometric::inverse_parts::inverse_rational_helper;
use core::cmp::Ordering;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_q::gaussian_rational::GaussianRational;

impl ComplexBigExponentFloat {
    /// Computes the inverse hyperbolic cosine of a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), rounding each part
    /// of the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`, and returning the result as a [`ComplexBigExponentFloat`]. The
    /// [`GaussianRational`] is taken by value. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded inverse hyperbolic cosine are less than,
    /// equal to, or greater than those of the exact inverse hyperbolic cosine. Whenever a part of
    /// the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = \operatorname{arcosh} x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\operatorname{arcosh} x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be
    ///   ignored or assumed to be 0.
    /// - If $\Re(\operatorname{arcosh} x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\operatorname{arcosh} x)|\rfloor-p_r+1}$.
    /// - If $\Re(\operatorname{arcosh} x)$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\operatorname{arcosh} x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\operatorname{arcosh} x)$, $p_i$, and $m_i$
    ///   in place of $\Re(\operatorname{arcosh} x)$, $p_r$, and $m_r$.
    ///
    /// The [`GaussianRational`] is not rounded first, so each part of the result is rounded only
    /// once.
    ///
    /// The result is the principal value. The real part of the result is nonnegative, and the
    /// imaginary part is in $[-\pi,\pi]$. The branch cut consists of the real numbers less than 1.
    /// If $x$ is on it, the result is the limit from above: for example,
    /// $f(-2)=\operatorname{arcosh}(2)+\pi i$.
    ///
    /// Special case:
    /// - $f(1)=0$
    ///
    /// The result never overflows or underflows.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::acosh_gaussian_rational_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the numerators and the denominator of `x`.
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
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::acosh_gaussian_rational_prec_round(
    ///     x.clone(),
    ///     5,
    ///     20,
    ///     Floor,
    ///     Ceiling,
    /// );
    /// assert_eq!(z.to_string(), "1.69-1.4559765i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::acosh_gaussian_rational_prec_round(x, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "1.7302036-1.44i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn acosh_gaussian_rational_prec_round(
        x: GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        inverse_rational_helper(Acosh, &x, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes the inverse hyperbolic cosine of a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), rounding each part
    /// of the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`, and returning the result as a [`ComplexBigExponentFloat`]. The
    /// [`GaussianRational`] is taken by reference. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded inverse hyperbolic cosine are less than,
    /// equal to, or greater than those of the exact inverse hyperbolic cosine. Whenever a part of
    /// the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = \operatorname{arcosh} x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\operatorname{arcosh} x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be
    ///   ignored or assumed to be 0.
    /// - If $\Re(\operatorname{arcosh} x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\operatorname{arcosh} x)|\rfloor-p_r+1}$.
    /// - If $\Re(\operatorname{arcosh} x)$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\operatorname{arcosh} x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\operatorname{arcosh} x)$, $p_i$, and $m_i$
    ///   in place of $\Re(\operatorname{arcosh} x)$, $p_r$, and $m_r$.
    ///
    /// The [`GaussianRational`] is not rounded first, so each part of the result is rounded only
    /// once.
    ///
    /// The result is the principal value. The real part of the result is nonnegative, and the
    /// imaginary part is in $[-\pi,\pi]$. The branch cut consists of the real numbers less than 1.
    /// If $x$ is on it, the result is the limit from above: for example,
    /// $f(-2)=\operatorname{arcosh}(2)+\pi i$.
    ///
    /// Special case:
    /// - $f(1)=0$
    ///
    /// The result never overflows or underflows.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::acosh_gaussian_rational_prec_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the numerators and the denominator of `x`.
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
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::acosh_gaussian_rational_prec_round_ref(
    ///     &x, 5, 20, Floor, Ceiling,
    /// );
    /// assert_eq!(z.to_string(), "1.69-1.4559765i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::acosh_gaussian_rational_prec_round_ref(
    ///     &x, 20, 5, Nearest, Nearest,
    /// );
    /// assert_eq!(z.to_string(), "1.7302036-1.44i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn acosh_gaussian_rational_prec_round_ref(
        x: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        inverse_rational_helper(Acosh, x, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes the inverse hyperbolic cosine of a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), rounding the real
    /// part of the result to the nearest value with `prec_re` bits, and the imaginary part to the
    /// nearest value with `prec_im` bits, and returning the result as a
    /// [`ComplexBigExponentFloat`]. The [`GaussianRational`] is taken by value. Two [`Ordering`]s
    /// are also returned, indicating whether the real and imaginary parts of the rounded inverse
    /// hyperbolic cosine are less than, equal to, or greater than those of the exact inverse
    /// hyperbolic cosine. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part of the inverse hyperbolic cosine is equidistant from two values with the specified
    /// precision, the one with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for
    /// a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,p_r,p_i) = \operatorname{arcosh} x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\operatorname{arcosh} x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be
    ///   ignored or assumed to be 0.
    /// - If $\Re(\operatorname{arcosh} x)$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\operatorname{arcosh} x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\operatorname{arcosh} x)$ and $p_i$ in place
    ///   of $\Re(\operatorname{arcosh} x)$ and $p_r$.
    ///
    /// See [`ComplexBigExponentFloat::acosh_gaussian_rational_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::acosh_gaussian_rational_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the numerators and the denominator of `x`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::acosh_gaussian_rational_prec(x.clone(), 5, 20);
    /// assert_eq!(z.to_string(), "1.8-1.455978i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::acosh_gaussian_rational_prec(x, 20, 5);
    /// assert_eq!(z.to_string(), "1.7302036-1.44i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn acosh_gaussian_rational_prec(
        x: GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        inverse_rational_helper(Acosh, &x, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes the inverse hyperbolic cosine of a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), rounding the real
    /// part of the result to the nearest value with `prec_re` bits, and the imaginary part to the
    /// nearest value with `prec_im` bits, and returning the result as a
    /// [`ComplexBigExponentFloat`]. The [`GaussianRational`] is taken by reference. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded inverse hyperbolic cosine are less than, equal to, or greater than those of the
    /// exact inverse hyperbolic cosine. Whenever a part of the result is NaN, its [`Ordering`] is
    /// `Equal`.
    ///
    /// If a part of the inverse hyperbolic cosine is equidistant from two values with the specified
    /// precision, the one with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for
    /// a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,p_r,p_i) = \operatorname{arcosh} x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\operatorname{arcosh} x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be
    ///   ignored or assumed to be 0.
    /// - If $\Re(\operatorname{arcosh} x)$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\operatorname{arcosh} x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\operatorname{arcosh} x)$ and $p_i$ in place
    ///   of $\Re(\operatorname{arcosh} x)$ and $p_r$.
    ///
    /// See [`ComplexBigExponentFloat::acosh_gaussian_rational_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::acosh_gaussian_rational_prec_round_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the numerators and the denominator of `x`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::acosh_gaussian_rational_prec_ref(&x, 5, 20);
    /// assert_eq!(z.to_string(), "1.8-1.455978i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::acosh_gaussian_rational_prec_ref(&x, 20, 5);
    /// assert_eq!(z.to_string(), "1.7302036-1.44i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn acosh_gaussian_rational_prec_ref(
        x: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        inverse_rational_helper(Acosh, x, (prec_re, prec_im), (Nearest, Nearest))
    }
}
