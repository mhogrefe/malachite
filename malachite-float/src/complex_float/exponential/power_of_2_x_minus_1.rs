// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::complex_big_exponent_float::exponential::power_of_2_of_complex_big_exponent_float::*;
use crate::complex_big_exponent_float::exponential::power_of_2_x_minus_1::*;
use crate::complex_float::arithmetic::square::square_prec_of;
use crate::complex_float::exponential::exp::clamped_real_part;
use crate::complex_float::exponential::power_of_2_of_complex_float::power_helper;
use crate::{ComplexFloat, Float};
use core::cmp::Ordering::{self, *};
use malachite_base::num::basic::traits::NegativeInfinity;
use malachite_base::num::exponential::traits::{PowerOf2XMinus1, PowerOf2XMinus1Assign};
use malachite_base::rounding_modes::RoundingMode::{self, *};

pub(crate) fn power_x_minus_1_helper(
    base: PowerBase,
    x: &ComplexFloat,
    (prec_re, prec_im): (u64, u64),
    (rm_re, rm_im): (RoundingMode, RoundingMode),
) -> (ComplexFloat, Ordering, Ordering) {
    assert_ne!(prec_re, 0);
    assert_ne!(prec_im, 0);
    let (a, b) = (&x.real, &x.imaginary);
    if !a.is_finite() || !b.is_finite() {
        let mut z = power_helper(base, x, (prec_re, prec_im), (rm_re, rm_im)).0;
        // The real part of the power is now infinite or NaN, unless a is -Infinity.
        if *a == Float::NEGATIVE_INFINITY {
            z.real = Float::negative_one_prec(prec_re);
        }
        return (z, Equal, Equal);
    }
    if *b == 0u32 {
        let (real, o_re) = match base {
            PowerBase::Two => a.power_of_2_x_minus_1_prec_round_ref(prec_re, rm_re),
            PowerBase::Ten => a.power_of_10_x_minus_1_prec_round_ref(prec_re, rm_re),
        };
        let imaginary = b.clone();
        return (ComplexFloat { real, imaginary }, o_re, Equal);
    }
    // If a is clamped, both parts overflow, or the imaginary part underflows and the real part is
    // next to -1.
    let z = unrounded_power_x_minus_1_of_parts(
        base,
        &clamped_real_part(a),
        &BigExponentFloat::from(b),
        (prec_re, prec_im),
    );
    ComplexFloat::from_complex_big_exponent_float_prec_round(z, prec_re, prec_im, rm_re, rm_im)
}

impl ComplexFloat {
    /// Computes $2^x-1$, where $x$ is a [`ComplexFloat`], rounding each part of the result: the
    /// real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with
    /// `rm_im`. The [`ComplexFloat`] is taken by value. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the rounded value are less than, equal
    /// to, or greater than those of the exact value. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = 2^x-1+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(2^x-1)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(2^x-1)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(2^x-1)|\rfloor-p_r+1}$.
    /// - If $\Re(2^x-1)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(2^x-1)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(2^x-1)$, $p_i$, and $m_i$ in place of
    ///   $\Re(2^x-1)$, $p_r$, and $m_r$.
    ///
    /// If $x=a+bi$, the result is $(2^a\cos(b\ln 2)-1)+2^a\sin(b\ln 2)i$. The real part is accurate
    /// even if $2^a\cos(b\ln 2)$ is close to 1, in which case computing the power and then
    /// subtracting 1 would lose precision. Each part is rounded only once.
    ///
    /// Special cases:
    /// - $f(a\pm0.0i)=(2^a-1)\pm0.0i$, even if $a$ is NaN; in particular, if $x$ is zero, $f(x)=x$
    /// - $f(-\infty+bi)=-1.0\pm0.0i$ and $f(\infty+bi)=\pm\infty\pm\infty i$ if $b$ is finite and
    ///   nonzero, with the signs of $\cos(b\ln 2)$ and $\sin(b\ln 2)$
    /// - $f(-\infty+bi)=-1.0+0.0i$ and $f(\infty+bi)=\infty+\text{NaN}i$ if $b$ is NaN or infinite
    /// - $f(a+bi)=\text{NaN}+\text{NaN}i$ in all other cases where $a$ or $b$ is NaN, or $b$ is
    ///   infinite
    ///
    /// These are analogous to the special cases of `cexp` in Annex G of the C99 standard, with 1
    /// subtracted from the real part.
    ///
    /// Each part may overflow or underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::power_of_2_x_minus_1_prec`] instead. If you want both parts to have the
    /// precision of the most precise part of the input, consider using
    /// [`ComplexFloat::power_of_2_x_minus_1_round`] instead. If both of these things are true,
    /// consider using [`power_of_2_x_minus_1`](PowerOf2XMinus1::power_of_2_x_minus_1) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self`, and $e$ is the maximum of the
    /// exponents of the parts of `self` (0 if they are negative).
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
    /// let (z, o_re, o_im) = x
    ///     .clone()
    ///     .power_of_2_x_minus_1_prec_round(5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-1.44-1.1985607i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.power_of_2_x_minus_1_prec_round(20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-1.3883953-1.19i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn power_of_2_x_minus_1_prec_round(
        self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        power_x_minus_1_helper(PowerBase::Two, &self, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes $2^x-1$, where $x$ is a [`ComplexFloat`], rounding each part of the result: the
    /// real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with
    /// `rm_im`. The [`ComplexFloat`] is taken by reference. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the rounded value are less than, equal
    /// to, or greater than those of the exact value. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = 2^x-1+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(2^x-1)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(2^x-1)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(2^x-1)|\rfloor-p_r+1}$.
    /// - If $\Re(2^x-1)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(2^x-1)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(2^x-1)$, $p_i$, and $m_i$ in place of
    ///   $\Re(2^x-1)$, $p_r$, and $m_r$.
    ///
    /// If $x=a+bi$, the result is $(2^a\cos(b\ln 2)-1)+2^a\sin(b\ln 2)i$. The real part is accurate
    /// even if $2^a\cos(b\ln 2)$ is close to 1, in which case computing the power and then
    /// subtracting 1 would lose precision. Each part is rounded only once.
    ///
    /// Special cases:
    /// - $f(a\pm0.0i)=(2^a-1)\pm0.0i$, even if $a$ is NaN; in particular, if $x$ is zero, $f(x)=x$
    /// - $f(-\infty+bi)=-1.0\pm0.0i$ and $f(\infty+bi)=\pm\infty\pm\infty i$ if $b$ is finite and
    ///   nonzero, with the signs of $\cos(b\ln 2)$ and $\sin(b\ln 2)$
    /// - $f(-\infty+bi)=-1.0+0.0i$ and $f(\infty+bi)=\infty+\text{NaN}i$ if $b$ is NaN or infinite
    /// - $f(a+bi)=\text{NaN}+\text{NaN}i$ in all other cases where $a$ or $b$ is NaN, or $b$ is
    ///   infinite
    ///
    /// These are analogous to the special cases of `cexp` in Annex G of the C99 standard, with 1
    /// subtracted from the real part.
    ///
    /// Each part may overflow or underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::power_of_2_x_minus_1_prec_ref`] instead. If you want both parts to have the
    /// precision of the most precise part of the input, consider using
    /// [`ComplexFloat::power_of_2_x_minus_1_round_ref`] instead. If both of these things are true,
    /// consider using [`power_of_2_x_minus_1`](PowerOf2XMinus1::power_of_2_x_minus_1) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self`, and $e$ is the maximum of the
    /// exponents of the parts of `self` (0 if they are negative).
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
    /// let (z, o_re, o_im) = x.power_of_2_x_minus_1_prec_round_ref(5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-1.44-1.1985607i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.power_of_2_x_minus_1_prec_round_ref(20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-1.3883953-1.19i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn power_of_2_x_minus_1_prec_round_ref(
        &self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        power_x_minus_1_helper(PowerBase::Two, self, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Replaces a [`ComplexFloat`] $x$ with $2^x-1$, rounding each part of the result: the real
    /// part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`.
    /// Two [`Ordering`]s are returned, indicating whether the real and imaginary parts of the
    /// rounded value are less than, equal to, or greater than those of the exact value. Whenever a
    /// part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets 2^x-1+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(2^x-1)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(2^x-1)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(2^x-1)|\rfloor-p_r+1}$.
    /// - If $\Re(2^x-1)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(2^x-1)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(2^x-1)$, $p_i$, and $m_i$ in place of
    ///   $\Re(2^x-1)$, $p_r$, and $m_r$.
    ///
    /// See [`ComplexFloat::power_of_2_x_minus_1_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::power_of_2_x_minus_1_prec_assign`] instead. If you want both parts to have
    /// the precision of the most precise part of the input, consider using
    /// [`ComplexFloat::power_of_2_x_minus_1_round_assign`] instead. If both of these things are
    /// true, consider using
    /// [`power_of_2_x_minus_1_assign`](PowerOf2XMinus1Assign::power_of_2_x_minus_1_assign) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self`, and $e$ is the maximum of the
    /// exponents of the parts of `self` (0 if they are negative).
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
    /// let (o_re, o_im) = x.power_of_2_x_minus_1_prec_round_assign(5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "-1.44-1.1985607i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.power_of_2_x_minus_1_prec_round_assign(20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "-1.3883953-1.19i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    pub fn power_of_2_x_minus_1_prec_round_assign(
        &mut self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) =
            power_x_minus_1_helper(PowerBase::Two, self, (prec_re, prec_im), (rm_re, rm_im));
        (o_re, o_im)
    }

    /// Computes $2^x-1$, where $x$ is a [`ComplexFloat`], rounding the real part of the result to
    /// the nearest value with `prec_re` bits, and the imaginary part to the nearest value with
    /// `prec_im` bits. The [`ComplexFloat`] is taken by value. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the rounded value are less than, equal
    /// to, or greater than those of the exact value. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,p_r,p_i) = 2^x-1+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(2^x-1)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(2^x-1)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(2^x-1)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(2^x-1)$ and $p_i$ in place of $\Re(2^x-1)$
    ///   and $p_r$.
    ///
    /// See [`ComplexFloat::power_of_2_x_minus_1_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::power_of_2_x_minus_1_prec_round`] instead. If you want both parts to have
    /// the precision of the most precise part of the input, consider using
    /// [`power_of_2_x_minus_1`](PowerOf2XMinus1::power_of_2_x_minus_1) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self`, and $e$ is the maximum of the
    /// exponents of the parts of `self` (0 if they are negative).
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
    /// let (z, o_re, o_im) = x.clone().power_of_2_x_minus_1_prec(5, 20);
    /// assert_eq!(z.to_string(), "-1.38-1.1985626i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = x.power_of_2_x_minus_1_prec(20, 5);
    /// assert_eq!(z.to_string(), "-1.3883953-1.19i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn power_of_2_x_minus_1_prec(
        self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        power_x_minus_1_helper(
            PowerBase::Two,
            &self,
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }

    /// Computes $2^x-1$, where $x$ is a [`ComplexFloat`], rounding the real part of the result to
    /// the nearest value with `prec_re` bits, and the imaginary part to the nearest value with
    /// `prec_im` bits. The [`ComplexFloat`] is taken by reference. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded value are less
    /// than, equal to, or greater than those of the exact value. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,p_r,p_i) = 2^x-1+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(2^x-1)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(2^x-1)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(2^x-1)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(2^x-1)$ and $p_i$ in place of $\Re(2^x-1)$
    ///   and $p_r$.
    ///
    /// See [`ComplexFloat::power_of_2_x_minus_1_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::power_of_2_x_minus_1_prec_round_ref`] instead. If you want both parts to
    /// have the precision of the most precise part of the input, consider using
    /// [`power_of_2_x_minus_1`](PowerOf2XMinus1::power_of_2_x_minus_1) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self`, and $e$ is the maximum of the
    /// exponents of the parts of `self` (0 if they are negative).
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
    /// let (z, o_re, o_im) = x.power_of_2_x_minus_1_prec_ref(5, 20);
    /// assert_eq!(z.to_string(), "-1.38-1.1985626i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = x.power_of_2_x_minus_1_prec_ref(20, 5);
    /// assert_eq!(z.to_string(), "-1.3883953-1.19i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn power_of_2_x_minus_1_prec_ref(
        &self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        power_x_minus_1_helper(PowerBase::Two, self, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Replaces a [`ComplexFloat`] $x$ with $2^x-1$, rounding the real part of the result to the
    /// nearest value with `prec_re` bits, and the imaginary part to the nearest value with
    /// `prec_im` bits. Two [`Ordering`]s are returned, indicating whether the real and imaginary
    /// parts of the rounded value are less than, equal to, or greater than those of the exact
    /// value. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// x \gets 2^x-1+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(2^x-1)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(2^x-1)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(2^x-1)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(2^x-1)$ and $p_i$ in place of $\Re(2^x-1)$
    ///   and $p_r$.
    ///
    /// See [`ComplexFloat::power_of_2_x_minus_1_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::power_of_2_x_minus_1_prec_round_assign`] instead. If you want both parts to
    /// have the precision of the most precise part of the input, consider using
    /// [`power_of_2_x_minus_1_assign`](PowerOf2XMinus1Assign::power_of_2_x_minus_1_assign) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self`, and $e$ is the maximum of the
    /// exponents of the parts of `self` (0 if they are negative).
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
    /// let (o_re, o_im) = x.power_of_2_x_minus_1_prec_assign(5, 20);
    /// assert_eq!(x.to_string(), "-1.38-1.1985626i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.power_of_2_x_minus_1_prec_assign(20, 5);
    /// assert_eq!(x.to_string(), "-1.3883953-1.19i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    pub fn power_of_2_x_minus_1_prec_assign(
        &mut self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) =
            power_x_minus_1_helper(PowerBase::Two, self, (prec_re, prec_im), (Nearest, Nearest));
        (o_re, o_im)
    }

    /// Computes $2^x-1$, where $x$ is a [`ComplexFloat`], rounding the real part of the result with
    /// `rm_re` and the imaginary part with `rm_im`. The [`ComplexFloat`] is taken by value. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded value are less than, equal to, or greater than those of the exact value. Whenever a
    /// part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of the parts of
    /// the input. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,m_r,m_i) = 2^x-1+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(2^x-1)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(2^x-1)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(2^x-1)|\rfloor-p_r+1}$.
    /// - If $\Re(2^x-1)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(2^x-1)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(2^x-1)$, $p_i$, and $m_i$ in place of
    ///   $\Re(2^x-1)$, $p_r$, and $m_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the parts of the input.
    ///
    /// See [`ComplexFloat::power_of_2_x_minus_1_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::power_of_2_x_minus_1_prec_round`] instead. If you know you'll be using
    /// `Nearest` for both parts, consider using
    /// [`power_of_2_x_minus_1`](PowerOf2XMinus1::power_of_2_x_minus_1) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, and $e$ is the maximum of the exponents of the
    /// parts of `self` (0 if they are negative).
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
    /// let (z, o_re, o_im) = x.clone().power_of_2_x_minus_1_round(Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-1.388394803-1.198561847i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.power_of_2_x_minus_1_round(Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-1.388394803-1.198561862i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn power_of_2_x_minus_1_round(
        self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = square_prec_of(&self);
        power_x_minus_1_helper(PowerBase::Two, &self, (prec, prec), (rm_re, rm_im))
    }

    /// Computes $2^x-1$, where $x$ is a [`ComplexFloat`], rounding the real part of the result with
    /// `rm_re` and the imaginary part with `rm_im`. The [`ComplexFloat`] is taken by reference. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded value are less than, equal to, or greater than those of the exact value. Whenever a
    /// part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of the parts of
    /// the input. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,m_r,m_i) = 2^x-1+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(2^x-1)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(2^x-1)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(2^x-1)|\rfloor-p_r+1}$.
    /// - If $\Re(2^x-1)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(2^x-1)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(2^x-1)$, $p_i$, and $m_i$ in place of
    ///   $\Re(2^x-1)$, $p_r$, and $m_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the parts of the input.
    ///
    /// See [`ComplexFloat::power_of_2_x_minus_1_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::power_of_2_x_minus_1_prec_round_ref`] instead. If you know you'll be using
    /// `Nearest` for both parts, consider using
    /// [`power_of_2_x_minus_1`](PowerOf2XMinus1::power_of_2_x_minus_1) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, and $e$ is the maximum of the exponents of the
    /// parts of `self` (0 if they are negative).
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
    /// let (z, o_re, o_im) = x.power_of_2_x_minus_1_round_ref(Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-1.388394803-1.198561847i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.power_of_2_x_minus_1_round_ref(Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-1.388394803-1.198561862i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn power_of_2_x_minus_1_round_ref(
        &self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = square_prec_of(self);
        power_x_minus_1_helper(PowerBase::Two, self, (prec, prec), (rm_re, rm_im))
    }

    /// Replaces a [`ComplexFloat`] $x$ with $2^x-1$, rounding the real part of the result with
    /// `rm_re` and the imaginary part with `rm_im`. Two [`Ordering`]s are returned, indicating
    /// whether the real and imaginary parts of the rounded value are less than, equal to, or
    /// greater than those of the exact value. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of the parts of
    /// the input. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets 2^x-1+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(2^x-1)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(2^x-1)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(2^x-1)|\rfloor-p_r+1}$.
    /// - If $\Re(2^x-1)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(2^x-1)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(2^x-1)$, $p_i$, and $m_i$ in place of
    ///   $\Re(2^x-1)$, $p_r$, and $m_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the parts of the input.
    ///
    /// See [`ComplexFloat::power_of_2_x_minus_1_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::power_of_2_x_minus_1_prec_round_assign`] instead. If you know you'll be
    /// using `Nearest` for both parts, consider using
    /// [`power_of_2_x_minus_1_assign`](PowerOf2XMinus1Assign::power_of_2_x_minus_1_assign) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, and $e$ is the maximum of the exponents of the
    /// parts of `self` (0 if they are negative).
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
    /// let (o_re, o_im) = x.power_of_2_x_minus_1_round_assign(Floor, Ceiling);
    /// assert_eq!(x.to_string(), "-1.388394803-1.198561847i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.power_of_2_x_minus_1_round_assign(Nearest, Nearest);
    /// assert_eq!(x.to_string(), "-1.388394803-1.198561862i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    pub fn power_of_2_x_minus_1_round_assign(
        &mut self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let prec = square_prec_of(self);
        let o_re;
        let o_im;
        (*self, o_re, o_im) =
            power_x_minus_1_helper(PowerBase::Two, self, (prec, prec), (rm_re, rm_im));
        (o_re, o_im)
    }
}

impl PowerOf2XMinus1 for ComplexFloat {
    type Output = Self;

    /// Computes $2^x-1$, where $x$ is a [`ComplexFloat`] taken by value. Both parts of the result
    /// have the precision of the most precise part of the input, and are rounded to the nearest
    /// values of that precision.
    ///
    /// $$
    /// f(x) = 2^x-1+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(2^x-1)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(2^x-1)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(2^x-1)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(2^x-1)$ and $p_i$ in place of $\Re(2^x-1)$
    ///   and $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the parts of the input.
    ///
    /// See [`ComplexFloat::power_of_2_x_minus_1_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::power_of_2_x_minus_1_round`] instead. If you want to specify the output
    /// precisions, consider using [`ComplexFloat::power_of_2_x_minus_1_prec`]. If you want both of
    /// these things, consider using [`ComplexFloat::power_of_2_x_minus_1_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, and $e$ is the maximum of the exponents of the
    /// parts of `self` (0 if they are negative).
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::exponential::traits::PowerOf2XMinus1;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     ComplexFloat::from_str("0.33333333-2.7182818i")
    ///         .unwrap()
    ///         .power_of_2_x_minus_1()
    ///         .to_string(),
    ///     "-1.388394803-1.198561862i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("1.0")
    ///         .unwrap()
    ///         .power_of_2_x_minus_1()
    ///         .to_string(),
    ///     "1.0"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("1.0i")
    ///         .unwrap()
    ///         .power_of_2_x_minus_1()
    ///         .to_string(),
    ///     "-0.25+0.50i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("-Infinity+2.0i")
    ///         .unwrap()
    ///         .power_of_2_x_minus_1()
    ///         .to_string(),
    ///     "-1.0"
    /// );
    /// ```
    #[inline]
    fn power_of_2_x_minus_1(self) -> Self {
        self.power_of_2_x_minus_1_round(Nearest, Nearest).0
    }
}

impl PowerOf2XMinus1 for &ComplexFloat {
    type Output = ComplexFloat;

    /// Computes $2^x-1$, where $x$ is a [`ComplexFloat`] taken by reference. Both parts of the
    /// result have the precision of the most precise part of the input, and are rounded to the
    /// nearest values of that precision.
    ///
    /// $$
    /// f(x) = 2^x-1+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(2^x-1)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(2^x-1)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(2^x-1)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(2^x-1)$ and $p_i$ in place of $\Re(2^x-1)$
    ///   and $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the parts of the input.
    ///
    /// See [`ComplexFloat::power_of_2_x_minus_1_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::power_of_2_x_minus_1_round`] instead. If you want to specify the output
    /// precisions, consider using [`ComplexFloat::power_of_2_x_minus_1_prec`]. If you want both of
    /// these things, consider using [`ComplexFloat::power_of_2_x_minus_1_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, and $e$ is the maximum of the exponents of the
    /// parts of `self` (0 if they are negative).
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::exponential::traits::PowerOf2XMinus1;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("0.33333333-2.7182818i").unwrap())
    ///         .power_of_2_x_minus_1()
    ///         .to_string(),
    ///     "-1.388394803-1.198561862i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("1.0").unwrap())
    ///         .power_of_2_x_minus_1()
    ///         .to_string(),
    ///     "1.0"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("1.0i").unwrap())
    ///         .power_of_2_x_minus_1()
    ///         .to_string(),
    ///     "-0.25+0.50i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("-Infinity+2.0i").unwrap())
    ///         .power_of_2_x_minus_1()
    ///         .to_string(),
    ///     "-1.0"
    /// );
    /// ```
    #[inline]
    fn power_of_2_x_minus_1(self) -> ComplexFloat {
        self.power_of_2_x_minus_1_round_ref(Nearest, Nearest).0
    }
}

impl PowerOf2XMinus1Assign for ComplexFloat {
    /// Replaces a [`ComplexFloat`] $x$ with $2^x-1$. Both parts of the result have the precision of
    /// the most precise part of the input, and are rounded to the nearest values of that precision.
    ///
    /// $$
    /// x \gets 2^x-1+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(2^x-1)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(2^x-1)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(2^x-1)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(2^x-1)$ and $p_i$ in place of $\Re(2^x-1)$
    ///   and $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the parts of the input.
    ///
    /// See [`ComplexFloat::power_of_2_x_minus_1_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::power_of_2_x_minus_1_round_assign`] instead. If you want to specify the
    /// output precisions, consider using [`ComplexFloat::power_of_2_x_minus_1_prec_assign`]. If you
    /// want both of these things, consider using
    /// [`ComplexFloat::power_of_2_x_minus_1_prec_round_assign`].
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, and $e$ is the maximum of the exponents of the
    /// parts of `self` (0 if they are negative).
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::exponential::traits::PowerOf2XMinus1Assign;
    /// use malachite_float::ComplexFloat;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// x.power_of_2_x_minus_1_assign();
    /// assert_eq!(x.to_string(), "-1.388394803-1.198561862i");
    /// ```
    #[inline]
    fn power_of_2_x_minus_1_assign(&mut self) {
        self.power_of_2_x_minus_1_round_assign(Nearest, Nearest);
    }
}
