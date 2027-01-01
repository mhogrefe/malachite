// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::exponential::wright_omega_parts::unrounded_wright_omega;
use core::cmp::Ordering;
use malachite_base::rounding_modes::RoundingMode::{self, *};

fn wright_omega_helper(
    x: &ComplexBigExponentFloat,
    (prec_re, prec_im): (u64, u64),
    (rm_re, rm_im): (RoundingMode, RoundingMode),
) -> (ComplexBigExponentFloat, Ordering, Ordering) {
    assert_ne!(prec_re, 0);
    assert_ne!(prec_im, 0);
    let [real, imaginary] = unrounded_wright_omega(x, false, [prec_re, prec_im]);
    ComplexBigExponentFloat { real, imaginary }.round_to_prec_round(prec_re, prec_im, rm_re, rm_im)
}

impl ComplexBigExponentFloat {
    /// Computes $\omega(x)$, where $\omega$ is the Wright omega function and $x$ is a
    /// [`ComplexBigExponentFloat`], rounding each part of the result: the real part to `prec_re`
    /// bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. The
    /// [`ComplexBigExponentFloat`] is taken by value. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the rounded value are less than, equal
    /// to, or greater than those of the exact value. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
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
    /// [`ComplexBigExponentFloat`] is on them. $\omega(\overline x)=\overline{\omega(x)}$ for all
    /// $x$. If $a$ is real, $\omega(a)$ is the [real
    /// function](crate::BigExponentFloat::wright_omega_prec_round).
    ///
    /// Special cases:
    /// - $f(1)=1$
    /// - $f(-\infty)=0$, $f(\infty)=\infty$, and $f(\text{NaN})=\text{NaN}$
    /// - $f(\infty+bi)=\infty+bi$, even if $b$ is infinite or NaN
    /// - $f(-\infty+bi)=0$ if $|b|<\pi$
    /// - $f(-\infty\pm bi)=-\infty\pm(b-\pi)i$ if $b$ is finite and $b>\pi$
    /// - $f(a\pm\infty i)=-\infty\pm\infty i$ if $a$ is finite or $-\infty$
    /// - $f(\text{NaN}\pm\infty i)=\text{NaN}\pm\infty i$
    /// - $f(a+bi)=\text{NaN}+\text{NaN}i$ in all other cases where $a$ or $b$ is NaN
    ///
    /// The result never overflows or underflows. But if $|\Im(x)|<\pi$ and the real part of $x$ is
    /// very negative, $\omega(x)$ is close to $e^x$, and the number of bits of its exponent is
    /// about the number of bits before the binary point of the real part of $x$.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::wright_omega_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self` and of their exponents. If the
    /// imaginary part of the argument is between $-\pi$ and $\pi$ and its real part is negative,
    /// $n$ also includes the number of bits before the binary point of the real part.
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
    /// let (z, o_re, o_im) = x.clone().wright_omega_prec_round(5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.113-1.2395039i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.wright_omega_prec_round(20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.1143816-1.2i");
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
    /// [`ComplexBigExponentFloat`], rounding each part of the result: the real part to `prec_re`
    /// bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. The
    /// [`ComplexBigExponentFloat`] is taken by reference. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the rounded value are less than, equal
    /// to, or greater than those of the exact value. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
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
    /// [`ComplexBigExponentFloat`] is on them. $\omega(\overline x)=\overline{\omega(x)}$ for all
    /// $x$. If $a$ is real, $\omega(a)$ is the [real
    /// function](crate::BigExponentFloat::wright_omega_prec_round).
    ///
    /// Special cases:
    /// - $f(1)=1$
    /// - $f(-\infty)=0$, $f(\infty)=\infty$, and $f(\text{NaN})=\text{NaN}$
    /// - $f(\infty+bi)=\infty+bi$, even if $b$ is infinite or NaN
    /// - $f(-\infty+bi)=0$ if $|b|<\pi$
    /// - $f(-\infty\pm bi)=-\infty\pm(b-\pi)i$ if $b$ is finite and $b>\pi$
    /// - $f(a\pm\infty i)=-\infty\pm\infty i$ if $a$ is finite or $-\infty$
    /// - $f(\text{NaN}\pm\infty i)=\text{NaN}\pm\infty i$
    /// - $f(a+bi)=\text{NaN}+\text{NaN}i$ in all other cases where $a$ or $b$ is NaN
    ///
    /// The result never overflows or underflows. But if $|\Im(x)|<\pi$ and the real part of $x$ is
    /// very negative, $\omega(x)$ is close to $e^x$, and the number of bits of its exponent is
    /// about the number of bits before the binary point of the real part of $x$.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::wright_omega_prec_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self` and of their exponents. If the
    /// imaginary part of the argument is between $-\pi$ and $\pi$ and its real part is negative,
    /// $n$ also includes the number of bits before the binary point of the real part.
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
    /// let (z, o_re, o_im) = x.wright_omega_prec_round_ref(5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.113-1.2395039i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.wright_omega_prec_round_ref(20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.1143816-1.2i");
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

    /// Replaces a [`ComplexBigExponentFloat`] $x$ with $\omega(x)$, where $\omega$ is the Wright
    /// omega function, rounding each part of the result: the real part to `prec_re` bits with
    /// `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. Two [`Ordering`]s are
    /// returned, indicating whether the real and imaginary parts of the rounded value are less
    /// than, equal to, or greater than those of the exact value. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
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
    /// See [`ComplexBigExponentFloat::wright_omega_prec_round`] for the special cases.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::wright_omega_prec_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self` and of their exponents. If the
    /// imaginary part of the argument is between $-\pi$ and $\pi$ and its real part is negative,
    /// $n$ also includes the number of bits before the binary point of the real part.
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
    /// let (o_re, o_im) = x.wright_omega_prec_round_assign(5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "0.113-1.2395039i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.wright_omega_prec_round_assign(20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "0.1143816-1.2i");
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
    /// [`ComplexBigExponentFloat`], rounding the real part of the result to the nearest value with
    /// `prec_re` bits, and the imaginary part to the nearest value with `prec_im` bits. The
    /// [`ComplexBigExponentFloat`] is taken by value. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the rounded value are less than, equal
    /// to, or greater than those of the exact value. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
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
    /// See [`ComplexBigExponentFloat::wright_omega_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::wright_omega_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self` and of their exponents. If the
    /// imaginary part of the argument is between $-\pi$ and $\pi$ and its real part is negative,
    /// $n$ also includes the number of bits before the binary point of the real part.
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
    /// let (z, o_re, o_im) = x.clone().wright_omega_prec(5, 20);
    /// assert_eq!(z.to_string(), "0.113-1.239506i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = x.wright_omega_prec(20, 5);
    /// assert_eq!(z.to_string(), "0.1143816-1.2i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn wright_omega_prec(self, prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        wright_omega_helper(&self, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes $\omega(x)$, where $\omega$ is the Wright omega function and $x$ is a
    /// [`ComplexBigExponentFloat`], rounding the real part of the result to the nearest value with
    /// `prec_re` bits, and the imaginary part to the nearest value with `prec_im` bits. The
    /// [`ComplexBigExponentFloat`] is taken by reference. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the rounded value are less than, equal
    /// to, or greater than those of the exact value. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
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
    /// See [`ComplexBigExponentFloat::wright_omega_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::wright_omega_prec_round_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self` and of their exponents. If the
    /// imaginary part of the argument is between $-\pi$ and $\pi$ and its real part is negative,
    /// $n$ also includes the number of bits before the binary point of the real part.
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
    /// let (z, o_re, o_im) = x.wright_omega_prec_ref(5, 20);
    /// assert_eq!(z.to_string(), "0.113-1.239506i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = x.wright_omega_prec_ref(20, 5);
    /// assert_eq!(z.to_string(), "0.1143816-1.2i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn wright_omega_prec_ref(&self, prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        wright_omega_helper(self, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Replaces a [`ComplexBigExponentFloat`] $x$ with $\omega(x)$, where $\omega$ is the Wright
    /// omega function, rounding the real part of the result to the nearest value with `prec_re`
    /// bits, and the imaginary part to the nearest value with `prec_im` bits. Two [`Ordering`]s are
    /// returned, indicating whether the real and imaginary parts of the rounded value are less
    /// than, equal to, or greater than those of the exact value. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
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
    /// See [`ComplexBigExponentFloat::wright_omega_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::wright_omega_prec_round_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self` and of their exponents. If the
    /// imaginary part of the argument is between $-\pi$ and $\pi$ and its real part is negative,
    /// $n$ also includes the number of bits before the binary point of the real part.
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
    /// let (o_re, o_im) = x.wright_omega_prec_assign(5, 20);
    /// assert_eq!(x.to_string(), "0.113-1.239506i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.wright_omega_prec_assign(20, 5);
    /// assert_eq!(x.to_string(), "0.1143816-1.2i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn wright_omega_prec_assign(&mut self, prec_re: u64, prec_im: u64) -> (Ordering, Ordering) {
        let (z, o_re, o_im) = wright_omega_helper(self, (prec_re, prec_im), (Nearest, Nearest));
        *self = z;
        (o_re, o_im)
    }
}
