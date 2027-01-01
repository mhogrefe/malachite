// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::ComplexFloat;
use crate::complex_float::arithmetic::square::square_prec_of;
use crate::complex_float::hyperbolic::tanh::tanh_parts;
use core::cmp::Ordering;
use malachite_base::num::trigonometric::traits::{Tan, TanAssign};
use malachite_base::rounding_modes::RoundingMode::{self, *};

fn tan_helper(
    x: &ComplexFloat,
    (prec_re, prec_im): (u64, u64),
    (rm_re, rm_im): (RoundingMode, RoundingMode),
) -> (ComplexFloat, Ordering, Ordering) {
    // tan(a + bi) = Im(tanh(b + ai)) + Re(tanh(b + ai)) i
    let [(imaginary, o_im), (real, o_re)] =
        tanh_parts(&x.imaginary, &x.real, [prec_im, prec_re], [rm_im, rm_re]);
    (ComplexFloat { real, imaginary }, o_re, o_im)
}

impl ComplexFloat {
    /// Computes the tangent of a [`ComplexFloat`], rounding each part of the result: the real part
    /// to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. The
    /// [`ComplexFloat`] is taken by value. Two [`Ordering`]s are also returned, indicating whether
    /// the real and imaginary parts of the rounded tangent are less than, equal to, or greater than
    /// those of the exact tangent. Whenever a part of the result is NaN, its [`Ordering`] is
    /// `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = \tan x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\tan x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\tan x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re(\tan x)|\rfloor-p_r+1}$.
    /// - If $\Re(\tan x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\tan x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\tan x)$, $p_i$, and $m_i$ in place of
    ///   $\Re(\tan x)$, $p_r$, and $m_r$.
    ///
    /// If $x=a+bi$, the tangent is $(\sin(a)\cos a+\sinh(b)\cosh(b)i)/(\cos^2 a+\sinh^2 b)$. Each
    /// part is rounded only once.
    ///
    /// Special cases:
    /// - $f(\pm0.0+bi)=\pm0.0+\tanh(b)i$, even if $b$ is infinite or NaN
    /// - $f(a\pm0.0i)=\text{NaN}\pm0.0i$ if $a$ is infinite or NaN
    /// - $f(a\pm\infty i)=0.0\pm1.0i$, up to the sign of the zero, if $a$ is nonzero, even if it is
    ///   infinite or NaN
    /// - $f(a+bi)=\text{NaN}+\text{NaN}i$ in all other cases where $a$ or $b$ is infinite or NaN
    ///
    /// A zero imaginary part has the sign of $b$. A zero real part has the sign of $a$ if $a$ is
    /// zero, and otherwise that of $\sin(2a)$, where NaN counts as positive and $\sin(\pm\infty)$
    /// as $\pm1$.
    ///
    /// These are the special cases of `ctan` in the C17 standard, which defines it as
    /// $-i\tanh(ix)$. (C99 has a NaN instead of the zero imaginary part if $b$ is zero and $a$ is
    /// infinite or NaN.)
    ///
    /// Each part may overflow or underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::tan_prec`] instead. If you want both parts to have the precision of the most
    /// precise part of the input, consider using [`ComplexFloat::tan_round`] instead. If both of
    /// these things are true, consider using [`tan`](Tan::tan) instead.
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
    /// let (z, o_re, o_im) = x.clone().tan_prec_round(5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.00513-0.99316406i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.tan_prec_round(20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.0053485781-1.00i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn tan_prec_round(
        self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        tan_helper(&self, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes the tangent of a [`ComplexFloat`], rounding each part of the result: the real part
    /// to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. The
    /// [`ComplexFloat`] is taken by reference. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded tangent are less than, equal to, or
    /// greater than those of the exact tangent. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = \tan x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\tan x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\tan x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re(\tan x)|\rfloor-p_r+1}$.
    /// - If $\Re(\tan x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\tan x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\tan x)$, $p_i$, and $m_i$ in place of
    ///   $\Re(\tan x)$, $p_r$, and $m_r$.
    ///
    /// If $x=a+bi$, the tangent is $(\sin(a)\cos a+\sinh(b)\cosh(b)i)/(\cos^2 a+\sinh^2 b)$. Each
    /// part is rounded only once.
    ///
    /// Special cases:
    /// - $f(\pm0.0+bi)=\pm0.0+\tanh(b)i$, even if $b$ is infinite or NaN
    /// - $f(a\pm0.0i)=\text{NaN}\pm0.0i$ if $a$ is infinite or NaN
    /// - $f(a\pm\infty i)=0.0\pm1.0i$, up to the sign of the zero, if $a$ is nonzero, even if it is
    ///   infinite or NaN
    /// - $f(a+bi)=\text{NaN}+\text{NaN}i$ in all other cases where $a$ or $b$ is infinite or NaN
    ///
    /// A zero imaginary part has the sign of $b$. A zero real part has the sign of $a$ if $a$ is
    /// zero, and otherwise that of $\sin(2a)$, where NaN counts as positive and $\sin(\pm\infty)$
    /// as $\pm1$.
    ///
    /// These are the special cases of `ctan` in the C17 standard, which defines it as
    /// $-i\tanh(ix)$. (C99 has a NaN instead of the zero imaginary part if $b$ is zero and $a$ is
    /// infinite or NaN.)
    ///
    /// Each part may overflow or underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::tan_prec_ref`] instead. If you want both parts to have the precision of the
    /// most precise part of the input, consider using [`ComplexFloat::tan_round_ref`] instead. If
    /// both of these things are true, consider using [`tan`](Tan::tan) instead.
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
    /// let (z, o_re, o_im) = x.tan_prec_round_ref(5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.00513-0.99316406i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.tan_prec_round_ref(20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.0053485781-1.00i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn tan_prec_round_ref(
        &self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        tan_helper(self, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Replaces a [`ComplexFloat`] with its tangent, rounding each part of the result: the real
    /// part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`.
    /// Two [`Ordering`]s are returned, indicating whether the real and imaginary parts of the
    /// rounded tangent are less than, equal to, or greater than those of the exact tangent.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \tan x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\tan x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\tan x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re(\tan x)|\rfloor-p_r+1}$.
    /// - If $\Re(\tan x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\tan x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\tan x)$, $p_i$, and $m_i$ in place of
    ///   $\Re(\tan x)$, $p_r$, and $m_r$.
    ///
    /// See [`ComplexFloat::tan_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::tan_prec_assign`] instead. If you want both parts to have the precision of
    /// the most precise part of the input, consider using [`ComplexFloat::tan_round_assign`]
    /// instead. If both of these things are true, consider using
    /// [`tan_assign`](TanAssign::tan_assign) instead.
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
    /// let (o_re, o_im) = x.tan_prec_round_assign(5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "0.00513-0.99316406i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.tan_prec_round_assign(20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "0.0053485781-1.00i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn tan_prec_round_assign(
        &mut self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let (z, o_re, o_im) = tan_helper(self, (prec_re, prec_im), (rm_re, rm_im));
        *self = z;
        (o_re, o_im)
    }

    /// Computes the tangent of a [`ComplexFloat`], rounding each part of the result: the real part
    /// to the nearest value with `prec_re` bits, and the imaginary part to the nearest value with
    /// `prec_im` bits. The [`ComplexFloat`] is taken by value. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the rounded tangent are less than, equal
    /// to, or greater than those of the exact tangent. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// If a part is equidistant from two values with the specified precision, the one with fewer 1s
    /// in its binary expansion is chosen. See [`RoundingMode`] for a description of the `Nearest`
    /// rounding mode.
    ///
    /// $$
    /// f(x,p_r,p_i) = \tan x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\tan x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\tan x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\tan x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\tan x)$ and $p_i$ in place of $\Re(\tan x)$
    ///   and $p_r$.
    ///
    /// See [`ComplexFloat::tan_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::tan_prec_round`] instead. If you want both parts to have the precision of
    /// the most precise part of the input, consider using [`tan`](Tan::tan) instead.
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
    /// let (z, o_re, o_im) = x.clone().tan_prec(5, 20);
    /// assert_eq!(z.to_string(), "0.00537-0.99316502i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = x.tan_prec(20, 5);
    /// assert_eq!(z.to_string(), "0.0053485781-1.00i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn tan_prec(self, prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        tan_helper(&self, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes the tangent of a [`ComplexFloat`], rounding each part of the result: the real part
    /// to the nearest value with `prec_re` bits, and the imaginary part to the nearest value with
    /// `prec_im` bits. The [`ComplexFloat`] is taken by reference. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded tangent are less
    /// than, equal to, or greater than those of the exact tangent. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part is equidistant from two values with the specified precision, the one with fewer 1s
    /// in its binary expansion is chosen. See [`RoundingMode`] for a description of the `Nearest`
    /// rounding mode.
    ///
    /// $$
    /// f(x,p_r,p_i) = \tan x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\tan x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\tan x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\tan x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\tan x)$ and $p_i$ in place of $\Re(\tan x)$
    ///   and $p_r$.
    ///
    /// See [`ComplexFloat::tan_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::tan_prec_round_ref`] instead. If you want both parts to have the precision
    /// of the most precise part of the input, consider using [`tan`](Tan::tan) instead.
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
    /// let (z, o_re, o_im) = x.tan_prec_ref(5, 20);
    /// assert_eq!(z.to_string(), "0.00537-0.99316502i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = x.tan_prec_ref(20, 5);
    /// assert_eq!(z.to_string(), "0.0053485781-1.00i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn tan_prec_ref(&self, prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        tan_helper(self, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Replaces a [`ComplexFloat`] with its tangent, rounding each part of the result: the real
    /// part to the nearest value with `prec_re` bits, and the imaginary part to the nearest value
    /// with `prec_im` bits. Two [`Ordering`]s are returned, indicating whether the real and
    /// imaginary parts of the rounded tangent are less than, equal to, or greater than those of the
    /// exact tangent. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part is equidistant from two values with the specified precision, the one with fewer 1s
    /// in its binary expansion is chosen. See [`RoundingMode`] for a description of the `Nearest`
    /// rounding mode.
    ///
    /// $$
    /// x \gets \tan x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\tan x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\tan x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\tan x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\tan x)$ and $p_i$ in place of $\Re(\tan x)$
    ///   and $p_r$.
    ///
    /// See [`ComplexFloat::tan_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::tan_prec_round_assign`] instead. If you want both parts to have the
    /// precision of the most precise part of the input, consider using
    /// [`tan_assign`](TanAssign::tan_assign) instead.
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
    /// let (o_re, o_im) = x.tan_prec_assign(5, 20);
    /// assert_eq!(x.to_string(), "0.00537-0.99316502i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.tan_prec_assign(20, 5);
    /// assert_eq!(x.to_string(), "0.0053485781-1.00i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn tan_prec_assign(&mut self, prec_re: u64, prec_im: u64) -> (Ordering, Ordering) {
        let (z, o_re, o_im) = tan_helper(self, (prec_re, prec_im), (Nearest, Nearest));
        *self = z;
        (o_re, o_im)
    }

    /// Computes the tangent of a [`ComplexFloat`], rounding each part of the result: the real part
    /// with `rm_re` and the imaginary part with `rm_im`. The [`ComplexFloat`] is taken by value.
    /// Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded tangent are less than, equal to, or greater than those of the exact tangent.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of the parts of
    /// the input. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,m_r,m_i) = \tan x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\tan x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\tan x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re(\tan x)|\rfloor-p+1}$.
    /// - If $\Re(\tan x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\tan x)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\tan x)$ and $m_i$ in place of $\Re(\tan x)$
    ///   and $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::tan_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::tan_prec_round`] instead. If you know you'll be using `Nearest` for both
    /// parts, consider using [`tan`](Tan::tan) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum number of significant bits
    /// of the parts of `self`, and $e$ is the maximum of the exponents of the parts of `self` (0 if
    /// they are negative).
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
    /// let (z, o_re, o_im) = x.clone().tan_round(Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.005348576931-0.9931648150i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.tan_round(Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.005348576989-0.9931648225i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn tan_round(self, rm_re: RoundingMode, rm_im: RoundingMode) -> (Self, Ordering, Ordering) {
        let prec = square_prec_of(&self);
        tan_helper(&self, (prec, prec), (rm_re, rm_im))
    }

    /// Computes the tangent of a [`ComplexFloat`], rounding each part of the result: the real part
    /// with `rm_re` and the imaginary part with `rm_im`. The [`ComplexFloat`] is taken by
    /// reference. Two [`Ordering`]s are also returned, indicating whether the real and imaginary
    /// parts of the rounded tangent are less than, equal to, or greater than those of the exact
    /// tangent. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of the parts of
    /// the input. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,m_r,m_i) = \tan x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\tan x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\tan x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re(\tan x)|\rfloor-p+1}$.
    /// - If $\Re(\tan x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\tan x)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\tan x)$ and $m_i$ in place of $\Re(\tan x)$
    ///   and $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::tan_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::tan_prec_round_ref`] instead. If you know you'll be using `Nearest` for both
    /// parts, consider using [`tan`](Tan::tan) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum number of significant bits
    /// of the parts of `self`, and $e$ is the maximum of the exponents of the parts of `self` (0 if
    /// they are negative).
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
    /// let (z, o_re, o_im) = x.tan_round_ref(Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.005348576931-0.9931648150i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.tan_round_ref(Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.005348576989-0.9931648225i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn tan_round_ref(
        &self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = square_prec_of(self);
        tan_helper(self, (prec, prec), (rm_re, rm_im))
    }

    /// Replaces a [`ComplexFloat`] with its tangent, rounding each part of the result: the real
    /// part with `rm_re` and the imaginary part with `rm_im`. Two [`Ordering`]s are returned,
    /// indicating whether the real and imaginary parts of the rounded tangent are less than, equal
    /// to, or greater than those of the exact tangent. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of the parts of
    /// the input. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \tan x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\tan x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\tan x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re(\tan x)|\rfloor-p+1}$.
    /// - If $\Re(\tan x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\tan x)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\tan x)$ and $m_i$ in place of $\Re(\tan x)$
    ///   and $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::tan_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::tan_prec_round_assign`] instead. If you know you'll be using `Nearest` for
    /// both parts, consider using [`tan_assign`](TanAssign::tan_assign) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum number of significant bits
    /// of the parts of `self`, and $e$ is the maximum of the exponents of the parts of `self` (0 if
    /// they are negative).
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
    /// let (o_re, o_im) = x.tan_round_assign(Floor, Ceiling);
    /// assert_eq!(x.to_string(), "0.005348576931-0.9931648150i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.tan_round_assign(Nearest, Nearest);
    /// assert_eq!(x.to_string(), "0.005348576989-0.9931648225i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn tan_round_assign(
        &mut self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let prec = square_prec_of(self);
        let (z, o_re, o_im) = tan_helper(self, (prec, prec), (rm_re, rm_im));
        *self = z;
        (o_re, o_im)
    }
}

impl Tan for ComplexFloat {
    type Output = Self;

    /// Computes the tangent of a [`ComplexFloat`], rounding both parts of the result to the nearest
    /// values. The [`ComplexFloat`] is taken by value.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of the parts of
    /// the input. If a part is equidistant from two [`Float`](crate::Float)s with that precision,
    /// the one with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a
    /// description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x) = \tan x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\tan x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\tan x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\tan x)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\tan x)$ in place of $\Re(\tan x)$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::tan_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::tan_round`] instead.
    /// If you want to specify the output precisions, consider using [`ComplexFloat::tan_prec`]. If
    /// you want both of these things, consider using [`ComplexFloat::tan_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum number of significant bits
    /// of the parts of `self`, and $e$ is the maximum of the exponents of the parts of `self` (0 if
    /// they are negative).
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::trigonometric::traits::Tan;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     ComplexFloat::from_str("0.33333333-2.7182818i")
    ///         .unwrap()
    ///         .tan()
    ///         .to_string(),
    ///     "0.005348576989-0.9931648225i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("1.000i").unwrap().tan().to_string(),
    ///     "1.0i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("Infinity+1.0i")
    ///         .unwrap()
    ///         .tan()
    ///         .to_string(),
    ///     "NaN+NaN*i"
    /// );
    /// ```
    #[inline]
    fn tan(self) -> Self {
        self.tan_round(Nearest, Nearest).0
    }
}

impl Tan for &ComplexFloat {
    type Output = ComplexFloat;

    /// Computes the tangent of a [`ComplexFloat`], rounding both parts of the result to the nearest
    /// values. The [`ComplexFloat`] is taken by reference.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of the parts of
    /// the input. If a part is equidistant from two [`Float`](crate::Float)s with that precision,
    /// the one with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a
    /// description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x) = \tan x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\tan x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\tan x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\tan x)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\tan x)$ in place of $\Re(\tan x)$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::tan_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::tan_round`] instead.
    /// If you want to specify the output precisions, consider using [`ComplexFloat::tan_prec`]. If
    /// you want both of these things, consider using [`ComplexFloat::tan_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum number of significant bits
    /// of the parts of `self`, and $e$ is the maximum of the exponents of the parts of `self` (0 if
    /// they are negative).
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::trigonometric::traits::Tan;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("0.33333333-2.7182818i").unwrap())
    ///         .tan()
    ///         .to_string(),
    ///     "0.005348576989-0.9931648225i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("1.000i").unwrap())
    ///         .tan()
    ///         .to_string(),
    ///     "1.0i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("Infinity+1.0i").unwrap())
    ///         .tan()
    ///         .to_string(),
    ///     "NaN+NaN*i"
    /// );
    /// ```
    #[inline]
    fn tan(self) -> ComplexFloat {
        self.tan_round_ref(Nearest, Nearest).0
    }
}

impl TanAssign for ComplexFloat {
    /// Replaces a [`ComplexFloat`] with its tangent, rounding both parts of the result to the
    /// nearest values.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of the parts of
    /// the input. If a part is equidistant from two [`Float`](crate::Float)s with that precision,
    /// the one with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a
    /// description of the `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets \tan x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\tan x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\tan x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\tan x)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\tan x)$ in place of $\Re(\tan x)$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::tan_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::tan_round_assign`]
    /// instead. If you want to specify the output precisions, consider using
    /// [`ComplexFloat::tan_prec_assign`]. If you want both of these things, consider using
    /// [`ComplexFloat::tan_prec_round_assign`].
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum number of significant bits
    /// of the parts of `self`, and $e$ is the maximum of the exponents of the parts of `self` (0 if
    /// they are negative).
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::trigonometric::traits::TanAssign;
    /// use malachite_float::ComplexFloat;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// x.tan_assign();
    /// assert_eq!(x.to_string(), "0.005348576989-0.9931648225i");
    /// ```
    #[inline]
    fn tan_assign(&mut self) {
        self.tan_round_assign(Nearest, Nearest);
    }
}
