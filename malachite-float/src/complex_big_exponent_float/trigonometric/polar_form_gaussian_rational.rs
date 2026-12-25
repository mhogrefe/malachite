// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use core::cmp::Ordering;
use malachite_base::rounding_modes::RoundingMode;
use malachite_q::gaussian_rational::GaussianRational;

impl ComplexBigExponentFloat {
    /// Computes the polar form of a [`GaussianRational`], its absolute value and its argument, with
    /// the argument in radians, rounding each result to its own specified precision and with its
    /// own specified rounding mode, and returning the results as [`BigExponentFloat`]s. The
    /// [`GaussianRational`] is taken by value. Two [`Ordering`]s are also returned, indicating
    /// whether the rounded absolute value and argument are less than, equal to, or greater than the
    /// exact values.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_\theta,m_r,m_\theta) =
    /// \left(|x|+\varepsilon_r, \arg(x)+\varepsilon_\theta\right).
    /// $$
    /// The errors $\varepsilon_r$ and $\varepsilon_\theta$ are bounded as for
    /// [`ComplexBigExponentFloat::polar_form_prec_round`].
    ///
    /// The [`GaussianRational`] is not rounded first, so each result is rounded only once. The
    /// results are the same as those of
    /// [`ComplexBigExponentFloat::abs_gaussian_rational_prec_round`] and
    /// [`ComplexBigExponentFloat::arg_gaussian_rational_prec_round`].
    ///
    /// If you know you'll be using `Nearest` for both results, consider using
    /// [`ComplexBigExponentFloat::polar_form_gaussian_rational_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_abs, prec_arg)`, and $m$ is
    /// the maximum of the numbers of significant bits of the numerators and the denominator of `x`.
    ///
    /// # Panics
    /// Panics if `prec_abs` or `prec_arg` is zero, or if a rounding mode is `Exact` but the
    /// corresponding result cannot be represented exactly with the corresponding precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// // the absolute value is exactly 1
    /// let x = GaussianRational::from_str("3/5+4i/5").unwrap();
    /// let (abs, arg, o_abs, o_arg) =
    ///     ComplexBigExponentFloat::polar_form_gaussian_rational_prec_round(
    ///         x, 1, 20, Exact, Nearest,
    ///     );
    /// assert_eq!(abs.to_string(), "1.0");
    /// assert_eq!(arg.to_string(), "0.9272957");
    /// assert_eq!(o_abs, Equal);
    /// assert_eq!(o_arg, Greater);
    ///
    /// let x = GaussianRational::from_str("3/5-4i/7").unwrap();
    ///
    /// let (abs, arg, o_abs, o_arg) =
    ///     ComplexBigExponentFloat::polar_form_gaussian_rational_prec_round(
    ///         x.clone(),
    ///         5,
    ///         20,
    ///         Floor,
    ///         Ceiling,
    ///     );
    /// assert_eq!(abs.to_string(), "0.812");
    /// assert_eq!(arg.to_string(), "-0.76101208");
    /// assert_eq!(o_abs, Less);
    /// assert_eq!(o_arg, Greater);
    ///
    /// let (abs, arg, o_abs, o_arg) =
    ///     ComplexBigExponentFloat::polar_form_gaussian_rational_prec_round(
    ///         x, 20, 5, Nearest, Nearest,
    ///     );
    /// assert_eq!(abs.to_string(), "0.8285713");
    /// assert_eq!(arg.to_string(), "-0.75");
    /// assert_eq!(o_abs, Less);
    /// assert_eq!(o_arg, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn polar_form_gaussian_rational_prec_round(
        x: GaussianRational,
        prec_abs: u64,
        prec_arg: u64,
        rm_abs: RoundingMode,
        rm_arg: RoundingMode,
    ) -> (BigExponentFloat, BigExponentFloat, Ordering, Ordering) {
        let (abs, o_abs) = Self::abs_gaussian_rational_prec_round_ref(&x, prec_abs, rm_abs);
        let (arg, o_arg) = Self::arg_gaussian_rational_prec_round_ref(&x, prec_arg, rm_arg);
        (abs, arg, o_abs, o_arg)
    }

    /// Computes the polar form of a [`GaussianRational`], its absolute value and its argument, with
    /// the argument in radians, rounding each result to its own specified precision and with its
    /// own specified rounding mode, and returning the results as [`BigExponentFloat`]s. The
    /// [`GaussianRational`] is taken by reference. Two [`Ordering`]s are also returned, indicating
    /// whether the rounded absolute value and argument are less than, equal to, or greater than the
    /// exact values.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_\theta,m_r,m_\theta) =
    /// \left(|x|+\varepsilon_r, \arg(x)+\varepsilon_\theta\right).
    /// $$
    /// The errors $\varepsilon_r$ and $\varepsilon_\theta$ are bounded as for
    /// [`ComplexBigExponentFloat::polar_form_prec_round`].
    ///
    /// The [`GaussianRational`] is not rounded first, so each result is rounded only once. The
    /// results are the same as those of
    /// [`ComplexBigExponentFloat::abs_gaussian_rational_prec_round`] and
    /// [`ComplexBigExponentFloat::arg_gaussian_rational_prec_round`].
    ///
    /// If you know you'll be using `Nearest` for both results, consider using
    /// [`ComplexBigExponentFloat::polar_form_gaussian_rational_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_abs, prec_arg)`, and $m$ is
    /// the maximum of the numbers of significant bits of the numerators and the denominator of `x`.
    ///
    /// # Panics
    /// Panics if `prec_abs` or `prec_arg` is zero, or if a rounding mode is `Exact` but the
    /// corresponding result cannot be represented exactly with the corresponding precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// // the absolute value is exactly 1
    /// let x = GaussianRational::from_str("3/5+4i/5").unwrap();
    /// let (abs, arg, o_abs, o_arg) =
    ///     ComplexBigExponentFloat::polar_form_gaussian_rational_prec_round_ref(
    ///         &x, 1, 20, Exact, Nearest,
    ///     );
    /// assert_eq!(abs.to_string(), "1.0");
    /// assert_eq!(arg.to_string(), "0.9272957");
    /// assert_eq!(o_abs, Equal);
    /// assert_eq!(o_arg, Greater);
    ///
    /// let x = GaussianRational::from_str("3/5-4i/7").unwrap();
    ///
    /// let (abs, arg, o_abs, o_arg) =
    ///     ComplexBigExponentFloat::polar_form_gaussian_rational_prec_round_ref(
    ///         &x, 5, 20, Floor, Ceiling,
    ///     );
    /// assert_eq!(abs.to_string(), "0.812");
    /// assert_eq!(arg.to_string(), "-0.76101208");
    /// assert_eq!(o_abs, Less);
    /// assert_eq!(o_arg, Greater);
    ///
    /// let (abs, arg, o_abs, o_arg) =
    ///     ComplexBigExponentFloat::polar_form_gaussian_rational_prec_round_ref(
    ///         &x, 20, 5, Nearest, Nearest,
    ///     );
    /// assert_eq!(abs.to_string(), "0.8285713");
    /// assert_eq!(arg.to_string(), "-0.75");
    /// assert_eq!(o_abs, Less);
    /// assert_eq!(o_arg, Greater);
    /// ```
    #[inline]
    pub fn polar_form_gaussian_rational_prec_round_ref(
        x: &GaussianRational,
        prec_abs: u64,
        prec_arg: u64,
        rm_abs: RoundingMode,
        rm_arg: RoundingMode,
    ) -> (BigExponentFloat, BigExponentFloat, Ordering, Ordering) {
        let (abs, o_abs) = Self::abs_gaussian_rational_prec_round_ref(x, prec_abs, rm_abs);
        let (arg, o_arg) = Self::arg_gaussian_rational_prec_round_ref(x, prec_arg, rm_arg);
        (abs, arg, o_abs, o_arg)
    }

    /// Computes the polar form of a [`GaussianRational`], its absolute value and its argument, with
    /// the argument in radians, rounding each result to the nearest value of its own specified
    /// precision, and returning the results as [`BigExponentFloat`]s. The [`GaussianRational`] is
    /// taken by value. Two [`Ordering`]s are also returned, indicating whether the rounded absolute
    /// value and argument are less than, equal to, or greater than the exact values.
    ///
    /// $$
    /// f(x,p_r,p_\theta) =
    /// \left(|x|+\varepsilon_r, \arg(x)+\varepsilon_\theta\right).
    /// $$
    /// The errors $\varepsilon_r$ and $\varepsilon_\theta$ are bounded as for
    /// [`ComplexBigExponentFloat::polar_form_prec`].
    ///
    /// The [`GaussianRational`] is not rounded first, so each result is rounded only once. The
    /// results are the same as those of
    /// [`ComplexBigExponentFloat::abs_gaussian_rational_prec_round`] and
    /// [`ComplexBigExponentFloat::arg_gaussian_rational_prec_round`].
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::polar_form_gaussian_rational_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_abs, prec_arg)`, and $m$ is
    /// the maximum of the numbers of significant bits of the numerators and the denominator of `x`.
    ///
    /// # Panics
    /// Panics if `prec_abs` or `prec_arg` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// // the absolute value is exactly 1
    /// let x = GaussianRational::from_str("3/5+4i/5").unwrap();
    /// let (abs, arg, o_abs, o_arg) =
    ///     ComplexBigExponentFloat::polar_form_gaussian_rational_prec(x, 1, 20);
    /// assert_eq!(abs.to_string(), "1.0");
    /// assert_eq!(arg.to_string(), "0.9272957");
    /// assert_eq!(o_abs, Equal);
    /// assert_eq!(o_arg, Greater);
    ///
    /// let x = GaussianRational::from_str("3/5-4i/7").unwrap();
    ///
    /// let (abs, arg, o_abs, o_arg) =
    ///     ComplexBigExponentFloat::polar_form_gaussian_rational_prec(x.clone(), 5, 20);
    /// assert_eq!(abs.to_string(), "0.844");
    /// assert_eq!(arg.to_string(), "-0.7610130");
    /// assert_eq!(o_abs, Greater);
    /// assert_eq!(o_arg, Less);
    ///
    /// let (abs, arg, o_abs, o_arg) =
    ///     ComplexBigExponentFloat::polar_form_gaussian_rational_prec(x, 20, 5);
    /// assert_eq!(abs.to_string(), "0.8285713");
    /// assert_eq!(arg.to_string(), "-0.75");
    /// assert_eq!(o_abs, Less);
    /// assert_eq!(o_arg, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn polar_form_gaussian_rational_prec(
        x: GaussianRational,
        prec_abs: u64,
        prec_arg: u64,
    ) -> (BigExponentFloat, BigExponentFloat, Ordering, Ordering) {
        let (abs, o_abs) = Self::abs_gaussian_rational_prec_ref(&x, prec_abs);
        let (arg, o_arg) = Self::arg_gaussian_rational_prec_ref(&x, prec_arg);
        (abs, arg, o_abs, o_arg)
    }

    /// Computes the polar form of a [`GaussianRational`], its absolute value and its argument, with
    /// the argument in radians, rounding each result to the nearest value of its own specified
    /// precision, and returning the results as [`BigExponentFloat`]s. The [`GaussianRational`] is
    /// taken by reference. Two [`Ordering`]s are also returned, indicating whether the rounded
    /// absolute value and argument are less than, equal to, or greater than the exact values.
    ///
    /// $$
    /// f(x,p_r,p_\theta) =
    /// \left(|x|+\varepsilon_r, \arg(x)+\varepsilon_\theta\right).
    /// $$
    /// The errors $\varepsilon_r$ and $\varepsilon_\theta$ are bounded as for
    /// [`ComplexBigExponentFloat::polar_form_prec`].
    ///
    /// The [`GaussianRational`] is not rounded first, so each result is rounded only once. The
    /// results are the same as those of
    /// [`ComplexBigExponentFloat::abs_gaussian_rational_prec_round`] and
    /// [`ComplexBigExponentFloat::arg_gaussian_rational_prec_round`].
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::polar_form_gaussian_rational_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_abs, prec_arg)`, and $m$ is
    /// the maximum of the numbers of significant bits of the numerators and the denominator of `x`.
    ///
    /// # Panics
    /// Panics if `prec_abs` or `prec_arg` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// // the absolute value is exactly 1
    /// let x = GaussianRational::from_str("3/5+4i/5").unwrap();
    /// let (abs, arg, o_abs, o_arg) =
    ///     ComplexBigExponentFloat::polar_form_gaussian_rational_prec_ref(&x, 1, 20);
    /// assert_eq!(abs.to_string(), "1.0");
    /// assert_eq!(arg.to_string(), "0.9272957");
    /// assert_eq!(o_abs, Equal);
    /// assert_eq!(o_arg, Greater);
    ///
    /// let x = GaussianRational::from_str("3/5-4i/7").unwrap();
    ///
    /// let (abs, arg, o_abs, o_arg) =
    ///     ComplexBigExponentFloat::polar_form_gaussian_rational_prec_ref(&x, 5, 20);
    /// assert_eq!(abs.to_string(), "0.844");
    /// assert_eq!(arg.to_string(), "-0.7610130");
    /// assert_eq!(o_abs, Greater);
    /// assert_eq!(o_arg, Less);
    ///
    /// let (abs, arg, o_abs, o_arg) =
    ///     ComplexBigExponentFloat::polar_form_gaussian_rational_prec_ref(&x, 20, 5);
    /// assert_eq!(abs.to_string(), "0.8285713");
    /// assert_eq!(arg.to_string(), "-0.75");
    /// assert_eq!(o_abs, Less);
    /// assert_eq!(o_arg, Greater);
    /// ```
    #[inline]
    pub fn polar_form_gaussian_rational_prec_ref(
        x: &GaussianRational,
        prec_abs: u64,
        prec_arg: u64,
    ) -> (BigExponentFloat, BigExponentFloat, Ordering, Ordering) {
        let (abs, o_abs) = Self::abs_gaussian_rational_prec_ref(x, prec_abs);
        let (arg, o_arg) = Self::arg_gaussian_rational_prec_ref(x, prec_arg);
        (abs, arg, o_abs, o_arg)
    }

    /// Computes the polar form of a [`GaussianRational`], its absolute value and its argument, with
    /// the argument measured in $u$ths of a turn, rounding each result to its own specified
    /// precision and with its own specified rounding mode, and returning the results as
    /// [`BigExponentFloat`]s. The [`GaussianRational`] is taken by value. Two [`Ordering`]s are
    /// also returned, indicating whether the rounded absolute value and argument are less than,
    /// equal to, or greater than the exact values.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,u,p_r,p_\theta,m_r,m_\theta) =
    /// \left(|x|+\varepsilon_r, \frac{u\arg(x)}{2\pi}+\varepsilon_\theta\right).
    /// $$
    /// The errors $\varepsilon_r$ and $\varepsilon_\theta$ are bounded as for
    /// [`ComplexBigExponentFloat::polar_form_with_period_prec_round`].
    ///
    /// The [`GaussianRational`] is not rounded first, so each result is rounded only once. The
    /// results are the same as those of
    /// [`ComplexBigExponentFloat::abs_gaussian_rational_prec_round`] and
    /// [`ComplexBigExponentFloat::arg_with_period_gaussian_rational_prec_round`].
    ///
    /// If you know you'll be using `Nearest` for both results, consider using
    /// [`ComplexBigExponentFloat::polar_form_with_period_gaussian_rational_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_abs, prec_arg)`, and $m$ is
    /// the maximum of the numbers of significant bits of the numerators and the denominator of `x`.
    ///
    /// # Panics
    /// Panics if `prec_abs` or `prec_arg` is zero, or if a rounding mode is `Exact` but the
    /// corresponding result cannot be represented exactly with the corresponding precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// // three eighths of a turn
    /// let x = GaussianRational::from_str("-1/3+i/3").unwrap();
    /// let (abs, arg, o_abs, o_arg) =
    ///     ComplexBigExponentFloat::polar_form_with_period_gaussian_rational_prec_round(
    ///         x, 360, 20, 8, Nearest, Exact,
    ///     );
    /// assert_eq!(abs.to_string(), "0.47140455");
    /// assert_eq!(arg.to_string(), "135.0");
    /// assert_eq!(o_abs, Greater);
    /// assert_eq!(o_arg, Equal);
    ///
    /// let x = GaussianRational::from_str("3/5-4i/7").unwrap();
    ///
    /// let (abs, arg, o_abs, o_arg) =
    ///     ComplexBigExponentFloat::polar_form_with_period_gaussian_rational_prec_round(
    ///         x.clone(),
    ///         360,
    ///         5,
    ///         20,
    ///         Floor,
    ///         Ceiling,
    ///     );
    /// assert_eq!(abs.to_string(), "0.812");
    /// assert_eq!(arg.to_string(), "-43.60278");
    /// assert_eq!(o_abs, Less);
    /// assert_eq!(o_arg, Greater);
    ///
    /// let (abs, arg, o_abs, o_arg) =
    ///     ComplexBigExponentFloat::polar_form_with_period_gaussian_rational_prec_round(
    ///         x, 360, 20, 5, Nearest, Nearest,
    ///     );
    /// assert_eq!(abs.to_string(), "0.8285713");
    /// assert_eq!(arg.to_string(), "-44.0");
    /// assert_eq!(o_abs, Less);
    /// assert_eq!(o_arg, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn polar_form_with_period_gaussian_rational_prec_round(
        x: GaussianRational,
        u: u64,
        prec_abs: u64,
        prec_arg: u64,
        rm_abs: RoundingMode,
        rm_arg: RoundingMode,
    ) -> (BigExponentFloat, BigExponentFloat, Ordering, Ordering) {
        let (abs, o_abs) = Self::abs_gaussian_rational_prec_round_ref(&x, prec_abs, rm_abs);
        let (arg, o_arg) =
            Self::arg_with_period_gaussian_rational_prec_round_ref(&x, u, prec_arg, rm_arg);
        (abs, arg, o_abs, o_arg)
    }

    /// Computes the polar form of a [`GaussianRational`], its absolute value and its argument, with
    /// the argument measured in $u$ths of a turn, rounding each result to its own specified
    /// precision and with its own specified rounding mode, and returning the results as
    /// [`BigExponentFloat`]s. The [`GaussianRational`] is taken by reference. Two [`Ordering`]s are
    /// also returned, indicating whether the rounded absolute value and argument are less than,
    /// equal to, or greater than the exact values.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,u,p_r,p_\theta,m_r,m_\theta) =
    /// \left(|x|+\varepsilon_r, \frac{u\arg(x)}{2\pi}+\varepsilon_\theta\right).
    /// $$
    /// The errors $\varepsilon_r$ and $\varepsilon_\theta$ are bounded as for
    /// [`ComplexBigExponentFloat::polar_form_with_period_prec_round`].
    ///
    /// The [`GaussianRational`] is not rounded first, so each result is rounded only once. The
    /// results are the same as those of
    /// [`ComplexBigExponentFloat::abs_gaussian_rational_prec_round`] and
    /// [`ComplexBigExponentFloat::arg_with_period_gaussian_rational_prec_round`].
    ///
    /// If you know you'll be using `Nearest` for both results, consider using
    /// [`ComplexBigExponentFloat::polar_form_with_period_gaussian_rational_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_abs, prec_arg)`, and $m$ is
    /// the maximum of the numbers of significant bits of the numerators and the denominator of `x`.
    ///
    /// # Panics
    /// Panics if `prec_abs` or `prec_arg` is zero, or if a rounding mode is `Exact` but the
    /// corresponding result cannot be represented exactly with the corresponding precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// // three eighths of a turn
    /// let x = GaussianRational::from_str("-1/3+i/3").unwrap();
    /// let (abs, arg, o_abs, o_arg) =
    ///     ComplexBigExponentFloat::polar_form_with_period_gaussian_rational_prec_round_ref(
    ///         &x, 360, 20, 8, Nearest, Exact,
    ///     );
    /// assert_eq!(abs.to_string(), "0.47140455");
    /// assert_eq!(arg.to_string(), "135.0");
    /// assert_eq!(o_abs, Greater);
    /// assert_eq!(o_arg, Equal);
    ///
    /// let x = GaussianRational::from_str("3/5-4i/7").unwrap();
    ///
    /// let (abs, arg, o_abs, o_arg) =
    ///     ComplexBigExponentFloat::polar_form_with_period_gaussian_rational_prec_round_ref(
    ///         &x, 360, 5, 20, Floor, Ceiling,
    ///     );
    /// assert_eq!(abs.to_string(), "0.812");
    /// assert_eq!(arg.to_string(), "-43.60278");
    /// assert_eq!(o_abs, Less);
    /// assert_eq!(o_arg, Greater);
    ///
    /// let (abs, arg, o_abs, o_arg) =
    ///     ComplexBigExponentFloat::polar_form_with_period_gaussian_rational_prec_round_ref(
    ///         &x, 360, 20, 5, Nearest, Nearest,
    ///     );
    /// assert_eq!(abs.to_string(), "0.8285713");
    /// assert_eq!(arg.to_string(), "-44.0");
    /// assert_eq!(o_abs, Less);
    /// assert_eq!(o_arg, Less);
    /// ```
    #[inline]
    pub fn polar_form_with_period_gaussian_rational_prec_round_ref(
        x: &GaussianRational,
        u: u64,
        prec_abs: u64,
        prec_arg: u64,
        rm_abs: RoundingMode,
        rm_arg: RoundingMode,
    ) -> (BigExponentFloat, BigExponentFloat, Ordering, Ordering) {
        let (abs, o_abs) = Self::abs_gaussian_rational_prec_round_ref(x, prec_abs, rm_abs);
        let (arg, o_arg) =
            Self::arg_with_period_gaussian_rational_prec_round_ref(x, u, prec_arg, rm_arg);
        (abs, arg, o_abs, o_arg)
    }

    /// Computes the polar form of a [`GaussianRational`], its absolute value and its argument, with
    /// the argument measured in $u$ths of a turn, rounding each result to the nearest value of its
    /// own specified precision, and returning the results as [`BigExponentFloat`]s. The
    /// [`GaussianRational`] is taken by value. Two [`Ordering`]s are also returned, indicating
    /// whether the rounded absolute value and argument are less than, equal to, or greater than the
    /// exact values.
    ///
    /// $$
    /// f(x,u,p_r,p_\theta) =
    /// \left(|x|+\varepsilon_r, \frac{u\arg(x)}{2\pi}+\varepsilon_\theta\right).
    /// $$
    /// The errors $\varepsilon_r$ and $\varepsilon_\theta$ are bounded as for
    /// [`ComplexBigExponentFloat::polar_form_with_period_prec`].
    ///
    /// The [`GaussianRational`] is not rounded first, so each result is rounded only once. The
    /// results are the same as those of
    /// [`ComplexBigExponentFloat::abs_gaussian_rational_prec_round`] and
    /// [`ComplexBigExponentFloat::arg_with_period_gaussian_rational_prec_round`].
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::polar_form_with_period_gaussian_rational_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_abs, prec_arg)`, and $m$ is
    /// the maximum of the numbers of significant bits of the numerators and the denominator of `x`.
    ///
    /// # Panics
    /// Panics if `prec_abs` or `prec_arg` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// // three eighths of a turn
    /// let x = GaussianRational::from_str("-1/3+i/3").unwrap();
    /// let (abs, arg, o_abs, o_arg) =
    ///     ComplexBigExponentFloat::polar_form_with_period_gaussian_rational_prec(x, 360, 20, 8);
    /// assert_eq!(abs.to_string(), "0.47140455");
    /// assert_eq!(arg.to_string(), "135.0");
    /// assert_eq!(o_abs, Greater);
    /// assert_eq!(o_arg, Equal);
    ///
    /// let x = GaussianRational::from_str("3/5-4i/7").unwrap();
    ///
    /// let (abs, arg, o_abs, o_arg) =
    ///     ComplexBigExponentFloat::polar_form_with_period_gaussian_rational_prec(
    ///         x.clone(),
    ///         360,
    ///         5,
    ///         20,
    ///     );
    /// assert_eq!(abs.to_string(), "0.844");
    /// assert_eq!(arg.to_string(), "-43.602844");
    /// assert_eq!(o_abs, Greater);
    /// assert_eq!(o_arg, Less);
    ///
    /// let (abs, arg, o_abs, o_arg) =
    ///     ComplexBigExponentFloat::polar_form_with_period_gaussian_rational_prec(x, 360, 20, 5);
    /// assert_eq!(abs.to_string(), "0.8285713");
    /// assert_eq!(arg.to_string(), "-44.0");
    /// assert_eq!(o_abs, Less);
    /// assert_eq!(o_arg, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn polar_form_with_period_gaussian_rational_prec(
        x: GaussianRational,
        u: u64,
        prec_abs: u64,
        prec_arg: u64,
    ) -> (BigExponentFloat, BigExponentFloat, Ordering, Ordering) {
        let (abs, o_abs) = Self::abs_gaussian_rational_prec_ref(&x, prec_abs);
        let (arg, o_arg) = Self::arg_with_period_gaussian_rational_prec_ref(&x, u, prec_arg);
        (abs, arg, o_abs, o_arg)
    }

    /// Computes the polar form of a [`GaussianRational`], its absolute value and its argument, with
    /// the argument measured in $u$ths of a turn, rounding each result to the nearest value of its
    /// own specified precision, and returning the results as [`BigExponentFloat`]s. The
    /// [`GaussianRational`] is taken by reference. Two [`Ordering`]s are also returned, indicating
    /// whether the rounded absolute value and argument are less than, equal to, or greater than the
    /// exact values.
    ///
    /// $$
    /// f(x,u,p_r,p_\theta) =
    /// \left(|x|+\varepsilon_r, \frac{u\arg(x)}{2\pi}+\varepsilon_\theta\right).
    /// $$
    /// The errors $\varepsilon_r$ and $\varepsilon_\theta$ are bounded as for
    /// [`ComplexBigExponentFloat::polar_form_with_period_prec`].
    ///
    /// The [`GaussianRational`] is not rounded first, so each result is rounded only once. The
    /// results are the same as those of
    /// [`ComplexBigExponentFloat::abs_gaussian_rational_prec_round`] and
    /// [`ComplexBigExponentFloat::arg_with_period_gaussian_rational_prec_round`].
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::polar_form_with_period_gaussian_rational_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_abs, prec_arg)`, and $m$ is
    /// the maximum of the numbers of significant bits of the numerators and the denominator of `x`.
    ///
    /// # Panics
    /// Panics if `prec_abs` or `prec_arg` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// // three eighths of a turn
    /// let x = GaussianRational::from_str("-1/3+i/3").unwrap();
    /// let (abs, arg, o_abs, o_arg) =
    ///     ComplexBigExponentFloat::polar_form_with_period_gaussian_rational_prec_ref(
    ///         &x, 360, 20, 8,
    ///     );
    /// assert_eq!(abs.to_string(), "0.47140455");
    /// assert_eq!(arg.to_string(), "135.0");
    /// assert_eq!(o_abs, Greater);
    /// assert_eq!(o_arg, Equal);
    ///
    /// let x = GaussianRational::from_str("3/5-4i/7").unwrap();
    ///
    /// let (abs, arg, o_abs, o_arg) =
    ///     ComplexBigExponentFloat::polar_form_with_period_gaussian_rational_prec_ref(
    ///         &x, 360, 5, 20,
    ///     );
    /// assert_eq!(abs.to_string(), "0.844");
    /// assert_eq!(arg.to_string(), "-43.602844");
    /// assert_eq!(o_abs, Greater);
    /// assert_eq!(o_arg, Less);
    ///
    /// let (abs, arg, o_abs, o_arg) =
    ///     ComplexBigExponentFloat::polar_form_with_period_gaussian_rational_prec_ref(
    ///         &x, 360, 20, 5,
    ///     );
    /// assert_eq!(abs.to_string(), "0.8285713");
    /// assert_eq!(arg.to_string(), "-44.0");
    /// assert_eq!(o_abs, Less);
    /// assert_eq!(o_arg, Less);
    /// ```
    #[inline]
    pub fn polar_form_with_period_gaussian_rational_prec_ref(
        x: &GaussianRational,
        u: u64,
        prec_abs: u64,
        prec_arg: u64,
    ) -> (BigExponentFloat, BigExponentFloat, Ordering, Ordering) {
        let (abs, o_abs) = Self::abs_gaussian_rational_prec_ref(x, prec_abs);
        let (arg, o_arg) = Self::arg_with_period_gaussian_rational_prec_ref(x, u, prec_arg);
        (abs, arg, o_abs, o_arg)
    }

    /// Computes the polar form of a [`GaussianRational`], its absolute value and its argument, with
    /// the argument measured in half-turns (multiples of $\pi$), rounding each result to its own
    /// specified precision and with its own specified rounding mode, and returning the results as
    /// [`BigExponentFloat`]s. The [`GaussianRational`] is taken by value. Two [`Ordering`]s are
    /// also returned, indicating whether the rounded absolute value and argument are less than,
    /// equal to, or greater than the exact values.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_\theta,m_r,m_\theta) =
    /// \left(|x|+\varepsilon_r, \frac{\arg(x)}{\pi}+\varepsilon_\theta\right).
    /// $$
    /// The errors $\varepsilon_r$ and $\varepsilon_\theta$ are bounded as for
    /// [`ComplexBigExponentFloat::polar_form_pi_prec_round`].
    ///
    /// The [`GaussianRational`] is not rounded first, so each result is rounded only once. The
    /// results are the same as those of
    /// [`ComplexBigExponentFloat::abs_gaussian_rational_prec_round`] and
    /// [`ComplexBigExponentFloat::arg_pi_gaussian_rational_prec_round`].
    ///
    /// If you know you'll be using `Nearest` for both results, consider using
    /// [`ComplexBigExponentFloat::polar_form_pi_gaussian_rational_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_abs, prec_arg)`, and $m$ is
    /// the maximum of the numbers of significant bits of the numerators and the denominator of `x`.
    ///
    /// # Panics
    /// Panics if `prec_abs` or `prec_arg` is zero, or if a rounding mode is `Exact` but the
    /// corresponding result cannot be represented exactly with the corresponding precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// // three eighths of a turn
    /// let x = GaussianRational::from_str("-1/3+i/3").unwrap();
    /// let (abs, arg, o_abs, o_arg) =
    ///     ComplexBigExponentFloat::polar_form_pi_gaussian_rational_prec_round(
    ///         x, 20, 2, Nearest, Exact,
    ///     );
    /// assert_eq!(abs.to_string(), "0.47140455");
    /// assert_eq!(arg.to_string(), "0.75");
    /// assert_eq!(o_abs, Greater);
    /// assert_eq!(o_arg, Equal);
    ///
    /// let x = GaussianRational::from_str("3/5-4i/7").unwrap();
    ///
    /// let (abs, arg, o_abs, o_arg) =
    ///     ComplexBigExponentFloat::polar_form_pi_gaussian_rational_prec_round(
    ///         x.clone(),
    ///         5,
    ///         20,
    ///         Floor,
    ///         Ceiling,
    ///     );
    /// assert_eq!(abs.to_string(), "0.812");
    /// assert_eq!(arg.to_string(), "-0.24223781");
    /// assert_eq!(o_abs, Less);
    /// assert_eq!(o_arg, Greater);
    ///
    /// let (abs, arg, o_abs, o_arg) =
    ///     ComplexBigExponentFloat::polar_form_pi_gaussian_rational_prec_round(
    ///         x, 20, 5, Nearest, Nearest,
    ///     );
    /// assert_eq!(abs.to_string(), "0.8285713");
    /// assert_eq!(arg.to_string(), "-0.242");
    /// assert_eq!(o_abs, Less);
    /// assert_eq!(o_arg, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn polar_form_pi_gaussian_rational_prec_round(
        x: GaussianRational,
        prec_abs: u64,
        prec_arg: u64,
        rm_abs: RoundingMode,
        rm_arg: RoundingMode,
    ) -> (BigExponentFloat, BigExponentFloat, Ordering, Ordering) {
        let (abs, o_abs) = Self::abs_gaussian_rational_prec_round_ref(&x, prec_abs, rm_abs);
        let (arg, o_arg) = Self::arg_pi_gaussian_rational_prec_round_ref(&x, prec_arg, rm_arg);
        (abs, arg, o_abs, o_arg)
    }

    /// Computes the polar form of a [`GaussianRational`], its absolute value and its argument, with
    /// the argument measured in half-turns (multiples of $\pi$), rounding each result to its own
    /// specified precision and with its own specified rounding mode, and returning the results as
    /// [`BigExponentFloat`]s. The [`GaussianRational`] is taken by reference. Two [`Ordering`]s are
    /// also returned, indicating whether the rounded absolute value and argument are less than,
    /// equal to, or greater than the exact values.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_\theta,m_r,m_\theta) =
    /// \left(|x|+\varepsilon_r, \frac{\arg(x)}{\pi}+\varepsilon_\theta\right).
    /// $$
    /// The errors $\varepsilon_r$ and $\varepsilon_\theta$ are bounded as for
    /// [`ComplexBigExponentFloat::polar_form_pi_prec_round`].
    ///
    /// The [`GaussianRational`] is not rounded first, so each result is rounded only once. The
    /// results are the same as those of
    /// [`ComplexBigExponentFloat::abs_gaussian_rational_prec_round`] and
    /// [`ComplexBigExponentFloat::arg_pi_gaussian_rational_prec_round`].
    ///
    /// If you know you'll be using `Nearest` for both results, consider using
    /// [`ComplexBigExponentFloat::polar_form_pi_gaussian_rational_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_abs, prec_arg)`, and $m$ is
    /// the maximum of the numbers of significant bits of the numerators and the denominator of `x`.
    ///
    /// # Panics
    /// Panics if `prec_abs` or `prec_arg` is zero, or if a rounding mode is `Exact` but the
    /// corresponding result cannot be represented exactly with the corresponding precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// // three eighths of a turn
    /// let x = GaussianRational::from_str("-1/3+i/3").unwrap();
    /// let (abs, arg, o_abs, o_arg) =
    ///     ComplexBigExponentFloat::polar_form_pi_gaussian_rational_prec_round_ref(
    ///         &x, 20, 2, Nearest, Exact,
    ///     );
    /// assert_eq!(abs.to_string(), "0.47140455");
    /// assert_eq!(arg.to_string(), "0.75");
    /// assert_eq!(o_abs, Greater);
    /// assert_eq!(o_arg, Equal);
    ///
    /// let x = GaussianRational::from_str("3/5-4i/7").unwrap();
    ///
    /// let (abs, arg, o_abs, o_arg) =
    ///     ComplexBigExponentFloat::polar_form_pi_gaussian_rational_prec_round_ref(
    ///         &x, 5, 20, Floor, Ceiling,
    ///     );
    /// assert_eq!(abs.to_string(), "0.812");
    /// assert_eq!(arg.to_string(), "-0.24223781");
    /// assert_eq!(o_abs, Less);
    /// assert_eq!(o_arg, Greater);
    ///
    /// let (abs, arg, o_abs, o_arg) =
    ///     ComplexBigExponentFloat::polar_form_pi_gaussian_rational_prec_round_ref(
    ///         &x, 20, 5, Nearest, Nearest,
    ///     );
    /// assert_eq!(abs.to_string(), "0.8285713");
    /// assert_eq!(arg.to_string(), "-0.242");
    /// assert_eq!(o_abs, Less);
    /// assert_eq!(o_arg, Greater);
    /// ```
    #[inline]
    pub fn polar_form_pi_gaussian_rational_prec_round_ref(
        x: &GaussianRational,
        prec_abs: u64,
        prec_arg: u64,
        rm_abs: RoundingMode,
        rm_arg: RoundingMode,
    ) -> (BigExponentFloat, BigExponentFloat, Ordering, Ordering) {
        let (abs, o_abs) = Self::abs_gaussian_rational_prec_round_ref(x, prec_abs, rm_abs);
        let (arg, o_arg) = Self::arg_pi_gaussian_rational_prec_round_ref(x, prec_arg, rm_arg);
        (abs, arg, o_abs, o_arg)
    }

    /// Computes the polar form of a [`GaussianRational`], its absolute value and its argument, with
    /// the argument measured in half-turns (multiples of $\pi$), rounding each result to the
    /// nearest value of its own specified precision, and returning the results as
    /// [`BigExponentFloat`]s. The [`GaussianRational`] is taken by value. Two [`Ordering`]s are
    /// also returned, indicating whether the rounded absolute value and argument are less than,
    /// equal to, or greater than the exact values.
    ///
    /// $$
    /// f(x,p_r,p_\theta) =
    /// \left(|x|+\varepsilon_r, \frac{\arg(x)}{\pi}+\varepsilon_\theta\right).
    /// $$
    /// The errors $\varepsilon_r$ and $\varepsilon_\theta$ are bounded as for
    /// [`ComplexBigExponentFloat::polar_form_pi_prec`].
    ///
    /// The [`GaussianRational`] is not rounded first, so each result is rounded only once. The
    /// results are the same as those of
    /// [`ComplexBigExponentFloat::abs_gaussian_rational_prec_round`] and
    /// [`ComplexBigExponentFloat::arg_pi_gaussian_rational_prec_round`].
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::polar_form_pi_gaussian_rational_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_abs, prec_arg)`, and $m$ is
    /// the maximum of the numbers of significant bits of the numerators and the denominator of `x`.
    ///
    /// # Panics
    /// Panics if `prec_abs` or `prec_arg` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// // three eighths of a turn
    /// let x = GaussianRational::from_str("-1/3+i/3").unwrap();
    /// let (abs, arg, o_abs, o_arg) =
    ///     ComplexBigExponentFloat::polar_form_pi_gaussian_rational_prec(x, 20, 2);
    /// assert_eq!(abs.to_string(), "0.47140455");
    /// assert_eq!(arg.to_string(), "0.75");
    /// assert_eq!(o_abs, Greater);
    /// assert_eq!(o_arg, Equal);
    ///
    /// let x = GaussianRational::from_str("3/5-4i/7").unwrap();
    ///
    /// let (abs, arg, o_abs, o_arg) =
    ///     ComplexBigExponentFloat::polar_form_pi_gaussian_rational_prec(x.clone(), 5, 20);
    /// assert_eq!(abs.to_string(), "0.844");
    /// assert_eq!(arg.to_string(), "-0.24223781");
    /// assert_eq!(o_abs, Greater);
    /// assert_eq!(o_arg, Greater);
    ///
    /// let (abs, arg, o_abs, o_arg) =
    ///     ComplexBigExponentFloat::polar_form_pi_gaussian_rational_prec(x, 20, 5);
    /// assert_eq!(abs.to_string(), "0.8285713");
    /// assert_eq!(arg.to_string(), "-0.242");
    /// assert_eq!(o_abs, Less);
    /// assert_eq!(o_arg, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn polar_form_pi_gaussian_rational_prec(
        x: GaussianRational,
        prec_abs: u64,
        prec_arg: u64,
    ) -> (BigExponentFloat, BigExponentFloat, Ordering, Ordering) {
        let (abs, o_abs) = Self::abs_gaussian_rational_prec_ref(&x, prec_abs);
        let (arg, o_arg) = Self::arg_pi_gaussian_rational_prec_ref(&x, prec_arg);
        (abs, arg, o_abs, o_arg)
    }

    /// Computes the polar form of a [`GaussianRational`], its absolute value and its argument, with
    /// the argument measured in half-turns (multiples of $\pi$), rounding each result to the
    /// nearest value of its own specified precision, and returning the results as
    /// [`BigExponentFloat`]s. The [`GaussianRational`] is taken by reference. Two [`Ordering`]s are
    /// also returned, indicating whether the rounded absolute value and argument are less than,
    /// equal to, or greater than the exact values.
    ///
    /// $$
    /// f(x,p_r,p_\theta) =
    /// \left(|x|+\varepsilon_r, \frac{\arg(x)}{\pi}+\varepsilon_\theta\right).
    /// $$
    /// The errors $\varepsilon_r$ and $\varepsilon_\theta$ are bounded as for
    /// [`ComplexBigExponentFloat::polar_form_pi_prec`].
    ///
    /// The [`GaussianRational`] is not rounded first, so each result is rounded only once. The
    /// results are the same as those of
    /// [`ComplexBigExponentFloat::abs_gaussian_rational_prec_round`] and
    /// [`ComplexBigExponentFloat::arg_pi_gaussian_rational_prec_round`].
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::polar_form_pi_gaussian_rational_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_abs, prec_arg)`, and $m$ is
    /// the maximum of the numbers of significant bits of the numerators and the denominator of `x`.
    ///
    /// # Panics
    /// Panics if `prec_abs` or `prec_arg` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// // three eighths of a turn
    /// let x = GaussianRational::from_str("-1/3+i/3").unwrap();
    /// let (abs, arg, o_abs, o_arg) =
    ///     ComplexBigExponentFloat::polar_form_pi_gaussian_rational_prec_ref(&x, 20, 2);
    /// assert_eq!(abs.to_string(), "0.47140455");
    /// assert_eq!(arg.to_string(), "0.75");
    /// assert_eq!(o_abs, Greater);
    /// assert_eq!(o_arg, Equal);
    ///
    /// let x = GaussianRational::from_str("3/5-4i/7").unwrap();
    ///
    /// let (abs, arg, o_abs, o_arg) =
    ///     ComplexBigExponentFloat::polar_form_pi_gaussian_rational_prec_ref(&x, 5, 20);
    /// assert_eq!(abs.to_string(), "0.844");
    /// assert_eq!(arg.to_string(), "-0.24223781");
    /// assert_eq!(o_abs, Greater);
    /// assert_eq!(o_arg, Greater);
    ///
    /// let (abs, arg, o_abs, o_arg) =
    ///     ComplexBigExponentFloat::polar_form_pi_gaussian_rational_prec_ref(&x, 20, 5);
    /// assert_eq!(abs.to_string(), "0.8285713");
    /// assert_eq!(arg.to_string(), "-0.242");
    /// assert_eq!(o_abs, Less);
    /// assert_eq!(o_arg, Greater);
    /// ```
    #[inline]
    pub fn polar_form_pi_gaussian_rational_prec_ref(
        x: &GaussianRational,
        prec_abs: u64,
        prec_arg: u64,
    ) -> (BigExponentFloat, BigExponentFloat, Ordering, Ordering) {
        let (abs, o_abs) = Self::abs_gaussian_rational_prec_ref(x, prec_abs);
        let (arg, o_arg) = Self::arg_pi_gaussian_rational_prec_ref(x, prec_arg);
        (abs, arg, o_abs, o_arg)
    }
}
