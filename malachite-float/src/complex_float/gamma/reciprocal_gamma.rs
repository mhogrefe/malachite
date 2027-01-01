// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::big_exponent_float::gamma::digamma::is_gamma_decreasing;
use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::gamma::reciprocal_gamma_parts::unrounded_reciprocal_gamma;
use crate::complex_float::arithmetic::pow_integer::signed_zero;
use crate::complex_float::arithmetic::square::square_prec_of;
use crate::{ComplexFloat, Float};
use core::cmp::Ordering::{self, *};
use malachite_base::num::arithmetic::traits::Parity;
use malachite_base::num::basic::traits::{Infinity, NaN, Zero};
use malachite_base::num::conversion::traits::{IsInteger, RoundingFrom};
use malachite_base::num::gamma::traits::{ReciprocalGamma, ReciprocalGammaAssign};
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::integer::Integer;

// The sign of a zero imaginary part of the result at a real number is chosen so that it is that of
// the values close to the real axis, on the same side.
fn reciprocal_gamma_helper(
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
        let (real, o_re) = a.reciprocal_gamma_prec_round_ref(prec_re, rm_re);
        if real.is_nan() {
            return (NAN, Equal, Equal);
        }
        let is_increasing = if *a == 0u32 {
            true
        } else if a.is_infinite() {
            false
        } else if *a < 0u32 && a.is_integer() {
            // The derivative at -n is (-1)^n * n!.
            Integer::rounding_from(a, Exact).0.even()
        } else {
            is_gamma_decreasing(&BigExponentFloat::from(a))
        };
        let imaginary = signed_zero(is_negative == is_increasing);
        (ComplexFloat { real, imaginary }, o_re, Equal)
    } else if a.is_finite() && b.is_finite() {
        let [real, imaginary] =
            unrounded_reciprocal_gamma(ComplexBigExponentFloat::from(x), [prec_re, prec_im], true);
        let (real, o_re) = Float::from_big_exponent_float_prec_round(real, prec_re, rm_re);
        let (imaginary, o_im) =
            Float::from_big_exponent_float_prec_round(imaginary, prec_im, rm_im);
        (ComplexFloat { real, imaginary }, o_re, o_im)
    } else if *a == Float::INFINITY && b.is_finite() {
        let zero = ComplexFloat {
            real: Float::ZERO,
            imaginary: signed_zero(is_negative),
        };
        (zero, Equal, Equal)
    } else {
        (NAN, Equal, Equal)
    }
}

impl ComplexFloat {
    /// Computes $1/\Gamma(x)$, the reciprocal of the gamma function at a [`ComplexFloat`] $x$,
    /// rounding each part of the result: the real part to `prec_re` bits with `rm_re`, and the
    /// imaginary part to `prec_im` bits with `rm_im`. The [`ComplexFloat`] is taken by value. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded value are less than, equal to, or greater than those of the exact value. Whenever a
    /// part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = \frac{1}{\Gamma(x)}+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\frac{1}{\Gamma(x)})$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\frac{1}{\Gamma(x)})$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\frac{1}{\Gamma(x)})|\rfloor-p_r+1}$.
    /// - If $\Re(\frac{1}{\Gamma(x)})$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\frac{1}{\Gamma(x)})|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\frac{1}{\Gamma(x)})$, $p_i$, and $m_i$ in
    ///   place of $\Re(\frac{1}{\Gamma(x)})$, $p_r$, and $m_r$.
    ///
    /// This function is analytic everywhere, and its zeros are $0,-1,-2,\ldots$.
    /// $1/\Gamma(\overline x)=\overline{1/\Gamma(x)}$. Each part is rounded only once, even if the
    /// parts of $x$ have very different sizes.
    ///
    /// If $x$ is real, the real part of the result is that of the [real
    /// function](crate::Float::reciprocal_gamma_prec_round).
    ///
    /// Special cases:
    /// - $f(x)=\text{NaN}+\text{NaN}i$ if a part of $x$ is NaN
    /// - $f(0.0\pm0.0i)=0.0\pm0.0i$ and $f(-0.0\pm0.0i)=-0.0\pm0.0i$
    /// - $f(-n\pm0.0i)$, where $n$ is a positive integer, is $0.0\pm0.0i$ if $n$ is even and
    ///   $0.0\mp0.0i$ if $n$ is odd
    /// - $f(\infty\pm0.0i)=0.0\mp0.0i$
    /// - $f(\infty+bi)=0.0\pm0.0i$ if $b$ is finite and nonzero, where the sign is that of $b$
    /// - $f(x)=\text{NaN}+\text{NaN}i$ in all other cases where a part of $x$ is infinite
    ///
    /// If $x$ is real, the sign of the zero imaginary part of the result is that of the imaginary
    /// part of $x$ if the reciprocal gamma function is increasing at $x$, and the opposite sign if
    /// it is decreasing: for example, $1/\Gamma(1.0+0.0i)=1.0+0.0i$ and
    /// $1/\Gamma(2.0+0.0i)=1.0-0.0i$.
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
    /// [`ComplexFloat::reciprocal_gamma_prec`] instead. If you want both parts to have the
    /// precision of the most precise part of the input, consider using
    /// [`ComplexFloat::reciprocal_gamma_round`] instead. If both of these things are true, consider
    /// using [`reciprocal_gamma`](ReciprocalGamma::reciprocal_gamma) instead.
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
    /// let (z, o_re, o_im) = x.clone().reciprocal_gamma_prec_round(5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "32.0-8.3804779i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.reciprocal_gamma_prec_round(20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "32.614990-8.50i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn reciprocal_gamma_prec_round(
        self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        reciprocal_gamma_helper(&self, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes $1/\Gamma(x)$, the reciprocal of the gamma function at a [`ComplexFloat`] $x$,
    /// rounding each part of the result: the real part to `prec_re` bits with `rm_re`, and the
    /// imaginary part to `prec_im` bits with `rm_im`. The [`ComplexFloat`] is taken by reference.
    /// Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded value are less than, equal to, or greater than those of the exact value. Whenever a
    /// part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = \frac{1}{\Gamma(x)}+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\frac{1}{\Gamma(x)})$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\frac{1}{\Gamma(x)})$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\frac{1}{\Gamma(x)})|\rfloor-p_r+1}$.
    /// - If $\Re(\frac{1}{\Gamma(x)})$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\frac{1}{\Gamma(x)})|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\frac{1}{\Gamma(x)})$, $p_i$, and $m_i$ in
    ///   place of $\Re(\frac{1}{\Gamma(x)})$, $p_r$, and $m_r$.
    ///
    /// This function is analytic everywhere, and its zeros are $0,-1,-2,\ldots$.
    /// $1/\Gamma(\overline x)=\overline{1/\Gamma(x)}$. Each part is rounded only once, even if the
    /// parts of $x$ have very different sizes.
    ///
    /// If $x$ is real, the real part of the result is that of the [real
    /// function](crate::Float::reciprocal_gamma_prec_round).
    ///
    /// Special cases:
    /// - $f(x)=\text{NaN}+\text{NaN}i$ if a part of $x$ is NaN
    /// - $f(0.0\pm0.0i)=0.0\pm0.0i$ and $f(-0.0\pm0.0i)=-0.0\pm0.0i$
    /// - $f(-n\pm0.0i)$, where $n$ is a positive integer, is $0.0\pm0.0i$ if $n$ is even and
    ///   $0.0\mp0.0i$ if $n$ is odd
    /// - $f(\infty\pm0.0i)=0.0\mp0.0i$
    /// - $f(\infty+bi)=0.0\pm0.0i$ if $b$ is finite and nonzero, where the sign is that of $b$
    /// - $f(x)=\text{NaN}+\text{NaN}i$ in all other cases where a part of $x$ is infinite
    ///
    /// If $x$ is real, the sign of the zero imaginary part of the result is that of the imaginary
    /// part of $x$ if the reciprocal gamma function is increasing at $x$, and the opposite sign if
    /// it is decreasing: for example, $1/\Gamma(1.0+0.0i)=1.0+0.0i$ and
    /// $1/\Gamma(2.0+0.0i)=1.0-0.0i$.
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
    /// [`ComplexFloat::reciprocal_gamma_prec_ref`] instead. If you want both parts to have the
    /// precision of the most precise part of the input, consider using
    /// [`ComplexFloat::reciprocal_gamma_round_ref`] instead. If both of these things are true,
    /// consider using [`reciprocal_gamma`](ReciprocalGamma::reciprocal_gamma) instead.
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
    /// let (z, o_re, o_im) = x.reciprocal_gamma_prec_round_ref(5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "32.0-8.3804779i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.reciprocal_gamma_prec_round_ref(20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "32.614990-8.50i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn reciprocal_gamma_prec_round_ref(
        &self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        reciprocal_gamma_helper(self, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Replaces a [`ComplexFloat`] $x$ with $1/\Gamma(x)$, the reciprocal of the gamma function,
    /// rounding each part of the result: the real part to `prec_re` bits with `rm_re`, and the
    /// imaginary part to `prec_im` bits with `rm_im`. Two [`Ordering`]s are returned, indicating
    /// whether the real and imaginary parts of the rounded value are less than, equal to, or
    /// greater than those of the exact value. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \frac{1}{\Gamma(x)}+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\frac{1}{\Gamma(x)})$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\frac{1}{\Gamma(x)})$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\frac{1}{\Gamma(x)})|\rfloor-p_r+1}$.
    /// - If $\Re(\frac{1}{\Gamma(x)})$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\frac{1}{\Gamma(x)})|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\frac{1}{\Gamma(x)})$, $p_i$, and $m_i$ in
    ///   place of $\Re(\frac{1}{\Gamma(x)})$, $p_r$, and $m_r$.
    ///
    /// See [`ComplexFloat::reciprocal_gamma_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::reciprocal_gamma_prec_assign`] instead. If you want both parts to have the
    /// precision of the most precise part of the input, consider using
    /// [`ComplexFloat::reciprocal_gamma_round_assign`] instead. If both of these things are true,
    /// consider using [`reciprocal_gamma_assign`](ReciprocalGammaAssign::reciprocal_gamma_assign)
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
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.reciprocal_gamma_prec_round_assign(5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "32.0-8.3804779i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.reciprocal_gamma_prec_round_assign(20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "32.614990-8.50i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn reciprocal_gamma_prec_round_assign(
        &mut self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let (z, o_re, o_im) = reciprocal_gamma_helper(self, (prec_re, prec_im), (rm_re, rm_im));
        *self = z;
        (o_re, o_im)
    }

    /// Computes $1/\Gamma(x)$, the reciprocal of the gamma function at a [`ComplexFloat`] $x$,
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
    /// f(x,p_r,p_i) = \frac{1}{\Gamma(x)}+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\frac{1}{\Gamma(x)})$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\frac{1}{\Gamma(x)})$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\frac{1}{\Gamma(x)})|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\frac{1}{\Gamma(x)})$ and $p_i$ in place of
    ///   $\Re(\frac{1}{\Gamma(x)})$ and $p_r$.
    ///
    /// See [`ComplexFloat::reciprocal_gamma_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::reciprocal_gamma_prec_round`] instead. If you want both parts to have the
    /// precision of the most precise part of the input, consider using
    /// [`reciprocal_gamma`](ReciprocalGamma::reciprocal_gamma) instead.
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
    /// let (z, o_re, o_im) = x.clone().reciprocal_gamma_prec(5, 20);
    /// assert_eq!(z.to_string(), "32.0-8.3804779i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.reciprocal_gamma_prec(20, 5);
    /// assert_eq!(z.to_string(), "32.614990-8.50i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn reciprocal_gamma_prec(self, prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        reciprocal_gamma_helper(&self, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes $1/\Gamma(x)$, the reciprocal of the gamma function at a [`ComplexFloat`] $x$,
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
    /// f(x,p_r,p_i) = \frac{1}{\Gamma(x)}+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\frac{1}{\Gamma(x)})$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\frac{1}{\Gamma(x)})$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\frac{1}{\Gamma(x)})|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\frac{1}{\Gamma(x)})$ and $p_i$ in place of
    ///   $\Re(\frac{1}{\Gamma(x)})$ and $p_r$.
    ///
    /// See [`ComplexFloat::reciprocal_gamma_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::reciprocal_gamma_prec_round_ref`] instead. If you want both parts to have
    /// the precision of the most precise part of the input, consider using
    /// [`reciprocal_gamma`](ReciprocalGamma::reciprocal_gamma) instead.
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
    /// let (z, o_re, o_im) = x.reciprocal_gamma_prec_ref(5, 20);
    /// assert_eq!(z.to_string(), "32.0-8.3804779i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.reciprocal_gamma_prec_ref(20, 5);
    /// assert_eq!(z.to_string(), "32.614990-8.50i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn reciprocal_gamma_prec_ref(
        &self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        reciprocal_gamma_helper(self, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Replaces a [`ComplexFloat`] $x$ with $1/\Gamma(x)$, the reciprocal of the gamma function,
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
    /// x \gets \frac{1}{\Gamma(x)}+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\frac{1}{\Gamma(x)})$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\frac{1}{\Gamma(x)})$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\frac{1}{\Gamma(x)})|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\frac{1}{\Gamma(x)})$ and $p_i$ in place of
    ///   $\Re(\frac{1}{\Gamma(x)})$ and $p_r$.
    ///
    /// See [`ComplexFloat::reciprocal_gamma_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::reciprocal_gamma_prec_round_assign`] instead. If you want both parts to have
    /// the precision of the most precise part of the input, consider using
    /// [`reciprocal_gamma_assign`](ReciprocalGammaAssign::reciprocal_gamma_assign) instead.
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
    /// let (o_re, o_im) = x.reciprocal_gamma_prec_assign(5, 20);
    /// assert_eq!(x.to_string(), "32.0-8.3804779i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.reciprocal_gamma_prec_assign(20, 5);
    /// assert_eq!(x.to_string(), "32.614990-8.50i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn reciprocal_gamma_prec_assign(
        &mut self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        let (z, o_re, o_im) = reciprocal_gamma_helper(self, (prec_re, prec_im), (Nearest, Nearest));
        *self = z;
        (o_re, o_im)
    }

    /// Computes $1/\Gamma(x)$, the reciprocal of the gamma function at a [`ComplexFloat`] $x$,
    /// rounding the real part of the result with `rm_re` and the imaginary part with `rm_im`. The
    /// [`ComplexFloat`] is taken by value. Two [`Ordering`]s are also returned, indicating whether
    /// the real and imaginary parts of the rounded value are less than, equal to, or greater than
    /// those of the exact value. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the input. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,m_r,m_i) = \frac{1}{\Gamma(x)}+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\frac{1}{\Gamma(x)})$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\frac{1}{\Gamma(x)})$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\frac{1}{\Gamma(x)})|\rfloor-p+1}$.
    /// - If $\Re(\frac{1}{\Gamma(x)})$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\frac{1}{\Gamma(x)})|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\frac{1}{\Gamma(x)})$ and $m_i$ in place of
    ///   $\Re(\frac{1}{\Gamma(x)})$ and $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::reciprocal_gamma_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::reciprocal_gamma_prec_round`] instead. If you know you'll be using `Nearest`
    /// for both parts, consider using [`reciprocal_gamma`](ReciprocalGamma::reciprocal_gamma)
    /// instead.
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
    /// let (z, o_re, o_im) = x.clone().reciprocal_gamma_round(Floor, Ceiling);
    /// assert_eq!(z.to_string(), "32.61496735-8.380480409i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.reciprocal_gamma_round(Nearest, Nearest);
    /// assert_eq!(z.to_string(), "32.61496735-8.380480528i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn reciprocal_gamma_round(
        self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = square_prec_of(&self);
        reciprocal_gamma_helper(&self, (prec, prec), (rm_re, rm_im))
    }

    /// Computes $1/\Gamma(x)$, the reciprocal of the gamma function at a [`ComplexFloat`] $x$,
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
    /// f(x,m_r,m_i) = \frac{1}{\Gamma(x)}+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\frac{1}{\Gamma(x)})$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\frac{1}{\Gamma(x)})$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\frac{1}{\Gamma(x)})|\rfloor-p+1}$.
    /// - If $\Re(\frac{1}{\Gamma(x)})$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\frac{1}{\Gamma(x)})|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\frac{1}{\Gamma(x)})$ and $m_i$ in place of
    ///   $\Re(\frac{1}{\Gamma(x)})$ and $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::reciprocal_gamma_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::reciprocal_gamma_prec_round_ref`] instead. If you know you'll be using
    /// `Nearest` for both parts, consider using
    /// [`reciprocal_gamma`](ReciprocalGamma::reciprocal_gamma) instead.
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
    /// let (z, o_re, o_im) = x.reciprocal_gamma_round_ref(Floor, Ceiling);
    /// assert_eq!(z.to_string(), "32.61496735-8.380480409i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.reciprocal_gamma_round_ref(Nearest, Nearest);
    /// assert_eq!(z.to_string(), "32.61496735-8.380480528i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn reciprocal_gamma_round_ref(
        &self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = square_prec_of(self);
        reciprocal_gamma_helper(self, (prec, prec), (rm_re, rm_im))
    }

    /// Replaces a [`ComplexFloat`] $x$ with $1/\Gamma(x)$, the reciprocal of the gamma function,
    /// rounding the real part of the result with `rm_re` and the imaginary part with `rm_im`. Two
    /// [`Ordering`]s are returned, indicating whether the real and imaginary parts of the rounded
    /// value are less than, equal to, or greater than those of the exact value. Whenever a part of
    /// the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the input. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \frac{1}{\Gamma(x)}+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\frac{1}{\Gamma(x)})$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\frac{1}{\Gamma(x)})$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\frac{1}{\Gamma(x)})|\rfloor-p+1}$.
    /// - If $\Re(\frac{1}{\Gamma(x)})$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\frac{1}{\Gamma(x)})|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\frac{1}{\Gamma(x)})$ and $m_i$ in place of
    ///   $\Re(\frac{1}{\Gamma(x)})$ and $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::reciprocal_gamma_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::reciprocal_gamma_prec_round_assign`] instead. If you know you'll be using
    /// `Nearest` for both parts, consider using
    /// [`reciprocal_gamma_assign`](ReciprocalGammaAssign::reciprocal_gamma_assign) instead.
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
    /// let (o_re, o_im) = x.reciprocal_gamma_round_assign(Floor, Ceiling);
    /// assert_eq!(x.to_string(), "32.61496735-8.380480409i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.reciprocal_gamma_round_assign(Nearest, Nearest);
    /// assert_eq!(x.to_string(), "32.61496735-8.380480528i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn reciprocal_gamma_round_assign(
        &mut self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let prec = square_prec_of(self);
        let (z, o_re, o_im) = reciprocal_gamma_helper(self, (prec, prec), (rm_re, rm_im));
        *self = z;
        (o_re, o_im)
    }
}

impl ReciprocalGamma for ComplexFloat {
    type Output = Self;

    /// Computes $1/\Gamma(x)$, the reciprocal of the gamma function at a [`ComplexFloat`] $x$,
    /// rounding both parts of the result to the nearest value. The [`ComplexFloat`] is taken by
    /// value.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the input. If a part of the value is equidistant from two [`Float`](crate::Float)s with
    /// that precision, the one with fewer 1s in its binary expansion is chosen. See
    /// [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x) = \frac{1}{\Gamma(x)}+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\frac{1}{\Gamma(x)})$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\frac{1}{\Gamma(x)})$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\frac{1}{\Gamma(x)})|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\frac{1}{\Gamma(x)})$ in place of
    ///   $\Re(\frac{1}{\Gamma(x)})$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::reciprocal_gamma_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::reciprocal_gamma_round`] instead. If you want to specify the output
    /// precisions, consider using [`ComplexFloat::reciprocal_gamma_prec`]. If you want both of
    /// these things, consider using [`ComplexFloat::reciprocal_gamma_prec_round`].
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
    /// use malachite_base::num::gamma::traits::ReciprocalGamma;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     ComplexFloat::from_str("0.33333333-2.7182818i")
    ///         .unwrap()
    ///         .reciprocal_gamma()
    ///         .to_string(),
    ///     "32.61496735-8.380480528i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("2.000")
    ///         .unwrap()
    ///         .reciprocal_gamma()
    ///         .to_string(),
    ///     "1.0-0.0i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("2.000i")
    ///         .unwrap()
    ///         .reciprocal_gamma()
    ///         .to_string(),
    ///     "2.0+16.0i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("-Infinity+2.0i")
    ///         .unwrap()
    ///         .reciprocal_gamma()
    ///         .to_string(),
    ///     "NaN+NaN*i"
    /// );
    /// ```
    #[inline]
    fn reciprocal_gamma(self) -> Self {
        self.reciprocal_gamma_round(Nearest, Nearest).0
    }
}

impl ReciprocalGamma for &ComplexFloat {
    type Output = ComplexFloat;

    /// Computes $1/\Gamma(x)$, the reciprocal of the gamma function at a [`ComplexFloat`] $x$,
    /// rounding both parts of the result to the nearest value. The [`ComplexFloat`] is taken by
    /// reference.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the input. If a part of the value is equidistant from two [`Float`](crate::Float)s with
    /// that precision, the one with fewer 1s in its binary expansion is chosen. See
    /// [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x) = \frac{1}{\Gamma(x)}+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\frac{1}{\Gamma(x)})$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\frac{1}{\Gamma(x)})$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\frac{1}{\Gamma(x)})|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\frac{1}{\Gamma(x)})$ in place of
    ///   $\Re(\frac{1}{\Gamma(x)})$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::reciprocal_gamma_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::reciprocal_gamma_round`] instead. If you want to specify the output
    /// precisions, consider using [`ComplexFloat::reciprocal_gamma_prec`]. If you want both of
    /// these things, consider using [`ComplexFloat::reciprocal_gamma_prec_round`].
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
    /// use malachite_base::num::gamma::traits::ReciprocalGamma;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("0.33333333-2.7182818i").unwrap())
    ///         .reciprocal_gamma()
    ///         .to_string(),
    ///     "32.61496735-8.380480528i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("2.000").unwrap())
    ///         .reciprocal_gamma()
    ///         .to_string(),
    ///     "1.0-0.0i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("2.000i").unwrap())
    ///         .reciprocal_gamma()
    ///         .to_string(),
    ///     "2.0+16.0i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("-Infinity+2.0i").unwrap())
    ///         .reciprocal_gamma()
    ///         .to_string(),
    ///     "NaN+NaN*i"
    /// );
    /// ```
    #[inline]
    fn reciprocal_gamma(self) -> ComplexFloat {
        self.reciprocal_gamma_round_ref(Nearest, Nearest).0
    }
}

impl ReciprocalGammaAssign for ComplexFloat {
    /// Replaces a [`ComplexFloat`] $x$ with $1/\Gamma(x)$, the reciprocal of the gamma function,
    /// rounding both parts of the result to the nearest value.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the input. If a part of the value is equidistant from two [`Float`](crate::Float)s with
    /// that precision, the one with fewer 1s in its binary expansion is chosen. See
    /// [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets \frac{1}{\Gamma(x)}+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\frac{1}{\Gamma(x)})$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\frac{1}{\Gamma(x)})$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\frac{1}{\Gamma(x)})|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\frac{1}{\Gamma(x)})$ in place of
    ///   $\Re(\frac{1}{\Gamma(x)})$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::reciprocal_gamma_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::reciprocal_gamma_round_assign`] instead. If you want to specify the output
    /// precisions, consider using [`ComplexFloat::reciprocal_gamma_prec_assign`]. If you want both
    /// of these things, consider using [`ComplexFloat::reciprocal_gamma_prec_round_assign`].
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
    /// use malachite_base::num::gamma::traits::ReciprocalGammaAssign;
    /// use malachite_float::ComplexFloat;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// x.reciprocal_gamma_assign();
    /// assert_eq!(x.to_string(), "32.61496735-8.380480528i");
    /// ```
    #[inline]
    fn reciprocal_gamma_assign(&mut self) {
        self.reciprocal_gamma_round_assign(Nearest, Nearest);
    }
}
