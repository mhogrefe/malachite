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
use core::cmp::max;
use malachite_base::num::basic::traits::{NaN, NegativeZero, Zero};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::num::trigonometric::traits::FromPolarForm;
use malachite_base::rounding_modes::RoundingMode::{self, *};

// A zero part of the result, where y is the cosine or sine, which is an exact zero, or r is zero.
const fn zero_part(r: &Float, y: &Float) -> Float {
    if r.is_sign_negative() == y.is_sign_negative() {
        Float::ZERO
    } else {
        Float::NEGATIVE_ZERO
    }
}

// The angle is in radians if u is `None` and in uths of a turn otherwise.
//
// The special values are those of the exponential function in section G.6.3.1 of the C99 standard,
// where r is the exponential of the real part and theta is the imaginary part. Where the standard
// leaves the sign of a zero or an infinity unspecified, it is the sign of r.
pub(crate) fn from_polar_form_helper(
    r: &Float,
    theta: &Float,
    u: Option<u64>,
    (prec_re, prec_im): (u64, u64),
    (rm_re, rm_im): (RoundingMode, RoundingMode),
) -> (ComplexFloat, Ordering, Ordering) {
    assert_ne!(prec_re, 0);
    assert_ne!(prec_im, 0);
    if !theta.is_finite() || u == Some(0) {
        let (real, imaginary) = if *r == 0u32 {
            (r.clone(), r.clone())
        } else if r.is_infinite() {
            (r.clone(), Float::NAN)
        } else {
            (Float::NAN, Float::NAN)
        };
        return (ComplexFloat { real, imaginary }, Equal, Equal);
    }
    // The signs of the cosine and sine, and whether they are zero. `Up` ensures that they don't
    // underflow to zero.
    let signs = || {
        let (s, c, _, _) = match u {
            None => theta.sin_cos_prec_round_ref(1, Up),
            Some(u) => theta.sin_cos_with_period_prec_round_ref(u, 1, Up),
        };
        (s, c)
    };
    if !r.is_finite() || *r == 0u32 {
        let (s, c) = signs();
        // A part is zero if the cosine or sine is, even though r may be infinite or NaN.
        let [real, imaginary] = [c, s].map(|y| {
            if *r == 0u32 || y == 0u32 {
                zero_part(r, &y)
            } else {
                y * r
            }
        });
        return (ComplexFloat { real, imaginary }, Equal, Equal);
    }
    let z = unrounded_from_polar_form(
        &BigExponentFloat::from(r),
        &BigExponentFloat::from(theta),
        u,
        (prec_re, prec_im),
    );
    // A `BigExponentFloat` zero has no sign.
    let (s, c) = if z.real == 0u32 || z.imaginary == 0u32 {
        signs()
    } else {
        (Float::ZERO, Float::ZERO)
    };
    let part = |z: BigExponentFloat, y: Float, prec: u64, rm: RoundingMode| {
        if z == 0u32 {
            (zero_part(r, &y), Equal)
        } else {
            Float::from_big_exponent_float_prec_round(z, prec, rm)
        }
    };
    let (real, o_re) = part(z.real, c, prec_re, rm_re);
    let (imaginary, o_im) = part(z.imaginary, s, prec_im, rm_im);
    (ComplexFloat { real, imaginary }, o_re, o_im)
}

impl ComplexFloat {
    /// Computes the [`ComplexFloat`] with the given polar form, that is, with absolute value $r$
    /// and argument $\theta$, in radians, rounding the real and imaginary parts to the specified
    /// precisions and with the specified rounding modes. The [`Float`]s are taken by value. Two
    /// [`Ordering`]s are also returned, indicating whether the rounded real and imaginary parts are
    /// less than, equal to, or greater than the exact parts. Although `NaN`s are not comparable to
    /// any [`Float`], whenever a part of the result is `NaN` the corresponding [`Ordering`] is
    /// `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(r,\theta,p_\mathrm{re},p_\mathrm{im},m_\mathrm{re},m_\mathrm{im}) =
    /// (a+\varepsilon_\mathrm{re}) + (b+\varepsilon_\mathrm{im})i,
    /// $$
    /// where $a=r\cos\theta$ and $b=r\sin\theta$.
    /// - If $a$ is infinite, zero, or NaN, $\varepsilon_\mathrm{re}$ may be ignored or assumed to
    ///   be 0.
    /// - If $a$ is finite and nonzero, and $m_\mathrm{re}$ is not `Nearest`, then
    ///   $|\varepsilon_\mathrm{re}| < 2^{\lfloor\log_2 |a|\rfloor-p_\mathrm{re}+1}$.
    /// - If $a$ is finite and nonzero, and $m_\mathrm{re}$ is `Nearest`, then
    ///   $|\varepsilon_\mathrm{re}| \leq 2^{\lfloor\log_2 |a|\rfloor-p_\mathrm{re}}$.
    /// - If $b$ is infinite, zero, or NaN, $\varepsilon_\mathrm{im}$ may be ignored or assumed to
    ///   be 0.
    /// - If $b$ is finite and nonzero, and $m_\mathrm{im}$ is not `Nearest`, then
    ///   $|\varepsilon_\mathrm{im}| < 2^{\lfloor\log_2 |b|\rfloor-p_\mathrm{im}+1}$.
    /// - If $b$ is finite and nonzero, and $m_\mathrm{im}$ is `Nearest`, then
    ///   $|\varepsilon_\mathrm{im}| \leq 2^{\lfloor\log_2 |b|\rfloor-p_\mathrm{im}}$.
    ///
    /// This is the inverse of [`ComplexFloat::polar_form_prec_round`], except for rounding. $r$ may
    /// be negative; the result is then the opposite of the result for $-r$.
    ///
    /// Special cases:
    /// - If $\theta$ is NaN or infinite, the result is $r+ri$ if $r=\pm0.0$, $r+\text{NaN}i$ if
    ///   $r=\pm\infty$, and $\text{NaN}+\text{NaN}i$ otherwise.
    /// - Otherwise, if the cosine is zero, then the real part is a zero with the sign of $r$, and
    ///   if the sine is zero, then the imaginary part is a zero whose sign is the product of the
    ///   signs of $r$ and $\theta$. This is so even if $r$ is infinite or NaN.
    /// - Otherwise, if $r$ is zero or infinite, then so are the parts, with the signs that the
    ///   products have, and if $r$ is NaN, then so are the parts.
    ///
    /// These are the special cases of the complex exponential function in Annex G of the C99
    /// standard.
    ///
    /// Each part may overflow or underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::from_polar_form_prec`] instead. If you know that both target precisions are
    /// the maximum of the precisions of the inputs, consider using
    /// [`ComplexFloat::from_polar_form_round`] instead. If both of these things are true, consider
    /// using [`FromPolarForm`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m, e) = O(n (\log n)^3 \log\log n + (n+m+e) (\log (n+m+e))^2 \log\log (n+m+e))$
    ///
    /// $M(n, m, e) = O((n+m+e) \log (n+m+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, $m$ is
    /// `max(r.significant_bits(), theta.significant_bits())`, and $e$ is the exponent of `theta` (0
    /// if it is negative).
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part cannot be represented exactly with the corresponding precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::{ComplexFloat, Float};
    /// use std::cmp::Ordering::*;
    ///
    /// let r = Float::from_str("3.0").unwrap();
    /// let theta = Float::from_str("2.0").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexFloat::from_polar_form_prec_round(
    ///     r.clone(),
    ///     theta.clone(),
    ///     5,
    ///     20,
    ///     Floor,
    ///     Ceiling,
    /// );
    /// assert_eq!(z.to_string(), "-1.25+2.7278938i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::from_polar_form_prec_round(
    ///     r.clone(),
    ///     theta.clone(),
    ///     20,
    ///     5,
    ///     Ceiling,
    ///     Floor,
    /// );
    /// assert_eq!(z.to_string(), "-1.2484398+2.62i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::from_polar_form_prec_round(r, theta, 20, 20, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-1.2484398+2.7278938i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn from_polar_form_prec_round(
        r: Float,
        theta: Float,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        from_polar_form_helper(&r, &theta, None, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes the [`ComplexFloat`] with the given polar form, that is, with absolute value $r$
    /// and argument $\theta$, in radians, rounding the real and imaginary parts to the specified
    /// precisions and with the specified rounding modes. The [`Float`]s are taken by reference. Two
    /// [`Ordering`]s are also returned, indicating whether the rounded real and imaginary parts are
    /// less than, equal to, or greater than the exact parts. Although `NaN`s are not comparable to
    /// any [`Float`], whenever a part of the result is `NaN` the corresponding [`Ordering`] is
    /// `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(r,\theta,p_\mathrm{re},p_\mathrm{im},m_\mathrm{re},m_\mathrm{im}) =
    /// (a+\varepsilon_\mathrm{re}) + (b+\varepsilon_\mathrm{im})i,
    /// $$
    /// where $a=r\cos\theta$ and $b=r\sin\theta$.
    /// - If $a$ is infinite, zero, or NaN, $\varepsilon_\mathrm{re}$ may be ignored or assumed to
    ///   be 0.
    /// - If $a$ is finite and nonzero, and $m_\mathrm{re}$ is not `Nearest`, then
    ///   $|\varepsilon_\mathrm{re}| < 2^{\lfloor\log_2 |a|\rfloor-p_\mathrm{re}+1}$.
    /// - If $a$ is finite and nonzero, and $m_\mathrm{re}$ is `Nearest`, then
    ///   $|\varepsilon_\mathrm{re}| \leq 2^{\lfloor\log_2 |a|\rfloor-p_\mathrm{re}}$.
    /// - If $b$ is infinite, zero, or NaN, $\varepsilon_\mathrm{im}$ may be ignored or assumed to
    ///   be 0.
    /// - If $b$ is finite and nonzero, and $m_\mathrm{im}$ is not `Nearest`, then
    ///   $|\varepsilon_\mathrm{im}| < 2^{\lfloor\log_2 |b|\rfloor-p_\mathrm{im}+1}$.
    /// - If $b$ is finite and nonzero, and $m_\mathrm{im}$ is `Nearest`, then
    ///   $|\varepsilon_\mathrm{im}| \leq 2^{\lfloor\log_2 |b|\rfloor-p_\mathrm{im}}$.
    ///
    /// This is the inverse of [`ComplexFloat::polar_form_prec_round`], except for rounding. $r$ may
    /// be negative; the result is then the opposite of the result for $-r$.
    ///
    /// Special cases:
    /// - If $\theta$ is NaN or infinite, the result is $r+ri$ if $r=\pm0.0$, $r+\text{NaN}i$ if
    ///   $r=\pm\infty$, and $\text{NaN}+\text{NaN}i$ otherwise.
    /// - Otherwise, if the cosine is zero, then the real part is a zero with the sign of $r$, and
    ///   if the sine is zero, then the imaginary part is a zero whose sign is the product of the
    ///   signs of $r$ and $\theta$. This is so even if $r$ is infinite or NaN.
    /// - Otherwise, if $r$ is zero or infinite, then so are the parts, with the signs that the
    ///   products have, and if $r$ is NaN, then so are the parts.
    ///
    /// These are the special cases of the complex exponential function in Annex G of the C99
    /// standard.
    ///
    /// Each part may overflow or underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::from_polar_form_prec`] instead. If you know that both target precisions are
    /// the maximum of the precisions of the inputs, consider using
    /// [`ComplexFloat::from_polar_form_round`] instead. If both of these things are true, consider
    /// using [`FromPolarForm`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m, e) = O(n (\log n)^3 \log\log n + (n+m+e) (\log (n+m+e))^2 \log\log (n+m+e))$
    ///
    /// $M(n, m, e) = O((n+m+e) \log (n+m+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, $m$ is
    /// `max(r.significant_bits(), theta.significant_bits())`, and $e$ is the exponent of `theta` (0
    /// if it is negative).
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part cannot be represented exactly with the corresponding precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::{ComplexFloat, Float};
    /// use std::cmp::Ordering::*;
    ///
    /// let r = Float::from_str("3.0").unwrap();
    /// let theta = Float::from_str("2.0").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::from_polar_form_prec_round_ref(&r, &theta, 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-1.25+2.7278938i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::from_polar_form_prec_round_ref(&r, &theta, 20, 5, Ceiling, Floor);
    /// assert_eq!(z.to_string(), "-1.2484398+2.62i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::from_polar_form_prec_round_ref(&r, &theta, 20, 20, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-1.2484398+2.7278938i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn from_polar_form_prec_round_ref(
        r: &Float,
        theta: &Float,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        from_polar_form_helper(r, theta, None, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes the [`ComplexFloat`] with the given polar form, that is, with absolute value $r$
    /// and argument $\theta$, in radians, rounding the real and imaginary parts to the nearest
    /// values of the specified precisions. The [`Float`]s are taken by value. Two [`Ordering`]s are
    /// also returned, indicating whether the rounded real and imaginary parts are less than, equal
    /// to, or greater than the exact parts. Although `NaN`s are not comparable to any [`Float`],
    /// whenever a part of the result is `NaN` the corresponding [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(r,\theta,p_\mathrm{re},p_\mathrm{im}) =
    /// (a+\varepsilon_\mathrm{re}) + (b+\varepsilon_\mathrm{im})i,
    /// $$
    /// where $a=r\cos\theta$ and $b=r\sin\theta$.
    /// - If $a$ is infinite, zero, or NaN, $\varepsilon_\mathrm{re}$ may be ignored or assumed to
    ///   be 0.
    /// - If $a$ is finite and nonzero, then $|\varepsilon_\mathrm{re}| \leq 2^{\lfloor\log_2
    ///   |a|\rfloor-p_\mathrm{re}}$.
    /// - If $b$ is infinite, zero, or NaN, $\varepsilon_\mathrm{im}$ may be ignored or assumed to
    ///   be 0.
    /// - If $b$ is finite and nonzero, then $|\varepsilon_\mathrm{im}| \leq 2^{\lfloor\log_2
    ///   |b|\rfloor-p_\mathrm{im}}$.
    ///
    /// This is the inverse of [`ComplexFloat::polar_form_prec_round`], except for rounding. $r$ may
    /// be negative; the result is then the opposite of the result for $-r$.
    ///
    /// See [`ComplexFloat::from_polar_form_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::from_polar_form_prec_round`] instead. If you know that both target
    /// precisions are the maximum of the precisions of the inputs, consider using [`FromPolarForm`]
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m, e) = O(n (\log n)^3 \log\log n + (n+m+e) (\log (n+m+e))^2 \log\log (n+m+e))$
    ///
    /// $M(n, m, e) = O((n+m+e) \log (n+m+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, $m$ is
    /// `max(r.significant_bits(), theta.significant_bits())`, and $e$ is the exponent of `theta` (0
    /// if it is negative).
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::{ComplexFloat, Float};
    /// use std::cmp::Ordering::*;
    ///
    /// let r = Float::from_str("3.0").unwrap();
    /// let theta = Float::from_str("2.0").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexFloat::from_polar_form_prec(r.clone(), theta.clone(), 5, 20);
    /// assert_eq!(z.to_string(), "-1.25+2.7278938i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::from_polar_form_prec(r, theta, 20, 5);
    /// assert_eq!(z.to_string(), "-1.2484398+2.75i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn from_polar_form_prec(
        r: Float,
        theta: Float,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        from_polar_form_helper(&r, &theta, None, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes the [`ComplexFloat`] with the given polar form, that is, with absolute value $r$
    /// and argument $\theta$, in radians, rounding the real and imaginary parts to the nearest
    /// values of the specified precisions. The [`Float`]s are taken by reference. Two [`Ordering`]s
    /// are also returned, indicating whether the rounded real and imaginary parts are less than,
    /// equal to, or greater than the exact parts. Although `NaN`s are not comparable to any
    /// [`Float`], whenever a part of the result is `NaN` the corresponding [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(r,\theta,p_\mathrm{re},p_\mathrm{im}) =
    /// (a+\varepsilon_\mathrm{re}) + (b+\varepsilon_\mathrm{im})i,
    /// $$
    /// where $a=r\cos\theta$ and $b=r\sin\theta$.
    /// - If $a$ is infinite, zero, or NaN, $\varepsilon_\mathrm{re}$ may be ignored or assumed to
    ///   be 0.
    /// - If $a$ is finite and nonzero, then $|\varepsilon_\mathrm{re}| \leq 2^{\lfloor\log_2
    ///   |a|\rfloor-p_\mathrm{re}}$.
    /// - If $b$ is infinite, zero, or NaN, $\varepsilon_\mathrm{im}$ may be ignored or assumed to
    ///   be 0.
    /// - If $b$ is finite and nonzero, then $|\varepsilon_\mathrm{im}| \leq 2^{\lfloor\log_2
    ///   |b|\rfloor-p_\mathrm{im}}$.
    ///
    /// This is the inverse of [`ComplexFloat::polar_form_prec_round`], except for rounding. $r$ may
    /// be negative; the result is then the opposite of the result for $-r$.
    ///
    /// See [`ComplexFloat::from_polar_form_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::from_polar_form_prec_round`] instead. If you know that both target
    /// precisions are the maximum of the precisions of the inputs, consider using [`FromPolarForm`]
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m, e) = O(n (\log n)^3 \log\log n + (n+m+e) (\log (n+m+e))^2 \log\log (n+m+e))$
    ///
    /// $M(n, m, e) = O((n+m+e) \log (n+m+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, $m$ is
    /// `max(r.significant_bits(), theta.significant_bits())`, and $e$ is the exponent of `theta` (0
    /// if it is negative).
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::{ComplexFloat, Float};
    /// use std::cmp::Ordering::*;
    ///
    /// let r = Float::from_str("3.0").unwrap();
    /// let theta = Float::from_str("2.0").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexFloat::from_polar_form_prec_ref(&r, &theta, 5, 20);
    /// assert_eq!(z.to_string(), "-1.25+2.7278938i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::from_polar_form_prec_ref(&r, &theta, 20, 5);
    /// assert_eq!(z.to_string(), "-1.2484398+2.75i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn from_polar_form_prec_ref(
        r: &Float,
        theta: &Float,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        from_polar_form_helper(r, theta, None, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes the [`ComplexFloat`] with the given polar form, that is, with absolute value $r$
    /// and argument $\theta$, in radians, rounding the real and imaginary parts with the specified
    /// rounding modes. The [`Float`]s are taken by value. Two [`Ordering`]s are also returned,
    /// indicating whether the rounded real and imaginary parts are less than, equal to, or greater
    /// than the exact parts. Although `NaN`s are not comparable to any [`Float`], whenever a part
    /// of the result is `NaN` the corresponding [`Ordering`] is `Equal`.
    ///
    /// The precision of both parts is the maximum of the precisions of the inputs. See
    /// [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(r,\theta,m_\mathrm{re},m_\mathrm{im}) =
    /// (a+\varepsilon_\mathrm{re}) + (b+\varepsilon_\mathrm{im})i,
    /// $$
    /// where $a=r\cos\theta$ and $b=r\sin\theta$.
    /// - If $a$ is infinite, zero, or NaN, $\varepsilon_\mathrm{re}$ may be ignored or assumed to
    ///   be 0.
    /// - If $a$ is finite and nonzero, and $m_\mathrm{re}$ is not `Nearest`, then
    ///   $|\varepsilon_\mathrm{re}| < 2^{\lfloor\log_2 |a|\rfloor-p+1}$.
    /// - If $a$ is finite and nonzero, and $m_\mathrm{re}$ is `Nearest`, then
    ///   $|\varepsilon_\mathrm{re}| \leq 2^{\lfloor\log_2 |a|\rfloor-p}$.
    /// - If $b$ is infinite, zero, or NaN, $\varepsilon_\mathrm{im}$ may be ignored or assumed to
    ///   be 0.
    /// - If $b$ is finite and nonzero, and $m_\mathrm{im}$ is not `Nearest`, then
    ///   $|\varepsilon_\mathrm{im}| < 2^{\lfloor\log_2 |b|\rfloor-p+1}$.
    /// - If $b$ is finite and nonzero, and $m_\mathrm{im}$ is `Nearest`, then
    ///   $|\varepsilon_\mathrm{im}| \leq 2^{\lfloor\log_2 |b|\rfloor-p}$.
    ///
    /// Here $p$ is the maximum of the precisions of the inputs.
    ///
    /// This is the inverse of [`ComplexFloat::polar_form_prec_round`], except for rounding. $r$ may
    /// be negative; the result is then the opposite of the result for $-r$.
    ///
    /// See [`ComplexFloat::from_polar_form_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::from_polar_form_prec_round`] instead. If you know you'll be using the
    /// `Nearest` rounding mode for both parts, consider using [`FromPolarForm`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n (\log n)^3 \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(r.significant_bits(),
    /// theta.significant_bits())`, and $e$ is the exponent of `theta` (0 if it is negative).
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part cannot be represented
    /// exactly with the maximum of the precisions of the inputs.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::{ComplexFloat, Float};
    /// use std::cmp::Ordering::*;
    ///
    /// let r = Float::from_str("3.0").unwrap();
    /// let theta = Float::from_str("2.0").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::from_polar_form_round(r.clone(), theta.clone(), Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-1.5+3.0i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::from_polar_form_round(r.clone(), theta.clone(), Ceiling, Floor);
    /// assert_eq!(z.to_string(), "-1.0+2.0i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::from_polar_form_round(r, theta, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-1.0+3.0i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn from_polar_form_round(
        r: Float,
        theta: Float,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = max(r.significant_bits(), theta.significant_bits());
        from_polar_form_helper(&r, &theta, None, (prec, prec), (rm_re, rm_im))
    }

    /// Computes the [`ComplexFloat`] with the given polar form, that is, with absolute value $r$
    /// and argument $\theta$, in radians, rounding the real and imaginary parts with the specified
    /// rounding modes. The [`Float`]s are taken by reference. Two [`Ordering`]s are also returned,
    /// indicating whether the rounded real and imaginary parts are less than, equal to, or greater
    /// than the exact parts. Although `NaN`s are not comparable to any [`Float`], whenever a part
    /// of the result is `NaN` the corresponding [`Ordering`] is `Equal`.
    ///
    /// The precision of both parts is the maximum of the precisions of the inputs. See
    /// [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(r,\theta,m_\mathrm{re},m_\mathrm{im}) =
    /// (a+\varepsilon_\mathrm{re}) + (b+\varepsilon_\mathrm{im})i,
    /// $$
    /// where $a=r\cos\theta$ and $b=r\sin\theta$.
    /// - If $a$ is infinite, zero, or NaN, $\varepsilon_\mathrm{re}$ may be ignored or assumed to
    ///   be 0.
    /// - If $a$ is finite and nonzero, and $m_\mathrm{re}$ is not `Nearest`, then
    ///   $|\varepsilon_\mathrm{re}| < 2^{\lfloor\log_2 |a|\rfloor-p+1}$.
    /// - If $a$ is finite and nonzero, and $m_\mathrm{re}$ is `Nearest`, then
    ///   $|\varepsilon_\mathrm{re}| \leq 2^{\lfloor\log_2 |a|\rfloor-p}$.
    /// - If $b$ is infinite, zero, or NaN, $\varepsilon_\mathrm{im}$ may be ignored or assumed to
    ///   be 0.
    /// - If $b$ is finite and nonzero, and $m_\mathrm{im}$ is not `Nearest`, then
    ///   $|\varepsilon_\mathrm{im}| < 2^{\lfloor\log_2 |b|\rfloor-p+1}$.
    /// - If $b$ is finite and nonzero, and $m_\mathrm{im}$ is `Nearest`, then
    ///   $|\varepsilon_\mathrm{im}| \leq 2^{\lfloor\log_2 |b|\rfloor-p}$.
    ///
    /// Here $p$ is the maximum of the precisions of the inputs.
    ///
    /// This is the inverse of [`ComplexFloat::polar_form_prec_round`], except for rounding. $r$ may
    /// be negative; the result is then the opposite of the result for $-r$.
    ///
    /// See [`ComplexFloat::from_polar_form_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::from_polar_form_prec_round`] instead. If you know you'll be using the
    /// `Nearest` rounding mode for both parts, consider using [`FromPolarForm`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n (\log n)^3 \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(r.significant_bits(),
    /// theta.significant_bits())`, and $e$ is the exponent of `theta` (0 if it is negative).
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part cannot be represented
    /// exactly with the maximum of the precisions of the inputs.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::{ComplexFloat, Float};
    /// use std::cmp::Ordering::*;
    ///
    /// let r = Float::from_str("3.0").unwrap();
    /// let theta = Float::from_str("2.0").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexFloat::from_polar_form_round_ref(&r, &theta, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-1.5+3.0i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::from_polar_form_round_ref(&r, &theta, Ceiling, Floor);
    /// assert_eq!(z.to_string(), "-1.0+2.0i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::from_polar_form_round_ref(&r, &theta, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-1.0+3.0i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn from_polar_form_round_ref(
        r: &Float,
        theta: &Float,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = max(r.significant_bits(), theta.significant_bits());
        from_polar_form_helper(r, theta, None, (prec, prec), (rm_re, rm_im))
    }

    /// Computes the [`ComplexFloat`] with the given polar form, that is, with absolute value $r$
    /// and argument $\theta$, measured in $u$ths of a turn, rounding the real and imaginary parts
    /// to the specified precisions and with the specified rounding modes. The [`Float`]s are taken
    /// by value. Two [`Ordering`]s are also returned, indicating whether the rounded real and
    /// imaginary parts are less than, equal to, or greater than the exact parts. Although `NaN`s
    /// are not comparable to any [`Float`], whenever a part of the result is `NaN` the
    /// corresponding [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(r,\theta,u,p_\mathrm{re},p_\mathrm{im},m_\mathrm{re},m_\mathrm{im}) =
    /// (a+\varepsilon_\mathrm{re}) + (b+\varepsilon_\mathrm{im})i,
    /// $$
    /// where $a=r\cos(2\pi\theta/u)$ and $b=r\sin(2\pi\theta/u)$.
    /// - If $a$ is infinite, zero, or NaN, $\varepsilon_\mathrm{re}$ may be ignored or assumed to
    ///   be 0.
    /// - If $a$ is finite and nonzero, and $m_\mathrm{re}$ is not `Nearest`, then
    ///   $|\varepsilon_\mathrm{re}| < 2^{\lfloor\log_2 |a|\rfloor-p_\mathrm{re}+1}$.
    /// - If $a$ is finite and nonzero, and $m_\mathrm{re}$ is `Nearest`, then
    ///   $|\varepsilon_\mathrm{re}| \leq 2^{\lfloor\log_2 |a|\rfloor-p_\mathrm{re}}$.
    /// - If $b$ is infinite, zero, or NaN, $\varepsilon_\mathrm{im}$ may be ignored or assumed to
    ///   be 0.
    /// - If $b$ is finite and nonzero, and $m_\mathrm{im}$ is not `Nearest`, then
    ///   $|\varepsilon_\mathrm{im}| < 2^{\lfloor\log_2 |b|\rfloor-p_\mathrm{im}+1}$.
    /// - If $b$ is finite and nonzero, and $m_\mathrm{im}$ is `Nearest`, then
    ///   $|\varepsilon_\mathrm{im}| \leq 2^{\lfloor\log_2 |b|\rfloor-p_\mathrm{im}}$.
    ///
    /// This is the inverse of [`ComplexFloat::polar_form_with_period_prec_round`], except for
    /// rounding. $r$ may be negative; the result is then the opposite of the result for $-r$.
    ///
    /// Special cases:
    /// - If $\theta$ is NaN or infinite, or $u=0$, the result is $r+ri$ if $r=\pm0.0$,
    ///   $r+\text{NaN}i$ if $r=\pm\infty$, and $\text{NaN}+\text{NaN}i$ otherwise.
    /// - Otherwise, if the cosine is zero, then the real part is a zero with the sign of $r$, and
    ///   if the sine is zero, then the imaginary part is a zero whose sign is the product of the
    ///   signs of $r$ and $\theta$. This is so even if $r$ is infinite or NaN.
    /// - Otherwise, if $r$ is zero or infinite, then so are the parts, with the signs that the
    ///   products have, and if $r$ is NaN, then so are the parts.
    ///
    /// These are the special cases of the complex exponential function in Annex G of the C99
    /// standard.
    ///
    /// Each part may overflow or underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::from_polar_form_with_period_prec`] instead. If you know that both target
    /// precisions are the maximum of the precisions of the inputs, consider using
    /// [`ComplexFloat::from_polar_form_with_period_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m \log m \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is
    /// `max(r.significant_bits(), theta.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part cannot be represented exactly with the corresponding precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::{ComplexFloat, Float};
    /// use std::cmp::Ordering::*;
    ///
    /// // a sixth of a turn: the cosine is exactly 1/2
    /// let r = Float::from_str("3.0").unwrap();
    /// let theta = Float::from_str("60.0").unwrap();
    /// let (z, o_re, o_im) = ComplexFloat::from_polar_form_with_period_prec_round(
    ///     r, theta, 360, 2, 20, Exact, Nearest,
    /// );
    /// assert_eq!(z.to_string(), "1.5+2.5980759i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Less);
    ///
    /// let r = Float::from_str("3.0").unwrap();
    /// let theta = Float::from_str("100.0").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexFloat::from_polar_form_with_period_prec_round(
    ///     r.clone(),
    ///     theta.clone(),
    ///     360,
    ///     5,
    ///     20,
    ///     Floor,
    ///     Ceiling,
    /// );
    /// assert_eq!(z.to_string(), "-0.531+2.9544258i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::from_polar_form_with_period_prec_round(
    ///     r.clone(),
    ///     theta.clone(),
    ///     360,
    ///     20,
    ///     5,
    ///     Ceiling,
    ///     Floor,
    /// );
    /// assert_eq!(z.to_string(), "-0.52094364+2.88i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::from_polar_form_with_period_prec_round(
    ///     r, theta, 360, 20, 20, Nearest, Nearest,
    /// );
    /// assert_eq!(z.to_string(), "-0.52094460+2.9544220i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn from_polar_form_with_period_prec_round(
        r: Float,
        theta: Float,
        u: u64,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        from_polar_form_helper(&r, &theta, Some(u), (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes the [`ComplexFloat`] with the given polar form, that is, with absolute value $r$
    /// and argument $\theta$, measured in $u$ths of a turn, rounding the real and imaginary parts
    /// to the specified precisions and with the specified rounding modes. The [`Float`]s are taken
    /// by reference. Two [`Ordering`]s are also returned, indicating whether the rounded real and
    /// imaginary parts are less than, equal to, or greater than the exact parts. Although `NaN`s
    /// are not comparable to any [`Float`], whenever a part of the result is `NaN` the
    /// corresponding [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(r,\theta,u,p_\mathrm{re},p_\mathrm{im},m_\mathrm{re},m_\mathrm{im}) =
    /// (a+\varepsilon_\mathrm{re}) + (b+\varepsilon_\mathrm{im})i,
    /// $$
    /// where $a=r\cos(2\pi\theta/u)$ and $b=r\sin(2\pi\theta/u)$.
    /// - If $a$ is infinite, zero, or NaN, $\varepsilon_\mathrm{re}$ may be ignored or assumed to
    ///   be 0.
    /// - If $a$ is finite and nonzero, and $m_\mathrm{re}$ is not `Nearest`, then
    ///   $|\varepsilon_\mathrm{re}| < 2^{\lfloor\log_2 |a|\rfloor-p_\mathrm{re}+1}$.
    /// - If $a$ is finite and nonzero, and $m_\mathrm{re}$ is `Nearest`, then
    ///   $|\varepsilon_\mathrm{re}| \leq 2^{\lfloor\log_2 |a|\rfloor-p_\mathrm{re}}$.
    /// - If $b$ is infinite, zero, or NaN, $\varepsilon_\mathrm{im}$ may be ignored or assumed to
    ///   be 0.
    /// - If $b$ is finite and nonzero, and $m_\mathrm{im}$ is not `Nearest`, then
    ///   $|\varepsilon_\mathrm{im}| < 2^{\lfloor\log_2 |b|\rfloor-p_\mathrm{im}+1}$.
    /// - If $b$ is finite and nonzero, and $m_\mathrm{im}$ is `Nearest`, then
    ///   $|\varepsilon_\mathrm{im}| \leq 2^{\lfloor\log_2 |b|\rfloor-p_\mathrm{im}}$.
    ///
    /// This is the inverse of [`ComplexFloat::polar_form_with_period_prec_round`], except for
    /// rounding. $r$ may be negative; the result is then the opposite of the result for $-r$.
    ///
    /// Special cases:
    /// - If $\theta$ is NaN or infinite, or $u=0$, the result is $r+ri$ if $r=\pm0.0$,
    ///   $r+\text{NaN}i$ if $r=\pm\infty$, and $\text{NaN}+\text{NaN}i$ otherwise.
    /// - Otherwise, if the cosine is zero, then the real part is a zero with the sign of $r$, and
    ///   if the sine is zero, then the imaginary part is a zero whose sign is the product of the
    ///   signs of $r$ and $\theta$. This is so even if $r$ is infinite or NaN.
    /// - Otherwise, if $r$ is zero or infinite, then so are the parts, with the signs that the
    ///   products have, and if $r$ is NaN, then so are the parts.
    ///
    /// These are the special cases of the complex exponential function in Annex G of the C99
    /// standard.
    ///
    /// Each part may overflow or underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::from_polar_form_with_period_prec`] instead. If you know that both target
    /// precisions are the maximum of the precisions of the inputs, consider using
    /// [`ComplexFloat::from_polar_form_with_period_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m \log m \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is
    /// `max(r.significant_bits(), theta.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part cannot be represented exactly with the corresponding precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::{ComplexFloat, Float};
    /// use std::cmp::Ordering::*;
    ///
    /// // a sixth of a turn: the cosine is exactly 1/2
    /// let r = Float::from_str("3.0").unwrap();
    /// let theta = Float::from_str("60.0").unwrap();
    /// let (z, o_re, o_im) = ComplexFloat::from_polar_form_with_period_prec_round_ref(
    ///     &r, &theta, 360, 2, 20, Exact, Nearest,
    /// );
    /// assert_eq!(z.to_string(), "1.5+2.5980759i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Less);
    ///
    /// let r = Float::from_str("3.0").unwrap();
    /// let theta = Float::from_str("100.0").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexFloat::from_polar_form_with_period_prec_round_ref(
    ///     &r, &theta, 360, 5, 20, Floor, Ceiling,
    /// );
    /// assert_eq!(z.to_string(), "-0.531+2.9544258i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::from_polar_form_with_period_prec_round_ref(
    ///     &r, &theta, 360, 20, 5, Ceiling, Floor,
    /// );
    /// assert_eq!(z.to_string(), "-0.52094364+2.88i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::from_polar_form_with_period_prec_round_ref(
    ///     &r, &theta, 360, 20, 20, Nearest, Nearest,
    /// );
    /// assert_eq!(z.to_string(), "-0.52094460+2.9544220i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn from_polar_form_with_period_prec_round_ref(
        r: &Float,
        theta: &Float,
        u: u64,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        from_polar_form_helper(r, theta, Some(u), (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes the [`ComplexFloat`] with the given polar form, that is, with absolute value $r$
    /// and argument $\theta$, measured in $u$ths of a turn, rounding the real and imaginary parts
    /// to the nearest values of the specified precisions. The [`Float`]s are taken by value. Two
    /// [`Ordering`]s are also returned, indicating whether the rounded real and imaginary parts are
    /// less than, equal to, or greater than the exact parts. Although `NaN`s are not comparable to
    /// any [`Float`], whenever a part of the result is `NaN` the corresponding [`Ordering`] is
    /// `Equal`.
    ///
    /// $$
    /// f(r,\theta,u,p_\mathrm{re},p_\mathrm{im}) =
    /// (a+\varepsilon_\mathrm{re}) + (b+\varepsilon_\mathrm{im})i,
    /// $$
    /// where $a=r\cos(2\pi\theta/u)$ and $b=r\sin(2\pi\theta/u)$.
    /// - If $a$ is infinite, zero, or NaN, $\varepsilon_\mathrm{re}$ may be ignored or assumed to
    ///   be 0.
    /// - If $a$ is finite and nonzero, then $|\varepsilon_\mathrm{re}| \leq 2^{\lfloor\log_2
    ///   |a|\rfloor-p_\mathrm{re}}$.
    /// - If $b$ is infinite, zero, or NaN, $\varepsilon_\mathrm{im}$ may be ignored or assumed to
    ///   be 0.
    /// - If $b$ is finite and nonzero, then $|\varepsilon_\mathrm{im}| \leq 2^{\lfloor\log_2
    ///   |b|\rfloor-p_\mathrm{im}}$.
    ///
    /// This is the inverse of [`ComplexFloat::polar_form_with_period_prec_round`], except for
    /// rounding. $r$ may be negative; the result is then the opposite of the result for $-r$.
    ///
    /// See [`ComplexFloat::from_polar_form_with_period_prec_round`] for the special cases,
    /// overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::from_polar_form_with_period_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m \log m \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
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
    /// use malachite_float::{ComplexFloat, Float};
    /// use std::cmp::Ordering::*;
    ///
    /// // a sixth of a turn: the cosine is exactly 1/2
    /// let r = Float::from_str("3.0").unwrap();
    /// let theta = Float::from_str("60.0").unwrap();
    /// let (z, o_re, o_im) = ComplexFloat::from_polar_form_with_period_prec(r, theta, 360, 2, 20);
    /// assert_eq!(z.to_string(), "1.5+2.5980759i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Less);
    ///
    /// let r = Float::from_str("3.0").unwrap();
    /// let theta = Float::from_str("100.0").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::from_polar_form_with_period_prec(r.clone(), theta.clone(), 360, 5, 20);
    /// assert_eq!(z.to_string(), "-0.531+2.9544220i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::from_polar_form_with_period_prec(r, theta, 360, 20, 5);
    /// assert_eq!(z.to_string(), "-0.52094460+3.00i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn from_polar_form_with_period_prec(
        r: Float,
        theta: Float,
        u: u64,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        from_polar_form_helper(&r, &theta, Some(u), (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes the [`ComplexFloat`] with the given polar form, that is, with absolute value $r$
    /// and argument $\theta$, measured in $u$ths of a turn, rounding the real and imaginary parts
    /// to the nearest values of the specified precisions. The [`Float`]s are taken by reference.
    /// Two [`Ordering`]s are also returned, indicating whether the rounded real and imaginary parts
    /// are less than, equal to, or greater than the exact parts. Although `NaN`s are not comparable
    /// to any [`Float`], whenever a part of the result is `NaN` the corresponding [`Ordering`] is
    /// `Equal`.
    ///
    /// $$
    /// f(r,\theta,u,p_\mathrm{re},p_\mathrm{im}) =
    /// (a+\varepsilon_\mathrm{re}) + (b+\varepsilon_\mathrm{im})i,
    /// $$
    /// where $a=r\cos(2\pi\theta/u)$ and $b=r\sin(2\pi\theta/u)$.
    /// - If $a$ is infinite, zero, or NaN, $\varepsilon_\mathrm{re}$ may be ignored or assumed to
    ///   be 0.
    /// - If $a$ is finite and nonzero, then $|\varepsilon_\mathrm{re}| \leq 2^{\lfloor\log_2
    ///   |a|\rfloor-p_\mathrm{re}}$.
    /// - If $b$ is infinite, zero, or NaN, $\varepsilon_\mathrm{im}$ may be ignored or assumed to
    ///   be 0.
    /// - If $b$ is finite and nonzero, then $|\varepsilon_\mathrm{im}| \leq 2^{\lfloor\log_2
    ///   |b|\rfloor-p_\mathrm{im}}$.
    ///
    /// This is the inverse of [`ComplexFloat::polar_form_with_period_prec_round`], except for
    /// rounding. $r$ may be negative; the result is then the opposite of the result for $-r$.
    ///
    /// See [`ComplexFloat::from_polar_form_with_period_prec_round`] for the special cases,
    /// overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::from_polar_form_with_period_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m \log m \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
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
    /// use malachite_float::{ComplexFloat, Float};
    /// use std::cmp::Ordering::*;
    ///
    /// // a sixth of a turn: the cosine is exactly 1/2
    /// let r = Float::from_str("3.0").unwrap();
    /// let theta = Float::from_str("60.0").unwrap();
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::from_polar_form_with_period_prec_ref(&r, &theta, 360, 2, 20);
    /// assert_eq!(z.to_string(), "1.5+2.5980759i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Less);
    ///
    /// let r = Float::from_str("3.0").unwrap();
    /// let theta = Float::from_str("100.0").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::from_polar_form_with_period_prec_ref(&r, &theta, 360, 5, 20);
    /// assert_eq!(z.to_string(), "-0.531+2.9544220i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::from_polar_form_with_period_prec_ref(&r, &theta, 360, 20, 5);
    /// assert_eq!(z.to_string(), "-0.52094460+3.00i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn from_polar_form_with_period_prec_ref(
        r: &Float,
        theta: &Float,
        u: u64,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        from_polar_form_helper(r, theta, Some(u), (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes the [`ComplexFloat`] with the given polar form, that is, with absolute value $r$
    /// and argument $\theta$, measured in $u$ths of a turn, rounding the real and imaginary parts
    /// with the specified rounding modes. The [`Float`]s are taken by value. Two [`Ordering`]s are
    /// also returned, indicating whether the rounded real and imaginary parts are less than, equal
    /// to, or greater than the exact parts. Although `NaN`s are not comparable to any [`Float`],
    /// whenever a part of the result is `NaN` the corresponding [`Ordering`] is `Equal`.
    ///
    /// The precision of both parts is the maximum of the precisions of the inputs. See
    /// [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(r,\theta,u,m_\mathrm{re},m_\mathrm{im}) =
    /// (a+\varepsilon_\mathrm{re}) + (b+\varepsilon_\mathrm{im})i,
    /// $$
    /// where $a=r\cos(2\pi\theta/u)$ and $b=r\sin(2\pi\theta/u)$.
    /// - If $a$ is infinite, zero, or NaN, $\varepsilon_\mathrm{re}$ may be ignored or assumed to
    ///   be 0.
    /// - If $a$ is finite and nonzero, and $m_\mathrm{re}$ is not `Nearest`, then
    ///   $|\varepsilon_\mathrm{re}| < 2^{\lfloor\log_2 |a|\rfloor-p+1}$.
    /// - If $a$ is finite and nonzero, and $m_\mathrm{re}$ is `Nearest`, then
    ///   $|\varepsilon_\mathrm{re}| \leq 2^{\lfloor\log_2 |a|\rfloor-p}$.
    /// - If $b$ is infinite, zero, or NaN, $\varepsilon_\mathrm{im}$ may be ignored or assumed to
    ///   be 0.
    /// - If $b$ is finite and nonzero, and $m_\mathrm{im}$ is not `Nearest`, then
    ///   $|\varepsilon_\mathrm{im}| < 2^{\lfloor\log_2 |b|\rfloor-p+1}$.
    /// - If $b$ is finite and nonzero, and $m_\mathrm{im}$ is `Nearest`, then
    ///   $|\varepsilon_\mathrm{im}| \leq 2^{\lfloor\log_2 |b|\rfloor-p}$.
    ///
    /// Here $p$ is the maximum of the precisions of the inputs.
    ///
    /// This is the inverse of [`ComplexFloat::polar_form_with_period_prec_round`], except for
    /// rounding. $r$ may be negative; the result is then the opposite of the result for $-r$.
    ///
    /// See [`ComplexFloat::from_polar_form_with_period_prec_round`] for the special cases,
    /// overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::from_polar_form_with_period_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(r.significant_bits(),
    /// theta.significant_bits())`.
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part cannot be represented
    /// exactly with the maximum of the precisions of the inputs.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::{ComplexFloat, Float};
    /// use std::cmp::Ordering::*;
    ///
    /// let r = Float::from_str("3.0").unwrap();
    /// let theta = Float::from_str("100.0").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexFloat::from_polar_form_with_period_round(
    ///     r.clone(),
    ///     theta.clone(),
    ///     360,
    ///     Floor,
    ///     Ceiling,
    /// );
    /// assert_eq!(z.to_string(), "-0.531+3.00i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::from_polar_form_with_period_round(
    ///     r.clone(),
    ///     theta.clone(),
    ///     360,
    ///     Ceiling,
    ///     Floor,
    /// );
    /// assert_eq!(z.to_string(), "-0.500+2.88i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::from_polar_form_with_period_round(r, theta, 360, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-0.531+3.00i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn from_polar_form_with_period_round(
        r: Float,
        theta: Float,
        u: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = max(r.significant_bits(), theta.significant_bits());
        from_polar_form_helper(&r, &theta, Some(u), (prec, prec), (rm_re, rm_im))
    }

    /// Computes the [`ComplexFloat`] with the given polar form, that is, with absolute value $r$
    /// and argument $\theta$, measured in $u$ths of a turn, rounding the real and imaginary parts
    /// with the specified rounding modes. The [`Float`]s are taken by reference. Two [`Ordering`]s
    /// are also returned, indicating whether the rounded real and imaginary parts are less than,
    /// equal to, or greater than the exact parts. Although `NaN`s are not comparable to any
    /// [`Float`], whenever a part of the result is `NaN` the corresponding [`Ordering`] is `Equal`.
    ///
    /// The precision of both parts is the maximum of the precisions of the inputs. See
    /// [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(r,\theta,u,m_\mathrm{re},m_\mathrm{im}) =
    /// (a+\varepsilon_\mathrm{re}) + (b+\varepsilon_\mathrm{im})i,
    /// $$
    /// where $a=r\cos(2\pi\theta/u)$ and $b=r\sin(2\pi\theta/u)$.
    /// - If $a$ is infinite, zero, or NaN, $\varepsilon_\mathrm{re}$ may be ignored or assumed to
    ///   be 0.
    /// - If $a$ is finite and nonzero, and $m_\mathrm{re}$ is not `Nearest`, then
    ///   $|\varepsilon_\mathrm{re}| < 2^{\lfloor\log_2 |a|\rfloor-p+1}$.
    /// - If $a$ is finite and nonzero, and $m_\mathrm{re}$ is `Nearest`, then
    ///   $|\varepsilon_\mathrm{re}| \leq 2^{\lfloor\log_2 |a|\rfloor-p}$.
    /// - If $b$ is infinite, zero, or NaN, $\varepsilon_\mathrm{im}$ may be ignored or assumed to
    ///   be 0.
    /// - If $b$ is finite and nonzero, and $m_\mathrm{im}$ is not `Nearest`, then
    ///   $|\varepsilon_\mathrm{im}| < 2^{\lfloor\log_2 |b|\rfloor-p+1}$.
    /// - If $b$ is finite and nonzero, and $m_\mathrm{im}$ is `Nearest`, then
    ///   $|\varepsilon_\mathrm{im}| \leq 2^{\lfloor\log_2 |b|\rfloor-p}$.
    ///
    /// Here $p$ is the maximum of the precisions of the inputs.
    ///
    /// This is the inverse of [`ComplexFloat::polar_form_with_period_prec_round`], except for
    /// rounding. $r$ may be negative; the result is then the opposite of the result for $-r$.
    ///
    /// See [`ComplexFloat::from_polar_form_with_period_prec_round`] for the special cases,
    /// overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::from_polar_form_with_period_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(r.significant_bits(),
    /// theta.significant_bits())`.
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part cannot be represented
    /// exactly with the maximum of the precisions of the inputs.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::{ComplexFloat, Float};
    /// use std::cmp::Ordering::*;
    ///
    /// let r = Float::from_str("3.0").unwrap();
    /// let theta = Float::from_str("100.0").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::from_polar_form_with_period_round_ref(&r, &theta, 360, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-0.531+3.00i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::from_polar_form_with_period_round_ref(&r, &theta, 360, Ceiling, Floor);
    /// assert_eq!(z.to_string(), "-0.500+2.88i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::from_polar_form_with_period_round_ref(&r, &theta, 360, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-0.531+3.00i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn from_polar_form_with_period_round_ref(
        r: &Float,
        theta: &Float,
        u: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = max(r.significant_bits(), theta.significant_bits());
        from_polar_form_helper(r, theta, Some(u), (prec, prec), (rm_re, rm_im))
    }

    /// Computes the [`ComplexFloat`] with the given polar form, that is, with absolute value $r$
    /// and argument $\theta$, measured in half-turns (multiples of $\pi$), rounding the real and
    /// imaginary parts to the specified precisions and with the specified rounding modes. The
    /// [`Float`]s are taken by value. Two [`Ordering`]s are also returned, indicating whether the
    /// rounded real and imaginary parts are less than, equal to, or greater than the exact parts.
    /// Although `NaN`s are not comparable to any [`Float`], whenever a part of the result is `NaN`
    /// the corresponding [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(r,\theta,p_\mathrm{re},p_\mathrm{im},m_\mathrm{re},m_\mathrm{im}) =
    /// (a+\varepsilon_\mathrm{re}) + (b+\varepsilon_\mathrm{im})i,
    /// $$
    /// where $a=r\cos(\pi\theta)$ and $b=r\sin(\pi\theta)$.
    /// - If $a$ is infinite, zero, or NaN, $\varepsilon_\mathrm{re}$ may be ignored or assumed to
    ///   be 0.
    /// - If $a$ is finite and nonzero, and $m_\mathrm{re}$ is not `Nearest`, then
    ///   $|\varepsilon_\mathrm{re}| < 2^{\lfloor\log_2 |a|\rfloor-p_\mathrm{re}+1}$.
    /// - If $a$ is finite and nonzero, and $m_\mathrm{re}$ is `Nearest`, then
    ///   $|\varepsilon_\mathrm{re}| \leq 2^{\lfloor\log_2 |a|\rfloor-p_\mathrm{re}}$.
    /// - If $b$ is infinite, zero, or NaN, $\varepsilon_\mathrm{im}$ may be ignored or assumed to
    ///   be 0.
    /// - If $b$ is finite and nonzero, and $m_\mathrm{im}$ is not `Nearest`, then
    ///   $|\varepsilon_\mathrm{im}| < 2^{\lfloor\log_2 |b|\rfloor-p_\mathrm{im}+1}$.
    /// - If $b$ is finite and nonzero, and $m_\mathrm{im}$ is `Nearest`, then
    ///   $|\varepsilon_\mathrm{im}| \leq 2^{\lfloor\log_2 |b|\rfloor-p_\mathrm{im}}$.
    ///
    /// This is the inverse of [`ComplexFloat::polar_form_pi_prec_round`], except for rounding. $r$
    /// may be negative; the result is then the opposite of the result for $-r$.
    ///
    /// Special cases:
    /// - If $\theta$ is NaN or infinite, the result is $r+ri$ if $r=\pm0.0$, $r+\text{NaN}i$ if
    ///   $r=\pm\infty$, and $\text{NaN}+\text{NaN}i$ otherwise.
    /// - Otherwise, if the cosine is zero, then the real part is a zero with the sign of $r$, and
    ///   if the sine is zero, then the imaginary part is a zero whose sign is the product of the
    ///   signs of $r$ and $\theta$. This is so even if $r$ is infinite or NaN.
    /// - Otherwise, if $r$ is zero or infinite, then so are the parts, with the signs that the
    ///   products have, and if $r$ is NaN, then so are the parts.
    ///
    /// These are the special cases of the complex exponential function in Annex G of the C99
    /// standard.
    ///
    /// Each part may overflow or underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::from_polar_form_pi_prec`] instead. If you know that both target precisions
    /// are the maximum of the precisions of the inputs, consider using
    /// [`ComplexFloat::from_polar_form_pi_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m \log m \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is
    /// `max(r.significant_bits(), theta.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part cannot be represented exactly with the corresponding precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::{ComplexFloat, Float};
    /// use std::cmp::Ordering::*;
    ///
    /// // a quarter of a turn: the result is imaginary
    /// let r = Float::from_str("3.0").unwrap();
    /// let theta = Float::from_str("0.5").unwrap();
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::from_polar_form_pi_prec_round(r, theta, 2, 2, Exact, Exact);
    /// assert_eq!(z.to_string(), "3.0i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Equal);
    ///
    /// let r = Float::from_str("3.0").unwrap();
    /// let theta = Float::from_str("0.7").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexFloat::from_polar_form_pi_prec_round(
    ///     r.clone(),
    ///     theta.clone(),
    ///     5,
    ///     20,
    ///     Floor,
    ///     Ceiling,
    /// );
    /// assert_eq!(z.to_string(), "-1.69+2.4944115i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::from_polar_form_pi_prec_round(
    ///     r.clone(),
    ///     theta.clone(),
    ///     20,
    ///     5,
    ///     Ceiling,
    ///     Floor,
    /// );
    /// assert_eq!(z.to_string(), "-1.6667099+2.38i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::from_polar_form_pi_prec_round(r, theta, 20, 20, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-1.6667099+2.4944077i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn from_polar_form_pi_prec_round(
        r: Float,
        theta: Float,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        from_polar_form_helper(&r, &theta, Some(2), (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes the [`ComplexFloat`] with the given polar form, that is, with absolute value $r$
    /// and argument $\theta$, measured in half-turns (multiples of $\pi$), rounding the real and
    /// imaginary parts to the specified precisions and with the specified rounding modes. The
    /// [`Float`]s are taken by reference. Two [`Ordering`]s are also returned, indicating whether
    /// the rounded real and imaginary parts are less than, equal to, or greater than the exact
    /// parts. Although `NaN`s are not comparable to any [`Float`], whenever a part of the result is
    /// `NaN` the corresponding [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(r,\theta,p_\mathrm{re},p_\mathrm{im},m_\mathrm{re},m_\mathrm{im}) =
    /// (a+\varepsilon_\mathrm{re}) + (b+\varepsilon_\mathrm{im})i,
    /// $$
    /// where $a=r\cos(\pi\theta)$ and $b=r\sin(\pi\theta)$.
    /// - If $a$ is infinite, zero, or NaN, $\varepsilon_\mathrm{re}$ may be ignored or assumed to
    ///   be 0.
    /// - If $a$ is finite and nonzero, and $m_\mathrm{re}$ is not `Nearest`, then
    ///   $|\varepsilon_\mathrm{re}| < 2^{\lfloor\log_2 |a|\rfloor-p_\mathrm{re}+1}$.
    /// - If $a$ is finite and nonzero, and $m_\mathrm{re}$ is `Nearest`, then
    ///   $|\varepsilon_\mathrm{re}| \leq 2^{\lfloor\log_2 |a|\rfloor-p_\mathrm{re}}$.
    /// - If $b$ is infinite, zero, or NaN, $\varepsilon_\mathrm{im}$ may be ignored or assumed to
    ///   be 0.
    /// - If $b$ is finite and nonzero, and $m_\mathrm{im}$ is not `Nearest`, then
    ///   $|\varepsilon_\mathrm{im}| < 2^{\lfloor\log_2 |b|\rfloor-p_\mathrm{im}+1}$.
    /// - If $b$ is finite and nonzero, and $m_\mathrm{im}$ is `Nearest`, then
    ///   $|\varepsilon_\mathrm{im}| \leq 2^{\lfloor\log_2 |b|\rfloor-p_\mathrm{im}}$.
    ///
    /// This is the inverse of [`ComplexFloat::polar_form_pi_prec_round`], except for rounding. $r$
    /// may be negative; the result is then the opposite of the result for $-r$.
    ///
    /// Special cases:
    /// - If $\theta$ is NaN or infinite, the result is $r+ri$ if $r=\pm0.0$, $r+\text{NaN}i$ if
    ///   $r=\pm\infty$, and $\text{NaN}+\text{NaN}i$ otherwise.
    /// - Otherwise, if the cosine is zero, then the real part is a zero with the sign of $r$, and
    ///   if the sine is zero, then the imaginary part is a zero whose sign is the product of the
    ///   signs of $r$ and $\theta$. This is so even if $r$ is infinite or NaN.
    /// - Otherwise, if $r$ is zero or infinite, then so are the parts, with the signs that the
    ///   products have, and if $r$ is NaN, then so are the parts.
    ///
    /// These are the special cases of the complex exponential function in Annex G of the C99
    /// standard.
    ///
    /// Each part may overflow or underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::from_polar_form_pi_prec`] instead. If you know that both target precisions
    /// are the maximum of the precisions of the inputs, consider using
    /// [`ComplexFloat::from_polar_form_pi_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m \log m \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is
    /// `max(r.significant_bits(), theta.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part cannot be represented exactly with the corresponding precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::{ComplexFloat, Float};
    /// use std::cmp::Ordering::*;
    ///
    /// // a quarter of a turn: the result is imaginary
    /// let r = Float::from_str("3.0").unwrap();
    /// let theta = Float::from_str("0.5").unwrap();
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::from_polar_form_pi_prec_round_ref(&r, &theta, 2, 2, Exact, Exact);
    /// assert_eq!(z.to_string(), "3.0i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Equal);
    ///
    /// let r = Float::from_str("3.0").unwrap();
    /// let theta = Float::from_str("0.7").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::from_polar_form_pi_prec_round_ref(&r, &theta, 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-1.69+2.4944115i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::from_polar_form_pi_prec_round_ref(&r, &theta, 20, 5, Ceiling, Floor);
    /// assert_eq!(z.to_string(), "-1.6667099+2.38i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::from_polar_form_pi_prec_round_ref(&r, &theta, 20, 20, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-1.6667099+2.4944077i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn from_polar_form_pi_prec_round_ref(
        r: &Float,
        theta: &Float,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        from_polar_form_helper(r, theta, Some(2), (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes the [`ComplexFloat`] with the given polar form, that is, with absolute value $r$
    /// and argument $\theta$, measured in half-turns (multiples of $\pi$), rounding the real and
    /// imaginary parts to the nearest values of the specified precisions. The [`Float`]s are taken
    /// by value. Two [`Ordering`]s are also returned, indicating whether the rounded real and
    /// imaginary parts are less than, equal to, or greater than the exact parts. Although `NaN`s
    /// are not comparable to any [`Float`], whenever a part of the result is `NaN` the
    /// corresponding [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(r,\theta,p_\mathrm{re},p_\mathrm{im}) =
    /// (a+\varepsilon_\mathrm{re}) + (b+\varepsilon_\mathrm{im})i,
    /// $$
    /// where $a=r\cos(\pi\theta)$ and $b=r\sin(\pi\theta)$.
    /// - If $a$ is infinite, zero, or NaN, $\varepsilon_\mathrm{re}$ may be ignored or assumed to
    ///   be 0.
    /// - If $a$ is finite and nonzero, then $|\varepsilon_\mathrm{re}| \leq 2^{\lfloor\log_2
    ///   |a|\rfloor-p_\mathrm{re}}$.
    /// - If $b$ is infinite, zero, or NaN, $\varepsilon_\mathrm{im}$ may be ignored or assumed to
    ///   be 0.
    /// - If $b$ is finite and nonzero, then $|\varepsilon_\mathrm{im}| \leq 2^{\lfloor\log_2
    ///   |b|\rfloor-p_\mathrm{im}}$.
    ///
    /// This is the inverse of [`ComplexFloat::polar_form_pi_prec_round`], except for rounding. $r$
    /// may be negative; the result is then the opposite of the result for $-r$.
    ///
    /// See [`ComplexFloat::from_polar_form_pi_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::from_polar_form_pi_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m \log m \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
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
    /// use malachite_float::{ComplexFloat, Float};
    /// use std::cmp::Ordering::*;
    ///
    /// // a quarter of a turn: the result is imaginary
    /// let r = Float::from_str("3.0").unwrap();
    /// let theta = Float::from_str("0.5").unwrap();
    /// let (z, o_re, o_im) = ComplexFloat::from_polar_form_pi_prec(r, theta, 2, 2);
    /// assert_eq!(z.to_string(), "3.0i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Equal);
    ///
    /// let r = Float::from_str("3.0").unwrap();
    /// let theta = Float::from_str("0.7").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::from_polar_form_pi_prec(r.clone(), theta.clone(), 5, 20);
    /// assert_eq!(z.to_string(), "-1.69+2.4944077i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::from_polar_form_pi_prec(r, theta, 20, 5);
    /// assert_eq!(z.to_string(), "-1.6667099+2.50i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn from_polar_form_pi_prec(
        r: Float,
        theta: Float,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        from_polar_form_helper(&r, &theta, Some(2), (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes the [`ComplexFloat`] with the given polar form, that is, with absolute value $r$
    /// and argument $\theta$, measured in half-turns (multiples of $\pi$), rounding the real and
    /// imaginary parts to the nearest values of the specified precisions. The [`Float`]s are taken
    /// by reference. Two [`Ordering`]s are also returned, indicating whether the rounded real and
    /// imaginary parts are less than, equal to, or greater than the exact parts. Although `NaN`s
    /// are not comparable to any [`Float`], whenever a part of the result is `NaN` the
    /// corresponding [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(r,\theta,p_\mathrm{re},p_\mathrm{im}) =
    /// (a+\varepsilon_\mathrm{re}) + (b+\varepsilon_\mathrm{im})i,
    /// $$
    /// where $a=r\cos(\pi\theta)$ and $b=r\sin(\pi\theta)$.
    /// - If $a$ is infinite, zero, or NaN, $\varepsilon_\mathrm{re}$ may be ignored or assumed to
    ///   be 0.
    /// - If $a$ is finite and nonzero, then $|\varepsilon_\mathrm{re}| \leq 2^{\lfloor\log_2
    ///   |a|\rfloor-p_\mathrm{re}}$.
    /// - If $b$ is infinite, zero, or NaN, $\varepsilon_\mathrm{im}$ may be ignored or assumed to
    ///   be 0.
    /// - If $b$ is finite and nonzero, then $|\varepsilon_\mathrm{im}| \leq 2^{\lfloor\log_2
    ///   |b|\rfloor-p_\mathrm{im}}$.
    ///
    /// This is the inverse of [`ComplexFloat::polar_form_pi_prec_round`], except for rounding. $r$
    /// may be negative; the result is then the opposite of the result for $-r$.
    ///
    /// See [`ComplexFloat::from_polar_form_pi_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::from_polar_form_pi_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m \log m \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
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
    /// use malachite_float::{ComplexFloat, Float};
    /// use std::cmp::Ordering::*;
    ///
    /// // a quarter of a turn: the result is imaginary
    /// let r = Float::from_str("3.0").unwrap();
    /// let theta = Float::from_str("0.5").unwrap();
    /// let (z, o_re, o_im) = ComplexFloat::from_polar_form_pi_prec_ref(&r, &theta, 2, 2);
    /// assert_eq!(z.to_string(), "3.0i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Equal);
    ///
    /// let r = Float::from_str("3.0").unwrap();
    /// let theta = Float::from_str("0.7").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexFloat::from_polar_form_pi_prec_ref(&r, &theta, 5, 20);
    /// assert_eq!(z.to_string(), "-1.69+2.4944077i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::from_polar_form_pi_prec_ref(&r, &theta, 20, 5);
    /// assert_eq!(z.to_string(), "-1.6667099+2.50i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn from_polar_form_pi_prec_ref(
        r: &Float,
        theta: &Float,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        from_polar_form_helper(r, theta, Some(2), (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes the [`ComplexFloat`] with the given polar form, that is, with absolute value $r$
    /// and argument $\theta$, measured in half-turns (multiples of $\pi$), rounding the real and
    /// imaginary parts with the specified rounding modes. The [`Float`]s are taken by value. Two
    /// [`Ordering`]s are also returned, indicating whether the rounded real and imaginary parts are
    /// less than, equal to, or greater than the exact parts. Although `NaN`s are not comparable to
    /// any [`Float`], whenever a part of the result is `NaN` the corresponding [`Ordering`] is
    /// `Equal`.
    ///
    /// The precision of both parts is the maximum of the precisions of the inputs. See
    /// [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(r,\theta,m_\mathrm{re},m_\mathrm{im}) =
    /// (a+\varepsilon_\mathrm{re}) + (b+\varepsilon_\mathrm{im})i,
    /// $$
    /// where $a=r\cos(\pi\theta)$ and $b=r\sin(\pi\theta)$.
    /// - If $a$ is infinite, zero, or NaN, $\varepsilon_\mathrm{re}$ may be ignored or assumed to
    ///   be 0.
    /// - If $a$ is finite and nonzero, and $m_\mathrm{re}$ is not `Nearest`, then
    ///   $|\varepsilon_\mathrm{re}| < 2^{\lfloor\log_2 |a|\rfloor-p+1}$.
    /// - If $a$ is finite and nonzero, and $m_\mathrm{re}$ is `Nearest`, then
    ///   $|\varepsilon_\mathrm{re}| \leq 2^{\lfloor\log_2 |a|\rfloor-p}$.
    /// - If $b$ is infinite, zero, or NaN, $\varepsilon_\mathrm{im}$ may be ignored or assumed to
    ///   be 0.
    /// - If $b$ is finite and nonzero, and $m_\mathrm{im}$ is not `Nearest`, then
    ///   $|\varepsilon_\mathrm{im}| < 2^{\lfloor\log_2 |b|\rfloor-p+1}$.
    /// - If $b$ is finite and nonzero, and $m_\mathrm{im}$ is `Nearest`, then
    ///   $|\varepsilon_\mathrm{im}| \leq 2^{\lfloor\log_2 |b|\rfloor-p}$.
    ///
    /// Here $p$ is the maximum of the precisions of the inputs.
    ///
    /// This is the inverse of [`ComplexFloat::polar_form_pi_prec_round`], except for rounding. $r$
    /// may be negative; the result is then the opposite of the result for $-r$.
    ///
    /// See [`ComplexFloat::from_polar_form_pi_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::from_polar_form_pi_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(r.significant_bits(),
    /// theta.significant_bits())`.
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part cannot be represented
    /// exactly with the maximum of the precisions of the inputs.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::{ComplexFloat, Float};
    /// use std::cmp::Ordering::*;
    ///
    /// let r = Float::from_str("3.0").unwrap();
    /// let theta = Float::from_str("0.7").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::from_polar_form_pi_round(r.clone(), theta.clone(), Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-1.75+2.50i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::from_polar_form_pi_round(r.clone(), theta.clone(), Ceiling, Floor);
    /// assert_eq!(z.to_string(), "-1.62+2.25i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::from_polar_form_pi_round(r, theta, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-1.62+2.50i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn from_polar_form_pi_round(
        r: Float,
        theta: Float,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = max(r.significant_bits(), theta.significant_bits());
        from_polar_form_helper(&r, &theta, Some(2), (prec, prec), (rm_re, rm_im))
    }

    /// Computes the [`ComplexFloat`] with the given polar form, that is, with absolute value $r$
    /// and argument $\theta$, measured in half-turns (multiples of $\pi$), rounding the real and
    /// imaginary parts with the specified rounding modes. The [`Float`]s are taken by reference.
    /// Two [`Ordering`]s are also returned, indicating whether the rounded real and imaginary parts
    /// are less than, equal to, or greater than the exact parts. Although `NaN`s are not comparable
    /// to any [`Float`], whenever a part of the result is `NaN` the corresponding [`Ordering`] is
    /// `Equal`.
    ///
    /// The precision of both parts is the maximum of the precisions of the inputs. See
    /// [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(r,\theta,m_\mathrm{re},m_\mathrm{im}) =
    /// (a+\varepsilon_\mathrm{re}) + (b+\varepsilon_\mathrm{im})i,
    /// $$
    /// where $a=r\cos(\pi\theta)$ and $b=r\sin(\pi\theta)$.
    /// - If $a$ is infinite, zero, or NaN, $\varepsilon_\mathrm{re}$ may be ignored or assumed to
    ///   be 0.
    /// - If $a$ is finite and nonzero, and $m_\mathrm{re}$ is not `Nearest`, then
    ///   $|\varepsilon_\mathrm{re}| < 2^{\lfloor\log_2 |a|\rfloor-p+1}$.
    /// - If $a$ is finite and nonzero, and $m_\mathrm{re}$ is `Nearest`, then
    ///   $|\varepsilon_\mathrm{re}| \leq 2^{\lfloor\log_2 |a|\rfloor-p}$.
    /// - If $b$ is infinite, zero, or NaN, $\varepsilon_\mathrm{im}$ may be ignored or assumed to
    ///   be 0.
    /// - If $b$ is finite and nonzero, and $m_\mathrm{im}$ is not `Nearest`, then
    ///   $|\varepsilon_\mathrm{im}| < 2^{\lfloor\log_2 |b|\rfloor-p+1}$.
    /// - If $b$ is finite and nonzero, and $m_\mathrm{im}$ is `Nearest`, then
    ///   $|\varepsilon_\mathrm{im}| \leq 2^{\lfloor\log_2 |b|\rfloor-p}$.
    ///
    /// Here $p$ is the maximum of the precisions of the inputs.
    ///
    /// This is the inverse of [`ComplexFloat::polar_form_pi_prec_round`], except for rounding. $r$
    /// may be negative; the result is then the opposite of the result for $-r$.
    ///
    /// See [`ComplexFloat::from_polar_form_pi_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::from_polar_form_pi_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(r.significant_bits(),
    /// theta.significant_bits())`.
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part cannot be represented
    /// exactly with the maximum of the precisions of the inputs.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::{ComplexFloat, Float};
    /// use std::cmp::Ordering::*;
    ///
    /// let r = Float::from_str("3.0").unwrap();
    /// let theta = Float::from_str("0.7").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::from_polar_form_pi_round_ref(&r, &theta, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-1.75+2.50i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::from_polar_form_pi_round_ref(&r, &theta, Ceiling, Floor);
    /// assert_eq!(z.to_string(), "-1.62+2.25i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::from_polar_form_pi_round_ref(&r, &theta, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-1.62+2.50i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn from_polar_form_pi_round_ref(
        r: &Float,
        theta: &Float,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = max(r.significant_bits(), theta.significant_bits());
        from_polar_form_helper(r, theta, Some(2), (prec, prec), (rm_re, rm_im))
    }
}

impl FromPolarForm<Float> for ComplexFloat {
    /// Computes the [`ComplexFloat`] with the given polar form, that is, with absolute value $r$
    /// and argument $\theta$, in radians, taking the [`Float`]s by value. The precision of both
    /// parts is the maximum of the precisions of the inputs, and they are rounded to the nearest
    /// values of that precision.
    ///
    /// $$
    /// f(r,\theta) = (a+\varepsilon_\mathrm{re}) + (b+\varepsilon_\mathrm{im})i,
    /// $$
    /// where $a=r\cos\theta$ and $b=r\sin\theta$.
    /// - If $a$ is infinite, zero, or NaN, $\varepsilon_\mathrm{re}$ may be ignored or assumed to
    ///   be 0.
    /// - If $a$ is finite and nonzero, then $|\varepsilon_\mathrm{re}| \leq 2^{\lfloor\log_2
    ///   |a|\rfloor-p}$.
    /// - If $b$ is infinite, zero, or NaN, $\varepsilon_\mathrm{im}$ may be ignored or assumed to
    ///   be 0.
    /// - If $b$ is finite and nonzero, then $|\varepsilon_\mathrm{im}| \leq 2^{\lfloor\log_2
    ///   |b|\rfloor-p}$.
    ///
    /// Here $p$ is the maximum of the precisions of the inputs.
    ///
    /// See [`ComplexFloat::from_polar_form_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::from_polar_form_round`] instead. If you want to specify the output
    /// precisions, consider using [`ComplexFloat::from_polar_form_prec`]. If you want both of these
    /// things, consider using [`ComplexFloat::from_polar_form_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n (\log n)^3 \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(r.significant_bits(),
    /// theta.significant_bits())`, and $e$ is the exponent of `theta` (0 if it is negative).
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::trigonometric::traits::FromPolarForm;
    /// use malachite_float::{ComplexFloat, Float};
    ///
    /// let r = Float::from_str("2.7182818").unwrap();
    /// let theta = Float::from_str("1.0471976").unwrap();
    /// assert_eq!(
    ///     ComplexFloat::from_polar_form(r, theta).to_string(),
    ///     "1.359140798+2.354101151i"
    /// );
    ///
    /// let r = Float::from_str("3.0").unwrap();
    /// let theta = Float::from_str("-0.0").unwrap();
    /// assert_eq!(
    ///     ComplexFloat::from_polar_form(r, theta).to_string(),
    ///     "3.0-0.0i"
    /// );
    /// ```
    #[inline]
    fn from_polar_form(r: Float, theta: Float) -> Self {
        Self::from_polar_form_round(r, theta, Nearest, Nearest).0
    }
}

impl FromPolarForm<&Float> for ComplexFloat {
    /// Computes the [`ComplexFloat`] with the given polar form, that is, with absolute value $r$
    /// and argument $\theta$, in radians, taking the [`Float`]s by reference. The precision of both
    /// parts is the maximum of the precisions of the inputs, and they are rounded to the nearest
    /// values of that precision.
    ///
    /// $$
    /// f(r,\theta) = (a+\varepsilon_\mathrm{re}) + (b+\varepsilon_\mathrm{im})i,
    /// $$
    /// where $a=r\cos\theta$ and $b=r\sin\theta$.
    /// - If $a$ is infinite, zero, or NaN, $\varepsilon_\mathrm{re}$ may be ignored or assumed to
    ///   be 0.
    /// - If $a$ is finite and nonzero, then $|\varepsilon_\mathrm{re}| \leq 2^{\lfloor\log_2
    ///   |a|\rfloor-p}$.
    /// - If $b$ is infinite, zero, or NaN, $\varepsilon_\mathrm{im}$ may be ignored or assumed to
    ///   be 0.
    /// - If $b$ is finite and nonzero, then $|\varepsilon_\mathrm{im}| \leq 2^{\lfloor\log_2
    ///   |b|\rfloor-p}$.
    ///
    /// Here $p$ is the maximum of the precisions of the inputs.
    ///
    /// See [`ComplexFloat::from_polar_form_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::from_polar_form_round`] instead. If you want to specify the output
    /// precisions, consider using [`ComplexFloat::from_polar_form_prec`]. If you want both of these
    /// things, consider using [`ComplexFloat::from_polar_form_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n (\log n)^3 \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(r.significant_bits(),
    /// theta.significant_bits())`, and $e$ is the exponent of `theta` (0 if it is negative).
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::trigonometric::traits::FromPolarForm;
    /// use malachite_float::{ComplexFloat, Float};
    ///
    /// let r = Float::from_str("2.7182818").unwrap();
    /// let theta = Float::from_str("1.0471976").unwrap();
    /// assert_eq!(
    ///     ComplexFloat::from_polar_form(&r, &theta).to_string(),
    ///     "1.359140798+2.354101151i"
    /// );
    ///
    /// let r = Float::from_str("3.0").unwrap();
    /// let theta = Float::from_str("-0.0").unwrap();
    /// assert_eq!(
    ///     ComplexFloat::from_polar_form(&r, &theta).to_string(),
    ///     "3.0-0.0i"
    /// );
    /// ```
    #[inline]
    fn from_polar_form(r: &Float, theta: &Float) -> Self {
        Self::from_polar_form_round_ref(r, theta, Nearest, Nearest).0
    }
}
