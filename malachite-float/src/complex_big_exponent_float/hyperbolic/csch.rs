// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::hyperbolic::reciprocal_parts::ReciprocalFunction::Csch;
use crate::complex_big_exponent_float::hyperbolic::reciprocal_parts::reciprocal_parts;
use core::cmp::Ordering;
use malachite_base::rounding_modes::RoundingMode::{self, *};

fn csch_helper(
    x: &ComplexBigExponentFloat,
    (prec_re, prec_im): (u64, u64),
    (rm_re, rm_im): (RoundingMode, RoundingMode),
) -> (ComplexBigExponentFloat, Ordering, Ordering) {
    let [(real, o_re), (imaginary, o_im)] = reciprocal_parts(
        Csch,
        &x.real,
        &x.imaginary,
        [prec_re, prec_im],
        [rm_re, rm_im],
    );
    (ComplexBigExponentFloat { real, imaginary }, o_re, o_im)
}

impl ComplexBigExponentFloat {
    /// Computes the hyperbolic cosecant of a [`ComplexBigExponentFloat`], rounding each part of the
    /// result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im`
    /// bits with `rm_im`. The [`ComplexBigExponentFloat`] is taken by value. Two [`Ordering`]s are
    /// also returned, indicating whether the real and imaginary parts of the rounded hyperbolic
    /// cosecant are less than, equal to, or greater than those of the exact hyperbolic cosecant.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = \operatorname{csch} x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\operatorname{csch} x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored
    ///   or assumed to be 0.
    /// - If $\Re(\operatorname{csch} x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\operatorname{csch} x)|\rfloor-p_r+1}$.
    /// - If $\Re(\operatorname{csch} x)$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\operatorname{csch} x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\operatorname{csch} x)$, $p_i$, and $m_i$ in
    ///   place of $\Re(\operatorname{csch} x)$, $p_r$, and $m_r$.
    ///
    /// If $x=a+bi$, the hyperbolic cosecant is $(\sinh(a)\cos b-\cosh(a)\sin(b)i)/(\sinh^2 a+\sin^2
    /// b)$. Each part is rounded only once.
    ///
    /// Special cases:
    /// - $f(0)=\text{NaN}+\text{NaN}i$
    /// - $f(a)=\operatorname{csch} a$ if $a$ is nonzero, even if it is infinite or NaN
    /// - $f(bi)=\text{NaN}i$ if $b$ is infinite or NaN
    /// - $f(\pm\infty+bi)=0$ for all $b$, even if it is infinite or NaN
    /// - $f(a+bi)=\text{NaN}+\text{NaN}i$ in all other cases where $a$ or $b$ is infinite or NaN
    ///
    /// The C standard does not define this function. The special cases are those of $1/\sinh x$,
    /// except that a part that must be zero is never NaN.
    ///
    /// Warning: if $a$ or $b$ has an exponent $e > 0$, it is reduced modulo $\log 2$ or $\pi/2$,
    /// which takes about $e$ bits of $\log 2$ or $\pi$. The time and memory needed therefore grow
    /// with the exponent, without any limit.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::csch_prec`] instead.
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
    /// let (z, o_re, o_im) = x.clone().csch_prec_round(5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-1.12+1.5273609i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.csch_prec_round(20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-1.0899258+1.5i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn csch_prec_round(
        self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        csch_helper(&self, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes the hyperbolic cosecant of a [`ComplexBigExponentFloat`], rounding each part of the
    /// result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im`
    /// bits with `rm_im`. The [`ComplexBigExponentFloat`] is taken by reference. Two [`Ordering`]s
    /// are also returned, indicating whether the real and imaginary parts of the rounded hyperbolic
    /// cosecant are less than, equal to, or greater than those of the exact hyperbolic cosecant.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = \operatorname{csch} x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\operatorname{csch} x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored
    ///   or assumed to be 0.
    /// - If $\Re(\operatorname{csch} x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\operatorname{csch} x)|\rfloor-p_r+1}$.
    /// - If $\Re(\operatorname{csch} x)$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\operatorname{csch} x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\operatorname{csch} x)$, $p_i$, and $m_i$ in
    ///   place of $\Re(\operatorname{csch} x)$, $p_r$, and $m_r$.
    ///
    /// If $x=a+bi$, the hyperbolic cosecant is $(\sinh(a)\cos b-\cosh(a)\sin(b)i)/(\sinh^2 a+\sin^2
    /// b)$. Each part is rounded only once.
    ///
    /// Special cases:
    /// - $f(0)=\text{NaN}+\text{NaN}i$
    /// - $f(a)=\operatorname{csch} a$ if $a$ is nonzero, even if it is infinite or NaN
    /// - $f(bi)=\text{NaN}i$ if $b$ is infinite or NaN
    /// - $f(\pm\infty+bi)=0$ for all $b$, even if it is infinite or NaN
    /// - $f(a+bi)=\text{NaN}+\text{NaN}i$ in all other cases where $a$ or $b$ is infinite or NaN
    ///
    /// The C standard does not define this function. The special cases are those of $1/\sinh x$,
    /// except that a part that must be zero is never NaN.
    ///
    /// Warning: if $a$ or $b$ has an exponent $e > 0$, it is reduced modulo $\log 2$ or $\pi/2$,
    /// which takes about $e$ bits of $\log 2$ or $\pi$. The time and memory needed therefore grow
    /// with the exponent, without any limit.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::csch_prec_ref`] instead.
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
    /// let (z, o_re, o_im) = x.csch_prec_round_ref(5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-1.12+1.5273609i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.csch_prec_round_ref(20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-1.0899258+1.5i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn csch_prec_round_ref(
        &self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        csch_helper(self, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Replaces a [`ComplexBigExponentFloat`] with its hyperbolic cosecant, rounding each part of
    /// the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`. Two [`Ordering`]s are returned, indicating whether the real and
    /// imaginary parts of the rounded hyperbolic cosecant are less than, equal to, or greater than
    /// those of the exact hyperbolic cosecant. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \operatorname{csch} x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\operatorname{csch} x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored
    ///   or assumed to be 0.
    /// - If $\Re(\operatorname{csch} x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\operatorname{csch} x)|\rfloor-p_r+1}$.
    /// - If $\Re(\operatorname{csch} x)$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\operatorname{csch} x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\operatorname{csch} x)$, $p_i$, and $m_i$ in
    ///   place of $\Re(\operatorname{csch} x)$, $p_r$, and $m_r$.
    ///
    /// See [`ComplexBigExponentFloat::csch_prec_round`] for the special cases.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::csch_prec_assign`] instead.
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
    /// let (o_re, o_im) = x.csch_prec_round_assign(5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "-1.12+1.5273609i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.csch_prec_round_assign(20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "-1.0899258+1.5i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn csch_prec_round_assign(
        &mut self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let (z, o_re, o_im) = csch_helper(self, (prec_re, prec_im), (rm_re, rm_im));
        *self = z;
        (o_re, o_im)
    }

    /// Computes the hyperbolic cosecant of a [`ComplexBigExponentFloat`], rounding each part of the
    /// result: the real part to the nearest value with `prec_re` bits, and the imaginary part to
    /// the nearest value with `prec_im` bits. The [`ComplexBigExponentFloat`] is taken by value.
    /// Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded hyperbolic cosecant are less than, equal to, or greater than those of the exact
    /// hyperbolic cosecant. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part is equidistant from two values with the specified precision, the one with fewer 1s
    /// in its binary expansion is chosen. See [`RoundingMode`] for a description of the `Nearest`
    /// rounding mode.
    ///
    /// $$
    /// f(x,p_r,p_i) = \operatorname{csch} x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\operatorname{csch} x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored
    ///   or assumed to be 0.
    /// - If $\Re(\operatorname{csch} x)$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\operatorname{csch} x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\operatorname{csch} x)$ and $p_i$ in place
    ///   of $\Re(\operatorname{csch} x)$ and $p_r$.
    ///
    /// See [`ComplexBigExponentFloat::csch_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::csch_prec_round`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().csch_prec(5, 20);
    /// assert_eq!(z.to_string(), "-1.06+1.527359i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = x.csch_prec(20, 5);
    /// assert_eq!(z.to_string(), "-1.0899258+1.5i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn csch_prec(self, prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        csch_helper(&self, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes the hyperbolic cosecant of a [`ComplexBigExponentFloat`], rounding each part of the
    /// result: the real part to the nearest value with `prec_re` bits, and the imaginary part to
    /// the nearest value with `prec_im` bits. The [`ComplexBigExponentFloat`] is taken by
    /// reference. Two [`Ordering`]s are also returned, indicating whether the real and imaginary
    /// parts of the rounded hyperbolic cosecant are less than, equal to, or greater than those of
    /// the exact hyperbolic cosecant. Whenever a part of the result is NaN, its [`Ordering`] is
    /// `Equal`.
    ///
    /// If a part is equidistant from two values with the specified precision, the one with fewer 1s
    /// in its binary expansion is chosen. See [`RoundingMode`] for a description of the `Nearest`
    /// rounding mode.
    ///
    /// $$
    /// f(x,p_r,p_i) = \operatorname{csch} x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\operatorname{csch} x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored
    ///   or assumed to be 0.
    /// - If $\Re(\operatorname{csch} x)$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\operatorname{csch} x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\operatorname{csch} x)$ and $p_i$ in place
    ///   of $\Re(\operatorname{csch} x)$ and $p_r$.
    ///
    /// See [`ComplexBigExponentFloat::csch_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::csch_prec_round_ref`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.csch_prec_ref(5, 20);
    /// assert_eq!(z.to_string(), "-1.06+1.527359i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = x.csch_prec_ref(20, 5);
    /// assert_eq!(z.to_string(), "-1.0899258+1.5i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn csch_prec_ref(&self, prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        csch_helper(self, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Replaces a [`ComplexBigExponentFloat`] with its hyperbolic cosecant, rounding each part of
    /// the result: the real part to the nearest value with `prec_re` bits, and the imaginary part
    /// to the nearest value with `prec_im` bits. Two [`Ordering`]s are returned, indicating whether
    /// the real and imaginary parts of the rounded hyperbolic cosecant are less than, equal to, or
    /// greater than those of the exact hyperbolic cosecant. Whenever a part of the result is NaN,
    /// its [`Ordering`] is `Equal`.
    ///
    /// If a part is equidistant from two values with the specified precision, the one with fewer 1s
    /// in its binary expansion is chosen. See [`RoundingMode`] for a description of the `Nearest`
    /// rounding mode.
    ///
    /// $$
    /// x \gets \operatorname{csch} x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\operatorname{csch} x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored
    ///   or assumed to be 0.
    /// - If $\Re(\operatorname{csch} x)$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\operatorname{csch} x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\operatorname{csch} x)$ and $p_i$ in place
    ///   of $\Re(\operatorname{csch} x)$ and $p_r$.
    ///
    /// See [`ComplexBigExponentFloat::csch_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::csch_prec_round_assign`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.csch_prec_assign(5, 20);
    /// assert_eq!(x.to_string(), "-1.06+1.527359i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.csch_prec_assign(20, 5);
    /// assert_eq!(x.to_string(), "-1.0899258+1.5i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn csch_prec_assign(&mut self, prec_re: u64, prec_im: u64) -> (Ordering, Ordering) {
        let (z, o_re, o_im) = csch_helper(self, (prec_re, prec_im), (Nearest, Nearest));
        *self = z;
        (o_re, o_im)
    }
}
