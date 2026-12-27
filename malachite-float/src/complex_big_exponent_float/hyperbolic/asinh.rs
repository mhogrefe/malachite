// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::trigonometric::inverse_parts::InverseFunction::Asinh;
use crate::complex_big_exponent_float::trigonometric::inverse_parts::inverse_helper;
use core::cmp::Ordering;
use malachite_base::rounding_modes::RoundingMode::{self, *};

impl ComplexBigExponentFloat {
    /// Computes the inverse hyperbolic sine of a [`ComplexBigExponentFloat`], rounding each part of
    /// the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`. The [`ComplexBigExponentFloat`] is taken by value. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded inverse hyperbolic sine are less than, equal to, or greater than those of the exact
    /// inverse hyperbolic sine. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = \operatorname{arsinh} x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\operatorname{arsinh} x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be
    ///   ignored or assumed to be 0.
    /// - If $\Re(\operatorname{arsinh} x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\operatorname{arsinh} x)|\rfloor-p_r+1}$.
    /// - If $\Re(\operatorname{arsinh} x)$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\operatorname{arsinh} x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\operatorname{arsinh} x)$, $p_i$, and $m_i$
    ///   in place of $\Re(\operatorname{arsinh} x)$, $p_r$, and $m_r$.
    ///
    /// Each part is rounded only once, even if $x$ is close to a branch point, or its parts have
    /// very different sizes.
    ///
    /// The result is the principal value. The imaginary part of the result is in $[-\pi/2,\pi/2]$.
    /// The branch cuts are the numbers $bi$ with $|b|>1$. If $x$ is on one of them, the result is
    /// the limit from the right: for example, $f(2i)=\operatorname{arcosh}(2)+(\pi/2)i$.
    ///
    /// Special cases:
    /// - $f(a)=\operatorname{arsinh} a$, even if $a$ is infinite or NaN
    /// - $f(bi)=\arcsin(b)i$ if $|b|\leq 1$
    /// - $f(\pm\infty+bi)=\pm\infty$ if $b$ is finite
    /// - $f(a+bi)=\pm\infty\pm(\pi/2)i$ if $b$ is infinite and $a$ is finite, and
    ///   $\pm\infty\pm(\pi/4)i$ if both are infinite; the real part has the sign of $a$, and is
    ///   positive if $a=0$, and the imaginary part has the sign of $b$
    /// - $f(\pm\infty+\text{NaN}i)=\pm\infty+\text{NaN}i$, and $f(\text{NaN}\pm\infty
    ///   i)=\infty+\text{NaN}i$
    /// - $f(a+bi)=\text{NaN}+\text{NaN}i$ in all other cases where $a$ or $b$ is NaN
    ///
    /// These are the special cases of `casinh` in Annex G of the C99 standard, up to the signs of
    /// zeros.
    ///
    /// The result never overflows or underflows.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::asinh_prec`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().asinh_prec_round(5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "1.62-1.43985i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.asinh_prec_round(20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "1.666695-1.44i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn asinh_prec_round(
        self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        inverse_helper(Asinh, &self, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes the inverse hyperbolic sine of a [`ComplexBigExponentFloat`], rounding each part of
    /// the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`. The [`ComplexBigExponentFloat`] is taken by reference. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded inverse hyperbolic sine are less than, equal to, or greater than those of the exact
    /// inverse hyperbolic sine. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = \operatorname{arsinh} x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\operatorname{arsinh} x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be
    ///   ignored or assumed to be 0.
    /// - If $\Re(\operatorname{arsinh} x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\operatorname{arsinh} x)|\rfloor-p_r+1}$.
    /// - If $\Re(\operatorname{arsinh} x)$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\operatorname{arsinh} x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\operatorname{arsinh} x)$, $p_i$, and $m_i$
    ///   in place of $\Re(\operatorname{arsinh} x)$, $p_r$, and $m_r$.
    ///
    /// Each part is rounded only once, even if $x$ is close to a branch point, or its parts have
    /// very different sizes.
    ///
    /// The result is the principal value. The imaginary part of the result is in $[-\pi/2,\pi/2]$.
    /// The branch cuts are the numbers $bi$ with $|b|>1$. If $x$ is on one of them, the result is
    /// the limit from the right: for example, $f(2i)=\operatorname{arcosh}(2)+(\pi/2)i$.
    ///
    /// Special cases:
    /// - $f(a)=\operatorname{arsinh} a$, even if $a$ is infinite or NaN
    /// - $f(bi)=\arcsin(b)i$ if $|b|\leq 1$
    /// - $f(\pm\infty+bi)=\pm\infty$ if $b$ is finite
    /// - $f(a+bi)=\pm\infty\pm(\pi/2)i$ if $b$ is infinite and $a$ is finite, and
    ///   $\pm\infty\pm(\pi/4)i$ if both are infinite; the real part has the sign of $a$, and is
    ///   positive if $a=0$, and the imaginary part has the sign of $b$
    /// - $f(\pm\infty+\text{NaN}i)=\pm\infty+\text{NaN}i$, and $f(\text{NaN}\pm\infty
    ///   i)=\infty+\text{NaN}i$
    /// - $f(a+bi)=\text{NaN}+\text{NaN}i$ in all other cases where $a$ or $b$ is NaN
    ///
    /// These are the special cases of `casinh` in Annex G of the C99 standard, up to the signs of
    /// zeros.
    ///
    /// The result never overflows or underflows.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::asinh_prec_ref`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.asinh_prec_round_ref(5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "1.62-1.43985i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.asinh_prec_round_ref(20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "1.666695-1.44i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn asinh_prec_round_ref(
        &self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        inverse_helper(Asinh, self, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Replaces a [`ComplexBigExponentFloat`] with its inverse hyperbolic sine, rounding each part
    /// of the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`. Two [`Ordering`]s are returned, indicating whether the real and
    /// imaginary parts of the rounded inverse hyperbolic sine are less than, equal to, or greater
    /// than those of the exact inverse hyperbolic sine. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \operatorname{arsinh} x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\operatorname{arsinh} x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be
    ///   ignored or assumed to be 0.
    /// - If $\Re(\operatorname{arsinh} x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\operatorname{arsinh} x)|\rfloor-p_r+1}$.
    /// - If $\Re(\operatorname{arsinh} x)$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\operatorname{arsinh} x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\operatorname{arsinh} x)$, $p_i$, and $m_i$
    ///   in place of $\Re(\operatorname{arsinh} x)$, $p_r$, and $m_r$.
    ///
    /// See [`ComplexBigExponentFloat::asinh_prec_round`] for the special cases.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::asinh_prec_assign`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.asinh_prec_round_assign(5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "1.62-1.43985i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.asinh_prec_round_assign(20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "1.666695-1.44i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn asinh_prec_round_assign(
        &mut self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let (z, o_re, o_im) = inverse_helper(Asinh, self, (prec_re, prec_im), (rm_re, rm_im));
        *self = z;
        (o_re, o_im)
    }

    /// Computes the inverse hyperbolic sine of a [`ComplexBigExponentFloat`], rounding the real
    /// part of the result to the nearest value with `prec_re` bits, and the imaginary part to the
    /// nearest value with `prec_im` bits. The [`ComplexBigExponentFloat`] is taken by value. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded inverse hyperbolic sine are less than, equal to, or greater than those of the exact
    /// inverse hyperbolic sine. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part of the inverse hyperbolic sine is equidistant from two values with the specified
    /// precision, the one with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for
    /// a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,p_r,p_i) = \operatorname{arsinh} x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\operatorname{arsinh} x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be
    ///   ignored or assumed to be 0.
    /// - If $\Re(\operatorname{arsinh} x)$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\operatorname{arsinh} x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\operatorname{arsinh} x)$ and $p_i$ in place
    ///   of $\Re(\operatorname{arsinh} x)$ and $p_r$.
    ///
    /// See [`ComplexBigExponentFloat::asinh_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::asinh_prec_round`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().asinh_prec(5, 20);
    /// assert_eq!(z.to_string(), "1.69-1.4398518i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = x.asinh_prec(20, 5);
    /// assert_eq!(z.to_string(), "1.666695-1.44i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn asinh_prec(self, prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        inverse_helper(Asinh, &self, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes the inverse hyperbolic sine of a [`ComplexBigExponentFloat`], rounding the real
    /// part of the result to the nearest value with `prec_re` bits, and the imaginary part to the
    /// nearest value with `prec_im` bits. The [`ComplexBigExponentFloat`] is taken by reference.
    /// Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded inverse hyperbolic sine are less than, equal to, or greater than those of the exact
    /// inverse hyperbolic sine. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part of the inverse hyperbolic sine is equidistant from two values with the specified
    /// precision, the one with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for
    /// a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,p_r,p_i) = \operatorname{arsinh} x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\operatorname{arsinh} x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be
    ///   ignored or assumed to be 0.
    /// - If $\Re(\operatorname{arsinh} x)$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\operatorname{arsinh} x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\operatorname{arsinh} x)$ and $p_i$ in place
    ///   of $\Re(\operatorname{arsinh} x)$ and $p_r$.
    ///
    /// See [`ComplexBigExponentFloat::asinh_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::asinh_prec_round_ref`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.asinh_prec_ref(5, 20);
    /// assert_eq!(z.to_string(), "1.69-1.4398518i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = x.asinh_prec_ref(20, 5);
    /// assert_eq!(z.to_string(), "1.666695-1.44i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn asinh_prec_ref(&self, prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        inverse_helper(Asinh, self, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Replaces a [`ComplexBigExponentFloat`] with its inverse hyperbolic sine, rounding the real
    /// part of the result to the nearest value with `prec_re` bits, and the imaginary part to the
    /// nearest value with `prec_im` bits. Two [`Ordering`]s are returned, indicating whether the
    /// real and imaginary parts of the rounded inverse hyperbolic sine are less than, equal to, or
    /// greater than those of the exact inverse hyperbolic sine. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part of the inverse hyperbolic sine is equidistant from two values with the specified
    /// precision, the one with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for
    /// a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets \operatorname{arsinh} x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\operatorname{arsinh} x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be
    ///   ignored or assumed to be 0.
    /// - If $\Re(\operatorname{arsinh} x)$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\operatorname{arsinh} x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\operatorname{arsinh} x)$ and $p_i$ in place
    ///   of $\Re(\operatorname{arsinh} x)$ and $p_r$.
    ///
    /// See [`ComplexBigExponentFloat::asinh_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::asinh_prec_round_assign`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.asinh_prec_assign(5, 20);
    /// assert_eq!(x.to_string(), "1.69-1.4398518i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.asinh_prec_assign(20, 5);
    /// assert_eq!(x.to_string(), "1.666695-1.44i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn asinh_prec_assign(&mut self, prec_re: u64, prec_im: u64) -> (Ordering, Ordering) {
        let (z, o_re, o_im) = inverse_helper(Asinh, self, (prec_re, prec_im), (Nearest, Nearest));
        *self = z;
        (o_re, o_im)
    }
}
