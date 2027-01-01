// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::complex_big_exponent_float::hyperbolic::sinh_cosh::*;
use crate::complex_float::arithmetic::square::square_prec_of;
use crate::complex_float::exponential::exp::clamped_real_part;
use crate::{ComplexFloat, Float};
use core::cmp::Ordering::{self, *};
use malachite_base::num::basic::traits::{Infinity, NaN, NegativeInfinity, NegativeZero, Zero};
use malachite_base::num::hyperbolic::traits::{SinhCosh, SinhCoshAssign};
use malachite_base::rounding_modes::RoundingMode::{self, *};

// A zero, infinity, or NaN as a `Float`.
fn special_float(x: &BigExponentFloat, is_negative: bool) -> Float {
    if x.is_nan() {
        Float::NAN
    } else {
        match (*x == 0u32, is_negative) {
            (true, false) => Float::ZERO,
            (true, true) => Float::NEGATIVE_ZERO,
            (false, false) => Float::INFINITY,
            (false, true) => Float::NEGATIVE_INFINITY,
        }
    }
}

// The parts of sinh(a + bi) and cosh(a + bi), correctly rounded. The parts that aren't needed are
// unspecified.
//
// If |a| is so large that it is clamped, all the parts overflow, as in the case of the exponential.
pub(crate) fn sinh_cosh_parts(
    a: &Float,
    b: &Float,
    precs: &SinhCoshPrecs,
    rms: SinhCoshParts<RoundingMode>,
) -> SinhCoshParts<(Float, Ordering)> {
    assert!(!precs.contains(&Some(0)));
    let is_finite = a.is_finite() && b.is_finite();
    let big_a = clamped_real_part(a);
    let big_b = BigExponentFloat::from(b);
    // The zero parts of the results are needed for their signs.
    let mut specials = if !is_finite || *a == 0u32 || *b == 0u32 {
        special_sinh_cosh(
            (&big_a, a.is_sign_negative()),
            (&big_b, b.is_sign_negative()),
        )
        .map(Some)
    } else {
        [const { None }; 4]
    };
    if !is_finite {
        return specials.map(|x| {
            let (x, is_negative) = x.unwrap();
            (special_float(&x, is_negative), Equal)
        });
    }
    let mut parts = unrounded_sinh_cosh(&big_a, &big_b, precs).into_iter();
    core::array::from_fn(|i| {
        let part = parts.next().unwrap();
        if let Some((zero, is_negative)) = specials[i].take()
            && zero == 0u32
        {
            (special_float(&zero, is_negative), Equal)
        } else {
            precs[i].map_or((Float::NAN, Equal), |prec| {
                Float::from_big_exponent_float_prec_round(part, prec, rms[i])
            })
        }
    })
}

fn sinh_cosh_helper(
    x: &ComplexFloat,
    (prec_re, prec_im): (u64, u64),
    (rm_re, rm_im): (RoundingMode, RoundingMode),
) -> (
    ComplexFloat,
    ComplexFloat,
    (Ordering, Ordering),
    (Ordering, Ordering),
) {
    let [(sinh_re, o_sinh_re), (sinh_im, o_sinh_im), (cosh_re, o_cosh_re), (cosh_im, o_cosh_im)] =
        sinh_cosh_parts(
            &x.real,
            &x.imaginary,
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
    /// Computes the hyperbolic sine and cosine of a [`ComplexFloat`] together, rounding the parts
    /// of both results: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`. The [`ComplexFloat`] is taken by value. Two pairs of
    /// [`Ordering`]s are also returned, the first for the hyperbolic sine and the second for the
    /// hyperbolic cosine, indicating whether the real and imaginary parts of the rounded values are
    /// less than, equal to, or greater than those of the exact values. Whenever a part of a result
    /// is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// Each part of each result is rounded as described in the documentation of
    /// [`ComplexFloat::sinh_prec_round`] and [`ComplexFloat::cosh_prec_round`].
    ///
    /// The results are the same as those of [`ComplexFloat::sinh_prec_round`] and
    /// [`ComplexFloat::cosh_prec_round`], but the real functions that they have in common are only
    /// computed once. See those functions for the special cases, overflow, and underflow.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::sinh_cosh_prec`] instead. If you want both parts to have the precision of
    /// the most precise part of the input, consider using [`ComplexFloat::sinh_cosh_round`]
    /// instead. If both of these things are true, consider using [`sinh_cosh`](SinhCosh::sinh_cosh)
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
    /// let (sinh, cosh, os_sinh, os_cosh) = x.clone().sinh_cosh_prec_round(5, 20, Floor, Ceiling);
    /// assert_eq!(sinh.to_string(), "-0.312-0.43381453i");
    /// assert_eq!(cosh.to_string(), "-0.969-0.13947678i");
    /// assert_eq!(os_sinh, (Less, Greater));
    /// assert_eq!(os_cosh, (Less, Greater));
    ///
    /// let (sinh, cosh, os_sinh, os_cosh) = x.sinh_cosh_prec_round(20, 5, Nearest, Nearest);
    /// assert_eq!(sinh.to_string(), "-0.30957079-0.438i");
    /// assert_eq!(cosh.to_string(), "-0.96285629-0.141i");
    /// assert_eq!(os_sinh, (Less, Less));
    /// assert_eq!(os_cosh, (Greater, Less));
    /// ```
    #[inline]
    pub fn sinh_cosh_prec_round(
        self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Self, (Ordering, Ordering), (Ordering, Ordering)) {
        sinh_cosh_helper(&self, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes the hyperbolic sine and cosine of a [`ComplexFloat`] together, rounding the parts
    /// of both results: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`. The [`ComplexFloat`] is taken by reference. Two pairs of
    /// [`Ordering`]s are also returned, the first for the hyperbolic sine and the second for the
    /// hyperbolic cosine, indicating whether the real and imaginary parts of the rounded values are
    /// less than, equal to, or greater than those of the exact values. Whenever a part of a result
    /// is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// Each part of each result is rounded as described in the documentation of
    /// [`ComplexFloat::sinh_prec_round`] and [`ComplexFloat::cosh_prec_round`].
    ///
    /// The results are the same as those of [`ComplexFloat::sinh_prec_round`] and
    /// [`ComplexFloat::cosh_prec_round`], but the real functions that they have in common are only
    /// computed once. See those functions for the special cases, overflow, and underflow.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::sinh_cosh_prec_ref`] instead. If you want both parts to have the precision
    /// of the most precise part of the input, consider using [`ComplexFloat::sinh_cosh_round_ref`]
    /// instead. If both of these things are true, consider using [`sinh_cosh`](SinhCosh::sinh_cosh)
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
    /// let (sinh, cosh, os_sinh, os_cosh) = x.sinh_cosh_prec_round_ref(5, 20, Floor, Ceiling);
    /// assert_eq!(sinh.to_string(), "-0.312-0.43381453i");
    /// assert_eq!(cosh.to_string(), "-0.969-0.13947678i");
    /// assert_eq!(os_sinh, (Less, Greater));
    /// assert_eq!(os_cosh, (Less, Greater));
    ///
    /// let (sinh, cosh, os_sinh, os_cosh) = x.sinh_cosh_prec_round_ref(20, 5, Nearest, Nearest);
    /// assert_eq!(sinh.to_string(), "-0.30957079-0.438i");
    /// assert_eq!(cosh.to_string(), "-0.96285629-0.141i");
    /// assert_eq!(os_sinh, (Less, Less));
    /// assert_eq!(os_cosh, (Greater, Less));
    /// ```
    #[inline]
    pub fn sinh_cosh_prec_round_ref(
        &self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Self, (Ordering, Ordering), (Ordering, Ordering)) {
        sinh_cosh_helper(self, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Replaces a [`ComplexFloat`] with its hyperbolic sine, and writes its hyperbolic cosine to
    /// `cosh`, rounding the parts of both results: the real part to `prec_re` bits with `rm_re`,
    /// and the imaginary part to `prec_im` bits with `rm_im`. Two pairs of [`Ordering`]s are
    /// returned, the first for the hyperbolic sine and the second for the hyperbolic cosine,
    /// indicating whether the real and imaginary parts of the rounded values are less than, equal
    /// to, or greater than those of the exact values. Whenever a part of a result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// Each part of each result is rounded as described in the documentation of
    /// [`ComplexFloat::sinh_prec_round`] and [`ComplexFloat::cosh_prec_round`].
    ///
    /// See [`ComplexFloat::sinh_cosh_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::sinh_cosh_prec_assign`] instead. If you want both parts to have the
    /// precision of the most precise part of the input, consider using
    /// [`ComplexFloat::sinh_cosh_round_assign`] instead. If both of these things are true, consider
    /// using [`sinh_cosh_assign`](SinhCoshAssign::sinh_cosh_assign) instead.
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
    /// let mut cosh = ComplexFloat::NAN;
    /// let (os_sinh, os_cosh) = x.sinh_cosh_prec_round_assign(&mut cosh, 5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "-0.312-0.43381453i");
    /// assert_eq!(cosh.to_string(), "-0.969-0.13947678i");
    /// assert_eq!(os_sinh, (Less, Greater));
    /// assert_eq!(os_cosh, (Less, Greater));
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let mut cosh = ComplexFloat::NAN;
    /// let (os_sinh, os_cosh) = x.sinh_cosh_prec_round_assign(&mut cosh, 20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "-0.30957079-0.438i");
    /// assert_eq!(cosh.to_string(), "-0.96285629-0.141i");
    /// assert_eq!(os_sinh, (Less, Less));
    /// assert_eq!(os_cosh, (Greater, Less));
    /// ```
    #[inline]
    pub fn sinh_cosh_prec_round_assign(
        &mut self,
        cosh: &mut Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> ((Ordering, Ordering), (Ordering, Ordering)) {
        let (sinh, new_cosh, os_sinh, os_cosh) =
            sinh_cosh_helper(self, (prec_re, prec_im), (rm_re, rm_im));
        *self = sinh;
        *cosh = new_cosh;
        (os_sinh, os_cosh)
    }

    /// Computes the hyperbolic sine and cosine of a [`ComplexFloat`] together, rounding the parts
    /// of both results: the real part to the nearest value with `prec_re` bits, and the imaginary
    /// part to the nearest value with `prec_im` bits. The [`ComplexFloat`] is taken by value. Two
    /// pairs of [`Ordering`]s are also returned, the first for the hyperbolic sine and the second
    /// for the hyperbolic cosine, indicating whether the real and imaginary parts of the rounded
    /// values are less than, equal to, or greater than those of the exact values. Whenever a part
    /// of a result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part is equidistant from two values with the specified precision, the one with fewer 1s
    /// in its binary expansion is chosen. See [`RoundingMode`] for a description of the `Nearest`
    /// rounding mode.
    ///
    /// Each part of each result is rounded as described in the documentation of
    /// [`ComplexFloat::sinh_prec`] and [`ComplexFloat::cosh_prec`].
    ///
    /// See [`ComplexFloat::sinh_cosh_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::sinh_cosh_prec_round`] instead. If you want both parts to have the precision
    /// of the most precise part of the input, consider using [`sinh_cosh`](SinhCosh::sinh_cosh)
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
    /// let (sinh, cosh, os_sinh, os_cosh) = x.clone().sinh_cosh_prec(5, 20);
    /// assert_eq!(sinh.to_string(), "-0.312-0.43381453i");
    /// assert_eq!(cosh.to_string(), "-0.969-0.13947701i");
    /// assert_eq!(os_sinh, (Less, Greater));
    /// assert_eq!(os_cosh, (Less, Less));
    ///
    /// let (sinh, cosh, os_sinh, os_cosh) = x.sinh_cosh_prec(20, 5);
    /// assert_eq!(sinh.to_string(), "-0.30957079-0.438i");
    /// assert_eq!(cosh.to_string(), "-0.96285629-0.141i");
    /// assert_eq!(os_sinh, (Less, Less));
    /// assert_eq!(os_cosh, (Greater, Less));
    /// ```
    #[inline]
    pub fn sinh_cosh_prec(
        self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Self, (Ordering, Ordering), (Ordering, Ordering)) {
        sinh_cosh_helper(&self, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes the hyperbolic sine and cosine of a [`ComplexFloat`] together, rounding the parts
    /// of both results: the real part to the nearest value with `prec_re` bits, and the imaginary
    /// part to the nearest value with `prec_im` bits. The [`ComplexFloat`] is taken by reference.
    /// Two pairs of [`Ordering`]s are also returned, the first for the hyperbolic sine and the
    /// second for the hyperbolic cosine, indicating whether the real and imaginary parts of the
    /// rounded values are less than, equal to, or greater than those of the exact values. Whenever
    /// a part of a result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part is equidistant from two values with the specified precision, the one with fewer 1s
    /// in its binary expansion is chosen. See [`RoundingMode`] for a description of the `Nearest`
    /// rounding mode.
    ///
    /// Each part of each result is rounded as described in the documentation of
    /// [`ComplexFloat::sinh_prec`] and [`ComplexFloat::cosh_prec`].
    ///
    /// See [`ComplexFloat::sinh_cosh_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::sinh_cosh_prec_round_ref`] instead. If you want both parts to have the
    /// precision of the most precise part of the input, consider using
    /// [`sinh_cosh`](SinhCosh::sinh_cosh) instead.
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
    /// let (sinh, cosh, os_sinh, os_cosh) = x.sinh_cosh_prec_ref(5, 20);
    /// assert_eq!(sinh.to_string(), "-0.312-0.43381453i");
    /// assert_eq!(cosh.to_string(), "-0.969-0.13947701i");
    /// assert_eq!(os_sinh, (Less, Greater));
    /// assert_eq!(os_cosh, (Less, Less));
    ///
    /// let (sinh, cosh, os_sinh, os_cosh) = x.sinh_cosh_prec_ref(20, 5);
    /// assert_eq!(sinh.to_string(), "-0.30957079-0.438i");
    /// assert_eq!(cosh.to_string(), "-0.96285629-0.141i");
    /// assert_eq!(os_sinh, (Less, Less));
    /// assert_eq!(os_cosh, (Greater, Less));
    /// ```
    #[inline]
    pub fn sinh_cosh_prec_ref(
        &self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Self, (Ordering, Ordering), (Ordering, Ordering)) {
        sinh_cosh_helper(self, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Replaces a [`ComplexFloat`] with its hyperbolic sine, and writes its hyperbolic cosine to
    /// `cosh`, rounding the parts of both results: the real part to the nearest value with
    /// `prec_re` bits, and the imaginary part to the nearest value with `prec_im` bits. Two pairs
    /// of [`Ordering`]s are returned, the first for the hyperbolic sine and the second for the
    /// hyperbolic cosine, indicating whether the real and imaginary parts of the rounded values are
    /// less than, equal to, or greater than those of the exact values. Whenever a part of a result
    /// is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part is equidistant from two values with the specified precision, the one with fewer 1s
    /// in its binary expansion is chosen. See [`RoundingMode`] for a description of the `Nearest`
    /// rounding mode.
    ///
    /// Each part of each result is rounded as described in the documentation of
    /// [`ComplexFloat::sinh_prec`] and [`ComplexFloat::cosh_prec`].
    ///
    /// See [`ComplexFloat::sinh_cosh_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::sinh_cosh_prec_round_assign`] instead. If you want both parts to have the
    /// precision of the most precise part of the input, consider using
    /// [`sinh_cosh_assign`](SinhCoshAssign::sinh_cosh_assign) instead.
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
    /// let mut cosh = ComplexFloat::NAN;
    /// let (os_sinh, os_cosh) = x.sinh_cosh_prec_assign(&mut cosh, 5, 20);
    /// assert_eq!(x.to_string(), "-0.312-0.43381453i");
    /// assert_eq!(cosh.to_string(), "-0.969-0.13947701i");
    /// assert_eq!(os_sinh, (Less, Greater));
    /// assert_eq!(os_cosh, (Less, Less));
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let mut cosh = ComplexFloat::NAN;
    /// let (os_sinh, os_cosh) = x.sinh_cosh_prec_assign(&mut cosh, 20, 5);
    /// assert_eq!(x.to_string(), "-0.30957079-0.438i");
    /// assert_eq!(cosh.to_string(), "-0.96285629-0.141i");
    /// assert_eq!(os_sinh, (Less, Less));
    /// assert_eq!(os_cosh, (Greater, Less));
    /// ```
    #[inline]
    pub fn sinh_cosh_prec_assign(
        &mut self,
        cosh: &mut Self,
        prec_re: u64,
        prec_im: u64,
    ) -> ((Ordering, Ordering), (Ordering, Ordering)) {
        let (sinh, new_cosh, os_sinh, os_cosh) =
            sinh_cosh_helper(self, (prec_re, prec_im), (Nearest, Nearest));
        *self = sinh;
        *cosh = new_cosh;
        (os_sinh, os_cosh)
    }

    /// Computes the hyperbolic sine and cosine of a [`ComplexFloat`] together, rounding the parts
    /// of both results: the real part with `rm_re` and the imaginary part with `rm_im`. The
    /// [`ComplexFloat`] is taken by value. Two pairs of [`Ordering`]s are also returned, the first
    /// for the hyperbolic sine and the second for the hyperbolic cosine, indicating whether the
    /// real and imaginary parts of the rounded values are less than, equal to, or greater than
    /// those of the exact values. Whenever a part of a result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// The precision of all the parts of the results is the maximum of the precisions of the parts
    /// of the input. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// Each part of each result is rounded as described in the documentation of
    /// [`ComplexFloat::sinh_round`] and [`ComplexFloat::cosh_round`].
    ///
    /// See [`ComplexFloat::sinh_cosh_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::sinh_cosh_prec_round`] instead. If you know you'll be using `Nearest` for
    /// both parts, consider using [`sinh_cosh`](SinhCosh::sinh_cosh) instead.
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
    /// let (sinh, cosh, os_sinh, os_cosh) = x.clone().sinh_cosh_round(Floor, Ceiling);
    /// assert_eq!(sinh.to_string(), "-0.3095706366-0.4338145852i");
    /// assert_eq!(cosh.to_string(), "-0.9628565311-0.1394769121i");
    /// assert_eq!(os_sinh, (Less, Greater));
    /// assert_eq!(os_cosh, (Less, Greater));
    ///
    /// let (sinh, cosh, os_sinh, os_cosh) = x.sinh_cosh_round(Nearest, Nearest);
    /// assert_eq!(sinh.to_string(), "-0.3095706329-0.4338145852i");
    /// assert_eq!(cosh.to_string(), "-0.9628565237-0.1394769140i");
    /// assert_eq!(os_sinh, (Greater, Greater));
    /// assert_eq!(os_cosh, (Greater, Less));
    /// ```
    #[inline]
    pub fn sinh_cosh_round(
        self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Self, (Ordering, Ordering), (Ordering, Ordering)) {
        let prec = square_prec_of(&self);
        sinh_cosh_helper(&self, (prec, prec), (rm_re, rm_im))
    }

    /// Computes the hyperbolic sine and cosine of a [`ComplexFloat`] together, rounding the parts
    /// of both results: the real part with `rm_re` and the imaginary part with `rm_im`. The
    /// [`ComplexFloat`] is taken by reference. Two pairs of [`Ordering`]s are also returned, the
    /// first for the hyperbolic sine and the second for the hyperbolic cosine, indicating whether
    /// the real and imaginary parts of the rounded values are less than, equal to, or greater than
    /// those of the exact values. Whenever a part of a result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// The precision of all the parts of the results is the maximum of the precisions of the parts
    /// of the input. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// Each part of each result is rounded as described in the documentation of
    /// [`ComplexFloat::sinh_round`] and [`ComplexFloat::cosh_round`].
    ///
    /// See [`ComplexFloat::sinh_cosh_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::sinh_cosh_prec_round_ref`] instead. If you know you'll be using `Nearest`
    /// for both parts, consider using [`sinh_cosh`](SinhCosh::sinh_cosh) instead.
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
    /// let (sinh, cosh, os_sinh, os_cosh) = x.sinh_cosh_round_ref(Floor, Ceiling);
    /// assert_eq!(sinh.to_string(), "-0.3095706366-0.4338145852i");
    /// assert_eq!(cosh.to_string(), "-0.9628565311-0.1394769121i");
    /// assert_eq!(os_sinh, (Less, Greater));
    /// assert_eq!(os_cosh, (Less, Greater));
    ///
    /// let (sinh, cosh, os_sinh, os_cosh) = x.sinh_cosh_round_ref(Nearest, Nearest);
    /// assert_eq!(sinh.to_string(), "-0.3095706329-0.4338145852i");
    /// assert_eq!(cosh.to_string(), "-0.9628565237-0.1394769140i");
    /// assert_eq!(os_sinh, (Greater, Greater));
    /// assert_eq!(os_cosh, (Greater, Less));
    /// ```
    #[inline]
    pub fn sinh_cosh_round_ref(
        &self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Self, (Ordering, Ordering), (Ordering, Ordering)) {
        let prec = square_prec_of(self);
        sinh_cosh_helper(self, (prec, prec), (rm_re, rm_im))
    }

    /// Replaces a [`ComplexFloat`] with its hyperbolic sine, and writes its hyperbolic cosine to
    /// `cosh`, rounding the parts of both results: the real part with `rm_re` and the imaginary
    /// part with `rm_im`. Two pairs of [`Ordering`]s are returned, the first for the hyperbolic
    /// sine and the second for the hyperbolic cosine, indicating whether the real and imaginary
    /// parts of the rounded values are less than, equal to, or greater than those of the exact
    /// values. Whenever a part of a result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// The precision of all the parts of the results is the maximum of the precisions of the parts
    /// of the input. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// Each part of each result is rounded as described in the documentation of
    /// [`ComplexFloat::sinh_round`] and [`ComplexFloat::cosh_round`].
    ///
    /// See [`ComplexFloat::sinh_cosh_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::sinh_cosh_prec_round_assign`] instead. If you know you'll be using `Nearest`
    /// for both parts, consider using [`sinh_cosh_assign`](SinhCoshAssign::sinh_cosh_assign)
    /// instead.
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
    /// let mut cosh = ComplexFloat::NAN;
    /// let (os_sinh, os_cosh) = x.sinh_cosh_round_assign(&mut cosh, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "-0.3095706366-0.4338145852i");
    /// assert_eq!(cosh.to_string(), "-0.9628565311-0.1394769121i");
    /// assert_eq!(os_sinh, (Less, Greater));
    /// assert_eq!(os_cosh, (Less, Greater));
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let mut cosh = ComplexFloat::NAN;
    /// let (os_sinh, os_cosh) = x.sinh_cosh_round_assign(&mut cosh, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "-0.3095706329-0.4338145852i");
    /// assert_eq!(cosh.to_string(), "-0.9628565237-0.1394769140i");
    /// assert_eq!(os_sinh, (Greater, Greater));
    /// assert_eq!(os_cosh, (Greater, Less));
    /// ```
    #[inline]
    pub fn sinh_cosh_round_assign(
        &mut self,
        cosh: &mut Self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> ((Ordering, Ordering), (Ordering, Ordering)) {
        let prec = square_prec_of(self);
        let (sinh, new_cosh, os_sinh, os_cosh) =
            sinh_cosh_helper(self, (prec, prec), (rm_re, rm_im));
        *self = sinh;
        *cosh = new_cosh;
        (os_sinh, os_cosh)
    }
}

impl SinhCosh for ComplexFloat {
    type Output = Self;

    /// Computes the hyperbolic sine and cosine of a [`ComplexFloat`] together, rounding all the
    /// parts of the results to the nearest values. The [`ComplexFloat`] is taken by value.
    ///
    /// The precision of all the parts of the results is the maximum of the precisions of the parts
    /// of the input. If a part is equidistant from two [`Float`](crate::Float)s with that
    /// precision, the one with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for
    /// a description of the `Nearest` rounding mode.
    ///
    /// Each part of each result is rounded as described in the documentation of
    /// [`ComplexFloat::sinh_prec_round`] and [`ComplexFloat::cosh_prec_round`].
    ///
    /// See [`ComplexFloat::sinh_cosh_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::sinh_cosh_round`]
    /// instead. If you want to specify the output precisions, consider using
    /// [`ComplexFloat::sinh_cosh_prec`]. If you want both of these things, consider using
    /// [`ComplexFloat::sinh_cosh_prec_round`].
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
    /// use malachite_base::num::hyperbolic::traits::SinhCosh;
    /// use malachite_float::ComplexFloat;
    ///
    /// let (sinh, cosh) = ComplexFloat::from_str("0.33333333-2.7182818i")
    ///     .unwrap()
    ///     .sinh_cosh();
    /// assert_eq!(sinh.to_string(), "-0.3095706329-0.4338145852i");
    /// assert_eq!(cosh.to_string(), "-0.9628565237-0.1394769140i");
    ///
    /// let (sinh, cosh) = ComplexFloat::from_str("1.000i").unwrap().sinh_cosh();
    /// assert_eq!(sinh.to_string(), "1.0i");
    /// assert_eq!(cosh.to_string(), "0.50");
    ///
    /// let (sinh, cosh) = ComplexFloat::from_str("Infinity+1.0i").unwrap().sinh_cosh();
    /// assert_eq!(sinh.to_string(), "Infinity+Infinity*i");
    /// assert_eq!(cosh.to_string(), "Infinity+Infinity*i");
    /// ```
    #[inline]
    fn sinh_cosh(self) -> (Self, Self) {
        let (sinh, cosh, _, _) = self.sinh_cosh_round(Nearest, Nearest);
        (sinh, cosh)
    }
}

impl SinhCosh for &ComplexFloat {
    type Output = ComplexFloat;

    /// Computes the hyperbolic sine and cosine of a [`ComplexFloat`] together, rounding all the
    /// parts of the results to the nearest values. The [`ComplexFloat`] is taken by reference.
    ///
    /// The precision of all the parts of the results is the maximum of the precisions of the parts
    /// of the input. If a part is equidistant from two [`Float`](crate::Float)s with that
    /// precision, the one with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for
    /// a description of the `Nearest` rounding mode.
    ///
    /// Each part of each result is rounded as described in the documentation of
    /// [`ComplexFloat::sinh_prec_round`] and [`ComplexFloat::cosh_prec_round`].
    ///
    /// See [`ComplexFloat::sinh_cosh_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::sinh_cosh_round`]
    /// instead. If you want to specify the output precisions, consider using
    /// [`ComplexFloat::sinh_cosh_prec`]. If you want both of these things, consider using
    /// [`ComplexFloat::sinh_cosh_prec_round`].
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
    /// use malachite_base::num::hyperbolic::traits::SinhCosh;
    /// use malachite_float::ComplexFloat;
    ///
    /// let (sinh, cosh) = (&ComplexFloat::from_str("0.33333333-2.7182818i").unwrap()).sinh_cosh();
    /// assert_eq!(sinh.to_string(), "-0.3095706329-0.4338145852i");
    /// assert_eq!(cosh.to_string(), "-0.9628565237-0.1394769140i");
    ///
    /// let (sinh, cosh) = (&ComplexFloat::from_str("1.000i").unwrap()).sinh_cosh();
    /// assert_eq!(sinh.to_string(), "1.0i");
    /// assert_eq!(cosh.to_string(), "0.50");
    ///
    /// let (sinh, cosh) = (&ComplexFloat::from_str("Infinity+1.0i").unwrap()).sinh_cosh();
    /// assert_eq!(sinh.to_string(), "Infinity+Infinity*i");
    /// assert_eq!(cosh.to_string(), "Infinity+Infinity*i");
    /// ```
    #[inline]
    fn sinh_cosh(self) -> (ComplexFloat, ComplexFloat) {
        let (sinh, cosh, _, _) = self.sinh_cosh_round_ref(Nearest, Nearest);
        (sinh, cosh)
    }
}

impl SinhCoshAssign for ComplexFloat {
    /// Replaces a [`ComplexFloat`] with its hyperbolic sine, and writes its hyperbolic cosine to
    /// `cosh`, rounding all the parts to the nearest values.
    ///
    /// The precision of all the parts of the results is the maximum of the precisions of the parts
    /// of the input. If a part is equidistant from two [`Float`](crate::Float)s with that
    /// precision, the one with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for
    /// a description of the `Nearest` rounding mode.
    ///
    /// Each part of each result is rounded as described in the documentation of
    /// [`ComplexFloat::sinh_prec_round`] and [`ComplexFloat::cosh_prec_round`].
    ///
    /// See [`ComplexFloat::sinh_cosh_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::sinh_cosh_round_assign`] instead. If you want to specify the output
    /// precisions, consider using [`ComplexFloat::sinh_cosh_prec_assign`]. If you want both of
    /// these things, consider using [`ComplexFloat::sinh_cosh_prec_round_assign`].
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
    /// use malachite_base::num::hyperbolic::traits::SinhCoshAssign;
    /// use malachite_float::ComplexFloat;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let mut cosh = ComplexFloat::NAN;
    /// x.sinh_cosh_assign(&mut cosh);
    /// assert_eq!(x.to_string(), "-0.3095706329-0.4338145852i");
    /// assert_eq!(cosh.to_string(), "-0.9628565237-0.1394769140i");
    /// ```
    #[inline]
    fn sinh_cosh_assign(&mut self, cosh: &mut Self) {
        self.sinh_cosh_round_assign(cosh, Nearest, Nearest);
    }
}
