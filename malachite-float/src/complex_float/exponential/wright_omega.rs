// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::ComplexFloat;
use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::exponential::wright_omega_parts::unrounded_wright_omega;
use crate::complex_big_exponent_float::rounding::round_with_signed_zeros;
use crate::complex_float::arithmetic::pow_integer::signed_zero;
use crate::complex_float::arithmetic::square::square_prec_of;
use core::cmp::Ordering;
use malachite_base::num::exponential::traits::{WrightOmega, WrightOmegaAssign};
use malachite_base::rounding_modes::RoundingMode::{self, *};

fn wright_omega_helper(
    x: &ComplexFloat,
    (prec_re, prec_im): (u64, u64),
    rms: (RoundingMode, RoundingMode),
) -> (ComplexFloat, Ordering, Ordering) {
    assert_ne!(prec_re, 0);
    assert_ne!(prec_im, 0);
    let [real, imaginary] =
        unrounded_wright_omega(&ComplexBigExponentFloat::from(x), true, [prec_re, prec_im]);
    // If the real part of x is -infinity, that of the result may be zero. Then it has the sign of
    // the cosine.
    let real_is_negative =
        real == 0u32 && x.imaginary.is_finite() && x.imaginary.cos_prec_ref(1).0 < 0u32;
    let zeros = ComplexFloat {
        real: signed_zero(real_is_negative),
        imaginary: signed_zero(x.imaginary.is_sign_negative()),
    };
    round_with_signed_zeros(
        ComplexBigExponentFloat { real, imaginary },
        zeros,
        (prec_re, prec_im),
        rms,
    )
}

impl ComplexFloat {
    /// Computes $\omega(x)$, where $\omega$ is the Wright omega function and $x$ is a
    /// [`ComplexFloat`], rounding each part of the result: the real part to `prec_re` bits with
    /// `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. The [`ComplexFloat`] is
    /// taken by value. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded value are less than, equal to, or greater than those of the
    /// exact value. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = \omega(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\omega(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed
    ///   to be 0.
    /// - If $\Re(\omega(x))$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\omega(x))|\rfloor-p_r+1}$.
    /// - If $\Re(\omega(x))$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re(\omega(x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\omega(x))$, $p_i$, and $m_i$ in place of
    ///   $\Re(\omega(x))$, $p_r$, and $m_r$.
    ///
    /// $w=\omega(x)$ is the solution of $w+\ln w=x$. If $k$ is the integer such that
    /// $-\pi<\Im(x)-2\pi k\leq\pi$, then $\omega(x)=W_k(e^x)$, where $W_k$ is the $k$th branch of
    /// the Lambert $W$ function. Each part is rounded only once, even if the parts of $x$ have very
    /// different sizes.
    ///
    /// $\omega$ is discontinuous on the half-lines $a\pm\pi i$ with $a\leq-1$, but no
    /// [`ComplexFloat`] is on them. $\omega(\overline x)=\overline{\omega(x)}$ for all $x$. If $a$
    /// is real, $\omega(a\pm0.0i)=\omega(a)\pm0.0i$, where $\omega(a)$ is the [real
    /// function](crate::Float::wright_omega_prec_round).
    ///
    /// Special cases:
    /// - $f(1.0\pm0.0i)=1.0\pm0.0i$
    /// - $f(-\infty\pm0.0i)=0.0\pm0.0i$, $f(\infty\pm0.0i)=\infty\pm0.0i$, and
    ///   $f(\text{NaN}\pm0.0i)=\text{NaN}\pm0.0i$
    /// - $f(\infty+bi)=\infty+bi$, even if $b$ is infinite or NaN
    /// - $f(-\infty+bi)=\pm0.0\pm0.0i$ if $|b|<\pi$; the real part has the sign of $\cos b$, and
    ///   the imaginary part that of $b$
    /// - $f(-\infty\pm bi)=-\infty\pm(b-\pi)i$ if $b$ is finite and $b>\pi$
    /// - $f(a\pm\infty i)=-\infty\pm\infty i$ if $a$ is finite or $-\infty$
    /// - $f(\text{NaN}\pm\infty i)=\text{NaN}\pm\infty i$
    /// - $f(a+bi)=\text{NaN}+\text{NaN}i$ in all other cases where $a$ or $b$ is NaN
    ///
    /// Each part may underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::wright_omega_prec`] instead. If you want both parts to have the precision of
    /// the most precise part of the input, consider using [`ComplexFloat::wright_omega_round`]
    /// instead. If both of these things are true, consider using
    /// [`wright_omega`](WrightOmega::wright_omega) instead.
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
    /// let (z, o_re, o_im) = x.clone().wright_omega_prec_round(5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.113-1.2395039i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.wright_omega_prec_round(20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.11438155-1.25i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn wright_omega_prec_round(
        self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        wright_omega_helper(&self, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes $\omega(x)$, where $\omega$ is the Wright omega function and $x$ is a
    /// [`ComplexFloat`], rounding each part of the result: the real part to `prec_re` bits with
    /// `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. The [`ComplexFloat`] is
    /// taken by reference. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded value are less than, equal to, or greater than those of the
    /// exact value. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = \omega(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\omega(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed
    ///   to be 0.
    /// - If $\Re(\omega(x))$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\omega(x))|\rfloor-p_r+1}$.
    /// - If $\Re(\omega(x))$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re(\omega(x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\omega(x))$, $p_i$, and $m_i$ in place of
    ///   $\Re(\omega(x))$, $p_r$, and $m_r$.
    ///
    /// $w=\omega(x)$ is the solution of $w+\ln w=x$. If $k$ is the integer such that
    /// $-\pi<\Im(x)-2\pi k\leq\pi$, then $\omega(x)=W_k(e^x)$, where $W_k$ is the $k$th branch of
    /// the Lambert $W$ function. Each part is rounded only once, even if the parts of $x$ have very
    /// different sizes.
    ///
    /// $\omega$ is discontinuous on the half-lines $a\pm\pi i$ with $a\leq-1$, but no
    /// [`ComplexFloat`] is on them. $\omega(\overline x)=\overline{\omega(x)}$ for all $x$. If $a$
    /// is real, $\omega(a\pm0.0i)=\omega(a)\pm0.0i$, where $\omega(a)$ is the [real
    /// function](crate::Float::wright_omega_prec_round).
    ///
    /// Special cases:
    /// - $f(1.0\pm0.0i)=1.0\pm0.0i$
    /// - $f(-\infty\pm0.0i)=0.0\pm0.0i$, $f(\infty\pm0.0i)=\infty\pm0.0i$, and
    ///   $f(\text{NaN}\pm0.0i)=\text{NaN}\pm0.0i$
    /// - $f(\infty+bi)=\infty+bi$, even if $b$ is infinite or NaN
    /// - $f(-\infty+bi)=\pm0.0\pm0.0i$ if $|b|<\pi$; the real part has the sign of $\cos b$, and
    ///   the imaginary part that of $b$
    /// - $f(-\infty\pm bi)=-\infty\pm(b-\pi)i$ if $b$ is finite and $b>\pi$
    /// - $f(a\pm\infty i)=-\infty\pm\infty i$ if $a$ is finite or $-\infty$
    /// - $f(\text{NaN}\pm\infty i)=\text{NaN}\pm\infty i$
    /// - $f(a+bi)=\text{NaN}+\text{NaN}i$ in all other cases where $a$ or $b$ is NaN
    ///
    /// Each part may underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::wright_omega_prec_ref`] instead. If you want both parts to have the
    /// precision of the most precise part of the input, consider using
    /// [`ComplexFloat::wright_omega_round_ref`] instead. If both of these things are true, consider
    /// using [`wright_omega`](WrightOmega::wright_omega) instead.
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
    /// let (z, o_re, o_im) = x.wright_omega_prec_round_ref(5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.113-1.2395039i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.wright_omega_prec_round_ref(20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.11438155-1.25i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn wright_omega_prec_round_ref(
        &self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        wright_omega_helper(self, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Replaces a [`ComplexFloat`] $x$ with $\omega(x)$, where $\omega$ is the Wright omega
    /// function, rounding each part of the result: the real part to `prec_re` bits with `rm_re`,
    /// and the imaginary part to `prec_im` bits with `rm_im`. Two [`Ordering`]s are returned,
    /// indicating whether the real and imaginary parts of the rounded value are less than, equal
    /// to, or greater than those of the exact value. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \omega(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\omega(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed
    ///   to be 0.
    /// - If $\Re(\omega(x))$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\omega(x))|\rfloor-p_r+1}$.
    /// - If $\Re(\omega(x))$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re(\omega(x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\omega(x))$, $p_i$, and $m_i$ in place of
    ///   $\Re(\omega(x))$, $p_r$, and $m_r$.
    ///
    /// See [`ComplexFloat::wright_omega_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::wright_omega_prec_assign`] instead. If you want both parts to have the
    /// precision of the most precise part of the input, consider using
    /// [`ComplexFloat::wright_omega_round_assign`] instead. If both of these things are true,
    /// consider using [`wright_omega_assign`](WrightOmegaAssign::wright_omega_assign) instead.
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
    /// let (o_re, o_im) = x.wright_omega_prec_round_assign(5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "0.113-1.2395039i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.wright_omega_prec_round_assign(20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "0.11438155-1.25i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn wright_omega_prec_round_assign(
        &mut self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let (z, o_re, o_im) = wright_omega_helper(self, (prec_re, prec_im), (rm_re, rm_im));
        *self = z;
        (o_re, o_im)
    }

    /// Computes $\omega(x)$, where $\omega$ is the Wright omega function and $x$ is a
    /// [`ComplexFloat`], rounding the real part of the result to the nearest value with `prec_re`
    /// bits, and the imaginary part to the nearest value with `prec_im` bits. The [`ComplexFloat`]
    /// is taken by value. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded value are less than, equal to, or greater than those of the
    /// exact value. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part of the value is equidistant from two values with the specified precision, the one
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,p_r,p_i) = \omega(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\omega(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed
    ///   to be 0.
    /// - If $\Re(\omega(x))$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\omega(x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\omega(x))$ and $p_i$ in place of
    ///   $\Re(\omega(x))$ and $p_r$.
    ///
    /// See [`ComplexFloat::wright_omega_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::wright_omega_prec_round`] instead. If you want both parts to have the
    /// precision of the most precise part of the input, consider using
    /// [`wright_omega`](WrightOmega::wright_omega) instead.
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
    /// let (z, o_re, o_im) = x.clone().wright_omega_prec(5, 20);
    /// assert_eq!(z.to_string(), "0.113-1.2395058i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = x.wright_omega_prec(20, 5);
    /// assert_eq!(z.to_string(), "0.11438155-1.25i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn wright_omega_prec(self, prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        wright_omega_helper(&self, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes $\omega(x)$, where $\omega$ is the Wright omega function and $x$ is a
    /// [`ComplexFloat`], rounding the real part of the result to the nearest value with `prec_re`
    /// bits, and the imaginary part to the nearest value with `prec_im` bits. The [`ComplexFloat`]
    /// is taken by reference. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded value are less than, equal to, or greater than those of the
    /// exact value. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part of the value is equidistant from two values with the specified precision, the one
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,p_r,p_i) = \omega(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\omega(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed
    ///   to be 0.
    /// - If $\Re(\omega(x))$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\omega(x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\omega(x))$ and $p_i$ in place of
    ///   $\Re(\omega(x))$ and $p_r$.
    ///
    /// See [`ComplexFloat::wright_omega_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::wright_omega_prec_round_ref`] instead. If you want both parts to have the
    /// precision of the most precise part of the input, consider using
    /// [`wright_omega`](WrightOmega::wright_omega) instead.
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
    /// let (z, o_re, o_im) = x.wright_omega_prec_ref(5, 20);
    /// assert_eq!(z.to_string(), "0.113-1.2395058i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = x.wright_omega_prec_ref(20, 5);
    /// assert_eq!(z.to_string(), "0.11438155-1.25i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn wright_omega_prec_ref(&self, prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        wright_omega_helper(self, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Replaces a [`ComplexFloat`] $x$ with $\omega(x)$, where $\omega$ is the Wright omega
    /// function, rounding the real part of the result to the nearest value with `prec_re` bits, and
    /// the imaginary part to the nearest value with `prec_im` bits. Two [`Ordering`]s are returned,
    /// indicating whether the real and imaginary parts of the rounded value are less than, equal
    /// to, or greater than those of the exact value. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// If a part of the value is equidistant from two values with the specified precision, the one
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets \omega(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\omega(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed
    ///   to be 0.
    /// - If $\Re(\omega(x))$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\omega(x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\omega(x))$ and $p_i$ in place of
    ///   $\Re(\omega(x))$ and $p_r$.
    ///
    /// See [`ComplexFloat::wright_omega_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::wright_omega_prec_round_assign`] instead. If you want both parts to have the
    /// precision of the most precise part of the input, consider using
    /// [`wright_omega_assign`](WrightOmegaAssign::wright_omega_assign) instead.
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
    /// let (o_re, o_im) = x.wright_omega_prec_assign(5, 20);
    /// assert_eq!(x.to_string(), "0.113-1.2395058i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.wright_omega_prec_assign(20, 5);
    /// assert_eq!(x.to_string(), "0.11438155-1.25i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn wright_omega_prec_assign(&mut self, prec_re: u64, prec_im: u64) -> (Ordering, Ordering) {
        let (z, o_re, o_im) = wright_omega_helper(self, (prec_re, prec_im), (Nearest, Nearest));
        *self = z;
        (o_re, o_im)
    }

    /// Computes $\omega(x)$, where $\omega$ is the Wright omega function and $x$ is a
    /// [`ComplexFloat`], rounding the real part of the result with `rm_re` and the imaginary part
    /// with `rm_im`. The [`ComplexFloat`] is taken by value. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the rounded value are less than, equal
    /// to, or greater than those of the exact value. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the input. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,m_r,m_i) = \omega(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\omega(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed
    ///   to be 0.
    /// - If $\Re(\omega(x))$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\omega(x))|\rfloor-p+1}$.
    /// - If $\Re(\omega(x))$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re(\omega(x))|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\omega(x))$ and $m_i$ in place of
    ///   $\Re(\omega(x))$ and $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::wright_omega_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::wright_omega_prec_round`] instead. If you know you'll be using `Nearest` for
    /// both parts, consider using [`wright_omega`](WrightOmega::wright_omega) instead.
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
    /// let (z, o_re, o_im) = x.clone().wright_omega_round(Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.1143815359-1.239504889i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.wright_omega_round(Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.1143815368-1.239504889i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn wright_omega_round(
        self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = square_prec_of(&self);
        wright_omega_helper(&self, (prec, prec), (rm_re, rm_im))
    }

    /// Computes $\omega(x)$, where $\omega$ is the Wright omega function and $x$ is a
    /// [`ComplexFloat`], rounding the real part of the result with `rm_re` and the imaginary part
    /// with `rm_im`. The [`ComplexFloat`] is taken by reference. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded value are less
    /// than, equal to, or greater than those of the exact value. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the input. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,m_r,m_i) = \omega(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\omega(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed
    ///   to be 0.
    /// - If $\Re(\omega(x))$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\omega(x))|\rfloor-p+1}$.
    /// - If $\Re(\omega(x))$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re(\omega(x))|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\omega(x))$ and $m_i$ in place of
    ///   $\Re(\omega(x))$ and $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::wright_omega_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::wright_omega_prec_round_ref`] instead. If you know you'll be using `Nearest`
    /// for both parts, consider using [`wright_omega`](WrightOmega::wright_omega) instead.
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
    /// let (z, o_re, o_im) = x.wright_omega_round_ref(Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.1143815359-1.239504889i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.wright_omega_round_ref(Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.1143815368-1.239504889i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn wright_omega_round_ref(
        &self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = square_prec_of(self);
        wright_omega_helper(self, (prec, prec), (rm_re, rm_im))
    }

    /// Replaces a [`ComplexFloat`] $x$ with $\omega(x)$, where $\omega$ is the Wright omega
    /// function, rounding the real part of the result with `rm_re` and the imaginary part with
    /// `rm_im`. Two [`Ordering`]s are returned, indicating whether the real and imaginary parts of
    /// the rounded value are less than, equal to, or greater than those of the exact value.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the input. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \omega(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\omega(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed
    ///   to be 0.
    /// - If $\Re(\omega(x))$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\omega(x))|\rfloor-p+1}$.
    /// - If $\Re(\omega(x))$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re(\omega(x))|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\omega(x))$ and $m_i$ in place of
    ///   $\Re(\omega(x))$ and $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::wright_omega_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::wright_omega_prec_round_assign`] instead. If you know you'll be using
    /// `Nearest` for both parts, consider using
    /// [`wright_omega_assign`](WrightOmegaAssign::wright_omega_assign) instead.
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
    /// let (o_re, o_im) = x.wright_omega_round_assign(Floor, Ceiling);
    /// assert_eq!(x.to_string(), "0.1143815359-1.239504889i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.wright_omega_round_assign(Nearest, Nearest);
    /// assert_eq!(x.to_string(), "0.1143815368-1.239504889i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn wright_omega_round_assign(
        &mut self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let prec = square_prec_of(self);
        let (z, o_re, o_im) = wright_omega_helper(self, (prec, prec), (rm_re, rm_im));
        *self = z;
        (o_re, o_im)
    }
}

impl WrightOmega for ComplexFloat {
    type Output = Self;

    /// Computes $\omega(x)$, where $\omega$ is the Wright omega function and $x$ is a
    /// [`ComplexFloat`], rounding both parts of the result to the nearest value. The
    /// [`ComplexFloat`] is taken by value.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the input. If a part of the value is equidistant from two [`Float`](crate::Float)s with
    /// that precision, the one with fewer 1s in its binary expansion is chosen. See
    /// [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x) = \omega(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\omega(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed
    ///   to be 0.
    /// - If $\Re(\omega(x))$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\omega(x))|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\omega(x))$ in place of $\Re(\omega(x))$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::wright_omega_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::wright_omega_round`]
    /// instead. If you want to specify the output precisions, consider using
    /// [`ComplexFloat::wright_omega_prec`]. If you want both of these things, consider using
    /// [`ComplexFloat::wright_omega_prec_round`].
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
    /// use malachite_base::num::exponential::traits::WrightOmega;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     ComplexFloat::from_str("0.33333333-2.7182818i")
    ///         .unwrap()
    ///         .wright_omega()
    ///         .to_string(),
    ///     "0.1143815368-1.239504889i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("1.000")
    ///         .unwrap()
    ///         .wright_omega()
    ///         .to_string(),
    ///     "1.0"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("-1.00+4.00i")
    ///         .unwrap()
    ///         .wright_omega()
    ///         .to_string(),
    ///     "-2.0+2.0i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("-Infinity+2.0i")
    ///         .unwrap()
    ///         .wright_omega()
    ///         .to_string(),
    ///     "-0.0"
    /// );
    /// ```
    #[inline]
    fn wright_omega(self) -> Self {
        self.wright_omega_round(Nearest, Nearest).0
    }
}

impl WrightOmega for &ComplexFloat {
    type Output = ComplexFloat;

    /// Computes $\omega(x)$, where $\omega$ is the Wright omega function and $x$ is a
    /// [`ComplexFloat`], rounding both parts of the result to the nearest value. The
    /// [`ComplexFloat`] is taken by reference.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the input. If a part of the value is equidistant from two [`Float`](crate::Float)s with
    /// that precision, the one with fewer 1s in its binary expansion is chosen. See
    /// [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x) = \omega(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\omega(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed
    ///   to be 0.
    /// - If $\Re(\omega(x))$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\omega(x))|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\omega(x))$ in place of $\Re(\omega(x))$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::wright_omega_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::wright_omega_round`]
    /// instead. If you want to specify the output precisions, consider using
    /// [`ComplexFloat::wright_omega_prec`]. If you want both of these things, consider using
    /// [`ComplexFloat::wright_omega_prec_round`].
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
    /// use malachite_base::num::exponential::traits::WrightOmega;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("0.33333333-2.7182818i").unwrap())
    ///         .wright_omega()
    ///         .to_string(),
    ///     "0.1143815368-1.239504889i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("1.000").unwrap())
    ///         .wright_omega()
    ///         .to_string(),
    ///     "1.0"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("-1.00+4.00i").unwrap())
    ///         .wright_omega()
    ///         .to_string(),
    ///     "-2.0+2.0i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("-Infinity+2.0i").unwrap())
    ///         .wright_omega()
    ///         .to_string(),
    ///     "-0.0"
    /// );
    /// ```
    #[inline]
    fn wright_omega(self) -> ComplexFloat {
        self.wright_omega_round_ref(Nearest, Nearest).0
    }
}

impl WrightOmegaAssign for ComplexFloat {
    /// Replaces a [`ComplexFloat`] $x$ with $\omega(x)$, where $\omega$ is the Wright omega
    /// function, rounding both parts of the result to the nearest value.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the input. If a part of the value is equidistant from two [`Float`](crate::Float)s with
    /// that precision, the one with fewer 1s in its binary expansion is chosen. See
    /// [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets \omega(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\omega(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed
    ///   to be 0.
    /// - If $\Re(\omega(x))$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\omega(x))|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\omega(x))$ in place of $\Re(\omega(x))$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::wright_omega_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::wright_omega_round_assign`] instead. If you want to specify the output
    /// precisions, consider using [`ComplexFloat::wright_omega_prec_assign`]. If you want both of
    /// these things, consider using [`ComplexFloat::wright_omega_prec_round_assign`].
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
    /// use malachite_base::num::exponential::traits::WrightOmegaAssign;
    /// use malachite_float::ComplexFloat;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// x.wright_omega_assign();
    /// assert_eq!(x.to_string(), "0.1143815368-1.239504889i");
    /// ```
    #[inline]
    fn wright_omega_assign(&mut self) {
        self.wright_omega_round_assign(Nearest, Nearest);
    }
}
