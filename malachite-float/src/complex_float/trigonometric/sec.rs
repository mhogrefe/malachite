// Copyright © 2026 Mikhail Hogrefe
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
use malachite_base::num::trigonometric::traits::{Sec, SecAssign};
use malachite_base::rounding_modes::RoundingMode::{self, *};

fn sec_helper(
    x: &ComplexFloat,
    (prec_re, prec_im): (u64, u64),
    (rm_re, rm_im): (RoundingMode, RoundingMode),
) -> (ComplexFloat, Ordering, Ordering) {
    let [(real, o_re), (imaginary, o_im)] = reciprocal_parts(
        ReciprocalFunction::Sec,
        &x.imaginary,
        &x.real,
        [prec_re, prec_im],
        [rm_re, rm_im],
    );
    (ComplexFloat { real, imaginary }, o_re, o_im)
}

impl ComplexFloat {
    /// Computes the secant of a [`ComplexFloat`], rounding each part of the result: the real part
    /// to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. The
    /// [`ComplexFloat`] is taken by value. Two [`Ordering`]s are also returned, indicating whether
    /// the real and imaginary parts of the rounded secant are less than, equal to, or greater than
    /// those of the exact secant. Whenever a part of the result is NaN, its [`Ordering`] is
    /// `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = \sec x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\sec x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\sec x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re(\sec x)|\rfloor-p_r+1}$.
    /// - If $\Re(\sec x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\sec x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\sec x)$, $p_i$, and $m_i$ in place of
    ///   $\Re(\sec x)$, $p_r$, and $m_r$.
    ///
    /// If $x=a+bi$, the secant is $(\cos(a)\cosh b+\sin(a)\sinh(b)i)/(\cos^2 a+\sinh^2 b)$. Each
    /// part is rounded only once.
    ///
    /// Special cases:
    /// - $f(\pm0.0+bi)=\operatorname{sech}(b)+0.0i$, up to the sign of the zero, even if $b$ is
    ///   infinite or NaN
    /// - $f(a\pm0.0i)=\text{NaN}+0.0i$, up to the sign of the zero, if $a$ is infinite or NaN
    /// - $f(a\pm\infty i)=0.0+0.0i$, up to the signs of the zeros, for all $a$, even if it is
    ///   infinite or NaN
    /// - $f(a+bi)=\text{NaN}+\text{NaN}i$ in all other cases where $a$ or $b$ is infinite or NaN
    ///
    /// A zero real part has the sign of $\cos a$, and a zero imaginary part that of $b\sin a$,
    /// where NaN and the cosine of an infinity count as positive before any negation, and
    /// $\sin(\pm\infty)$ counts as $\pm1$.
    ///
    /// The C standard does not define this function. The special cases are those of $1/\cos x$,
    /// except that a part that must be zero is never NaN.
    ///
    /// Each part may overflow or underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::sec_prec`] instead. If you want both parts to have the precision of the most
    /// precise part of the input, consider using [`ComplexFloat::sec_round`] instead. If both of
    /// these things are true, consider using [`sec`](Sec::sec) instead.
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
    /// let (z, o_re, o_im) = x.clone().sec_prec_round(5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.121-0.042700768i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.sec_prec_round(20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.12440097-0.0430i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn sec_prec_round(
        self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        sec_helper(&self, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes the secant of a [`ComplexFloat`], rounding each part of the result: the real part
    /// to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. The
    /// [`ComplexFloat`] is taken by reference. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded secant are less than, equal to, or
    /// greater than those of the exact secant. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = \sec x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\sec x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\sec x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re(\sec x)|\rfloor-p_r+1}$.
    /// - If $\Re(\sec x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\sec x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\sec x)$, $p_i$, and $m_i$ in place of
    ///   $\Re(\sec x)$, $p_r$, and $m_r$.
    ///
    /// If $x=a+bi$, the secant is $(\cos(a)\cosh b+\sin(a)\sinh(b)i)/(\cos^2 a+\sinh^2 b)$. Each
    /// part is rounded only once.
    ///
    /// Special cases:
    /// - $f(\pm0.0+bi)=\operatorname{sech}(b)+0.0i$, up to the sign of the zero, even if $b$ is
    ///   infinite or NaN
    /// - $f(a\pm0.0i)=\text{NaN}+0.0i$, up to the sign of the zero, if $a$ is infinite or NaN
    /// - $f(a\pm\infty i)=0.0+0.0i$, up to the signs of the zeros, for all $a$, even if it is
    ///   infinite or NaN
    /// - $f(a+bi)=\text{NaN}+\text{NaN}i$ in all other cases where $a$ or $b$ is infinite or NaN
    ///
    /// A zero real part has the sign of $\cos a$, and a zero imaginary part that of $b\sin a$,
    /// where NaN and the cosine of an infinity count as positive before any negation, and
    /// $\sin(\pm\infty)$ counts as $\pm1$.
    ///
    /// The C standard does not define this function. The special cases are those of $1/\cos x$,
    /// except that a part that must be zero is never NaN.
    ///
    /// Each part may overflow or underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::sec_prec_ref`] instead. If you want both parts to have the precision of the
    /// most precise part of the input, consider using [`ComplexFloat::sec_round_ref`] instead. If
    /// both of these things are true, consider using [`sec`](Sec::sec) instead.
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
    /// let (z, o_re, o_im) = x.sec_prec_round_ref(5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.121-0.042700768i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.sec_prec_round_ref(20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.12440097-0.0430i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn sec_prec_round_ref(
        &self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        sec_helper(self, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Replaces a [`ComplexFloat`] with its secant, rounding each part of the result: the real part
    /// to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. Two
    /// [`Ordering`]s are returned, indicating whether the real and imaginary parts of the rounded
    /// secant are less than, equal to, or greater than those of the exact secant. Whenever a part
    /// of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \sec x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\sec x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\sec x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re(\sec x)|\rfloor-p_r+1}$.
    /// - If $\Re(\sec x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\sec x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\sec x)$, $p_i$, and $m_i$ in place of
    ///   $\Re(\sec x)$, $p_r$, and $m_r$.
    ///
    /// See [`ComplexFloat::sec_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::sec_prec_assign`] instead. If you want both parts to have the precision of
    /// the most precise part of the input, consider using [`ComplexFloat::sec_round_assign`]
    /// instead. If both of these things are true, consider using
    /// [`sec_assign`](SecAssign::sec_assign) instead.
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
    /// let (o_re, o_im) = x.sec_prec_round_assign(5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "0.121-0.042700768i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.sec_prec_round_assign(20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "0.12440097-0.0430i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn sec_prec_round_assign(
        &mut self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let (z, o_re, o_im) = sec_helper(self, (prec_re, prec_im), (rm_re, rm_im));
        *self = z;
        (o_re, o_im)
    }

    /// Computes the secant of a [`ComplexFloat`], rounding each part of the result: the real part
    /// to the nearest value with `prec_re` bits, and the imaginary part to the nearest value with
    /// `prec_im` bits. The [`ComplexFloat`] is taken by value. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the rounded secant are less than, equal
    /// to, or greater than those of the exact secant. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// If a part is equidistant from two values with the specified precision, the one with fewer 1s
    /// in its binary expansion is chosen. See [`RoundingMode`] for a description of the `Nearest`
    /// rounding mode.
    ///
    /// $$
    /// f(x,p_r,p_i) = \sec x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\sec x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\sec x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\sec x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\sec x)$ and $p_i$ in place of $\Re(\sec x)$
    ///   and $p_r$.
    ///
    /// See [`ComplexFloat::sec_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::sec_prec_round`] instead. If you want both parts to have the precision of
    /// the most precise part of the input, consider using [`sec`](Sec::sec) instead.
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
    /// let (z, o_re, o_im) = x.clone().sec_prec(5, 20);
    /// assert_eq!(z.to_string(), "0.125-0.042700768i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.sec_prec(20, 5);
    /// assert_eq!(z.to_string(), "0.12440097-0.0430i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn sec_prec(self, prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        sec_helper(&self, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes the secant of a [`ComplexFloat`], rounding each part of the result: the real part
    /// to the nearest value with `prec_re` bits, and the imaginary part to the nearest value with
    /// `prec_im` bits. The [`ComplexFloat`] is taken by reference. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded secant are less
    /// than, equal to, or greater than those of the exact secant. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part is equidistant from two values with the specified precision, the one with fewer 1s
    /// in its binary expansion is chosen. See [`RoundingMode`] for a description of the `Nearest`
    /// rounding mode.
    ///
    /// $$
    /// f(x,p_r,p_i) = \sec x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\sec x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\sec x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\sec x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\sec x)$ and $p_i$ in place of $\Re(\sec x)$
    ///   and $p_r$.
    ///
    /// See [`ComplexFloat::sec_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::sec_prec_round_ref`] instead. If you want both parts to have the precision
    /// of the most precise part of the input, consider using [`sec`](Sec::sec) instead.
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
    /// let (z, o_re, o_im) = x.sec_prec_ref(5, 20);
    /// assert_eq!(z.to_string(), "0.125-0.042700768i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.sec_prec_ref(20, 5);
    /// assert_eq!(z.to_string(), "0.12440097-0.0430i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn sec_prec_ref(&self, prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        sec_helper(self, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Replaces a [`ComplexFloat`] with its secant, rounding each part of the result: the real part
    /// to the nearest value with `prec_re` bits, and the imaginary part to the nearest value with
    /// `prec_im` bits. Two [`Ordering`]s are returned, indicating whether the real and imaginary
    /// parts of the rounded secant are less than, equal to, or greater than those of the exact
    /// secant. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part is equidistant from two values with the specified precision, the one with fewer 1s
    /// in its binary expansion is chosen. See [`RoundingMode`] for a description of the `Nearest`
    /// rounding mode.
    ///
    /// $$
    /// x \gets \sec x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\sec x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\sec x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\sec x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\sec x)$ and $p_i$ in place of $\Re(\sec x)$
    ///   and $p_r$.
    ///
    /// See [`ComplexFloat::sec_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::sec_prec_round_assign`] instead. If you want both parts to have the
    /// precision of the most precise part of the input, consider using
    /// [`sec_assign`](SecAssign::sec_assign) instead.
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
    /// let (o_re, o_im) = x.sec_prec_assign(5, 20);
    /// assert_eq!(x.to_string(), "0.125-0.042700768i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.sec_prec_assign(20, 5);
    /// assert_eq!(x.to_string(), "0.12440097-0.0430i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn sec_prec_assign(&mut self, prec_re: u64, prec_im: u64) -> (Ordering, Ordering) {
        let (z, o_re, o_im) = sec_helper(self, (prec_re, prec_im), (Nearest, Nearest));
        *self = z;
        (o_re, o_im)
    }

    /// Computes the secant of a [`ComplexFloat`], rounding each part of the result: the real part
    /// with `rm_re` and the imaginary part with `rm_im`. The [`ComplexFloat`] is taken by value.
    /// Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded secant are less than, equal to, or greater than those of the exact secant. Whenever
    /// a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of the parts of
    /// the input. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,m_r,m_i) = \sec x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\sec x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\sec x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re(\sec x)|\rfloor-p+1}$.
    /// - If $\Re(\sec x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\sec x)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\sec x)$ and $m_i$ in place of $\Re(\sec x)$
    ///   and $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::sec_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::sec_prec_round`] instead. If you know you'll be using `Nearest` for both
    /// parts, consider using [`sec`](Sec::sec) instead.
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
    /// let (z, o_re, o_im) = x.clone().sec_round(Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.1244009752-0.04270077776i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.sec_round(Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.1244009761-0.04270077823i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn sec_round(self, rm_re: RoundingMode, rm_im: RoundingMode) -> (Self, Ordering, Ordering) {
        let prec = square_prec_of(&self);
        sec_helper(&self, (prec, prec), (rm_re, rm_im))
    }

    /// Computes the secant of a [`ComplexFloat`], rounding each part of the result: the real part
    /// with `rm_re` and the imaginary part with `rm_im`. The [`ComplexFloat`] is taken by
    /// reference. Two [`Ordering`]s are also returned, indicating whether the real and imaginary
    /// parts of the rounded secant are less than, equal to, or greater than those of the exact
    /// secant. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of the parts of
    /// the input. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,m_r,m_i) = \sec x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\sec x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\sec x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re(\sec x)|\rfloor-p+1}$.
    /// - If $\Re(\sec x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\sec x)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\sec x)$ and $m_i$ in place of $\Re(\sec x)$
    ///   and $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::sec_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::sec_prec_round_ref`] instead. If you know you'll be using `Nearest` for both
    /// parts, consider using [`sec`](Sec::sec) instead.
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
    /// let (z, o_re, o_im) = x.sec_round_ref(Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.1244009752-0.04270077776i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.sec_round_ref(Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.1244009761-0.04270077823i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn sec_round_ref(
        &self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = square_prec_of(self);
        sec_helper(self, (prec, prec), (rm_re, rm_im))
    }

    /// Replaces a [`ComplexFloat`] with its secant, rounding each part of the result: the real part
    /// with `rm_re` and the imaginary part with `rm_im`. Two [`Ordering`]s are returned, indicating
    /// whether the real and imaginary parts of the rounded secant are less than, equal to, or
    /// greater than those of the exact secant. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of the parts of
    /// the input. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \sec x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\sec x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\sec x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re(\sec x)|\rfloor-p+1}$.
    /// - If $\Re(\sec x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\sec x)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\sec x)$ and $m_i$ in place of $\Re(\sec x)$
    ///   and $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::sec_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::sec_prec_round_assign`] instead. If you know you'll be using `Nearest` for
    /// both parts, consider using [`sec_assign`](SecAssign::sec_assign) instead.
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
    /// let (o_re, o_im) = x.sec_round_assign(Floor, Ceiling);
    /// assert_eq!(x.to_string(), "0.1244009752-0.04270077776i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.sec_round_assign(Nearest, Nearest);
    /// assert_eq!(x.to_string(), "0.1244009761-0.04270077823i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn sec_round_assign(
        &mut self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let prec = square_prec_of(self);
        let (z, o_re, o_im) = sec_helper(self, (prec, prec), (rm_re, rm_im));
        *self = z;
        (o_re, o_im)
    }
}

impl Sec for ComplexFloat {
    type Output = Self;

    /// Computes the secant of a [`ComplexFloat`], rounding both parts of the result to the nearest
    /// values. The [`ComplexFloat`] is taken by value.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of the parts of
    /// the input. If a part is equidistant from two [`Float`](crate::Float)s with that precision,
    /// the one with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a
    /// description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x) = \sec x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\sec x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\sec x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\sec x)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\sec x)$ in place of $\Re(\sec x)$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::sec_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::sec_round`] instead.
    /// If you want to specify the output precisions, consider using [`ComplexFloat::sec_prec`]. If
    /// you want both of these things, consider using [`ComplexFloat::sec_prec_round`].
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
    /// use malachite_base::num::trigonometric::traits::Sec;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     ComplexFloat::from_str("0.33333333-2.7182818i")
    ///         .unwrap()
    ///         .sec()
    ///         .to_string(),
    ///     "0.1244009761-0.04270077823i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("1.000i").unwrap().sec().to_string(),
    ///     "0.50"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("Infinity+1.0i")
    ///         .unwrap()
    ///         .sec()
    ///         .to_string(),
    ///     "NaN+NaN*i"
    /// );
    /// ```
    #[inline]
    fn sec(self) -> Self {
        self.sec_round(Nearest, Nearest).0
    }
}

impl Sec for &ComplexFloat {
    type Output = ComplexFloat;

    /// Computes the secant of a [`ComplexFloat`], rounding both parts of the result to the nearest
    /// values. The [`ComplexFloat`] is taken by reference.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of the parts of
    /// the input. If a part is equidistant from two [`Float`](crate::Float)s with that precision,
    /// the one with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a
    /// description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x) = \sec x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\sec x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\sec x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\sec x)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\sec x)$ in place of $\Re(\sec x)$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::sec_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::sec_round`] instead.
    /// If you want to specify the output precisions, consider using [`ComplexFloat::sec_prec`]. If
    /// you want both of these things, consider using [`ComplexFloat::sec_prec_round`].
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
    /// use malachite_base::num::trigonometric::traits::Sec;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("0.33333333-2.7182818i").unwrap())
    ///         .sec()
    ///         .to_string(),
    ///     "0.1244009761-0.04270077823i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("1.000i").unwrap())
    ///         .sec()
    ///         .to_string(),
    ///     "0.50"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("Infinity+1.0i").unwrap())
    ///         .sec()
    ///         .to_string(),
    ///     "NaN+NaN*i"
    /// );
    /// ```
    #[inline]
    fn sec(self) -> ComplexFloat {
        self.sec_round_ref(Nearest, Nearest).0
    }
}

impl SecAssign for ComplexFloat {
    /// Replaces a [`ComplexFloat`] with its secant, rounding both parts of the result to the
    /// nearest values.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of the parts of
    /// the input. If a part is equidistant from two [`Float`](crate::Float)s with that precision,
    /// the one with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a
    /// description of the `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets \sec x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\sec x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\sec x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\sec x)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\sec x)$ in place of $\Re(\sec x)$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::sec_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::sec_round_assign`]
    /// instead. If you want to specify the output precisions, consider using
    /// [`ComplexFloat::sec_prec_assign`]. If you want both of these things, consider using
    /// [`ComplexFloat::sec_prec_round_assign`].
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
    /// use malachite_base::num::trigonometric::traits::SecAssign;
    /// use malachite_float::ComplexFloat;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// x.sec_assign();
    /// assert_eq!(x.to_string(), "0.1244009761-0.04270077823i");
    /// ```
    #[inline]
    fn sec_assign(&mut self) {
        self.sec_round_assign(Nearest, Nearest);
    }
}
