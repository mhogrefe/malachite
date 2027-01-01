// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::exponential::log_base_1_plus_x::*;
use core::cmp::Ordering;
use malachite_base::rounding_modes::RoundingMode::{self, *};

impl ComplexBigExponentFloat {
    /// Computes $\log_b(1+x)$, where $x$ is a [`ComplexBigExponentFloat`] and $b$ is a
    /// [`BigExponentFloat`], rounding each part of the result: the real part to `prec_re` bits with
    /// `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. The
    /// [`ComplexBigExponentFloat`] is taken by value. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the rounded value are less than, equal
    /// to, or greater than those of the exact value. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,b,p_r,p_i,m_r,m_i) = \log_b(1+x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\log_b(1+x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed
    ///   to be 0.
    /// - If $\Re(\log_b(1+x))$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\log_b(1+x))|\rfloor-p_r+1}$.
    /// - If $\Re(\log_b(1+x))$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re(\log_b(1+x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\log_b(1+x))$, $p_i$, and $m_i$ in place of
    ///   $\Re(\log_b(1+x))$, $p_r$, and $m_r$.
    ///
    /// If $x=c+di$, the result is $\log_b|1+x|+(\arg(1+x)/\ln b)i$, where the argument is in
    /// $(-\pi,\pi]$: this is the principal logarithm of $1+x$ divided by $\ln b$, and its branch
    /// cut is the part of the real axis to the left of -1. $1+x$ is not rounded first, so the
    /// result is accurate even if $x$ is close to 0 or $|1+x|$ is close to 1. Each part is rounded
    /// only once.
    ///
    /// The real part is rational if and only if $|1+x|^2$ is a rational power of $b$: for example,
    /// the real part of $\log_{10}(3+i)$ is 1/2. The imaginary part is irrational unless it is
    /// zero.
    ///
    /// If $b$ is 1, negative, or NaN, both parts of the result are NaN. If $b$ is 0 or $\infty$,
    /// both parts are zero, except that the real part is NaN if $1+x$ is zero or infinite, and a
    /// part of the result is NaN if the same part of the natural logarithm is.
    ///
    /// Special cases, if $b$ is positive, finite, and not 1:
    /// - If $x$ is -1, the real part is $-\infty$ if $b>1$, and $\infty$ if $b<1$
    /// - If a part of $x$ is infinite, the real part is $\infty$ if $b>1$, and $-\infty$ if $b<1$,
    ///   even if the other part is NaN
    /// - Otherwise, if a part of $x$ is NaN, both parts are NaN
    /// - The imaginary part is $\arg(1+x)/\ln b$, where the special cases of the argument are those
    ///   of [`ComplexBigExponentFloat::arg_prec_round`]. In particular, it is $\pi/\ln b$ if $x$ is
    ///   real and less than -1
    ///
    /// The result never overflows or underflows.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::log_base_big_exponent_float_base_1_plus_x_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of `base` and of the parts of `self`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the result cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};
    /// use std::cmp::Ordering::*;
    ///
    /// let base = BigExponentFloat::from_str("2.500").unwrap();
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x
    ///     .clone()
    ///     .log_base_big_exponent_float_base_1_plus_x_prec_round(&base, 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "1.19-1.21661i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) =
    ///     x.log_base_big_exponent_float_base_1_plus_x_prec_round(&base, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "1.209000-1.19i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn log_base_big_exponent_float_base_1_plus_x_prec_round(
        self,
        base: &BigExponentFloat,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        log_1_plus_x_float_base_helper(&self, base, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes $\log_b(1+x)$, where $x$ is a [`ComplexBigExponentFloat`] and $b$ is a
    /// [`BigExponentFloat`], rounding each part of the result: the real part to `prec_re` bits with
    /// `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. The
    /// [`ComplexBigExponentFloat`] is taken by reference. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the rounded value are less than, equal
    /// to, or greater than those of the exact value. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,b,p_r,p_i,m_r,m_i) = \log_b(1+x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\log_b(1+x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed
    ///   to be 0.
    /// - If $\Re(\log_b(1+x))$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\log_b(1+x))|\rfloor-p_r+1}$.
    /// - If $\Re(\log_b(1+x))$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re(\log_b(1+x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\log_b(1+x))$, $p_i$, and $m_i$ in place of
    ///   $\Re(\log_b(1+x))$, $p_r$, and $m_r$.
    ///
    /// If $x=c+di$, the result is $\log_b|1+x|+(\arg(1+x)/\ln b)i$, where the argument is in
    /// $(-\pi,\pi]$: this is the principal logarithm of $1+x$ divided by $\ln b$, and its branch
    /// cut is the part of the real axis to the left of -1. $1+x$ is not rounded first, so the
    /// result is accurate even if $x$ is close to 0 or $|1+x|$ is close to 1. Each part is rounded
    /// only once.
    ///
    /// The real part is rational if and only if $|1+x|^2$ is a rational power of $b$: for example,
    /// the real part of $\log_{10}(3+i)$ is 1/2. The imaginary part is irrational unless it is
    /// zero.
    ///
    /// If $b$ is 1, negative, or NaN, both parts of the result are NaN. If $b$ is 0 or $\infty$,
    /// both parts are zero, except that the real part is NaN if $1+x$ is zero or infinite, and a
    /// part of the result is NaN if the same part of the natural logarithm is.
    ///
    /// Special cases, if $b$ is positive, finite, and not 1:
    /// - If $x$ is -1, the real part is $-\infty$ if $b>1$, and $\infty$ if $b<1$
    /// - If a part of $x$ is infinite, the real part is $\infty$ if $b>1$, and $-\infty$ if $b<1$,
    ///   even if the other part is NaN
    /// - Otherwise, if a part of $x$ is NaN, both parts are NaN
    /// - The imaginary part is $\arg(1+x)/\ln b$, where the special cases of the argument are those
    ///   of [`ComplexBigExponentFloat::arg_prec_round`]. In particular, it is $\pi/\ln b$ if $x$ is
    ///   real and less than -1
    ///
    /// The result never overflows or underflows.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::log_base_big_exponent_float_base_1_plus_x_prec_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of `base` and of the parts of `self`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the result cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};
    /// use std::cmp::Ordering::*;
    ///
    /// let base = BigExponentFloat::from_str("2.500").unwrap();
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x
    ///     .log_base_big_exponent_float_base_1_plus_x_prec_round_ref(&base, 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "1.19-1.21661i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.log_base_big_exponent_float_base_1_plus_x_prec_round_ref(
    ///     &base, 20, 5, Nearest, Nearest,
    /// );
    /// assert_eq!(z.to_string(), "1.209000-1.19i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn log_base_big_exponent_float_base_1_plus_x_prec_round_ref(
        &self,
        base: &BigExponentFloat,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        log_1_plus_x_float_base_helper(self, base, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Replaces a [`ComplexBigExponentFloat`] $x$ with $\log_b(1+x)$, where $b$ is a
    /// [`BigExponentFloat`], rounding each part of the result: the real part to `prec_re` bits with
    /// `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. Two [`Ordering`]s are
    /// returned, indicating whether the real and imaginary parts of the rounded value are less
    /// than, equal to, or greater than those of the exact value. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \log_b(1+x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\log_b(1+x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed
    ///   to be 0.
    /// - If $\Re(\log_b(1+x))$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\log_b(1+x))|\rfloor-p_r+1}$.
    /// - If $\Re(\log_b(1+x))$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re(\log_b(1+x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\log_b(1+x))$, $p_i$, and $m_i$ in place of
    ///   $\Re(\log_b(1+x))$, $p_r$, and $m_r$.
    ///
    /// See [`ComplexBigExponentFloat::log_base_big_exponent_float_base_1_plus_x_prec_round`] for
    /// the special cases.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::log_base_big_exponent_float_base_1_plus_x_prec_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of `base` and of the parts of `self`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the result cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};
    /// use std::cmp::Ordering::*;
    ///
    /// let base = BigExponentFloat::from_str("2.500").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.log_base_big_exponent_float_base_1_plus_x_prec_round_assign(
    ///     &base, 5, 20, Floor, Ceiling,
    /// );
    /// assert_eq!(x.to_string(), "1.19-1.21661i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.log_base_big_exponent_float_base_1_plus_x_prec_round_assign(
    ///     &base, 20, 5, Nearest, Nearest,
    /// );
    /// assert_eq!(x.to_string(), "1.209000-1.19i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    pub fn log_base_big_exponent_float_base_1_plus_x_prec_round_assign(
        &mut self,
        base: &BigExponentFloat,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) =
            log_1_plus_x_float_base_helper(self, base, (prec_re, prec_im), (rm_re, rm_im));
        (o_re, o_im)
    }

    /// Computes $\log_b(1+x)$, where $x$ is a [`ComplexBigExponentFloat`] and $b$ is a
    /// [`BigExponentFloat`], rounding the real part of the result to the nearest value with
    /// `prec_re` bits, and the imaginary part to the nearest value with `prec_im` bits. The
    /// [`ComplexBigExponentFloat`] is taken by value. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the rounded value are less than, equal
    /// to, or greater than those of the exact value. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,b,p_r,p_i) = \log_b(1+x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\log_b(1+x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed
    ///   to be 0.
    /// - If $\Re(\log_b(1+x))$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\log_b(1+x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\log_b(1+x))$ and $p_i$ in place of
    ///   $\Re(\log_b(1+x))$ and $p_r$.
    ///
    /// See [`ComplexBigExponentFloat::log_base_big_exponent_float_base_1_plus_x_prec_round`] for
    /// the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::log_base_big_exponent_float_base_1_plus_x_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of `base` and of the parts of `self`.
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
    /// let base = BigExponentFloat::from_str("2.500").unwrap();
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x
    ///     .clone()
    ///     .log_base_big_exponent_float_base_1_plus_x_prec(&base, 5, 20);
    /// assert_eq!(z.to_string(), "1.19-1.21661i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.log_base_big_exponent_float_base_1_plus_x_prec(&base, 20, 5);
    /// assert_eq!(z.to_string(), "1.209000-1.19i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn log_base_big_exponent_float_base_1_plus_x_prec(
        self,
        base: &BigExponentFloat,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        log_1_plus_x_float_base_helper(&self, base, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes $\log_b(1+x)$, where $x$ is a [`ComplexBigExponentFloat`] and $b$ is a
    /// [`BigExponentFloat`], rounding the real part of the result to the nearest value with
    /// `prec_re` bits, and the imaginary part to the nearest value with `prec_im` bits. The
    /// [`ComplexBigExponentFloat`] is taken by reference. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the rounded value are less than, equal
    /// to, or greater than those of the exact value. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,b,p_r,p_i) = \log_b(1+x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\log_b(1+x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed
    ///   to be 0.
    /// - If $\Re(\log_b(1+x))$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\log_b(1+x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\log_b(1+x))$ and $p_i$ in place of
    ///   $\Re(\log_b(1+x))$ and $p_r$.
    ///
    /// See [`ComplexBigExponentFloat::log_base_big_exponent_float_base_1_plus_x_prec_round`] for
    /// the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::log_base_big_exponent_float_base_1_plus_x_prec_round_ref`]
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of `base` and of the parts of `self`.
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
    /// let base = BigExponentFloat::from_str("2.500").unwrap();
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.log_base_big_exponent_float_base_1_plus_x_prec_ref(&base, 5, 20);
    /// assert_eq!(z.to_string(), "1.19-1.21661i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.log_base_big_exponent_float_base_1_plus_x_prec_ref(&base, 20, 5);
    /// assert_eq!(z.to_string(), "1.209000-1.19i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn log_base_big_exponent_float_base_1_plus_x_prec_ref(
        &self,
        base: &BigExponentFloat,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        log_1_plus_x_float_base_helper(self, base, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Replaces a [`ComplexBigExponentFloat`] $x$ with $\log_b(1+x)$, where $b$ is a
    /// [`BigExponentFloat`], rounding the real part of the result to the nearest value with
    /// `prec_re` bits, and the imaginary part to the nearest value with `prec_im` bits. Two
    /// [`Ordering`]s are returned, indicating whether the real and imaginary parts of the rounded
    /// value are less than, equal to, or greater than those of the exact value. Whenever a part of
    /// the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// x \gets \log_b(1+x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\log_b(1+x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed
    ///   to be 0.
    /// - If $\Re(\log_b(1+x))$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\log_b(1+x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\log_b(1+x))$ and $p_i$ in place of
    ///   $\Re(\log_b(1+x))$ and $p_r$.
    ///
    /// See [`ComplexBigExponentFloat::log_base_big_exponent_float_base_1_plus_x_prec_round`] for
    /// the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::log_base_big_exponent_float_base_1_plus_x_prec_round_assign`]
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of `base` and of the parts of `self`.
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
    /// let base = BigExponentFloat::from_str("2.500").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.log_base_big_exponent_float_base_1_plus_x_prec_assign(&base, 5, 20);
    /// assert_eq!(x.to_string(), "1.19-1.21661i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.log_base_big_exponent_float_base_1_plus_x_prec_assign(&base, 20, 5);
    /// assert_eq!(x.to_string(), "1.209000-1.19i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    pub fn log_base_big_exponent_float_base_1_plus_x_prec_assign(
        &mut self,
        base: &BigExponentFloat,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) =
            log_1_plus_x_float_base_helper(self, base, (prec_re, prec_im), (Nearest, Nearest));
        (o_re, o_im)
    }
}
