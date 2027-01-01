// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::exponential::ln_1_plus_x::*;
use crate::complex_big_exponent_float::exponential::log_base::*;
use core::cmp::Ordering::{self, *};
use malachite_base::rounding_modes::RoundingMode::{self, *};

pub(crate) fn log_1_plus_x_helper(
    x: &ComplexBigExponentFloat,
    base: ComplexLogBase<'_>,
    (prec_re, prec_im): (u64, u64),
    (rm_re, rm_im): (RoundingMode, RoundingMode),
) -> (ComplexBigExponentFloat, Ordering, Ordering) {
    assert_ne!(prec_re, 0);
    assert_ne!(prec_im, 0);
    let (a, b) = (&x.real, &x.imaginary);
    let base_with_ln = BaseWithLn::new(base);
    if !a.is_finite() || !b.is_finite() {
        let (imaginary, o_im) = unrounded_log_arg(|w| x.arg_prec_ref(w).0, &base_with_ln, prec_im)
            .round_to_prec_round(prec_im, rm_im);
        return (
            ComplexBigExponentFloat {
                real: special_log_real_part(x, base),
                imaginary,
            },
            Equal,
            o_im,
        );
    }
    let (terms, offsets) = abs_1_plus_squared_terms(a, b);
    let (real, o_re) = unrounded_log_abs(&terms, &offsets, &base_with_ln, prec_re)
        .round_to_prec_round(prec_re, rm_re);
    let sign = a.partial_cmp(&-1i32).unwrap();
    let arg = |w| {
        if *b == 0u32 || sign == Equal {
            // Only the sign of 1 + a matters.
            b.atan2_prec_ref_val(BigExponentFloat::from(sign as i32), w)
                .0
        } else {
            unrounded_arg_1_plus(a, b, w).round_to_prec(w).0
        }
    };
    let (imaginary, o_im) =
        unrounded_log_arg(arg, &base_with_ln, prec_im).round_to_prec_round(prec_im, rm_im);
    (ComplexBigExponentFloat { real, imaginary }, o_re, o_im)
}

pub(crate) fn log_1_plus_x_float_base_helper(
    x: &ComplexBigExponentFloat,
    base: &BigExponentFloat,
    precs: (u64, u64),
    rms: (RoundingMode, RoundingMode),
) -> (ComplexBigExponentFloat, Ordering, Ordering) {
    match ComplexLogBase::from_big_exponent_float(base) {
        Ok(base) => log_1_plus_x_helper(x, base, precs, rms),
        Err(special) => {
            assert_ne!(precs.0, 0);
            assert_ne!(precs.1, 0);
            let is_zero = x.real == -1i32 && x.imaginary == 0u32;
            let z = special_base_log((&x.real, &x.imaginary), is_zero, special);
            (z, Equal, Equal)
        }
    }
}

impl ComplexBigExponentFloat {
    /// Computes $\log_b(1+x)$, where $x$ is a [`ComplexBigExponentFloat`] and $b$ is a [`u64`]
    /// greater than 1, rounding each part of the result: the real part to `prec_re` bits with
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
    /// Special cases:
    /// - If $x$ is -1, the real part is $-\infty$
    /// - If a part of $x$ is infinite, the real part is $\infty$, even if the other part is NaN
    /// - Otherwise, if a part of $x$ is NaN, both parts are NaN
    /// - The imaginary part is $\arg(1+x)/\ln b$, where the special cases of the argument are those
    ///   of [`ComplexBigExponentFloat::arg_prec_round`]. In particular, it is $\pi/\ln b$ if $x$ is
    ///   real and less than -1
    ///
    /// The result never overflows or underflows.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::log_base_1_plus_x_prec`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x
    ///     .clone()
    ///     .log_base_1_plus_x_prec_round(3, 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "1.0-1.01471i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.log_base_1_plus_x_prec_round(3, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "1.0083599-1.0i");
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

    /// Computes $\log_b(1+x)$, where $x$ is a [`ComplexBigExponentFloat`] and $b$ is a [`u64`]
    /// greater than 1, rounding each part of the result: the real part to `prec_re` bits with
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
    /// Special cases:
    /// - If $x$ is -1, the real part is $-\infty$
    /// - If a part of $x$ is infinite, the real part is $\infty$, even if the other part is NaN
    /// - Otherwise, if a part of $x$ is NaN, both parts are NaN
    /// - The imaginary part is $\arg(1+x)/\ln b$, where the special cases of the argument are those
    ///   of [`ComplexBigExponentFloat::arg_prec_round`]. In particular, it is $\pi/\ln b$ if $x$ is
    ///   real and less than -1
    ///
    /// The result never overflows or underflows.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::log_base_1_plus_x_prec_ref`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.log_base_1_plus_x_prec_round_ref(3, 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "1.0-1.01471i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.log_base_1_plus_x_prec_round_ref(3, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "1.0083599-1.0i");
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

    /// Replaces a [`ComplexBigExponentFloat`] $x$ with $\log_b(1+x)$, where $b$ is a [`u64`]
    /// greater than 1, rounding each part of the result: the real part to `prec_re` bits with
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
    /// See [`ComplexBigExponentFloat::log_base_1_plus_x_prec_round`] for the special cases.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::log_base_1_plus_x_prec_assign`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.log_base_1_plus_x_prec_round_assign(3, 5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "1.0-1.01471i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.log_base_1_plus_x_prec_round_assign(3, 20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "1.0083599-1.0i");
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

    /// Computes $\log_b(1+x)$, where $x$ is a [`ComplexBigExponentFloat`] and $b$ is a [`u64`]
    /// greater than 1, rounding the real part of the result to the nearest value with `prec_re`
    /// bits, and the imaginary part to the nearest value with `prec_im` bits. The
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
    /// See [`ComplexBigExponentFloat::log_base_1_plus_x_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::log_base_1_plus_x_prec_round`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().log_base_1_plus_x_prec(3, 5, 20);
    /// assert_eq!(z.to_string(), "1.0-1.01471i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.log_base_1_plus_x_prec(3, 20, 5);
    /// assert_eq!(z.to_string(), "1.0083599-1.0i");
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

    /// Computes $\log_b(1+x)$, where $x$ is a [`ComplexBigExponentFloat`] and $b$ is a [`u64`]
    /// greater than 1, rounding the real part of the result to the nearest value with `prec_re`
    /// bits, and the imaginary part to the nearest value with `prec_im` bits. The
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
    /// See [`ComplexBigExponentFloat::log_base_1_plus_x_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::log_base_1_plus_x_prec_round_ref`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.log_base_1_plus_x_prec_ref(3, 5, 20);
    /// assert_eq!(z.to_string(), "1.0-1.01471i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.log_base_1_plus_x_prec_ref(3, 20, 5);
    /// assert_eq!(z.to_string(), "1.0083599-1.0i");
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

    /// Replaces a [`ComplexBigExponentFloat`] $x$ with $\log_b(1+x)$, where $b$ is a [`u64`]
    /// greater than 1, rounding the real part of the result to the nearest value with `prec_re`
    /// bits, and the imaginary part to the nearest value with `prec_im` bits. Two [`Ordering`]s are
    /// returned, indicating whether the real and imaginary parts of the rounded value are less
    /// than, equal to, or greater than those of the exact value. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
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
    /// See [`ComplexBigExponentFloat::log_base_1_plus_x_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::log_base_1_plus_x_prec_round_assign`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.log_base_1_plus_x_prec_assign(3, 5, 20);
    /// assert_eq!(x.to_string(), "1.0-1.01471i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.log_base_1_plus_x_prec_assign(3, 20, 5);
    /// assert_eq!(x.to_string(), "1.0083599-1.0i");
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
}
