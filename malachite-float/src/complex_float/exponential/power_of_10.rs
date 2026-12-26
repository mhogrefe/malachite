// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::ComplexFloat;
use crate::complex_big_exponent_float::exponential::power_of_2_of_complex_big_exponent_float::*;
use crate::complex_float::arithmetic::square::square_prec_of;
use crate::complex_float::exponential::power_of_2_of_complex_float::power_helper;
use core::cmp::Ordering;
use malachite_base::num::exponential::traits::{PowerOf10, PowerOf10Assign};
use malachite_base::rounding_modes::RoundingMode::{self, *};

impl ComplexFloat {
    /// Computes $10^x$, where $x$ is a [`ComplexFloat`], rounding each part of the result: the real
    /// part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`.
    /// The [`ComplexFloat`] is taken by value. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded power are less than, equal to, or
    /// greater than those of the exact power. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = 10^x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(10^x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(10^x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(10^x)|\rfloor-p_r+1}$.
    /// - If $\Re(10^x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(10^x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(10^x)$, $p_i$, and $m_i$ in place of
    ///   $\Re(10^x)$, $p_r$, and $m_r$.
    ///
    /// If $x=a+bi$, the power is $10^a\cos(b\ln 10)+10^a\sin(b\ln 10)i$. Each part is rounded only
    /// once.
    ///
    /// Special cases:
    /// - $f(a\pm0.0i)=10^a\pm0.0i$, even if $a$ is NaN
    /// - $f(-\infty+bi)=\pm0.0\pm0.0i$ and $f(\infty+bi)=\pm\infty\pm\infty i$ if $b$ is finite and
    ///   nonzero, with the signs of $\cos(b\ln 10)$ and $\sin(b\ln 10)$
    /// - $f(-\infty+bi)=0.0+0.0i$ and $f(\infty+bi)=\infty+\text{NaN}i$ if $b$ is NaN or infinite
    /// - $f(a+bi)=\text{NaN}+\text{NaN}i$ in all other cases where $a$ or $b$ is NaN, or $b$ is
    ///   infinite
    ///
    /// These are analogous to the special cases of `cexp` in Annex G of the C99 standard.
    ///
    /// Each part may overflow or underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::power_of_10_of_complex_float_prec`] instead. If you want both parts to have
    /// the precision of the most precise part of the input, consider using
    /// [`ComplexFloat::power_of_10_of_complex_float_round`] instead. If both of these things are
    /// true, consider using [`power_of_10`](PowerOf10::power_of_10) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `pow`, and $e$ is the maximum of the
    /// exponents of the parts of `pow` (0 if they are negative).
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the power cannot be represented exactly with the given precision.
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
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::power_of_10_of_complex_float_prec_round(x.clone(), 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "2.12+0.051938713i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::power_of_10_of_complex_float_prec_round(x, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "2.1538086+0.0527i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn power_of_10_of_complex_float_prec_round(
        pow: Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        power_helper(PowerBase::Ten, &pow, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes $10^x$, where $x$ is a [`ComplexFloat`], rounding each part of the result: the real
    /// part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`.
    /// The [`ComplexFloat`] is taken by reference. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded power are less than, equal to, or
    /// greater than those of the exact power. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = 10^x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(10^x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(10^x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(10^x)|\rfloor-p_r+1}$.
    /// - If $\Re(10^x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(10^x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(10^x)$, $p_i$, and $m_i$ in place of
    ///   $\Re(10^x)$, $p_r$, and $m_r$.
    ///
    /// If $x=a+bi$, the power is $10^a\cos(b\ln 10)+10^a\sin(b\ln 10)i$. Each part is rounded only
    /// once.
    ///
    /// Special cases:
    /// - $f(a\pm0.0i)=10^a\pm0.0i$, even if $a$ is NaN
    /// - $f(-\infty+bi)=\pm0.0\pm0.0i$ and $f(\infty+bi)=\pm\infty\pm\infty i$ if $b$ is finite and
    ///   nonzero, with the signs of $\cos(b\ln 10)$ and $\sin(b\ln 10)$
    /// - $f(-\infty+bi)=0.0+0.0i$ and $f(\infty+bi)=\infty+\text{NaN}i$ if $b$ is NaN or infinite
    /// - $f(a+bi)=\text{NaN}+\text{NaN}i$ in all other cases where $a$ or $b$ is NaN, or $b$ is
    ///   infinite
    ///
    /// These are analogous to the special cases of `cexp` in Annex G of the C99 standard.
    ///
    /// Each part may overflow or underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::power_of_10_of_complex_float_prec_ref`] instead. If you want both parts to
    /// have the precision of the most precise part of the input, consider using
    /// [`ComplexFloat::power_of_10_of_complex_float_round_ref`] instead. If both of these things
    /// are true, consider using [`power_of_10`](PowerOf10::power_of_10) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `pow`, and $e$ is the maximum of the
    /// exponents of the parts of `pow` (0 if they are negative).
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the power cannot be represented exactly with the given precision.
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
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::power_of_10_of_complex_float_prec_round_ref(&x, 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "2.12+0.051938713i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::power_of_10_of_complex_float_prec_round_ref(&x, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "2.1538086+0.0527i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn power_of_10_of_complex_float_prec_round_ref(
        pow: &Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        power_helper(PowerBase::Ten, pow, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Replaces a [`ComplexFloat`] $x$ with $10^x$, rounding each part of the result: the real part
    /// to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. Two
    /// [`Ordering`]s are returned, indicating whether the real and imaginary parts of the rounded
    /// power are less than, equal to, or greater than those of the exact power. Whenever a part of
    /// the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets 10^x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(10^x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(10^x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(10^x)|\rfloor-p_r+1}$.
    /// - If $\Re(10^x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(10^x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(10^x)$, $p_i$, and $m_i$ in place of
    ///   $\Re(10^x)$, $p_r$, and $m_r$.
    ///
    /// See [`ComplexFloat::power_of_10_of_complex_float_prec_round`] for the special cases,
    /// overflow, and underflow.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::power_of_10_of_complex_float_prec_assign`] instead. If you want both parts
    /// to have the precision of the most precise part of the input, consider using
    /// [`ComplexFloat::power_of_10_of_complex_float_round_assign`] instead. If both of these things
    /// are true, consider using [`power_of_10_assign`](PowerOf10Assign::power_of_10_assign)
    /// instead.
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
    /// corresponding part of the power cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.power_of_10_of_complex_float_prec_round_assign(5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "2.12+0.051938713i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) =
    ///     x.power_of_10_of_complex_float_prec_round_assign(20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "2.1538086+0.0527i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    pub fn power_of_10_of_complex_float_prec_round_assign(
        &mut self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) =
            power_helper(PowerBase::Ten, self, (prec_re, prec_im), (rm_re, rm_im));
        (o_re, o_im)
    }

    /// Computes $10^x$, where $x$ is a [`ComplexFloat`], rounding the real part of the result to
    /// the nearest value with `prec_re` bits, and the imaginary part to the nearest value with
    /// `prec_im` bits. The [`ComplexFloat`] is taken by value. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the rounded power are less than, equal
    /// to, or greater than those of the exact power. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,p_r,p_i) = 10^x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(10^x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(10^x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(10^x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(10^x)$ and $p_i$ in place of $\Re(10^x)$ and
    ///   $p_r$.
    ///
    /// See [`ComplexFloat::power_of_10_of_complex_float_prec_round`] for the special cases,
    /// overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::power_of_10_of_complex_float_prec_round`] instead. If you want both parts to
    /// have the precision of the most precise part of the input, consider using
    /// [`power_of_10`](PowerOf10::power_of_10) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `pow`, and $e$ is the maximum of the
    /// exponents of the parts of `pow` (0 if they are negative).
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
    /// let (z, o_re, o_im) = ComplexFloat::power_of_10_of_complex_float_prec(x.clone(), 5, 20);
    /// assert_eq!(z.to_string(), "2.12+0.051938713i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::power_of_10_of_complex_float_prec(x, 20, 5);
    /// assert_eq!(z.to_string(), "2.1538086+0.0527i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn power_of_10_of_complex_float_prec(
        pow: Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        power_helper(PowerBase::Ten, &pow, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes $10^x$, where $x$ is a [`ComplexFloat`], rounding the real part of the result to
    /// the nearest value with `prec_re` bits, and the imaginary part to the nearest value with
    /// `prec_im` bits. The [`ComplexFloat`] is taken by reference. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded power are less
    /// than, equal to, or greater than those of the exact power. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,p_r,p_i) = 10^x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(10^x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(10^x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(10^x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(10^x)$ and $p_i$ in place of $\Re(10^x)$ and
    ///   $p_r$.
    ///
    /// See [`ComplexFloat::power_of_10_of_complex_float_prec_round`] for the special cases,
    /// overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::power_of_10_of_complex_float_prec_round_ref`] instead. If you want both
    /// parts to have the precision of the most precise part of the input, consider using
    /// [`power_of_10`](PowerOf10::power_of_10) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `pow`, and $e$ is the maximum of the
    /// exponents of the parts of `pow` (0 if they are negative).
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
    /// let (z, o_re, o_im) = ComplexFloat::power_of_10_of_complex_float_prec_ref(&x, 5, 20);
    /// assert_eq!(z.to_string(), "2.12+0.051938713i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::power_of_10_of_complex_float_prec_ref(&x, 20, 5);
    /// assert_eq!(z.to_string(), "2.1538086+0.0527i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn power_of_10_of_complex_float_prec_ref(
        pow: &Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        power_helper(PowerBase::Ten, pow, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Replaces a [`ComplexFloat`] $x$ with $10^x$, rounding the real part of the result to the
    /// nearest value with `prec_re` bits, and the imaginary part to the nearest value with
    /// `prec_im` bits. Two [`Ordering`]s are returned, indicating whether the real and imaginary
    /// parts of the rounded power are less than, equal to, or greater than those of the exact
    /// power. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// x \gets 10^x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(10^x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(10^x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(10^x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(10^x)$ and $p_i$ in place of $\Re(10^x)$ and
    ///   $p_r$.
    ///
    /// See [`ComplexFloat::power_of_10_of_complex_float_prec_round`] for the special cases,
    /// overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::power_of_10_of_complex_float_prec_round_assign`] instead. If you want both
    /// parts to have the precision of the most precise part of the input, consider using
    /// [`power_of_10_assign`](PowerOf10Assign::power_of_10_assign) instead.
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
    /// let (o_re, o_im) = x.power_of_10_of_complex_float_prec_assign(5, 20);
    /// assert_eq!(x.to_string(), "2.12+0.051938713i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.power_of_10_of_complex_float_prec_assign(20, 5);
    /// assert_eq!(x.to_string(), "2.1538086+0.0527i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    pub fn power_of_10_of_complex_float_prec_assign(
        &mut self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) =
            power_helper(PowerBase::Ten, self, (prec_re, prec_im), (Nearest, Nearest));
        (o_re, o_im)
    }

    /// Computes $10^x$, where $x$ is a [`ComplexFloat`], rounding the real part of the result with
    /// `rm_re` and the imaginary part with `rm_im`. The [`ComplexFloat`] is taken by value. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded power are less than, equal to, or greater than those of the exact power. Whenever a
    /// part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of the parts of
    /// the input. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,m_r,m_i) = 10^x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(10^x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(10^x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(10^x)|\rfloor-p_r+1}$.
    /// - If $\Re(10^x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(10^x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(10^x)$, $p_i$, and $m_i$ in place of
    ///   $\Re(10^x)$, $p_r$, and $m_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the parts of the input.
    ///
    /// See [`ComplexFloat::power_of_10_of_complex_float_prec_round`] for the special cases,
    /// overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::power_of_10_of_complex_float_prec_round`] instead. If you know you'll be
    /// using `Nearest` for both parts, consider using [`power_of_10`](PowerOf10::power_of_10)
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `pow`, and $e$ is the maximum of the exponents of the parts
    /// of `pow` (0 if they are negative).
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the power cannot be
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
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::power_of_10_of_complex_float_round(x.clone(), Floor, Ceiling);
    /// assert_eq!(z.to_string(), "2.153808504+0.05193869630i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::power_of_10_of_complex_float_round(x, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "2.153808504+0.05193869583i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn power_of_10_of_complex_float_round(
        pow: Self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = square_prec_of(&pow);
        power_helper(PowerBase::Ten, &pow, (prec, prec), (rm_re, rm_im))
    }

    /// Computes $10^x$, where $x$ is a [`ComplexFloat`], rounding the real part of the result with
    /// `rm_re` and the imaginary part with `rm_im`. The [`ComplexFloat`] is taken by reference. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded power are less than, equal to, or greater than those of the exact power. Whenever a
    /// part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of the parts of
    /// the input. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,m_r,m_i) = 10^x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(10^x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(10^x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(10^x)|\rfloor-p_r+1}$.
    /// - If $\Re(10^x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(10^x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(10^x)$, $p_i$, and $m_i$ in place of
    ///   $\Re(10^x)$, $p_r$, and $m_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the parts of the input.
    ///
    /// See [`ComplexFloat::power_of_10_of_complex_float_prec_round`] for the special cases,
    /// overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::power_of_10_of_complex_float_prec_round_ref`] instead. If you know you'll be
    /// using `Nearest` for both parts, consider using [`power_of_10`](PowerOf10::power_of_10)
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `pow`, and $e$ is the maximum of the exponents of the parts
    /// of `pow` (0 if they are negative).
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the power cannot be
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
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::power_of_10_of_complex_float_round_ref(&x, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "2.153808504+0.05193869630i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::power_of_10_of_complex_float_round_ref(&x, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "2.153808504+0.05193869583i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn power_of_10_of_complex_float_round_ref(
        pow: &Self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = square_prec_of(pow);
        power_helper(PowerBase::Ten, pow, (prec, prec), (rm_re, rm_im))
    }

    /// Replaces a [`ComplexFloat`] $x$ with $10^x$, rounding the real part of the result with
    /// `rm_re` and the imaginary part with `rm_im`. Two [`Ordering`]s are returned, indicating
    /// whether the real and imaginary parts of the rounded power are less than, equal to, or
    /// greater than those of the exact power. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of the parts of
    /// the input. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets 10^x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(10^x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(10^x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(10^x)|\rfloor-p_r+1}$.
    /// - If $\Re(10^x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(10^x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(10^x)$, $p_i$, and $m_i$ in place of
    ///   $\Re(10^x)$, $p_r$, and $m_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the parts of the input.
    ///
    /// See [`ComplexFloat::power_of_10_of_complex_float_prec_round`] for the special cases,
    /// overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::power_of_10_of_complex_float_prec_round_assign`] instead. If you know you'll
    /// be using `Nearest` for both parts, consider using
    /// [`power_of_10_assign`](PowerOf10Assign::power_of_10_assign) instead.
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
    /// Panics if a rounding mode is `Exact` but the corresponding part of the power cannot be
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
    /// let (o_re, o_im) = x.power_of_10_of_complex_float_round_assign(Floor, Ceiling);
    /// assert_eq!(x.to_string(), "2.153808504+0.05193869630i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.power_of_10_of_complex_float_round_assign(Nearest, Nearest);
    /// assert_eq!(x.to_string(), "2.153808504+0.05193869583i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    pub fn power_of_10_of_complex_float_round_assign(
        &mut self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let prec = square_prec_of(self);
        let o_re;
        let o_im;
        (*self, o_re, o_im) = power_helper(PowerBase::Ten, self, (prec, prec), (rm_re, rm_im));
        (o_re, o_im)
    }
}

impl PowerOf10<Self> for ComplexFloat {
    /// Computes $10^x$, where $x$ is a [`ComplexFloat`], taking it by value. Both parts of the
    /// result have the precision of the most precise part of the input, and are rounded to the
    /// nearest values of that precision.
    ///
    /// $$
    /// f(x) = 10^x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(10^x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(10^x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(10^x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(10^x)$ and $p_i$ in place of $\Re(10^x)$ and
    ///   $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the parts of the input.
    ///
    /// See [`ComplexFloat::power_of_10_of_complex_float_prec_round`] for the special cases,
    /// overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::power_of_10_of_complex_float_round`] instead. If you want to specify the
    /// output precisions, consider using [`ComplexFloat::power_of_10_of_complex_float_prec`]. If
    /// you want both of these things, consider using
    /// [`ComplexFloat::power_of_10_of_complex_float_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `pow`, and $e$ is the maximum of the exponents of the parts
    /// of `pow` (0 if they are negative).
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::exponential::traits::PowerOf10;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     ComplexFloat::power_of_10(ComplexFloat::from_str("0.33333333-2.7182818i").unwrap())
    ///         .to_string(),
    ///     "2.153808504+0.05193869583i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::power_of_10(ComplexFloat::from_str("3.000").unwrap()).to_string(),
    ///     "1.0e3"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::power_of_10(ComplexFloat::from_str("1.000i").unwrap()).to_string(),
    ///     "-0.50+0.50i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::power_of_10(ComplexFloat::from_str("-Infinity+2.0i").unwrap())
    ///         .to_string(),
    ///     "-0.0-0.0i"
    /// );
    /// ```
    #[inline]
    fn power_of_10(pow: Self) -> Self {
        Self::power_of_10_of_complex_float_round(pow, Nearest, Nearest).0
    }
}

impl PowerOf10<&Self> for ComplexFloat {
    /// Computes $10^x$, where $x$ is a [`ComplexFloat`], taking it by reference. Both parts of the
    /// result have the precision of the most precise part of the input, and are rounded to the
    /// nearest values of that precision.
    ///
    /// $$
    /// f(x) = 10^x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(10^x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(10^x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(10^x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(10^x)$ and $p_i$ in place of $\Re(10^x)$ and
    ///   $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the parts of the input.
    ///
    /// See [`ComplexFloat::power_of_10_of_complex_float_prec_round`] for the special cases,
    /// overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::power_of_10_of_complex_float_round_ref`] instead. If you want to specify the
    /// output precisions, consider using [`ComplexFloat::power_of_10_of_complex_float_prec_ref`].
    /// If you want both of these things, consider using
    /// [`ComplexFloat::power_of_10_of_complex_float_prec_round_ref`].
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `pow`, and $e$ is the maximum of the exponents of the parts
    /// of `pow` (0 if they are negative).
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::exponential::traits::PowerOf10;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     ComplexFloat::power_of_10(&ComplexFloat::from_str("0.33333333-2.7182818i").unwrap())
    ///         .to_string(),
    ///     "2.153808504+0.05193869583i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::power_of_10(&ComplexFloat::from_str("3.000").unwrap()).to_string(),
    ///     "1.0e3"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::power_of_10(&ComplexFloat::from_str("1.000i").unwrap()).to_string(),
    ///     "-0.50+0.50i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::power_of_10(&ComplexFloat::from_str("-Infinity+2.0i").unwrap())
    ///         .to_string(),
    ///     "-0.0-0.0i"
    /// );
    /// ```
    #[inline]
    fn power_of_10(pow: &Self) -> Self {
        Self::power_of_10_of_complex_float_round_ref(pow, Nearest, Nearest).0
    }
}

impl PowerOf10Assign for ComplexFloat {
    /// Replaces a [`ComplexFloat`] $x$ with $10^x$. Both parts of the result have the precision of
    /// the most precise part of the input, and are rounded to the nearest values of that precision.
    ///
    /// $$
    /// x \gets 10^x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(10^x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(10^x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(10^x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(10^x)$ and $p_i$ in place of $\Re(10^x)$ and
    ///   $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the parts of the input.
    ///
    /// See [`ComplexFloat::power_of_10_of_complex_float_prec_round`] for the special cases,
    /// overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::power_of_10_of_complex_float_round_assign`] instead. If you want to specify
    /// the output precisions, consider using
    /// [`ComplexFloat::power_of_10_of_complex_float_prec_assign`]. If you want both of these
    /// things, consider using [`ComplexFloat::power_of_10_of_complex_float_prec_round_assign`].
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
    /// use malachite_base::num::exponential::traits::PowerOf10Assign;
    /// use malachite_float::ComplexFloat;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// x.power_of_10_assign();
    /// assert_eq!(x.to_string(), "2.153808504+0.05193869583i");
    /// ```
    #[inline]
    fn power_of_10_assign(&mut self) {
        self.power_of_10_of_complex_float_round_assign(Nearest, Nearest);
    }
}
