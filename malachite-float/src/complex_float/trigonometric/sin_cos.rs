// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::ComplexFloat;
use crate::complex_float::arithmetic::square::square_prec_of;
use crate::complex_float::hyperbolic::sinh_cosh::sinh_cosh_parts;
use core::cmp::Ordering;
use malachite_base::num::trigonometric::traits::{SinCos, SinCosAssign};
use malachite_base::rounding_modes::RoundingMode::{self, *};

fn sin_cos_helper(
    x: &ComplexFloat,
    (prec_re, prec_im): (u64, u64),
    (rm_re, rm_im): (RoundingMode, RoundingMode),
) -> (
    ComplexFloat,
    ComplexFloat,
    (Ordering, Ordering),
    (Ordering, Ordering),
) {
    // If x = a + bi, sin(x) = Im(sinh(b + ai)) + Re(sinh(b + ai)) i, and cos(x) is the conjugate of
    // cosh(b + ai).
    let [(sin_im, o_sin_im), (sin_re, o_sin_re), (cos_re, o_cos_re), (cos_im, o_cos_im)] =
        sinh_cosh_parts(
            &x.imaginary,
            &x.real,
            &[Some(prec_im), Some(prec_re), Some(prec_re), Some(prec_im)],
            [rm_im, rm_re, rm_re, -rm_im],
        );
    // If b is NaN, a zero has the sign of a. See `special_sinh_cosh`.
    let cos_im = if x.imaginary.is_nan() {
        cos_im
    } else {
        -cos_im
    };
    (
        ComplexFloat {
            real: sin_re,
            imaginary: sin_im,
        },
        ComplexFloat {
            real: cos_re,
            imaginary: cos_im,
        },
        (o_sin_re, o_sin_im),
        (o_cos_re, o_cos_im.reverse()),
    )
}

impl ComplexFloat {
    /// Computes the sine and cosine of a [`ComplexFloat`] together, rounding the parts of both
    /// results: the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im`
    /// bits with `rm_im`. The [`ComplexFloat`] is taken by value. Two pairs of [`Ordering`]s are
    /// also returned, the first for the sine and the second for the cosine, indicating whether the
    /// real and imaginary parts of the rounded values are less than, equal to, or greater than
    /// those of the exact values. Whenever a part of a result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// Each part of each result is rounded as described in the documentation of
    /// [`ComplexFloat::sin_prec_round`] and [`ComplexFloat::cos_prec_round`].
    ///
    /// The results are the same as those of [`ComplexFloat::sin_prec_round`] and
    /// [`ComplexFloat::cos_prec_round`], but the real functions that they have in common are only
    /// computed once. See those functions for the special cases, overflow, and underflow.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::sin_cos_prec`] instead. If you want both parts to have the precision of the
    /// most precise part of the input, consider using [`ComplexFloat::sin_cos_round`] instead. If
    /// both of these things are true, consider using [`sin_cos`](SinCos::sin_cos) instead.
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (sin, cos, os_sin, os_cos) = x.clone().sin_cos_prec_round(5, 20, Floor, Ceiling);
    /// assert_eq!(sin.to_string(), "2.38-7.1288834i");
    /// assert_eq!(cos.to_string(), "7.00+2.4684029i");
    /// assert_eq!(os_sin, (Less, Greater));
    /// assert_eq!(os_cos, (Less, Greater));
    ///
    /// let (sin, cos, os_sin, os_cos) = x.sin_cos_prec_round(20, 5, Nearest, Nearest);
    /// assert_eq!(sin.to_string(), "2.4899940-7.25i");
    /// assert_eq!(cos.to_string(), "7.1912384+2.50i");
    /// assert_eq!(os_sin, (Greater, Less));
    /// assert_eq!(os_cos, (Less, Greater));
    /// ```
    #[inline]
    pub fn sin_cos_prec_round(
        self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Self, (Ordering, Ordering), (Ordering, Ordering)) {
        sin_cos_helper(&self, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes the sine and cosine of a [`ComplexFloat`] together, rounding the parts of both
    /// results: the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im`
    /// bits with `rm_im`. The [`ComplexFloat`] is taken by reference. Two pairs of [`Ordering`]s
    /// are also returned, the first for the sine and the second for the cosine, indicating whether
    /// the real and imaginary parts of the rounded values are less than, equal to, or greater than
    /// those of the exact values. Whenever a part of a result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// Each part of each result is rounded as described in the documentation of
    /// [`ComplexFloat::sin_prec_round`] and [`ComplexFloat::cos_prec_round`].
    ///
    /// The results are the same as those of [`ComplexFloat::sin_prec_round`] and
    /// [`ComplexFloat::cos_prec_round`], but the real functions that they have in common are only
    /// computed once. See those functions for the special cases, overflow, and underflow.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::sin_cos_prec_ref`] instead. If you want both parts to have the precision of
    /// the most precise part of the input, consider using [`ComplexFloat::sin_cos_round_ref`]
    /// instead. If both of these things are true, consider using [`sin_cos`](SinCos::sin_cos)
    /// instead.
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (sin, cos, os_sin, os_cos) = x.sin_cos_prec_round_ref(5, 20, Floor, Ceiling);
    /// assert_eq!(sin.to_string(), "2.38-7.1288834i");
    /// assert_eq!(cos.to_string(), "7.00+2.4684029i");
    /// assert_eq!(os_sin, (Less, Greater));
    /// assert_eq!(os_cos, (Less, Greater));
    ///
    /// let (sin, cos, os_sin, os_cos) = x.sin_cos_prec_round_ref(20, 5, Nearest, Nearest);
    /// assert_eq!(sin.to_string(), "2.4899940-7.25i");
    /// assert_eq!(cos.to_string(), "7.1912384+2.50i");
    /// assert_eq!(os_sin, (Greater, Less));
    /// assert_eq!(os_cos, (Less, Greater));
    /// ```
    #[inline]
    pub fn sin_cos_prec_round_ref(
        &self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Self, (Ordering, Ordering), (Ordering, Ordering)) {
        sin_cos_helper(self, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Replaces a [`ComplexFloat`] with its sine, and writes its cosine to `cos`, rounding the
    /// parts of both results: the real part to `prec_re` bits with `rm_re`, and the imaginary part
    /// to `prec_im` bits with `rm_im`. Two pairs of [`Ordering`]s are returned, the first for the
    /// sine and the second for the cosine, indicating whether the real and imaginary parts of the
    /// rounded values are less than, equal to, or greater than those of the exact values. Whenever
    /// a part of a result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// Each part of each result is rounded as described in the documentation of
    /// [`ComplexFloat::sin_prec_round`] and [`ComplexFloat::cos_prec_round`].
    ///
    /// See [`ComplexFloat::sin_cos_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::sin_cos_prec_assign`] instead. If you want both parts to have the precision
    /// of the most precise part of the input, consider using [`ComplexFloat::sin_cos_round_assign`]
    /// instead. If both of these things are true, consider using
    /// [`sin_cos_assign`](SinCosAssign::sin_cos_assign) instead.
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
    /// use malachite_base::num::basic::traits::NaN;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let mut cos = ComplexFloat::NAN;
    /// let (os_sin, os_cos) = x.sin_cos_prec_round_assign(&mut cos, 5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "2.38-7.1288834i");
    /// assert_eq!(cos.to_string(), "7.00+2.4684029i");
    /// assert_eq!(os_sin, (Less, Greater));
    /// assert_eq!(os_cos, (Less, Greater));
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let mut cos = ComplexFloat::NAN;
    /// let (os_sin, os_cos) = x.sin_cos_prec_round_assign(&mut cos, 20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "2.4899940-7.25i");
    /// assert_eq!(cos.to_string(), "7.1912384+2.50i");
    /// assert_eq!(os_sin, (Greater, Less));
    /// assert_eq!(os_cos, (Less, Greater));
    /// ```
    #[inline]
    pub fn sin_cos_prec_round_assign(
        &mut self,
        cos: &mut Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> ((Ordering, Ordering), (Ordering, Ordering)) {
        let (sin, new_cos, os_sin, os_cos) =
            sin_cos_helper(self, (prec_re, prec_im), (rm_re, rm_im));
        *self = sin;
        *cos = new_cos;
        (os_sin, os_cos)
    }

    /// Computes the sine and cosine of a [`ComplexFloat`] together, rounding the parts of both
    /// results: the real part to the nearest value with `prec_re` bits, and the imaginary part to
    /// the nearest value with `prec_im` bits. The [`ComplexFloat`] is taken by value. Two pairs of
    /// [`Ordering`]s are also returned, the first for the sine and the second for the cosine,
    /// indicating whether the real and imaginary parts of the rounded values are less than, equal
    /// to, or greater than those of the exact values. Whenever a part of a result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// If a part is equidistant from two values with the specified precision, the one with fewer 1s
    /// in its binary expansion is chosen. See [`RoundingMode`] for a description of the `Nearest`
    /// rounding mode.
    ///
    /// Each part of each result is rounded as described in the documentation of
    /// [`ComplexFloat::sin_prec`] and [`ComplexFloat::cos_prec`].
    ///
    /// See [`ComplexFloat::sin_cos_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::sin_cos_prec_round`] instead. If you want both parts to have the precision
    /// of the most precise part of the input, consider using [`sin_cos`](SinCos::sin_cos) instead.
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (sin, cos, os_sin, os_cos) = x.clone().sin_cos_prec(5, 20);
    /// assert_eq!(sin.to_string(), "2.50-7.1288834i");
    /// assert_eq!(cos.to_string(), "7.25+2.4684029i");
    /// assert_eq!(os_sin, (Greater, Greater));
    /// assert_eq!(os_cos, (Greater, Greater));
    ///
    /// let (sin, cos, os_sin, os_cos) = x.sin_cos_prec(20, 5);
    /// assert_eq!(sin.to_string(), "2.4899940-7.25i");
    /// assert_eq!(cos.to_string(), "7.1912384+2.50i");
    /// assert_eq!(os_sin, (Greater, Less));
    /// assert_eq!(os_cos, (Less, Greater));
    /// ```
    #[inline]
    pub fn sin_cos_prec(
        self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Self, (Ordering, Ordering), (Ordering, Ordering)) {
        sin_cos_helper(&self, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes the sine and cosine of a [`ComplexFloat`] together, rounding the parts of both
    /// results: the real part to the nearest value with `prec_re` bits, and the imaginary part to
    /// the nearest value with `prec_im` bits. The [`ComplexFloat`] is taken by reference. Two pairs
    /// of [`Ordering`]s are also returned, the first for the sine and the second for the cosine,
    /// indicating whether the real and imaginary parts of the rounded values are less than, equal
    /// to, or greater than those of the exact values. Whenever a part of a result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// If a part is equidistant from two values with the specified precision, the one with fewer 1s
    /// in its binary expansion is chosen. See [`RoundingMode`] for a description of the `Nearest`
    /// rounding mode.
    ///
    /// Each part of each result is rounded as described in the documentation of
    /// [`ComplexFloat::sin_prec`] and [`ComplexFloat::cos_prec`].
    ///
    /// See [`ComplexFloat::sin_cos_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::sin_cos_prec_round_ref`] instead. If you want both parts to have the
    /// precision of the most precise part of the input, consider using [`sin_cos`](SinCos::sin_cos)
    /// instead.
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (sin, cos, os_sin, os_cos) = x.sin_cos_prec_ref(5, 20);
    /// assert_eq!(sin.to_string(), "2.50-7.1288834i");
    /// assert_eq!(cos.to_string(), "7.25+2.4684029i");
    /// assert_eq!(os_sin, (Greater, Greater));
    /// assert_eq!(os_cos, (Greater, Greater));
    ///
    /// let (sin, cos, os_sin, os_cos) = x.sin_cos_prec_ref(20, 5);
    /// assert_eq!(sin.to_string(), "2.4899940-7.25i");
    /// assert_eq!(cos.to_string(), "7.1912384+2.50i");
    /// assert_eq!(os_sin, (Greater, Less));
    /// assert_eq!(os_cos, (Less, Greater));
    /// ```
    #[inline]
    pub fn sin_cos_prec_ref(
        &self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Self, (Ordering, Ordering), (Ordering, Ordering)) {
        sin_cos_helper(self, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Replaces a [`ComplexFloat`] with its sine, and writes its cosine to `cos`, rounding the
    /// parts of both results: the real part to the nearest value with `prec_re` bits, and the
    /// imaginary part to the nearest value with `prec_im` bits. Two pairs of [`Ordering`]s are
    /// returned, the first for the sine and the second for the cosine, indicating whether the real
    /// and imaginary parts of the rounded values are less than, equal to, or greater than those of
    /// the exact values. Whenever a part of a result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part is equidistant from two values with the specified precision, the one with fewer 1s
    /// in its binary expansion is chosen. See [`RoundingMode`] for a description of the `Nearest`
    /// rounding mode.
    ///
    /// Each part of each result is rounded as described in the documentation of
    /// [`ComplexFloat::sin_prec`] and [`ComplexFloat::cos_prec`].
    ///
    /// See [`ComplexFloat::sin_cos_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::sin_cos_prec_round_assign`] instead. If you want both parts to have the
    /// precision of the most precise part of the input, consider using
    /// [`sin_cos_assign`](SinCosAssign::sin_cos_assign) instead.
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
    /// use malachite_base::num::basic::traits::NaN;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let mut cos = ComplexFloat::NAN;
    /// let (os_sin, os_cos) = x.sin_cos_prec_assign(&mut cos, 5, 20);
    /// assert_eq!(x.to_string(), "2.50-7.1288834i");
    /// assert_eq!(cos.to_string(), "7.25+2.4684029i");
    /// assert_eq!(os_sin, (Greater, Greater));
    /// assert_eq!(os_cos, (Greater, Greater));
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let mut cos = ComplexFloat::NAN;
    /// let (os_sin, os_cos) = x.sin_cos_prec_assign(&mut cos, 20, 5);
    /// assert_eq!(x.to_string(), "2.4899940-7.25i");
    /// assert_eq!(cos.to_string(), "7.1912384+2.50i");
    /// assert_eq!(os_sin, (Greater, Less));
    /// assert_eq!(os_cos, (Less, Greater));
    /// ```
    #[inline]
    pub fn sin_cos_prec_assign(
        &mut self,
        cos: &mut Self,
        prec_re: u64,
        prec_im: u64,
    ) -> ((Ordering, Ordering), (Ordering, Ordering)) {
        let (sin, new_cos, os_sin, os_cos) =
            sin_cos_helper(self, (prec_re, prec_im), (Nearest, Nearest));
        *self = sin;
        *cos = new_cos;
        (os_sin, os_cos)
    }

    /// Computes the sine and cosine of a [`ComplexFloat`] together, rounding the parts of both
    /// results: the real part with `rm_re` and the imaginary part with `rm_im`. The
    /// [`ComplexFloat`] is taken by value. Two pairs of [`Ordering`]s are also returned, the first
    /// for the sine and the second for the cosine, indicating whether the real and imaginary parts
    /// of the rounded values are less than, equal to, or greater than those of the exact values.
    /// Whenever a part of a result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// The precision of all the parts of the results is the maximum of the precisions of the parts
    /// of the input. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// Each part of each result is rounded as described in the documentation of
    /// [`ComplexFloat::sin_round`] and [`ComplexFloat::cos_round`].
    ///
    /// See [`ComplexFloat::sin_cos_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::sin_cos_prec_round`] instead. If you know you'll be using `Nearest` for both
    /// parts, consider using [`sin_cos`](SinCos::sin_cos) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum number of significant bits
    /// of the parts of `self`, and $e$ is the maximum of the exponents of the parts of `self` (0 if
    /// they are negative).
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the result cannot be
    /// represented exactly with the precision of the result.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (sin, cos, os_sin, os_cos) = x.clone().sin_cos_round(Floor, Ceiling);
    /// assert_eq!(sin.to_string(), "2.489992470-7.128884554i");
    /// assert_eq!(cos.to_string(), "7.191240430+2.468401581i");
    /// assert_eq!(os_sin, (Less, Greater));
    /// assert_eq!(os_cos, (Less, Greater));
    ///
    /// let (sin, cos, os_sin, os_cos) = x.sin_cos_round(Nearest, Nearest);
    /// assert_eq!(sin.to_string(), "2.489992499-7.128884614i");
    /// assert_eq!(cos.to_string(), "7.191240489+2.468401551i");
    /// assert_eq!(os_sin, (Greater, Less));
    /// assert_eq!(os_cos, (Greater, Less));
    /// ```
    #[inline]
    pub fn sin_cos_round(
        self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Self, (Ordering, Ordering), (Ordering, Ordering)) {
        let prec = square_prec_of(&self);
        sin_cos_helper(&self, (prec, prec), (rm_re, rm_im))
    }

    /// Computes the sine and cosine of a [`ComplexFloat`] together, rounding the parts of both
    /// results: the real part with `rm_re` and the imaginary part with `rm_im`. The
    /// [`ComplexFloat`] is taken by reference. Two pairs of [`Ordering`]s are also returned, the
    /// first for the sine and the second for the cosine, indicating whether the real and imaginary
    /// parts of the rounded values are less than, equal to, or greater than those of the exact
    /// values. Whenever a part of a result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// The precision of all the parts of the results is the maximum of the precisions of the parts
    /// of the input. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// Each part of each result is rounded as described in the documentation of
    /// [`ComplexFloat::sin_round`] and [`ComplexFloat::cos_round`].
    ///
    /// See [`ComplexFloat::sin_cos_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::sin_cos_prec_round_ref`] instead. If you know you'll be using `Nearest` for
    /// both parts, consider using [`sin_cos`](SinCos::sin_cos) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum number of significant bits
    /// of the parts of `self`, and $e$ is the maximum of the exponents of the parts of `self` (0 if
    /// they are negative).
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the result cannot be
    /// represented exactly with the precision of the result.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (sin, cos, os_sin, os_cos) = x.sin_cos_round_ref(Floor, Ceiling);
    /// assert_eq!(sin.to_string(), "2.489992470-7.128884554i");
    /// assert_eq!(cos.to_string(), "7.191240430+2.468401581i");
    /// assert_eq!(os_sin, (Less, Greater));
    /// assert_eq!(os_cos, (Less, Greater));
    ///
    /// let (sin, cos, os_sin, os_cos) = x.sin_cos_round_ref(Nearest, Nearest);
    /// assert_eq!(sin.to_string(), "2.489992499-7.128884614i");
    /// assert_eq!(cos.to_string(), "7.191240489+2.468401551i");
    /// assert_eq!(os_sin, (Greater, Less));
    /// assert_eq!(os_cos, (Greater, Less));
    /// ```
    #[inline]
    pub fn sin_cos_round_ref(
        &self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Self, (Ordering, Ordering), (Ordering, Ordering)) {
        let prec = square_prec_of(self);
        sin_cos_helper(self, (prec, prec), (rm_re, rm_im))
    }

    /// Replaces a [`ComplexFloat`] with its sine, and writes its cosine to `cos`, rounding the
    /// parts of both results: the real part with `rm_re` and the imaginary part with `rm_im`. Two
    /// pairs of [`Ordering`]s are returned, the first for the sine and the second for the cosine,
    /// indicating whether the real and imaginary parts of the rounded values are less than, equal
    /// to, or greater than those of the exact values. Whenever a part of a result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// The precision of all the parts of the results is the maximum of the precisions of the parts
    /// of the input. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// Each part of each result is rounded as described in the documentation of
    /// [`ComplexFloat::sin_round`] and [`ComplexFloat::cos_round`].
    ///
    /// See [`ComplexFloat::sin_cos_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::sin_cos_prec_round_assign`] instead. If you know you'll be using `Nearest`
    /// for both parts, consider using [`sin_cos_assign`](SinCosAssign::sin_cos_assign) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum number of significant bits
    /// of the parts of `self`, and $e$ is the maximum of the exponents of the parts of `self` (0 if
    /// they are negative).
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the result cannot be
    /// represented exactly with the precision of the result.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::basic::traits::NaN;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let mut cos = ComplexFloat::NAN;
    /// let (os_sin, os_cos) = x.sin_cos_round_assign(&mut cos, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "2.489992470-7.128884554i");
    /// assert_eq!(cos.to_string(), "7.191240430+2.468401581i");
    /// assert_eq!(os_sin, (Less, Greater));
    /// assert_eq!(os_cos, (Less, Greater));
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let mut cos = ComplexFloat::NAN;
    /// let (os_sin, os_cos) = x.sin_cos_round_assign(&mut cos, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "2.489992499-7.128884614i");
    /// assert_eq!(cos.to_string(), "7.191240489+2.468401551i");
    /// assert_eq!(os_sin, (Greater, Less));
    /// assert_eq!(os_cos, (Greater, Less));
    /// ```
    #[inline]
    pub fn sin_cos_round_assign(
        &mut self,
        cos: &mut Self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> ((Ordering, Ordering), (Ordering, Ordering)) {
        let prec = square_prec_of(self);
        let (sin, new_cos, os_sin, os_cos) = sin_cos_helper(self, (prec, prec), (rm_re, rm_im));
        *self = sin;
        *cos = new_cos;
        (os_sin, os_cos)
    }
}

impl SinCos for ComplexFloat {
    type Output = Self;

    /// Computes the sine and cosine of a [`ComplexFloat`] together, rounding all the parts of the
    /// results to the nearest values. The [`ComplexFloat`] is taken by value.
    ///
    /// The precision of all the parts of the results is the maximum of the precisions of the parts
    /// of the input. If a part is equidistant from two [`Float`](crate::Float)s with that
    /// precision, the one with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for
    /// a description of the `Nearest` rounding mode.
    ///
    /// Each part of each result is rounded as described in the documentation of
    /// [`ComplexFloat::sin_prec_round`] and [`ComplexFloat::cos_prec_round`].
    ///
    /// See [`ComplexFloat::sin_cos_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::sin_cos_round`]
    /// instead. If you want to specify the output precisions, consider using
    /// [`ComplexFloat::sin_cos_prec`]. If you want both of these things, consider using
    /// [`ComplexFloat::sin_cos_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum number of significant bits
    /// of the parts of `self`, and $e$ is the maximum of the exponents of the parts of `self` (0 if
    /// they are negative).
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::trigonometric::traits::SinCos;
    /// use malachite_float::ComplexFloat;
    ///
    /// let (sin, cos) = ComplexFloat::from_str("0.33333333-2.7182818i")
    ///     .unwrap()
    ///     .sin_cos();
    /// assert_eq!(sin.to_string(), "2.489992499-7.128884614i");
    /// assert_eq!(cos.to_string(), "7.191240489+2.468401551i");
    ///
    /// let (sin, cos) = ComplexFloat::from_str("1.000i").unwrap().sin_cos();
    /// assert_eq!(sin.to_string(), "1.0i");
    /// assert_eq!(cos.to_string(), "2.0-0.0i");
    ///
    /// let (sin, cos) = ComplexFloat::from_str("Infinity+1.0i").unwrap().sin_cos();
    /// assert_eq!(sin.to_string(), "NaN+NaN*i");
    /// assert_eq!(cos.to_string(), "NaN+NaN*i");
    /// ```
    #[inline]
    fn sin_cos(self) -> (Self, Self) {
        let (sin, cos, _, _) = self.sin_cos_round(Nearest, Nearest);
        (sin, cos)
    }
}

impl SinCos for &ComplexFloat {
    type Output = ComplexFloat;

    /// Computes the sine and cosine of a [`ComplexFloat`] together, rounding all the parts of the
    /// results to the nearest values. The [`ComplexFloat`] is taken by reference.
    ///
    /// The precision of all the parts of the results is the maximum of the precisions of the parts
    /// of the input. If a part is equidistant from two [`Float`](crate::Float)s with that
    /// precision, the one with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for
    /// a description of the `Nearest` rounding mode.
    ///
    /// Each part of each result is rounded as described in the documentation of
    /// [`ComplexFloat::sin_prec_round`] and [`ComplexFloat::cos_prec_round`].
    ///
    /// See [`ComplexFloat::sin_cos_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::sin_cos_round`]
    /// instead. If you want to specify the output precisions, consider using
    /// [`ComplexFloat::sin_cos_prec`]. If you want both of these things, consider using
    /// [`ComplexFloat::sin_cos_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum number of significant bits
    /// of the parts of `self`, and $e$ is the maximum of the exponents of the parts of `self` (0 if
    /// they are negative).
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::trigonometric::traits::SinCos;
    /// use malachite_float::ComplexFloat;
    ///
    /// let (sin, cos) = (&ComplexFloat::from_str("0.33333333-2.7182818i").unwrap()).sin_cos();
    /// assert_eq!(sin.to_string(), "2.489992499-7.128884614i");
    /// assert_eq!(cos.to_string(), "7.191240489+2.468401551i");
    ///
    /// let (sin, cos) = (&ComplexFloat::from_str("1.000i").unwrap()).sin_cos();
    /// assert_eq!(sin.to_string(), "1.0i");
    /// assert_eq!(cos.to_string(), "2.0-0.0i");
    ///
    /// let (sin, cos) = (&ComplexFloat::from_str("Infinity+1.0i").unwrap()).sin_cos();
    /// assert_eq!(sin.to_string(), "NaN+NaN*i");
    /// assert_eq!(cos.to_string(), "NaN+NaN*i");
    /// ```
    #[inline]
    fn sin_cos(self) -> (ComplexFloat, ComplexFloat) {
        let (sin, cos, _, _) = self.sin_cos_round_ref(Nearest, Nearest);
        (sin, cos)
    }
}

impl SinCosAssign for ComplexFloat {
    /// Replaces a [`ComplexFloat`] with its sine, and writes its cosine to `cos`, rounding all the
    /// parts to the nearest values.
    ///
    /// The precision of all the parts of the results is the maximum of the precisions of the parts
    /// of the input. If a part is equidistant from two [`Float`](crate::Float)s with that
    /// precision, the one with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for
    /// a description of the `Nearest` rounding mode.
    ///
    /// Each part of each result is rounded as described in the documentation of
    /// [`ComplexFloat::sin_prec_round`] and [`ComplexFloat::cos_prec_round`].
    ///
    /// See [`ComplexFloat::sin_cos_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::sin_cos_round_assign`] instead. If you want to specify the output
    /// precisions, consider using [`ComplexFloat::sin_cos_prec_assign`]. If you want both of these
    /// things, consider using [`ComplexFloat::sin_cos_prec_round_assign`].
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum number of significant bits
    /// of the parts of `self`, and $e$ is the maximum of the exponents of the parts of `self` (0 if
    /// they are negative).
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::basic::traits::NaN;
    /// use malachite_base::num::trigonometric::traits::SinCosAssign;
    /// use malachite_float::ComplexFloat;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let mut cos = ComplexFloat::NAN;
    /// x.sin_cos_assign(&mut cos);
    /// assert_eq!(x.to_string(), "2.489992499-7.128884614i");
    /// assert_eq!(cos.to_string(), "7.191240489+2.468401551i");
    /// ```
    #[inline]
    fn sin_cos_assign(&mut self, cos: &mut Self) {
        self.sin_cos_round_assign(cos, Nearest, Nearest);
    }
}
