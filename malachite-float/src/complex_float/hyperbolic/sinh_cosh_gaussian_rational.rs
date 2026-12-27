// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::complex_big_exponent_float::hyperbolic::sinh_cosh::*;
use crate::complex_big_exponent_float::hyperbolic::sinh_cosh_gaussian_rational::*;
use crate::complex_float::exponential::exp_gaussian_rational::clamped_real_part_rational;
use crate::{ComplexFloat, Float};
use core::cmp::Ordering::{self, *};
use malachite_base::num::basic::traits::NaN;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_q::Rational;
use malachite_q::gaussian_rational::GaussianRational;

// This is `sinh_cosh_parts` from `sinh_cosh.rs` for `Rational`s.
pub(crate) fn sinh_cosh_rational_parts(
    a: Rational,
    b: &Rational,
    precs: &SinhCoshPrecs,
    rms: SinhCoshParts<RoundingMode>,
) -> SinhCoshParts<(Float, Ordering)> {
    assert!(!precs.contains(&Some(0)));
    let mut parts =
        unrounded_sinh_cosh_rational(&clamped_real_part_rational(a), b, precs).into_iter();
    core::array::from_fn(|i| {
        let part = parts.next().unwrap();
        precs[i].map_or((Float::NAN, Equal), |prec| {
            Float::from_big_exponent_float_prec_round(part, prec, rms[i])
        })
    })
}

fn sinh_cosh_gaussian_rational_helper(
    x: &GaussianRational,
    (prec_re, prec_im): (u64, u64),
    (rm_re, rm_im): (RoundingMode, RoundingMode),
) -> (
    ComplexFloat,
    ComplexFloat,
    (Ordering, Ordering),
    (Ordering, Ordering),
) {
    let [(sinh_re, o_sinh_re), (sinh_im, o_sinh_im), (cosh_re, o_cosh_re), (cosh_im, o_cosh_im)] =
        sinh_cosh_rational_parts(
            x.real(),
            &x.imaginary(),
            &[Some(prec_re), Some(prec_im), Some(prec_re), Some(prec_im)],
            [rm_re, rm_im, rm_re, rm_im],
        );
    (
        ComplexFloat {
            real: sinh_re,
            imaginary: sinh_im,
        },
        ComplexFloat {
            real: cosh_re,
            imaginary: cosh_im,
        },
        (o_sinh_re, o_sinh_im),
        (o_cosh_re, o_cosh_im),
    )
}

impl ComplexFloat {
    /// Computes the hyperbolic sine and cosine of a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational) together, rounding
    /// the parts of both results: the real part to `prec_re` bits with `rm_re`, and the imaginary
    /// part to `prec_im` bits with `rm_im`. The [`GaussianRational`] is taken by value. Two pairs
    /// of [`Ordering`]s are also returned, the first for the hyperbolic sine and the second for the
    /// hyperbolic cosine, indicating whether the real and imaginary parts of the rounded values are
    /// less than, equal to, or greater than those of the exact values. Whenever a part of a result
    /// is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// Each part of each result is rounded as described in the documentation of
    /// [`ComplexFloat::sinh_gaussian_rational_prec_round`] and
    /// [`ComplexFloat::cosh_gaussian_rational_prec_round`].
    ///
    /// The results are the same as those of [`ComplexFloat::sinh_gaussian_rational_prec_round`] and
    /// [`ComplexFloat::cosh_gaussian_rational_prec_round`], but the real functions that they have
    /// in common are only computed once.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::sinh_cosh_gaussian_rational_prec`] instead.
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
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = GaussianRational::from_str("3/5-4i/7").unwrap();
    ///
    /// let (sinh, cosh, os_sinh, os_cosh) =
    ///     ComplexFloat::sinh_cosh_gaussian_rational_prec_round(
    ///         x.clone(),
    ///         5,
    ///         20,
    ///         Floor,
    ///         Ceiling,
    ///     );
    /// assert_eq!(sinh.to_string(), "0.531-0.64113998i");
    /// assert_eq!(cosh.to_string(), "0.969-0.34432364i");
    /// assert_eq!(os_sinh, (Less, Greater));
    /// assert_eq!(os_cosh, (Less, Greater));
    ///
    /// let (sinh, cosh, os_sinh, os_cosh) =
    ///     ComplexFloat::sinh_cosh_gaussian_rational_prec_round(x, 20, 5, Nearest, Nearest);
    /// assert_eq!(sinh.to_string(), "0.53550816-0.656i");
    /// assert_eq!(cosh.to_string(), "0.99712944-0.344i");
    /// assert_eq!(os_sinh, (Greater, Less));
    /// assert_eq!(os_cosh, (Greater, Greater));
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn sinh_cosh_gaussian_rational_prec_round(
        x: GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Self, (Ordering, Ordering), (Ordering, Ordering)) {
        sinh_cosh_gaussian_rational_helper(&x, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes the hyperbolic sine and cosine of a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational) together, rounding
    /// the parts of both results: the real part to `prec_re` bits with `rm_re`, and the imaginary
    /// part to `prec_im` bits with `rm_im`. The [`GaussianRational`] is taken by reference. Two
    /// pairs of [`Ordering`]s are also returned, the first for the hyperbolic sine and the second
    /// for the hyperbolic cosine, indicating whether the real and imaginary parts of the rounded
    /// values are less than, equal to, or greater than those of the exact values. Whenever a part
    /// of a result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// Each part of each result is rounded as described in the documentation of
    /// [`ComplexFloat::sinh_gaussian_rational_prec_round`] and
    /// [`ComplexFloat::cosh_gaussian_rational_prec_round`].
    ///
    /// The results are the same as those of [`ComplexFloat::sinh_gaussian_rational_prec_round`] and
    /// [`ComplexFloat::cosh_gaussian_rational_prec_round`], but the real functions that they have
    /// in common are only computed once.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::sinh_cosh_gaussian_rational_prec_ref`] instead.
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
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = GaussianRational::from_str("3/5-4i/7").unwrap();
    ///
    /// let (sinh, cosh, os_sinh, os_cosh) =
    ///     ComplexFloat::sinh_cosh_gaussian_rational_prec_round_ref(&x, 5, 20, Floor, Ceiling);
    /// assert_eq!(sinh.to_string(), "0.531-0.64113998i");
    /// assert_eq!(cosh.to_string(), "0.969-0.34432364i");
    /// assert_eq!(os_sinh, (Less, Greater));
    /// assert_eq!(os_cosh, (Less, Greater));
    ///
    /// let (sinh, cosh, os_sinh, os_cosh) =
    ///     ComplexFloat::sinh_cosh_gaussian_rational_prec_round_ref(
    ///         &x, 20, 5, Nearest, Nearest,
    ///     );
    /// assert_eq!(sinh.to_string(), "0.53550816-0.656i");
    /// assert_eq!(cosh.to_string(), "0.99712944-0.344i");
    /// assert_eq!(os_sinh, (Greater, Less));
    /// assert_eq!(os_cosh, (Greater, Greater));
    /// ```
    #[inline]
    pub fn sinh_cosh_gaussian_rational_prec_round_ref(
        x: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Self, (Ordering, Ordering), (Ordering, Ordering)) {
        sinh_cosh_gaussian_rational_helper(x, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes the hyperbolic sine and cosine of a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational) together, rounding
    /// the parts of both results: the real part to the nearest value with `prec_re` bits, and the
    /// imaginary part to the nearest value with `prec_im` bits. The [`GaussianRational`] is taken
    /// by value. Two pairs of [`Ordering`]s are also returned, the first for the hyperbolic sine
    /// and the second for the hyperbolic cosine, indicating whether the real and imaginary parts of
    /// the rounded values are less than, equal to, or greater than those of the exact values.
    /// Whenever a part of a result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part is equidistant from two values with the specified precision, the one with fewer 1s
    /// in its binary expansion is chosen. See [`RoundingMode`] for a description of the `Nearest`
    /// rounding mode.
    ///
    /// Each part of each result is rounded as described in the documentation of
    /// [`ComplexFloat::sinh_gaussian_rational_prec`] and
    /// [`ComplexFloat::cosh_gaussian_rational_prec`].
    ///
    /// See [`ComplexFloat::sinh_cosh_gaussian_rational_prec_round`] for overflow and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::sinh_cosh_gaussian_rational_prec_round`] instead.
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
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = GaussianRational::from_str("3/5-4i/7").unwrap();
    ///
    /// let (sinh, cosh, os_sinh, os_cosh) =
    ///     ComplexFloat::sinh_cosh_gaussian_rational_prec(x.clone(), 5, 20);
    /// assert_eq!(sinh.to_string(), "0.531-0.64113998i");
    /// assert_eq!(cosh.to_string(), "1.00-0.34432411i");
    /// assert_eq!(os_sinh, (Less, Greater));
    /// assert_eq!(os_cosh, (Greater, Less));
    ///
    /// let (sinh, cosh, os_sinh, os_cosh) =
    ///     ComplexFloat::sinh_cosh_gaussian_rational_prec(x, 20, 5);
    /// assert_eq!(sinh.to_string(), "0.53550816-0.656i");
    /// assert_eq!(cosh.to_string(), "0.99712944-0.344i");
    /// assert_eq!(os_sinh, (Greater, Less));
    /// assert_eq!(os_cosh, (Greater, Greater));
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn sinh_cosh_gaussian_rational_prec(
        x: GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Self, (Ordering, Ordering), (Ordering, Ordering)) {
        sinh_cosh_gaussian_rational_helper(&x, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes the hyperbolic sine and cosine of a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational) together, rounding
    /// the parts of both results: the real part to the nearest value with `prec_re` bits, and the
    /// imaginary part to the nearest value with `prec_im` bits. The [`GaussianRational`] is taken
    /// by reference. Two pairs of [`Ordering`]s are also returned, the first for the hyperbolic
    /// sine and the second for the hyperbolic cosine, indicating whether the real and imaginary
    /// parts of the rounded values are less than, equal to, or greater than those of the exact
    /// values. Whenever a part of a result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part is equidistant from two values with the specified precision, the one with fewer 1s
    /// in its binary expansion is chosen. See [`RoundingMode`] for a description of the `Nearest`
    /// rounding mode.
    ///
    /// Each part of each result is rounded as described in the documentation of
    /// [`ComplexFloat::sinh_gaussian_rational_prec`] and
    /// [`ComplexFloat::cosh_gaussian_rational_prec`].
    ///
    /// See [`ComplexFloat::sinh_cosh_gaussian_rational_prec_round`] for overflow and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::sinh_cosh_gaussian_rational_prec_round_ref`] instead.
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
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = GaussianRational::from_str("3/5-4i/7").unwrap();
    ///
    /// let (sinh, cosh, os_sinh, os_cosh) =
    ///     ComplexFloat::sinh_cosh_gaussian_rational_prec_ref(&x, 5, 20);
    /// assert_eq!(sinh.to_string(), "0.531-0.64113998i");
    /// assert_eq!(cosh.to_string(), "1.00-0.34432411i");
    /// assert_eq!(os_sinh, (Less, Greater));
    /// assert_eq!(os_cosh, (Greater, Less));
    ///
    /// let (sinh, cosh, os_sinh, os_cosh) =
    ///     ComplexFloat::sinh_cosh_gaussian_rational_prec_ref(&x, 20, 5);
    /// assert_eq!(sinh.to_string(), "0.53550816-0.656i");
    /// assert_eq!(cosh.to_string(), "0.99712944-0.344i");
    /// assert_eq!(os_sinh, (Greater, Less));
    /// assert_eq!(os_cosh, (Greater, Greater));
    /// ```
    #[inline]
    pub fn sinh_cosh_gaussian_rational_prec_ref(
        x: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Self, (Ordering, Ordering), (Ordering, Ordering)) {
        sinh_cosh_gaussian_rational_helper(x, (prec_re, prec_im), (Nearest, Nearest))
    }
}
