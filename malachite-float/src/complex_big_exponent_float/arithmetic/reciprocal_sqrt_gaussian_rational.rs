// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::arithmetic::sqrt::{SqrtPart, sqrt_from_approximations};
use crate::complex_big_exponent_float::rounding::working_prec;
use core::cmp::Ordering::{self, *};
use core::cmp::max;
use malachite_base::num::arithmetic::traits::{Abs, AbsSquared, NegAssign, Square};
use malachite_base::num::basic::traits::NaN;
use malachite_base::num::comparison::traits::OrdProduct;
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_q::Rational;
use malachite_q::gaussian_rational::GaussianRational;

// This is `unrounded_reciprocal_sqrt` for a nonzero `GaussianRational`, including the sign of the
// imaginary part.
pub(crate) fn unrounded_reciprocal_sqrt_rational(
    x: &GaussianRational,
    (prec_re, prec_im): (u64, u64),
) -> ComplexBigExponentFloat {
    let (a, b) = (x.real(), x.imaginary());
    let w = working_prec(max(prec_re, prec_im));
    let abs = BigExponentFloat::hypot_rational_prec_ref_ref(&a, &b, w).0;
    let approx_a = BigExponentFloat::from_rational_prec_ref(&a, w).0;
    let approx_b = BigExponentFloat::from_rational_prec_ref(&b, w).0;
    let precs = (prec_re, prec_im);
    let mut z = sqrt_from_approximations(&abs, &approx_a, &approx_b, precs, true, |t, part| {
        // T(T - 2|a|) is compared with b^2, or T(T + 2|a|) is, where T = 2|x|^2t^2.
        let t = (Rational::exact_from(t).square() * x.abs_squared()) << 1u32;
        let mut two_a = (&a).abs() << 1u32;
        if part == SqrtPart::Larger {
            two_a.neg_assign();
        }
        Rational::cmp_product(&(&t + two_a), &t, &(&b).square())
    });
    if b >= 0u32 {
        z.imaginary.neg_assign();
    }
    z
}

fn reciprocal_sqrt_gaussian_rational_helper(
    x: &GaussianRational,
    (prec_re, prec_im): (u64, u64),
    (rm_re, rm_im): (RoundingMode, RoundingMode),
) -> (ComplexBigExponentFloat, Ordering, Ordering) {
    assert_ne!(prec_re, 0);
    assert_ne!(prec_im, 0);
    if *x == 0u32 {
        return (ComplexBigExponentFloat::NAN, Equal, Equal);
    }
    unrounded_reciprocal_sqrt_rational(x, (prec_re, prec_im))
        .round_to_prec_round(prec_re, prec_im, rm_re, rm_im)
}

impl ComplexBigExponentFloat {
    /// Computes the reciprocal of the principal square root of a [`GaussianRational`], rounding
    /// each part of the result: the real part to `prec_re` bits with `rm_re`, and the imaginary
    /// part to `prec_im` bits with `rm_im`, and returning the result as a
    /// [`ComplexBigExponentFloat`]. The [`GaussianRational`] is taken by value. Two [`Ordering`]s
    /// are also returned, indicating whether the real and imaginary parts of the rounded result are
    /// less than, equal to, or greater than those of the exact result.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = 1/\sqrt x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(1/\sqrt x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed
    ///   to be 0.
    /// - If $\Re(1/\sqrt x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(1/\sqrt x)|\rfloor-p_r+1}$.
    /// - If $\Re(1/\sqrt x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re(1/\sqrt x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(1/\sqrt x)$, $p_i$, and $m_i$ in place of
    ///   $\Re(1/\sqrt x)$, $p_r$, and $m_r$.
    ///
    /// The [`GaussianRational`] is not rounded first, so each part of the result is rounded only
    /// once. See [`ComplexBigExponentFloat::reciprocal_sqrt_prec_round`] for a description of the
    /// parts. A [`GaussianRational`] has no negative zeros, so that the results for negative
    /// numbers are negative multiples of $i$, and the result for zero is $\infty$.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::reciprocal_sqrt_gaussian_rational_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(k) = O(k \log k \log\log k)$
    ///
    /// $M(k) = O(k \log k)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $k$ is the sum of `max(prec_re, prec_im)`
    /// and the maximum of the numbers of significant bits of the numerators and the denominator of
    /// `x`.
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
    /// // (1/5 - 2i/5)^2 = -3/25 - 4i/25, and 1 / (1/5 - 2i/5) = 1 + 2i
    /// let x = GaussianRational::from_str("-3/25-4i/25").unwrap();
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::reciprocal_sqrt_gaussian_rational_prec_round(
    ///     x, 1, 1, Exact, Exact,
    /// );
    /// assert_eq!(z.to_string(), "1.0+2.0i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Equal);
    ///
    /// let x = GaussianRational::from_str("3/5-4i/7").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::reciprocal_sqrt_gaussian_rational_prec_round(
    ///     x.clone(),
    ///     5,
    ///     20,
    ///     Floor,
    ///     Ceiling,
    /// );
    /// assert_eq!(z.to_string(), "1.0+0.4080057i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::reciprocal_sqrt_gaussian_rational_prec_round(
    ///     x, 20, 5, Nearest, Nearest,
    /// );
    /// assert_eq!(z.to_string(), "1.0200138+0.406i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn reciprocal_sqrt_gaussian_rational_prec_round(
        x: GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        reciprocal_sqrt_gaussian_rational_helper(&x, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes the reciprocal of the principal square root of a [`GaussianRational`], rounding
    /// each part of the result: the real part to `prec_re` bits with `rm_re`, and the imaginary
    /// part to `prec_im` bits with `rm_im`, and returning the result as a
    /// [`ComplexBigExponentFloat`]. The [`GaussianRational`] is taken by reference. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded result are less than, equal to, or greater than those of the exact result.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = 1/\sqrt x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(1/\sqrt x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed
    ///   to be 0.
    /// - If $\Re(1/\sqrt x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(1/\sqrt x)|\rfloor-p_r+1}$.
    /// - If $\Re(1/\sqrt x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re(1/\sqrt x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(1/\sqrt x)$, $p_i$, and $m_i$ in place of
    ///   $\Re(1/\sqrt x)$, $p_r$, and $m_r$.
    ///
    /// The [`GaussianRational`] is not rounded first, so each part of the result is rounded only
    /// once. See [`ComplexBigExponentFloat::reciprocal_sqrt_prec_round`] for a description of the
    /// parts. A [`GaussianRational`] has no negative zeros, so that the results for negative
    /// numbers are negative multiples of $i$, and the result for zero is $\infty$.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::reciprocal_sqrt_gaussian_rational_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(k) = O(k \log k \log\log k)$
    ///
    /// $M(k) = O(k \log k)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $k$ is the sum of `max(prec_re, prec_im)`
    /// and the maximum of the numbers of significant bits of the numerators and the denominator of
    /// `x`.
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
    /// // (1/5 - 2i/5)^2 = -3/25 - 4i/25, and 1 / (1/5 - 2i/5) = 1 + 2i
    /// let x = GaussianRational::from_str("-3/25-4i/25").unwrap();
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::reciprocal_sqrt_gaussian_rational_prec_round_ref(
    ///         &x, 1, 1, Exact, Exact,
    ///     );
    /// assert_eq!(z.to_string(), "1.0+2.0i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Equal);
    ///
    /// let x = GaussianRational::from_str("3/5-4i/7").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::reciprocal_sqrt_gaussian_rational_prec_round_ref(
    ///         &x, 5, 20, Floor, Ceiling,
    ///     );
    /// assert_eq!(z.to_string(), "1.0+0.4080057i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::reciprocal_sqrt_gaussian_rational_prec_round_ref(
    ///         &x, 20, 5, Nearest, Nearest,
    ///     );
    /// assert_eq!(z.to_string(), "1.0200138+0.406i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn reciprocal_sqrt_gaussian_rational_prec_round_ref(
        x: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        reciprocal_sqrt_gaussian_rational_helper(x, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes the reciprocal of the principal square root of a [`GaussianRational`], rounding the
    /// real part of the result to the nearest value with `prec_re` bits, and the imaginary part to
    /// the nearest value with `prec_im` bits, and returning the result as a
    /// [`ComplexBigExponentFloat`]. The [`GaussianRational`] is taken by value. Two [`Ordering`]s
    /// are also returned, indicating whether the real and imaginary parts of the rounded result are
    /// less than, equal to, or greater than those of the exact result.
    ///
    /// $$
    /// f(x,p_r,p_i) = 1/\sqrt x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(1/\sqrt x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed
    ///   to be 0.
    /// - If $\Re(1/\sqrt x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(1/\sqrt x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(1/\sqrt x)$ and $p_i$ in place of
    ///   $\Re(1/\sqrt x)$ and $p_r$.
    ///
    /// The [`GaussianRational`] is not rounded first, so each part of the result is rounded only
    /// once. See [`ComplexBigExponentFloat::reciprocal_sqrt_prec_round`] for a description of the
    /// parts. A [`GaussianRational`] has no negative zeros, so that the results for negative
    /// numbers are negative multiples of $i$, and the result for zero is $\infty$.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::reciprocal_sqrt_gaussian_rational_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(k) = O(k \log k \log\log k)$
    ///
    /// $M(k) = O(k \log k)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $k$ is the sum of `max(prec_re, prec_im)`
    /// and the maximum of the numbers of significant bits of the numerators and the denominator of
    /// `x`.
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
    /// // (1/5 - 2i/5)^2 = -3/25 - 4i/25, and 1 / (1/5 - 2i/5) = 1 + 2i
    /// let x = GaussianRational::from_str("-3/25-4i/25").unwrap();
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::reciprocal_sqrt_gaussian_rational_prec(x, 1, 1);
    /// assert_eq!(z.to_string(), "1.0+2.0i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Equal);
    ///
    /// let x = GaussianRational::from_str("3/5-4i/7").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::reciprocal_sqrt_gaussian_rational_prec(x.clone(), 5, 20);
    /// assert_eq!(z.to_string(), "1.0+0.4080057i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::reciprocal_sqrt_gaussian_rational_prec(x, 20, 5);
    /// assert_eq!(z.to_string(), "1.0200138+0.406i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn reciprocal_sqrt_gaussian_rational_prec(
        x: GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        reciprocal_sqrt_gaussian_rational_helper(&x, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes the reciprocal of the principal square root of a [`GaussianRational`], rounding the
    /// real part of the result to the nearest value with `prec_re` bits, and the imaginary part to
    /// the nearest value with `prec_im` bits, and returning the result as a
    /// [`ComplexBigExponentFloat`]. The [`GaussianRational`] is taken by reference. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded result are less than, equal to, or greater than those of the exact result.
    ///
    /// $$
    /// f(x,p_r,p_i) = 1/\sqrt x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(1/\sqrt x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed
    ///   to be 0.
    /// - If $\Re(1/\sqrt x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(1/\sqrt x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(1/\sqrt x)$ and $p_i$ in place of
    ///   $\Re(1/\sqrt x)$ and $p_r$.
    ///
    /// The [`GaussianRational`] is not rounded first, so each part of the result is rounded only
    /// once. See [`ComplexBigExponentFloat::reciprocal_sqrt_prec_round`] for a description of the
    /// parts. A [`GaussianRational`] has no negative zeros, so that the results for negative
    /// numbers are negative multiples of $i$, and the result for zero is $\infty$.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::reciprocal_sqrt_gaussian_rational_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(k) = O(k \log k \log\log k)$
    ///
    /// $M(k) = O(k \log k)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $k$ is the sum of `max(prec_re, prec_im)`
    /// and the maximum of the numbers of significant bits of the numerators and the denominator of
    /// `x`.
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
    /// // (1/5 - 2i/5)^2 = -3/25 - 4i/25, and 1 / (1/5 - 2i/5) = 1 + 2i
    /// let x = GaussianRational::from_str("-3/25-4i/25").unwrap();
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::reciprocal_sqrt_gaussian_rational_prec_ref(&x, 1, 1);
    /// assert_eq!(z.to_string(), "1.0+2.0i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Equal);
    ///
    /// let x = GaussianRational::from_str("3/5-4i/7").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::reciprocal_sqrt_gaussian_rational_prec_ref(&x, 5, 20);
    /// assert_eq!(z.to_string(), "1.0+0.4080057i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::reciprocal_sqrt_gaussian_rational_prec_ref(&x, 20, 5);
    /// assert_eq!(z.to_string(), "1.0200138+0.406i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn reciprocal_sqrt_gaussian_rational_prec_ref(
        x: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        reciprocal_sqrt_gaussian_rational_helper(x, (prec_re, prec_im), (Nearest, Nearest))
    }
}
