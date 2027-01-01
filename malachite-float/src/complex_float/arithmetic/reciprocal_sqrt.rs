// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::complex_big_exponent_float::arithmetic::reciprocal_sqrt::unrounded_reciprocal_sqrt;
use crate::complex_big_exponent_float::rounding::round_with_signed_zeros;
use crate::complex_float::arithmetic::square::square_prec_of;
use crate::{ComplexFloat, Float};
use core::cmp::Ordering::{self, *};
use malachite_base::num::arithmetic::traits::{NegAssign, ReciprocalSqrt, ReciprocalSqrtAssign};
use malachite_base::num::basic::traits::{Infinity, NaN, NegativeInfinity, NegativeZero, Zero};
use malachite_base::rounding_modes::RoundingMode::{self, *};

// x^(-1 / 2), where x = a + bi is zero or has a part that is infinite or NaN.
//
// If x is zero, its argument t is 0 or pi with the sign of b, and the parts of the result are those
// of infinity times e^(-it / 2).
fn special_reciprocal_sqrt(a: &Float, b: &Float) -> ComplexFloat {
    let (zero, infinity) = if b.is_sign_negative() {
        (Float::ZERO, Float::INFINITY)
    } else {
        (Float::NEGATIVE_ZERO, Float::NEGATIVE_INFINITY)
    };
    let (real, imaginary) = if a.is_infinite() || b.is_infinite() {
        let is_nan = a.is_nan() || b.is_nan();
        (Float::ZERO, if is_nan { Float::ZERO } else { zero })
    } else if a.is_nan() || b.is_nan() {
        (Float::NAN, Float::NAN)
    } else if a.is_sign_negative() {
        (Float::ZERO, infinity)
    } else {
        (Float::INFINITY, zero)
    };
    ComplexFloat { real, imaginary }
}

fn reciprocal_sqrt_helper(
    x: &ComplexFloat,
    (prec_re, prec_im): (u64, u64),
    rms: (RoundingMode, RoundingMode),
) -> (ComplexFloat, Ordering, Ordering) {
    assert_ne!(prec_re, 0);
    assert_ne!(prec_im, 0);
    let (a, b) = (&x.real, &x.imaginary);
    if !a.is_finite() || !b.is_finite() || *a == 0u32 && *b == 0u32 {
        return (special_reciprocal_sqrt(a, b), Equal, Equal);
    }
    let mut z = unrounded_reciprocal_sqrt(
        &BigExponentFloat::from(a),
        &BigExponentFloat::from(b),
        (prec_re, prec_im),
    );
    let negative = b.is_sign_negative();
    if !negative {
        z.imaginary.neg_assign();
    }
    let zeros = ComplexFloat {
        real: Float::ZERO,
        imaginary: if negative {
            Float::ZERO
        } else {
            Float::NEGATIVE_ZERO
        },
    };
    round_with_signed_zeros(z, zeros, (prec_re, prec_im), rms)
}

impl ComplexFloat {
    /// Takes the reciprocal of the square root of a [`ComplexFloat`], rounding each part of the
    /// result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im`
    /// bits with `rm_im`. The [`ComplexFloat`] is taken by value. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded result are less
    /// than, equal to, or greater than those of the exact result. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = 1/\sqrt x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(1/\sqrt x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed
    ///   to be 0.
    /// - If $\Re(1/\sqrt x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(1/\sqrt x)|\rfloor-p_r+1}$.
    /// - If $\Re(1/\sqrt x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re(1/\sqrt x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(1/\sqrt x)$, $p_i$, and $m_i$ in place of
    ///   $\Re(1/\sqrt x)$, $p_r$, and $m_r$.
    ///
    /// This is the reciprocal of the principal square root, and its real part is never negative.
    /// The branch cut is the negative real axis: the sign of the imaginary part of the result is
    /// always opposite to that of $b$, even if $b$ is a zero. If $x=a+bi$, let
    /// $u=\sqrt{(|x|+|a|)/2}/|x|$ and $v=|b|/(2u|x|^2)$. If $a\geq 0$, the result is $u\pm vi$, and
    /// if $a<0$, it is $v\pm ui$, where the sign is opposite to that of $b$. Each part is rounded
    /// only once.
    ///
    /// Special cases:
    /// - $f(0.0\pm0.0i)=\infty\mp0.0i$
    /// - $f(-0.0\pm0.0i)=0.0\mp\infty i$
    /// - $f(a+bi)=0.0\mp0.0i$ if $a$ or $b$ is infinite and neither is NaN; the imaginary part has
    ///   the opposite sign of $b$
    /// - $f(a+bi)=0.0+0.0i$ if $a$ or $b$ is infinite and the other one is NaN
    /// - $f(a+bi)=\text{NaN}+\text{NaN}i$ in all other cases where $a$ or $b$ is NaN
    ///
    /// These are the special cases of $x^{-1/2}$: see [`ComplexFloat::root_s_prec_round`]. If $x$
    /// is zero, they are not those of the reciprocal of the square root.
    ///
    /// If $x$ is real and positive, the imaginary part is a zero with the opposite sign of that of
    /// $x$. If $x$ is real and negative, the real part is 0.0.
    ///
    /// Overflow is not possible. If the absolute values of $a$ and $b$ are very different, the
    /// smaller part of the result may underflow, which is handled as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::reciprocal_sqrt_prec`] instead. If you want both parts to have the precision
    /// of the most precise part of the input, consider using
    /// [`ComplexFloat::reciprocal_sqrt_round`] instead. If both of these things are true, consider
    /// using [`reciprocal_sqrt`](ReciprocalSqrt::reciprocal_sqrt) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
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
    /// // (1 + i)^2 = 2i, and 1 / (1 + i) = 1/2 - i/2
    /// let x = ComplexFloat::from_str("2.0i").unwrap();
    /// let (z, o_re, o_im) = x.reciprocal_sqrt_prec_round(1, 1, Exact, Exact);
    /// assert_eq!(z.to_string(), "0.50-0.50i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Equal);
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().reciprocal_sqrt_prec_round(5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.438+0.40043783i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.reciprocal_sqrt_prec_round(20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.45254135+0.406i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn reciprocal_sqrt_prec_round(
        self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        reciprocal_sqrt_helper(&self, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Takes the reciprocal of the square root of a [`ComplexFloat`], rounding each part of the
    /// result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im`
    /// bits with `rm_im`. The [`ComplexFloat`] is taken by reference. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded result are less
    /// than, equal to, or greater than those of the exact result. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = 1/\sqrt x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(1/\sqrt x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed
    ///   to be 0.
    /// - If $\Re(1/\sqrt x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(1/\sqrt x)|\rfloor-p_r+1}$.
    /// - If $\Re(1/\sqrt x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re(1/\sqrt x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(1/\sqrt x)$, $p_i$, and $m_i$ in place of
    ///   $\Re(1/\sqrt x)$, $p_r$, and $m_r$.
    ///
    /// This is the reciprocal of the principal square root, and its real part is never negative.
    /// The branch cut is the negative real axis: the sign of the imaginary part of the result is
    /// always opposite to that of $b$, even if $b$ is a zero. If $x=a+bi$, let
    /// $u=\sqrt{(|x|+|a|)/2}/|x|$ and $v=|b|/(2u|x|^2)$. If $a\geq 0$, the result is $u\pm vi$, and
    /// if $a<0$, it is $v\pm ui$, where the sign is opposite to that of $b$. Each part is rounded
    /// only once.
    ///
    /// Special cases:
    /// - $f(0.0\pm0.0i)=\infty\mp0.0i$
    /// - $f(-0.0\pm0.0i)=0.0\mp\infty i$
    /// - $f(a+bi)=0.0\mp0.0i$ if $a$ or $b$ is infinite and neither is NaN; the imaginary part has
    ///   the opposite sign of $b$
    /// - $f(a+bi)=0.0+0.0i$ if $a$ or $b$ is infinite and the other one is NaN
    /// - $f(a+bi)=\text{NaN}+\text{NaN}i$ in all other cases where $a$ or $b$ is NaN
    ///
    /// These are the special cases of $x^{-1/2}$: see [`ComplexFloat::root_s_prec_round`]. If $x$
    /// is zero, they are not those of the reciprocal of the square root.
    ///
    /// If $x$ is real and positive, the imaginary part is a zero with the opposite sign of that of
    /// $x$. If $x$ is real and negative, the real part is 0.0.
    ///
    /// Overflow is not possible. If the absolute values of $a$ and $b$ are very different, the
    /// smaller part of the result may underflow, which is handled as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::reciprocal_sqrt_prec_ref`] instead. If you want both parts to have the
    /// precision of the most precise part of the input, consider using
    /// [`ComplexFloat::reciprocal_sqrt_round_ref`] instead. If both of these things are true,
    /// consider using [`reciprocal_sqrt`](ReciprocalSqrt::reciprocal_sqrt) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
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
    /// // (1 + i)^2 = 2i, and 1 / (1 + i) = 1/2 - i/2
    /// let x = ComplexFloat::from_str("2.0i").unwrap();
    /// let (z, o_re, o_im) = x.reciprocal_sqrt_prec_round_ref(1, 1, Exact, Exact);
    /// assert_eq!(z.to_string(), "0.50-0.50i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Equal);
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.reciprocal_sqrt_prec_round_ref(5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.438+0.40043783i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.reciprocal_sqrt_prec_round_ref(20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.45254135+0.406i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn reciprocal_sqrt_prec_round_ref(
        &self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        reciprocal_sqrt_helper(self, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Replaces a [`ComplexFloat`] with the reciprocal of its square root, rounding each part of
    /// the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`. Two [`Ordering`]s are returned, indicating whether the real and
    /// imaginary parts of the rounded result are less than, equal to, or greater than those of the
    /// exact result. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets 1/\sqrt x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(1/\sqrt x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed
    ///   to be 0.
    /// - If $\Re(1/\sqrt x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(1/\sqrt x)|\rfloor-p_r+1}$.
    /// - If $\Re(1/\sqrt x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re(1/\sqrt x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(1/\sqrt x)$, $p_i$, and $m_i$ in place of
    ///   $\Re(1/\sqrt x)$, $p_r$, and $m_r$.
    ///
    /// See [`ComplexFloat::reciprocal_sqrt_prec_round`] for the branch cut, the special cases, and
    /// underflow.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::reciprocal_sqrt_prec_assign`] instead. If you want both parts to have the
    /// precision of the most precise part of the input, consider using
    /// [`ComplexFloat::reciprocal_sqrt_round_assign`] instead. If both of these things are true,
    /// consider using [`reciprocal_sqrt_assign`](ReciprocalSqrtAssign::reciprocal_sqrt_assign)
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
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
    /// // (1 + i)^2 = 2i, and 1 / (1 + i) = 1/2 - i/2
    /// let mut x = ComplexFloat::from_str("2.0i").unwrap();
    /// let (o_re, o_im) = x.reciprocal_sqrt_prec_round_assign(1, 1, Exact, Exact);
    /// assert_eq!(x.to_string(), "0.50-0.50i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Equal);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.reciprocal_sqrt_prec_round_assign(5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "0.438+0.40043783i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.reciprocal_sqrt_prec_round_assign(20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "0.45254135+0.406i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    pub fn reciprocal_sqrt_prec_round_assign(
        &mut self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) = reciprocal_sqrt_helper(self, (prec_re, prec_im), (rm_re, rm_im));
        (o_re, o_im)
    }

    /// Takes the reciprocal of the square root of a [`ComplexFloat`], rounding the real part of the
    /// result to the nearest value with `prec_re` bits, and the imaginary part to the nearest value
    /// with `prec_im` bits. The [`ComplexFloat`] is taken by value. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded result are less
    /// than, equal to, or greater than those of the exact result. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,p_r,p_i) = 1/\sqrt x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(1/\sqrt x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed
    ///   to be 0.
    /// - If $\Re(1/\sqrt x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(1/\sqrt x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(1/\sqrt x)$ and $p_i$ in place of
    ///   $\Re(1/\sqrt x)$ and $p_r$.
    ///
    /// See [`ComplexFloat::reciprocal_sqrt_prec_round`] for the branch cut, the special cases, and
    /// underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::reciprocal_sqrt_prec_round`] instead. If you want both parts to have the
    /// precision of the most precise part of the input, consider using
    /// [`reciprocal_sqrt`](ReciprocalSqrt::reciprocal_sqrt) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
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
    /// let (z, o_re, o_im) = x.clone().reciprocal_sqrt_prec(5, 20);
    /// assert_eq!(z.to_string(), "0.453+0.40043783i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.reciprocal_sqrt_prec(20, 5);
    /// assert_eq!(z.to_string(), "0.45254135+0.406i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn reciprocal_sqrt_prec(self, prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        reciprocal_sqrt_helper(&self, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Takes the reciprocal of the square root of a [`ComplexFloat`], rounding the real part of the
    /// result to the nearest value with `prec_re` bits, and the imaginary part to the nearest value
    /// with `prec_im` bits. The [`ComplexFloat`] is taken by reference. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded result are less
    /// than, equal to, or greater than those of the exact result. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,p_r,p_i) = 1/\sqrt x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(1/\sqrt x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed
    ///   to be 0.
    /// - If $\Re(1/\sqrt x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(1/\sqrt x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(1/\sqrt x)$ and $p_i$ in place of
    ///   $\Re(1/\sqrt x)$ and $p_r$.
    ///
    /// See [`ComplexFloat::reciprocal_sqrt_prec_round`] for the branch cut, the special cases, and
    /// underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::reciprocal_sqrt_prec_round_ref`] instead. If you want both parts to have the
    /// precision of the most precise part of the input, consider using
    /// [`reciprocal_sqrt`](ReciprocalSqrt::reciprocal_sqrt) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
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
    /// let (z, o_re, o_im) = x.reciprocal_sqrt_prec_ref(5, 20);
    /// assert_eq!(z.to_string(), "0.453+0.40043783i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.reciprocal_sqrt_prec_ref(20, 5);
    /// assert_eq!(z.to_string(), "0.45254135+0.406i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn reciprocal_sqrt_prec_ref(
        &self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        reciprocal_sqrt_helper(self, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Replaces a [`ComplexFloat`] with the reciprocal of its square root, rounding the real part
    /// of the result to the nearest value with `prec_re` bits, and the imaginary part to the
    /// nearest value with `prec_im` bits. Two [`Ordering`]s are returned, indicating whether the
    /// real and imaginary parts of the rounded result are less than, equal to, or greater than
    /// those of the exact result. Whenever a part of the result is NaN, its [`Ordering`] is
    /// `Equal`.
    ///
    /// $$
    /// x \gets 1/\sqrt x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(1/\sqrt x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed
    ///   to be 0.
    /// - If $\Re(1/\sqrt x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(1/\sqrt x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(1/\sqrt x)$ and $p_i$ in place of
    ///   $\Re(1/\sqrt x)$ and $p_r$.
    ///
    /// See [`ComplexFloat::reciprocal_sqrt_prec_round`] for the branch cut, the special cases, and
    /// underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::reciprocal_sqrt_prec_round_assign`] instead. If you want both parts to have
    /// the precision of the most precise part of the input, consider using
    /// [`reciprocal_sqrt_assign`](ReciprocalSqrtAssign::reciprocal_sqrt_assign) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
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
    /// let (o_re, o_im) = x.reciprocal_sqrt_prec_assign(5, 20);
    /// assert_eq!(x.to_string(), "0.453+0.40043783i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.reciprocal_sqrt_prec_assign(20, 5);
    /// assert_eq!(x.to_string(), "0.45254135+0.406i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    pub fn reciprocal_sqrt_prec_assign(
        &mut self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) = reciprocal_sqrt_helper(self, (prec_re, prec_im), (Nearest, Nearest));
        (o_re, o_im)
    }

    /// Takes the reciprocal of the square root of a [`ComplexFloat`], rounding the real part of the
    /// result with `rm_re` and the imaginary part with `rm_im`. The [`ComplexFloat`] is taken by
    /// value. Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts
    /// of the rounded result are less than, equal to, or greater than those of the exact result.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of the parts of
    /// the input. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,m_r,m_i) = 1/\sqrt x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(1/\sqrt x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed
    ///   to be 0.
    /// - If $\Re(1/\sqrt x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(1/\sqrt x)|\rfloor-p_r+1}$.
    /// - If $\Re(1/\sqrt x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re(1/\sqrt x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(1/\sqrt x)$, $p_i$, and $m_i$ in place of
    ///   $\Re(1/\sqrt x)$, $p_r$, and $m_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the parts of the input.
    ///
    /// See [`ComplexFloat::reciprocal_sqrt_prec_round`] for the branch cut, the special cases, and
    /// underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::reciprocal_sqrt_prec_round`] instead. If you know you'll be using `Nearest`
    /// for both parts, consider using [`reciprocal_sqrt`](ReciprocalSqrt::reciprocal_sqrt) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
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
    /// let (z, o_re, o_im) = x.clone().reciprocal_sqrt_round(Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.4525415748+0.4004377946i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.reciprocal_sqrt_round(Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.4525415786+0.4004377909i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn reciprocal_sqrt_round(
        self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = square_prec_of(&self);
        reciprocal_sqrt_helper(&self, (prec, prec), (rm_re, rm_im))
    }

    /// Takes the reciprocal of the square root of a [`ComplexFloat`], rounding the real part of the
    /// result with `rm_re` and the imaginary part with `rm_im`. The [`ComplexFloat`] is taken by
    /// reference. Two [`Ordering`]s are also returned, indicating whether the real and imaginary
    /// parts of the rounded result are less than, equal to, or greater than those of the exact
    /// result. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of the parts of
    /// the input. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,m_r,m_i) = 1/\sqrt x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(1/\sqrt x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed
    ///   to be 0.
    /// - If $\Re(1/\sqrt x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(1/\sqrt x)|\rfloor-p_r+1}$.
    /// - If $\Re(1/\sqrt x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re(1/\sqrt x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(1/\sqrt x)$, $p_i$, and $m_i$ in place of
    ///   $\Re(1/\sqrt x)$, $p_r$, and $m_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the parts of the input.
    ///
    /// See [`ComplexFloat::reciprocal_sqrt_prec_round`] for the branch cut, the special cases, and
    /// underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::reciprocal_sqrt_prec_round_ref`] instead. If you know you'll be using
    /// `Nearest` for both parts, consider using
    /// [`reciprocal_sqrt`](ReciprocalSqrt::reciprocal_sqrt) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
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
    /// let (z, o_re, o_im) = x.reciprocal_sqrt_round_ref(Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.4525415748+0.4004377946i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.reciprocal_sqrt_round_ref(Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.4525415786+0.4004377909i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn reciprocal_sqrt_round_ref(
        &self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = square_prec_of(self);
        reciprocal_sqrt_helper(self, (prec, prec), (rm_re, rm_im))
    }

    /// Replaces a [`ComplexFloat`] with the reciprocal of its square root, rounding the real part
    /// of the result with `rm_re` and the imaginary part with `rm_im`. Two [`Ordering`]s are
    /// returned, indicating whether the real and imaginary parts of the rounded result are less
    /// than, equal to, or greater than those of the exact result. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of the parts of
    /// the input. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets 1/\sqrt x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(1/\sqrt x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed
    ///   to be 0.
    /// - If $\Re(1/\sqrt x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(1/\sqrt x)|\rfloor-p_r+1}$.
    /// - If $\Re(1/\sqrt x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re(1/\sqrt x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(1/\sqrt x)$, $p_i$, and $m_i$ in place of
    ///   $\Re(1/\sqrt x)$, $p_r$, and $m_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the parts of the input.
    ///
    /// See [`ComplexFloat::reciprocal_sqrt_prec_round`] for the branch cut, the special cases, and
    /// underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::reciprocal_sqrt_prec_round_assign`] instead. If you know you'll be using
    /// `Nearest` for both parts, consider using
    /// [`reciprocal_sqrt_assign`](ReciprocalSqrtAssign::reciprocal_sqrt_assign) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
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
    /// let (o_re, o_im) = x.reciprocal_sqrt_round_assign(Floor, Ceiling);
    /// assert_eq!(x.to_string(), "0.4525415748+0.4004377946i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.reciprocal_sqrt_round_assign(Nearest, Nearest);
    /// assert_eq!(x.to_string(), "0.4525415786+0.4004377909i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    pub fn reciprocal_sqrt_round_assign(
        &mut self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let prec = square_prec_of(self);
        let o_re;
        let o_im;
        (*self, o_re, o_im) = reciprocal_sqrt_helper(self, (prec, prec), (rm_re, rm_im));
        (o_re, o_im)
    }
}

impl ReciprocalSqrt for ComplexFloat {
    type Output = Self;

    /// Takes the reciprocal of the square root of a [`ComplexFloat`], taking it by value. Both
    /// parts of the result have the precision of the most precise part of the input, and are
    /// rounded to the nearest values of that precision.
    ///
    /// $$
    /// f(x) = 1/\sqrt x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(1/\sqrt x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed
    ///   to be 0.
    /// - If $\Re(1/\sqrt x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(1/\sqrt x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(1/\sqrt x)$ and $p_i$ in place of
    ///   $\Re(1/\sqrt x)$ and $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the parts of the input.
    ///
    /// See [`ComplexFloat::reciprocal_sqrt_prec_round`] for the branch cut, the special cases, and
    /// underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::reciprocal_sqrt_round`] instead. If you want to specify the output
    /// precisions, consider using [`ComplexFloat::reciprocal_sqrt_prec`]. If you want both of these
    /// things, consider using [`ComplexFloat::reciprocal_sqrt_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::ReciprocalSqrt;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     ComplexFloat::from_str("0.33333333-2.7182818i")
    ///         .unwrap()
    ///         .reciprocal_sqrt()
    ///         .to_string(),
    ///     "0.4525415786+0.4004377909i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("2.0i")
    ///         .unwrap()
    ///         .reciprocal_sqrt()
    ///         .to_string(),
    ///     "0.50-0.50i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("-4.0")
    ///         .unwrap()
    ///         .reciprocal_sqrt()
    ///         .to_string(),
    ///     "-0.50i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("-4.0-0.0i")
    ///         .unwrap()
    ///         .reciprocal_sqrt()
    ///         .to_string(),
    ///     "0.50i"
    /// );
    /// ```
    #[inline]
    fn reciprocal_sqrt(self) -> Self {
        self.reciprocal_sqrt_round(Nearest, Nearest).0
    }
}

impl ReciprocalSqrt for &ComplexFloat {
    type Output = ComplexFloat;

    /// Takes the reciprocal of the square root of a [`ComplexFloat`], taking it by reference. Both
    /// parts of the result have the precision of the most precise part of the input, and are
    /// rounded to the nearest values of that precision.
    ///
    /// $$
    /// f(x) = 1/\sqrt x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(1/\sqrt x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed
    ///   to be 0.
    /// - If $\Re(1/\sqrt x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(1/\sqrt x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(1/\sqrt x)$ and $p_i$ in place of
    ///   $\Re(1/\sqrt x)$ and $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the parts of the input.
    ///
    /// See [`ComplexFloat::reciprocal_sqrt_prec_round`] for the branch cut, the special cases, and
    /// underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::reciprocal_sqrt_round`] instead. If you want to specify the output
    /// precisions, consider using [`ComplexFloat::reciprocal_sqrt_prec`]. If you want both of these
    /// things, consider using [`ComplexFloat::reciprocal_sqrt_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::ReciprocalSqrt;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("0.33333333-2.7182818i").unwrap())
    ///         .reciprocal_sqrt()
    ///         .to_string(),
    ///     "0.4525415786+0.4004377909i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("2.0i").unwrap())
    ///         .reciprocal_sqrt()
    ///         .to_string(),
    ///     "0.50-0.50i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("-4.0").unwrap())
    ///         .reciprocal_sqrt()
    ///         .to_string(),
    ///     "-0.50i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("-4.0-0.0i").unwrap())
    ///         .reciprocal_sqrt()
    ///         .to_string(),
    ///     "0.50i"
    /// );
    /// ```
    #[inline]
    fn reciprocal_sqrt(self) -> ComplexFloat {
        self.reciprocal_sqrt_round_ref(Nearest, Nearest).0
    }
}

impl ReciprocalSqrtAssign for ComplexFloat {
    /// Replaces a [`ComplexFloat`] with the reciprocal of its square root. Both parts of the result
    /// have the precision of the most precise part of the input, and are rounded to the nearest
    /// values of that precision.
    ///
    /// $$
    /// x \gets 1/\sqrt x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(1/\sqrt x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed
    ///   to be 0.
    /// - If $\Re(1/\sqrt x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(1/\sqrt x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(1/\sqrt x)$ and $p_i$ in place of
    ///   $\Re(1/\sqrt x)$ and $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the parts of the input.
    ///
    /// See [`ComplexFloat::reciprocal_sqrt_prec_round`] for the branch cut, the special cases, and
    /// underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::reciprocal_sqrt_round_assign`] instead. If you want to specify the output
    /// precisions, consider using [`ComplexFloat::reciprocal_sqrt_prec_assign`]. If you want both
    /// of these things, consider using [`ComplexFloat::reciprocal_sqrt_prec_round_assign`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::ReciprocalSqrtAssign;
    /// use malachite_float::ComplexFloat;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// x.reciprocal_sqrt_assign();
    /// assert_eq!(x.to_string(), "0.4525415786+0.4004377909i");
    /// ```
    #[inline]
    fn reciprocal_sqrt_assign(&mut self) {
        self.reciprocal_sqrt_round_assign(Nearest, Nearest);
    }
}
