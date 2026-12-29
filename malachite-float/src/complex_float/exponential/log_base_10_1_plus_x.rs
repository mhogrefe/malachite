// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::ComplexFloat;
use crate::complex_big_exponent_float::exponential::log_base::ComplexLogBase;
use crate::complex_float::arithmetic::square::square_prec_of;
use crate::complex_float::exponential::log_base_1_plus_x::log_1_plus_x_helper;
use core::cmp::Ordering;
use malachite_base::num::exponential::traits::{LogBase10Of1PlusX, LogBase10Of1PlusXAssign};
use malachite_base::rounding_modes::RoundingMode::{self, *};

impl ComplexFloat {
    /// Computes $\log_{10}(1+x)$, where $x$ is a [`ComplexFloat`], rounding each part of the
    /// result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im`
    /// bits with `rm_im`. The [`ComplexFloat`] is taken by value. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded value are less
    /// than, equal to, or greater than those of the exact value. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = \log_{10}(1+x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\log_{10}(1+x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\log_{10}(1+x))$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\log_{10}(1+x))|\rfloor-p_r+1}$.
    /// - If $\Re(\log_{10}(1+x))$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\log_{10}(1+x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\log_{10}(1+x))$, $p_i$, and $m_i$ in place
    ///   of $\Re(\log_{10}(1+x))$, $p_r$, and $m_r$.
    ///
    /// If $x=a+bi$, the result is $\log_{10}|1+x|+(\arg(1+x)/\ln 10)i$, where the argument is in
    /// $(-\pi,\pi]$: this is the principal logarithm of $1+x$ divided by $\ln 10$, and its branch
    /// cut is the part of the real axis to the left of -1. $1+x$ is not rounded first, so the
    /// result is accurate even if $x$ is close to 0 or $|1+x|$ is close to 1. Each part is rounded
    /// only once.
    ///
    /// The real part is rational if and only if $|1+x|^2$ is an integer power of 10: for example,
    /// the real part of $\log_{10}(3+i)$ is 1/2. The imaginary part is irrational unless it is
    /// zero.
    ///
    /// Special cases:
    /// - If $x$ is zero, the result is $x$
    /// - If $x$ is -1, the real part is $-\infty$
    /// - If a part of $x$ is infinite, the real part is $\infty$, even if the other part is NaN
    /// - Otherwise, if a part of $x$ is NaN, both parts are NaN
    /// - If $|1+x|=1$, and $x$ is not zero, the real part is 0.0
    /// - The imaginary part is $\arg(1+x)/\ln 10$, where the special cases of the argument are
    ///   those of [`ComplexFloat::arg_prec_round`], and $1+a$ is 0.0 if $a=-1$. In particular, if
    ///   $a<-1$ and $b$ is zero, the sign of $b$ determines whether it is $\pi/\ln 10$ or $-\pi/\ln
    ///   10$
    ///
    /// The result never overflows. Each part may underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::log_base_10_1_plus_x_prec`] instead. If you want both parts to have the
    /// precision of the most precise part of the input, consider using
    /// [`ComplexFloat::log_base_10_1_plus_x_round`] instead. If both of these things are true,
    /// consider using [`log_base_10_1_plus_x`](LogBase10Of1PlusX::log_base_10_1_plus_x) instead.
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
    /// let (z, o_re, o_im) = x
    ///     .clone()
    ///     .log_base_10_1_plus_x_prec_round(5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.469-0.48413944i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.log_base_10_1_plus_x_prec_round(20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.48110962-0.484i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn log_base_10_1_plus_x_prec_round(
        self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        log_1_plus_x_helper(
            &self,
            ComplexLogBase::Unsigned(10),
            (prec_re, prec_im),
            (rm_re, rm_im),
        )
    }

    /// Computes $\log_{10}(1+x)$, where $x$ is a [`ComplexFloat`], rounding each part of the
    /// result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im`
    /// bits with `rm_im`. The [`ComplexFloat`] is taken by reference. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded value are less
    /// than, equal to, or greater than those of the exact value. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = \log_{10}(1+x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\log_{10}(1+x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\log_{10}(1+x))$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\log_{10}(1+x))|\rfloor-p_r+1}$.
    /// - If $\Re(\log_{10}(1+x))$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\log_{10}(1+x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\log_{10}(1+x))$, $p_i$, and $m_i$ in place
    ///   of $\Re(\log_{10}(1+x))$, $p_r$, and $m_r$.
    ///
    /// If $x=a+bi$, the result is $\log_{10}|1+x|+(\arg(1+x)/\ln 10)i$, where the argument is in
    /// $(-\pi,\pi]$: this is the principal logarithm of $1+x$ divided by $\ln 10$, and its branch
    /// cut is the part of the real axis to the left of -1. $1+x$ is not rounded first, so the
    /// result is accurate even if $x$ is close to 0 or $|1+x|$ is close to 1. Each part is rounded
    /// only once.
    ///
    /// The real part is rational if and only if $|1+x|^2$ is an integer power of 10: for example,
    /// the real part of $\log_{10}(3+i)$ is 1/2. The imaginary part is irrational unless it is
    /// zero.
    ///
    /// Special cases:
    /// - If $x$ is zero, the result is $x$
    /// - If $x$ is -1, the real part is $-\infty$
    /// - If a part of $x$ is infinite, the real part is $\infty$, even if the other part is NaN
    /// - Otherwise, if a part of $x$ is NaN, both parts are NaN
    /// - If $|1+x|=1$, and $x$ is not zero, the real part is 0.0
    /// - The imaginary part is $\arg(1+x)/\ln 10$, where the special cases of the argument are
    ///   those of [`ComplexFloat::arg_prec_round`], and $1+a$ is 0.0 if $a=-1$. In particular, if
    ///   $a<-1$ and $b$ is zero, the sign of $b$ determines whether it is $\pi/\ln 10$ or $-\pi/\ln
    ///   10$
    ///
    /// The result never overflows. Each part may underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::log_base_10_1_plus_x_prec_ref`] instead. If you want both parts to have the
    /// precision of the most precise part of the input, consider using
    /// [`ComplexFloat::log_base_10_1_plus_x_round_ref`] instead. If both of these things are true,
    /// consider using [`log_base_10_1_plus_x`](LogBase10Of1PlusX::log_base_10_1_plus_x) instead.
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
    /// let (z, o_re, o_im) = x.log_base_10_1_plus_x_prec_round_ref(5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.469-0.48413944i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.log_base_10_1_plus_x_prec_round_ref(20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.48110962-0.484i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn log_base_10_1_plus_x_prec_round_ref(
        &self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        log_1_plus_x_helper(
            self,
            ComplexLogBase::Unsigned(10),
            (prec_re, prec_im),
            (rm_re, rm_im),
        )
    }

    /// Replaces a [`ComplexFloat`] $x$ with $\log_{10}(1+x)$, rounding each part of the result: the
    /// real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with
    /// `rm_im`. Two [`Ordering`]s are returned, indicating whether the real and imaginary parts of
    /// the rounded value are less than, equal to, or greater than those of the exact value.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \log_{10}(1+x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\log_{10}(1+x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\log_{10}(1+x))$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\log_{10}(1+x))|\rfloor-p_r+1}$.
    /// - If $\Re(\log_{10}(1+x))$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\log_{10}(1+x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\log_{10}(1+x))$, $p_i$, and $m_i$ in place
    ///   of $\Re(\log_{10}(1+x))$, $p_r$, and $m_r$.
    ///
    /// See [`ComplexFloat::log_base_10_1_plus_x_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::log_base_10_1_plus_x_prec_assign`] instead. If you want both parts to have
    /// the precision of the most precise part of the input, consider using
    /// [`ComplexFloat::log_base_10_1_plus_x_round_assign`] instead. If both of these things are
    /// true, consider using
    /// [`log_base_10_1_plus_x_assign`](LogBase10Of1PlusXAssign::log_base_10_1_plus_x_assign)
    /// instead.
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
    /// let (o_re, o_im) = x.log_base_10_1_plus_x_prec_round_assign(5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "0.469-0.48413944i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.log_base_10_1_plus_x_prec_round_assign(20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "0.48110962-0.484i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    pub fn log_base_10_1_plus_x_prec_round_assign(
        &mut self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) = log_1_plus_x_helper(
            self,
            ComplexLogBase::Unsigned(10),
            (prec_re, prec_im),
            (rm_re, rm_im),
        );
        (o_re, o_im)
    }

    /// Computes $\log_{10}(1+x)$, where $x$ is a [`ComplexFloat`], rounding the real part of the
    /// result to the nearest value with `prec_re` bits, and the imaginary part to the nearest value
    /// with `prec_im` bits. The [`ComplexFloat`] is taken by value. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded value are less
    /// than, equal to, or greater than those of the exact value. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,p_r,p_i) = \log_{10}(1+x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\log_{10}(1+x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\log_{10}(1+x))$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\log_{10}(1+x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\log_{10}(1+x))$ and $p_i$ in place of
    ///   $\Re(\log_{10}(1+x))$ and $p_r$.
    ///
    /// See [`ComplexFloat::log_base_10_1_plus_x_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::log_base_10_1_plus_x_prec_round`] instead. If you want both parts to have
    /// the precision of the most precise part of the input, consider using
    /// [`log_base_10_1_plus_x`](LogBase10Of1PlusX::log_base_10_1_plus_x) instead.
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
    /// let (z, o_re, o_im) = x.clone().log_base_10_1_plus_x_prec(5, 20);
    /// assert_eq!(z.to_string(), "0.484-0.48413944i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.log_base_10_1_plus_x_prec(20, 5);
    /// assert_eq!(z.to_string(), "0.48110962-0.484i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn log_base_10_1_plus_x_prec(
        self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        log_1_plus_x_helper(
            &self,
            ComplexLogBase::Unsigned(10),
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }

    /// Computes $\log_{10}(1+x)$, where $x$ is a [`ComplexFloat`], rounding the real part of the
    /// result to the nearest value with `prec_re` bits, and the imaginary part to the nearest value
    /// with `prec_im` bits. The [`ComplexFloat`] is taken by reference. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded value are less
    /// than, equal to, or greater than those of the exact value. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,p_r,p_i) = \log_{10}(1+x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\log_{10}(1+x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\log_{10}(1+x))$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\log_{10}(1+x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\log_{10}(1+x))$ and $p_i$ in place of
    ///   $\Re(\log_{10}(1+x))$ and $p_r$.
    ///
    /// See [`ComplexFloat::log_base_10_1_plus_x_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::log_base_10_1_plus_x_prec_round_ref`] instead. If you want both parts to
    /// have the precision of the most precise part of the input, consider using
    /// [`log_base_10_1_plus_x`](LogBase10Of1PlusX::log_base_10_1_plus_x) instead.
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
    /// let (z, o_re, o_im) = x.log_base_10_1_plus_x_prec_ref(5, 20);
    /// assert_eq!(z.to_string(), "0.484-0.48413944i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.log_base_10_1_plus_x_prec_ref(20, 5);
    /// assert_eq!(z.to_string(), "0.48110962-0.484i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn log_base_10_1_plus_x_prec_ref(
        &self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        log_1_plus_x_helper(
            self,
            ComplexLogBase::Unsigned(10),
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }

    /// Replaces a [`ComplexFloat`] $x$ with $\log_{10}(1+x)$, rounding the real part of the result
    /// to the nearest value with `prec_re` bits, and the imaginary part to the nearest value with
    /// `prec_im` bits. Two [`Ordering`]s are returned, indicating whether the real and imaginary
    /// parts of the rounded value are less than, equal to, or greater than those of the exact
    /// value. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// x \gets \log_{10}(1+x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\log_{10}(1+x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\log_{10}(1+x))$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\log_{10}(1+x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\log_{10}(1+x))$ and $p_i$ in place of
    ///   $\Re(\log_{10}(1+x))$ and $p_r$.
    ///
    /// See [`ComplexFloat::log_base_10_1_plus_x_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::log_base_10_1_plus_x_prec_round_assign`] instead. If you want both parts to
    /// have the precision of the most precise part of the input, consider using
    /// [`log_base_10_1_plus_x_assign`](LogBase10Of1PlusXAssign::log_base_10_1_plus_x_assign)
    /// instead.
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
    /// let (o_re, o_im) = x.log_base_10_1_plus_x_prec_assign(5, 20);
    /// assert_eq!(x.to_string(), "0.484-0.48413944i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.log_base_10_1_plus_x_prec_assign(20, 5);
    /// assert_eq!(x.to_string(), "0.48110962-0.484i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    pub fn log_base_10_1_plus_x_prec_assign(
        &mut self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) = log_1_plus_x_helper(
            self,
            ComplexLogBase::Unsigned(10),
            (prec_re, prec_im),
            (Nearest, Nearest),
        );
        (o_re, o_im)
    }

    /// Computes $\log_{10}(1+x)$, where $x$ is a [`ComplexFloat`], rounding the real part of the
    /// result with `rm_re` and the imaginary part with `rm_im`. The [`ComplexFloat`] is taken by
    /// value. Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts
    /// of the rounded value are less than, equal to, or greater than those of the exact value.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of the parts of
    /// the input. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,m_r,m_i) = \log_{10}(1+x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\log_{10}(1+x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\log_{10}(1+x))$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\log_{10}(1+x))|\rfloor-p_r+1}$.
    /// - If $\Re(\log_{10}(1+x))$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\log_{10}(1+x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\log_{10}(1+x))$, $p_i$, and $m_i$ in place
    ///   of $\Re(\log_{10}(1+x))$, $p_r$, and $m_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the parts of the input.
    ///
    /// See [`ComplexFloat::log_base_10_1_plus_x_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::log_base_10_1_plus_x_prec_round`] instead. If you know you'll be using
    /// `Nearest` for both parts, consider using
    /// [`log_base_10_1_plus_x`](LogBase10Of1PlusX::log_base_10_1_plus_x) instead.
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
    /// let (z, o_re, o_im) = x.clone().log_base_10_1_plus_x_round(Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.4811096750-0.4841396660i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.log_base_10_1_plus_x_round(Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.4811096787-0.4841396697i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn log_base_10_1_plus_x_round(
        self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = square_prec_of(&self);
        log_1_plus_x_helper(
            &self,
            ComplexLogBase::Unsigned(10),
            (prec, prec),
            (rm_re, rm_im),
        )
    }

    /// Computes $\log_{10}(1+x)$, where $x$ is a [`ComplexFloat`], rounding the real part of the
    /// result with `rm_re` and the imaginary part with `rm_im`. The [`ComplexFloat`] is taken by
    /// reference. Two [`Ordering`]s are also returned, indicating whether the real and imaginary
    /// parts of the rounded value are less than, equal to, or greater than those of the exact
    /// value. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of the parts of
    /// the input. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,m_r,m_i) = \log_{10}(1+x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\log_{10}(1+x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\log_{10}(1+x))$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\log_{10}(1+x))|\rfloor-p_r+1}$.
    /// - If $\Re(\log_{10}(1+x))$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\log_{10}(1+x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\log_{10}(1+x))$, $p_i$, and $m_i$ in place
    ///   of $\Re(\log_{10}(1+x))$, $p_r$, and $m_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the parts of the input.
    ///
    /// See [`ComplexFloat::log_base_10_1_plus_x_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::log_base_10_1_plus_x_prec_round_ref`] instead. If you know you'll be using
    /// `Nearest` for both parts, consider using
    /// [`log_base_10_1_plus_x`](LogBase10Of1PlusX::log_base_10_1_plus_x) instead.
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
    /// let (z, o_re, o_im) = x.log_base_10_1_plus_x_round_ref(Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.4811096750-0.4841396660i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.log_base_10_1_plus_x_round_ref(Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.4811096787-0.4841396697i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn log_base_10_1_plus_x_round_ref(
        &self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = square_prec_of(self);
        log_1_plus_x_helper(
            self,
            ComplexLogBase::Unsigned(10),
            (prec, prec),
            (rm_re, rm_im),
        )
    }

    /// Replaces a [`ComplexFloat`] $x$ with $\log_{10}(1+x)$, rounding the real part of the result
    /// with `rm_re` and the imaginary part with `rm_im`. Two [`Ordering`]s are returned, indicating
    /// whether the real and imaginary parts of the rounded value are less than, equal to, or
    /// greater than those of the exact value. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of the parts of
    /// the input. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \log_{10}(1+x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\log_{10}(1+x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\log_{10}(1+x))$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\log_{10}(1+x))|\rfloor-p_r+1}$.
    /// - If $\Re(\log_{10}(1+x))$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\log_{10}(1+x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\log_{10}(1+x))$, $p_i$, and $m_i$ in place
    ///   of $\Re(\log_{10}(1+x))$, $p_r$, and $m_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the parts of the input.
    ///
    /// See [`ComplexFloat::log_base_10_1_plus_x_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::log_base_10_1_plus_x_prec_round_assign`] instead. If you know you'll be
    /// using `Nearest` for both parts, consider using
    /// [`log_base_10_1_plus_x_assign`](LogBase10Of1PlusXAssign::log_base_10_1_plus_x_assign)
    /// instead.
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
    /// let (o_re, o_im) = x.log_base_10_1_plus_x_round_assign(Floor, Ceiling);
    /// assert_eq!(x.to_string(), "0.4811096750-0.4841396660i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.log_base_10_1_plus_x_round_assign(Nearest, Nearest);
    /// assert_eq!(x.to_string(), "0.4811096787-0.4841396697i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    pub fn log_base_10_1_plus_x_round_assign(
        &mut self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let prec = square_prec_of(self);
        let o_re;
        let o_im;
        (*self, o_re, o_im) = log_1_plus_x_helper(
            self,
            ComplexLogBase::Unsigned(10),
            (prec, prec),
            (rm_re, rm_im),
        );
        (o_re, o_im)
    }
}

impl LogBase10Of1PlusX for ComplexFloat {
    type Output = Self;

    /// Computes $\log_{10}(1+x)$, where $x$ is a [`ComplexFloat`] taken by value. Both parts of the
    /// result have the precision of the most precise part of the input, and are rounded to the
    /// nearest values of that precision.
    ///
    /// $$
    /// f(x) = \log_{10}(1+x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\log_{10}(1+x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\log_{10}(1+x))$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\log_{10}(1+x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\log_{10}(1+x))$ and $p_i$ in place of
    ///   $\Re(\log_{10}(1+x))$ and $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the parts of the input.
    ///
    /// See [`ComplexFloat::log_base_10_1_plus_x_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::log_base_10_1_plus_x_round`] instead. If you want to specify the output
    /// precisions, consider using [`ComplexFloat::log_base_10_1_plus_x_prec`]. If you want both of
    /// these things, consider using [`ComplexFloat::log_base_10_1_plus_x_prec_round`].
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
    /// use malachite_base::num::exponential::traits::LogBase10Of1PlusX;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     ComplexFloat::from_str("0.33333333-2.7182818i")
    ///         .unwrap()
    ///         .log_base_10_1_plus_x()
    ///         .to_string(),
    ///     "0.4811096787-0.4841396697i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("99.00")
    ///         .unwrap()
    ///         .log_base_10_1_plus_x()
    ///         .to_string(),
    ///     "2.000"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("1.000i")
    ///         .unwrap()
    ///         .log_base_10_1_plus_x()
    ///         .to_string(),
    ///     "0.12+0.25i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("-Infinity+2.0i")
    ///         .unwrap()
    ///         .log_base_10_1_plus_x()
    ///         .to_string(),
    ///     "Infinity+1.0i"
    /// );
    /// ```
    #[inline]
    fn log_base_10_1_plus_x(self) -> Self {
        self.log_base_10_1_plus_x_round(Nearest, Nearest).0
    }
}

impl LogBase10Of1PlusX for &ComplexFloat {
    type Output = ComplexFloat;

    /// Computes $\log_{10}(1+x)$, where $x$ is a [`ComplexFloat`] taken by reference. Both parts of
    /// the result have the precision of the most precise part of the input, and are rounded to the
    /// nearest values of that precision.
    ///
    /// $$
    /// f(x) = \log_{10}(1+x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\log_{10}(1+x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\log_{10}(1+x))$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\log_{10}(1+x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\log_{10}(1+x))$ and $p_i$ in place of
    ///   $\Re(\log_{10}(1+x))$ and $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the parts of the input.
    ///
    /// See [`ComplexFloat::log_base_10_1_plus_x_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::log_base_10_1_plus_x_round`] instead. If you want to specify the output
    /// precisions, consider using [`ComplexFloat::log_base_10_1_plus_x_prec`]. If you want both of
    /// these things, consider using [`ComplexFloat::log_base_10_1_plus_x_prec_round`].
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
    /// use malachite_base::num::exponential::traits::LogBase10Of1PlusX;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("0.33333333-2.7182818i").unwrap())
    ///         .log_base_10_1_plus_x()
    ///         .to_string(),
    ///     "0.4811096787-0.4841396697i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("99.00").unwrap())
    ///         .log_base_10_1_plus_x()
    ///         .to_string(),
    ///     "2.000"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("1.000i").unwrap())
    ///         .log_base_10_1_plus_x()
    ///         .to_string(),
    ///     "0.12+0.25i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("-Infinity+2.0i").unwrap())
    ///         .log_base_10_1_plus_x()
    ///         .to_string(),
    ///     "Infinity+1.0i"
    /// );
    /// ```
    #[inline]
    fn log_base_10_1_plus_x(self) -> ComplexFloat {
        self.log_base_10_1_plus_x_round_ref(Nearest, Nearest).0
    }
}

impl LogBase10Of1PlusXAssign for ComplexFloat {
    /// Replaces a [`ComplexFloat`] $x$ with $\log_{10}(1+x)$. Both parts of the result have the
    /// precision of the most precise part of the input, and are rounded to the nearest values of
    /// that precision.
    ///
    /// $$
    /// x \gets \log_{10}(1+x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\log_{10}(1+x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\log_{10}(1+x))$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\log_{10}(1+x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\log_{10}(1+x))$ and $p_i$ in place of
    ///   $\Re(\log_{10}(1+x))$ and $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the parts of the input.
    ///
    /// See [`ComplexFloat::log_base_10_1_plus_x_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::log_base_10_1_plus_x_round_assign`] instead. If you want to specify the
    /// output precisions, consider using [`ComplexFloat::log_base_10_1_plus_x_prec_assign`]. If you
    /// want both of these things, consider using
    /// [`ComplexFloat::log_base_10_1_plus_x_prec_round_assign`].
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
    /// use malachite_base::num::exponential::traits::LogBase10Of1PlusXAssign;
    /// use malachite_float::ComplexFloat;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// x.log_base_10_1_plus_x_assign();
    /// assert_eq!(x.to_string(), "0.4811096787-0.4841396697i");
    /// ```
    #[inline]
    fn log_base_10_1_plus_x_assign(&mut self) {
        self.log_base_10_1_plus_x_round_assign(Nearest, Nearest);
    }
}
