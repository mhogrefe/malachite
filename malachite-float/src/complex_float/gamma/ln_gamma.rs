// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::big_exponent_float::gamma::digamma::is_gamma_decreasing;
use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::gamma::ln_gamma_parts::{
    unrounded_ln_gamma, unrounded_multiple_of_pi,
};
use crate::complex_float::arithmetic::pow_integer::signed_zero;
use crate::complex_float::arithmetic::square::square_prec_of;
use crate::{ComplexFloat, Float};
use core::cmp::Ordering::{self, *};
use malachite_base::num::basic::traits::{Infinity, NaN, NegativeInfinity, NegativeOne};
use malachite_base::num::conversion::traits::{IsInteger, RoundingFrom};
use malachite_base::num::gamma::traits::{LnGamma, LnGammaAssign};
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::integer::Integer;

// The sign of a zero imaginary part of the result at a real number is chosen so that it is that of
// the values close to the real axis, on the same side.
fn ln_gamma_helper(
    x: &ComplexFloat,
    (prec_re, prec_im): (u64, u64),
    (rm_re, rm_im): (RoundingMode, RoundingMode),
) -> (ComplexFloat, Ordering, Ordering) {
    assert_ne!(prec_re, 0);
    assert_ne!(prec_im, 0);
    let (a, b) = (&x.real, &x.imaginary);
    const NAN: ComplexFloat = ComplexFloat {
        real: Float::NAN,
        imaginary: Float::NAN,
    };
    if a.is_nan() || b.is_nan() {
        return (NAN, Equal, Equal);
    }
    let is_negative = b.is_sign_negative();
    if *b == 0u32 {
        let (real, _, o_re) = a.ln_abs_gamma_prec_round_ref(prec_re, rm_re);
        // On the upper side of the negative real axis, the imaginary part is k * pi.
        let k = if *a > 0u32 {
            let is_decreasing = a.is_finite() && is_gamma_decreasing(&BigExponentFloat::from(a));
            let imaginary = signed_zero(is_negative != is_decreasing);
            return (ComplexFloat { real, imaginary }, o_re, Equal);
        } else if *a == 0u32 {
            if a.is_sign_positive() {
                let imaginary = signed_zero(!is_negative);
                return (ComplexFloat { real, imaginary }, o_re, Equal);
            }
            Integer::NEGATIVE_ONE
        } else if a.is_finite() && !a.is_integer() {
            Integer::rounding_from(a, Floor).0
        } else {
            let z = ComplexFloat {
                real,
                imaginary: Float::NAN,
            };
            return (z, o_re, Equal);
        };
        let y = unrounded_multiple_of_pi(&if is_negative { -k } else { k }, prec_im);
        let (imaginary, o_im) = Float::from_big_exponent_float_prec_round(y, prec_im, rm_im);
        (ComplexFloat { real, imaginary }, o_re, o_im)
    } else if a.is_finite() && b.is_finite() {
        let [real, imaginary] =
            unrounded_ln_gamma(ComplexBigExponentFloat::from(x), [prec_re, prec_im]);
        let (real, o_re) = Float::from_big_exponent_float_prec_round(real, prec_re, rm_re);
        let (imaginary, o_im) =
            Float::from_big_exponent_float_prec_round(imaginary, prec_im, rm_im);
        (ComplexFloat { real, imaginary }, o_re, o_im)
    } else if a.is_finite() || b.is_finite() {
        // The real part is infinity if a is infinity, and negative infinity otherwise. The sign of
        // the imaginary part is that of b, or the opposite if a is negative infinity.
        let infinity = |negative| {
            if negative {
                Float::NEGATIVE_INFINITY
            } else {
                Float::INFINITY
            }
        };
        let z = ComplexFloat {
            real: infinity(a.is_finite() || *a < 0u32),
            imaginary: infinity(is_negative != (!a.is_finite() && *a < 0u32)),
        };
        (z, Equal, Equal)
    } else {
        (NAN, Equal, Equal)
    }
}

impl ComplexFloat {
    /// Computes $\ln\Gamma(x)$, the logarithm of the gamma function at a [`ComplexFloat`] $x$,
    /// rounding each part of the result: the real part to `prec_re` bits with `rm_re`, and the
    /// imaginary part to `prec_im` bits with `rm_im`. The [`ComplexFloat`] is taken by value. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded value are less than, equal to, or greater than those of the exact value. Whenever a
    /// part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = \ln\Gamma(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\ln\Gamma(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\ln\Gamma(x))$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\ln\Gamma(x))|\rfloor-p_r+1}$.
    /// - If $\Re(\ln\Gamma(x))$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\ln\Gamma(x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\ln\Gamma(x))$, $p_i$, and $m_i$ in place of
    ///   $\Re(\ln\Gamma(x))$, $p_r$, and $m_r$.
    ///
    /// This is the branch that is real if $x$ is a positive real number, and analytic everywhere
    /// except where $x$ is a nonpositive real number. Its imaginary part may be any real number, so
    /// it is not always the principal logarithm of $\Gamma(x)$. $\ln\Gamma(\overline
    /// x)=\overline{\ln\Gamma(x)}$ if $x$ is not a negative real number, and
    /// $e^{\ln\Gamma(x)}=\Gamma(x)$. Each part is rounded only once, even if the parts of $x$ have
    /// very different sizes.
    ///
    /// If $x$ is real, the real part of the result is $\ln|\Gamma(x)|$, as computed by the [real
    /// function](crate::Float::ln_abs_gamma_prec_round). The sign of the zero imaginary part of $x$
    /// tells which side of the branch cut $x$ is on: if $x$ is negative and not an integer, the
    /// imaginary part of the result is $\pi\lfloor x\rfloor$ if that zero is positive, and
    /// $-\pi\lfloor x\rfloor$ if it is negative.
    ///
    /// Special cases:
    /// - $f(x)=\text{NaN}+\text{NaN}i$ if a part of $x$ is NaN
    /// - $f(0.0\pm0.0i)=\infty\mp0.0i$ and $f(-0.0\pm0.0i)=\infty\mp\pi i$
    /// - $f(a\pm0.0i)=\infty+\text{NaN}i$ if $a$ is a negative integer or $-\infty$
    /// - $f(1.0\pm0.0i)=0.0\mp0.0i$ and $f(2.0\pm0.0i)=0.0\pm0.0i$
    /// - $f(\infty\pm0.0i)=\infty\pm0.0i$
    /// - $f(\infty+bi)=\infty\pm\infty i$ if $b$ is finite and nonzero, where the sign is that of
    ///   $b$
    /// - $f(-\infty+bi)=-\infty\mp\infty i$ if $b$ is finite and nonzero, where the sign is the
    ///   opposite of that of $b$
    /// - $f(a\pm\infty i)=-\infty\pm\infty i$ if $a$ is finite
    /// - $f(x)=\text{NaN}+\text{NaN}i$ if both parts of $x$ are infinite
    ///
    /// If $x$ is a positive real number, the sign of the zero imaginary part of the result is that
    /// of the imaginary part of $x$ if the gamma function is increasing at $x$, and the opposite
    /// sign if it is decreasing.
    ///
    /// Each part may overflow or underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// Computing a part of the result requires that, if $x$ is not real, the exact part is not zero
    /// and is not a rounding boundary, that is, a number with at most one more bit than the
    /// precision. Nothing suggests that this ever happens, but it has not been proven for every
    /// $x$, and this function would not terminate if it did.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::ln_gamma_prec`] instead. If you want both parts to have the precision of the
    /// most precise part of the input, consider using [`ComplexFloat::ln_gamma_round`] instead. If
    /// both of these things are true, consider using [`ln_gamma`](LnGamma::ln_gamma) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`.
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
    /// let (z, o_re, o_im) = x.clone().ln_gamma_prec_round(5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-3.62+0.25151110i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.ln_gamma_prec_round(20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-3.5167389+0.250i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn ln_gamma_prec_round(
        self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        ln_gamma_helper(&self, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes $\ln\Gamma(x)$, the logarithm of the gamma function at a [`ComplexFloat`] $x$,
    /// rounding each part of the result: the real part to `prec_re` bits with `rm_re`, and the
    /// imaginary part to `prec_im` bits with `rm_im`. The [`ComplexFloat`] is taken by reference.
    /// Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded value are less than, equal to, or greater than those of the exact value. Whenever a
    /// part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = \ln\Gamma(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\ln\Gamma(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\ln\Gamma(x))$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\ln\Gamma(x))|\rfloor-p_r+1}$.
    /// - If $\Re(\ln\Gamma(x))$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\ln\Gamma(x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\ln\Gamma(x))$, $p_i$, and $m_i$ in place of
    ///   $\Re(\ln\Gamma(x))$, $p_r$, and $m_r$.
    ///
    /// This is the branch that is real if $x$ is a positive real number, and analytic everywhere
    /// except where $x$ is a nonpositive real number. Its imaginary part may be any real number, so
    /// it is not always the principal logarithm of $\Gamma(x)$. $\ln\Gamma(\overline
    /// x)=\overline{\ln\Gamma(x)}$ if $x$ is not a negative real number, and
    /// $e^{\ln\Gamma(x)}=\Gamma(x)$. Each part is rounded only once, even if the parts of $x$ have
    /// very different sizes.
    ///
    /// If $x$ is real, the real part of the result is $\ln|\Gamma(x)|$, as computed by the [real
    /// function](crate::Float::ln_abs_gamma_prec_round). The sign of the zero imaginary part of $x$
    /// tells which side of the branch cut $x$ is on: if $x$ is negative and not an integer, the
    /// imaginary part of the result is $\pi\lfloor x\rfloor$ if that zero is positive, and
    /// $-\pi\lfloor x\rfloor$ if it is negative.
    ///
    /// Special cases:
    /// - $f(x)=\text{NaN}+\text{NaN}i$ if a part of $x$ is NaN
    /// - $f(0.0\pm0.0i)=\infty\mp0.0i$ and $f(-0.0\pm0.0i)=\infty\mp\pi i$
    /// - $f(a\pm0.0i)=\infty+\text{NaN}i$ if $a$ is a negative integer or $-\infty$
    /// - $f(1.0\pm0.0i)=0.0\mp0.0i$ and $f(2.0\pm0.0i)=0.0\pm0.0i$
    /// - $f(\infty\pm0.0i)=\infty\pm0.0i$
    /// - $f(\infty+bi)=\infty\pm\infty i$ if $b$ is finite and nonzero, where the sign is that of
    ///   $b$
    /// - $f(-\infty+bi)=-\infty\mp\infty i$ if $b$ is finite and nonzero, where the sign is the
    ///   opposite of that of $b$
    /// - $f(a\pm\infty i)=-\infty\pm\infty i$ if $a$ is finite
    /// - $f(x)=\text{NaN}+\text{NaN}i$ if both parts of $x$ are infinite
    ///
    /// If $x$ is a positive real number, the sign of the zero imaginary part of the result is that
    /// of the imaginary part of $x$ if the gamma function is increasing at $x$, and the opposite
    /// sign if it is decreasing.
    ///
    /// Each part may overflow or underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// Computing a part of the result requires that, if $x$ is not real, the exact part is not zero
    /// and is not a rounding boundary, that is, a number with at most one more bit than the
    /// precision. Nothing suggests that this ever happens, but it has not been proven for every
    /// $x$, and this function would not terminate if it did.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::ln_gamma_prec_ref`] instead. If you want both parts to have the precision of
    /// the most precise part of the input, consider using [`ComplexFloat::ln_gamma_round_ref`]
    /// instead. If both of these things are true, consider using [`ln_gamma`](LnGamma::ln_gamma)
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`.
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
    /// let (z, o_re, o_im) = x.ln_gamma_prec_round_ref(5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-3.62+0.25151110i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.ln_gamma_prec_round_ref(20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-3.5167389+0.250i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn ln_gamma_prec_round_ref(
        &self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        ln_gamma_helper(self, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Replaces a [`ComplexFloat`] $x$ with $\ln\Gamma(x)$, the logarithm of the gamma function,
    /// rounding each part of the result: the real part to `prec_re` bits with `rm_re`, and the
    /// imaginary part to `prec_im` bits with `rm_im`. Two [`Ordering`]s are returned, indicating
    /// whether the real and imaginary parts of the rounded value are less than, equal to, or
    /// greater than those of the exact value. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \ln\Gamma(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\ln\Gamma(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\ln\Gamma(x))$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\ln\Gamma(x))|\rfloor-p_r+1}$.
    /// - If $\Re(\ln\Gamma(x))$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\ln\Gamma(x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\ln\Gamma(x))$, $p_i$, and $m_i$ in place of
    ///   $\Re(\ln\Gamma(x))$, $p_r$, and $m_r$.
    ///
    /// See [`ComplexFloat::ln_gamma_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::ln_gamma_prec_assign`] instead. If you want both parts to have the precision
    /// of the most precise part of the input, consider using
    /// [`ComplexFloat::ln_gamma_round_assign`] instead. If both of these things are true, consider
    /// using [`ln_gamma_assign`](LnGammaAssign::ln_gamma_assign) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`.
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
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.ln_gamma_prec_round_assign(5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "-3.62+0.25151110i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.ln_gamma_prec_round_assign(20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "-3.5167389+0.250i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn ln_gamma_prec_round_assign(
        &mut self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let (z, o_re, o_im) = ln_gamma_helper(self, (prec_re, prec_im), (rm_re, rm_im));
        *self = z;
        (o_re, o_im)
    }

    /// Computes $\ln\Gamma(x)$, the logarithm of the gamma function at a [`ComplexFloat`] $x$,
    /// rounding the real part of the result to the nearest value with `prec_re` bits, and the
    /// imaginary part to the nearest value with `prec_im` bits. The [`ComplexFloat`] is taken by
    /// value. Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts
    /// of the rounded value are less than, equal to, or greater than those of the exact value.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part of the value is equidistant from two values with the specified precision, the one
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,p_r,p_i) = \ln\Gamma(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\ln\Gamma(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\ln\Gamma(x))$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\ln\Gamma(x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\ln\Gamma(x))$ and $p_i$ in place of
    ///   $\Re(\ln\Gamma(x))$ and $p_r$.
    ///
    /// See [`ComplexFloat::ln_gamma_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::ln_gamma_prec_round`] instead. If you want both parts to have the precision
    /// of the most precise part of the input, consider using [`ln_gamma`](LnGamma::ln_gamma)
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`.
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
    /// let (z, o_re, o_im) = x.clone().ln_gamma_prec(5, 20);
    /// assert_eq!(z.to_string(), "-3.50+0.25151110i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.ln_gamma_prec(20, 5);
    /// assert_eq!(z.to_string(), "-3.5167389+0.250i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn ln_gamma_prec(self, prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        ln_gamma_helper(&self, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes $\ln\Gamma(x)$, the logarithm of the gamma function at a [`ComplexFloat`] $x$,
    /// rounding the real part of the result to the nearest value with `prec_re` bits, and the
    /// imaginary part to the nearest value with `prec_im` bits. The [`ComplexFloat`] is taken by
    /// reference. Two [`Ordering`]s are also returned, indicating whether the real and imaginary
    /// parts of the rounded value are less than, equal to, or greater than those of the exact
    /// value. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part of the value is equidistant from two values with the specified precision, the one
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,p_r,p_i) = \ln\Gamma(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\ln\Gamma(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\ln\Gamma(x))$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\ln\Gamma(x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\ln\Gamma(x))$ and $p_i$ in place of
    ///   $\Re(\ln\Gamma(x))$ and $p_r$.
    ///
    /// See [`ComplexFloat::ln_gamma_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::ln_gamma_prec_round_ref`] instead. If you want both parts to have the
    /// precision of the most precise part of the input, consider using
    /// [`ln_gamma`](LnGamma::ln_gamma) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`.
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
    /// let (z, o_re, o_im) = x.ln_gamma_prec_ref(5, 20);
    /// assert_eq!(z.to_string(), "-3.50+0.25151110i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.ln_gamma_prec_ref(20, 5);
    /// assert_eq!(z.to_string(), "-3.5167389+0.250i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn ln_gamma_prec_ref(&self, prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        ln_gamma_helper(self, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Replaces a [`ComplexFloat`] $x$ with $\ln\Gamma(x)$, the logarithm of the gamma function,
    /// rounding the real part of the result to the nearest value with `prec_re` bits, and the
    /// imaginary part to the nearest value with `prec_im` bits. Two [`Ordering`]s are returned,
    /// indicating whether the real and imaginary parts of the rounded value are less than, equal
    /// to, or greater than those of the exact value. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// If a part of the value is equidistant from two values with the specified precision, the one
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets \ln\Gamma(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\ln\Gamma(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\ln\Gamma(x))$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\ln\Gamma(x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\ln\Gamma(x))$ and $p_i$ in place of
    ///   $\Re(\ln\Gamma(x))$ and $p_r$.
    ///
    /// See [`ComplexFloat::ln_gamma_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::ln_gamma_prec_round_assign`] instead. If you want both parts to have the
    /// precision of the most precise part of the input, consider using
    /// [`ln_gamma_assign`](LnGammaAssign::ln_gamma_assign) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`.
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
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.ln_gamma_prec_assign(5, 20);
    /// assert_eq!(x.to_string(), "-3.50+0.25151110i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.ln_gamma_prec_assign(20, 5);
    /// assert_eq!(x.to_string(), "-3.5167389+0.250i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn ln_gamma_prec_assign(&mut self, prec_re: u64, prec_im: u64) -> (Ordering, Ordering) {
        let (z, o_re, o_im) = ln_gamma_helper(self, (prec_re, prec_im), (Nearest, Nearest));
        *self = z;
        (o_re, o_im)
    }

    /// Computes $\ln\Gamma(x)$, the logarithm of the gamma function at a [`ComplexFloat`] $x$,
    /// rounding the real part of the result with `rm_re` and the imaginary part with `rm_im`. The
    /// [`ComplexFloat`] is taken by value. Two [`Ordering`]s are also returned, indicating whether
    /// the real and imaginary parts of the rounded value are less than, equal to, or greater than
    /// those of the exact value. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the input. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,m_r,m_i) = \ln\Gamma(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\ln\Gamma(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\ln\Gamma(x))$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\ln\Gamma(x))|\rfloor-p+1}$.
    /// - If $\Re(\ln\Gamma(x))$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\ln\Gamma(x))|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\ln\Gamma(x))$ and $m_i$ in place of
    ///   $\Re(\ln\Gamma(x))$ and $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::ln_gamma_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::ln_gamma_prec_round`] instead. If you know you'll be using `Nearest` for
    /// both parts, consider using [`ln_gamma`](LnGamma::ln_gamma) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`.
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
    /// let (z, o_re, o_im) = x.clone().ln_gamma_round(Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-3.516739398+0.2515109256i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.ln_gamma_round(Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-3.516739368+0.2515109256i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn ln_gamma_round(
        self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = square_prec_of(&self);
        ln_gamma_helper(&self, (prec, prec), (rm_re, rm_im))
    }

    /// Computes $\ln\Gamma(x)$, the logarithm of the gamma function at a [`ComplexFloat`] $x$,
    /// rounding the real part of the result with `rm_re` and the imaginary part with `rm_im`. The
    /// [`ComplexFloat`] is taken by reference. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded value are less than, equal to, or
    /// greater than those of the exact value. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the input. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,m_r,m_i) = \ln\Gamma(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\ln\Gamma(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\ln\Gamma(x))$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\ln\Gamma(x))|\rfloor-p+1}$.
    /// - If $\Re(\ln\Gamma(x))$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\ln\Gamma(x))|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\ln\Gamma(x))$ and $m_i$ in place of
    ///   $\Re(\ln\Gamma(x))$ and $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::ln_gamma_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::ln_gamma_prec_round_ref`] instead. If you know you'll be using `Nearest` for
    /// both parts, consider using [`ln_gamma`](LnGamma::ln_gamma) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`.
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
    /// let (z, o_re, o_im) = x.ln_gamma_round_ref(Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-3.516739398+0.2515109256i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.ln_gamma_round_ref(Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-3.516739368+0.2515109256i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn ln_gamma_round_ref(
        &self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = square_prec_of(self);
        ln_gamma_helper(self, (prec, prec), (rm_re, rm_im))
    }

    /// Replaces a [`ComplexFloat`] $x$ with $\ln\Gamma(x)$, the logarithm of the gamma function,
    /// rounding the real part of the result with `rm_re` and the imaginary part with `rm_im`. Two
    /// [`Ordering`]s are returned, indicating whether the real and imaginary parts of the rounded
    /// value are less than, equal to, or greater than those of the exact value. Whenever a part of
    /// the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the input. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \ln\Gamma(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\ln\Gamma(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\ln\Gamma(x))$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\ln\Gamma(x))|\rfloor-p+1}$.
    /// - If $\Re(\ln\Gamma(x))$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\ln\Gamma(x))|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\ln\Gamma(x))$ and $m_i$ in place of
    ///   $\Re(\ln\Gamma(x))$ and $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::ln_gamma_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::ln_gamma_prec_round_assign`] instead. If you know you'll be using `Nearest`
    /// for both parts, consider using [`ln_gamma_assign`](LnGammaAssign::ln_gamma_assign) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`.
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
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.ln_gamma_round_assign(Floor, Ceiling);
    /// assert_eq!(x.to_string(), "-3.516739398+0.2515109256i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.ln_gamma_round_assign(Nearest, Nearest);
    /// assert_eq!(x.to_string(), "-3.516739368+0.2515109256i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn ln_gamma_round_assign(
        &mut self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let prec = square_prec_of(self);
        let (z, o_re, o_im) = ln_gamma_helper(self, (prec, prec), (rm_re, rm_im));
        *self = z;
        (o_re, o_im)
    }
}

impl LnGamma for ComplexFloat {
    type Output = Self;

    /// Computes $\ln\Gamma(x)$, the logarithm of the gamma function at a [`ComplexFloat`] $x$,
    /// rounding both parts of the result to the nearest value. The [`ComplexFloat`] is taken by
    /// value.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the input. If a part of the value is equidistant from two [`Float`](crate::Float)s with
    /// that precision, the one with fewer 1s in its binary expansion is chosen. See
    /// [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x) = \ln\Gamma(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\ln\Gamma(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\ln\Gamma(x))$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\ln\Gamma(x))|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\ln\Gamma(x))$ in place of
    ///   $\Re(\ln\Gamma(x))$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::ln_gamma_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::ln_gamma_round`]
    /// instead. If you want to specify the output precisions, consider using
    /// [`ComplexFloat::ln_gamma_prec`]. If you want both of these things, consider using
    /// [`ComplexFloat::ln_gamma_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::gamma::traits::LnGamma;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     ComplexFloat::from_str("0.33333333-2.7182818i")
    ///         .unwrap()
    ///         .ln_gamma()
    ///         .to_string(),
    ///     "-3.516739368+0.2515109256i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("2.000")
    ///         .unwrap()
    ///         .ln_gamma()
    ///         .to_string(),
    ///     "0.0"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("2.000i")
    ///         .unwrap()
    ///         .ln_gamma()
    ///         .to_string(),
    ///     "-2.0-1.0i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("-Infinity+2.0i")
    ///         .unwrap()
    ///         .ln_gamma()
    ///         .to_string(),
    ///     "-Infinity-Infinity*i"
    /// );
    /// ```
    #[inline]
    fn ln_gamma(self) -> Self {
        self.ln_gamma_round(Nearest, Nearest).0
    }
}

impl LnGamma for &ComplexFloat {
    type Output = ComplexFloat;

    /// Computes $\ln\Gamma(x)$, the logarithm of the gamma function at a [`ComplexFloat`] $x$,
    /// rounding both parts of the result to the nearest value. The [`ComplexFloat`] is taken by
    /// reference.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the input. If a part of the value is equidistant from two [`Float`](crate::Float)s with
    /// that precision, the one with fewer 1s in its binary expansion is chosen. See
    /// [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x) = \ln\Gamma(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\ln\Gamma(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\ln\Gamma(x))$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\ln\Gamma(x))|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\ln\Gamma(x))$ in place of
    ///   $\Re(\ln\Gamma(x))$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::ln_gamma_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::ln_gamma_round`]
    /// instead. If you want to specify the output precisions, consider using
    /// [`ComplexFloat::ln_gamma_prec`]. If you want both of these things, consider using
    /// [`ComplexFloat::ln_gamma_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::gamma::traits::LnGamma;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("0.33333333-2.7182818i").unwrap())
    ///         .ln_gamma()
    ///         .to_string(),
    ///     "-3.516739368+0.2515109256i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("2.000").unwrap())
    ///         .ln_gamma()
    ///         .to_string(),
    ///     "0.0"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("2.000i").unwrap())
    ///         .ln_gamma()
    ///         .to_string(),
    ///     "-2.0-1.0i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("-Infinity+2.0i").unwrap())
    ///         .ln_gamma()
    ///         .to_string(),
    ///     "-Infinity-Infinity*i"
    /// );
    /// ```
    #[inline]
    fn ln_gamma(self) -> ComplexFloat {
        self.ln_gamma_round_ref(Nearest, Nearest).0
    }
}

impl LnGammaAssign for ComplexFloat {
    /// Replaces a [`ComplexFloat`] $x$ with $\ln\Gamma(x)$, the logarithm of the gamma function,
    /// rounding both parts of the result to the nearest value.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the input. If a part of the value is equidistant from two [`Float`](crate::Float)s with
    /// that precision, the one with fewer 1s in its binary expansion is chosen. See
    /// [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets \ln\Gamma(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\ln\Gamma(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\ln\Gamma(x))$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\ln\Gamma(x))|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\ln\Gamma(x))$ in place of
    ///   $\Re(\ln\Gamma(x))$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::ln_gamma_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::ln_gamma_round_assign`] instead. If you want to specify the output
    /// precisions, consider using [`ComplexFloat::ln_gamma_prec_assign`]. If you want both of these
    /// things, consider using [`ComplexFloat::ln_gamma_prec_round_assign`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::gamma::traits::LnGammaAssign;
    /// use malachite_float::ComplexFloat;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// x.ln_gamma_assign();
    /// assert_eq!(x.to_string(), "-3.516739368+0.2515109256i");
    /// ```
    #[inline]
    fn ln_gamma_assign(&mut self) {
        self.ln_gamma_round_assign(Nearest, Nearest);
    }
}
