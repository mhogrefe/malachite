// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::complex_big_exponent_float::exponential::ln::unrounded_ln_abs;
use crate::complex_big_exponent_float::exponential::ln_1_plus_x::*;
use crate::complex_big_exponent_float::exponential::log_base::{
    BaseWithLn, ComplexLogBase, unrounded_log_abs, unrounded_log_arg,
};
use crate::complex_float::arithmetic::square::square_prec_of;
use crate::complex_float::exponential::log_base::{
    log_arg_prec_round, special_float_base_log, special_log_real_part, with_ln_sign, with_zero_sign,
};
use crate::{ComplexFloat, Float};
use core::cmp::Ordering::{self, *};
use malachite_base::num::exponential::traits::{LogBaseOf1PlusX, LogBaseOf1PlusXAssign};
use malachite_base::rounding_modes::RoundingMode::{self, *};

// If x is zero, the result is x, or -x if b < 1, as for `Float::log_base_power_of_2_1_plus_x`.
pub(crate) fn log_1_plus_x_helper(
    x: &ComplexFloat,
    base: ComplexLogBase<'_>,
    (prec_re, prec_im): (u64, u64),
    (rm_re, rm_im): (RoundingMode, RoundingMode),
) -> (ComplexFloat, Ordering, Ordering) {
    assert_ne!(prec_re, 0);
    assert_ne!(prec_im, 0);
    let (a, b) = (&x.real, &x.imaginary);
    if *a == 0u32 && *b == 0u32 {
        let zero = if base.is_less_than_1() { -x } else { x.clone() };
        return (zero, Equal, Equal);
    }
    let base_with_ln = BaseWithLn::new(base);
    if !a.is_finite() || !b.is_finite() {
        let (imaginary, o_im) = log_arg_prec_round(a, b, &base_with_ln, prec_im, rm_im);
        return (
            ComplexFloat {
                real: special_log_real_part(x, base),
                imaginary,
            },
            Equal,
            o_im,
        );
    }
    let (big_a, big_b) = (BigExponentFloat::from(a), BigExponentFloat::from(b));
    let (terms, offsets) = abs_1_plus_squared_terms(&big_a, &big_b);
    let (real, o_re) = Float::from_big_exponent_float_prec_round(
        unrounded_log_abs(&terms, &offsets, &base_with_ln, prec_re),
        prec_re,
        rm_re,
    );
    let real = with_zero_sign(real, o_re, base);
    let sign = a.partial_cmp(&-1i32).unwrap();
    let (imaginary, o_im) = if *b == 0u32 || sign == Equal {
        // Only the sign of 1 + a matters, but a zero b has a sign.
        log_arg_prec_round(&Float::from(sign as i32), b, &base_with_ln, prec_im, rm_im)
    } else {
        let arg = |w| unrounded_arg_1_plus(&big_a, &big_b, w).round_to_prec(w).0;
        Float::from_big_exponent_float_prec_round(
            unrounded_log_arg(arg, &base_with_ln, prec_im),
            prec_im,
            rm_im,
        )
    };
    (ComplexFloat { real, imaginary }, o_re, o_im)
}

pub(crate) fn log_1_plus_x_float_base_helper(
    x: &ComplexFloat,
    base: &Float,
    precs: (u64, u64),
    rms: (RoundingMode, RoundingMode),
) -> (ComplexFloat, Ordering, Ordering) {
    let big_base = BigExponentFloat::from(base);
    match ComplexLogBase::from_big_exponent_float(&big_base) {
        Ok(base) => log_1_plus_x_helper(x, base, precs, rms),
        Err(special) => {
            assert_ne!(precs.0, 0);
            assert_ne!(precs.1, 0);
            let (a, b) = (&x.real, &x.imaginary);
            let z = special_float_base_log((a, b), base, special, || {
                if *a == 0u32 && *b == 0u32 {
                    return a.log_base_float_base_1_plus_x_prec_ref(base, 1).0;
                }
                let (terms, offsets) = abs_1_plus_squared_terms(
                    &BigExponentFloat::from(a),
                    &BigExponentFloat::from(b),
                );
                with_ln_sign(&unrounded_ln_abs(&terms, &offsets, 1))
                    .log_base_float_base_prec(base, 1)
                    .0
            });
            (z, Equal, Equal)
        }
    }
}

impl ComplexFloat {
    /// Computes $\log_b(1+x)$, where $x$ is a [`ComplexFloat`] and $b$ is a [`u64`] greater than 1,
    /// rounding each part of the result: the real part to `prec_re` bits with `rm_re`, and the
    /// imaginary part to `prec_im` bits with `rm_im`. The [`ComplexFloat`] is taken by value. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded value are less than, equal to, or greater than those of the exact value. Whenever a
    /// part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// Special cases:
    /// - If $x$ is zero, the result is $x$
    /// - If $x$ is -1, the real part is $-\infty$
    /// - If a part of $x$ is infinite, the real part is $\infty$, even if the other part is NaN
    /// - Otherwise, if a part of $x$ is NaN, both parts are NaN
    /// - If $|1+x|=1$, and $x$ is not zero, the real part is 0.0
    /// - The imaginary part is $\arg(1+x)/\ln b$, where the special cases of the argument are those
    ///   of [`ComplexFloat::arg_prec_round`], and $1+c$ is 0.0 if $c=-1$. In particular, if $c<-1$
    ///   and $d$ is zero, the sign of $d$ determines whether it is $\pi/\ln b$ or $-\pi/\ln b$
    ///
    /// The result never overflows. Each part may underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::log_base_1_plus_x_prec`] instead. If you want both parts to have the
    /// precision of the most precise part of the input, consider using
    /// [`ComplexFloat::log_base_1_plus_x_round`] instead. If both of these things are true,
    /// consider using [`log_base_1_plus_x`](LogBaseOf1PlusX::log_base_1_plus_x) instead.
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
    /// Panics if `prec_re` or `prec_im` is zero, if `base` is less than 2, or if a rounding mode is
    /// `Exact` but the corresponding part of the result cannot be represented exactly with the
    /// given precision.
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
    ///     .log_base_1_plus_x_prec_round(3, 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "1.00-1.0147095i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.log_base_1_plus_x_prec_round(3, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "1.0083599-1.00i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn log_base_1_plus_x_prec_round(
        self,
        base: u64,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        log_1_plus_x_helper(
            &self,
            ComplexLogBase::from_unsigned(base),
            (prec_re, prec_im),
            (rm_re, rm_im),
        )
    }

    /// Computes $\log_b(1+x)$, where $x$ is a [`ComplexFloat`] and $b$ is a [`u64`] greater than 1,
    /// rounding each part of the result: the real part to `prec_re` bits with `rm_re`, and the
    /// imaginary part to `prec_im` bits with `rm_im`. The [`ComplexFloat`] is taken by reference.
    /// Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded value are less than, equal to, or greater than those of the exact value. Whenever a
    /// part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// Special cases:
    /// - If $x$ is zero, the result is $x$
    /// - If $x$ is -1, the real part is $-\infty$
    /// - If a part of $x$ is infinite, the real part is $\infty$, even if the other part is NaN
    /// - Otherwise, if a part of $x$ is NaN, both parts are NaN
    /// - If $|1+x|=1$, and $x$ is not zero, the real part is 0.0
    /// - The imaginary part is $\arg(1+x)/\ln b$, where the special cases of the argument are those
    ///   of [`ComplexFloat::arg_prec_round`], and $1+c$ is 0.0 if $c=-1$. In particular, if $c<-1$
    ///   and $d$ is zero, the sign of $d$ determines whether it is $\pi/\ln b$ or $-\pi/\ln b$
    ///
    /// The result never overflows. Each part may underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::log_base_1_plus_x_prec_ref`] instead. If you want both parts to have the
    /// precision of the most precise part of the input, consider using
    /// [`ComplexFloat::log_base_1_plus_x_round_ref`] instead. If both of these things are true,
    /// consider using [`log_base_1_plus_x`](LogBaseOf1PlusX::log_base_1_plus_x) instead.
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
    /// Panics if `prec_re` or `prec_im` is zero, if `base` is less than 2, or if a rounding mode is
    /// `Exact` but the corresponding part of the result cannot be represented exactly with the
    /// given precision.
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
    /// let (z, o_re, o_im) = x.log_base_1_plus_x_prec_round_ref(3, 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "1.00-1.0147095i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.log_base_1_plus_x_prec_round_ref(3, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "1.0083599-1.00i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn log_base_1_plus_x_prec_round_ref(
        &self,
        base: u64,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        log_1_plus_x_helper(
            self,
            ComplexLogBase::from_unsigned(base),
            (prec_re, prec_im),
            (rm_re, rm_im),
        )
    }

    /// Replaces a [`ComplexFloat`] $x$ with $\log_b(1+x)$, where $b$ is a [`u64`] greater than 1,
    /// rounding each part of the result: the real part to `prec_re` bits with `rm_re`, and the
    /// imaginary part to `prec_im` bits with `rm_im`. Two [`Ordering`]s are returned, indicating
    /// whether the real and imaginary parts of the rounded value are less than, equal to, or
    /// greater than those of the exact value. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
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
    /// See [`ComplexFloat::log_base_1_plus_x_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::log_base_1_plus_x_prec_assign`] instead. If you want both parts to have the
    /// precision of the most precise part of the input, consider using
    /// [`ComplexFloat::log_base_1_plus_x_round_assign`] instead. If both of these things are true,
    /// consider using [`log_base_1_plus_x_assign`](LogBaseOf1PlusXAssign::log_base_1_plus_x_assign)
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
    /// Panics if `prec_re` or `prec_im` is zero, if `base` is less than 2, or if a rounding mode is
    /// `Exact` but the corresponding part of the result cannot be represented exactly with the
    /// given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.log_base_1_plus_x_prec_round_assign(3, 5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "1.00-1.0147095i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.log_base_1_plus_x_prec_round_assign(3, 20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "1.0083599-1.00i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    pub fn log_base_1_plus_x_prec_round_assign(
        &mut self,
        base: u64,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) = log_1_plus_x_helper(
            self,
            ComplexLogBase::from_unsigned(base),
            (prec_re, prec_im),
            (rm_re, rm_im),
        );
        (o_re, o_im)
    }

    /// Computes $\log_b(1+x)$, where $x$ is a [`ComplexFloat`] and $b$ is a [`u64`] greater than 1,
    /// rounding the real part of the result to the nearest value with `prec_re` bits, and the
    /// imaginary part to the nearest value with `prec_im` bits. The [`ComplexFloat`] is taken by
    /// value. Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts
    /// of the rounded value are less than, equal to, or greater than those of the exact value.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// See [`ComplexFloat::log_base_1_plus_x_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::log_base_1_plus_x_prec_round`] instead. If you want both parts to have the
    /// precision of the most precise part of the input, consider using
    /// [`log_base_1_plus_x`](LogBaseOf1PlusX::log_base_1_plus_x) instead.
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
    /// Panics if `prec_re` or `prec_im` is zero, or if `base` is less than 2.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().log_base_1_plus_x_prec(3, 5, 20);
    /// assert_eq!(z.to_string(), "1.00-1.0147095i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.log_base_1_plus_x_prec(3, 20, 5);
    /// assert_eq!(z.to_string(), "1.0083599-1.00i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn log_base_1_plus_x_prec(
        self,
        base: u64,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        log_1_plus_x_helper(
            &self,
            ComplexLogBase::from_unsigned(base),
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }

    /// Computes $\log_b(1+x)$, where $x$ is a [`ComplexFloat`] and $b$ is a [`u64`] greater than 1,
    /// rounding the real part of the result to the nearest value with `prec_re` bits, and the
    /// imaginary part to the nearest value with `prec_im` bits. The [`ComplexFloat`] is taken by
    /// reference. Two [`Ordering`]s are also returned, indicating whether the real and imaginary
    /// parts of the rounded value are less than, equal to, or greater than those of the exact
    /// value. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// See [`ComplexFloat::log_base_1_plus_x_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::log_base_1_plus_x_prec_round_ref`] instead. If you want both parts to have
    /// the precision of the most precise part of the input, consider using
    /// [`log_base_1_plus_x`](LogBaseOf1PlusX::log_base_1_plus_x) instead.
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
    /// Panics if `prec_re` or `prec_im` is zero, or if `base` is less than 2.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.log_base_1_plus_x_prec_ref(3, 5, 20);
    /// assert_eq!(z.to_string(), "1.00-1.0147095i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.log_base_1_plus_x_prec_ref(3, 20, 5);
    /// assert_eq!(z.to_string(), "1.0083599-1.00i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn log_base_1_plus_x_prec_ref(
        &self,
        base: u64,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        log_1_plus_x_helper(
            self,
            ComplexLogBase::from_unsigned(base),
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }

    /// Replaces a [`ComplexFloat`] $x$ with $\log_b(1+x)$, where $b$ is a [`u64`] greater than 1,
    /// rounding the real part of the result to the nearest value with `prec_re` bits, and the
    /// imaginary part to the nearest value with `prec_im` bits. Two [`Ordering`]s are returned,
    /// indicating whether the real and imaginary parts of the rounded value are less than, equal
    /// to, or greater than those of the exact value. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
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
    /// See [`ComplexFloat::log_base_1_plus_x_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::log_base_1_plus_x_prec_round_assign`] instead. If you want both parts to
    /// have the precision of the most precise part of the input, consider using
    /// [`log_base_1_plus_x_assign`](LogBaseOf1PlusXAssign::log_base_1_plus_x_assign) instead.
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
    /// Panics if `prec_re` or `prec_im` is zero, or if `base` is less than 2.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.log_base_1_plus_x_prec_assign(3, 5, 20);
    /// assert_eq!(x.to_string(), "1.00-1.0147095i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.log_base_1_plus_x_prec_assign(3, 20, 5);
    /// assert_eq!(x.to_string(), "1.0083599-1.00i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    pub fn log_base_1_plus_x_prec_assign(
        &mut self,
        base: u64,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) = log_1_plus_x_helper(
            self,
            ComplexLogBase::from_unsigned(base),
            (prec_re, prec_im),
            (Nearest, Nearest),
        );
        (o_re, o_im)
    }

    /// Computes $\log_b(1+x)$, where $x$ is a [`ComplexFloat`] and $b$ is a [`u64`] greater than 1,
    /// rounding the real part of the result with `rm_re` and the imaginary part with `rm_im`. The
    /// [`ComplexFloat`] is taken by value. Two [`Ordering`]s are also returned, indicating whether
    /// the real and imaginary parts of the rounded value are less than, equal to, or greater than
    /// those of the exact value. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of the parts of
    /// the input. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,b,m_r,m_i) = \log_b(1+x)+\varepsilon_r+\varepsilon_i i.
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
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the parts of the input.
    ///
    /// See [`ComplexFloat::log_base_1_plus_x_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::log_base_1_plus_x_prec_round`] instead. If you know you'll be using
    /// `Nearest` for both parts, consider using
    /// [`log_base_1_plus_x`](LogBaseOf1PlusX::log_base_1_plus_x) instead.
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
    /// Panics if `base` is less than 2, or if a rounding mode is `Exact` but the corresponding part
    /// of the result cannot be represented exactly with the precision of the result.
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
    /// let (z, o_re, o_im) = x.clone().log_base_1_plus_x_round(3, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "1.008359343-1.014709905i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.log_base_1_plus_x_round(3, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "1.008359343-1.014709920i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn log_base_1_plus_x_round(
        self,
        base: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = square_prec_of(&self);
        log_1_plus_x_helper(
            &self,
            ComplexLogBase::from_unsigned(base),
            (prec, prec),
            (rm_re, rm_im),
        )
    }

    /// Computes $\log_b(1+x)$, where $x$ is a [`ComplexFloat`] and $b$ is a [`u64`] greater than 1,
    /// rounding the real part of the result with `rm_re` and the imaginary part with `rm_im`. The
    /// [`ComplexFloat`] is taken by reference. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded value are less than, equal to, or
    /// greater than those of the exact value. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of the parts of
    /// the input. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,b,m_r,m_i) = \log_b(1+x)+\varepsilon_r+\varepsilon_i i.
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
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the parts of the input.
    ///
    /// See [`ComplexFloat::log_base_1_plus_x_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::log_base_1_plus_x_prec_round_ref`] instead. If you know you'll be using
    /// `Nearest` for both parts, consider using
    /// [`log_base_1_plus_x`](LogBaseOf1PlusX::log_base_1_plus_x) instead.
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
    /// Panics if `base` is less than 2, or if a rounding mode is `Exact` but the corresponding part
    /// of the result cannot be represented exactly with the precision of the result.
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
    /// let (z, o_re, o_im) = x.log_base_1_plus_x_round_ref(3, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "1.008359343-1.014709905i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.log_base_1_plus_x_round_ref(3, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "1.008359343-1.014709920i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn log_base_1_plus_x_round_ref(
        &self,
        base: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = square_prec_of(self);
        log_1_plus_x_helper(
            self,
            ComplexLogBase::from_unsigned(base),
            (prec, prec),
            (rm_re, rm_im),
        )
    }

    /// Replaces a [`ComplexFloat`] $x$ with $\log_b(1+x)$, where $b$ is a [`u64`] greater than 1,
    /// rounding the real part of the result with `rm_re` and the imaginary part with `rm_im`. Two
    /// [`Ordering`]s are returned, indicating whether the real and imaginary parts of the rounded
    /// value are less than, equal to, or greater than those of the exact value. Whenever a part of
    /// the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of the parts of
    /// the input. See [`RoundingMode`] for a description of the possible rounding modes.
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
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the parts of the input.
    ///
    /// See [`ComplexFloat::log_base_1_plus_x_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::log_base_1_plus_x_prec_round_assign`] instead. If you know you'll be using
    /// `Nearest` for both parts, consider using
    /// [`log_base_1_plus_x_assign`](LogBaseOf1PlusXAssign::log_base_1_plus_x_assign) instead.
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
    /// Panics if `base` is less than 2, or if a rounding mode is `Exact` but the corresponding part
    /// of the result cannot be represented exactly with the precision of the result.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.log_base_1_plus_x_round_assign(3, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "1.008359343-1.014709905i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.log_base_1_plus_x_round_assign(3, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "1.008359343-1.014709920i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    pub fn log_base_1_plus_x_round_assign(
        &mut self,
        base: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let prec = square_prec_of(self);
        let o_re;
        let o_im;
        (*self, o_re, o_im) = log_1_plus_x_helper(
            self,
            ComplexLogBase::from_unsigned(base),
            (prec, prec),
            (rm_re, rm_im),
        );
        (o_re, o_im)
    }
}

impl LogBaseOf1PlusX<u64> for ComplexFloat {
    type Output = Self;

    /// Computes $\log_b(1+x)$, where $x$ is a [`ComplexFloat`] taken by value, and $b$ is a [`u64`]
    /// greater than 1. Both parts of the result have the precision of the most precise part of the
    /// input, and are rounded to the nearest values of that precision.
    ///
    /// $$
    /// f(x,b) = \log_b(1+x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\log_b(1+x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed
    ///   to be 0.
    /// - If $\Re(\log_b(1+x))$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\log_b(1+x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\log_b(1+x))$ and $p_i$ in place of
    ///   $\Re(\log_b(1+x))$ and $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the parts of the input.
    ///
    /// See [`ComplexFloat::log_base_1_plus_x_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::log_base_1_plus_x_round`] instead. If you want to specify the output
    /// precisions, consider using [`ComplexFloat::log_base_1_plus_x_prec`]. If you want both of
    /// these things, consider using [`ComplexFloat::log_base_1_plus_x_prec_round`].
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
    /// Panics if `base` is less than 2.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::exponential::traits::LogBaseOf1PlusX;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     ComplexFloat::from_str("0.33333333-2.7182818i")
    ///         .unwrap()
    ///         .log_base_1_plus_x(3)
    ///         .to_string(),
    ///     "1.008359343-1.014709920i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("8.000")
    ///         .unwrap()
    ///         .log_base_1_plus_x(3)
    ///         .to_string(),
    ///     "2.0"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("1.000i")
    ///         .unwrap()
    ///         .log_base_1_plus_x(3)
    ///         .to_string(),
    ///     "0.25+0.50i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("-Infinity+2.0i")
    ///         .unwrap()
    ///         .log_base_1_plus_x(3)
    ///         .to_string(),
    ///     "Infinity+2.0i"
    /// );
    /// ```
    #[inline]
    fn log_base_1_plus_x(self, base: u64) -> Self {
        self.log_base_1_plus_x_round(base, Nearest, Nearest).0
    }
}

impl LogBaseOf1PlusX<u64> for &ComplexFloat {
    type Output = ComplexFloat;

    /// Computes $\log_b(1+x)$, where $x$ is a [`ComplexFloat`] taken by reference, and $b$ is a
    /// [`u64`] greater than 1. Both parts of the result have the precision of the most precise part
    /// of the input, and are rounded to the nearest values of that precision.
    ///
    /// $$
    /// f(x,b) = \log_b(1+x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\log_b(1+x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed
    ///   to be 0.
    /// - If $\Re(\log_b(1+x))$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\log_b(1+x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\log_b(1+x))$ and $p_i$ in place of
    ///   $\Re(\log_b(1+x))$ and $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the parts of the input.
    ///
    /// See [`ComplexFloat::log_base_1_plus_x_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::log_base_1_plus_x_round`] instead. If you want to specify the output
    /// precisions, consider using [`ComplexFloat::log_base_1_plus_x_prec`]. If you want both of
    /// these things, consider using [`ComplexFloat::log_base_1_plus_x_prec_round`].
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
    /// Panics if `base` is less than 2.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::exponential::traits::LogBaseOf1PlusX;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("0.33333333-2.7182818i").unwrap())
    ///         .log_base_1_plus_x(3)
    ///         .to_string(),
    ///     "1.008359343-1.014709920i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("8.000").unwrap())
    ///         .log_base_1_plus_x(3)
    ///         .to_string(),
    ///     "2.0"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("1.000i").unwrap())
    ///         .log_base_1_plus_x(3)
    ///         .to_string(),
    ///     "0.25+0.50i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("-Infinity+2.0i").unwrap())
    ///         .log_base_1_plus_x(3)
    ///         .to_string(),
    ///     "Infinity+2.0i"
    /// );
    /// ```
    #[inline]
    fn log_base_1_plus_x(self, base: u64) -> ComplexFloat {
        self.log_base_1_plus_x_round_ref(base, Nearest, Nearest).0
    }
}

impl LogBaseOf1PlusXAssign<u64> for ComplexFloat {
    /// Replaces a [`ComplexFloat`] $x$ with $\log_b(1+x)$, where $b$ is a [`u64`] greater than 1.
    /// Both parts of the result have the precision of the most precise part of the input, and are
    /// rounded to the nearest values of that precision.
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
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the parts of the input.
    ///
    /// See [`ComplexFloat::log_base_1_plus_x_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::log_base_1_plus_x_round_assign`] instead. If you want to specify the output
    /// precisions, consider using [`ComplexFloat::log_base_1_plus_x_prec_assign`]. If you want both
    /// of these things, consider using [`ComplexFloat::log_base_1_plus_x_prec_round_assign`].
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
    /// Panics if `base` is less than 2.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::exponential::traits::LogBaseOf1PlusXAssign;
    /// use malachite_float::ComplexFloat;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// x.log_base_1_plus_x_assign(3);
    /// assert_eq!(x.to_string(), "1.008359343-1.014709920i");
    /// ```
    #[inline]
    fn log_base_1_plus_x_assign(&mut self, base: u64) {
        self.log_base_1_plus_x_round_assign(base, Nearest, Nearest);
    }
}
