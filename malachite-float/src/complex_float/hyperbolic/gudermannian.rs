// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::complex_big_exponent_float::hyperbolic::gudermannian_parts::{
    GudermannianParts, unrounded_gudermannian,
};
use crate::complex_float::arithmetic::pow_integer::signed_zero;
use crate::complex_float::arithmetic::square::square_prec_of;
use crate::complex_float::exponential::exp::clamped_real_part;
use crate::{ComplexFloat, Float};
use core::cmp::Ordering;
use core::cmp::Ordering::Equal;
use malachite_base::num::hyperbolic::traits::{Gudermannian, GudermannianAssign};
use malachite_base::rounding_modes::RoundingMode::{self, *};

// The parts of the Gudermannian function that are described in `gudermannian_parts.rs`, correctly
// rounded.
//
// If |x| is so large that it is clamped, U is extremely close to pi / 2 or -pi / 2, and a nonzero V
// underflows, as in the case of the exponential.
pub(crate) fn gudermannian_parts(
    x: &Float,
    y: &Float,
    precs: GudermannianParts<u64>,
    rms: GudermannianParts<RoundingMode>,
) -> GudermannianParts<(Float, Ordering)> {
    assert!(!precs.contains(&0));
    let round = |(z, is_negative): (BigExponentFloat, bool), prec: u64, rm: RoundingMode| {
        if z == 0u32 {
            (signed_zero(is_negative), Equal)
        } else {
            Float::from_big_exponent_float_prec_round(z, prec, rm)
        }
    };
    let [u, v] = unrounded_gudermannian(
        (&clamped_real_part(x), x.is_sign_negative()),
        (&BigExponentFloat::from(y), y.is_sign_negative()),
        precs,
    );
    [round(u, precs[0], rms[0]), round(v, precs[1], rms[1])]
}

fn gudermannian_helper(
    x: &ComplexFloat,
    (prec_re, prec_im): (u64, u64),
    (rm_re, rm_im): (RoundingMode, RoundingMode),
) -> (ComplexFloat, Ordering, Ordering) {
    let [(real, o_re), (imaginary, o_im)] =
        gudermannian_parts(&x.real, &x.imaginary, [prec_re, prec_im], [rm_re, rm_im]);
    (ComplexFloat { real, imaginary }, o_re, o_im)
}

impl ComplexFloat {
    /// Computes $\operatorname{gd}(x)$, the value of the Gudermannian function at a
    /// [`ComplexFloat`] $x$, rounding each part of the result: the real part to `prec_re` bits with
    /// `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. The [`ComplexFloat`] is
    /// taken by value. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded value are less than, equal to, or greater than those of the
    /// exact value. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = \operatorname{gd}(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\operatorname{gd}(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored
    ///   or assumed to be 0.
    /// - If $\Re(\operatorname{gd}(x))$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\operatorname{gd}(x))|\rfloor-p_r+1}$.
    /// - If $\Re(\operatorname{gd}(x))$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\operatorname{gd}(x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\operatorname{gd}(x))$, $p_i$, and $m_i$ in
    ///   place of $\Re(\operatorname{gd}(x))$, $p_r$, and $m_r$.
    ///
    /// $\operatorname{gd}(x)=2\arctan(\tanh(x/2))$, with the principal values of the arctangent. If
    /// $x=a+bi$, the real part is the argument of $\cos b+i\sinh a$, and the imaginary part is
    /// $\operatorname{artanh}(\sin b/\cosh a)$. Each part is rounded only once, even if the parts
    /// of $x$ have very different sizes.
    ///
    /// The branch cuts consist of the numbers $bi$ with $\cos b<0$. If $x$ is on one of them, the
    /// sign of its zero real part determines the side: for example,
    /// $\operatorname{gd}(\pm0.0+2i)=\pm\pi+\operatorname{artanh}(\sin2)i$. If $x$ is real, the
    /// result is that of the [real function](crate::Float::gudermannian_prec_round).
    ///
    /// Special cases:
    /// - $f(\pm0.0+bi)=\pm0.0+\operatorname{gd}^{-1}(b)i$ if $b$ is finite and $\cos b>0$
    /// - $f(a\pm0.0i)=\operatorname{gd}(a)\pm0.0i$, even if $a$ is infinite or NaN
    /// - $f(\pm\infty+bi)=\pm\pi/2\pm0.0i$, even if $b$ is infinite or NaN; the imaginary part has
    ///   the sign of $\sin b$, where the sine of an infinity has the sign of the infinity and that
    ///   of NaN is positive
    /// - $f(a+bi)=\text{NaN}+\text{NaN}i$ in all other cases where $a$ or $b$ is infinite or NaN
    ///
    /// Each part may underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::gudermannian_prec`] instead. If you want both parts to have the precision of
    /// the most precise part of the input, consider using [`ComplexFloat::gudermannian_round`]
    /// instead. If both of these things are true, consider using
    /// [`gudermannian`](Gudermannian::gudermannian) instead.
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
    /// let (z, o_re, o_im) = x.clone().gudermannian_prec_round(5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "2.75-0.41058683i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.gudermannian_prec_round(20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "2.7850914-0.406i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn gudermannian_prec_round(
        self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        gudermannian_helper(&self, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes $\operatorname{gd}(x)$, the value of the Gudermannian function at a
    /// [`ComplexFloat`] $x$, rounding each part of the result: the real part to `prec_re` bits with
    /// `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. The [`ComplexFloat`] is
    /// taken by reference. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded value are less than, equal to, or greater than those of the
    /// exact value. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = \operatorname{gd}(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\operatorname{gd}(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored
    ///   or assumed to be 0.
    /// - If $\Re(\operatorname{gd}(x))$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\operatorname{gd}(x))|\rfloor-p_r+1}$.
    /// - If $\Re(\operatorname{gd}(x))$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\operatorname{gd}(x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\operatorname{gd}(x))$, $p_i$, and $m_i$ in
    ///   place of $\Re(\operatorname{gd}(x))$, $p_r$, and $m_r$.
    ///
    /// $\operatorname{gd}(x)=2\arctan(\tanh(x/2))$, with the principal values of the arctangent. If
    /// $x=a+bi$, the real part is the argument of $\cos b+i\sinh a$, and the imaginary part is
    /// $\operatorname{artanh}(\sin b/\cosh a)$. Each part is rounded only once, even if the parts
    /// of $x$ have very different sizes.
    ///
    /// The branch cuts consist of the numbers $bi$ with $\cos b<0$. If $x$ is on one of them, the
    /// sign of its zero real part determines the side: for example,
    /// $\operatorname{gd}(\pm0.0+2i)=\pm\pi+\operatorname{artanh}(\sin2)i$. If $x$ is real, the
    /// result is that of the [real function](crate::Float::gudermannian_prec_round).
    ///
    /// Special cases:
    /// - $f(\pm0.0+bi)=\pm0.0+\operatorname{gd}^{-1}(b)i$ if $b$ is finite and $\cos b>0$
    /// - $f(a\pm0.0i)=\operatorname{gd}(a)\pm0.0i$, even if $a$ is infinite or NaN
    /// - $f(\pm\infty+bi)=\pm\pi/2\pm0.0i$, even if $b$ is infinite or NaN; the imaginary part has
    ///   the sign of $\sin b$, where the sine of an infinity has the sign of the infinity and that
    ///   of NaN is positive
    /// - $f(a+bi)=\text{NaN}+\text{NaN}i$ in all other cases where $a$ or $b$ is infinite or NaN
    ///
    /// Each part may underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::gudermannian_prec_ref`] instead. If you want both parts to have the
    /// precision of the most precise part of the input, consider using
    /// [`ComplexFloat::gudermannian_round_ref`] instead. If both of these things are true, consider
    /// using [`gudermannian`](Gudermannian::gudermannian) instead.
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
    /// let (z, o_re, o_im) = x.gudermannian_prec_round_ref(5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "2.75-0.41058683i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.gudermannian_prec_round_ref(20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "2.7850914-0.406i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn gudermannian_prec_round_ref(
        &self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        gudermannian_helper(self, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Replaces a [`ComplexFloat`] $x$ with $\operatorname{gd}(x)$, the value of the Gudermannian
    /// function, rounding each part of the result: the real part to `prec_re` bits with `rm_re`,
    /// and the imaginary part to `prec_im` bits with `rm_im`. Two [`Ordering`]s are returned,
    /// indicating whether the real and imaginary parts of the rounded value are less than, equal
    /// to, or greater than those of the exact value. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \operatorname{gd}(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\operatorname{gd}(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored
    ///   or assumed to be 0.
    /// - If $\Re(\operatorname{gd}(x))$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\operatorname{gd}(x))|\rfloor-p_r+1}$.
    /// - If $\Re(\operatorname{gd}(x))$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\operatorname{gd}(x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\operatorname{gd}(x))$, $p_i$, and $m_i$ in
    ///   place of $\Re(\operatorname{gd}(x))$, $p_r$, and $m_r$.
    ///
    /// See [`ComplexFloat::gudermannian_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::gudermannian_prec_assign`] instead. If you want both parts to have the
    /// precision of the most precise part of the input, consider using
    /// [`ComplexFloat::gudermannian_round_assign`] instead. If both of these things are true,
    /// consider using [`gudermannian_assign`](GudermannianAssign::gudermannian_assign) instead.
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
    /// let (o_re, o_im) = x.gudermannian_prec_round_assign(5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "2.75-0.41058683i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.gudermannian_prec_round_assign(20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "2.7850914-0.406i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn gudermannian_prec_round_assign(
        &mut self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let (z, o_re, o_im) = gudermannian_helper(self, (prec_re, prec_im), (rm_re, rm_im));
        *self = z;
        (o_re, o_im)
    }

    /// Computes $\operatorname{gd}(x)$, the value of the Gudermannian function at a
    /// [`ComplexFloat`] $x$, rounding the real part of the result to the nearest value with
    /// `prec_re` bits, and the imaginary part to the nearest value with `prec_im` bits. The
    /// [`ComplexFloat`] is taken by value. Two [`Ordering`]s are also returned, indicating whether
    /// the real and imaginary parts of the rounded value are less than, equal to, or greater than
    /// those of the exact value. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part of the value is equidistant from two values with the specified precision, the one
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,p_r,p_i) = \operatorname{gd}(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\operatorname{gd}(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored
    ///   or assumed to be 0.
    /// - If $\Re(\operatorname{gd}(x))$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\operatorname{gd}(x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\operatorname{gd}(x))$ and $p_i$ in place of
    ///   $\Re(\operatorname{gd}(x))$ and $p_r$.
    ///
    /// See [`ComplexFloat::gudermannian_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::gudermannian_prec_round`] instead. If you want both parts to have the
    /// precision of the most precise part of the input, consider using
    /// [`gudermannian`](Gudermannian::gudermannian) instead.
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
    /// let (z, o_re, o_im) = x.clone().gudermannian_prec(5, 20);
    /// assert_eq!(z.to_string(), "2.75-0.41058683i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.gudermannian_prec(20, 5);
    /// assert_eq!(z.to_string(), "2.7850914-0.406i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn gudermannian_prec(self, prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        gudermannian_helper(&self, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes $\operatorname{gd}(x)$, the value of the Gudermannian function at a
    /// [`ComplexFloat`] $x$, rounding the real part of the result to the nearest value with
    /// `prec_re` bits, and the imaginary part to the nearest value with `prec_im` bits. The
    /// [`ComplexFloat`] is taken by reference. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded value are less than, equal to, or
    /// greater than those of the exact value. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// If a part of the value is equidistant from two values with the specified precision, the one
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,p_r,p_i) = \operatorname{gd}(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\operatorname{gd}(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored
    ///   or assumed to be 0.
    /// - If $\Re(\operatorname{gd}(x))$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\operatorname{gd}(x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\operatorname{gd}(x))$ and $p_i$ in place of
    ///   $\Re(\operatorname{gd}(x))$ and $p_r$.
    ///
    /// See [`ComplexFloat::gudermannian_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::gudermannian_prec_round_ref`] instead. If you want both parts to have the
    /// precision of the most precise part of the input, consider using
    /// [`gudermannian`](Gudermannian::gudermannian) instead.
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
    /// let (z, o_re, o_im) = x.gudermannian_prec_ref(5, 20);
    /// assert_eq!(z.to_string(), "2.75-0.41058683i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.gudermannian_prec_ref(20, 5);
    /// assert_eq!(z.to_string(), "2.7850914-0.406i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn gudermannian_prec_ref(&self, prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        gudermannian_helper(self, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Replaces a [`ComplexFloat`] $x$ with $\operatorname{gd}(x)$, the value of the Gudermannian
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
    /// x \gets \operatorname{gd}(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\operatorname{gd}(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored
    ///   or assumed to be 0.
    /// - If $\Re(\operatorname{gd}(x))$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\operatorname{gd}(x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\operatorname{gd}(x))$ and $p_i$ in place of
    ///   $\Re(\operatorname{gd}(x))$ and $p_r$.
    ///
    /// See [`ComplexFloat::gudermannian_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::gudermannian_prec_round_assign`] instead. If you want both parts to have the
    /// precision of the most precise part of the input, consider using
    /// [`gudermannian_assign`](GudermannianAssign::gudermannian_assign) instead.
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
    /// let (o_re, o_im) = x.gudermannian_prec_assign(5, 20);
    /// assert_eq!(x.to_string(), "2.75-0.41058683i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.gudermannian_prec_assign(20, 5);
    /// assert_eq!(x.to_string(), "2.7850914-0.406i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn gudermannian_prec_assign(&mut self, prec_re: u64, prec_im: u64) -> (Ordering, Ordering) {
        let (z, o_re, o_im) = gudermannian_helper(self, (prec_re, prec_im), (Nearest, Nearest));
        *self = z;
        (o_re, o_im)
    }

    /// Computes $\operatorname{gd}(x)$, the value of the Gudermannian function at a
    /// [`ComplexFloat`] $x$, rounding the real part of the result with `rm_re` and the imaginary
    /// part with `rm_im`. The [`ComplexFloat`] is taken by value. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded value are less
    /// than, equal to, or greater than those of the exact value. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the input. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,m_r,m_i) = \operatorname{gd}(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\operatorname{gd}(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored
    ///   or assumed to be 0.
    /// - If $\Re(\operatorname{gd}(x))$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\operatorname{gd}(x))|\rfloor-p+1}$.
    /// - If $\Re(\operatorname{gd}(x))$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\operatorname{gd}(x))|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\operatorname{gd}(x))$ and $m_i$ in place of
    ///   $\Re(\operatorname{gd}(x))$ and $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::gudermannian_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::gudermannian_prec_round`] instead. If you know you'll be using `Nearest` for
    /// both parts, consider using [`gudermannian`](Gudermannian::gudermannian) instead.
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
    /// let (z, o_re, o_im) = x.clone().gudermannian_round(Floor, Ceiling);
    /// assert_eq!(z.to_string(), "2.785092920-0.4105869979i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.gudermannian_round(Nearest, Nearest);
    /// assert_eq!(z.to_string(), "2.785092920-0.4105870016i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn gudermannian_round(
        self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = square_prec_of(&self);
        gudermannian_helper(&self, (prec, prec), (rm_re, rm_im))
    }

    /// Computes $\operatorname{gd}(x)$, the value of the Gudermannian function at a
    /// [`ComplexFloat`] $x$, rounding the real part of the result with `rm_re` and the imaginary
    /// part with `rm_im`. The [`ComplexFloat`] is taken by reference. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded value are less
    /// than, equal to, or greater than those of the exact value. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the input. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,m_r,m_i) = \operatorname{gd}(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\operatorname{gd}(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored
    ///   or assumed to be 0.
    /// - If $\Re(\operatorname{gd}(x))$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\operatorname{gd}(x))|\rfloor-p+1}$.
    /// - If $\Re(\operatorname{gd}(x))$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\operatorname{gd}(x))|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\operatorname{gd}(x))$ and $m_i$ in place of
    ///   $\Re(\operatorname{gd}(x))$ and $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::gudermannian_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::gudermannian_prec_round_ref`] instead. If you know you'll be using `Nearest`
    /// for both parts, consider using [`gudermannian`](Gudermannian::gudermannian) instead.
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
    /// let (z, o_re, o_im) = x.gudermannian_round_ref(Floor, Ceiling);
    /// assert_eq!(z.to_string(), "2.785092920-0.4105869979i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.gudermannian_round_ref(Nearest, Nearest);
    /// assert_eq!(z.to_string(), "2.785092920-0.4105870016i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn gudermannian_round_ref(
        &self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = square_prec_of(self);
        gudermannian_helper(self, (prec, prec), (rm_re, rm_im))
    }

    /// Replaces a [`ComplexFloat`] $x$ with $\operatorname{gd}(x)$, the value of the Gudermannian
    /// function, rounding the real part of the result with `rm_re` and the imaginary part with
    /// `rm_im`. Two [`Ordering`]s are returned, indicating whether the real and imaginary parts of
    /// the rounded value are less than, equal to, or greater than those of the exact value.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the input. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \operatorname{gd}(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\operatorname{gd}(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored
    ///   or assumed to be 0.
    /// - If $\Re(\operatorname{gd}(x))$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\operatorname{gd}(x))|\rfloor-p+1}$.
    /// - If $\Re(\operatorname{gd}(x))$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\operatorname{gd}(x))|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\operatorname{gd}(x))$ and $m_i$ in place of
    ///   $\Re(\operatorname{gd}(x))$ and $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::gudermannian_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::gudermannian_prec_round_assign`] instead. If you know you'll be using
    /// `Nearest` for both parts, consider using
    /// [`gudermannian_assign`](GudermannianAssign::gudermannian_assign) instead.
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
    /// let (o_re, o_im) = x.gudermannian_round_assign(Floor, Ceiling);
    /// assert_eq!(x.to_string(), "2.785092920-0.4105869979i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.gudermannian_round_assign(Nearest, Nearest);
    /// assert_eq!(x.to_string(), "2.785092920-0.4105870016i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn gudermannian_round_assign(
        &mut self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let prec = square_prec_of(self);
        let (z, o_re, o_im) = gudermannian_helper(self, (prec, prec), (rm_re, rm_im));
        *self = z;
        (o_re, o_im)
    }
}

impl Gudermannian for ComplexFloat {
    type Output = Self;

    /// Computes $\operatorname{gd}(x)$, the value of the Gudermannian function at a
    /// [`ComplexFloat`] $x$, rounding both parts of the result to the nearest value. The
    /// [`ComplexFloat`] is taken by value.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the input. If a part of the value is equidistant from two [`Float`](crate::Float)s with
    /// that precision, the one with fewer 1s in its binary expansion is chosen. See
    /// [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x) = \operatorname{gd}(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\operatorname{gd}(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored
    ///   or assumed to be 0.
    /// - If $\Re(\operatorname{gd}(x))$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\operatorname{gd}(x))|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\operatorname{gd}(x))$ in place of
    ///   $\Re(\operatorname{gd}(x))$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::gudermannian_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::gudermannian_round`]
    /// instead. If you want to specify the output precisions, consider using
    /// [`ComplexFloat::gudermannian_prec`]. If you want both of these things, consider using
    /// [`ComplexFloat::gudermannian_prec_round`].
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
    /// use malachite_base::num::hyperbolic::traits::Gudermannian;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     ComplexFloat::from_str("0.33333333-2.7182818i")
    ///         .unwrap()
    ///         .gudermannian()
    ///         .to_string(),
    ///     "2.785092920-0.4105870016i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("2.000")
    ///         .unwrap()
    ///         .gudermannian()
    ///         .to_string(),
    ///     "1.0"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("2.000i")
    ///         .unwrap()
    ///         .gudermannian()
    ///         .to_string(),
    ///     "4.0+2.0i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("-Infinity+2.0i")
    ///         .unwrap()
    ///         .gudermannian()
    ///         .to_string(),
    ///     "-2.0"
    /// );
    /// ```
    #[inline]
    fn gudermannian(self) -> Self {
        self.gudermannian_round(Nearest, Nearest).0
    }
}

impl Gudermannian for &ComplexFloat {
    type Output = ComplexFloat;

    /// Computes $\operatorname{gd}(x)$, the value of the Gudermannian function at a
    /// [`ComplexFloat`] $x$, rounding both parts of the result to the nearest value. The
    /// [`ComplexFloat`] is taken by reference.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the input. If a part of the value is equidistant from two [`Float`](crate::Float)s with
    /// that precision, the one with fewer 1s in its binary expansion is chosen. See
    /// [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x) = \operatorname{gd}(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\operatorname{gd}(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored
    ///   or assumed to be 0.
    /// - If $\Re(\operatorname{gd}(x))$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\operatorname{gd}(x))|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\operatorname{gd}(x))$ in place of
    ///   $\Re(\operatorname{gd}(x))$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::gudermannian_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::gudermannian_round`]
    /// instead. If you want to specify the output precisions, consider using
    /// [`ComplexFloat::gudermannian_prec`]. If you want both of these things, consider using
    /// [`ComplexFloat::gudermannian_prec_round`].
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
    /// use malachite_base::num::hyperbolic::traits::Gudermannian;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("0.33333333-2.7182818i").unwrap())
    ///         .gudermannian()
    ///         .to_string(),
    ///     "2.785092920-0.4105870016i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("2.000").unwrap())
    ///         .gudermannian()
    ///         .to_string(),
    ///     "1.0"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("2.000i").unwrap())
    ///         .gudermannian()
    ///         .to_string(),
    ///     "4.0+2.0i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("-Infinity+2.0i").unwrap())
    ///         .gudermannian()
    ///         .to_string(),
    ///     "-2.0"
    /// );
    /// ```
    #[inline]
    fn gudermannian(self) -> ComplexFloat {
        self.gudermannian_round_ref(Nearest, Nearest).0
    }
}

impl GudermannianAssign for ComplexFloat {
    /// Replaces a [`ComplexFloat`] $x$ with $\operatorname{gd}(x)$, the value of the Gudermannian
    /// function, rounding both parts of the result to the nearest value.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the input. If a part of the value is equidistant from two [`Float`](crate::Float)s with
    /// that precision, the one with fewer 1s in its binary expansion is chosen. See
    /// [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets \operatorname{gd}(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\operatorname{gd}(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored
    ///   or assumed to be 0.
    /// - If $\Re(\operatorname{gd}(x))$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\operatorname{gd}(x))|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\operatorname{gd}(x))$ in place of
    ///   $\Re(\operatorname{gd}(x))$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::gudermannian_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::gudermannian_round_assign`] instead. If you want to specify the output
    /// precisions, consider using [`ComplexFloat::gudermannian_prec_assign`]. If you want both of
    /// these things, consider using [`ComplexFloat::gudermannian_prec_round_assign`].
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
    /// use malachite_base::num::hyperbolic::traits::GudermannianAssign;
    /// use malachite_float::ComplexFloat;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// x.gudermannian_assign();
    /// assert_eq!(x.to_string(), "2.785092920-0.4105870016i");
    /// ```
    #[inline]
    fn gudermannian_assign(&mut self) {
        self.gudermannian_round_assign(Nearest, Nearest);
    }
}
