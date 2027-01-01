// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::Float;
use crate::big_exponent_float::BigExponentFloat;
use crate::big_exponent_float::trigonometric::sin_cos::{
    TrigFunction, trig_rational_helper, trig_with_period_rational_helper,
};
use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::rounding::{
    nudged, refine, unrounded_rational, working_prec,
};
use crate::complex_big_exponent_float::trigonometric::from_polar_form::{
    cos_error_exponent, from_float_sin_and_cos,
};
use core::cmp::Ordering::{self, *};
use core::cmp::max;
use malachite_base::num::basic::traits::{NaN, One, Zero};
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::integer::Integer;
use malachite_q::Rational;

// The sine or cosine of an angle, in radians if u is `None` and in uths of a turn otherwise.
fn trig_rational(
    f: TrigFunction,
    theta: &Rational,
    u: Option<u64>,
    prec: u64,
) -> (BigExponentFloat, Ordering) {
    match u {
        None => trig_rational_helper(f, theta, prec, Nearest, true),
        Some(u) => trig_with_period_rational_helper(f, theta, u, prec, Nearest, true),
    }
}

// The cosine and sine of a nonzero angle, in that order
pub(crate) fn cos_and_sin_rational(
    theta: &Rational,
    u: Option<u64>,
    prec: u64,
) -> [(BigExponentFloat, Ordering); 2] {
    from_float_sin_and_cos(match u {
        None => Float::sin_cos_rational_prec_ref(theta, prec),
        Some(u) => Float::sin_cos_with_period_rational_prec_ref(theta, u, prec),
    })
    // A result can only be out of `Float`'s range if the angle has about a billion bits.
    .unwrap_or_else(|| {
        [TrigFunction::Cos, TrigFunction::Sin].map(|f| trig_rational(f, theta, u, prec))
    })
}

// This is `unrounded_from_polar_form` for `Rational`s. r is nonzero.
//
// If the angle is tiny, the loop only takes too long if r, for the real part, or r theta, for the
// imaginary part, is dyadic. Otherwise the part is close to a number whose distance from the
// numbers with one more bit than the precision is limited by its denominator.
pub(crate) fn unrounded_from_polar_form_rational(
    r: &Rational,
    theta: &Rational,
    u: Option<u64>,
    (prec_re, prec_im): (u64, u64),
) -> ComplexBigExponentFloat {
    if *theta == 0u32 {
        return ComplexBigExponentFloat::from(unrounded_rational(r, prec_re));
    }
    let g = cos_error_exponent(Integer::from(theta.floor_log_base_2_abs() + 1), u);
    let real = if g <= -Integer::from(prec_re) {
        BigExponentFloat::try_from(r)
            .ok()
            .and_then(|r| nudged(r, true, &g, prec_re))
    } else {
        None
    };
    let g = g - Integer::ONE;
    let imaginary = if u.is_none() && g <= -Integer::from(prec_im) {
        BigExponentFloat::try_from(r * theta)
            .ok()
            .and_then(|p| nudged(p, true, &g, prec_im))
    } else {
        None
    };
    let w = working_prec(max(prec_re, prec_im));
    // Three roundings at most
    let times_r = |y: BigExponentFloat, w: u64| {
        y.mul_prec(BigExponentFloat::from_rational_prec_ref(r, w).0, w)
            .0
    };
    let part = |f: TrigFunction, start: Option<(BigExponentFloat, Ordering)>, prec: u64| {
        let (y, o) = start.unwrap_or_else(|| trig_rational(f, theta, u, w));
        if o == Equal {
            return unrounded_rational(&(r * Rational::exact_from(y)), prec);
        }
        refine(times_r(y, w), prec, w, |w| {
            times_r(trig_rational(f, theta, u, w).0, w)
        })
    };
    let (cos, sin) = if real.is_none() && imaginary.is_none() {
        let [cos, sin] = cos_and_sin_rational(theta, u, w);
        (Some(cos), Some(sin))
    } else {
        (None, None)
    };
    ComplexBigExponentFloat {
        real: real.unwrap_or_else(|| part(TrigFunction::Cos, cos, prec_re)),
        imaginary: imaginary.unwrap_or_else(|| part(TrigFunction::Sin, sin, prec_im)),
    }
}

// The angle is in radians if u is `None` and in uths of a turn otherwise.
pub(crate) fn from_polar_form_rational_helper(
    r: &Rational,
    theta: &Rational,
    u: Option<u64>,
    (prec_re, prec_im): (u64, u64),
    (rm_re, rm_im): (RoundingMode, RoundingMode),
) -> (ComplexBigExponentFloat, Ordering, Ordering) {
    assert_ne!(prec_re, 0);
    assert_ne!(prec_im, 0);
    if *r == 0u32 {
        return (ComplexBigExponentFloat::ZERO, Equal, Equal);
    } else if u == Some(0) {
        return (ComplexBigExponentFloat::NAN, Equal, Equal);
    }
    unrounded_from_polar_form_rational(r, theta, u, (prec_re, prec_im))
        .round_to_prec_round(prec_re, prec_im, rm_re, rm_im)
}

impl ComplexBigExponentFloat {
    /// Computes the complex number whose absolute value and argument are [`Rational`]s, with the
    /// argument in radians, rounding each part of the result: the real part to `prec_re` bits with
    /// `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`, and returning the result as
    /// a [`ComplexBigExponentFloat`]. The [`Rational`]s are taken by value. Two [`Ordering`]s are
    /// also returned, indicating whether the real and imaginary parts of the rounded result are
    /// less than, equal to, or greater than those of the exact result.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(r,\theta,p_r,p_i,m_r,m_i) =
    /// r\cos\theta+r\sin\thetai+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// The errors $\varepsilon_r$ and $\varepsilon_i$ are bounded as for
    /// [`ComplexBigExponentFloat::from_polar_form_prec_round`].
    ///
    /// The [`Rational`]s are not rounded first, so each part of the result is rounded only once.
    /// $r$ may be negative; the result is then the opposite of the result for $-r$. If $r=0$, the
    /// result is 0.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::from_polar_form_rational_prec`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let r = Rational::from_str("7/5").unwrap();
    /// let theta = Rational::from_str("2/3").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::from_polar_form_rational_prec_round(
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
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::from_polar_form_rational_prec_round(
    ///     r, theta, 20, 5, Nearest, Nearest,
    /// );
    /// assert_eq!(z.to_string(), "1.100243+0.88i");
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
    /// a [`ComplexBigExponentFloat`]. The [`Rational`]s are taken by reference. Two [`Ordering`]s
    /// are also returned, indicating whether the real and imaginary parts of the rounded result are
    /// less than, equal to, or greater than those of the exact result.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(r,\theta,p_r,p_i,m_r,m_i) =
    /// r\cos\theta+r\sin\thetai+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// The errors $\varepsilon_r$ and $\varepsilon_i$ are bounded as for
    /// [`ComplexBigExponentFloat::from_polar_form_prec_round`].
    ///
    /// The [`Rational`]s are not rounded first, so each part of the result is rounded only once.
    /// $r$ may be negative; the result is then the opposite of the result for $-r$. If $r=0$, the
    /// result is 0.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::from_polar_form_rational_prec`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let r = Rational::from_str("7/5").unwrap();
    /// let theta = Rational::from_str("2/3").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::from_polar_form_rational_prec_round_ref(
    ///     &r, &theta, 5, 20, Floor, Ceiling,
    /// );
    /// assert_eq!(z.to_string(), "1.06+0.86571789i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::from_polar_form_rational_prec_round_ref(
    ///     &r, &theta, 20, 5, Nearest, Nearest,
    /// );
    /// assert_eq!(z.to_string(), "1.100243+0.88i");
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
    /// returning the result as a [`ComplexBigExponentFloat`]. The [`Rational`]s are taken by value.
    /// Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded result are less than, equal to, or greater than those of the exact result.
    ///
    /// $$
    /// f(r,\theta,p_r,p_i) =
    /// r\cos\theta+r\sin\thetai+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// The errors $\varepsilon_r$ and $\varepsilon_i$ are bounded as for
    /// [`ComplexBigExponentFloat::from_polar_form_prec`].
    ///
    /// The [`Rational`]s are not rounded first, so each part of the result is rounded only once.
    /// $r$ may be negative; the result is then the opposite of the result for $-r$. If $r=0$, the
    /// result is 0.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::from_polar_form_rational_prec_round`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let r = Rational::from_str("7/5").unwrap();
    /// let theta = Rational::from_str("2/3").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::from_polar_form_rational_prec(r.clone(), theta.clone(), 5, 20);
    /// assert_eq!(z.to_string(), "1.12+0.86571789i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::from_polar_form_rational_prec(r, theta, 20, 5);
    /// assert_eq!(z.to_string(), "1.100243+0.88i");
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
    /// returning the result as a [`ComplexBigExponentFloat`]. The [`Rational`]s are taken by
    /// reference. Two [`Ordering`]s are also returned, indicating whether the real and imaginary
    /// parts of the rounded result are less than, equal to, or greater than those of the exact
    /// result.
    ///
    /// $$
    /// f(r,\theta,p_r,p_i) =
    /// r\cos\theta+r\sin\thetai+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// The errors $\varepsilon_r$ and $\varepsilon_i$ are bounded as for
    /// [`ComplexBigExponentFloat::from_polar_form_prec`].
    ///
    /// The [`Rational`]s are not rounded first, so each part of the result is rounded only once.
    /// $r$ may be negative; the result is then the opposite of the result for $-r$. If $r=0$, the
    /// result is 0.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::from_polar_form_rational_prec_round`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let r = Rational::from_str("7/5").unwrap();
    /// let theta = Rational::from_str("2/3").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::from_polar_form_rational_prec_ref(&r, &theta, 5, 20);
    /// assert_eq!(z.to_string(), "1.12+0.86571789i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::from_polar_form_rational_prec_ref(&r, &theta, 20, 5);
    /// assert_eq!(z.to_string(), "1.100243+0.88i");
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
    /// returning the result as a [`ComplexBigExponentFloat`]. The [`Rational`]s are taken by value.
    /// Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded result are less than, equal to, or greater than those of the exact result.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(r,\theta,u,p_r,p_i,m_r,m_i) =
    /// r\cos(2\pi\theta/u)+r\sin(2\pi\theta/u)i+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// The errors $\varepsilon_r$ and $\varepsilon_i$ are bounded as for
    /// [`ComplexBigExponentFloat::from_polar_form_with_period_prec_round`].
    ///
    /// The [`Rational`]s are not rounded first, so each part of the result is rounded only once.
    /// $r$ may be negative; the result is then the opposite of the result for $-r$. If $r=0$, the
    /// result is 0. If $u=0$ and $r\neq 0$, both parts of the result are NaN.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::from_polar_form_with_period_rational_prec`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// // a sixth of a turn: the real part is exactly 1
    /// let r = Rational::from_str("2").unwrap();
    /// let theta = Rational::from_str("60").unwrap();
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::from_polar_form_with_period_rational_prec_round(
    ///         r, theta, 360, 1, 20, Exact, Nearest,
    ///     );
    /// assert_eq!(z.to_string(), "1.0+1.7320499i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Less);
    ///
    /// let r = Rational::from_str("7/5").unwrap();
    /// let theta = Rational::from_str("200/3").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::from_polar_form_with_period_rational_prec_round(
    ///         r.clone(),
    ///         theta.clone(),
    ///         360,
    ///         5,
    ///         20,
    ///         Floor,
    ///         Ceiling,
    ///     );
    /// assert_eq!(z.to_string(), "0.531+1.285503i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::from_polar_form_with_period_rational_prec_round(
    ///         r, theta, 360, 20, 5, Nearest, Nearest,
    ///     );
    /// assert_eq!(z.to_string(), "0.5545120+1.31i");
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
    /// returning the result as a [`ComplexBigExponentFloat`]. The [`Rational`]s are taken by
    /// reference. Two [`Ordering`]s are also returned, indicating whether the real and imaginary
    /// parts of the rounded result are less than, equal to, or greater than those of the exact
    /// result.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(r,\theta,u,p_r,p_i,m_r,m_i) =
    /// r\cos(2\pi\theta/u)+r\sin(2\pi\theta/u)i+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// The errors $\varepsilon_r$ and $\varepsilon_i$ are bounded as for
    /// [`ComplexBigExponentFloat::from_polar_form_with_period_prec_round`].
    ///
    /// The [`Rational`]s are not rounded first, so each part of the result is rounded only once.
    /// $r$ may be negative; the result is then the opposite of the result for $-r$. If $r=0$, the
    /// result is 0. If $u=0$ and $r\neq 0$, both parts of the result are NaN.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::from_polar_form_with_period_rational_prec`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// // a sixth of a turn: the real part is exactly 1
    /// let r = Rational::from_str("2").unwrap();
    /// let theta = Rational::from_str("60").unwrap();
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::from_polar_form_with_period_rational_prec_round_ref(
    ///         &r, &theta, 360, 1, 20, Exact, Nearest,
    ///     );
    /// assert_eq!(z.to_string(), "1.0+1.7320499i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Less);
    ///
    /// let r = Rational::from_str("7/5").unwrap();
    /// let theta = Rational::from_str("200/3").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::from_polar_form_with_period_rational_prec_round_ref(
    ///         &r, &theta, 360, 5, 20, Floor, Ceiling,
    ///     );
    /// assert_eq!(z.to_string(), "0.531+1.285503i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::from_polar_form_with_period_rational_prec_round_ref(
    ///         &r, &theta, 360, 20, 5, Nearest, Nearest,
    ///     );
    /// assert_eq!(z.to_string(), "0.5545120+1.31i");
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
    /// and returning the result as a [`ComplexBigExponentFloat`]. The [`Rational`]s are taken by
    /// value. Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts
    /// of the rounded result are less than, equal to, or greater than those of the exact result.
    ///
    /// $$
    /// f(r,\theta,u,p_r,p_i) =
    /// r\cos(2\pi\theta/u)+r\sin(2\pi\theta/u)i+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// The errors $\varepsilon_r$ and $\varepsilon_i$ are bounded as for
    /// [`ComplexBigExponentFloat::from_polar_form_with_period_prec`].
    ///
    /// The [`Rational`]s are not rounded first, so each part of the result is rounded only once.
    /// $r$ may be negative; the result is then the opposite of the result for $-r$. If $r=0$, the
    /// result is 0. If $u=0$ and $r\neq 0$, both parts of the result are NaN.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::from_polar_form_with_period_rational_prec_round`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// // a sixth of a turn: the real part is exactly 1
    /// let r = Rational::from_str("2").unwrap();
    /// let theta = Rational::from_str("60").unwrap();
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::from_polar_form_with_period_rational_prec(
    ///     r, theta, 360, 1, 20,
    /// );
    /// assert_eq!(z.to_string(), "1.0+1.7320499i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Less);
    ///
    /// let r = Rational::from_str("7/5").unwrap();
    /// let theta = Rational::from_str("200/3").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::from_polar_form_with_period_rational_prec(
    ///     r.clone(),
    ///     theta.clone(),
    ///     360,
    ///     5,
    ///     20,
    /// );
    /// assert_eq!(z.to_string(), "0.562+1.285503i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::from_polar_form_with_period_rational_prec(
    ///     r, theta, 360, 20, 5,
    /// );
    /// assert_eq!(z.to_string(), "0.5545120+1.31i");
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
    /// and returning the result as a [`ComplexBigExponentFloat`]. The [`Rational`]s are taken by
    /// reference. Two [`Ordering`]s are also returned, indicating whether the real and imaginary
    /// parts of the rounded result are less than, equal to, or greater than those of the exact
    /// result.
    ///
    /// $$
    /// f(r,\theta,u,p_r,p_i) =
    /// r\cos(2\pi\theta/u)+r\sin(2\pi\theta/u)i+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// The errors $\varepsilon_r$ and $\varepsilon_i$ are bounded as for
    /// [`ComplexBigExponentFloat::from_polar_form_with_period_prec`].
    ///
    /// The [`Rational`]s are not rounded first, so each part of the result is rounded only once.
    /// $r$ may be negative; the result is then the opposite of the result for $-r$. If $r=0$, the
    /// result is 0. If $u=0$ and $r\neq 0$, both parts of the result are NaN.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::from_polar_form_with_period_rational_prec_round`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// // a sixth of a turn: the real part is exactly 1
    /// let r = Rational::from_str("2").unwrap();
    /// let theta = Rational::from_str("60").unwrap();
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::from_polar_form_with_period_rational_prec_ref(
    ///         &r, &theta, 360, 1, 20,
    ///     );
    /// assert_eq!(z.to_string(), "1.0+1.7320499i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Less);
    ///
    /// let r = Rational::from_str("7/5").unwrap();
    /// let theta = Rational::from_str("200/3").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::from_polar_form_with_period_rational_prec_ref(
    ///         &r, &theta, 360, 5, 20,
    ///     );
    /// assert_eq!(z.to_string(), "0.562+1.285503i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::from_polar_form_with_period_rational_prec_ref(
    ///         &r, &theta, 360, 20, 5,
    ///     );
    /// assert_eq!(z.to_string(), "0.5545120+1.31i");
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
    /// `rm_im`, and returning the result as a [`ComplexBigExponentFloat`]. The [`Rational`]s are
    /// taken by value. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded result are less than, equal to, or greater than those of the
    /// exact result.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(r,\theta,p_r,p_i,m_r,m_i) =
    /// r\cos(\pi\theta)+r\sin(\pi\theta)i+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// The errors $\varepsilon_r$ and $\varepsilon_i$ are bounded as for
    /// [`ComplexBigExponentFloat::from_polar_form_pi_prec_round`].
    ///
    /// The [`Rational`]s are not rounded first, so each part of the result is rounded only once.
    /// $r$ may be negative; the result is then the opposite of the result for $-r$. If $r=0$, the
    /// result is 0.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::from_polar_form_pi_rational_prec`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// // a sixth of a turn: the real part is exactly 1
    /// let r = Rational::from_str("2").unwrap();
    /// let theta = Rational::from_str("1/3").unwrap();
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::from_polar_form_pi_rational_prec_round(
    ///     r, theta, 1, 20, Exact, Nearest,
    /// );
    /// assert_eq!(z.to_string(), "1.0+1.7320499i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Less);
    ///
    /// let r = Rational::from_str("7/5").unwrap();
    /// let theta = Rational::from_str("2/7").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::from_polar_form_pi_rational_prec_round(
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
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::from_polar_form_pi_rational_prec_round(
    ///     r, theta, 20, 5, Nearest, Nearest,
    /// );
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
    /// `rm_im`, and returning the result as a [`ComplexBigExponentFloat`]. The [`Rational`]s are
    /// taken by reference. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded result are less than, equal to, or greater than those of the
    /// exact result.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(r,\theta,p_r,p_i,m_r,m_i) =
    /// r\cos(\pi\theta)+r\sin(\pi\theta)i+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// The errors $\varepsilon_r$ and $\varepsilon_i$ are bounded as for
    /// [`ComplexBigExponentFloat::from_polar_form_pi_prec_round`].
    ///
    /// The [`Rational`]s are not rounded first, so each part of the result is rounded only once.
    /// $r$ may be negative; the result is then the opposite of the result for $-r$. If $r=0$, the
    /// result is 0.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::from_polar_form_pi_rational_prec`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// // a sixth of a turn: the real part is exactly 1
    /// let r = Rational::from_str("2").unwrap();
    /// let theta = Rational::from_str("1/3").unwrap();
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::from_polar_form_pi_rational_prec_round_ref(
    ///     &r, &theta, 1, 20, Exact, Nearest,
    /// );
    /// assert_eq!(z.to_string(), "1.0+1.7320499i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Less);
    ///
    /// let r = Rational::from_str("7/5").unwrap();
    /// let theta = Rational::from_str("2/7").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::from_polar_form_pi_rational_prec_round_ref(
    ///     &r, &theta, 5, 20, Floor, Ceiling,
    /// );
    /// assert_eq!(z.to_string(), "0.844+1.0945644i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::from_polar_form_pi_rational_prec_round_ref(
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
    /// `prec_im` bits, and returning the result as a [`ComplexBigExponentFloat`]. The [`Rational`]s
    /// are taken by value. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded result are less than, equal to, or greater than those of the
    /// exact result.
    ///
    /// $$
    /// f(r,\theta,p_r,p_i) =
    /// r\cos(\pi\theta)+r\sin(\pi\theta)i+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// The errors $\varepsilon_r$ and $\varepsilon_i$ are bounded as for
    /// [`ComplexBigExponentFloat::from_polar_form_pi_prec`].
    ///
    /// The [`Rational`]s are not rounded first, so each part of the result is rounded only once.
    /// $r$ may be negative; the result is then the opposite of the result for $-r$. If $r=0$, the
    /// result is 0.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::from_polar_form_pi_rational_prec_round`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// // a sixth of a turn: the real part is exactly 1
    /// let r = Rational::from_str("2").unwrap();
    /// let theta = Rational::from_str("1/3").unwrap();
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::from_polar_form_pi_rational_prec(r, theta, 1, 20);
    /// assert_eq!(z.to_string(), "1.0+1.7320499i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Less);
    ///
    /// let r = Rational::from_str("7/5").unwrap();
    /// let theta = Rational::from_str("2/7").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::from_polar_form_pi_rational_prec(
    ///     r.clone(),
    ///     theta.clone(),
    ///     5,
    ///     20,
    /// );
    /// assert_eq!(z.to_string(), "0.88+1.0945644i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::from_polar_form_pi_rational_prec(r, theta, 20, 5);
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
    /// `prec_im` bits, and returning the result as a [`ComplexBigExponentFloat`]. The [`Rational`]s
    /// are taken by reference. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded result are less than, equal to, or greater than those of the
    /// exact result.
    ///
    /// $$
    /// f(r,\theta,p_r,p_i) =
    /// r\cos(\pi\theta)+r\sin(\pi\theta)i+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// The errors $\varepsilon_r$ and $\varepsilon_i$ are bounded as for
    /// [`ComplexBigExponentFloat::from_polar_form_pi_prec`].
    ///
    /// The [`Rational`]s are not rounded first, so each part of the result is rounded only once.
    /// $r$ may be negative; the result is then the opposite of the result for $-r$. If $r=0$, the
    /// result is 0.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::from_polar_form_pi_rational_prec_round`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// // a sixth of a turn: the real part is exactly 1
    /// let r = Rational::from_str("2").unwrap();
    /// let theta = Rational::from_str("1/3").unwrap();
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::from_polar_form_pi_rational_prec_ref(&r, &theta, 1, 20);
    /// assert_eq!(z.to_string(), "1.0+1.7320499i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Less);
    ///
    /// let r = Rational::from_str("7/5").unwrap();
    /// let theta = Rational::from_str("2/7").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::from_polar_form_pi_rational_prec_ref(&r, &theta, 5, 20);
    /// assert_eq!(z.to_string(), "0.88+1.0945644i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::from_polar_form_pi_rational_prec_ref(&r, &theta, 20, 5);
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
