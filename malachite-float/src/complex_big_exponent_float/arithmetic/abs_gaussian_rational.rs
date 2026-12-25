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
    /// Computes the absolute value of a [`GaussianRational`], rounding the result to the specified
    /// precision and with the specified rounding mode, and returning the result as a
    /// [`BigExponentFloat`]. The [`GaussianRational`] is taken by value. An [`Ordering`] is also
    /// returned, indicating whether the rounded result is less than, equal to, or greater than the
    /// exact result.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p,m) = |x|+\varepsilon.
    /// $$
    /// - If $|x|$ is zero, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $|x|$ is nonzero, and $m$ is not `Nearest`, then $|\varepsilon| < 2^{\lfloor\log_2
    ///   |x|\rfloor-p+1}$.
    /// - If $|x|$ is nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |x|\rfloor-p}$.
    ///
    /// The [`GaussianRational`] is not rounded first, so the result is rounded only once. If
    /// $x=a+bi$, the absolute value is $\sqrt{a^2+b^2}$.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`ComplexBigExponentFloat::abs_gaussian_rational_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(k) = O(k \log k \log\log k)$
    ///
    /// $M(k) = O(k \log k)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $k$ is the sum of `prec` and the maximum of
    /// the numbers of significant bits of the numerators and the denominator of `x`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with `prec` bits.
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
    /// let (y, o) = ComplexBigExponentFloat::abs_gaussian_rational_prec_round(x, 1, Exact);
    /// assert_eq!(y.to_string(), "1.0");
    /// assert_eq!(o, Equal);
    ///
    /// let x = GaussianRational::from_str("3/5-4i/7").unwrap();
    ///
    /// let (y, o) = ComplexBigExponentFloat::abs_gaussian_rational_prec_round(x.clone(), 5, Floor);
    /// assert_eq!(y.to_string(), "0.812");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) =
    ///     ComplexBigExponentFloat::abs_gaussian_rational_prec_round(x.clone(), 5, Ceiling);
    /// assert_eq!(y.to_string(), "0.844");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = ComplexBigExponentFloat::abs_gaussian_rational_prec_round(x, 20, Nearest);
    /// assert_eq!(y.to_string(), "0.8285713");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn abs_gaussian_rational_prec_round(
        x: GaussianRational,
        prec: u64,
        rm: RoundingMode,
    ) -> (BigExponentFloat, Ordering) {
        BigExponentFloat::hypot_rational_prec_round(x.real(), x.imaginary(), prec, rm)
    }

    /// Computes the absolute value of a [`GaussianRational`], rounding the result to the specified
    /// precision and with the specified rounding mode, and returning the result as a
    /// [`BigExponentFloat`]. The [`GaussianRational`] is taken by reference. An [`Ordering`] is
    /// also returned, indicating whether the rounded result is less than, equal to, or greater than
    /// the exact result.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p,m) = |x|+\varepsilon.
    /// $$
    /// - If $|x|$ is zero, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $|x|$ is nonzero, and $m$ is not `Nearest`, then $|\varepsilon| < 2^{\lfloor\log_2
    ///   |x|\rfloor-p+1}$.
    /// - If $|x|$ is nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |x|\rfloor-p}$.
    ///
    /// The [`GaussianRational`] is not rounded first, so the result is rounded only once. If
    /// $x=a+bi$, the absolute value is $\sqrt{a^2+b^2}$.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`ComplexBigExponentFloat::abs_gaussian_rational_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(k) = O(k \log k \log\log k)$
    ///
    /// $M(k) = O(k \log k)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $k$ is the sum of `prec` and the maximum of
    /// the numbers of significant bits of the numerators and the denominator of `x`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with `prec` bits.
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
    /// let (y, o) = ComplexBigExponentFloat::abs_gaussian_rational_prec_round_ref(&x, 1, Exact);
    /// assert_eq!(y.to_string(), "1.0");
    /// assert_eq!(o, Equal);
    ///
    /// let x = GaussianRational::from_str("3/5-4i/7").unwrap();
    ///
    /// let (y, o) = ComplexBigExponentFloat::abs_gaussian_rational_prec_round_ref(&x, 5, Floor);
    /// assert_eq!(y.to_string(), "0.812");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = ComplexBigExponentFloat::abs_gaussian_rational_prec_round_ref(&x, 5, Ceiling);
    /// assert_eq!(y.to_string(), "0.844");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = ComplexBigExponentFloat::abs_gaussian_rational_prec_round_ref(&x, 20, Nearest);
    /// assert_eq!(y.to_string(), "0.8285713");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn abs_gaussian_rational_prec_round_ref(
        x: &GaussianRational,
        prec: u64,
        rm: RoundingMode,
    ) -> (BigExponentFloat, Ordering) {
        BigExponentFloat::hypot_rational_prec_round(x.real(), x.imaginary(), prec, rm)
    }

    /// Computes the absolute value of a [`GaussianRational`], rounding the result to the nearest
    /// value of the specified precision, and returning the result as a [`BigExponentFloat`]. The
    /// [`GaussianRational`] is taken by value. An [`Ordering`] is also returned, indicating whether
    /// the rounded result is less than, equal to, or greater than the exact result.
    ///
    /// $$
    /// f(x,p) = |x|+\varepsilon.
    /// $$
    /// - If $|x|$ is zero, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $|x|$ is nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2 |x|\rfloor-p}$.
    ///
    /// The [`GaussianRational`] is not rounded first, so the result is rounded only once. If
    /// $x=a+bi$, the absolute value is $\sqrt{a^2+b^2}$.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::abs_gaussian_rational_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(k) = O(k \log k \log\log k)$
    ///
    /// $M(k) = O(k \log k)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $k$ is the sum of `prec` and the maximum of
    /// the numbers of significant bits of the numerators and the denominator of `x`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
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
    /// let (y, o) = ComplexBigExponentFloat::abs_gaussian_rational_prec(x, 1);
    /// assert_eq!(y.to_string(), "1.0");
    /// assert_eq!(o, Equal);
    ///
    /// let x = GaussianRational::from_str("3/5-4i/7").unwrap();
    ///
    /// let (y, o) = ComplexBigExponentFloat::abs_gaussian_rational_prec(x.clone(), 5);
    /// assert_eq!(y.to_string(), "0.844");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = ComplexBigExponentFloat::abs_gaussian_rational_prec(x, 20);
    /// assert_eq!(y.to_string(), "0.8285713");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn abs_gaussian_rational_prec(
        x: GaussianRational,
        prec: u64,
    ) -> (BigExponentFloat, Ordering) {
        BigExponentFloat::hypot_rational_prec(x.real(), x.imaginary(), prec)
    }

    /// Computes the absolute value of a [`GaussianRational`], rounding the result to the nearest
    /// value of the specified precision, and returning the result as a [`BigExponentFloat`]. The
    /// [`GaussianRational`] is taken by reference. An [`Ordering`] is also returned, indicating
    /// whether the rounded result is less than, equal to, or greater than the exact result.
    ///
    /// $$
    /// f(x,p) = |x|+\varepsilon.
    /// $$
    /// - If $|x|$ is zero, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $|x|$ is nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2 |x|\rfloor-p}$.
    ///
    /// The [`GaussianRational`] is not rounded first, so the result is rounded only once. If
    /// $x=a+bi$, the absolute value is $\sqrt{a^2+b^2}$.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::abs_gaussian_rational_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(k) = O(k \log k \log\log k)$
    ///
    /// $M(k) = O(k \log k)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $k$ is the sum of `prec` and the maximum of
    /// the numbers of significant bits of the numerators and the denominator of `x`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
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
    /// let (y, o) = ComplexBigExponentFloat::abs_gaussian_rational_prec_ref(&x, 1);
    /// assert_eq!(y.to_string(), "1.0");
    /// assert_eq!(o, Equal);
    ///
    /// let x = GaussianRational::from_str("3/5-4i/7").unwrap();
    ///
    /// let (y, o) = ComplexBigExponentFloat::abs_gaussian_rational_prec_ref(&x, 5);
    /// assert_eq!(y.to_string(), "0.844");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = ComplexBigExponentFloat::abs_gaussian_rational_prec_ref(&x, 20);
    /// assert_eq!(y.to_string(), "0.8285713");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn abs_gaussian_rational_prec_ref(
        x: &GaussianRational,
        prec: u64,
    ) -> (BigExponentFloat, Ordering) {
        BigExponentFloat::hypot_rational_prec(x.real(), x.imaginary(), prec)
    }
}
