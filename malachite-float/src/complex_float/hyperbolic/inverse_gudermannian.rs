// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::ComplexFloat;
use crate::complex_float::arithmetic::square::square_prec_of;
use crate::complex_float::hyperbolic::gudermannian::gudermannian_parts;
use core::cmp::Ordering;
use malachite_base::num::hyperbolic::traits::{InverseGudermannian, InverseGudermannianAssign};
use malachite_base::rounding_modes::RoundingMode::{self, *};

fn inverse_gudermannian_helper(
    x: &ComplexFloat,
    (prec_re, prec_im): (u64, u64),
    (rm_re, rm_im): (RoundingMode, RoundingMode),
) -> (ComplexFloat, Ordering, Ordering) {
    let [(imaginary, o_im), (real, o_re)] =
        gudermannian_parts(&x.imaginary, &x.real, [prec_im, prec_re], [rm_im, rm_re]);
    (ComplexFloat { real, imaginary }, o_re, o_im)
}

impl ComplexFloat {
    /// Computes $\operatorname{gd}^{-1}(x)$, the value of the inverse Gudermannian function at a
    /// [`ComplexFloat`] $x$, rounding each part of the result: the real part to `prec_re` bits with
    /// `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. The [`ComplexFloat`] is
    /// taken by value. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded value are less than, equal to, or greater than those of the
    /// exact value. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = \operatorname{gd}^{-1}(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\operatorname{gd}^{-1}(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be
    ///   ignored or assumed to be 0.
    /// - If $\Re(\operatorname{gd}^{-1}(x))$ is finite and nonzero, and $m_r$ is not `Nearest`,
    ///   then $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\operatorname{gd}^{-1}(x))|\rfloor-p_r+1}$.
    /// - If $\Re(\operatorname{gd}^{-1}(x))$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\operatorname{gd}^{-1}(x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\operatorname{gd}^{-1}(x))$, $p_i$, and
    ///   $m_i$ in place of $\Re(\operatorname{gd}^{-1}(x))$, $p_r$, and $m_r$.
    ///
    /// $\operatorname{gd}^{-1}(x)=2\operatorname{artanh}(\tan(x/2))$, with the principal values of
    /// the inverse hyperbolic tangent. If $x=a+bi$, the real part is $\operatorname{artanh}(\sin
    /// a/\cosh b)$, and the imaginary part is the argument of $\cos a+i\sinh b$. Each part is
    /// rounded only once, even if the parts of $x$ have very different sizes.
    ///
    /// The branch cuts consist of the real numbers $a$ with $\cos a<0$. If $x$ is on one of them,
    /// the sign of its zero imaginary part determines the side: for example,
    /// $\operatorname{gd}^{-1}(2\pm0.0i)=\operatorname{artanh}(\sin2)\pm\pi i$. If $x$ is real and
    /// $|x|<\pi/2$, the result is that of the [real
    /// function](crate::Float::inverse_gudermannian_prec_round), which is NaN for other numbers.
    ///
    /// Special cases:
    /// - $f(a\pm0.0i)=\operatorname{gd}^{-1}(a)\pm0.0i$ if $a$ is finite and $\cos a>0$
    /// - $f(\pm0.0+bi)=\pm0.0+\operatorname{gd}(b)i$, even if $b$ is infinite or NaN
    /// - $f(a\pm\infty i)=\pm0.0\pm(\pi/2)i$, even if $a$ is infinite or NaN; the real part has the
    ///   sign of $\sin a$, where the sine of an infinity has the sign of the infinity and that of
    ///   NaN is positive
    /// - $f(a+bi)=\text{NaN}+\text{NaN}i$ in all other cases where $a$ or $b$ is infinite or NaN
    ///
    /// Each part may underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::inverse_gudermannian_prec`] instead. If you want both parts to have the
    /// precision of the most precise part of the input, consider using
    /// [`ComplexFloat::inverse_gudermannian_round`] instead. If both of these things are true,
    /// consider using [`inverse_gudermannian`](InverseGudermannian::inverse_gudermannian) instead.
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
    ///     .inverse_gudermannian_prec_round(5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.0430-1.4461880i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.inverse_gudermannian_prec_round(20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.043021202-1.44i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn inverse_gudermannian_prec_round(
        self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        inverse_gudermannian_helper(&self, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes $\operatorname{gd}^{-1}(x)$, the value of the inverse Gudermannian function at a
    /// [`ComplexFloat`] $x$, rounding each part of the result: the real part to `prec_re` bits with
    /// `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. The [`ComplexFloat`] is
    /// taken by reference. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded value are less than, equal to, or greater than those of the
    /// exact value. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = \operatorname{gd}^{-1}(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\operatorname{gd}^{-1}(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be
    ///   ignored or assumed to be 0.
    /// - If $\Re(\operatorname{gd}^{-1}(x))$ is finite and nonzero, and $m_r$ is not `Nearest`,
    ///   then $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\operatorname{gd}^{-1}(x))|\rfloor-p_r+1}$.
    /// - If $\Re(\operatorname{gd}^{-1}(x))$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\operatorname{gd}^{-1}(x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\operatorname{gd}^{-1}(x))$, $p_i$, and
    ///   $m_i$ in place of $\Re(\operatorname{gd}^{-1}(x))$, $p_r$, and $m_r$.
    ///
    /// $\operatorname{gd}^{-1}(x)=2\operatorname{artanh}(\tan(x/2))$, with the principal values of
    /// the inverse hyperbolic tangent. If $x=a+bi$, the real part is $\operatorname{artanh}(\sin
    /// a/\cosh b)$, and the imaginary part is the argument of $\cos a+i\sinh b$. Each part is
    /// rounded only once, even if the parts of $x$ have very different sizes.
    ///
    /// The branch cuts consist of the real numbers $a$ with $\cos a<0$. If $x$ is on one of them,
    /// the sign of its zero imaginary part determines the side: for example,
    /// $\operatorname{gd}^{-1}(2\pm0.0i)=\operatorname{artanh}(\sin2)\pm\pi i$. If $x$ is real and
    /// $|x|<\pi/2$, the result is that of the [real
    /// function](crate::Float::inverse_gudermannian_prec_round), which is NaN for other numbers.
    ///
    /// Special cases:
    /// - $f(a\pm0.0i)=\operatorname{gd}^{-1}(a)\pm0.0i$ if $a$ is finite and $\cos a>0$
    /// - $f(\pm0.0+bi)=\pm0.0+\operatorname{gd}(b)i$, even if $b$ is infinite or NaN
    /// - $f(a\pm\infty i)=\pm0.0\pm(\pi/2)i$, even if $a$ is infinite or NaN; the real part has the
    ///   sign of $\sin a$, where the sine of an infinity has the sign of the infinity and that of
    ///   NaN is positive
    /// - $f(a+bi)=\text{NaN}+\text{NaN}i$ in all other cases where $a$ or $b$ is infinite or NaN
    ///
    /// Each part may underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::inverse_gudermannian_prec_ref`] instead. If you want both parts to have the
    /// precision of the most precise part of the input, consider using
    /// [`ComplexFloat::inverse_gudermannian_round_ref`] instead. If both of these things are true,
    /// consider using [`inverse_gudermannian`](InverseGudermannian::inverse_gudermannian) instead.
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
    /// let (z, o_re, o_im) = x.inverse_gudermannian_prec_round_ref(5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.0430-1.4461880i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.inverse_gudermannian_prec_round_ref(20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.043021202-1.44i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn inverse_gudermannian_prec_round_ref(
        &self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        inverse_gudermannian_helper(self, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Replaces a [`ComplexFloat`] $x$ with $\operatorname{gd}^{-1}(x)$, the value of the inverse
    /// Gudermannian function, rounding each part of the result: the real part to `prec_re` bits
    /// with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. Two [`Ordering`]s are
    /// returned, indicating whether the real and imaginary parts of the rounded value are less
    /// than, equal to, or greater than those of the exact value. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \operatorname{gd}^{-1}(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\operatorname{gd}^{-1}(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be
    ///   ignored or assumed to be 0.
    /// - If $\Re(\operatorname{gd}^{-1}(x))$ is finite and nonzero, and $m_r$ is not `Nearest`,
    ///   then $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\operatorname{gd}^{-1}(x))|\rfloor-p_r+1}$.
    /// - If $\Re(\operatorname{gd}^{-1}(x))$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\operatorname{gd}^{-1}(x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\operatorname{gd}^{-1}(x))$, $p_i$, and
    ///   $m_i$ in place of $\Re(\operatorname{gd}^{-1}(x))$, $p_r$, and $m_r$.
    ///
    /// See [`ComplexFloat::inverse_gudermannian_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::inverse_gudermannian_prec_assign`] instead. If you want both parts to have
    /// the precision of the most precise part of the input, consider using
    /// [`ComplexFloat::inverse_gudermannian_round_assign`] instead. If both of these things are
    /// true, consider using
    /// [`inverse_gudermannian_assign`](InverseGudermannianAssign::inverse_gudermannian_assign)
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
    /// let (o_re, o_im) = x.inverse_gudermannian_prec_round_assign(5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "0.0430-1.4461880i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.inverse_gudermannian_prec_round_assign(20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "0.043021202-1.44i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn inverse_gudermannian_prec_round_assign(
        &mut self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let (z, o_re, o_im) = inverse_gudermannian_helper(self, (prec_re, prec_im), (rm_re, rm_im));
        *self = z;
        (o_re, o_im)
    }

    /// Computes $\operatorname{gd}^{-1}(x)$, the value of the inverse Gudermannian function at a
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
    /// f(x,p_r,p_i) = \operatorname{gd}^{-1}(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\operatorname{gd}^{-1}(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be
    ///   ignored or assumed to be 0.
    /// - If $\Re(\operatorname{gd}^{-1}(x))$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\operatorname{gd}^{-1}(x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\operatorname{gd}^{-1}(x))$ and $p_i$ in
    ///   place of $\Re(\operatorname{gd}^{-1}(x))$ and $p_r$.
    ///
    /// See [`ComplexFloat::inverse_gudermannian_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::inverse_gudermannian_prec_round`] instead. If you want both parts to have
    /// the precision of the most precise part of the input, consider using
    /// [`inverse_gudermannian`](InverseGudermannian::inverse_gudermannian) instead.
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
    /// let (z, o_re, o_im) = x.clone().inverse_gudermannian_prec(5, 20);
    /// assert_eq!(z.to_string(), "0.0430-1.4461880i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.inverse_gudermannian_prec(20, 5);
    /// assert_eq!(z.to_string(), "0.043021202-1.44i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn inverse_gudermannian_prec(
        self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        inverse_gudermannian_helper(&self, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes $\operatorname{gd}^{-1}(x)$, the value of the inverse Gudermannian function at a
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
    /// f(x,p_r,p_i) = \operatorname{gd}^{-1}(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\operatorname{gd}^{-1}(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be
    ///   ignored or assumed to be 0.
    /// - If $\Re(\operatorname{gd}^{-1}(x))$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\operatorname{gd}^{-1}(x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\operatorname{gd}^{-1}(x))$ and $p_i$ in
    ///   place of $\Re(\operatorname{gd}^{-1}(x))$ and $p_r$.
    ///
    /// See [`ComplexFloat::inverse_gudermannian_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::inverse_gudermannian_prec_round_ref`] instead. If you want both parts to
    /// have the precision of the most precise part of the input, consider using
    /// [`inverse_gudermannian`](InverseGudermannian::inverse_gudermannian) instead.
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
    /// let (z, o_re, o_im) = x.inverse_gudermannian_prec_ref(5, 20);
    /// assert_eq!(z.to_string(), "0.0430-1.4461880i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.inverse_gudermannian_prec_ref(20, 5);
    /// assert_eq!(z.to_string(), "0.043021202-1.44i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn inverse_gudermannian_prec_ref(
        &self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        inverse_gudermannian_helper(self, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Replaces a [`ComplexFloat`] $x$ with $\operatorname{gd}^{-1}(x)$, the value of the inverse
    /// Gudermannian function, rounding the real part of the result to the nearest value with
    /// `prec_re` bits, and the imaginary part to the nearest value with `prec_im` bits. Two
    /// [`Ordering`]s are returned, indicating whether the real and imaginary parts of the rounded
    /// value are less than, equal to, or greater than those of the exact value. Whenever a part of
    /// the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part of the value is equidistant from two values with the specified precision, the one
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets \operatorname{gd}^{-1}(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\operatorname{gd}^{-1}(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be
    ///   ignored or assumed to be 0.
    /// - If $\Re(\operatorname{gd}^{-1}(x))$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\operatorname{gd}^{-1}(x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\operatorname{gd}^{-1}(x))$ and $p_i$ in
    ///   place of $\Re(\operatorname{gd}^{-1}(x))$ and $p_r$.
    ///
    /// See [`ComplexFloat::inverse_gudermannian_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::inverse_gudermannian_prec_round_assign`] instead. If you want both parts to
    /// have the precision of the most precise part of the input, consider using
    /// [`inverse_gudermannian_assign`](InverseGudermannianAssign::inverse_gudermannian_assign)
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
    /// let (o_re, o_im) = x.inverse_gudermannian_prec_assign(5, 20);
    /// assert_eq!(x.to_string(), "0.0430-1.4461880i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.inverse_gudermannian_prec_assign(20, 5);
    /// assert_eq!(x.to_string(), "0.043021202-1.44i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn inverse_gudermannian_prec_assign(
        &mut self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        let (z, o_re, o_im) =
            inverse_gudermannian_helper(self, (prec_re, prec_im), (Nearest, Nearest));
        *self = z;
        (o_re, o_im)
    }

    /// Computes $\operatorname{gd}^{-1}(x)$, the value of the inverse Gudermannian function at a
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
    /// f(x,m_r,m_i) = \operatorname{gd}^{-1}(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\operatorname{gd}^{-1}(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be
    ///   ignored or assumed to be 0.
    /// - If $\Re(\operatorname{gd}^{-1}(x))$ is finite and nonzero, and $m_r$ is not `Nearest`,
    ///   then $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\operatorname{gd}^{-1}(x))|\rfloor-p+1}$.
    /// - If $\Re(\operatorname{gd}^{-1}(x))$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\operatorname{gd}^{-1}(x))|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\operatorname{gd}^{-1}(x))$ and $m_i$ in
    ///   place of $\Re(\operatorname{gd}^{-1}(x))$ and $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::inverse_gudermannian_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::inverse_gudermannian_prec_round`] instead. If you know you'll be using
    /// `Nearest` for both parts, consider using
    /// [`inverse_gudermannian`](InverseGudermannian::inverse_gudermannian) instead.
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
    /// let (z, o_re, o_im) = x.clone().inverse_gudermannian_round(Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.04302117601-1.446188152i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.inverse_gudermannian_round(Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.04302117601-1.446188167i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn inverse_gudermannian_round(
        self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = square_prec_of(&self);
        inverse_gudermannian_helper(&self, (prec, prec), (rm_re, rm_im))
    }

    /// Computes $\operatorname{gd}^{-1}(x)$, the value of the inverse Gudermannian function at a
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
    /// f(x,m_r,m_i) = \operatorname{gd}^{-1}(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\operatorname{gd}^{-1}(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be
    ///   ignored or assumed to be 0.
    /// - If $\Re(\operatorname{gd}^{-1}(x))$ is finite and nonzero, and $m_r$ is not `Nearest`,
    ///   then $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\operatorname{gd}^{-1}(x))|\rfloor-p+1}$.
    /// - If $\Re(\operatorname{gd}^{-1}(x))$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\operatorname{gd}^{-1}(x))|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\operatorname{gd}^{-1}(x))$ and $m_i$ in
    ///   place of $\Re(\operatorname{gd}^{-1}(x))$ and $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::inverse_gudermannian_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::inverse_gudermannian_prec_round_ref`] instead. If you know you'll be using
    /// `Nearest` for both parts, consider using
    /// [`inverse_gudermannian`](InverseGudermannian::inverse_gudermannian) instead.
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
    /// let (z, o_re, o_im) = x.inverse_gudermannian_round_ref(Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.04302117601-1.446188152i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.inverse_gudermannian_round_ref(Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.04302117601-1.446188167i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn inverse_gudermannian_round_ref(
        &self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = square_prec_of(self);
        inverse_gudermannian_helper(self, (prec, prec), (rm_re, rm_im))
    }

    /// Replaces a [`ComplexFloat`] $x$ with $\operatorname{gd}^{-1}(x)$, the value of the inverse
    /// Gudermannian function, rounding the real part of the result with `rm_re` and the imaginary
    /// part with `rm_im`. Two [`Ordering`]s are returned, indicating whether the real and imaginary
    /// parts of the rounded value are less than, equal to, or greater than those of the exact
    /// value. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the input. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \operatorname{gd}^{-1}(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\operatorname{gd}^{-1}(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be
    ///   ignored or assumed to be 0.
    /// - If $\Re(\operatorname{gd}^{-1}(x))$ is finite and nonzero, and $m_r$ is not `Nearest`,
    ///   then $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\operatorname{gd}^{-1}(x))|\rfloor-p+1}$.
    /// - If $\Re(\operatorname{gd}^{-1}(x))$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\operatorname{gd}^{-1}(x))|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\operatorname{gd}^{-1}(x))$ and $m_i$ in
    ///   place of $\Re(\operatorname{gd}^{-1}(x))$ and $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::inverse_gudermannian_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::inverse_gudermannian_prec_round_assign`] instead. If you know you'll be
    /// using `Nearest` for both parts, consider using
    /// [`inverse_gudermannian_assign`](InverseGudermannianAssign::inverse_gudermannian_assign)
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
    /// let (o_re, o_im) = x.inverse_gudermannian_round_assign(Floor, Ceiling);
    /// assert_eq!(x.to_string(), "0.04302117601-1.446188152i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.inverse_gudermannian_round_assign(Nearest, Nearest);
    /// assert_eq!(x.to_string(), "0.04302117601-1.446188167i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn inverse_gudermannian_round_assign(
        &mut self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let prec = square_prec_of(self);
        let (z, o_re, o_im) = inverse_gudermannian_helper(self, (prec, prec), (rm_re, rm_im));
        *self = z;
        (o_re, o_im)
    }
}

impl InverseGudermannian for ComplexFloat {
    type Output = Self;

    /// Computes $\operatorname{gd}^{-1}(x)$, the value of the inverse Gudermannian function at a
    /// [`ComplexFloat`] $x$, rounding both parts of the result to the nearest value. The
    /// [`ComplexFloat`] is taken by value.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the input. If a part of the value is equidistant from two [`Float`](crate::Float)s with
    /// that precision, the one with fewer 1s in its binary expansion is chosen. See
    /// [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x) = \operatorname{gd}^{-1}(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\operatorname{gd}^{-1}(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be
    ///   ignored or assumed to be 0.
    /// - If $\Re(\operatorname{gd}^{-1}(x))$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\operatorname{gd}^{-1}(x))|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\operatorname{gd}^{-1}(x))$ in place of
    ///   $\Re(\operatorname{gd}^{-1}(x))$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::inverse_gudermannian_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::inverse_gudermannian_round`] instead. If you want to specify the output
    /// precisions, consider using [`ComplexFloat::inverse_gudermannian_prec`]. If you want both of
    /// these things, consider using [`ComplexFloat::inverse_gudermannian_prec_round`].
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
    /// use malachite_base::num::hyperbolic::traits::InverseGudermannian;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     ComplexFloat::from_str("0.33333333-2.7182818i")
    ///         .unwrap()
    ///         .inverse_gudermannian()
    ///         .to_string(),
    ///     "0.04302117601-1.446188167i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("2.000")
    ///         .unwrap()
    ///         .inverse_gudermannian()
    ///         .to_string(),
    ///     "2.0+4.0i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("2.000i")
    ///         .unwrap()
    ///         .inverse_gudermannian()
    ///         .to_string(),
    ///     "1.0i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("-Infinity+2.0i")
    ///         .unwrap()
    ///         .inverse_gudermannian()
    ///         .to_string(),
    ///     "NaN+NaN*i"
    /// );
    /// ```
    #[inline]
    fn inverse_gudermannian(self) -> Self {
        self.inverse_gudermannian_round(Nearest, Nearest).0
    }
}

impl InverseGudermannian for &ComplexFloat {
    type Output = ComplexFloat;

    /// Computes $\operatorname{gd}^{-1}(x)$, the value of the inverse Gudermannian function at a
    /// [`ComplexFloat`] $x$, rounding both parts of the result to the nearest value. The
    /// [`ComplexFloat`] is taken by reference.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the input. If a part of the value is equidistant from two [`Float`](crate::Float)s with
    /// that precision, the one with fewer 1s in its binary expansion is chosen. See
    /// [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x) = \operatorname{gd}^{-1}(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\operatorname{gd}^{-1}(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be
    ///   ignored or assumed to be 0.
    /// - If $\Re(\operatorname{gd}^{-1}(x))$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\operatorname{gd}^{-1}(x))|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\operatorname{gd}^{-1}(x))$ in place of
    ///   $\Re(\operatorname{gd}^{-1}(x))$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::inverse_gudermannian_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::inverse_gudermannian_round`] instead. If you want to specify the output
    /// precisions, consider using [`ComplexFloat::inverse_gudermannian_prec`]. If you want both of
    /// these things, consider using [`ComplexFloat::inverse_gudermannian_prec_round`].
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
    /// use malachite_base::num::hyperbolic::traits::InverseGudermannian;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("0.33333333-2.7182818i").unwrap())
    ///         .inverse_gudermannian()
    ///         .to_string(),
    ///     "0.04302117601-1.446188167i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("2.000").unwrap())
    ///         .inverse_gudermannian()
    ///         .to_string(),
    ///     "2.0+4.0i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("2.000i").unwrap())
    ///         .inverse_gudermannian()
    ///         .to_string(),
    ///     "1.0i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("-Infinity+2.0i").unwrap())
    ///         .inverse_gudermannian()
    ///         .to_string(),
    ///     "NaN+NaN*i"
    /// );
    /// ```
    #[inline]
    fn inverse_gudermannian(self) -> ComplexFloat {
        self.inverse_gudermannian_round_ref(Nearest, Nearest).0
    }
}

impl InverseGudermannianAssign for ComplexFloat {
    /// Replaces a [`ComplexFloat`] $x$ with $\operatorname{gd}^{-1}(x)$, the value of the inverse
    /// Gudermannian function, rounding both parts of the result to the nearest value.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the input. If a part of the value is equidistant from two [`Float`](crate::Float)s with
    /// that precision, the one with fewer 1s in its binary expansion is chosen. See
    /// [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets \operatorname{gd}^{-1}(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\operatorname{gd}^{-1}(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be
    ///   ignored or assumed to be 0.
    /// - If $\Re(\operatorname{gd}^{-1}(x))$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\operatorname{gd}^{-1}(x))|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\operatorname{gd}^{-1}(x))$ in place of
    ///   $\Re(\operatorname{gd}^{-1}(x))$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::inverse_gudermannian_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::inverse_gudermannian_round_assign`] instead. If you want to specify the
    /// output precisions, consider using [`ComplexFloat::inverse_gudermannian_prec_assign`]. If you
    /// want both of these things, consider using
    /// [`ComplexFloat::inverse_gudermannian_prec_round_assign`].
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
    /// use malachite_base::num::hyperbolic::traits::InverseGudermannianAssign;
    /// use malachite_float::ComplexFloat;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// x.inverse_gudermannian_assign();
    /// assert_eq!(x.to_string(), "0.04302117601-1.446188167i");
    /// ```
    #[inline]
    fn inverse_gudermannian_assign(&mut self) {
        self.inverse_gudermannian_round_assign(Nearest, Nearest);
    }
}
