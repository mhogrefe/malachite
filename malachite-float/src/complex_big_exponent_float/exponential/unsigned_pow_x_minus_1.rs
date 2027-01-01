// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::exponential::power_of_2_of_complex_big_exponent_float::*;
use crate::complex_big_exponent_float::exponential::power_of_2_x_minus_1::power_x_minus_1_helper;
use crate::complex_big_exponent_float::exponential::unsigned_pow::unsigned_pow_helper;
use core::cmp::Ordering;
use malachite_base::num::basic::traits::{NegativeOne, Zero};
use malachite_base::rounding_modes::RoundingMode::{self, *};

pub(crate) fn unsigned_pow_x_minus_1_helper(
    base: u64,
    x: &ComplexBigExponentFloat,
    precs: (u64, u64),
    rms: (RoundingMode, RoundingMode),
) -> (ComplexBigExponentFloat, Ordering, Ordering) {
    if base > 1 {
        return power_x_minus_1_helper(PowerBase::from_unsigned(base), x, precs, rms);
    }
    let (mut z, o_re, o_im) = unsigned_pow_helper(base, x, precs, rms);
    // The real part of the power is 0, 1, infinite, or NaN.
    if z.real == 0u32 {
        z.real = BigExponentFloat::NEGATIVE_ONE;
    } else if z.real == 1u32 {
        z.real = BigExponentFloat::ZERO;
    }
    (z, o_re, o_im)
}

impl ComplexBigExponentFloat {
    /// Computes $u^x-1$, where $u$ is a [`u64`] and $x$ is a [`ComplexBigExponentFloat`], rounding
    /// each part of the result: the real part to `prec_re` bits with `rm_re`, and the imaginary
    /// part to `prec_im` bits with `rm_im`. The [`ComplexBigExponentFloat`] is taken by value. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded value are less than, equal to, or greater than those of the exact value. Whenever a
    /// part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(u,x,p_r,p_i,m_r,m_i) = u^x-1+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(u^x-1)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(u^x-1)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(u^x-1)|\rfloor-p_r+1}$.
    /// - If $\Re(u^x-1)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(u^x-1)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(u^x-1)$, $p_i$, and $m_i$ in place of
    ///   $\Re(u^x-1)$, $p_r$, and $m_r$.
    ///
    /// If $x=a+bi$, the result is $(u^a\cos(b\ln u)-1)+u^a\sin(b\ln u)i$. The real part is accurate
    /// even if $u^a\cos(b\ln u)$ is close to 1, in which case computing the power and then
    /// subtracting 1 would lose precision. Each part is rounded only once.
    ///
    /// Special cases, if $u>1$:
    /// - $f(u,a)=u^a-1$, even if $a$ is NaN
    /// - $f(u,-\infty+bi)=-1$, even if $b$ is NaN or infinite
    /// - $f(u,\infty+bi)=\pm\infty\pm\infty i$ if $b$ is finite and nonzero, with the signs of
    ///   $\cos(b\ln u)$ and $\sin(b\ln u)$, and $\infty+\text{NaN}i$ if $b$ is NaN or infinite
    /// - $f(u,a+bi)=\text{NaN}+\text{NaN}i$ in all other cases where $a$ or $b$ is NaN, or $b$ is
    ///   infinite
    ///
    /// If $u$ is 1, the result is 0 for every $x$. If $u$ is 0, the result is $0^x-1$, where the
    /// power has the special cases of
    /// [`ComplexBigExponentFloat::gaussian_rational_pow_prec_round`].
    ///
    /// The result never overflows or underflows, but the exponent of its parts may be very large.
    ///
    /// Warning: if $a$ or $b$ has an exponent $e > 0$, then $a$ is split into its integer and
    /// fractional parts, and $b\ln u$ is reduced modulo $\pi/2$, which takes about $e$ bits of $\ln
    /// u$ and $\pi$. The time and memory needed therefore grow with the exponent, without any
    /// limit.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::unsigned_pow_x_minus_1_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `x`, and $e$ is the maximum of the exponents
    /// of the parts of `x` (0 if they are negative).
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
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::unsigned_pow_x_minus_1_prec_round(
    ///     3,
    ///     x.clone(),
    ///     5,
    ///     20,
    ///     Floor,
    ///     Ceiling,
    /// );
    /// assert_eq!(z.to_string(), "-2.5-0.2230177i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::unsigned_pow_x_minus_1_prec_round(
    ///     3, x, 20, 5, Nearest, Nearest,
    /// );
    /// assert_eq!(z.to_string(), "-2.424904-0.227i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn unsigned_pow_x_minus_1_prec_round(
        base: u64,
        x: Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        unsigned_pow_x_minus_1_helper(base, &x, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes $u^x-1$, where $u$ is a [`u64`] and $x$ is a [`ComplexBigExponentFloat`], rounding
    /// each part of the result: the real part to `prec_re` bits with `rm_re`, and the imaginary
    /// part to `prec_im` bits with `rm_im`. The [`ComplexBigExponentFloat`] is taken by reference.
    /// Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded value are less than, equal to, or greater than those of the exact value. Whenever a
    /// part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(u,x,p_r,p_i,m_r,m_i) = u^x-1+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(u^x-1)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(u^x-1)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(u^x-1)|\rfloor-p_r+1}$.
    /// - If $\Re(u^x-1)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(u^x-1)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(u^x-1)$, $p_i$, and $m_i$ in place of
    ///   $\Re(u^x-1)$, $p_r$, and $m_r$.
    ///
    /// If $x=a+bi$, the result is $(u^a\cos(b\ln u)-1)+u^a\sin(b\ln u)i$. The real part is accurate
    /// even if $u^a\cos(b\ln u)$ is close to 1, in which case computing the power and then
    /// subtracting 1 would lose precision. Each part is rounded only once.
    ///
    /// Special cases:
    /// - $f(u,a)=u^a-1$, even if $a$ is NaN
    /// - $f(u,-\infty+bi)=-1$, even if $b$ is NaN or infinite
    /// - $f(u,\infty+bi)=\pm\infty\pm\infty i$ if $b$ is finite and nonzero, with the signs of
    ///   $\cos(b\ln u)$ and $\sin(b\ln u)$, and $\infty+\text{NaN}i$ if $b$ is NaN or infinite
    /// - $f(u,a+bi)=\text{NaN}+\text{NaN}i$ in all other cases where $a$ or $b$ is NaN, or $b$ is
    ///   infinite
    ///
    /// The result never overflows or underflows, but the exponent of its parts may be very large.
    ///
    /// Warning: if $a$ or $b$ has an exponent $e > 0$, then $a$ is split into its integer and
    /// fractional parts, and $b\ln u$ is reduced modulo $\pi/2$, which takes about $e$ bits of $\ln
    /// u$ and $\pi$. The time and memory needed therefore grow with the exponent, without any
    /// limit.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::unsigned_pow_x_minus_1_prec_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `x`, and $e$ is the maximum of the exponents
    /// of the parts of `x` (0 if they are negative).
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
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::unsigned_pow_x_minus_1_prec_round_ref(
    ///     3, &x, 5, 20, Floor, Ceiling,
    /// );
    /// assert_eq!(z.to_string(), "-2.5-0.2230177i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::unsigned_pow_x_minus_1_prec_round_ref(
    ///     3, &x, 20, 5, Nearest, Nearest,
    /// );
    /// assert_eq!(z.to_string(), "-2.424904-0.227i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn unsigned_pow_x_minus_1_prec_round_ref(
        base: u64,
        x: &Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        unsigned_pow_x_minus_1_helper(base, x, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes $u^x-1$, where $u$ is a [`u64`] and $x$ is a [`ComplexBigExponentFloat`], rounding
    /// the real part of the result to the nearest value with `prec_re` bits, and the imaginary part
    /// to the nearest value with `prec_im` bits. The [`ComplexBigExponentFloat`] is taken by value.
    /// Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded value are less than, equal to, or greater than those of the exact value. Whenever a
    /// part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(u,x,p_r,p_i) = u^x-1+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(u^x-1)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(u^x-1)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(u^x-1)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(u^x-1)$ and $p_i$ in place of $\Re(u^x-1)$
    ///   and $p_r$.
    ///
    /// See [`ComplexBigExponentFloat::unsigned_pow_x_minus_1_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::unsigned_pow_x_minus_1_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `x`, and $e$ is the maximum of the exponents
    /// of the parts of `x` (0 if they are negative).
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
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::unsigned_pow_x_minus_1_prec(3, x.clone(), 5, 20);
    /// assert_eq!(z.to_string(), "-2.38-0.2230177i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::unsigned_pow_x_minus_1_prec(3, x, 20, 5);
    /// assert_eq!(z.to_string(), "-2.424904-0.227i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn unsigned_pow_x_minus_1_prec(
        base: u64,
        x: Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        unsigned_pow_x_minus_1_helper(base, &x, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes $u^x-1$, where $u$ is a [`u64`] and $x$ is a [`ComplexBigExponentFloat`], rounding
    /// the real part of the result to the nearest value with `prec_re` bits, and the imaginary part
    /// to the nearest value with `prec_im` bits. The [`ComplexBigExponentFloat`] is taken by
    /// reference. Two [`Ordering`]s are also returned, indicating whether the real and imaginary
    /// parts of the rounded value are less than, equal to, or greater than those of the exact
    /// value. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(u,x,p_r,p_i) = u^x-1+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(u^x-1)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(u^x-1)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(u^x-1)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(u^x-1)$ and $p_i$ in place of $\Re(u^x-1)$
    ///   and $p_r$.
    ///
    /// See [`ComplexBigExponentFloat::unsigned_pow_x_minus_1_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::unsigned_pow_x_minus_1_prec_round_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `x`, and $e$ is the maximum of the exponents
    /// of the parts of `x` (0 if they are negative).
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
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::unsigned_pow_x_minus_1_prec_ref(3, &x, 5, 20);
    /// assert_eq!(z.to_string(), "-2.38-0.2230177i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::unsigned_pow_x_minus_1_prec_ref(3, &x, 20, 5);
    /// assert_eq!(z.to_string(), "-2.424904-0.227i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn unsigned_pow_x_minus_1_prec_ref(
        base: u64,
        x: &Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        unsigned_pow_x_minus_1_helper(base, x, (prec_re, prec_im), (Nearest, Nearest))
    }
}
