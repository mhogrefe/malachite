// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::ComplexFloat;
use crate::complex_big_exponent_float::trigonometric::inverse_parts::InverseFunction;
use crate::complex_float::arithmetic::square::square_prec_of;
use crate::complex_float::trigonometric::inverse_parts::inverse_helper;
use core::cmp::Ordering;
use malachite_base::num::trigonometric::traits::{Acot, AcotAssign};
use malachite_base::rounding_modes::RoundingMode::{self, *};

impl ComplexFloat {
    /// Computes the inverse cotangent of a [`ComplexFloat`], rounding each part of the result: the
    /// real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with
    /// `rm_im`. The [`ComplexFloat`] is taken by value. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the rounded inverse cotangent are less
    /// than, equal to, or greater than those of the exact inverse cotangent. Whenever a part of the
    /// result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = \operatorname{arccot} x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\operatorname{arccot} x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be
    ///   ignored or assumed to be 0.
    /// - If $\Re(\operatorname{arccot} x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\operatorname{arccot} x)|\rfloor-p_r+1}$.
    /// - If $\Re(\operatorname{arccot} x)$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\operatorname{arccot} x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\operatorname{arccot} x)$, $p_i$, and $m_i$
    ///   in place of $\Re(\operatorname{arccot} x)$, $p_r$, and $m_r$.
    ///
    /// The result is $\arctan(1/x)$, but the reciprocal is not rounded, so each part of the result
    /// is rounded only once, even if $x$ is close to a branch point, or its parts have very
    /// different sizes.
    ///
    /// The result is the principal value. The real part of the result is in $[-\pi/2,\pi/2]$. The
    /// branch cut consists of the numbers $bi$ with $|b|<1$. If $x$ is on it, the sign of its zero
    /// real part determines the side: for example, the real part of $f(\pm0.0+i/2)$ is $\pm\pi/2$.
    ///
    /// Special cases:
    /// - $f(\pm0.0+0.0i)=\pm\pi/2-0.0i$, and $f(\pm0.0-0.0i)=\pm\pi/2+0.0i$
    /// - $f(a\pm0.0i)=\operatorname{arccot}(a)\mp0.0i$ if $a$ is not zero, even if it is infinite
    ///   or NaN
    /// - $f(\pm0.0+bi)=\pm0.0-\operatorname{arcoth}(b)i$ if $|b|\geq 1$; in particular,
    ///   $f(\pm0.0+i)=\pm0.0-\infty i$ and $f(\pm0.0-i)=\pm0.0+\infty i$
    /// - $f(a+bi)=\pm0.0\pm0.0i$ if $a$ or $b$ is infinite, even if the other one is NaN; the real
    ///   part has the sign of $a$, and the imaginary part the opposite of that of $b$, where NaN
    ///   counts as positive
    /// - $f(a+bi)=\text{NaN}+\text{NaN}i$ in all other cases where $a$ or $b$ is NaN
    ///
    /// The values at 0 are the limits from the sides that are given by the signs of its parts, as
    /// for the logarithm.
    ///
    /// Each part may underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::acot_prec`] instead. If you want both parts to have the precision of the
    /// most precise part of the input, consider using [`ComplexFloat::acot_round`] instead. If both
    /// of these things are true, consider using [`acot`](Acot::acot) instead.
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
    /// let (z, o_re, o_im) = x.clone().acot_prec_round(5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.0508+0.37873411i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.acot_prec_round(20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.051102042+0.375i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn acot_prec_round(
        self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        inverse_helper(
            InverseFunction::Acot,
            &self,
            (prec_re, prec_im),
            (rm_re, rm_im),
        )
    }

    /// Computes the inverse cotangent of a [`ComplexFloat`], rounding each part of the result: the
    /// real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with
    /// `rm_im`. The [`ComplexFloat`] is taken by reference. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the rounded inverse cotangent are less
    /// than, equal to, or greater than those of the exact inverse cotangent. Whenever a part of the
    /// result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = \operatorname{arccot} x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\operatorname{arccot} x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be
    ///   ignored or assumed to be 0.
    /// - If $\Re(\operatorname{arccot} x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\operatorname{arccot} x)|\rfloor-p_r+1}$.
    /// - If $\Re(\operatorname{arccot} x)$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\operatorname{arccot} x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\operatorname{arccot} x)$, $p_i$, and $m_i$
    ///   in place of $\Re(\operatorname{arccot} x)$, $p_r$, and $m_r$.
    ///
    /// The result is $\arctan(1/x)$, but the reciprocal is not rounded, so each part of the result
    /// is rounded only once, even if $x$ is close to a branch point, or its parts have very
    /// different sizes.
    ///
    /// The result is the principal value. The real part of the result is in $[-\pi/2,\pi/2]$. The
    /// branch cut consists of the numbers $bi$ with $|b|<1$. If $x$ is on it, the sign of its zero
    /// real part determines the side: for example, the real part of $f(\pm0.0+i/2)$ is $\pm\pi/2$.
    ///
    /// Special cases:
    /// - $f(\pm0.0+0.0i)=\pm\pi/2-0.0i$, and $f(\pm0.0-0.0i)=\pm\pi/2+0.0i$
    /// - $f(a\pm0.0i)=\operatorname{arccot}(a)\mp0.0i$ if $a$ is not zero, even if it is infinite
    ///   or NaN
    /// - $f(\pm0.0+bi)=\pm0.0-\operatorname{arcoth}(b)i$ if $|b|\geq 1$; in particular,
    ///   $f(\pm0.0+i)=\pm0.0-\infty i$ and $f(\pm0.0-i)=\pm0.0+\infty i$
    /// - $f(a+bi)=\pm0.0\pm0.0i$ if $a$ or $b$ is infinite, even if the other one is NaN; the real
    ///   part has the sign of $a$, and the imaginary part the opposite of that of $b$, where NaN
    ///   counts as positive
    /// - $f(a+bi)=\text{NaN}+\text{NaN}i$ in all other cases where $a$ or $b$ is NaN
    ///
    /// The values at 0 are the limits from the sides that are given by the signs of its parts, as
    /// for the logarithm.
    ///
    /// Each part may underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::acot_prec_ref`] instead. If you want both parts to have the precision of the
    /// most precise part of the input, consider using [`ComplexFloat::acot_round_ref`] instead. If
    /// both of these things are true, consider using [`acot`](Acot::acot) instead.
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
    /// let (z, o_re, o_im) = x.acot_prec_round_ref(5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.0508+0.37873411i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.acot_prec_round_ref(20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.051102042+0.375i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn acot_prec_round_ref(
        &self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        inverse_helper(
            InverseFunction::Acot,
            self,
            (prec_re, prec_im),
            (rm_re, rm_im),
        )
    }

    /// Replaces a [`ComplexFloat`] with its inverse cotangent, rounding each part of the result:
    /// the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with
    /// `rm_im`. Two [`Ordering`]s are returned, indicating whether the real and imaginary parts of
    /// the rounded inverse cotangent are less than, equal to, or greater than those of the exact
    /// inverse cotangent. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \operatorname{arccot} x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\operatorname{arccot} x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be
    ///   ignored or assumed to be 0.
    /// - If $\Re(\operatorname{arccot} x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\operatorname{arccot} x)|\rfloor-p_r+1}$.
    /// - If $\Re(\operatorname{arccot} x)$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\operatorname{arccot} x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\operatorname{arccot} x)$, $p_i$, and $m_i$
    ///   in place of $\Re(\operatorname{arccot} x)$, $p_r$, and $m_r$.
    ///
    /// See [`ComplexFloat::acot_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::acot_prec_assign`] instead. If you want both parts to have the precision of
    /// the most precise part of the input, consider using [`ComplexFloat::acot_round_assign`]
    /// instead. If both of these things are true, consider using
    /// [`acot_assign`](AcotAssign::acot_assign) instead.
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
    /// let (o_re, o_im) = x.acot_prec_round_assign(5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "0.0508+0.37873411i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.acot_prec_round_assign(20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "0.051102042+0.375i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn acot_prec_round_assign(
        &mut self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let (z, o_re, o_im) = inverse_helper(
            InverseFunction::Acot,
            self,
            (prec_re, prec_im),
            (rm_re, rm_im),
        );
        *self = z;
        (o_re, o_im)
    }

    /// Computes the inverse cotangent of a [`ComplexFloat`], rounding the real part of the result
    /// to the nearest value with `prec_re` bits, and the imaginary part to the nearest value with
    /// `prec_im` bits. The [`ComplexFloat`] is taken by value. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the rounded inverse cotangent are less
    /// than, equal to, or greater than those of the exact inverse cotangent. Whenever a part of the
    /// result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part of the inverse cotangent is equidistant from two values with the specified
    /// precision, the one with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for
    /// a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,p_r,p_i) = \operatorname{arccot} x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\operatorname{arccot} x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be
    ///   ignored or assumed to be 0.
    /// - If $\Re(\operatorname{arccot} x)$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\operatorname{arccot} x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\operatorname{arccot} x)$ and $p_i$ in place
    ///   of $\Re(\operatorname{arccot} x)$ and $p_r$.
    ///
    /// See [`ComplexFloat::acot_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::acot_prec_round`] instead. If you want both parts to have the precision of
    /// the most precise part of the input, consider using [`acot`](Acot::acot) instead.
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
    /// let (z, o_re, o_im) = x.clone().acot_prec(5, 20);
    /// assert_eq!(z.to_string(), "0.0508+0.37873411i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.acot_prec(20, 5);
    /// assert_eq!(z.to_string(), "0.051102042+0.375i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn acot_prec(self, prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        inverse_helper(
            InverseFunction::Acot,
            &self,
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }

    /// Computes the inverse cotangent of a [`ComplexFloat`], rounding the real part of the result
    /// to the nearest value with `prec_re` bits, and the imaginary part to the nearest value with
    /// `prec_im` bits. The [`ComplexFloat`] is taken by reference. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded inverse cotangent
    /// are less than, equal to, or greater than those of the exact inverse cotangent. Whenever a
    /// part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part of the inverse cotangent is equidistant from two values with the specified
    /// precision, the one with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for
    /// a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,p_r,p_i) = \operatorname{arccot} x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\operatorname{arccot} x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be
    ///   ignored or assumed to be 0.
    /// - If $\Re(\operatorname{arccot} x)$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\operatorname{arccot} x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\operatorname{arccot} x)$ and $p_i$ in place
    ///   of $\Re(\operatorname{arccot} x)$ and $p_r$.
    ///
    /// See [`ComplexFloat::acot_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::acot_prec_round_ref`] instead. If you want both parts to have the precision
    /// of the most precise part of the input, consider using [`acot`](Acot::acot) instead.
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
    /// let (z, o_re, o_im) = x.acot_prec_ref(5, 20);
    /// assert_eq!(z.to_string(), "0.0508+0.37873411i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.acot_prec_ref(20, 5);
    /// assert_eq!(z.to_string(), "0.051102042+0.375i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn acot_prec_ref(&self, prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        inverse_helper(
            InverseFunction::Acot,
            self,
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }

    /// Replaces a [`ComplexFloat`] with its inverse cotangent, rounding the real part of the result
    /// to the nearest value with `prec_re` bits, and the imaginary part to the nearest value with
    /// `prec_im` bits. Two [`Ordering`]s are returned, indicating whether the real and imaginary
    /// parts of the rounded inverse cotangent are less than, equal to, or greater than those of the
    /// exact inverse cotangent. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part of the inverse cotangent is equidistant from two values with the specified
    /// precision, the one with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for
    /// a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets \operatorname{arccot} x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\operatorname{arccot} x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be
    ///   ignored or assumed to be 0.
    /// - If $\Re(\operatorname{arccot} x)$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\operatorname{arccot} x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\operatorname{arccot} x)$ and $p_i$ in place
    ///   of $\Re(\operatorname{arccot} x)$ and $p_r$.
    ///
    /// See [`ComplexFloat::acot_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::acot_prec_round_assign`] instead. If you want both parts to have the
    /// precision of the most precise part of the input, consider using
    /// [`acot_assign`](AcotAssign::acot_assign) instead.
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
    /// let (o_re, o_im) = x.acot_prec_assign(5, 20);
    /// assert_eq!(x.to_string(), "0.0508+0.37873411i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.acot_prec_assign(20, 5);
    /// assert_eq!(x.to_string(), "0.051102042+0.375i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn acot_prec_assign(&mut self, prec_re: u64, prec_im: u64) -> (Ordering, Ordering) {
        let (z, o_re, o_im) = inverse_helper(
            InverseFunction::Acot,
            self,
            (prec_re, prec_im),
            (Nearest, Nearest),
        );
        *self = z;
        (o_re, o_im)
    }

    /// Computes the inverse cotangent of a [`ComplexFloat`], rounding the real part of the result
    /// with `rm_re` and the imaginary part with `rm_im`. The [`ComplexFloat`] is taken by value.
    /// Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded inverse cotangent are less than, equal to, or greater than those of the exact
    /// inverse cotangent. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the input. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,m_r,m_i) = \operatorname{arccot} x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\operatorname{arccot} x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be
    ///   ignored or assumed to be 0.
    /// - If $\Re(\operatorname{arccot} x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\operatorname{arccot} x)|\rfloor-p+1}$.
    /// - If $\Re(\operatorname{arccot} x)$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\operatorname{arccot} x)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\operatorname{arccot} x)$ and $m_i$ in place
    ///   of $\Re(\operatorname{arccot} x)$ and $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::acot_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::acot_prec_round`] instead. If you know you'll be using `Nearest` for both
    /// parts, consider using [`acot`](Acot::acot) instead.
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
    /// let (z, o_re, o_im) = x.clone().acot_round(Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.05110205384+0.3787340075i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.acot_round(Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.05110205384+0.3787340075i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn acot_round(
        self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = square_prec_of(&self);
        inverse_helper(InverseFunction::Acot, &self, (prec, prec), (rm_re, rm_im))
    }

    /// Computes the inverse cotangent of a [`ComplexFloat`], rounding the real part of the result
    /// with `rm_re` and the imaginary part with `rm_im`. The [`ComplexFloat`] is taken by
    /// reference. Two [`Ordering`]s are also returned, indicating whether the real and imaginary
    /// parts of the rounded inverse cotangent are less than, equal to, or greater than those of the
    /// exact inverse cotangent. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the input. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,m_r,m_i) = \operatorname{arccot} x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\operatorname{arccot} x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be
    ///   ignored or assumed to be 0.
    /// - If $\Re(\operatorname{arccot} x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\operatorname{arccot} x)|\rfloor-p+1}$.
    /// - If $\Re(\operatorname{arccot} x)$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\operatorname{arccot} x)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\operatorname{arccot} x)$ and $m_i$ in place
    ///   of $\Re(\operatorname{arccot} x)$ and $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::acot_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::acot_prec_round_ref`] instead. If you know you'll be using `Nearest` for
    /// both parts, consider using [`acot`](Acot::acot) instead.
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
    /// let (z, o_re, o_im) = x.acot_round_ref(Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.05110205384+0.3787340075i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.acot_round_ref(Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.05110205384+0.3787340075i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn acot_round_ref(
        &self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = square_prec_of(self);
        inverse_helper(InverseFunction::Acot, self, (prec, prec), (rm_re, rm_im))
    }

    /// Replaces a [`ComplexFloat`] with its inverse cotangent, rounding the real part of the result
    /// with `rm_re` and the imaginary part with `rm_im`. Two [`Ordering`]s are returned, indicating
    /// whether the real and imaginary parts of the rounded inverse cotangent are less than, equal
    /// to, or greater than those of the exact inverse cotangent. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the input. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \operatorname{arccot} x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\operatorname{arccot} x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be
    ///   ignored or assumed to be 0.
    /// - If $\Re(\operatorname{arccot} x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\operatorname{arccot} x)|\rfloor-p+1}$.
    /// - If $\Re(\operatorname{arccot} x)$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\operatorname{arccot} x)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\operatorname{arccot} x)$ and $m_i$ in place
    ///   of $\Re(\operatorname{arccot} x)$ and $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::acot_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::acot_prec_round_assign`] instead. If you know you'll be using `Nearest` for
    /// both parts, consider using [`acot_assign`](AcotAssign::acot_assign) instead.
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
    /// let (o_re, o_im) = x.acot_round_assign(Floor, Ceiling);
    /// assert_eq!(x.to_string(), "0.05110205384+0.3787340075i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.acot_round_assign(Nearest, Nearest);
    /// assert_eq!(x.to_string(), "0.05110205384+0.3787340075i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn acot_round_assign(
        &mut self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let prec = square_prec_of(self);
        let (z, o_re, o_im) =
            inverse_helper(InverseFunction::Acot, self, (prec, prec), (rm_re, rm_im));
        *self = z;
        (o_re, o_im)
    }
}

impl Acot for ComplexFloat {
    type Output = Self;

    /// Computes the inverse cotangent of a [`ComplexFloat`], rounding both parts of the result to
    /// the nearest value. The [`ComplexFloat`] is taken by value.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the input. If a part of the inverse cotangent is equidistant from two
    /// [`Float`](crate::Float)s with that precision, the one with fewer 1s in its binary expansion
    /// is chosen. See [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x) = \operatorname{arccot} x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\operatorname{arccot} x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be
    ///   ignored or assumed to be 0.
    /// - If $\Re(\operatorname{arccot} x)$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\operatorname{arccot} x)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\operatorname{arccot} x)$ in place of
    ///   $\Re(\operatorname{arccot} x)$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::acot_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::acot_round`]
    /// instead. If you want to specify the output precisions, consider using
    /// [`ComplexFloat::acot_prec`]. If you want both of these things, consider using
    /// [`ComplexFloat::acot_prec_round`].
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
    /// use malachite_base::num::trigonometric::traits::Acot;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     ComplexFloat::from_str("0.33333333-2.7182818i")
    ///         .unwrap()
    ///         .acot()
    ///         .to_string(),
    ///     "0.05110205384+0.3787340075i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("0.5000").unwrap().acot().to_string(),
    ///     "1.0-0.0i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("1.000i").unwrap().acot().to_string(),
    ///     "-Infinity*i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("0.0").unwrap().acot().to_string(),
    ///     "2.0-0.0i"
    /// );
    /// ```
    #[inline]
    fn acot(self) -> Self {
        self.acot_round(Nearest, Nearest).0
    }
}

impl Acot for &ComplexFloat {
    type Output = ComplexFloat;

    /// Computes the inverse cotangent of a [`ComplexFloat`], rounding both parts of the result to
    /// the nearest value. The [`ComplexFloat`] is taken by reference.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the input. If a part of the inverse cotangent is equidistant from two
    /// [`Float`](crate::Float)s with that precision, the one with fewer 1s in its binary expansion
    /// is chosen. See [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x) = \operatorname{arccot} x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\operatorname{arccot} x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be
    ///   ignored or assumed to be 0.
    /// - If $\Re(\operatorname{arccot} x)$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\operatorname{arccot} x)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\operatorname{arccot} x)$ in place of
    ///   $\Re(\operatorname{arccot} x)$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::acot_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::acot_round`]
    /// instead. If you want to specify the output precisions, consider using
    /// [`ComplexFloat::acot_prec`]. If you want both of these things, consider using
    /// [`ComplexFloat::acot_prec_round`].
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
    /// use malachite_base::num::trigonometric::traits::Acot;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("0.33333333-2.7182818i").unwrap())
    ///         .acot()
    ///         .to_string(),
    ///     "0.05110205384+0.3787340075i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("0.5000").unwrap())
    ///         .acot()
    ///         .to_string(),
    ///     "1.0-0.0i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("1.000i").unwrap())
    ///         .acot()
    ///         .to_string(),
    ///     "-Infinity*i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("0.0").unwrap()).acot().to_string(),
    ///     "2.0-0.0i"
    /// );
    /// ```
    #[inline]
    fn acot(self) -> ComplexFloat {
        self.acot_round_ref(Nearest, Nearest).0
    }
}

impl AcotAssign for ComplexFloat {
    /// Replaces a [`ComplexFloat`] with its inverse cotangent, rounding both parts of the result to
    /// the nearest value.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the input. If a part of the inverse cotangent is equidistant from two
    /// [`Float`](crate::Float)s with that precision, the one with fewer 1s in its binary expansion
    /// is chosen. See [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets \operatorname{arccot} x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\operatorname{arccot} x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be
    ///   ignored or assumed to be 0.
    /// - If $\Re(\operatorname{arccot} x)$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\operatorname{arccot} x)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\operatorname{arccot} x)$ in place of
    ///   $\Re(\operatorname{arccot} x)$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::acot_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::acot_round_assign`]
    /// instead. If you want to specify the output precisions, consider using
    /// [`ComplexFloat::acot_prec_assign`]. If you want both of these things, consider using
    /// [`ComplexFloat::acot_prec_round_assign`].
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
    /// use malachite_base::num::trigonometric::traits::AcotAssign;
    /// use malachite_float::ComplexFloat;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// x.acot_assign();
    /// assert_eq!(x.to_string(), "0.05110205384+0.3787340075i");
    /// ```
    #[inline]
    fn acot_assign(&mut self) {
        self.acot_round_assign(Nearest, Nearest);
    }
}
