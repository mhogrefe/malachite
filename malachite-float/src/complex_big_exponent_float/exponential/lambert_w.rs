// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::exponential::lambert_w_parts::unrounded_lambert_w;
use core::cmp::Ordering;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::integer::Integer;

pub(crate) fn lambert_w_helper(
    x: &ComplexBigExponentFloat,
    k: &Integer,
    (prec_re, prec_im): (u64, u64),
    (rm_re, rm_im): (RoundingMode, RoundingMode),
) -> (ComplexBigExponentFloat, Ordering, Ordering) {
    assert_ne!(prec_re, 0);
    assert_ne!(prec_im, 0);
    let [real, imaginary] = unrounded_lambert_w(x, false, k, [prec_re, prec_im]);
    ComplexBigExponentFloat { real, imaginary }.round_to_prec_round(prec_re, prec_im, rm_re, rm_im)
}

impl ComplexBigExponentFloat {
    /// Computes $W_k(x)$, the $k$th branch of the Lambert $W$ function, where $x$ is a
    /// [`ComplexBigExponentFloat`] and $k$ is an [`Integer`], rounding each part of the result: the
    /// real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with
    /// `rm_im`. The [`ComplexBigExponentFloat`] is taken by value. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded value are less
    /// than, equal to, or greater than those of the exact value. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,k,p_r,p_i,m_r,m_i) = W_k(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(W_k(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(W_k(x))$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re(W_k(x))|\rfloor-p_r+1}$.
    /// - If $\Re(W_k(x))$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(W_k(x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(W_k(x))$, $p_i$, and $m_i$ in place of
    ///   $\Re(W_k(x))$, $p_r$, and $m_r$.
    ///
    /// The values of $W_k(x)$ for all integers $k$ are the solutions $w$ of $we^w=x$. $W_0$ is the
    /// principal branch. The branches are numbered so that $W_k(x)+\ln W_k(x)=\ln x+2\pi ik$,
    /// except where $W_{-1}(x)$ is real. Each part is rounded only once.
    ///
    /// The branch cut of $W_0$ consists of the real numbers less than $-1/e$, and the others have
    /// their cuts on the negative real numbers. If $x$ is on a cut, the result is the limit from
    /// above.
    ///
    /// If $x\geq -1/e$ is real, $W_0(x)$ is real, and if $-1/e<x<0$, so is $W_{-1}(x)$. The real
    /// functions are
    /// [`BigExponentFloat::lambert_w0_prec_round`](crate::BigExponentFloat::lambert_w0_prec_round)
    /// and [`BigExponentFloat::lambert_w_minus_1_prec_round`](
    /// crate::BigExponentFloat::lambert_w_minus_1_prec_round).
    ///
    /// Special cases:
    /// - $f(0,0)=0$
    /// - $f(0,k)=-\infty+(2k-1)\pi i$ if $k>0$, and $-\infty+(2k+1)\pi i$ if $k<0$
    /// - $f(x,k)=\infty+(\theta+2\pi k)i$ if $x$ is infinite and has no NaN part, where $\theta$ is
    ///   its argument, with the special cases of [`ComplexBigExponentFloat::arg_prec_round`]
    /// - $f(x,k)=\infty+\text{NaN}i$ if one part of $x$ is infinite and the other is NaN
    /// - $f(x,k)=\text{NaN}+\text{NaN}i$ if one part of $x$ is NaN and the other is not infinite
    ///
    /// The result never overflows or underflows.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::lambert_w_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of `k`, of the parts of `self`, and of their exponents.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the result cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::basic::traits::One;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_nz::integer::Integer;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x
    ///     .clone()
    ///     .lambert_w_prec_round(&Integer::ONE, 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-0.164+3.2135048i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.lambert_w_prec_round(&Integer::ONE, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-0.1611547+3.25i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn lambert_w_prec_round(
        self,
        k: &Integer,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        lambert_w_helper(&self, k, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes $W_k(x)$, the $k$th branch of the Lambert $W$ function, where $x$ is a
    /// [`ComplexBigExponentFloat`] and $k$ is an [`Integer`], rounding each part of the result: the
    /// real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with
    /// `rm_im`. The [`ComplexBigExponentFloat`] is taken by reference. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded value are less
    /// than, equal to, or greater than those of the exact value. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,k,p_r,p_i,m_r,m_i) = W_k(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(W_k(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(W_k(x))$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re(W_k(x))|\rfloor-p_r+1}$.
    /// - If $\Re(W_k(x))$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(W_k(x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(W_k(x))$, $p_i$, and $m_i$ in place of
    ///   $\Re(W_k(x))$, $p_r$, and $m_r$.
    ///
    /// The values of $W_k(x)$ for all integers $k$ are the solutions $w$ of $we^w=x$. $W_0$ is the
    /// principal branch. The branches are numbered so that $W_k(x)+\ln W_k(x)=\ln x+2\pi ik$,
    /// except where $W_{-1}(x)$ is real. Each part is rounded only once.
    ///
    /// The branch cut of $W_0$ consists of the real numbers less than $-1/e$, and the others have
    /// their cuts on the negative real numbers. If $x$ is on a cut, the result is the limit from
    /// above.
    ///
    /// If $x\geq -1/e$ is real, $W_0(x)$ is real, and if $-1/e<x<0$, so is $W_{-1}(x)$. The real
    /// functions are
    /// [`BigExponentFloat::lambert_w0_prec_round`](crate::BigExponentFloat::lambert_w0_prec_round)
    /// and [`BigExponentFloat::lambert_w_minus_1_prec_round`](
    /// crate::BigExponentFloat::lambert_w_minus_1_prec_round).
    ///
    /// Special cases:
    /// - $f(0,0)=0$
    /// - $f(0,k)=-\infty+(2k-1)\pi i$ if $k>0$, and $-\infty+(2k+1)\pi i$ if $k<0$
    /// - $f(x,k)=\infty+(\theta+2\pi k)i$ if $x$ is infinite and has no NaN part, where $\theta$ is
    ///   its argument, with the special cases of [`ComplexBigExponentFloat::arg_prec_round`]
    /// - $f(x,k)=\infty+\text{NaN}i$ if one part of $x$ is infinite and the other is NaN
    /// - $f(x,k)=\text{NaN}+\text{NaN}i$ if one part of $x$ is NaN and the other is not infinite
    ///
    /// The result never overflows or underflows.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::lambert_w_prec_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of `k`, of the parts of `self`, and of their exponents.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the result cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::basic::traits::One;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_nz::integer::Integer;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.lambert_w_prec_round_ref(&Integer::ONE, 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-0.164+3.2135048i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.lambert_w_prec_round_ref(&Integer::ONE, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-0.1611547+3.25i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn lambert_w_prec_round_ref(
        &self,
        k: &Integer,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        lambert_w_helper(self, k, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Replaces a [`ComplexBigExponentFloat`] $x$ with $W_k(x)$, the $k$th branch of the Lambert
    /// $W$ function, where $k$ is an [`Integer`], rounding each part of the result: the real part
    /// to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. Two
    /// [`Ordering`]s are returned, indicating whether the real and imaginary parts of the rounded
    /// value are less than, equal to, or greater than those of the exact value. Whenever a part of
    /// the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets W_k(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(W_k(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(W_k(x))$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re(W_k(x))|\rfloor-p_r+1}$.
    /// - If $\Re(W_k(x))$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(W_k(x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(W_k(x))$, $p_i$, and $m_i$ in place of
    ///   $\Re(W_k(x))$, $p_r$, and $m_r$.
    ///
    /// See [`ComplexBigExponentFloat::lambert_w_prec_round`] for the special cases.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::lambert_w_prec_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of `k`, of the parts of `self`, and of their exponents.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the result cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::basic::traits::One;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_nz::integer::Integer;
    /// use std::cmp::Ordering::*;
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.lambert_w_prec_round_assign(&Integer::ONE, 5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "-0.164+3.2135048i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.lambert_w_prec_round_assign(&Integer::ONE, 20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "-0.1611547+3.25i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn lambert_w_prec_round_assign(
        &mut self,
        k: &Integer,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let (z, o_re, o_im) = lambert_w_helper(self, k, (prec_re, prec_im), (rm_re, rm_im));
        *self = z;
        (o_re, o_im)
    }

    /// Computes $W_k(x)$, the $k$th branch of the Lambert $W$ function, where $x$ is a
    /// [`ComplexBigExponentFloat`] and $k$ is an [`Integer`], rounding the real part of the result
    /// to the nearest value with `prec_re` bits, and the imaginary part to the nearest value with
    /// `prec_im` bits. The [`ComplexBigExponentFloat`] is taken by value. Two [`Ordering`]s are
    /// also returned, indicating whether the real and imaginary parts of the rounded value are less
    /// than, equal to, or greater than those of the exact value. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part of the value is equidistant from two values with the specified precision, the one
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,k,p_r,p_i) = W_k(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(W_k(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(W_k(x))$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(W_k(x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(W_k(x))$ and $p_i$ in place of $\Re(W_k(x))$
    ///   and $p_r$.
    ///
    /// See [`ComplexBigExponentFloat::lambert_w_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::lambert_w_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of `k`, of the parts of `self`, and of their exponents.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::basic::traits::One;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_nz::integer::Integer;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().lambert_w_prec(&Integer::ONE, 5, 20);
    /// assert_eq!(z.to_string(), "-0.164+3.21350i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = x.lambert_w_prec(&Integer::ONE, 20, 5);
    /// assert_eq!(z.to_string(), "-0.1611547+3.25i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn lambert_w_prec(
        self,
        k: &Integer,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        lambert_w_helper(&self, k, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes $W_k(x)$, the $k$th branch of the Lambert $W$ function, where $x$ is a
    /// [`ComplexBigExponentFloat`] and $k$ is an [`Integer`], rounding the real part of the result
    /// to the nearest value with `prec_re` bits, and the imaginary part to the nearest value with
    /// `prec_im` bits. The [`ComplexBigExponentFloat`] is taken by reference. Two [`Ordering`]s are
    /// also returned, indicating whether the real and imaginary parts of the rounded value are less
    /// than, equal to, or greater than those of the exact value. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part of the value is equidistant from two values with the specified precision, the one
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,k,p_r,p_i) = W_k(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(W_k(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(W_k(x))$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(W_k(x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(W_k(x))$ and $p_i$ in place of $\Re(W_k(x))$
    ///   and $p_r$.
    ///
    /// See [`ComplexBigExponentFloat::lambert_w_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::lambert_w_prec_round_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of `k`, of the parts of `self`, and of their exponents.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::basic::traits::One;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_nz::integer::Integer;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.lambert_w_prec_ref(&Integer::ONE, 5, 20);
    /// assert_eq!(z.to_string(), "-0.164+3.21350i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = x.lambert_w_prec_ref(&Integer::ONE, 20, 5);
    /// assert_eq!(z.to_string(), "-0.1611547+3.25i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn lambert_w_prec_ref(
        &self,
        k: &Integer,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        lambert_w_helper(self, k, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Replaces a [`ComplexBigExponentFloat`] $x$ with $W_k(x)$, the $k$th branch of the Lambert
    /// $W$ function, where $k$ is an [`Integer`], rounding the real part of the result to the
    /// nearest value with `prec_re` bits, and the imaginary part to the nearest value with
    /// `prec_im` bits. Two [`Ordering`]s are returned, indicating whether the real and imaginary
    /// parts of the rounded value are less than, equal to, or greater than those of the exact
    /// value. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part of the value is equidistant from two values with the specified precision, the one
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets W_k(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(W_k(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(W_k(x))$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(W_k(x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(W_k(x))$ and $p_i$ in place of $\Re(W_k(x))$
    ///   and $p_r$.
    ///
    /// See [`ComplexBigExponentFloat::lambert_w_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::lambert_w_prec_round_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of `k`, of the parts of `self`, and of their exponents.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::basic::traits::One;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_nz::integer::Integer;
    /// use std::cmp::Ordering::*;
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.lambert_w_prec_assign(&Integer::ONE, 5, 20);
    /// assert_eq!(x.to_string(), "-0.164+3.21350i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.lambert_w_prec_assign(&Integer::ONE, 20, 5);
    /// assert_eq!(x.to_string(), "-0.1611547+3.25i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn lambert_w_prec_assign(
        &mut self,
        k: &Integer,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        let (z, o_re, o_im) = lambert_w_helper(self, k, (prec_re, prec_im), (Nearest, Nearest));
        *self = z;
        (o_re, o_im)
    }
}
