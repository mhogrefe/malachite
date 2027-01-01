// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::ComplexFloat;
use crate::complex_big_exponent_float::hyperbolic::reciprocal_parts::ReciprocalFunction;
use crate::complex_float::arithmetic::square::square_prec_of;
use crate::complex_float::hyperbolic::reciprocal_parts::reciprocal_parts;
use core::cmp::Ordering;
use malachite_base::num::trigonometric::traits::{Cot, CotAssign};
use malachite_base::rounding_modes::RoundingMode::{self, *};

fn cot_helper(
    x: &ComplexFloat,
    (prec_re, prec_im): (u64, u64),
    (rm_re, rm_im): (RoundingMode, RoundingMode),
) -> (ComplexFloat, Ordering, Ordering) {
    let [(imaginary, o_im), (real, o_re)] = reciprocal_parts(
        ReciprocalFunction::Cot,
        &x.imaginary,
        &x.real,
        [prec_im, prec_re],
        [rm_im, rm_re],
    );
    (ComplexFloat { real, imaginary }, o_re, o_im)
}

impl ComplexFloat {
    /// Computes the cotangent of a [`ComplexFloat`], rounding each part of the result: the real
    /// part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`.
    /// The [`ComplexFloat`] is taken by value. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded cotangent are less than, equal to, or
    /// greater than those of the exact cotangent. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = \cot x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\cot x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\cot x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re(\cot x)|\rfloor-p_r+1}$.
    /// - If $\Re(\cot x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\cot x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\cot x)$, $p_i$, and $m_i$ in place of
    ///   $\Re(\cot x)$, $p_r$, and $m_r$.
    ///
    /// If $x=a+bi$, the cotangent is $(\sin(a)\cos a-\sinh(b)\cosh(b)i)/(\sin^2 a+\sinh^2 b)$. Each
    /// part is rounded only once.
    ///
    /// Special cases:
    /// - $f(0.0\pm0.0i)=\infty+\text{NaN}i$, and $f(-0.0\pm0.0i)=-\infty+\text{NaN}i$
    /// - $f(\pm0.0+bi)=\pm0.0-\coth(b)i$ if $b$ is nonzero, even if it is infinite or NaN
    /// - $f(a\pm0.0i)=\text{NaN}\mp0.0i$ if $a$ is infinite or NaN
    /// - $f(a\pm\infty i)=0.0\mp1.0i$, up to the sign of the zero, for all $a$, even if it is
    ///   infinite or NaN
    /// - $f(a+bi)=\text{NaN}+\text{NaN}i$ in all other cases where $a$ or $b$ is infinite or NaN
    ///
    /// A zero real part has the sign of $\sin(a)\cos a$, and a zero imaginary part that of $-b$,
    /// where NaN and the cosine of an infinity count as positive before any negation, and
    /// $\sin(\pm\infty)$ counts as $\pm1$.
    ///
    /// The C standard does not define this function. A part that must be zero is never NaN, and at
    /// 0 the value is that of the reciprocal.
    ///
    /// Each part may overflow or underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::cot_prec`] instead. If you want both parts to have the precision of the most
    /// precise part of the input, consider using [`ComplexFloat::cot_round`] instead. If both of
    /// these things are true, consider using [`cot`](Cot::cot) instead.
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
    /// let (z, o_re, o_im) = x.clone().cot_prec_round(5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.00537+1.0068531i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.cot_prec_round(20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.0054222941+1.00i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn cot_prec_round(
        self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        cot_helper(&self, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes the cotangent of a [`ComplexFloat`], rounding each part of the result: the real
    /// part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`.
    /// The [`ComplexFloat`] is taken by reference. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded cotangent are less than, equal to, or
    /// greater than those of the exact cotangent. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = \cot x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\cot x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\cot x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re(\cot x)|\rfloor-p_r+1}$.
    /// - If $\Re(\cot x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\cot x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\cot x)$, $p_i$, and $m_i$ in place of
    ///   $\Re(\cot x)$, $p_r$, and $m_r$.
    ///
    /// If $x=a+bi$, the cotangent is $(\sin(a)\cos a-\sinh(b)\cosh(b)i)/(\sin^2 a+\sinh^2 b)$. Each
    /// part is rounded only once.
    ///
    /// Special cases:
    /// - $f(0.0\pm0.0i)=\infty+\text{NaN}i$, and $f(-0.0\pm0.0i)=-\infty+\text{NaN}i$
    /// - $f(\pm0.0+bi)=\pm0.0-\coth(b)i$ if $b$ is nonzero, even if it is infinite or NaN
    /// - $f(a\pm0.0i)=\text{NaN}\mp0.0i$ if $a$ is infinite or NaN
    /// - $f(a\pm\infty i)=0.0\mp1.0i$, up to the sign of the zero, for all $a$, even if it is
    ///   infinite or NaN
    /// - $f(a+bi)=\text{NaN}+\text{NaN}i$ in all other cases where $a$ or $b$ is infinite or NaN
    ///
    /// A zero real part has the sign of $\sin(a)\cos a$, and a zero imaginary part that of $-b$,
    /// where NaN and the cosine of an infinity count as positive before any negation, and
    /// $\sin(\pm\infty)$ counts as $\pm1$.
    ///
    /// The C standard does not define this function. A part that must be zero is never NaN, and at
    /// 0 the value is that of the reciprocal.
    ///
    /// Each part may overflow or underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::cot_prec_ref`] instead. If you want both parts to have the precision of the
    /// most precise part of the input, consider using [`ComplexFloat::cot_round_ref`] instead. If
    /// both of these things are true, consider using [`cot`](Cot::cot) instead.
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
    /// let (z, o_re, o_im) = x.cot_prec_round_ref(5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.00537+1.0068531i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.cot_prec_round_ref(20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.0054222941+1.00i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn cot_prec_round_ref(
        &self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        cot_helper(self, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Replaces a [`ComplexFloat`] with its cotangent, rounding each part of the result: the real
    /// part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`.
    /// Two [`Ordering`]s are returned, indicating whether the real and imaginary parts of the
    /// rounded cotangent are less than, equal to, or greater than those of the exact cotangent.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \cot x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\cot x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\cot x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re(\cot x)|\rfloor-p_r+1}$.
    /// - If $\Re(\cot x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\cot x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\cot x)$, $p_i$, and $m_i$ in place of
    ///   $\Re(\cot x)$, $p_r$, and $m_r$.
    ///
    /// See [`ComplexFloat::cot_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::cot_prec_assign`] instead. If you want both parts to have the precision of
    /// the most precise part of the input, consider using [`ComplexFloat::cot_round_assign`]
    /// instead. If both of these things are true, consider using
    /// [`cot_assign`](CotAssign::cot_assign) instead.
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
    /// let (o_re, o_im) = x.cot_prec_round_assign(5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "0.00537+1.0068531i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.cot_prec_round_assign(20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "0.0054222941+1.00i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn cot_prec_round_assign(
        &mut self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let (z, o_re, o_im) = cot_helper(self, (prec_re, prec_im), (rm_re, rm_im));
        *self = z;
        (o_re, o_im)
    }

    /// Computes the cotangent of a [`ComplexFloat`], rounding each part of the result: the real
    /// part to the nearest value with `prec_re` bits, and the imaginary part to the nearest value
    /// with `prec_im` bits. The [`ComplexFloat`] is taken by value. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded cotangent are less
    /// than, equal to, or greater than those of the exact cotangent. Whenever a part of the result
    /// is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part is equidistant from two values with the specified precision, the one with fewer 1s
    /// in its binary expansion is chosen. See [`RoundingMode`] for a description of the `Nearest`
    /// rounding mode.
    ///
    /// $$
    /// f(x,p_r,p_i) = \cot x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\cot x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\cot x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\cot x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\cot x)$ and $p_i$ in place of $\Re(\cot x)$
    ///   and $p_r$.
    ///
    /// See [`ComplexFloat::cot_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::cot_prec_round`] instead. If you want both parts to have the precision of
    /// the most precise part of the input, consider using [`cot`](Cot::cot) instead.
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
    /// let (z, o_re, o_im) = x.clone().cot_prec(5, 20);
    /// assert_eq!(z.to_string(), "0.00537+1.0068531i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.cot_prec(20, 5);
    /// assert_eq!(z.to_string(), "0.0054222941+1.00i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn cot_prec(self, prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        cot_helper(&self, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes the cotangent of a [`ComplexFloat`], rounding each part of the result: the real
    /// part to the nearest value with `prec_re` bits, and the imaginary part to the nearest value
    /// with `prec_im` bits. The [`ComplexFloat`] is taken by reference. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded cotangent are less
    /// than, equal to, or greater than those of the exact cotangent. Whenever a part of the result
    /// is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part is equidistant from two values with the specified precision, the one with fewer 1s
    /// in its binary expansion is chosen. See [`RoundingMode`] for a description of the `Nearest`
    /// rounding mode.
    ///
    /// $$
    /// f(x,p_r,p_i) = \cot x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\cot x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\cot x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\cot x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\cot x)$ and $p_i$ in place of $\Re(\cot x)$
    ///   and $p_r$.
    ///
    /// See [`ComplexFloat::cot_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::cot_prec_round_ref`] instead. If you want both parts to have the precision
    /// of the most precise part of the input, consider using [`cot`](Cot::cot) instead.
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
    /// let (z, o_re, o_im) = x.cot_prec_ref(5, 20);
    /// assert_eq!(z.to_string(), "0.00537+1.0068531i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.cot_prec_ref(20, 5);
    /// assert_eq!(z.to_string(), "0.0054222941+1.00i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn cot_prec_ref(&self, prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        cot_helper(self, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Replaces a [`ComplexFloat`] with its cotangent, rounding each part of the result: the real
    /// part to the nearest value with `prec_re` bits, and the imaginary part to the nearest value
    /// with `prec_im` bits. Two [`Ordering`]s are returned, indicating whether the real and
    /// imaginary parts of the rounded cotangent are less than, equal to, or greater than those of
    /// the exact cotangent. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part is equidistant from two values with the specified precision, the one with fewer 1s
    /// in its binary expansion is chosen. See [`RoundingMode`] for a description of the `Nearest`
    /// rounding mode.
    ///
    /// $$
    /// x \gets \cot x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\cot x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\cot x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\cot x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\cot x)$ and $p_i$ in place of $\Re(\cot x)$
    ///   and $p_r$.
    ///
    /// See [`ComplexFloat::cot_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::cot_prec_round_assign`] instead. If you want both parts to have the
    /// precision of the most precise part of the input, consider using
    /// [`cot_assign`](CotAssign::cot_assign) instead.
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
    /// let (o_re, o_im) = x.cot_prec_assign(5, 20);
    /// assert_eq!(x.to_string(), "0.00537+1.0068531i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.cot_prec_assign(20, 5);
    /// assert_eq!(x.to_string(), "0.0054222941+1.00i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn cot_prec_assign(&mut self, prec_re: u64, prec_im: u64) -> (Ordering, Ordering) {
        let (z, o_re, o_im) = cot_helper(self, (prec_re, prec_im), (Nearest, Nearest));
        *self = z;
        (o_re, o_im)
    }

    /// Computes the cotangent of a [`ComplexFloat`], rounding each part of the result: the real
    /// part with `rm_re` and the imaginary part with `rm_im`. The [`ComplexFloat`] is taken by
    /// value. Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts
    /// of the rounded cotangent are less than, equal to, or greater than those of the exact
    /// cotangent. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of the parts of
    /// the input. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,m_r,m_i) = \cot x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\cot x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\cot x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re(\cot x)|\rfloor-p+1}$.
    /// - If $\Re(\cot x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\cot x)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\cot x)$ and $m_i$ in place of $\Re(\cot x)$
    ///   and $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::cot_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::cot_prec_round`] instead. If you know you'll be using `Nearest` for both
    /// parts, consider using [`cot`](Cot::cot) instead.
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
    /// let (z, o_re, o_im) = x.clone().cot_round(Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.005422293209+1.006853029i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.cot_round(Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.005422293209+1.006853014i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn cot_round(self, rm_re: RoundingMode, rm_im: RoundingMode) -> (Self, Ordering, Ordering) {
        let prec = square_prec_of(&self);
        cot_helper(&self, (prec, prec), (rm_re, rm_im))
    }

    /// Computes the cotangent of a [`ComplexFloat`], rounding each part of the result: the real
    /// part with `rm_re` and the imaginary part with `rm_im`. The [`ComplexFloat`] is taken by
    /// reference. Two [`Ordering`]s are also returned, indicating whether the real and imaginary
    /// parts of the rounded cotangent are less than, equal to, or greater than those of the exact
    /// cotangent. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of the parts of
    /// the input. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,m_r,m_i) = \cot x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\cot x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\cot x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re(\cot x)|\rfloor-p+1}$.
    /// - If $\Re(\cot x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\cot x)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\cot x)$ and $m_i$ in place of $\Re(\cot x)$
    ///   and $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::cot_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::cot_prec_round_ref`] instead. If you know you'll be using `Nearest` for both
    /// parts, consider using [`cot`](Cot::cot) instead.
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
    /// let (z, o_re, o_im) = x.cot_round_ref(Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.005422293209+1.006853029i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.cot_round_ref(Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.005422293209+1.006853014i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn cot_round_ref(
        &self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = square_prec_of(self);
        cot_helper(self, (prec, prec), (rm_re, rm_im))
    }

    /// Replaces a [`ComplexFloat`] with its cotangent, rounding each part of the result: the real
    /// part with `rm_re` and the imaginary part with `rm_im`. Two [`Ordering`]s are returned,
    /// indicating whether the real and imaginary parts of the rounded cotangent are less than,
    /// equal to, or greater than those of the exact cotangent. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of the parts of
    /// the input. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \cot x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\cot x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\cot x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re(\cot x)|\rfloor-p+1}$.
    /// - If $\Re(\cot x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\cot x)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\cot x)$ and $m_i$ in place of $\Re(\cot x)$
    ///   and $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::cot_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::cot_prec_round_assign`] instead. If you know you'll be using `Nearest` for
    /// both parts, consider using [`cot_assign`](CotAssign::cot_assign) instead.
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
    /// let (o_re, o_im) = x.cot_round_assign(Floor, Ceiling);
    /// assert_eq!(x.to_string(), "0.005422293209+1.006853029i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.cot_round_assign(Nearest, Nearest);
    /// assert_eq!(x.to_string(), "0.005422293209+1.006853014i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn cot_round_assign(
        &mut self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let prec = square_prec_of(self);
        let (z, o_re, o_im) = cot_helper(self, (prec, prec), (rm_re, rm_im));
        *self = z;
        (o_re, o_im)
    }
}

impl Cot for ComplexFloat {
    type Output = Self;

    /// Computes the cotangent of a [`ComplexFloat`], rounding both parts of the result to the
    /// nearest values. The [`ComplexFloat`] is taken by value.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of the parts of
    /// the input. If a part is equidistant from two [`Float`](crate::Float)s with that precision,
    /// the one with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a
    /// description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x) = \cot x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\cot x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\cot x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\cot x)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\cot x)$ in place of $\Re(\cot x)$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::cot_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::cot_round`] instead.
    /// If you want to specify the output precisions, consider using [`ComplexFloat::cot_prec`]. If
    /// you want both of these things, consider using [`ComplexFloat::cot_prec_round`].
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
    /// use malachite_base::num::trigonometric::traits::Cot;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     ComplexFloat::from_str("0.33333333-2.7182818i")
    ///         .unwrap()
    ///         .cot()
    ///         .to_string(),
    ///     "0.005422293209+1.006853014i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("1.000i").unwrap().cot().to_string(),
    ///     "-1.0i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("Infinity+1.0i")
    ///         .unwrap()
    ///         .cot()
    ///         .to_string(),
    ///     "NaN+NaN*i"
    /// );
    /// ```
    #[inline]
    fn cot(self) -> Self {
        self.cot_round(Nearest, Nearest).0
    }
}

impl Cot for &ComplexFloat {
    type Output = ComplexFloat;

    /// Computes the cotangent of a [`ComplexFloat`], rounding both parts of the result to the
    /// nearest values. The [`ComplexFloat`] is taken by reference.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of the parts of
    /// the input. If a part is equidistant from two [`Float`](crate::Float)s with that precision,
    /// the one with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a
    /// description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x) = \cot x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\cot x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\cot x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\cot x)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\cot x)$ in place of $\Re(\cot x)$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::cot_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::cot_round`] instead.
    /// If you want to specify the output precisions, consider using [`ComplexFloat::cot_prec`]. If
    /// you want both of these things, consider using [`ComplexFloat::cot_prec_round`].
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
    /// use malachite_base::num::trigonometric::traits::Cot;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("0.33333333-2.7182818i").unwrap())
    ///         .cot()
    ///         .to_string(),
    ///     "0.005422293209+1.006853014i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("1.000i").unwrap())
    ///         .cot()
    ///         .to_string(),
    ///     "-1.0i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("Infinity+1.0i").unwrap())
    ///         .cot()
    ///         .to_string(),
    ///     "NaN+NaN*i"
    /// );
    /// ```
    #[inline]
    fn cot(self) -> ComplexFloat {
        self.cot_round_ref(Nearest, Nearest).0
    }
}

impl CotAssign for ComplexFloat {
    /// Replaces a [`ComplexFloat`] with its cotangent, rounding both parts of the result to the
    /// nearest values.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of the parts of
    /// the input. If a part is equidistant from two [`Float`](crate::Float)s with that precision,
    /// the one with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a
    /// description of the `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets \cot x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\cot x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\cot x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\cot x)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\cot x)$ in place of $\Re(\cot x)$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::cot_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::cot_round_assign`]
    /// instead. If you want to specify the output precisions, consider using
    /// [`ComplexFloat::cot_prec_assign`]. If you want both of these things, consider using
    /// [`ComplexFloat::cot_prec_round_assign`].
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
    /// use malachite_base::num::trigonometric::traits::CotAssign;
    /// use malachite_float::ComplexFloat;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// x.cot_assign();
    /// assert_eq!(x.to_string(), "0.005422293209+1.006853014i");
    /// ```
    #[inline]
    fn cot_assign(&mut self) {
        self.cot_round_assign(Nearest, Nearest);
    }
}
