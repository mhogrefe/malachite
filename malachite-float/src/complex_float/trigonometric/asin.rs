// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::ComplexFloat;
use crate::complex_big_exponent_float::trigonometric::inverse_parts::InverseFunction;
use crate::complex_float::arithmetic::square::square_prec_of;
use crate::complex_float::trigonometric::inverse_parts::inverse_helper;
use core::cmp::Ordering;
use malachite_base::num::trigonometric::traits::{Asin, AsinAssign};
use malachite_base::rounding_modes::RoundingMode::{self, *};

impl ComplexFloat {
    /// Computes the inverse sine of a [`ComplexFloat`], rounding each part of the result: the real
    /// part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`.
    /// The [`ComplexFloat`] is taken by value. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded inverse sine are less than, equal to, or
    /// greater than those of the exact inverse sine. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = \arcsin x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\arcsin x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed
    ///   to be 0.
    /// - If $\Re(\arcsin x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\arcsin x)|\rfloor-p_r+1}$.
    /// - If $\Re(\arcsin x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re(\arcsin x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\arcsin x)$, $p_i$, and $m_i$ in place of
    ///   $\Re(\arcsin x)$, $p_r$, and $m_r$.
    ///
    /// Each part is rounded only once, even if $x$ is close to a branch point, or its parts have
    /// very different sizes.
    ///
    /// The result is the principal value. The real part of the result is in $[-\pi/2,\pi/2]$. The
    /// branch cuts are the real numbers whose absolute value is greater than 1. If $x$ is on one of
    /// them, the sign of its zero imaginary part determines the side: for example,
    /// $f(2\pm0.0i)=\pi/2\pm\operatorname{arcosh}(2)i$.
    ///
    /// Special cases:
    /// - $f(\pm0.0+bi)=\pm0.0+\operatorname{arsinh}(b)i$, even if $b$ is infinite or NaN
    /// - $f(a\pm0.0i)=\arcsin(a)\pm0.0i$ if $|a|\leq 1$
    /// - $f(\pm\infty+bi)=\pm\pi/2+\infty i$ if $b$ is finite or $0.0$, up to the sign of the
    ///   imaginary part, which is that of $b$
    /// - $f(a\pm\infty i)=\pm0.0\pm\infty i$ if $a$ is finite, and $\pm\pi/4\pm\infty i$ if $a$ is
    ///   infinite; the real part has the sign of $a$
    /// - $f(\pm\infty+\text{NaN}i)=\text{NaN}+\infty i$, and $f(\text{NaN}\pm\infty
    ///   i)=\text{NaN}\pm\infty i$
    /// - $f(a+bi)=\text{NaN}+\text{NaN}i$ in all other cases where $a$ or $b$ is NaN
    ///
    /// These are the special cases of `casin` in the C99 standard, which defines it as
    /// $-i\operatorname{arsinh}(ix)$.
    ///
    /// Each part may underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::asin_prec`] instead. If you want both parts to have the precision of the
    /// most precise part of the input, consider using [`ComplexFloat::asin_round`] instead. If both
    /// of these things are true, consider using [`asin`](Asin::asin) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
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
    /// let (z, o_re, o_im) = x.clone().asin_prec_round(5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.113-1.7315674i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.asin_prec_round(20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.11467052-1.75i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn asin_prec_round(
        self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        inverse_helper(
            InverseFunction::Asin,
            &self,
            (prec_re, prec_im),
            (rm_re, rm_im),
        )
    }

    /// Computes the inverse sine of a [`ComplexFloat`], rounding each part of the result: the real
    /// part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`.
    /// The [`ComplexFloat`] is taken by reference. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded inverse sine are less than, equal to, or
    /// greater than those of the exact inverse sine. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = \arcsin x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\arcsin x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed
    ///   to be 0.
    /// - If $\Re(\arcsin x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\arcsin x)|\rfloor-p_r+1}$.
    /// - If $\Re(\arcsin x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re(\arcsin x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\arcsin x)$, $p_i$, and $m_i$ in place of
    ///   $\Re(\arcsin x)$, $p_r$, and $m_r$.
    ///
    /// Each part is rounded only once, even if $x$ is close to a branch point, or its parts have
    /// very different sizes.
    ///
    /// The result is the principal value. The real part of the result is in $[-\pi/2,\pi/2]$. The
    /// branch cuts are the real numbers whose absolute value is greater than 1. If $x$ is on one of
    /// them, the sign of its zero imaginary part determines the side: for example,
    /// $f(2\pm0.0i)=\pi/2\pm\operatorname{arcosh}(2)i$.
    ///
    /// Special cases:
    /// - $f(\pm0.0+bi)=\pm0.0+\operatorname{arsinh}(b)i$, even if $b$ is infinite or NaN
    /// - $f(a\pm0.0i)=\arcsin(a)\pm0.0i$ if $|a|\leq 1$
    /// - $f(\pm\infty+bi)=\pm\pi/2+\infty i$ if $b$ is finite or $0.0$, up to the sign of the
    ///   imaginary part, which is that of $b$
    /// - $f(a\pm\infty i)=\pm0.0\pm\infty i$ if $a$ is finite, and $\pm\pi/4\pm\infty i$ if $a$ is
    ///   infinite; the real part has the sign of $a$
    /// - $f(\pm\infty+\text{NaN}i)=\text{NaN}+\infty i$, and $f(\text{NaN}\pm\infty
    ///   i)=\text{NaN}\pm\infty i$
    /// - $f(a+bi)=\text{NaN}+\text{NaN}i$ in all other cases where $a$ or $b$ is NaN
    ///
    /// These are the special cases of `casin` in the C99 standard, which defines it as
    /// $-i\operatorname{arsinh}(ix)$.
    ///
    /// Each part may underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::asin_prec_ref`] instead. If you want both parts to have the precision of the
    /// most precise part of the input, consider using [`ComplexFloat::asin_round_ref`] instead. If
    /// both of these things are true, consider using [`asin`](Asin::asin) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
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
    /// let (z, o_re, o_im) = x.asin_prec_round_ref(5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.113-1.7315674i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.asin_prec_round_ref(20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.11467052-1.75i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn asin_prec_round_ref(
        &self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        inverse_helper(
            InverseFunction::Asin,
            self,
            (prec_re, prec_im),
            (rm_re, rm_im),
        )
    }

    /// Replaces a [`ComplexFloat`] with its inverse sine, rounding each part of the result: the
    /// real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with
    /// `rm_im`. Two [`Ordering`]s are returned, indicating whether the real and imaginary parts of
    /// the rounded inverse sine are less than, equal to, or greater than those of the exact inverse
    /// sine. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \arcsin x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\arcsin x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed
    ///   to be 0.
    /// - If $\Re(\arcsin x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\arcsin x)|\rfloor-p_r+1}$.
    /// - If $\Re(\arcsin x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re(\arcsin x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\arcsin x)$, $p_i$, and $m_i$ in place of
    ///   $\Re(\arcsin x)$, $p_r$, and $m_r$.
    ///
    /// See [`ComplexFloat::asin_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::asin_prec_assign`] instead. If you want both parts to have the precision of
    /// the most precise part of the input, consider using [`ComplexFloat::asin_round_assign`]
    /// instead. If both of these things are true, consider using
    /// [`asin_assign`](AsinAssign::asin_assign) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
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
    /// let (o_re, o_im) = x.asin_prec_round_assign(5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "0.113-1.7315674i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.asin_prec_round_assign(20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "0.11467052-1.75i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn asin_prec_round_assign(
        &mut self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let (z, o_re, o_im) = inverse_helper(
            InverseFunction::Asin,
            self,
            (prec_re, prec_im),
            (rm_re, rm_im),
        );
        *self = z;
        (o_re, o_im)
    }

    /// Computes the inverse sine of a [`ComplexFloat`], rounding the real part of the result to the
    /// nearest value with `prec_re` bits, and the imaginary part to the nearest value with
    /// `prec_im` bits. The [`ComplexFloat`] is taken by value. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the rounded inverse sine are less than,
    /// equal to, or greater than those of the exact inverse sine. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part of the inverse sine is equidistant from two values with the specified precision,
    /// the one with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a
    /// description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,p_r,p_i) = \arcsin x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\arcsin x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed
    ///   to be 0.
    /// - If $\Re(\arcsin x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\arcsin x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\arcsin x)$ and $p_i$ in place of
    ///   $\Re(\arcsin x)$ and $p_r$.
    ///
    /// See [`ComplexFloat::asin_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::asin_prec_round`] instead. If you want both parts to have the precision of
    /// the most precise part of the input, consider using [`asin`](Asin::asin) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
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
    /// let (z, o_re, o_im) = x.clone().asin_prec(5, 20);
    /// assert_eq!(z.to_string(), "0.113-1.7315693i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = x.asin_prec(20, 5);
    /// assert_eq!(z.to_string(), "0.11467052-1.75i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn asin_prec(self, prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        inverse_helper(
            InverseFunction::Asin,
            &self,
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }

    /// Computes the inverse sine of a [`ComplexFloat`], rounding the real part of the result to the
    /// nearest value with `prec_re` bits, and the imaginary part to the nearest value with
    /// `prec_im` bits. The [`ComplexFloat`] is taken by reference. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded inverse sine are
    /// less than, equal to, or greater than those of the exact inverse sine. Whenever a part of the
    /// result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part of the inverse sine is equidistant from two values with the specified precision,
    /// the one with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a
    /// description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,p_r,p_i) = \arcsin x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\arcsin x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed
    ///   to be 0.
    /// - If $\Re(\arcsin x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\arcsin x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\arcsin x)$ and $p_i$ in place of
    ///   $\Re(\arcsin x)$ and $p_r$.
    ///
    /// See [`ComplexFloat::asin_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::asin_prec_round_ref`] instead. If you want both parts to have the precision
    /// of the most precise part of the input, consider using [`asin`](Asin::asin) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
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
    /// let (z, o_re, o_im) = x.asin_prec_ref(5, 20);
    /// assert_eq!(z.to_string(), "0.113-1.7315693i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = x.asin_prec_ref(20, 5);
    /// assert_eq!(z.to_string(), "0.11467052-1.75i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn asin_prec_ref(&self, prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        inverse_helper(
            InverseFunction::Asin,
            self,
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }

    /// Replaces a [`ComplexFloat`] with its inverse sine, rounding the real part of the result to
    /// the nearest value with `prec_re` bits, and the imaginary part to the nearest value with
    /// `prec_im` bits. Two [`Ordering`]s are returned, indicating whether the real and imaginary
    /// parts of the rounded inverse sine are less than, equal to, or greater than those of the
    /// exact inverse sine. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part of the inverse sine is equidistant from two values with the specified precision,
    /// the one with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a
    /// description of the `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets \arcsin x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\arcsin x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed
    ///   to be 0.
    /// - If $\Re(\arcsin x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\arcsin x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\arcsin x)$ and $p_i$ in place of
    ///   $\Re(\arcsin x)$ and $p_r$.
    ///
    /// See [`ComplexFloat::asin_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::asin_prec_round_assign`] instead. If you want both parts to have the
    /// precision of the most precise part of the input, consider using
    /// [`asin_assign`](AsinAssign::asin_assign) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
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
    /// let (o_re, o_im) = x.asin_prec_assign(5, 20);
    /// assert_eq!(x.to_string(), "0.113-1.7315693i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.asin_prec_assign(20, 5);
    /// assert_eq!(x.to_string(), "0.11467052-1.75i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn asin_prec_assign(&mut self, prec_re: u64, prec_im: u64) -> (Ordering, Ordering) {
        let (z, o_re, o_im) = inverse_helper(
            InverseFunction::Asin,
            self,
            (prec_re, prec_im),
            (Nearest, Nearest),
        );
        *self = z;
        (o_re, o_im)
    }

    /// Computes the inverse sine of a [`ComplexFloat`], rounding the real part of the result with
    /// `rm_re` and the imaginary part with `rm_im`. The [`ComplexFloat`] is taken by value. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded inverse sine are less than, equal to, or greater than those of the exact inverse
    /// sine. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the input. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,m_r,m_i) = \arcsin x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\arcsin x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed
    ///   to be 0.
    /// - If $\Re(\arcsin x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\arcsin x)|\rfloor-p+1}$.
    /// - If $\Re(\arcsin x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re(\arcsin x)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\arcsin x)$ and $m_i$ in place of
    ///   $\Re(\arcsin x)$ and $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::asin_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::asin_prec_round`] instead. If you know you'll be using `Nearest` for both
    /// parts, consider using [`asin`](Asin::asin) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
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
    /// let (z, o_re, o_im) = x.clone().asin_round(Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.1146705532-1.731568918i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.asin_round(Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.1146705542-1.731568918i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn asin_round(
        self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = square_prec_of(&self);
        inverse_helper(InverseFunction::Asin, &self, (prec, prec), (rm_re, rm_im))
    }

    /// Computes the inverse sine of a [`ComplexFloat`], rounding the real part of the result with
    /// `rm_re` and the imaginary part with `rm_im`. The [`ComplexFloat`] is taken by reference. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded inverse sine are less than, equal to, or greater than those of the exact inverse
    /// sine. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the input. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,m_r,m_i) = \arcsin x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\arcsin x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed
    ///   to be 0.
    /// - If $\Re(\arcsin x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\arcsin x)|\rfloor-p+1}$.
    /// - If $\Re(\arcsin x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re(\arcsin x)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\arcsin x)$ and $m_i$ in place of
    ///   $\Re(\arcsin x)$ and $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::asin_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::asin_prec_round_ref`] instead. If you know you'll be using `Nearest` for
    /// both parts, consider using [`asin`](Asin::asin) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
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
    /// let (z, o_re, o_im) = x.asin_round_ref(Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.1146705532-1.731568918i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.asin_round_ref(Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.1146705542-1.731568918i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn asin_round_ref(
        &self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = square_prec_of(self);
        inverse_helper(InverseFunction::Asin, self, (prec, prec), (rm_re, rm_im))
    }

    /// Replaces a [`ComplexFloat`] with its inverse sine, rounding the real part of the result with
    /// `rm_re` and the imaginary part with `rm_im`. Two [`Ordering`]s are returned, indicating
    /// whether the real and imaginary parts of the rounded inverse sine are less than, equal to, or
    /// greater than those of the exact inverse sine. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the input. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \arcsin x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\arcsin x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed
    ///   to be 0.
    /// - If $\Re(\arcsin x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\arcsin x)|\rfloor-p+1}$.
    /// - If $\Re(\arcsin x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re(\arcsin x)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\arcsin x)$ and $m_i$ in place of
    ///   $\Re(\arcsin x)$ and $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::asin_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::asin_prec_round_assign`] instead. If you know you'll be using `Nearest` for
    /// both parts, consider using [`asin_assign`](AsinAssign::asin_assign) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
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
    /// let (o_re, o_im) = x.asin_round_assign(Floor, Ceiling);
    /// assert_eq!(x.to_string(), "0.1146705532-1.731568918i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.asin_round_assign(Nearest, Nearest);
    /// assert_eq!(x.to_string(), "0.1146705542-1.731568918i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn asin_round_assign(
        &mut self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let prec = square_prec_of(self);
        let (z, o_re, o_im) =
            inverse_helper(InverseFunction::Asin, self, (prec, prec), (rm_re, rm_im));
        *self = z;
        (o_re, o_im)
    }
}

impl Asin for ComplexFloat {
    type Output = Self;

    /// Computes the inverse sine of a [`ComplexFloat`], rounding both parts of the result to the
    /// nearest value. The [`ComplexFloat`] is taken by value.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the input. If a part of the inverse sine is equidistant from two [`Float`](crate::Float)s
    /// with that precision, the one with fewer 1s in its binary expansion is chosen. See
    /// [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x) = \arcsin x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\arcsin x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed
    ///   to be 0.
    /// - If $\Re(\arcsin x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\arcsin x)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\arcsin x)$ in place of $\Re(\arcsin x)$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::asin_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::asin_round`]
    /// instead. If you want to specify the output precisions, consider using
    /// [`ComplexFloat::asin_prec`]. If you want both of these things, consider using
    /// [`ComplexFloat::asin_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::trigonometric::traits::Asin;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     ComplexFloat::from_str("0.33333333-2.7182818i")
    ///         .unwrap()
    ///         .asin()
    ///         .to_string(),
    ///     "0.1146705542-1.731568918i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("2.000").unwrap().asin().to_string(),
    ///     "2.0+1.0i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("1.000i").unwrap().asin().to_string(),
    ///     "1.0i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("Infinity+1.0i")
    ///         .unwrap()
    ///         .asin()
    ///         .to_string(),
    ///     "2.0+Infinity*i"
    /// );
    /// ```
    #[inline]
    fn asin(self) -> Self {
        self.asin_round(Nearest, Nearest).0
    }
}

impl Asin for &ComplexFloat {
    type Output = ComplexFloat;

    /// Computes the inverse sine of a [`ComplexFloat`], rounding both parts of the result to the
    /// nearest value. The [`ComplexFloat`] is taken by reference.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the input. If a part of the inverse sine is equidistant from two [`Float`](crate::Float)s
    /// with that precision, the one with fewer 1s in its binary expansion is chosen. See
    /// [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x) = \arcsin x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\arcsin x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed
    ///   to be 0.
    /// - If $\Re(\arcsin x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\arcsin x)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\arcsin x)$ in place of $\Re(\arcsin x)$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::asin_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::asin_round`]
    /// instead. If you want to specify the output precisions, consider using
    /// [`ComplexFloat::asin_prec`]. If you want both of these things, consider using
    /// [`ComplexFloat::asin_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::trigonometric::traits::Asin;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("0.33333333-2.7182818i").unwrap())
    ///         .asin()
    ///         .to_string(),
    ///     "0.1146705542-1.731568918i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("2.000").unwrap())
    ///         .asin()
    ///         .to_string(),
    ///     "2.0+1.0i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("1.000i").unwrap())
    ///         .asin()
    ///         .to_string(),
    ///     "1.0i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("Infinity+1.0i").unwrap())
    ///         .asin()
    ///         .to_string(),
    ///     "2.0+Infinity*i"
    /// );
    /// ```
    #[inline]
    fn asin(self) -> ComplexFloat {
        self.asin_round_ref(Nearest, Nearest).0
    }
}

impl AsinAssign for ComplexFloat {
    /// Replaces a [`ComplexFloat`] with its inverse sine, rounding both parts of the result to the
    /// nearest value.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the input. If a part of the inverse sine is equidistant from two [`Float`](crate::Float)s
    /// with that precision, the one with fewer 1s in its binary expansion is chosen. See
    /// [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets \arcsin x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\arcsin x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed
    ///   to be 0.
    /// - If $\Re(\arcsin x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\arcsin x)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\arcsin x)$ in place of $\Re(\arcsin x)$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::asin_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::asin_round_assign`]
    /// instead. If you want to specify the output precisions, consider using
    /// [`ComplexFloat::asin_prec_assign`]. If you want both of these things, consider using
    /// [`ComplexFloat::asin_prec_round_assign`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::trigonometric::traits::AsinAssign;
    /// use malachite_float::ComplexFloat;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// x.asin_assign();
    /// assert_eq!(x.to_string(), "0.1146705542-1.731568918i");
    /// ```
    #[inline]
    fn asin_assign(&mut self) {
        self.asin_round_assign(Nearest, Nearest);
    }
}
