// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::ComplexFloat;
use crate::complex_float::arithmetic::div::div_helper;
use crate::complex_float::arithmetic::square::square_prec_of;
use core::cmp::Ordering;
use core::ops::Div;
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_q::gaussian_rational::GaussianRational;

fn gaussian_rational_div_helper(
    x: &GaussianRational,
    y: &ComplexFloat,
    precs: (u64, u64),
    rms: (RoundingMode, RoundingMode),
) -> (ComplexFloat, Ordering, Ordering) {
    div_helper(
        Some(&ComplexFloat::exact_from(x.numerator_ref())),
        x.denominator_ref(),
        y,
        precs,
        rms,
    )
}

impl ComplexFloat {
    /// Divides a [`GaussianRational`] by a [`ComplexFloat`], rounding each part of the result: the
    /// real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with
    /// `rm_im`. Both are taken by value. Two [`Ordering`]s are also returned, indicating whether
    /// the real and imaginary parts of the rounded quotient are less than, equal to, or greater
    /// than those of the exact quotient. Whenever a part of the result is NaN, its [`Ordering`] is
    /// `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p_r,p_i,m_r,m_i) = x/y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x/y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x/y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x/y)|\rfloor-p_r+1}$.
    /// - If $\Re(x/y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x/y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x/y)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x/y)$, $p_r$, and $m_r$.
    ///
    /// If the dividend is $a+bi$ and the divisor is $c+di$, the real part of the quotient is
    /// $(ac+bd)/(c^2+d^2)$ and the imaginary part is $(bc-ad)/(c^2+d^2)$. Each part is rounded only
    /// once. Infinities are handled as in Annex G of the C99 standard: a value with an infinite
    /// part is an infinity, even if its other part is NaN, and a [`GaussianRational`] divided by an
    /// infinity is zero. Dividing by zero multiplies the parts of the dividend by an infinity with
    /// the sign of $c$, so a zero part of the dividend gives a NaN. A zero part of the
    /// [`GaussianRational`] is treated as a positive zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::gaussian_rational_div_prec`] instead. If you want both parts to have the
    /// precision of the most precise part of the [`ComplexFloat`], consider using
    /// [`ComplexFloat::gaussian_rational_div_round`] instead. If both of these things are true,
    /// consider using `/` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of the [`ComplexFloat`] and of the
    /// [`GaussianRational`].
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the quotient cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = GaussianRational::from_str("1/3+22i/7").unwrap();
    /// let y = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexFloat::gaussian_rational_div_prec_round(
    ///     x.clone(),
    ///     y.clone(),
    ///     5,
    ///     10,
    ///     Floor,
    ///     Ceiling,
    /// );
    /// assert_eq!(z.to_string(), "-1.12+0.26074i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::gaussian_rational_div_prec_round(x, y, 20, 5, Nearest, Up);
    /// assert_eq!(z.to_string(), "-1.1242504+0.266i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn gaussian_rational_div_prec_round(
        x: GaussianRational,
        y: Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        gaussian_rational_div_helper(&x, &y, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Divides a [`GaussianRational`] by a [`ComplexFloat`], rounding each part of the result: the
    /// real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with
    /// `rm_im`. The [`GaussianRational`] is taken by value and the [`ComplexFloat`] by reference.
    /// Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded quotient are less than, equal to, or greater than those of the exact quotient.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p_r,p_i,m_r,m_i) = x/y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x/y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x/y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x/y)|\rfloor-p_r+1}$.
    /// - If $\Re(x/y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x/y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x/y)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x/y)$, $p_r$, and $m_r$.
    ///
    /// If the dividend is $a+bi$ and the divisor is $c+di$, the real part of the quotient is
    /// $(ac+bd)/(c^2+d^2)$ and the imaginary part is $(bc-ad)/(c^2+d^2)$. Each part is rounded only
    /// once. Infinities are handled as in Annex G of the C99 standard: a value with an infinite
    /// part is an infinity, even if its other part is NaN, and a [`GaussianRational`] divided by an
    /// infinity is zero. Dividing by zero multiplies the parts of the dividend by an infinity with
    /// the sign of $c$, so a zero part of the dividend gives a NaN. A zero part of the
    /// [`GaussianRational`] is treated as a positive zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::gaussian_rational_div_prec`] instead. If you want both parts to have the
    /// precision of the most precise part of the [`ComplexFloat`], consider using
    /// [`ComplexFloat::gaussian_rational_div_round`] instead. If both of these things are true,
    /// consider using `/` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of the [`ComplexFloat`] and of the
    /// [`GaussianRational`].
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the quotient cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = GaussianRational::from_str("1/3+22i/7").unwrap();
    /// let y = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexFloat::gaussian_rational_div_prec_round_val_ref(
    ///     x.clone(),
    ///     &y,
    ///     5,
    ///     10,
    ///     Floor,
    ///     Ceiling,
    /// );
    /// assert_eq!(z.to_string(), "-1.12+0.26074i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::gaussian_rational_div_prec_round_val_ref(x, &y, 20, 5, Nearest, Up);
    /// assert_eq!(z.to_string(), "-1.1242504+0.266i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn gaussian_rational_div_prec_round_val_ref(
        x: GaussianRational,
        y: &Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        gaussian_rational_div_helper(&x, y, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Divides a [`GaussianRational`] by a [`ComplexFloat`], rounding each part of the result: the
    /// real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with
    /// `rm_im`. The [`GaussianRational`] is taken by reference and the [`ComplexFloat`] by value.
    /// Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded quotient are less than, equal to, or greater than those of the exact quotient.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p_r,p_i,m_r,m_i) = x/y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x/y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x/y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x/y)|\rfloor-p_r+1}$.
    /// - If $\Re(x/y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x/y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x/y)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x/y)$, $p_r$, and $m_r$.
    ///
    /// If the dividend is $a+bi$ and the divisor is $c+di$, the real part of the quotient is
    /// $(ac+bd)/(c^2+d^2)$ and the imaginary part is $(bc-ad)/(c^2+d^2)$. Each part is rounded only
    /// once. Infinities are handled as in Annex G of the C99 standard: a value with an infinite
    /// part is an infinity, even if its other part is NaN, and a [`GaussianRational`] divided by an
    /// infinity is zero. Dividing by zero multiplies the parts of the dividend by an infinity with
    /// the sign of $c$, so a zero part of the dividend gives a NaN. A zero part of the
    /// [`GaussianRational`] is treated as a positive zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::gaussian_rational_div_prec`] instead. If you want both parts to have the
    /// precision of the most precise part of the [`ComplexFloat`], consider using
    /// [`ComplexFloat::gaussian_rational_div_round`] instead. If both of these things are true,
    /// consider using `/` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of the [`ComplexFloat`] and of the
    /// [`GaussianRational`].
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the quotient cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = GaussianRational::from_str("1/3+22i/7").unwrap();
    /// let y = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexFloat::gaussian_rational_div_prec_round_ref_val(
    ///     &x,
    ///     y.clone(),
    ///     5,
    ///     10,
    ///     Floor,
    ///     Ceiling,
    /// );
    /// assert_eq!(z.to_string(), "-1.12+0.26074i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::gaussian_rational_div_prec_round_ref_val(&x, y, 20, 5, Nearest, Up);
    /// assert_eq!(z.to_string(), "-1.1242504+0.266i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn gaussian_rational_div_prec_round_ref_val(
        x: &GaussianRational,
        y: Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        gaussian_rational_div_helper(x, &y, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Divides a [`GaussianRational`] by a [`ComplexFloat`], rounding each part of the result: the
    /// real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with
    /// `rm_im`. Both are taken by reference. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded quotient are less than, equal to, or
    /// greater than those of the exact quotient. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p_r,p_i,m_r,m_i) = x/y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x/y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x/y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x/y)|\rfloor-p_r+1}$.
    /// - If $\Re(x/y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x/y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x/y)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x/y)$, $p_r$, and $m_r$.
    ///
    /// If the dividend is $a+bi$ and the divisor is $c+di$, the real part of the quotient is
    /// $(ac+bd)/(c^2+d^2)$ and the imaginary part is $(bc-ad)/(c^2+d^2)$. Each part is rounded only
    /// once. Infinities are handled as in Annex G of the C99 standard: a value with an infinite
    /// part is an infinity, even if its other part is NaN, and a [`GaussianRational`] divided by an
    /// infinity is zero. Dividing by zero multiplies the parts of the dividend by an infinity with
    /// the sign of $c$, so a zero part of the dividend gives a NaN. A zero part of the
    /// [`GaussianRational`] is treated as a positive zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::gaussian_rational_div_prec`] instead. If you want both parts to have the
    /// precision of the most precise part of the [`ComplexFloat`], consider using
    /// [`ComplexFloat::gaussian_rational_div_round`] instead. If both of these things are true,
    /// consider using `/` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of the [`ComplexFloat`] and of the
    /// [`GaussianRational`].
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the quotient cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = GaussianRational::from_str("1/3+22i/7").unwrap();
    /// let y = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::gaussian_rational_div_prec_round_ref_ref(&x, &y, 5, 10, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-1.12+0.26074i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::gaussian_rational_div_prec_round_ref_ref(&x, &y, 20, 5, Nearest, Up);
    /// assert_eq!(z.to_string(), "-1.1242504+0.266i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    /// ```
    #[inline]
    pub fn gaussian_rational_div_prec_round_ref_ref(
        x: &GaussianRational,
        y: &Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        gaussian_rational_div_helper(x, y, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Divides a [`GaussianRational`] by a [`ComplexFloat`], rounding each part of the result to
    /// the nearest value of the specified precision: `prec_re` for the real part and `prec_im` for
    /// the imaginary part. Both are taken by value. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded quotient are less than, equal to, or
    /// greater than those of the exact quotient. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,y,p_r,p_i) = x/y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x/y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x/y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x/y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x/y)$ and $p_i$ in place of $\Re(x/y)$ and
    ///   $p_r$.
    ///
    /// If the dividend is $a+bi$ and the divisor is $c+di$, the real part of the quotient is
    /// $(ac+bd)/(c^2+d^2)$ and the imaginary part is $(bc-ad)/(c^2+d^2)$. Each part is rounded only
    /// once. Infinities are handled as in Annex G of the C99 standard: a value with an infinite
    /// part is an infinity, even if its other part is NaN, and a [`GaussianRational`] divided by an
    /// infinity is zero. Dividing by zero multiplies the parts of the dividend by an infinity with
    /// the sign of $c$, so a zero part of the dividend gives a NaN. A zero part of the
    /// [`GaussianRational`] is treated as a positive zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::gaussian_rational_div_prec_round`] instead. If you want both parts to have
    /// the precision of the most precise part of the [`ComplexFloat`], consider using `/` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of the [`ComplexFloat`] and of the
    /// [`GaussianRational`].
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
    /// let x = GaussianRational::from_str("1/3+22i/7").unwrap();
    /// let y = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexFloat::gaussian_rational_div_prec(x.clone(), y.clone(), 5, 10);
    /// assert_eq!(z.to_string(), "-1.12+0.26025i");
    /// assert_eq!((o_re, o_im), (Less, Less));
    ///
    /// let (z, o_re, o_im) = ComplexFloat::gaussian_rational_div_prec(x, y, 20, 5);
    /// assert_eq!(z.to_string(), "-1.1242504+0.266i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn gaussian_rational_div_prec(
        x: GaussianRational,
        y: Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        gaussian_rational_div_helper(&x, &y, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Divides a [`GaussianRational`] by a [`ComplexFloat`], rounding each part of the result to
    /// the nearest value of the specified precision: `prec_re` for the real part and `prec_im` for
    /// the imaginary part. The [`GaussianRational`] is taken by value and the [`ComplexFloat`] by
    /// reference. Two [`Ordering`]s are also returned, indicating whether the real and imaginary
    /// parts of the rounded quotient are less than, equal to, or greater than those of the exact
    /// quotient. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,y,p_r,p_i) = x/y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x/y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x/y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x/y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x/y)$ and $p_i$ in place of $\Re(x/y)$ and
    ///   $p_r$.
    ///
    /// If the dividend is $a+bi$ and the divisor is $c+di$, the real part of the quotient is
    /// $(ac+bd)/(c^2+d^2)$ and the imaginary part is $(bc-ad)/(c^2+d^2)$. Each part is rounded only
    /// once. Infinities are handled as in Annex G of the C99 standard: a value with an infinite
    /// part is an infinity, even if its other part is NaN, and a [`GaussianRational`] divided by an
    /// infinity is zero. Dividing by zero multiplies the parts of the dividend by an infinity with
    /// the sign of $c$, so a zero part of the dividend gives a NaN. A zero part of the
    /// [`GaussianRational`] is treated as a positive zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::gaussian_rational_div_prec_round`] instead. If you want both parts to have
    /// the precision of the most precise part of the [`ComplexFloat`], consider using `/` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of the [`ComplexFloat`] and of the
    /// [`GaussianRational`].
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
    /// let x = GaussianRational::from_str("1/3+22i/7").unwrap();
    /// let y = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::gaussian_rational_div_prec_val_ref(x.clone(), &y, 5, 10);
    /// assert_eq!(z.to_string(), "-1.12+0.26025i");
    /// assert_eq!((o_re, o_im), (Less, Less));
    ///
    /// let (z, o_re, o_im) = ComplexFloat::gaussian_rational_div_prec_val_ref(x, &y, 20, 5);
    /// assert_eq!(z.to_string(), "-1.1242504+0.266i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn gaussian_rational_div_prec_val_ref(
        x: GaussianRational,
        y: &Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        gaussian_rational_div_helper(&x, y, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Divides a [`GaussianRational`] by a [`ComplexFloat`], rounding each part of the result to
    /// the nearest value of the specified precision: `prec_re` for the real part and `prec_im` for
    /// the imaginary part. The [`GaussianRational`] is taken by reference and the [`ComplexFloat`]
    /// by value. Two [`Ordering`]s are also returned, indicating whether the real and imaginary
    /// parts of the rounded quotient are less than, equal to, or greater than those of the exact
    /// quotient. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,y,p_r,p_i) = x/y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x/y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x/y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x/y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x/y)$ and $p_i$ in place of $\Re(x/y)$ and
    ///   $p_r$.
    ///
    /// If the dividend is $a+bi$ and the divisor is $c+di$, the real part of the quotient is
    /// $(ac+bd)/(c^2+d^2)$ and the imaginary part is $(bc-ad)/(c^2+d^2)$. Each part is rounded only
    /// once. Infinities are handled as in Annex G of the C99 standard: a value with an infinite
    /// part is an infinity, even if its other part is NaN, and a [`GaussianRational`] divided by an
    /// infinity is zero. Dividing by zero multiplies the parts of the dividend by an infinity with
    /// the sign of $c$, so a zero part of the dividend gives a NaN. A zero part of the
    /// [`GaussianRational`] is treated as a positive zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::gaussian_rational_div_prec_round`] instead. If you want both parts to have
    /// the precision of the most precise part of the [`ComplexFloat`], consider using `/` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of the [`ComplexFloat`] and of the
    /// [`GaussianRational`].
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
    /// let x = GaussianRational::from_str("1/3+22i/7").unwrap();
    /// let y = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::gaussian_rational_div_prec_ref_val(&x, y.clone(), 5, 10);
    /// assert_eq!(z.to_string(), "-1.12+0.26025i");
    /// assert_eq!((o_re, o_im), (Less, Less));
    ///
    /// let (z, o_re, o_im) = ComplexFloat::gaussian_rational_div_prec_ref_val(&x, y, 20, 5);
    /// assert_eq!(z.to_string(), "-1.1242504+0.266i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn gaussian_rational_div_prec_ref_val(
        x: &GaussianRational,
        y: Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        gaussian_rational_div_helper(x, &y, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Divides a [`GaussianRational`] by a [`ComplexFloat`], rounding each part of the result to
    /// the nearest value of the specified precision: `prec_re` for the real part and `prec_im` for
    /// the imaginary part. Both are taken by reference. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the rounded quotient are less than, equal
    /// to, or greater than those of the exact quotient. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,y,p_r,p_i) = x/y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x/y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x/y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x/y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x/y)$ and $p_i$ in place of $\Re(x/y)$ and
    ///   $p_r$.
    ///
    /// If the dividend is $a+bi$ and the divisor is $c+di$, the real part of the quotient is
    /// $(ac+bd)/(c^2+d^2)$ and the imaginary part is $(bc-ad)/(c^2+d^2)$. Each part is rounded only
    /// once. Infinities are handled as in Annex G of the C99 standard: a value with an infinite
    /// part is an infinity, even if its other part is NaN, and a [`GaussianRational`] divided by an
    /// infinity is zero. Dividing by zero multiplies the parts of the dividend by an infinity with
    /// the sign of $c$, so a zero part of the dividend gives a NaN. A zero part of the
    /// [`GaussianRational`] is treated as a positive zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::gaussian_rational_div_prec_round`] instead. If you want both parts to have
    /// the precision of the most precise part of the [`ComplexFloat`], consider using `/` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of the [`ComplexFloat`] and of the
    /// [`GaussianRational`].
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
    /// let x = GaussianRational::from_str("1/3+22i/7").unwrap();
    /// let y = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexFloat::gaussian_rational_div_prec_ref_ref(&x, &y, 5, 10);
    /// assert_eq!(z.to_string(), "-1.12+0.26025i");
    /// assert_eq!((o_re, o_im), (Less, Less));
    ///
    /// let (z, o_re, o_im) = ComplexFloat::gaussian_rational_div_prec_ref_ref(&x, &y, 20, 5);
    /// assert_eq!(z.to_string(), "-1.1242504+0.266i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    /// ```
    #[inline]
    pub fn gaussian_rational_div_prec_ref_ref(
        x: &GaussianRational,
        y: &Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        gaussian_rational_div_helper(x, y, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Divides a [`GaussianRational`] by a [`ComplexFloat`], rounding the real part of the result
    /// with `rm_re` and the imaginary part with `rm_im`. The precision of both parts of the result
    /// is the maximum of the precisions of the two parts of the [`ComplexFloat`]. Both are taken by
    /// value. Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts
    /// of the rounded quotient are less than, equal to, or greater than those of the exact
    /// quotient. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m_r,m_i) = x/y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x/y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x/y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x/y)|\rfloor-p_r+1}$.
    /// - If $\Re(x/y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x/y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x/y)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x/y)$, $p_r$, and $m_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the two parts of the
    /// [`ComplexFloat`].
    ///
    /// If the dividend is $a+bi$ and the divisor is $c+di$, the real part of the quotient is
    /// $(ac+bd)/(c^2+d^2)$ and the imaginary part is $(bc-ad)/(c^2+d^2)$. Each part is rounded only
    /// once. Infinities are handled as in Annex G of the C99 standard: a value with an infinite
    /// part is an infinity, even if its other part is NaN, and a [`GaussianRational`] divided by an
    /// infinity is zero. Dividing by zero multiplies the parts of the dividend by an infinity with
    /// the sign of $c$, so a zero part of the dividend gives a NaN. A zero part of the
    /// [`GaussianRational`] is treated as a positive zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you want to specify the precisions of the result, consider using
    /// [`ComplexFloat::gaussian_rational_div_prec_round`] instead. If you know you'll be using
    /// `Nearest` for both parts, consider using `/` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of the [`ComplexFloat`] and of the [`GaussianRational`].
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the quotient cannot be
    /// represented exactly with the precision described above.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = GaussianRational::from_str("1/3+22i/7").unwrap();
    /// let y = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::gaussian_rational_div_round(x.clone(), y.clone(), Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-1.124249667+0.2604892626i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = ComplexFloat::gaussian_rational_div_round(x, y, Up, Down);
    /// assert_eq!(z.to_string(), "-1.124249667+0.2604892589i");
    /// assert_eq!((o_re, o_im), (Less, Less));
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn gaussian_rational_div_round(
        x: GaussianRational,
        y: Self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = square_prec_of(&y);
        gaussian_rational_div_helper(&x, &y, (prec, prec), (rm_re, rm_im))
    }

    /// Divides a [`GaussianRational`] by a [`ComplexFloat`], rounding the real part of the result
    /// with `rm_re` and the imaginary part with `rm_im`. The precision of both parts of the result
    /// is the maximum of the precisions of the two parts of the [`ComplexFloat`]. The
    /// [`GaussianRational`] is taken by value and the [`ComplexFloat`] by reference. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded quotient are less than, equal to, or greater than those of the exact quotient.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m_r,m_i) = x/y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x/y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x/y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x/y)|\rfloor-p_r+1}$.
    /// - If $\Re(x/y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x/y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x/y)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x/y)$, $p_r$, and $m_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the two parts of the
    /// [`ComplexFloat`].
    ///
    /// If the dividend is $a+bi$ and the divisor is $c+di$, the real part of the quotient is
    /// $(ac+bd)/(c^2+d^2)$ and the imaginary part is $(bc-ad)/(c^2+d^2)$. Each part is rounded only
    /// once. Infinities are handled as in Annex G of the C99 standard: a value with an infinite
    /// part is an infinity, even if its other part is NaN, and a [`GaussianRational`] divided by an
    /// infinity is zero. Dividing by zero multiplies the parts of the dividend by an infinity with
    /// the sign of $c$, so a zero part of the dividend gives a NaN. A zero part of the
    /// [`GaussianRational`] is treated as a positive zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you want to specify the precisions of the result, consider using
    /// [`ComplexFloat::gaussian_rational_div_prec_round`] instead. If you know you'll be using
    /// `Nearest` for both parts, consider using `/` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of the [`ComplexFloat`] and of the [`GaussianRational`].
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the quotient cannot be
    /// represented exactly with the precision described above.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = GaussianRational::from_str("1/3+22i/7").unwrap();
    /// let y = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::gaussian_rational_div_round_val_ref(x.clone(), &y, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-1.124249667+0.2604892626i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = ComplexFloat::gaussian_rational_div_round_val_ref(x, &y, Up, Down);
    /// assert_eq!(z.to_string(), "-1.124249667+0.2604892589i");
    /// assert_eq!((o_re, o_im), (Less, Less));
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn gaussian_rational_div_round_val_ref(
        x: GaussianRational,
        y: &Self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = square_prec_of(y);
        gaussian_rational_div_helper(&x, y, (prec, prec), (rm_re, rm_im))
    }

    /// Divides a [`GaussianRational`] by a [`ComplexFloat`], rounding the real part of the result
    /// with `rm_re` and the imaginary part with `rm_im`. The precision of both parts of the result
    /// is the maximum of the precisions of the two parts of the [`ComplexFloat`]. The
    /// [`GaussianRational`] is taken by reference and the [`ComplexFloat`] by value. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded quotient are less than, equal to, or greater than those of the exact quotient.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m_r,m_i) = x/y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x/y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x/y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x/y)|\rfloor-p_r+1}$.
    /// - If $\Re(x/y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x/y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x/y)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x/y)$, $p_r$, and $m_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the two parts of the
    /// [`ComplexFloat`].
    ///
    /// If the dividend is $a+bi$ and the divisor is $c+di$, the real part of the quotient is
    /// $(ac+bd)/(c^2+d^2)$ and the imaginary part is $(bc-ad)/(c^2+d^2)$. Each part is rounded only
    /// once. Infinities are handled as in Annex G of the C99 standard: a value with an infinite
    /// part is an infinity, even if its other part is NaN, and a [`GaussianRational`] divided by an
    /// infinity is zero. Dividing by zero multiplies the parts of the dividend by an infinity with
    /// the sign of $c$, so a zero part of the dividend gives a NaN. A zero part of the
    /// [`GaussianRational`] is treated as a positive zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you want to specify the precisions of the result, consider using
    /// [`ComplexFloat::gaussian_rational_div_prec_round`] instead. If you know you'll be using
    /// `Nearest` for both parts, consider using `/` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of the [`ComplexFloat`] and of the [`GaussianRational`].
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the quotient cannot be
    /// represented exactly with the precision described above.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = GaussianRational::from_str("1/3+22i/7").unwrap();
    /// let y = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::gaussian_rational_div_round_ref_val(&x, y.clone(), Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-1.124249667+0.2604892626i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = ComplexFloat::gaussian_rational_div_round_ref_val(&x, y, Up, Down);
    /// assert_eq!(z.to_string(), "-1.124249667+0.2604892589i");
    /// assert_eq!((o_re, o_im), (Less, Less));
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn gaussian_rational_div_round_ref_val(
        x: &GaussianRational,
        y: Self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = square_prec_of(&y);
        gaussian_rational_div_helper(x, &y, (prec, prec), (rm_re, rm_im))
    }

    /// Divides a [`GaussianRational`] by a [`ComplexFloat`], rounding the real part of the result
    /// with `rm_re` and the imaginary part with `rm_im`. The precision of both parts of the result
    /// is the maximum of the precisions of the two parts of the [`ComplexFloat`]. Both are taken by
    /// reference. Two [`Ordering`]s are also returned, indicating whether the real and imaginary
    /// parts of the rounded quotient are less than, equal to, or greater than those of the exact
    /// quotient. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m_r,m_i) = x/y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x/y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x/y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x/y)|\rfloor-p_r+1}$.
    /// - If $\Re(x/y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x/y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x/y)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x/y)$, $p_r$, and $m_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the two parts of the
    /// [`ComplexFloat`].
    ///
    /// If the dividend is $a+bi$ and the divisor is $c+di$, the real part of the quotient is
    /// $(ac+bd)/(c^2+d^2)$ and the imaginary part is $(bc-ad)/(c^2+d^2)$. Each part is rounded only
    /// once. Infinities are handled as in Annex G of the C99 standard: a value with an infinite
    /// part is an infinity, even if its other part is NaN, and a [`GaussianRational`] divided by an
    /// infinity is zero. Dividing by zero multiplies the parts of the dividend by an infinity with
    /// the sign of $c$, so a zero part of the dividend gives a NaN. A zero part of the
    /// [`GaussianRational`] is treated as a positive zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you want to specify the precisions of the result, consider using
    /// [`ComplexFloat::gaussian_rational_div_prec_round`] instead. If you know you'll be using
    /// `Nearest` for both parts, consider using `/` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of the [`ComplexFloat`] and of the [`GaussianRational`].
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the quotient cannot be
    /// represented exactly with the precision described above.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = GaussianRational::from_str("1/3+22i/7").unwrap();
    /// let y = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::gaussian_rational_div_round_ref_ref(&x, &y, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-1.124249667+0.2604892626i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = ComplexFloat::gaussian_rational_div_round_ref_ref(&x, &y, Up, Down);
    /// assert_eq!(z.to_string(), "-1.124249667+0.2604892589i");
    /// assert_eq!((o_re, o_im), (Less, Less));
    /// ```
    pub fn gaussian_rational_div_round_ref_ref(
        x: &GaussianRational,
        y: &Self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = square_prec_of(y);
        gaussian_rational_div_helper(x, y, (prec, prec), (rm_re, rm_im))
    }
}

impl Div<ComplexFloat> for GaussianRational {
    type Output = ComplexFloat;

    /// Divides a [`GaussianRational`] by a [`ComplexFloat`], taking both by value. The precision of
    /// both parts of the result is the maximum of the precisions of the two parts of the
    /// [`ComplexFloat`]. The parts are rounded to nearest.
    ///
    /// $$
    /// f(x,y) = x/y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x/y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x/y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x/y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x/y)$ and $p_i$ in place of $\Re(x/y)$ and
    ///   $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the two parts of the
    /// [`ComplexFloat`].
    ///
    /// If the dividend is $a+bi$ and the divisor is $c+di$, the real part of the quotient is
    /// $(ac+bd)/(c^2+d^2)$ and the imaginary part is $(bc-ad)/(c^2+d^2)$. Each part is rounded only
    /// once. Infinities are handled as in Annex G of the C99 standard: a value with an infinite
    /// part is an infinity, even if its other part is NaN, and a [`GaussianRational`] divided by an
    /// infinity is zero. Dividing by zero multiplies the parts of the dividend by an infinity with
    /// the sign of $c$, so a zero part of the dividend gives a NaN. A zero part of the
    /// [`GaussianRational`] is treated as a positive zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::gaussian_rational_div_round`] instead. If you want to specify the precisions
    /// of the result, consider using [`ComplexFloat::gaussian_rational_div_prec`] instead. If you
    /// want both of these things, consider using [`ComplexFloat::gaussian_rational_div_prec_round`]
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of the [`ComplexFloat`] and of the [`GaussianRational`].
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    ///
    /// assert_eq!(
    ///     (GaussianRational::from_str("1/2+i/2").unwrap()
    ///         / ComplexFloat::from_str("1.0-1.0i").unwrap())
    ///     .to_string(),
    ///     "0.50i"
    /// );
    /// assert_eq!(
    ///     (GaussianRational::from_str("1/3+i/7").unwrap()
    ///         / ComplexFloat::from_str("0.33333333").unwrap())
    ///     .to_string(),
    ///     "1.000000015+0.4285714366i"
    /// );
    /// assert_eq!(
    ///     (GaussianRational::from_str("1/3").unwrap()
    ///         / ComplexFloat::from_str("Infinity+NaN*i").unwrap())
    ///     .to_string(),
    ///     "0.0"
    /// );
    /// ```
    #[inline]
    fn div(self, other: ComplexFloat) -> ComplexFloat {
        ComplexFloat::gaussian_rational_div_round(self, other, Nearest, Nearest).0
    }
}

impl Div<&ComplexFloat> for GaussianRational {
    type Output = ComplexFloat;

    /// Divides a [`GaussianRational`] by a [`ComplexFloat`], taking the first by value and the
    /// second by reference. The precision of both parts of the result is the maximum of the
    /// precisions of the two parts of the [`ComplexFloat`]. The parts are rounded to nearest.
    ///
    /// $$
    /// f(x,y) = x/y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x/y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x/y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x/y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x/y)$ and $p_i$ in place of $\Re(x/y)$ and
    ///   $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the two parts of the
    /// [`ComplexFloat`].
    ///
    /// If the dividend is $a+bi$ and the divisor is $c+di$, the real part of the quotient is
    /// $(ac+bd)/(c^2+d^2)$ and the imaginary part is $(bc-ad)/(c^2+d^2)$. Each part is rounded only
    /// once. Infinities are handled as in Annex G of the C99 standard: a value with an infinite
    /// part is an infinity, even if its other part is NaN, and a [`GaussianRational`] divided by an
    /// infinity is zero. Dividing by zero multiplies the parts of the dividend by an infinity with
    /// the sign of $c$, so a zero part of the dividend gives a NaN. A zero part of the
    /// [`GaussianRational`] is treated as a positive zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::gaussian_rational_div_round`] instead. If you want to specify the precisions
    /// of the result, consider using [`ComplexFloat::gaussian_rational_div_prec`] instead. If you
    /// want both of these things, consider using [`ComplexFloat::gaussian_rational_div_prec_round`]
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of the [`ComplexFloat`] and of the [`GaussianRational`].
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    ///
    /// assert_eq!(
    ///     (GaussianRational::from_str("1/2+i/2").unwrap()
    ///         / &ComplexFloat::from_str("1.0-1.0i").unwrap())
    ///         .to_string(),
    ///     "0.50i"
    /// );
    /// assert_eq!(
    ///     (GaussianRational::from_str("1/3+i/7").unwrap()
    ///         / &ComplexFloat::from_str("0.33333333").unwrap())
    ///         .to_string(),
    ///     "1.000000015+0.4285714366i"
    /// );
    /// assert_eq!(
    ///     (GaussianRational::from_str("1/3").unwrap()
    ///         / &ComplexFloat::from_str("Infinity+NaN*i").unwrap())
    ///         .to_string(),
    ///     "0.0"
    /// );
    /// ```
    #[inline]
    fn div(self, other: &ComplexFloat) -> ComplexFloat {
        ComplexFloat::gaussian_rational_div_round_val_ref(self, other, Nearest, Nearest).0
    }
}

impl Div<ComplexFloat> for &GaussianRational {
    type Output = ComplexFloat;

    /// Divides a [`GaussianRational`] by a [`ComplexFloat`], taking the first by reference and the
    /// second by value. The precision of both parts of the result is the maximum of the precisions
    /// of the two parts of the [`ComplexFloat`]. The parts are rounded to nearest.
    ///
    /// $$
    /// f(x,y) = x/y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x/y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x/y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x/y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x/y)$ and $p_i$ in place of $\Re(x/y)$ and
    ///   $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the two parts of the
    /// [`ComplexFloat`].
    ///
    /// If the dividend is $a+bi$ and the divisor is $c+di$, the real part of the quotient is
    /// $(ac+bd)/(c^2+d^2)$ and the imaginary part is $(bc-ad)/(c^2+d^2)$. Each part is rounded only
    /// once. Infinities are handled as in Annex G of the C99 standard: a value with an infinite
    /// part is an infinity, even if its other part is NaN, and a [`GaussianRational`] divided by an
    /// infinity is zero. Dividing by zero multiplies the parts of the dividend by an infinity with
    /// the sign of $c$, so a zero part of the dividend gives a NaN. A zero part of the
    /// [`GaussianRational`] is treated as a positive zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::gaussian_rational_div_round`] instead. If you want to specify the precisions
    /// of the result, consider using [`ComplexFloat::gaussian_rational_div_prec`] instead. If you
    /// want both of these things, consider using [`ComplexFloat::gaussian_rational_div_prec_round`]
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of the [`ComplexFloat`] and of the [`GaussianRational`].
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    ///
    /// assert_eq!(
    ///     (&GaussianRational::from_str("1/2+i/2").unwrap()
    ///         / ComplexFloat::from_str("1.0-1.0i").unwrap())
    ///     .to_string(),
    ///     "0.50i"
    /// );
    /// assert_eq!(
    ///     (&GaussianRational::from_str("1/3+i/7").unwrap()
    ///         / ComplexFloat::from_str("0.33333333").unwrap())
    ///     .to_string(),
    ///     "1.000000015+0.4285714366i"
    /// );
    /// assert_eq!(
    ///     (&GaussianRational::from_str("1/3").unwrap()
    ///         / ComplexFloat::from_str("Infinity+NaN*i").unwrap())
    ///     .to_string(),
    ///     "0.0"
    /// );
    /// ```
    #[inline]
    fn div(self, other: ComplexFloat) -> ComplexFloat {
        ComplexFloat::gaussian_rational_div_round_ref_val(self, other, Nearest, Nearest).0
    }
}

impl Div<&ComplexFloat> for &GaussianRational {
    type Output = ComplexFloat;

    /// Divides a [`GaussianRational`] by a [`ComplexFloat`], taking both by reference. The
    /// precision of both parts of the result is the maximum of the precisions of the two parts of
    /// the [`ComplexFloat`]. The parts are rounded to nearest.
    ///
    /// $$
    /// f(x,y) = x/y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x/y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x/y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x/y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x/y)$ and $p_i$ in place of $\Re(x/y)$ and
    ///   $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the two parts of the
    /// [`ComplexFloat`].
    ///
    /// If the dividend is $a+bi$ and the divisor is $c+di$, the real part of the quotient is
    /// $(ac+bd)/(c^2+d^2)$ and the imaginary part is $(bc-ad)/(c^2+d^2)$. Each part is rounded only
    /// once. Infinities are handled as in Annex G of the C99 standard: a value with an infinite
    /// part is an infinity, even if its other part is NaN, and a [`GaussianRational`] divided by an
    /// infinity is zero. Dividing by zero multiplies the parts of the dividend by an infinity with
    /// the sign of $c$, so a zero part of the dividend gives a NaN. A zero part of the
    /// [`GaussianRational`] is treated as a positive zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::gaussian_rational_div_round`] instead. If you want to specify the precisions
    /// of the result, consider using [`ComplexFloat::gaussian_rational_div_prec`] instead. If you
    /// want both of these things, consider using [`ComplexFloat::gaussian_rational_div_prec_round`]
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of the [`ComplexFloat`] and of the [`GaussianRational`].
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    ///
    /// assert_eq!(
    ///     (&GaussianRational::from_str("1/2+i/2").unwrap()
    ///         / &ComplexFloat::from_str("1.0-1.0i").unwrap())
    ///         .to_string(),
    ///     "0.50i"
    /// );
    /// assert_eq!(
    ///     (&GaussianRational::from_str("1/3+i/7").unwrap()
    ///         / &ComplexFloat::from_str("0.33333333").unwrap())
    ///         .to_string(),
    ///     "1.000000015+0.4285714366i"
    /// );
    /// assert_eq!(
    ///     (&GaussianRational::from_str("1/3").unwrap()
    ///         / &ComplexFloat::from_str("Infinity+NaN*i").unwrap())
    ///         .to_string(),
    ///     "0.0"
    /// );
    /// ```
    #[inline]
    fn div(self, other: &ComplexFloat) -> ComplexFloat {
        ComplexFloat::gaussian_rational_div_round_ref_ref(self, other, Nearest, Nearest).0
    }
}
