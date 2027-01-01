// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::hyperbolic::sinh_cosh::sinh_cosh_parts;
use core::cmp::Ordering;
use malachite_base::rounding_modes::RoundingMode::{self, *};

fn sin_cos_helper(
    x: &ComplexBigExponentFloat,
    (prec_re, prec_im): (u64, u64),
    (rm_re, rm_im): (RoundingMode, RoundingMode),
) -> (
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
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
    (
        ComplexBigExponentFloat {
            real: sin_re,
            imaginary: sin_im,
        },
        ComplexBigExponentFloat {
            real: cos_re,
            imaginary: -cos_im,
        },
        (o_sin_re, o_sin_im),
        (o_cos_re, o_cos_im.reverse()),
    )
}

impl ComplexBigExponentFloat {
    /// Computes the sine and cosine of a [`ComplexBigExponentFloat`] together, rounding the parts
    /// of both results: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`. The [`ComplexBigExponentFloat`] is taken by value. Two pairs of
    /// [`Ordering`]s are also returned, the first for the sine and the second for the cosine,
    /// indicating whether the real and imaginary parts of the rounded values are less than, equal
    /// to, or greater than those of the exact values. Whenever a part of a result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// Each part of each result is rounded as described in the documentation of
    /// [`ComplexBigExponentFloat::sin_prec_round`] and [`ComplexBigExponentFloat::cos_prec_round`].
    ///
    /// The results are the same as those of [`ComplexBigExponentFloat::sin_prec_round`] and
    /// [`ComplexBigExponentFloat::cos_prec_round`], but the real functions that they have in common
    /// are only computed once. See those functions for the special cases.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::sin_cos_prec`] instead.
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
    /// let (sin, cos, os_sin, os_cos) = x.clone().sin_cos_prec_round(5, 20, Floor, Ceiling);
    /// assert_eq!(sin.to_string(), "2.38-7.1288834i");
    /// assert_eq!(cos.to_string(), "7.0+2.4684029i");
    /// assert_eq!(os_sin, (Less, Greater));
    /// assert_eq!(os_cos, (Less, Greater));
    ///
    /// let (sin, cos, os_sin, os_cos) = x.sin_cos_prec_round(20, 5, Nearest, Nearest);
    /// assert_eq!(sin.to_string(), "2.4899940-7.25i");
    /// assert_eq!(cos.to_string(), "7.191238+2.5i");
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

    /// Computes the sine and cosine of a [`ComplexBigExponentFloat`] together, rounding the parts
    /// of both results: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`. The [`ComplexBigExponentFloat`] is taken by reference. Two
    /// pairs of [`Ordering`]s are also returned, the first for the sine and the second for the
    /// cosine, indicating whether the real and imaginary parts of the rounded values are less than,
    /// equal to, or greater than those of the exact values. Whenever a part of a result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// Each part of each result is rounded as described in the documentation of
    /// [`ComplexBigExponentFloat::sin_prec_round`] and [`ComplexBigExponentFloat::cos_prec_round`].
    ///
    /// The results are the same as those of [`ComplexBigExponentFloat::sin_prec_round`] and
    /// [`ComplexBigExponentFloat::cos_prec_round`], but the real functions that they have in common
    /// are only computed once. See those functions for the special cases.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::sin_cos_prec_ref`] instead.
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
    /// let (sin, cos, os_sin, os_cos) = x.sin_cos_prec_round_ref(5, 20, Floor, Ceiling);
    /// assert_eq!(sin.to_string(), "2.38-7.1288834i");
    /// assert_eq!(cos.to_string(), "7.0+2.4684029i");
    /// assert_eq!(os_sin, (Less, Greater));
    /// assert_eq!(os_cos, (Less, Greater));
    ///
    /// let (sin, cos, os_sin, os_cos) = x.sin_cos_prec_round_ref(20, 5, Nearest, Nearest);
    /// assert_eq!(sin.to_string(), "2.4899940-7.25i");
    /// assert_eq!(cos.to_string(), "7.191238+2.5i");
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

    /// Replaces a [`ComplexBigExponentFloat`] with its sine, and writes its cosine to `cos`,
    /// rounding the parts of both results: the real part to `prec_re` bits with `rm_re`, and the
    /// imaginary part to `prec_im` bits with `rm_im`. Two pairs of [`Ordering`]s are returned, the
    /// first for the sine and the second for the cosine, indicating whether the real and imaginary
    /// parts of the rounded values are less than, equal to, or greater than those of the exact
    /// values. Whenever a part of a result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// Each part of each result is rounded as described in the documentation of
    /// [`ComplexBigExponentFloat::sin_prec_round`] and [`ComplexBigExponentFloat::cos_prec_round`].
    ///
    /// See [`ComplexBigExponentFloat::sin_cos_prec_round`] for the special cases.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::sin_cos_prec_assign`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let mut cos = ComplexBigExponentFloat::NAN;
    /// let (os_sin, os_cos) = x.sin_cos_prec_round_assign(&mut cos, 5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "2.38-7.1288834i");
    /// assert_eq!(cos.to_string(), "7.0+2.4684029i");
    /// assert_eq!(os_sin, (Less, Greater));
    /// assert_eq!(os_cos, (Less, Greater));
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let mut cos = ComplexBigExponentFloat::NAN;
    /// let (os_sin, os_cos) = x.sin_cos_prec_round_assign(&mut cos, 20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "2.4899940-7.25i");
    /// assert_eq!(cos.to_string(), "7.191238+2.5i");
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

    /// Computes the sine and cosine of a [`ComplexBigExponentFloat`] together, rounding the parts
    /// of both results: the real part to the nearest value with `prec_re` bits, and the imaginary
    /// part to the nearest value with `prec_im` bits. The [`ComplexBigExponentFloat`] is taken by
    /// value. Two pairs of [`Ordering`]s are also returned, the first for the sine and the second
    /// for the cosine, indicating whether the real and imaginary parts of the rounded values are
    /// less than, equal to, or greater than those of the exact values. Whenever a part of a result
    /// is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part is equidistant from two values with the specified precision, the one with fewer 1s
    /// in its binary expansion is chosen. See [`RoundingMode`] for a description of the `Nearest`
    /// rounding mode.
    ///
    /// Each part of each result is rounded as described in the documentation of
    /// [`ComplexBigExponentFloat::sin_prec`] and [`ComplexBigExponentFloat::cos_prec`].
    ///
    /// See [`ComplexBigExponentFloat::sin_cos_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::sin_cos_prec_round`] instead.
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
    /// let (sin, cos, os_sin, os_cos) = x.clone().sin_cos_prec(5, 20);
    /// assert_eq!(sin.to_string(), "2.5-7.1288834i");
    /// assert_eq!(cos.to_string(), "7.25+2.4684029i");
    /// assert_eq!(os_sin, (Greater, Greater));
    /// assert_eq!(os_cos, (Greater, Greater));
    ///
    /// let (sin, cos, os_sin, os_cos) = x.sin_cos_prec(20, 5);
    /// assert_eq!(sin.to_string(), "2.4899940-7.25i");
    /// assert_eq!(cos.to_string(), "7.191238+2.5i");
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

    /// Computes the sine and cosine of a [`ComplexBigExponentFloat`] together, rounding the parts
    /// of both results: the real part to the nearest value with `prec_re` bits, and the imaginary
    /// part to the nearest value with `prec_im` bits. The [`ComplexBigExponentFloat`] is taken by
    /// reference. Two pairs of [`Ordering`]s are also returned, the first for the sine and the
    /// second for the cosine, indicating whether the real and imaginary parts of the rounded values
    /// are less than, equal to, or greater than those of the exact values. Whenever a part of a
    /// result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part is equidistant from two values with the specified precision, the one with fewer 1s
    /// in its binary expansion is chosen. See [`RoundingMode`] for a description of the `Nearest`
    /// rounding mode.
    ///
    /// Each part of each result is rounded as described in the documentation of
    /// [`ComplexBigExponentFloat::sin_prec`] and [`ComplexBigExponentFloat::cos_prec`].
    ///
    /// See [`ComplexBigExponentFloat::sin_cos_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::sin_cos_prec_round_ref`] instead.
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
    /// let (sin, cos, os_sin, os_cos) = x.sin_cos_prec_ref(5, 20);
    /// assert_eq!(sin.to_string(), "2.5-7.1288834i");
    /// assert_eq!(cos.to_string(), "7.25+2.4684029i");
    /// assert_eq!(os_sin, (Greater, Greater));
    /// assert_eq!(os_cos, (Greater, Greater));
    ///
    /// let (sin, cos, os_sin, os_cos) = x.sin_cos_prec_ref(20, 5);
    /// assert_eq!(sin.to_string(), "2.4899940-7.25i");
    /// assert_eq!(cos.to_string(), "7.191238+2.5i");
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

    /// Replaces a [`ComplexBigExponentFloat`] with its sine, and writes its cosine to `cos`,
    /// rounding the parts of both results: the real part to the nearest value with `prec_re` bits,
    /// and the imaginary part to the nearest value with `prec_im` bits. Two pairs of [`Ordering`]s
    /// are returned, the first for the sine and the second for the cosine, indicating whether the
    /// real and imaginary parts of the rounded values are less than, equal to, or greater than
    /// those of the exact values. Whenever a part of a result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part is equidistant from two values with the specified precision, the one with fewer 1s
    /// in its binary expansion is chosen. See [`RoundingMode`] for a description of the `Nearest`
    /// rounding mode.
    ///
    /// Each part of each result is rounded as described in the documentation of
    /// [`ComplexBigExponentFloat::sin_prec`] and [`ComplexBigExponentFloat::cos_prec`].
    ///
    /// See [`ComplexBigExponentFloat::sin_cos_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::sin_cos_prec_round_assign`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let mut cos = ComplexBigExponentFloat::NAN;
    /// let (os_sin, os_cos) = x.sin_cos_prec_assign(&mut cos, 5, 20);
    /// assert_eq!(x.to_string(), "2.5-7.1288834i");
    /// assert_eq!(cos.to_string(), "7.25+2.4684029i");
    /// assert_eq!(os_sin, (Greater, Greater));
    /// assert_eq!(os_cos, (Greater, Greater));
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let mut cos = ComplexBigExponentFloat::NAN;
    /// let (os_sin, os_cos) = x.sin_cos_prec_assign(&mut cos, 20, 5);
    /// assert_eq!(x.to_string(), "2.4899940-7.25i");
    /// assert_eq!(cos.to_string(), "7.191238+2.5i");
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
}
