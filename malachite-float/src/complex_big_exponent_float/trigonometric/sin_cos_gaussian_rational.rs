// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::hyperbolic::sinh_cosh_gaussian_rational::*;
use core::cmp::Ordering;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_q::gaussian_rational::GaussianRational;

fn sin_cos_gaussian_rational_helper(
    x: &GaussianRational,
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
        sinh_cosh_rational_parts(
            &x.imaginary(),
            &x.real(),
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
    /// Computes the sine and cosine of a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational) together, rounding
    /// the parts of both results: the real part to `prec_re` bits with `rm_re`, and the imaginary
    /// part to `prec_im` bits with `rm_im`. The [`GaussianRational`] is taken by value. Two pairs
    /// of [`Ordering`]s are also returned, the first for the sine and the second for the cosine,
    /// indicating whether the real and imaginary parts of the rounded values are less than, equal
    /// to, or greater than those of the exact values. Whenever a part of a result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// Each part of each result is rounded as described in the documentation of
    /// [`ComplexBigExponentFloat::sin_gaussian_rational_prec_round`] and
    /// [`ComplexBigExponentFloat::cos_gaussian_rational_prec_round`].
    ///
    /// The results are the same as those of
    /// [`ComplexBigExponentFloat::sin_gaussian_rational_prec_round`] and
    /// [`ComplexBigExponentFloat::cos_gaussian_rational_prec_round`], but the real functions that
    /// they have in common are only computed once.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::sin_cos_gaussian_rational_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n^{3/2} \log n \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is the
    /// maximum of the numbers of significant bits of the numerators and the denominator of `x`.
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
    /// let x = GaussianRational::from_str("3/5-4i/7").unwrap();
    ///
    /// let (sin, cos, os_sin, os_cos) =
    ///     ComplexBigExponentFloat::sin_cos_gaussian_rational_prec_round(
    ///         x.clone(),
    ///         5,
    ///         20,
    ///         Floor,
    ///         Ceiling,
    ///     );
    /// assert_eq!(sin.to_string(), "0.656-0.49770880i");
    /// assert_eq!(cos.to_string(), "0.938+0.34050131i");
    /// assert_eq!(os_sin, (Less, Greater));
    /// assert_eq!(os_cos, (Less, Greater));
    ///
    /// let (sin, cos, os_sin, os_cos) =
    ///     ComplexBigExponentFloat::sin_cos_gaussian_rational_prec_round(
    ///         x, 20, 5, Nearest, Nearest,
    ///     );
    /// assert_eq!(sin.to_string(), "0.6593647-0.50i");
    /// assert_eq!(cos.to_string(), "0.963791+0.344i");
    /// assert_eq!(os_sin, (Less, Less));
    /// assert_eq!(os_cos, (Less, Greater));
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn sin_cos_gaussian_rational_prec_round(
        x: GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Self, (Ordering, Ordering), (Ordering, Ordering)) {
        sin_cos_gaussian_rational_helper(&x, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes the sine and cosine of a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational) together, rounding
    /// the parts of both results: the real part to `prec_re` bits with `rm_re`, and the imaginary
    /// part to `prec_im` bits with `rm_im`. The [`GaussianRational`] is taken by reference. Two
    /// pairs of [`Ordering`]s are also returned, the first for the sine and the second for the
    /// cosine, indicating whether the real and imaginary parts of the rounded values are less than,
    /// equal to, or greater than those of the exact values. Whenever a part of a result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// Each part of each result is rounded as described in the documentation of
    /// [`ComplexBigExponentFloat::sin_gaussian_rational_prec_round`] and
    /// [`ComplexBigExponentFloat::cos_gaussian_rational_prec_round`].
    ///
    /// The results are the same as those of
    /// [`ComplexBigExponentFloat::sin_gaussian_rational_prec_round`] and
    /// [`ComplexBigExponentFloat::cos_gaussian_rational_prec_round`], but the real functions that
    /// they have in common are only computed once.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::sin_cos_gaussian_rational_prec_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n^{3/2} \log n \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is the
    /// maximum of the numbers of significant bits of the numerators and the denominator of `x`.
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
    /// let x = GaussianRational::from_str("3/5-4i/7").unwrap();
    ///
    /// let (sin, cos, os_sin, os_cos) =
    ///     ComplexBigExponentFloat::sin_cos_gaussian_rational_prec_round_ref(
    ///         &x, 5, 20, Floor, Ceiling,
    ///     );
    /// assert_eq!(sin.to_string(), "0.656-0.49770880i");
    /// assert_eq!(cos.to_string(), "0.938+0.34050131i");
    /// assert_eq!(os_sin, (Less, Greater));
    /// assert_eq!(os_cos, (Less, Greater));
    ///
    /// let (sin, cos, os_sin, os_cos) =
    ///     ComplexBigExponentFloat::sin_cos_gaussian_rational_prec_round_ref(
    ///         &x, 20, 5, Nearest, Nearest,
    ///     );
    /// assert_eq!(sin.to_string(), "0.6593647-0.50i");
    /// assert_eq!(cos.to_string(), "0.963791+0.344i");
    /// assert_eq!(os_sin, (Less, Less));
    /// assert_eq!(os_cos, (Less, Greater));
    /// ```
    #[inline]
    pub fn sin_cos_gaussian_rational_prec_round_ref(
        x: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Self, (Ordering, Ordering), (Ordering, Ordering)) {
        sin_cos_gaussian_rational_helper(x, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes the sine and cosine of a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational) together, rounding
    /// the parts of both results: the real part to the nearest value with `prec_re` bits, and the
    /// imaginary part to the nearest value with `prec_im` bits. The [`GaussianRational`] is taken
    /// by value. Two pairs of [`Ordering`]s are also returned, the first for the sine and the
    /// second for the cosine, indicating whether the real and imaginary parts of the rounded values
    /// are less than, equal to, or greater than those of the exact values. Whenever a part of a
    /// result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part is equidistant from two values with the specified precision, the one with fewer 1s
    /// in its binary expansion is chosen. See [`RoundingMode`] for a description of the `Nearest`
    /// rounding mode.
    ///
    /// Each part of each result is rounded as described in the documentation of
    /// [`ComplexBigExponentFloat::sin_gaussian_rational_prec`] and
    /// [`ComplexBigExponentFloat::cos_gaussian_rational_prec`].
    ///
    /// See [`ComplexBigExponentFloat::sin_cos_gaussian_rational_prec_round`] for more information.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::sin_cos_gaussian_rational_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n^{3/2} \log n \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is the
    /// maximum of the numbers of significant bits of the numerators and the denominator of `x`.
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
    /// let x = GaussianRational::from_str("3/5-4i/7").unwrap();
    ///
    /// let (sin, cos, os_sin, os_cos) =
    ///     ComplexBigExponentFloat::sin_cos_gaussian_rational_prec(x.clone(), 5, 20);
    /// assert_eq!(sin.to_string(), "0.656-0.4977093i");
    /// assert_eq!(cos.to_string(), "0.969+0.34050131i");
    /// assert_eq!(os_sin, (Less, Less));
    /// assert_eq!(os_cos, (Greater, Greater));
    ///
    /// let (sin, cos, os_sin, os_cos) =
    ///     ComplexBigExponentFloat::sin_cos_gaussian_rational_prec(x, 20, 5);
    /// assert_eq!(sin.to_string(), "0.6593647-0.50i");
    /// assert_eq!(cos.to_string(), "0.963791+0.344i");
    /// assert_eq!(os_sin, (Less, Less));
    /// assert_eq!(os_cos, (Less, Greater));
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn sin_cos_gaussian_rational_prec(
        x: GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Self, (Ordering, Ordering), (Ordering, Ordering)) {
        sin_cos_gaussian_rational_helper(&x, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes the sine and cosine of a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational) together, rounding
    /// the parts of both results: the real part to the nearest value with `prec_re` bits, and the
    /// imaginary part to the nearest value with `prec_im` bits. The [`GaussianRational`] is taken
    /// by reference. Two pairs of [`Ordering`]s are also returned, the first for the sine and the
    /// second for the cosine, indicating whether the real and imaginary parts of the rounded values
    /// are less than, equal to, or greater than those of the exact values. Whenever a part of a
    /// result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part is equidistant from two values with the specified precision, the one with fewer 1s
    /// in its binary expansion is chosen. See [`RoundingMode`] for a description of the `Nearest`
    /// rounding mode.
    ///
    /// Each part of each result is rounded as described in the documentation of
    /// [`ComplexBigExponentFloat::sin_gaussian_rational_prec`] and
    /// [`ComplexBigExponentFloat::cos_gaussian_rational_prec`].
    ///
    /// See [`ComplexBigExponentFloat::sin_cos_gaussian_rational_prec_round`] for more information.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::sin_cos_gaussian_rational_prec_round_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n^{3/2} \log n \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is the
    /// maximum of the numbers of significant bits of the numerators and the denominator of `x`.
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
    /// let x = GaussianRational::from_str("3/5-4i/7").unwrap();
    ///
    /// let (sin, cos, os_sin, os_cos) =
    ///     ComplexBigExponentFloat::sin_cos_gaussian_rational_prec_ref(&x, 5, 20);
    /// assert_eq!(sin.to_string(), "0.656-0.4977093i");
    /// assert_eq!(cos.to_string(), "0.969+0.34050131i");
    /// assert_eq!(os_sin, (Less, Less));
    /// assert_eq!(os_cos, (Greater, Greater));
    ///
    /// let (sin, cos, os_sin, os_cos) =
    ///     ComplexBigExponentFloat::sin_cos_gaussian_rational_prec_ref(&x, 20, 5);
    /// assert_eq!(sin.to_string(), "0.6593647-0.50i");
    /// assert_eq!(cos.to_string(), "0.963791+0.344i");
    /// assert_eq!(os_sin, (Less, Less));
    /// assert_eq!(os_cos, (Less, Greater));
    /// ```
    #[inline]
    pub fn sin_cos_gaussian_rational_prec_ref(
        x: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Self, (Ordering, Ordering), (Ordering, Ordering)) {
        sin_cos_gaussian_rational_helper(x, (prec_re, prec_im), (Nearest, Nearest))
    }
}
