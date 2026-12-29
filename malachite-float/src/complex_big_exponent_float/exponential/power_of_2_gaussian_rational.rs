// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::exponential::power_of_2_of_complex_big_exponent_float::*;
use core::cmp::Ordering::{self, *};
use malachite_base::num::basic::traits::Zero;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::integer::Integer;
use malachite_q::Rational;
use malachite_q::gaussian_rational::GaussianRational;

// This is `unrounded_power_of_parts` for `Rational`s.
pub(crate) fn unrounded_power_of_parts_rational(
    base: PowerBase,
    a: &Rational,
    b: &Rational,
    precs: (u64, u64),
) -> ComplexBigExponentFloat {
    if let Some((root, k)) = base.root() {
        let k = Rational::from(k);
        return unrounded_power_of_parts_rational(root, &(a * &k), &(b * k), precs);
    }
    let round = |x: &Rational, w| BigExponentFloat::from_rational_prec_ref(x, w).0;
    let zero = Rational::ZERO;
    let fraction = if *a == 0u32 || a.floor_log_base_2_abs() < -2 {
        Some((Integer::ZERO, a))
    } else {
        Integer::try_from(a).ok().map(|n| (n, &zero))
    };
    unrounded_power(
        base,
        |w| base.power_rational_prec_round(a, w, Nearest).0,
        |w| round(b, w),
        fraction.map(|(n, c)| (n, move |w| round(c, w))),
        precs,
    )
}

pub(crate) fn power_gaussian_rational_helper(
    base: PowerBase,
    x: &GaussianRational,
    (prec_re, prec_im): (u64, u64),
    (rm_re, rm_im): (RoundingMode, RoundingMode),
) -> (ComplexBigExponentFloat, Ordering, Ordering) {
    assert_ne!(prec_re, 0);
    assert_ne!(prec_im, 0);
    let (a, b) = (x.real(), x.imaginary());
    if b == 0u32 {
        let (real, o_re) = base.power_rational_prec_round(&a, prec_re, rm_re);
        return (ComplexBigExponentFloat::from(real), o_re, Equal);
    }
    unrounded_power_of_parts_rational(base, &a, &b, (prec_re, prec_im))
        .round_to_prec_round(prec_re, prec_im, rm_re, rm_im)
}

impl ComplexBigExponentFloat {
    /// Computes $2^x$, where $x$ is a [`GaussianRational`], rounding each part of the result: the
    /// real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with
    /// `rm_im`, and returning the result as a [`ComplexBigExponentFloat`]. The [`GaussianRational`]
    /// is taken by value. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded result are less than, equal to, or greater than those of the
    /// exact result.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = 2^x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(2^x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(2^x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(2^x)|\rfloor-p_r+1}$.
    /// - If $\Re(2^x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(2^x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(2^x)$, $p_i$, and $m_i$ in place of
    ///   $\Re(2^x)$, $p_r$, and $m_r$.
    ///
    /// The [`GaussianRational`] is not rounded first, so each part of the result is rounded only
    /// once. If $x=a+bi$, the power is $2^a\cos(b\ln 2)+2^a\sin(b\ln 2)i$.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::power_of_2_gaussian_rational_prec`] instead.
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
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::power_of_2_gaussian_rational_prec_round(
    ///     x.clone(),
    ///     5,
    ///     20,
    ///     Floor,
    ///     Ceiling,
    /// );
    /// assert_eq!(z.to_string(), "1.38-0.5847759i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::power_of_2_gaussian_rational_prec_round(
    ///     x, 20, 5, Nearest, Nearest,
    /// );
    /// assert_eq!(z.to_string(), "1.398369-0.594i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn power_of_2_gaussian_rational_prec_round(
        x: GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        power_gaussian_rational_helper(PowerBase::Two, &x, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes $2^x$, where $x$ is a [`GaussianRational`], rounding each part of the result: the
    /// real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with
    /// `rm_im`, and returning the result as a [`ComplexBigExponentFloat`]. The [`GaussianRational`]
    /// is taken by reference. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded result are less than, equal to, or greater than those of the
    /// exact result.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = 2^x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(2^x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(2^x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(2^x)|\rfloor-p_r+1}$.
    /// - If $\Re(2^x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(2^x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(2^x)$, $p_i$, and $m_i$ in place of
    ///   $\Re(2^x)$, $p_r$, and $m_r$.
    ///
    /// The [`GaussianRational`] is not rounded first, so each part of the result is rounded only
    /// once. If $x=a+bi$, the power is $2^a\cos(b\ln 2)+2^a\sin(b\ln 2)i$.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::power_of_2_gaussian_rational_prec`] instead.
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
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::power_of_2_gaussian_rational_prec_round_ref(
    ///     &x, 5, 20, Floor, Ceiling,
    /// );
    /// assert_eq!(z.to_string(), "1.38-0.5847759i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::power_of_2_gaussian_rational_prec_round_ref(
    ///     &x, 20, 5, Nearest, Nearest,
    /// );
    /// assert_eq!(z.to_string(), "1.398369-0.594i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn power_of_2_gaussian_rational_prec_round_ref(
        x: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        power_gaussian_rational_helper(PowerBase::Two, x, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes $2^x$, where $x$ is a [`GaussianRational`], rounding the real part of the result to
    /// the nearest value with `prec_re` bits, and the imaginary part to the nearest value with
    /// `prec_im` bits, and returning the result as a [`ComplexBigExponentFloat`]. The
    /// [`GaussianRational`] is taken by value. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded result are less than, equal to, or
    /// greater than those of the exact result.
    ///
    /// $$
    /// f(x,p_r,p_i) = 2^x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(2^x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(2^x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(2^x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(2^x)$ and $p_i$ in place of $\Re(2^x)$ and
    ///   $p_r$.
    ///
    /// The [`GaussianRational`] is not rounded first, so each part of the result is rounded only
    /// once. If $x=a+bi$, the power is $2^a\cos(b\ln 2)+2^a\sin(b\ln 2)i$.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::power_of_2_gaussian_rational_prec_round`] instead.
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
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::power_of_2_gaussian_rational_prec(x.clone(), 5, 20);
    /// assert_eq!(z.to_string(), "1.38-0.58477688i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::power_of_2_gaussian_rational_prec(x, 20, 5);
    /// assert_eq!(z.to_string(), "1.398369-0.594i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn power_of_2_gaussian_rational_prec(
        x: GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        power_gaussian_rational_helper(PowerBase::Two, &x, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes $2^x$, where $x$ is a [`GaussianRational`], rounding the real part of the result to
    /// the nearest value with `prec_re` bits, and the imaginary part to the nearest value with
    /// `prec_im` bits, and returning the result as a [`ComplexBigExponentFloat`]. The
    /// [`GaussianRational`] is taken by reference. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded result are less than, equal to, or
    /// greater than those of the exact result.
    ///
    /// $$
    /// f(x,p_r,p_i) = 2^x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(2^x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(2^x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(2^x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(2^x)$ and $p_i$ in place of $\Re(2^x)$ and
    ///   $p_r$.
    ///
    /// The [`GaussianRational`] is not rounded first, so each part of the result is rounded only
    /// once. If $x=a+bi$, the power is $2^a\cos(b\ln 2)+2^a\sin(b\ln 2)i$.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::power_of_2_gaussian_rational_prec_round`] instead.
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
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::power_of_2_gaussian_rational_prec_ref(&x, 5, 20);
    /// assert_eq!(z.to_string(), "1.38-0.58477688i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::power_of_2_gaussian_rational_prec_ref(&x, 20, 5);
    /// assert_eq!(z.to_string(), "1.398369-0.594i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn power_of_2_gaussian_rational_prec_ref(
        x: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        power_gaussian_rational_helper(PowerBase::Two, x, (prec_re, prec_im), (Nearest, Nearest))
    }
}
