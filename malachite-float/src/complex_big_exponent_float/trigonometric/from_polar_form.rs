// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::big_exponent_float::arithmetic::mul_rational::{finite_to_float, from_float_result};
use crate::big_exponent_float::trigonometric::sin_cos::{
    TrigFunction, float_exponent, trig_helper, trig_with_period_helper,
};
use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_float::arithmetic::div::working_prec;
use alloc::borrow::Cow;
use core::cmp::Ordering::{self, *};
use core::cmp::max;
use malachite_base::num::basic::integers::PrimitiveInt;
use malachite_base::num::basic::traits::{NaN, One, Zero};
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::exponential::traits::FloorLogBase2;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::integer::Integer;
use malachite_nz::natural::Natural;
use malachite_nz::platform::Limb;

// The sine or cosine of an angle, in radians if u is `None` and in uths of a turn otherwise.
fn trig(
    f: TrigFunction,
    theta: &BigExponentFloat,
    u: Option<u64>,
    prec: u64,
) -> (BigExponentFloat, Ordering) {
    match u {
        None => trig_helper(f, theta, prec, Nearest, true),
        Some(u) => trig_with_period_helper(f, theta, u, prec, Nearest, true),
    }
}

// The cosine and sine of a finite nonzero angle, in that order. If the angle is in the range of
// `Float`s, they are computed together.
fn cos_and_sin(
    theta: &BigExponentFloat,
    u: Option<u64>,
    prec: u64,
) -> [(BigExponentFloat, Ordering); 2] {
    if let Some(e) = float_exponent(theta) {
        let x = finite_to_float(Cow::Borrowed(theta), e);
        let (s, c, o_s, o_c) = match u {
            None => x.sin_cos_prec_ref(prec),
            Some(u) => x.sin_cos_with_period_prec_ref(u, prec),
        };
        if let Some(c) = from_float_result((c, o_c), None)
            && let Some(s) = from_float_result((s, o_s), None)
        {
            return [c, s];
        }
    }
    [TrigFunction::Cos, TrigFunction::Sin].map(|f| trig(f, theta, u, prec))
}

// If every number whose absolute value is less than |v|, by a relative amount of less than 2^g,
// rounds to `prec` bits in the same way, returns such a number.
//
// Let b be the greater of `prec` + 1 and the precision of v, and let e be the exponent of v, so
// that 2^(e - 1) <= |v| < 2^e. Since v has at most b bits, the next number with b bits, toward
// zero, is at least 2^(e - b - 1) away. The condition g <= -b - 1 ensures that the numbers in
// question are closer to v than that.
fn nudged_toward_zero(v: BigExponentFloat, g: &Integer, prec: u64) -> Option<BigExponentFloat> {
    let b = max(prec + 1, v.get_prec().unwrap());
    if *g > -Integer::from(b + 1) {
        return None;
    }
    // 2^(e - b - 2)
    let offset = BigExponentFloat::from_parts(
        v > 0u32,
        v.get_exponent().unwrap() - Integer::from(b + 1),
        Natural::ONE,
    );
    Some(v - offset)
}

// The parts of the number with absolute value r and argument theta, not yet rounded: rounding
// either part of the result to the corresponding precision, with any rounding mode, gives the same
// value and `Ordering` as rounding that part of the exact number. r and theta are finite, r is
// nonzero, and u is not 0.
//
// Each part is a product of r and a sine or cosine, computed in a Ziv loop. The loop would never
// end if the product were a number with at most one more bit than the precision. But the sine and
// cosine of a nonzero angle in radians are transcendental, and those of a rational number of turns
// are either irrational or 0, ±1/2, or ±1 (this is Niven's theorem). In the latter case the sine
// or cosine is computed exactly, and so is the product.
//
// The loop would take too long if the angle were tiny, because r cos(theta) is very close to r, and
// r sin(theta) is very close to r theta if theta is in radians. If |theta| < 2^e, then 1 -
// cos(theta) < 2^(2e - 1) and 1 - sin(theta) / theta < 2^(2e - 2), so that such a product can be
// replaced by a number that is slightly closer to zero than r or r theta.
pub(crate) fn unrounded_from_polar_form(
    r: &BigExponentFloat,
    theta: &BigExponentFloat,
    u: Option<u64>,
    (prec_re, prec_im): (u64, u64),
) -> ComplexBigExponentFloat {
    let Some(e) = theta.get_exponent() else {
        return ComplexBigExponentFloat {
            real: r.clone(),
            imaginary: BigExponentFloat::ZERO,
        };
    };
    // The angle in radians is less than 2^e in absolute value. (2π < 2^3)
    let e = u.map_or_else(
        || e.clone(),
        |u| e + Integer::from(3 - i64::exact_from(u.floor_log_base_2())),
    );
    let g = (e << 1u32) - Integer::ONE;
    let real = nudged_toward_zero(r.clone(), &g, prec_re);
    let g = g - Integer::ONE;
    let imaginary = if u.is_none() && g <= -Integer::from(prec_im) {
        nudged_toward_zero(r * theta, &g, prec_im)
    } else {
        None
    };
    let w = working_prec(max(prec_re, prec_im));
    let part = |f: TrigFunction, start: Option<(BigExponentFloat, Ordering)>, prec: u64| {
        let mut w = w;
        let mut increment = Limb::WIDTH;
        let (mut y, mut o) = start.unwrap_or_else(|| trig(f, theta, u, w));
        loop {
            if o == Equal {
                return y * r;
            }
            let q = y.mul_prec_val_ref(r, w).0;
            let t = q.round_to_prec_ref(prec + 1).0;
            // Two roundings give a relative error of slightly over 2^(1 - w) at most, and |q| <
            // 2^e, so the error is less than 2^(e + 2 - w). If t, the nearest number to q with
            // `prec` + 1 bits, is farther away than that, then q and the exact product round alike.
            let e = q.get_exponent().unwrap() - Integer::from(w - 2);
            if (&q - &t).get_exponent().is_some_and(|d| *d > e) {
                return q;
            }
            w += increment;
            increment = w >> 1;
            (y, o) = trig(f, theta, u, w);
        }
    };
    let (cos, sin) = if real.is_none() && imaginary.is_none() {
        let [cos, sin] = cos_and_sin(theta, u, w);
        (Some(cos), Some(sin))
    } else {
        (None, None)
    };
    ComplexBigExponentFloat {
        real: real.unwrap_or_else(|| part(TrigFunction::Cos, cos, prec_re)),
        imaginary: imaginary.unwrap_or_else(|| part(TrigFunction::Sin, sin, prec_im)),
    }
}

fn from_polar_form_helper(
    r: &BigExponentFloat,
    theta: &BigExponentFloat,
    u: Option<u64>,
    (prec_re, prec_im): (u64, u64),
    (rm_re, rm_im): (RoundingMode, RoundingMode),
) -> (ComplexBigExponentFloat, Ordering, Ordering) {
    assert_ne!(prec_re, 0);
    assert_ne!(prec_im, 0);
    let (real, imaginary) = if *r == 0u32 {
        (BigExponentFloat::ZERO, BigExponentFloat::ZERO)
    } else if !theta.is_finite() || u == Some(0) {
        let real = if r.is_infinite() {
            r.clone()
        } else {
            BigExponentFloat::NAN
        };
        (real, BigExponentFloat::NAN)
    } else if r.is_finite() {
        let z = unrounded_from_polar_form(r, theta, u, (prec_re, prec_im));
        let (real, o_re) = z.real.round_to_prec_round(prec_re, rm_re);
        let (imaginary, o_im) = z.imaginary.round_to_prec_round(prec_im, rm_im);
        return (ComplexBigExponentFloat { real, imaginary }, o_re, o_im);
    } else {
        // A part is zero if the cosine or sine is, even though r is infinite or NaN.
        let [real, imaginary] = [TrigFunction::Cos, TrigFunction::Sin].map(|f| {
            let y = trig(f, theta, u, 1).0;
            if y == 0u32 { y } else { y * r }
        });
        (real, imaginary)
    };
    (ComplexBigExponentFloat { real, imaginary }, Equal, Equal)
}

impl ComplexBigExponentFloat {
    /// Computes the [`ComplexBigExponentFloat`] with the given polar form, that is, with absolute
    /// value $r$ and argument $\theta$, in radians, rounding the real and imaginary parts to the
    /// specified precisions and with the specified rounding modes. The [`BigExponentFloat`]s are
    /// taken by value. Two [`Ordering`]s are also returned, indicating whether the rounded real and
    /// imaginary parts are less than, equal to, or greater than the exact parts. Although `NaN`s
    /// are not comparable to any [`BigExponentFloat`], whenever a part of the result is `NaN` the
    /// corresponding [`Ordering`] is `Equal`.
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
    /// This is the inverse of [`ComplexBigExponentFloat::polar_form_prec_round`], except for
    /// rounding. $r$ may be negative; the result is then the opposite of the result for $-r$.
    ///
    /// Special cases:
    /// - If $r=0$, the result is 0, even if $\theta$ is NaN or infinite.
    /// - Otherwise, if $\theta$ is NaN or infinite, the result is $r+\text{NaN}i$ if $r=\pm\infty$,
    ///   and $\text{NaN}+\text{NaN}i$ otherwise.
    /// - Otherwise, if the cosine or the sine is zero, then so is the corresponding part, even if
    ///   $r$ is infinite or NaN.
    /// - Otherwise, if $r$ is infinite, then so are the parts, with the signs that the products
    ///   have, and if $r$ is NaN, then so are the parts.
    ///
    /// Warning: an angle with exponent $e > 0$ is reduced modulo $\pi/2$, which takes about $e$
    /// bits of $\pi$. The time and memory needed therefore grow with the exponent, without any
    /// limit.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::from_polar_form_prec`] instead.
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
    /// use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};
    /// use std::cmp::Ordering::*;
    ///
    /// let r = BigExponentFloat::from_str("3.0").unwrap();
    /// let theta = BigExponentFloat::from_str("2.0").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::from_polar_form_prec_round(
    ///     r.clone(),
    ///     theta.clone(),
    ///     5,
    ///     20,
    ///     Floor,
    ///     Ceiling,
    /// );
    /// assert_eq!(z.to_string(), "-1.2+2.7278938i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::from_polar_form_prec_round(
    ///     r.clone(),
    ///     theta.clone(),
    ///     20,
    ///     5,
    ///     Ceiling,
    ///     Floor,
    /// );
    /// assert_eq!(z.to_string(), "-1.248440+2.62i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::from_polar_form_prec_round(r, theta, 20, 20, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-1.248440+2.7278938i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn from_polar_form_prec_round(
        r: BigExponentFloat,
        theta: BigExponentFloat,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        from_polar_form_helper(&r, &theta, None, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes the [`ComplexBigExponentFloat`] with the given polar form, that is, with absolute
    /// value $r$ and argument $\theta$, in radians, rounding the real and imaginary parts to the
    /// specified precisions and with the specified rounding modes. The [`BigExponentFloat`]s are
    /// taken by reference. Two [`Ordering`]s are also returned, indicating whether the rounded real
    /// and imaginary parts are less than, equal to, or greater than the exact parts. Although
    /// `NaN`s are not comparable to any [`BigExponentFloat`], whenever a part of the result is
    /// `NaN` the corresponding [`Ordering`] is `Equal`.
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
    /// This is the inverse of [`ComplexBigExponentFloat::polar_form_prec_round`], except for
    /// rounding. $r$ may be negative; the result is then the opposite of the result for $-r$.
    ///
    /// Special cases:
    /// - If $r=0$, the result is 0, even if $\theta$ is NaN or infinite.
    /// - Otherwise, if $\theta$ is NaN or infinite, the result is $r+\text{NaN}i$ if $r=\pm\infty$,
    ///   and $\text{NaN}+\text{NaN}i$ otherwise.
    /// - Otherwise, if the cosine or the sine is zero, then so is the corresponding part, even if
    ///   $r$ is infinite or NaN.
    /// - Otherwise, if $r$ is infinite, then so are the parts, with the signs that the products
    ///   have, and if $r$ is NaN, then so are the parts.
    ///
    /// Warning: an angle with exponent $e > 0$ is reduced modulo $\pi/2$, which takes about $e$
    /// bits of $\pi$. The time and memory needed therefore grow with the exponent, without any
    /// limit.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::from_polar_form_prec`] instead.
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
    /// use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};
    /// use std::cmp::Ordering::*;
    ///
    /// let r = BigExponentFloat::from_str("3.0").unwrap();
    /// let theta = BigExponentFloat::from_str("2.0").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::from_polar_form_prec_round_ref(
    ///     &r, &theta, 5, 20, Floor, Ceiling,
    /// );
    /// assert_eq!(z.to_string(), "-1.2+2.7278938i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::from_polar_form_prec_round_ref(
    ///     &r, &theta, 20, 5, Ceiling, Floor,
    /// );
    /// assert_eq!(z.to_string(), "-1.248440+2.62i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::from_polar_form_prec_round_ref(
    ///     &r, &theta, 20, 20, Nearest, Nearest,
    /// );
    /// assert_eq!(z.to_string(), "-1.248440+2.7278938i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn from_polar_form_prec_round_ref(
        r: &BigExponentFloat,
        theta: &BigExponentFloat,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        from_polar_form_helper(r, theta, None, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes the [`ComplexBigExponentFloat`] with the given polar form, that is, with absolute
    /// value $r$ and argument $\theta$, in radians, rounding the real and imaginary parts to the
    /// nearest values of the specified precisions. The [`BigExponentFloat`]s are taken by value.
    /// Two [`Ordering`]s are also returned, indicating whether the rounded real and imaginary parts
    /// are less than, equal to, or greater than the exact parts. Although `NaN`s are not comparable
    /// to any [`BigExponentFloat`], whenever a part of the result is `NaN` the corresponding
    /// [`Ordering`] is `Equal`.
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
    /// This is the inverse of [`ComplexBigExponentFloat::polar_form_prec_round`], except for
    /// rounding. $r$ may be negative; the result is then the opposite of the result for $-r$.
    ///
    /// See [`ComplexBigExponentFloat::from_polar_form_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::from_polar_form_prec_round`] instead.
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
    /// use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};
    /// use std::cmp::Ordering::*;
    ///
    /// let r = BigExponentFloat::from_str("3.0").unwrap();
    /// let theta = BigExponentFloat::from_str("2.0").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::from_polar_form_prec(r.clone(), theta.clone(), 5, 20);
    /// assert_eq!(z.to_string(), "-1.2+2.7278938i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::from_polar_form_prec(r, theta, 20, 5);
    /// assert_eq!(z.to_string(), "-1.248440+2.75i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn from_polar_form_prec(
        r: BigExponentFloat,
        theta: BigExponentFloat,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        from_polar_form_helper(&r, &theta, None, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes the [`ComplexBigExponentFloat`] with the given polar form, that is, with absolute
    /// value $r$ and argument $\theta$, in radians, rounding the real and imaginary parts to the
    /// nearest values of the specified precisions. The [`BigExponentFloat`]s are taken by
    /// reference. Two [`Ordering`]s are also returned, indicating whether the rounded real and
    /// imaginary parts are less than, equal to, or greater than the exact parts. Although `NaN`s
    /// are not comparable to any [`BigExponentFloat`], whenever a part of the result is `NaN` the
    /// corresponding [`Ordering`] is `Equal`.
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
    /// This is the inverse of [`ComplexBigExponentFloat::polar_form_prec_round`], except for
    /// rounding. $r$ may be negative; the result is then the opposite of the result for $-r$.
    ///
    /// See [`ComplexBigExponentFloat::from_polar_form_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::from_polar_form_prec_round`] instead.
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
    /// use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};
    /// use std::cmp::Ordering::*;
    ///
    /// let r = BigExponentFloat::from_str("3.0").unwrap();
    /// let theta = BigExponentFloat::from_str("2.0").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::from_polar_form_prec_ref(&r, &theta, 5, 20);
    /// assert_eq!(z.to_string(), "-1.2+2.7278938i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::from_polar_form_prec_ref(&r, &theta, 20, 5);
    /// assert_eq!(z.to_string(), "-1.248440+2.75i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn from_polar_form_prec_ref(
        r: &BigExponentFloat,
        theta: &BigExponentFloat,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        from_polar_form_helper(r, theta, None, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes the [`ComplexBigExponentFloat`] with the given polar form, that is, with absolute
    /// value $r$ and argument $\theta$, measured in $u$ths of a turn, rounding the real and
    /// imaginary parts to the specified precisions and with the specified rounding modes. The
    /// [`BigExponentFloat`]s are taken by value. Two [`Ordering`]s are also returned, indicating
    /// whether the rounded real and imaginary parts are less than, equal to, or greater than the
    /// exact parts. Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever a part
    /// of the result is `NaN` the corresponding [`Ordering`] is `Equal`.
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
    /// This is the inverse of [`ComplexBigExponentFloat::polar_form_with_period_prec_round`],
    /// except for rounding. $r$ may be negative; the result is then the opposite of the result for
    /// $-r$.
    ///
    /// Special cases:
    /// - If $r=0$, the result is 0, even if $\theta$ is NaN or infinite.
    /// - Otherwise, if $\theta$ is NaN or infinite, or $u=0$, the result is $r+\text{NaN}i$ if
    ///   $r=\pm\infty$, and $\text{NaN}+\text{NaN}i$ otherwise.
    /// - Otherwise, if the cosine or the sine is zero, then so is the corresponding part, even if
    ///   $r$ is infinite or NaN.
    /// - Otherwise, if $r$ is infinite, then so are the parts, with the signs that the products
    ///   have, and if $r$ is NaN, then so are the parts.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::from_polar_form_with_period_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m \log m \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is
    /// `max(r.significant_bits(), theta.significant_bits())` plus the number of bits of the
    /// exponent of `theta`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part cannot be represented exactly with the corresponding precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};
    /// use std::cmp::Ordering::*;
    ///
    /// // a sixth of a turn: the cosine is exactly 1/2
    /// let r = BigExponentFloat::from_str("3.0").unwrap();
    /// let theta = BigExponentFloat::from_str("60.0").unwrap();
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::from_polar_form_with_period_prec_round(
    ///     r, theta, 360, 2, 20, Exact, Nearest,
    /// );
    /// assert_eq!(z.to_string(), "1.5+2.598076i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Less);
    ///
    /// let r = BigExponentFloat::from_str("3.0").unwrap();
    /// let theta = BigExponentFloat::from_str("100.0").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::from_polar_form_with_period_prec_round(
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
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::from_polar_form_with_period_prec_round(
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
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::from_polar_form_with_period_prec_round(
    ///     r, theta, 360, 20, 20, Nearest, Nearest,
    /// );
    /// assert_eq!(z.to_string(), "-0.5209446+2.954422i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn from_polar_form_with_period_prec_round(
        r: BigExponentFloat,
        theta: BigExponentFloat,
        u: u64,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        from_polar_form_helper(&r, &theta, Some(u), (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes the [`ComplexBigExponentFloat`] with the given polar form, that is, with absolute
    /// value $r$ and argument $\theta$, measured in $u$ths of a turn, rounding the real and
    /// imaginary parts to the specified precisions and with the specified rounding modes. The
    /// [`BigExponentFloat`]s are taken by reference. Two [`Ordering`]s are also returned,
    /// indicating whether the rounded real and imaginary parts are less than, equal to, or greater
    /// than the exact parts. Although `NaN`s are not comparable to any [`BigExponentFloat`],
    /// whenever a part of the result is `NaN` the corresponding [`Ordering`] is `Equal`.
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
    /// This is the inverse of [`ComplexBigExponentFloat::polar_form_with_period_prec_round`],
    /// except for rounding. $r$ may be negative; the result is then the opposite of the result for
    /// $-r$.
    ///
    /// Special cases:
    /// - If $r=0$, the result is 0, even if $\theta$ is NaN or infinite.
    /// - Otherwise, if $\theta$ is NaN or infinite, or $u=0$, the result is $r+\text{NaN}i$ if
    ///   $r=\pm\infty$, and $\text{NaN}+\text{NaN}i$ otherwise.
    /// - Otherwise, if the cosine or the sine is zero, then so is the corresponding part, even if
    ///   $r$ is infinite or NaN.
    /// - Otherwise, if $r$ is infinite, then so are the parts, with the signs that the products
    ///   have, and if $r$ is NaN, then so are the parts.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::from_polar_form_with_period_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m \log m \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is
    /// `max(r.significant_bits(), theta.significant_bits())` plus the number of bits of the
    /// exponent of `theta`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part cannot be represented exactly with the corresponding precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};
    /// use std::cmp::Ordering::*;
    ///
    /// // a sixth of a turn: the cosine is exactly 1/2
    /// let r = BigExponentFloat::from_str("3.0").unwrap();
    /// let theta = BigExponentFloat::from_str("60.0").unwrap();
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::from_polar_form_with_period_prec_round_ref(
    ///     &r, &theta, 360, 2, 20, Exact, Nearest,
    /// );
    /// assert_eq!(z.to_string(), "1.5+2.598076i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Less);
    ///
    /// let r = BigExponentFloat::from_str("3.0").unwrap();
    /// let theta = BigExponentFloat::from_str("100.0").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::from_polar_form_with_period_prec_round_ref(
    ///     &r, &theta, 360, 5, 20, Floor, Ceiling,
    /// );
    /// assert_eq!(z.to_string(), "-0.531+2.9544258i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::from_polar_form_with_period_prec_round_ref(
    ///     &r, &theta, 360, 20, 5, Ceiling, Floor,
    /// );
    /// assert_eq!(z.to_string(), "-0.52094364+2.88i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::from_polar_form_with_period_prec_round_ref(
    ///     &r, &theta, 360, 20, 20, Nearest, Nearest,
    /// );
    /// assert_eq!(z.to_string(), "-0.5209446+2.954422i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn from_polar_form_with_period_prec_round_ref(
        r: &BigExponentFloat,
        theta: &BigExponentFloat,
        u: u64,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        from_polar_form_helper(r, theta, Some(u), (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes the [`ComplexBigExponentFloat`] with the given polar form, that is, with absolute
    /// value $r$ and argument $\theta$, measured in $u$ths of a turn, rounding the real and
    /// imaginary parts to the nearest values of the specified precisions. The [`BigExponentFloat`]s
    /// are taken by value. Two [`Ordering`]s are also returned, indicating whether the rounded real
    /// and imaginary parts are less than, equal to, or greater than the exact parts. Although
    /// `NaN`s are not comparable to any [`BigExponentFloat`], whenever a part of the result is
    /// `NaN` the corresponding [`Ordering`] is `Equal`.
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
    /// This is the inverse of [`ComplexBigExponentFloat::polar_form_with_period_prec_round`],
    /// except for rounding. $r$ may be negative; the result is then the opposite of the result for
    /// $-r$.
    ///
    /// See [`ComplexBigExponentFloat::from_polar_form_with_period_prec_round`] for the special
    /// cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::from_polar_form_with_period_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m \log m \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is
    /// `max(r.significant_bits(), theta.significant_bits())` plus the number of bits of the
    /// exponent of `theta`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};
    /// use std::cmp::Ordering::*;
    ///
    /// // a sixth of a turn: the cosine is exactly 1/2
    /// let r = BigExponentFloat::from_str("3.0").unwrap();
    /// let theta = BigExponentFloat::from_str("60.0").unwrap();
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::from_polar_form_with_period_prec(r, theta, 360, 2, 20);
    /// assert_eq!(z.to_string(), "1.5+2.598076i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Less);
    ///
    /// let r = BigExponentFloat::from_str("3.0").unwrap();
    /// let theta = BigExponentFloat::from_str("100.0").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::from_polar_form_with_period_prec(
    ///     r.clone(),
    ///     theta.clone(),
    ///     360,
    ///     5,
    ///     20,
    /// );
    /// assert_eq!(z.to_string(), "-0.531+2.954422i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::from_polar_form_with_period_prec(r, theta, 360, 20, 5);
    /// assert_eq!(z.to_string(), "-0.5209446+3.0i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn from_polar_form_with_period_prec(
        r: BigExponentFloat,
        theta: BigExponentFloat,
        u: u64,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        from_polar_form_helper(&r, &theta, Some(u), (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes the [`ComplexBigExponentFloat`] with the given polar form, that is, with absolute
    /// value $r$ and argument $\theta$, measured in $u$ths of a turn, rounding the real and
    /// imaginary parts to the nearest values of the specified precisions. The [`BigExponentFloat`]s
    /// are taken by reference. Two [`Ordering`]s are also returned, indicating whether the rounded
    /// real and imaginary parts are less than, equal to, or greater than the exact parts. Although
    /// `NaN`s are not comparable to any [`BigExponentFloat`], whenever a part of the result is
    /// `NaN` the corresponding [`Ordering`] is `Equal`.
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
    /// This is the inverse of [`ComplexBigExponentFloat::polar_form_with_period_prec_round`],
    /// except for rounding. $r$ may be negative; the result is then the opposite of the result for
    /// $-r$.
    ///
    /// See [`ComplexBigExponentFloat::from_polar_form_with_period_prec_round`] for the special
    /// cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::from_polar_form_with_period_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m \log m \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is
    /// `max(r.significant_bits(), theta.significant_bits())` plus the number of bits of the
    /// exponent of `theta`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};
    /// use std::cmp::Ordering::*;
    ///
    /// // a sixth of a turn: the cosine is exactly 1/2
    /// let r = BigExponentFloat::from_str("3.0").unwrap();
    /// let theta = BigExponentFloat::from_str("60.0").unwrap();
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::from_polar_form_with_period_prec_ref(&r, &theta, 360, 2, 20);
    /// assert_eq!(z.to_string(), "1.5+2.598076i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Less);
    ///
    /// let r = BigExponentFloat::from_str("3.0").unwrap();
    /// let theta = BigExponentFloat::from_str("100.0").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::from_polar_form_with_period_prec_ref(&r, &theta, 360, 5, 20);
    /// assert_eq!(z.to_string(), "-0.531+2.954422i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::from_polar_form_with_period_prec_ref(&r, &theta, 360, 20, 5);
    /// assert_eq!(z.to_string(), "-0.5209446+3.0i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn from_polar_form_with_period_prec_ref(
        r: &BigExponentFloat,
        theta: &BigExponentFloat,
        u: u64,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        from_polar_form_helper(r, theta, Some(u), (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes the [`ComplexBigExponentFloat`] with the given polar form, that is, with absolute
    /// value $r$ and argument $\theta$, measured in half-turns (multiples of $\pi$), rounding the
    /// real and imaginary parts to the specified precisions and with the specified rounding modes.
    /// The [`BigExponentFloat`]s are taken by value. Two [`Ordering`]s are also returned,
    /// indicating whether the rounded real and imaginary parts are less than, equal to, or greater
    /// than the exact parts. Although `NaN`s are not comparable to any [`BigExponentFloat`],
    /// whenever a part of the result is `NaN` the corresponding [`Ordering`] is `Equal`.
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
    /// This is the inverse of [`ComplexBigExponentFloat::polar_form_pi_prec_round`], except for
    /// rounding. $r$ may be negative; the result is then the opposite of the result for $-r$.
    ///
    /// Special cases:
    /// - If $r=0$, the result is 0, even if $\theta$ is NaN or infinite.
    /// - Otherwise, if $\theta$ is NaN or infinite, the result is $r+\text{NaN}i$ if $r=\pm\infty$,
    ///   and $\text{NaN}+\text{NaN}i$ otherwise.
    /// - Otherwise, if the cosine or the sine is zero, then so is the corresponding part, even if
    ///   $r$ is infinite or NaN.
    /// - Otherwise, if $r$ is infinite, then so are the parts, with the signs that the products
    ///   have, and if $r$ is NaN, then so are the parts.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::from_polar_form_pi_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m \log m \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is
    /// `max(r.significant_bits(), theta.significant_bits())` plus the number of bits of the
    /// exponent of `theta`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part cannot be represented exactly with the corresponding precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};
    /// use std::cmp::Ordering::*;
    ///
    /// // a quarter of a turn: the result is imaginary
    /// let r = BigExponentFloat::from_str("3.0").unwrap();
    /// let theta = BigExponentFloat::from_str("0.5").unwrap();
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::from_polar_form_pi_prec_round(r, theta, 2, 2, Exact, Exact);
    /// assert_eq!(z.to_string(), "3.0i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Equal);
    ///
    /// let r = BigExponentFloat::from_str("3.0").unwrap();
    /// let theta = BigExponentFloat::from_str("0.7").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::from_polar_form_pi_prec_round(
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
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::from_polar_form_pi_prec_round(
    ///     r.clone(),
    ///     theta.clone(),
    ///     20,
    ///     5,
    ///     Ceiling,
    ///     Floor,
    /// );
    /// assert_eq!(z.to_string(), "-1.666710+2.38i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::from_polar_form_pi_prec_round(
    ///     r, theta, 20, 20, Nearest, Nearest,
    /// );
    /// assert_eq!(z.to_string(), "-1.666710+2.494408i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn from_polar_form_pi_prec_round(
        r: BigExponentFloat,
        theta: BigExponentFloat,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        from_polar_form_helper(&r, &theta, Some(2), (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes the [`ComplexBigExponentFloat`] with the given polar form, that is, with absolute
    /// value $r$ and argument $\theta$, measured in half-turns (multiples of $\pi$), rounding the
    /// real and imaginary parts to the specified precisions and with the specified rounding modes.
    /// The [`BigExponentFloat`]s are taken by reference. Two [`Ordering`]s are also returned,
    /// indicating whether the rounded real and imaginary parts are less than, equal to, or greater
    /// than the exact parts. Although `NaN`s are not comparable to any [`BigExponentFloat`],
    /// whenever a part of the result is `NaN` the corresponding [`Ordering`] is `Equal`.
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
    /// This is the inverse of [`ComplexBigExponentFloat::polar_form_pi_prec_round`], except for
    /// rounding. $r$ may be negative; the result is then the opposite of the result for $-r$.
    ///
    /// Special cases:
    /// - If $r=0$, the result is 0, even if $\theta$ is NaN or infinite.
    /// - Otherwise, if $\theta$ is NaN or infinite, the result is $r+\text{NaN}i$ if $r=\pm\infty$,
    ///   and $\text{NaN}+\text{NaN}i$ otherwise.
    /// - Otherwise, if the cosine or the sine is zero, then so is the corresponding part, even if
    ///   $r$ is infinite or NaN.
    /// - Otherwise, if $r$ is infinite, then so are the parts, with the signs that the products
    ///   have, and if $r$ is NaN, then so are the parts.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::from_polar_form_pi_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m \log m \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is
    /// `max(r.significant_bits(), theta.significant_bits())` plus the number of bits of the
    /// exponent of `theta`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part cannot be represented exactly with the corresponding precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};
    /// use std::cmp::Ordering::*;
    ///
    /// // a quarter of a turn: the result is imaginary
    /// let r = BigExponentFloat::from_str("3.0").unwrap();
    /// let theta = BigExponentFloat::from_str("0.5").unwrap();
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::from_polar_form_pi_prec_round_ref(
    ///     &r, &theta, 2, 2, Exact, Exact,
    /// );
    /// assert_eq!(z.to_string(), "3.0i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Equal);
    ///
    /// let r = BigExponentFloat::from_str("3.0").unwrap();
    /// let theta = BigExponentFloat::from_str("0.7").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::from_polar_form_pi_prec_round_ref(
    ///     &r, &theta, 5, 20, Floor, Ceiling,
    /// );
    /// assert_eq!(z.to_string(), "-1.69+2.4944115i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::from_polar_form_pi_prec_round_ref(
    ///     &r, &theta, 20, 5, Ceiling, Floor,
    /// );
    /// assert_eq!(z.to_string(), "-1.666710+2.38i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::from_polar_form_pi_prec_round_ref(
    ///     &r, &theta, 20, 20, Nearest, Nearest,
    /// );
    /// assert_eq!(z.to_string(), "-1.666710+2.494408i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn from_polar_form_pi_prec_round_ref(
        r: &BigExponentFloat,
        theta: &BigExponentFloat,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        from_polar_form_helper(r, theta, Some(2), (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes the [`ComplexBigExponentFloat`] with the given polar form, that is, with absolute
    /// value $r$ and argument $\theta$, measured in half-turns (multiples of $\pi$), rounding the
    /// real and imaginary parts to the nearest values of the specified precisions. The
    /// [`BigExponentFloat`]s are taken by value. Two [`Ordering`]s are also returned, indicating
    /// whether the rounded real and imaginary parts are less than, equal to, or greater than the
    /// exact parts. Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever a part
    /// of the result is `NaN` the corresponding [`Ordering`] is `Equal`.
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
    /// This is the inverse of [`ComplexBigExponentFloat::polar_form_pi_prec_round`], except for
    /// rounding. $r$ may be negative; the result is then the opposite of the result for $-r$.
    ///
    /// See [`ComplexBigExponentFloat::from_polar_form_pi_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::from_polar_form_pi_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m \log m \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is
    /// `max(r.significant_bits(), theta.significant_bits())` plus the number of bits of the
    /// exponent of `theta`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};
    /// use std::cmp::Ordering::*;
    ///
    /// // a quarter of a turn: the result is imaginary
    /// let r = BigExponentFloat::from_str("3.0").unwrap();
    /// let theta = BigExponentFloat::from_str("0.5").unwrap();
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::from_polar_form_pi_prec(r, theta, 2, 2);
    /// assert_eq!(z.to_string(), "3.0i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Equal);
    ///
    /// let r = BigExponentFloat::from_str("3.0").unwrap();
    /// let theta = BigExponentFloat::from_str("0.7").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::from_polar_form_pi_prec(r.clone(), theta.clone(), 5, 20);
    /// assert_eq!(z.to_string(), "-1.69+2.494408i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::from_polar_form_pi_prec(r, theta, 20, 5);
    /// assert_eq!(z.to_string(), "-1.666710+2.5i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn from_polar_form_pi_prec(
        r: BigExponentFloat,
        theta: BigExponentFloat,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        from_polar_form_helper(&r, &theta, Some(2), (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes the [`ComplexBigExponentFloat`] with the given polar form, that is, with absolute
    /// value $r$ and argument $\theta$, measured in half-turns (multiples of $\pi$), rounding the
    /// real and imaginary parts to the nearest values of the specified precisions. The
    /// [`BigExponentFloat`]s are taken by reference. Two [`Ordering`]s are also returned,
    /// indicating whether the rounded real and imaginary parts are less than, equal to, or greater
    /// than the exact parts. Although `NaN`s are not comparable to any [`BigExponentFloat`],
    /// whenever a part of the result is `NaN` the corresponding [`Ordering`] is `Equal`.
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
    /// This is the inverse of [`ComplexBigExponentFloat::polar_form_pi_prec_round`], except for
    /// rounding. $r$ may be negative; the result is then the opposite of the result for $-r$.
    ///
    /// See [`ComplexBigExponentFloat::from_polar_form_pi_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::from_polar_form_pi_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m \log m \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is
    /// `max(r.significant_bits(), theta.significant_bits())` plus the number of bits of the
    /// exponent of `theta`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};
    /// use std::cmp::Ordering::*;
    ///
    /// // a quarter of a turn: the result is imaginary
    /// let r = BigExponentFloat::from_str("3.0").unwrap();
    /// let theta = BigExponentFloat::from_str("0.5").unwrap();
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::from_polar_form_pi_prec_ref(&r, &theta, 2, 2);
    /// assert_eq!(z.to_string(), "3.0i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Equal);
    ///
    /// let r = BigExponentFloat::from_str("3.0").unwrap();
    /// let theta = BigExponentFloat::from_str("0.7").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::from_polar_form_pi_prec_ref(&r, &theta, 5, 20);
    /// assert_eq!(z.to_string(), "-1.69+2.494408i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::from_polar_form_pi_prec_ref(&r, &theta, 20, 5);
    /// assert_eq!(z.to_string(), "-1.666710+2.5i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn from_polar_form_pi_prec_ref(
        r: &BigExponentFloat,
        theta: &BigExponentFloat,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        from_polar_form_helper(r, theta, Some(2), (prec_re, prec_im), (Nearest, Nearest))
    }
}
