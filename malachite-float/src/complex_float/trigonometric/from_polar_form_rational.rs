// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::complex_big_exponent_float::trigonometric::from_polar_form::unrounded_from_polar_form;
use crate::{ComplexFloat, Float};
use core::cmp::Ordering::{self, *};
use malachite_base::num::basic::traits::{NaN, NegativeZero, Zero};
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_q::Rational;

// The angle is in radians if u is `None` and in uths of a turn otherwise.
fn from_polar_form_rational_helper(
    r: &Rational,
    theta: &Rational,
    u: Option<u64>,
    (prec_re, prec_im): (u64, u64),
    (rm_re, rm_im): (RoundingMode, RoundingMode),
) -> (ComplexFloat, Ordering, Ordering) {
    assert_ne!(prec_re, 0);
    assert_ne!(prec_im, 0);
    if *r == 0u32 {
        return (ComplexFloat::ZERO, Equal, Equal);
    } else if u == Some(0) {
        return (ComplexFloat::NAN, Equal, Equal);
    }
    let z = unrounded_from_polar_form(r, theta, u, (prec_re, prec_im));
    // A zero part is a product of r and an exact zero: a cosine, which is positive, or a sine,
    // which has the sign of theta.
    let part = |z: BigExponentFloat, negative: bool, prec: u64, rm: RoundingMode| {
        if z != 0u32 {
            Float::from_big_exponent_float_prec_round(z, prec, rm)
        } else if negative {
            (Float::NEGATIVE_ZERO, Equal)
        } else {
            (Float::ZERO, Equal)
        }
    };
    let r_is_negative = *r < 0u32;
    let theta_is_negative = *theta < 0u32;
    let (real, o_re) = part(z.real, r_is_negative, prec_re, rm_re);
    let (imaginary, o_im) = part(
        z.imaginary,
        *theta != 0u32 && r_is_negative != theta_is_negative,
        prec_im,
        rm_im,
    );
    (ComplexFloat { real, imaginary }, o_re, o_im)
}

impl ComplexFloat {
    /// Computes the complex number whose absolute value and argument are [`Rational`]s, with the
    /// argument in radians, rounding each part of the result: the real part to `prec_re` bits with
    /// `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`, and returning the result as
    /// a [`ComplexFloat`]. The [`Rational`]s are taken by value. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded result are less
    /// than, equal to, or greater than those of the exact result.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(r,\theta,p_r,p_i,m_r,m_i) =
    /// r\cos\theta+r\sin\thetai+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// The errors $\varepsilon_r$ and $\varepsilon_i$ are bounded as for
    /// [`ComplexFloat::from_polar_form_prec_round`].
    ///
    /// The [`Rational`]s are not rounded first, so each part of the result is rounded only once.
    /// $r$ may be negative; the result is then the opposite of the result for $-r$. If $r=0$, the
    /// result is 0. If the sine or cosine is zero, but $\theta$ is not, the sign of the
    /// corresponding zero part is that of the product of $r$ and $\theta$ (for the imaginary part)
    /// or of $r$ (for the real part); other zeros are positive. Overflow and underflow are handled
    /// as in [`ComplexFloat::from_polar_form_prec_round`].
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::from_polar_form_rational_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is
    /// `max(r.significant_bits(), theta.significant_bits())`.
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
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let r = Rational::from_str("7/5").unwrap();
    /// let theta = Rational::from_str("2/3").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexFloat::from_polar_form_rational_prec_round(
    ///     r.clone(),
    ///     theta.clone(),
    ///     5,
    ///     20,
    ///     Floor,
    ///     Ceiling,
    /// );
    /// assert_eq!(z.to_string(), "1.06+0.86571789i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::from_polar_form_rational_prec_round(r, theta, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "1.1002426+0.875i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn from_polar_form_rational_prec_round(
        r: Rational,
        theta: Rational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        from_polar_form_rational_helper(&r, &theta, None, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes the complex number whose absolute value and argument are [`Rational`]s, with the
    /// argument in radians, rounding each part of the result: the real part to `prec_re` bits with
    /// `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`, and returning the result as
    /// a [`ComplexFloat`]. The [`Rational`]s are taken by reference. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded result are less
    /// than, equal to, or greater than those of the exact result.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(r,\theta,p_r,p_i,m_r,m_i) =
    /// r\cos\theta+r\sin\thetai+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// The errors $\varepsilon_r$ and $\varepsilon_i$ are bounded as for
    /// [`ComplexFloat::from_polar_form_prec_round`].
    ///
    /// The [`Rational`]s are not rounded first, so each part of the result is rounded only once.
    /// $r$ may be negative; the result is then the opposite of the result for $-r$. If $r=0$, the
    /// result is 0. If the sine or cosine is zero, but $\theta$ is not, the sign of the
    /// corresponding zero part is that of the product of $r$ and $\theta$ (for the imaginary part)
    /// or of $r$ (for the real part); other zeros are positive. Overflow and underflow are handled
    /// as in [`ComplexFloat::from_polar_form_prec_round`].
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::from_polar_form_rational_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is
    /// `max(r.significant_bits(), theta.significant_bits())`.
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
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let r = Rational::from_str("7/5").unwrap();
    /// let theta = Rational::from_str("2/3").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexFloat::from_polar_form_rational_prec_round_ref(
    ///     &r, &theta, 5, 20, Floor, Ceiling,
    /// );
    /// assert_eq!(z.to_string(), "1.06+0.86571789i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::from_polar_form_rational_prec_round_ref(
    ///     &r, &theta, 20, 5, Nearest, Nearest,
    /// );
    /// assert_eq!(z.to_string(), "1.1002426+0.875i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn from_polar_form_rational_prec_round_ref(
        r: &Rational,
        theta: &Rational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        from_polar_form_rational_helper(r, theta, None, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes the complex number whose absolute value and argument are [`Rational`]s, with the
    /// argument in radians, rounding the real part of the result to the nearest value with
    /// `prec_re` bits, and the imaginary part to the nearest value with `prec_im` bits, and
    /// returning the result as a [`ComplexFloat`]. The [`Rational`]s are taken by value. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded result are less than, equal to, or greater than those of the exact result.
    ///
    /// $$
    /// f(r,\theta,p_r,p_i) =
    /// r\cos\theta+r\sin\thetai+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// The errors $\varepsilon_r$ and $\varepsilon_i$ are bounded as for
    /// [`ComplexFloat::from_polar_form_prec`].
    ///
    /// The [`Rational`]s are not rounded first, so each part of the result is rounded only once.
    /// $r$ may be negative; the result is then the opposite of the result for $-r$. If $r=0$, the
    /// result is 0. If the sine or cosine is zero, but $\theta$ is not, the sign of the
    /// corresponding zero part is that of the product of $r$ and $\theta$ (for the imaginary part)
    /// or of $r$ (for the real part); other zeros are positive. Overflow and underflow are handled
    /// as in [`ComplexFloat::from_polar_form_prec_round`].
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::from_polar_form_rational_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is
    /// `max(r.significant_bits(), theta.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let r = Rational::from_str("7/5").unwrap();
    /// let theta = Rational::from_str("2/3").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::from_polar_form_rational_prec(r.clone(), theta.clone(), 5, 20);
    /// assert_eq!(z.to_string(), "1.12+0.86571789i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::from_polar_form_rational_prec(r, theta, 20, 5);
    /// assert_eq!(z.to_string(), "1.1002426+0.875i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn from_polar_form_rational_prec(
        r: Rational,
        theta: Rational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        from_polar_form_rational_helper(&r, &theta, None, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes the complex number whose absolute value and argument are [`Rational`]s, with the
    /// argument in radians, rounding the real part of the result to the nearest value with
    /// `prec_re` bits, and the imaginary part to the nearest value with `prec_im` bits, and
    /// returning the result as a [`ComplexFloat`]. The [`Rational`]s are taken by reference. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded result are less than, equal to, or greater than those of the exact result.
    ///
    /// $$
    /// f(r,\theta,p_r,p_i) =
    /// r\cos\theta+r\sin\thetai+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// The errors $\varepsilon_r$ and $\varepsilon_i$ are bounded as for
    /// [`ComplexFloat::from_polar_form_prec`].
    ///
    /// The [`Rational`]s are not rounded first, so each part of the result is rounded only once.
    /// $r$ may be negative; the result is then the opposite of the result for $-r$. If $r=0$, the
    /// result is 0. If the sine or cosine is zero, but $\theta$ is not, the sign of the
    /// corresponding zero part is that of the product of $r$ and $\theta$ (for the imaginary part)
    /// or of $r$ (for the real part); other zeros are positive. Overflow and underflow are handled
    /// as in [`ComplexFloat::from_polar_form_prec_round`].
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::from_polar_form_rational_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is
    /// `max(r.significant_bits(), theta.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let r = Rational::from_str("7/5").unwrap();
    /// let theta = Rational::from_str("2/3").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexFloat::from_polar_form_rational_prec_ref(&r, &theta, 5, 20);
    /// assert_eq!(z.to_string(), "1.12+0.86571789i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::from_polar_form_rational_prec_ref(&r, &theta, 20, 5);
    /// assert_eq!(z.to_string(), "1.1002426+0.875i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn from_polar_form_rational_prec_ref(
        r: &Rational,
        theta: &Rational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        from_polar_form_rational_helper(r, theta, None, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes the complex number whose absolute value and argument are [`Rational`]s, with the
    /// argument measured in $u$ths of a turn, rounding each part of the result: the real part to
    /// `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`, and
    /// returning the result as a [`ComplexFloat`]. The [`Rational`]s are taken by value. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded result are less than, equal to, or greater than those of the exact result.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(r,\theta,u,p_r,p_i,m_r,m_i) =
    /// r\cos(2\pi\theta/u)+r\sin(2\pi\theta/u)i+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// The errors $\varepsilon_r$ and $\varepsilon_i$ are bounded as for
    /// [`ComplexFloat::from_polar_form_with_period_prec_round`].
    ///
    /// The [`Rational`]s are not rounded first, so each part of the result is rounded only once.
    /// $r$ may be negative; the result is then the opposite of the result for $-r$. If $r=0$, the
    /// result is 0. If $u=0$ and $r\neq 0$, both parts of the result are NaN. If the sine or cosine
    /// is zero, but $\theta$ is not, the sign of the corresponding zero part is that of the product
    /// of $r$ and $\theta$ (for the imaginary part) or of $r$ (for the real part); other zeros are
    /// positive. Overflow and underflow are handled as in
    /// [`ComplexFloat::from_polar_form_with_period_prec_round`].
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::from_polar_form_with_period_rational_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is
    /// `max(r.significant_bits(), theta.significant_bits())`.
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
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// // a sixth of a turn: the real part is exactly 1
    /// let r = Rational::from_str("2").unwrap();
    /// let theta = Rational::from_str("60").unwrap();
    /// let (z, o_re, o_im) = ComplexFloat::from_polar_form_with_period_rational_prec_round(
    ///     r, theta, 360, 1, 20, Exact, Nearest,
    /// );
    /// assert_eq!(z.to_string(), "1.0+1.7320499i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Less);
    ///
    /// let r = Rational::from_str("7/5").unwrap();
    /// let theta = Rational::from_str("200/3").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexFloat::from_polar_form_with_period_rational_prec_round(
    ///     r.clone(),
    ///     theta.clone(),
    ///     360,
    ///     5,
    ///     20,
    ///     Floor,
    ///     Ceiling,
    /// );
    /// assert_eq!(z.to_string(), "0.531+1.2855034i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::from_polar_form_with_period_rational_prec_round(
    ///     r, theta, 360, 20, 5, Nearest, Nearest,
    /// );
    /// assert_eq!(z.to_string(), "0.55451202+1.31i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn from_polar_form_with_period_rational_prec_round(
        r: Rational,
        theta: Rational,
        u: u64,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        from_polar_form_rational_helper(&r, &theta, Some(u), (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes the complex number whose absolute value and argument are [`Rational`]s, with the
    /// argument measured in $u$ths of a turn, rounding each part of the result: the real part to
    /// `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`, and
    /// returning the result as a [`ComplexFloat`]. The [`Rational`]s are taken by reference. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded result are less than, equal to, or greater than those of the exact result.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(r,\theta,u,p_r,p_i,m_r,m_i) =
    /// r\cos(2\pi\theta/u)+r\sin(2\pi\theta/u)i+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// The errors $\varepsilon_r$ and $\varepsilon_i$ are bounded as for
    /// [`ComplexFloat::from_polar_form_with_period_prec_round`].
    ///
    /// The [`Rational`]s are not rounded first, so each part of the result is rounded only once.
    /// $r$ may be negative; the result is then the opposite of the result for $-r$. If $r=0$, the
    /// result is 0. If $u=0$ and $r\neq 0$, both parts of the result are NaN. If the sine or cosine
    /// is zero, but $\theta$ is not, the sign of the corresponding zero part is that of the product
    /// of $r$ and $\theta$ (for the imaginary part) or of $r$ (for the real part); other zeros are
    /// positive. Overflow and underflow are handled as in
    /// [`ComplexFloat::from_polar_form_with_period_prec_round`].
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::from_polar_form_with_period_rational_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is
    /// `max(r.significant_bits(), theta.significant_bits())`.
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
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// // a sixth of a turn: the real part is exactly 1
    /// let r = Rational::from_str("2").unwrap();
    /// let theta = Rational::from_str("60").unwrap();
    /// let (z, o_re, o_im) = ComplexFloat::from_polar_form_with_period_rational_prec_round_ref(
    ///     &r, &theta, 360, 1, 20, Exact, Nearest,
    /// );
    /// assert_eq!(z.to_string(), "1.0+1.7320499i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Less);
    ///
    /// let r = Rational::from_str("7/5").unwrap();
    /// let theta = Rational::from_str("200/3").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexFloat::from_polar_form_with_period_rational_prec_round_ref(
    ///     &r, &theta, 360, 5, 20, Floor, Ceiling,
    /// );
    /// assert_eq!(z.to_string(), "0.531+1.2855034i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::from_polar_form_with_period_rational_prec_round_ref(
    ///     &r, &theta, 360, 20, 5, Nearest, Nearest,
    /// );
    /// assert_eq!(z.to_string(), "0.55451202+1.31i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn from_polar_form_with_period_rational_prec_round_ref(
        r: &Rational,
        theta: &Rational,
        u: u64,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        from_polar_form_rational_helper(r, theta, Some(u), (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes the complex number whose absolute value and argument are [`Rational`]s, with the
    /// argument measured in $u$ths of a turn, rounding the real part of the result to the nearest
    /// value with `prec_re` bits, and the imaginary part to the nearest value with `prec_im` bits,
    /// and returning the result as a [`ComplexFloat`]. The [`Rational`]s are taken by value. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded result are less than, equal to, or greater than those of the exact result.
    ///
    /// $$
    /// f(r,\theta,u,p_r,p_i) =
    /// r\cos(2\pi\theta/u)+r\sin(2\pi\theta/u)i+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// The errors $\varepsilon_r$ and $\varepsilon_i$ are bounded as for
    /// [`ComplexFloat::from_polar_form_with_period_prec`].
    ///
    /// The [`Rational`]s are not rounded first, so each part of the result is rounded only once.
    /// $r$ may be negative; the result is then the opposite of the result for $-r$. If $r=0$, the
    /// result is 0. If $u=0$ and $r\neq 0$, both parts of the result are NaN. If the sine or cosine
    /// is zero, but $\theta$ is not, the sign of the corresponding zero part is that of the product
    /// of $r$ and $\theta$ (for the imaginary part) or of $r$ (for the real part); other zeros are
    /// positive. Overflow and underflow are handled as in
    /// [`ComplexFloat::from_polar_form_with_period_prec_round`].
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::from_polar_form_with_period_rational_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is
    /// `max(r.significant_bits(), theta.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// // a sixth of a turn: the real part is exactly 1
    /// let r = Rational::from_str("2").unwrap();
    /// let theta = Rational::from_str("60").unwrap();
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::from_polar_form_with_period_rational_prec(r, theta, 360, 1, 20);
    /// assert_eq!(z.to_string(), "1.0+1.7320499i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Less);
    ///
    /// let r = Rational::from_str("7/5").unwrap();
    /// let theta = Rational::from_str("200/3").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexFloat::from_polar_form_with_period_rational_prec(
    ///     r.clone(),
    ///     theta.clone(),
    ///     360,
    ///     5,
    ///     20,
    /// );
    /// assert_eq!(z.to_string(), "0.562+1.2855034i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::from_polar_form_with_period_rational_prec(r, theta, 360, 20, 5);
    /// assert_eq!(z.to_string(), "0.55451202+1.31i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn from_polar_form_with_period_rational_prec(
        r: Rational,
        theta: Rational,
        u: u64,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        from_polar_form_rational_helper(&r, &theta, Some(u), (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes the complex number whose absolute value and argument are [`Rational`]s, with the
    /// argument measured in $u$ths of a turn, rounding the real part of the result to the nearest
    /// value with `prec_re` bits, and the imaginary part to the nearest value with `prec_im` bits,
    /// and returning the result as a [`ComplexFloat`]. The [`Rational`]s are taken by reference.
    /// Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded result are less than, equal to, or greater than those of the exact result.
    ///
    /// $$
    /// f(r,\theta,u,p_r,p_i) =
    /// r\cos(2\pi\theta/u)+r\sin(2\pi\theta/u)i+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// The errors $\varepsilon_r$ and $\varepsilon_i$ are bounded as for
    /// [`ComplexFloat::from_polar_form_with_period_prec`].
    ///
    /// The [`Rational`]s are not rounded first, so each part of the result is rounded only once.
    /// $r$ may be negative; the result is then the opposite of the result for $-r$. If $r=0$, the
    /// result is 0. If $u=0$ and $r\neq 0$, both parts of the result are NaN. If the sine or cosine
    /// is zero, but $\theta$ is not, the sign of the corresponding zero part is that of the product
    /// of $r$ and $\theta$ (for the imaginary part) or of $r$ (for the real part); other zeros are
    /// positive. Overflow and underflow are handled as in
    /// [`ComplexFloat::from_polar_form_with_period_prec_round`].
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::from_polar_form_with_period_rational_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is
    /// `max(r.significant_bits(), theta.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// // a sixth of a turn: the real part is exactly 1
    /// let r = Rational::from_str("2").unwrap();
    /// let theta = Rational::from_str("60").unwrap();
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::from_polar_form_with_period_rational_prec_ref(&r, &theta, 360, 1, 20);
    /// assert_eq!(z.to_string(), "1.0+1.7320499i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Less);
    ///
    /// let r = Rational::from_str("7/5").unwrap();
    /// let theta = Rational::from_str("200/3").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::from_polar_form_with_period_rational_prec_ref(&r, &theta, 360, 5, 20);
    /// assert_eq!(z.to_string(), "0.562+1.2855034i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::from_polar_form_with_period_rational_prec_ref(&r, &theta, 360, 20, 5);
    /// assert_eq!(z.to_string(), "0.55451202+1.31i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn from_polar_form_with_period_rational_prec_ref(
        r: &Rational,
        theta: &Rational,
        u: u64,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        from_polar_form_rational_helper(r, theta, Some(u), (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes the complex number whose absolute value and argument are [`Rational`]s, with the
    /// argument measured in half-turns (multiples of $\pi$), rounding each part of the result: the
    /// real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with
    /// `rm_im`, and returning the result as a [`ComplexFloat`]. The [`Rational`]s are taken by
    /// value. Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts
    /// of the rounded result are less than, equal to, or greater than those of the exact result.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(r,\theta,p_r,p_i,m_r,m_i) =
    /// r\cos(\pi\theta)+r\sin(\pi\theta)i+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// The errors $\varepsilon_r$ and $\varepsilon_i$ are bounded as for
    /// [`ComplexFloat::from_polar_form_pi_prec_round`].
    ///
    /// The [`Rational`]s are not rounded first, so each part of the result is rounded only once.
    /// $r$ may be negative; the result is then the opposite of the result for $-r$. If $r=0$, the
    /// result is 0. If the sine or cosine is zero, but $\theta$ is not, the sign of the
    /// corresponding zero part is that of the product of $r$ and $\theta$ (for the imaginary part)
    /// or of $r$ (for the real part); other zeros are positive. Overflow and underflow are handled
    /// as in [`ComplexFloat::from_polar_form_pi_prec_round`].
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::from_polar_form_pi_rational_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is
    /// `max(r.significant_bits(), theta.significant_bits())`.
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
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// // a sixth of a turn: the real part is exactly 1
    /// let r = Rational::from_str("2").unwrap();
    /// let theta = Rational::from_str("1/3").unwrap();
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::from_polar_form_pi_rational_prec_round(r, theta, 1, 20, Exact, Nearest);
    /// assert_eq!(z.to_string(), "1.0+1.7320499i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Less);
    ///
    /// let r = Rational::from_str("7/5").unwrap();
    /// let theta = Rational::from_str("2/7").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexFloat::from_polar_form_pi_rational_prec_round(
    ///     r.clone(),
    ///     theta.clone(),
    ///     5,
    ///     20,
    ///     Floor,
    ///     Ceiling,
    /// );
    /// assert_eq!(z.to_string(), "0.844+1.0945644i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::from_polar_form_pi_rational_prec_round(r, theta, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.87288570+1.12i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn from_polar_form_pi_rational_prec_round(
        r: Rational,
        theta: Rational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        from_polar_form_rational_helper(&r, &theta, Some(2), (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes the complex number whose absolute value and argument are [`Rational`]s, with the
    /// argument measured in half-turns (multiples of $\pi$), rounding each part of the result: the
    /// real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with
    /// `rm_im`, and returning the result as a [`ComplexFloat`]. The [`Rational`]s are taken by
    /// reference. Two [`Ordering`]s are also returned, indicating whether the real and imaginary
    /// parts of the rounded result are less than, equal to, or greater than those of the exact
    /// result.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(r,\theta,p_r,p_i,m_r,m_i) =
    /// r\cos(\pi\theta)+r\sin(\pi\theta)i+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// The errors $\varepsilon_r$ and $\varepsilon_i$ are bounded as for
    /// [`ComplexFloat::from_polar_form_pi_prec_round`].
    ///
    /// The [`Rational`]s are not rounded first, so each part of the result is rounded only once.
    /// $r$ may be negative; the result is then the opposite of the result for $-r$. If $r=0$, the
    /// result is 0. If the sine or cosine is zero, but $\theta$ is not, the sign of the
    /// corresponding zero part is that of the product of $r$ and $\theta$ (for the imaginary part)
    /// or of $r$ (for the real part); other zeros are positive. Overflow and underflow are handled
    /// as in [`ComplexFloat::from_polar_form_pi_prec_round`].
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::from_polar_form_pi_rational_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is
    /// `max(r.significant_bits(), theta.significant_bits())`.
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
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// // a sixth of a turn: the real part is exactly 1
    /// let r = Rational::from_str("2").unwrap();
    /// let theta = Rational::from_str("1/3").unwrap();
    /// let (z, o_re, o_im) = ComplexFloat::from_polar_form_pi_rational_prec_round_ref(
    ///     &r, &theta, 1, 20, Exact, Nearest,
    /// );
    /// assert_eq!(z.to_string(), "1.0+1.7320499i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Less);
    ///
    /// let r = Rational::from_str("7/5").unwrap();
    /// let theta = Rational::from_str("2/7").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexFloat::from_polar_form_pi_rational_prec_round_ref(
    ///     &r, &theta, 5, 20, Floor, Ceiling,
    /// );
    /// assert_eq!(z.to_string(), "0.844+1.0945644i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::from_polar_form_pi_rational_prec_round_ref(
    ///     &r, &theta, 20, 5, Nearest, Nearest,
    /// );
    /// assert_eq!(z.to_string(), "0.87288570+1.12i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn from_polar_form_pi_rational_prec_round_ref(
        r: &Rational,
        theta: &Rational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        from_polar_form_rational_helper(r, theta, Some(2), (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes the complex number whose absolute value and argument are [`Rational`]s, with the
    /// argument measured in half-turns (multiples of $\pi$), rounding the real part of the result
    /// to the nearest value with `prec_re` bits, and the imaginary part to the nearest value with
    /// `prec_im` bits, and returning the result as a [`ComplexFloat`]. The [`Rational`]s are taken
    /// by value. Two [`Ordering`]s are also returned, indicating whether the real and imaginary
    /// parts of the rounded result are less than, equal to, or greater than those of the exact
    /// result.
    ///
    /// $$
    /// f(r,\theta,p_r,p_i) =
    /// r\cos(\pi\theta)+r\sin(\pi\theta)i+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// The errors $\varepsilon_r$ and $\varepsilon_i$ are bounded as for
    /// [`ComplexFloat::from_polar_form_pi_prec`].
    ///
    /// The [`Rational`]s are not rounded first, so each part of the result is rounded only once.
    /// $r$ may be negative; the result is then the opposite of the result for $-r$. If $r=0$, the
    /// result is 0. If the sine or cosine is zero, but $\theta$ is not, the sign of the
    /// corresponding zero part is that of the product of $r$ and $\theta$ (for the imaginary part)
    /// or of $r$ (for the real part); other zeros are positive. Overflow and underflow are handled
    /// as in [`ComplexFloat::from_polar_form_pi_prec_round`].
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::from_polar_form_pi_rational_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is
    /// `max(r.significant_bits(), theta.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// // a sixth of a turn: the real part is exactly 1
    /// let r = Rational::from_str("2").unwrap();
    /// let theta = Rational::from_str("1/3").unwrap();
    /// let (z, o_re, o_im) = ComplexFloat::from_polar_form_pi_rational_prec(r, theta, 1, 20);
    /// assert_eq!(z.to_string(), "1.0+1.7320499i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Less);
    ///
    /// let r = Rational::from_str("7/5").unwrap();
    /// let theta = Rational::from_str("2/7").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::from_polar_form_pi_rational_prec(r.clone(), theta.clone(), 5, 20);
    /// assert_eq!(z.to_string(), "0.875+1.0945644i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::from_polar_form_pi_rational_prec(r, theta, 20, 5);
    /// assert_eq!(z.to_string(), "0.87288570+1.12i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn from_polar_form_pi_rational_prec(
        r: Rational,
        theta: Rational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        from_polar_form_rational_helper(&r, &theta, Some(2), (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes the complex number whose absolute value and argument are [`Rational`]s, with the
    /// argument measured in half-turns (multiples of $\pi$), rounding the real part of the result
    /// to the nearest value with `prec_re` bits, and the imaginary part to the nearest value with
    /// `prec_im` bits, and returning the result as a [`ComplexFloat`]. The [`Rational`]s are taken
    /// by reference. Two [`Ordering`]s are also returned, indicating whether the real and imaginary
    /// parts of the rounded result are less than, equal to, or greater than those of the exact
    /// result.
    ///
    /// $$
    /// f(r,\theta,p_r,p_i) =
    /// r\cos(\pi\theta)+r\sin(\pi\theta)i+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// The errors $\varepsilon_r$ and $\varepsilon_i$ are bounded as for
    /// [`ComplexFloat::from_polar_form_pi_prec`].
    ///
    /// The [`Rational`]s are not rounded first, so each part of the result is rounded only once.
    /// $r$ may be negative; the result is then the opposite of the result for $-r$. If $r=0$, the
    /// result is 0. If the sine or cosine is zero, but $\theta$ is not, the sign of the
    /// corresponding zero part is that of the product of $r$ and $\theta$ (for the imaginary part)
    /// or of $r$ (for the real part); other zeros are positive. Overflow and underflow are handled
    /// as in [`ComplexFloat::from_polar_form_pi_prec_round`].
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::from_polar_form_pi_rational_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is
    /// `max(r.significant_bits(), theta.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// // a sixth of a turn: the real part is exactly 1
    /// let r = Rational::from_str("2").unwrap();
    /// let theta = Rational::from_str("1/3").unwrap();
    /// let (z, o_re, o_im) = ComplexFloat::from_polar_form_pi_rational_prec_ref(&r, &theta, 1, 20);
    /// assert_eq!(z.to_string(), "1.0+1.7320499i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Less);
    ///
    /// let r = Rational::from_str("7/5").unwrap();
    /// let theta = Rational::from_str("2/7").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexFloat::from_polar_form_pi_rational_prec_ref(&r, &theta, 5, 20);
    /// assert_eq!(z.to_string(), "0.875+1.0945644i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::from_polar_form_pi_rational_prec_ref(&r, &theta, 20, 5);
    /// assert_eq!(z.to_string(), "0.87288570+1.12i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn from_polar_form_pi_rational_prec_ref(
        r: &Rational,
        theta: &Rational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        from_polar_form_rational_helper(r, theta, Some(2), (prec_re, prec_im), (Nearest, Nearest))
    }
}
