// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::complex_float::exponential::lambert_w_gaussian_rational::*;
use crate::{ComplexFloat, Float};
use core::cmp::Ordering::{self, *};
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::integer::Integer;
use malachite_q::gaussian_rational::GaussianRational;

fn tree_t_gaussian_rational_helper(
    x: &GaussianRational,
    k: &Integer,
    precs: (u64, u64),
    (rm_re, rm_im): (RoundingMode, RoundingMode),
) -> (ComplexFloat, Ordering, Ordering) {
    let (w, o_re, o_im) = lambert_w_gaussian_rational_helper(&-x, k, precs, (-rm_re, -rm_im));
    // An exact zero stays positive.
    let negated = |x: Float, o| if x == 0u32 && o == Equal { x } else { -x };
    let t = ComplexFloat {
        real: negated(w.real, o_re),
        imaginary: negated(w.imaginary, o_im),
    };
    (t, o_re.reverse(), o_im.reverse())
}

impl ComplexFloat {
    /// Computes $T_k(x)$, the $k$th branch of the tree function, where $x$ is a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational) and $k$ is an
    /// [`Integer`], rounding each part of the result: the real part to `prec_re` bits with `rm_re`,
    /// and the imaginary part to `prec_im` bits with `rm_im`, and returning the result as a
    /// [`ComplexFloat`]. The [`GaussianRational`] is taken by value. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded value are less
    /// than, equal to, or greater than those of the exact value. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,k,p_r,p_i,m_r,m_i) = T_k(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(T_k(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(T_k(x))$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re(T_k(x))|\rfloor-p_r+1}$.
    /// - If $\Re(T_k(x))$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(T_k(x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(T_k(x))$, $p_i$, and $m_i$ in place of
    ///   $\Re(T_k(x))$, $p_r$, and $m_r$.
    ///
    /// The tree function is $T_k(x)=-W_k(-x)$, where $W_k$ is the $k$th branch of the Lambert $W$
    /// function; see [`ComplexFloat::lambert_w_gaussian_rational_prec_round`]. The values of
    /// $T_k(x)$ for all integers $k$ are the solutions $t$ of $te^{-t}=x$. $T_0$ is the principal
    /// branch. The [`GaussianRational`] is not rounded first, so each part of the result is rounded
    /// only once.
    ///
    /// The branch cut of $T_0$ consists of the real numbers greater than $1/e$, and the others have
    /// their cuts on the positive real numbers. If $x$ is on a cut, the result is the limit from
    /// below, since $-x$ is on a cut of $W_k$, where the result is the limit from above.
    ///
    /// If $x\leq 1/e$ is real, $T_0(x)$ is real, and if $0<x<1/e$, so is $T_{-1}(x)$. The real
    /// functions are
    /// [`Float::tree_t0_rational_prec_round`](crate::Float::tree_t0_rational_prec_round) and
    /// [`Float::tree_t_minus_1_rational_prec_round`](
    /// crate::Float::tree_t_minus_1_rational_prec_round).
    ///
    /// Special cases:
    /// - $f(0,0)=0$
    /// - $f(0,k)=\infty-(2k-1)\pi i$ if $k>0$, and $\infty-(2k+1)\pi i$ if $k<0$
    ///
    /// A part of the result that is exactly zero is positive.
    ///
    /// Each part may underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::tree_t_gaussian_rational_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of `k` and of the numerators and the denominator of `x`.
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
    /// use malachite_float::ComplexFloat;
    /// use malachite_nz::integer::Integer;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexFloat::tree_t_gaussian_rational_prec_round(
    ///     x.clone(),
    ///     &Integer::ONE,
    ///     5,
    ///     20,
    ///     Floor,
    ///     Ceiling,
    /// );
    /// assert_eq!(z.to_string(), "0.812-6.2723999i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::tree_t_gaussian_rational_prec_round(
    ///     x,
    ///     &Integer::ONE,
    ///     20,
    ///     5,
    ///     Nearest,
    ///     Nearest,
    /// );
    /// assert_eq!(z.to_string(), "0.83901405-6.25i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn tree_t_gaussian_rational_prec_round(
        x: GaussianRational,
        k: &Integer,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        tree_t_gaussian_rational_helper(&x, k, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes $T_k(x)$, the $k$th branch of the tree function, where $x$ is a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational) and $k$ is an
    /// [`Integer`], rounding each part of the result: the real part to `prec_re` bits with `rm_re`,
    /// and the imaginary part to `prec_im` bits with `rm_im`, and returning the result as a
    /// [`ComplexFloat`]. The [`GaussianRational`] is taken by reference. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded value are less
    /// than, equal to, or greater than those of the exact value. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,k,p_r,p_i,m_r,m_i) = T_k(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(T_k(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(T_k(x))$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re(T_k(x))|\rfloor-p_r+1}$.
    /// - If $\Re(T_k(x))$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(T_k(x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(T_k(x))$, $p_i$, and $m_i$ in place of
    ///   $\Re(T_k(x))$, $p_r$, and $m_r$.
    ///
    /// The tree function is $T_k(x)=-W_k(-x)$, where $W_k$ is the $k$th branch of the Lambert $W$
    /// function; see [`ComplexFloat::lambert_w_gaussian_rational_prec_round`]. The values of
    /// $T_k(x)$ for all integers $k$ are the solutions $t$ of $te^{-t}=x$. $T_0$ is the principal
    /// branch. The [`GaussianRational`] is not rounded first, so each part of the result is rounded
    /// only once.
    ///
    /// The branch cut of $T_0$ consists of the real numbers greater than $1/e$, and the others have
    /// their cuts on the positive real numbers. If $x$ is on a cut, the result is the limit from
    /// below, since $-x$ is on a cut of $W_k$, where the result is the limit from above.
    ///
    /// If $x\leq 1/e$ is real, $T_0(x)$ is real, and if $0<x<1/e$, so is $T_{-1}(x)$. The real
    /// functions are
    /// [`Float::tree_t0_rational_prec_round`](crate::Float::tree_t0_rational_prec_round) and
    /// [`Float::tree_t_minus_1_rational_prec_round`](
    /// crate::Float::tree_t_minus_1_rational_prec_round).
    ///
    /// Special cases:
    /// - $f(0,0)=0$
    /// - $f(0,k)=\infty-(2k-1)\pi i$ if $k>0$, and $\infty-(2k+1)\pi i$ if $k<0$
    ///
    /// A part of the result that is exactly zero is positive.
    ///
    /// Each part may underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::tree_t_gaussian_rational_prec_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of `k` and of the numerators and the denominator of `x`.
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
    /// use malachite_float::ComplexFloat;
    /// use malachite_nz::integer::Integer;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexFloat::tree_t_gaussian_rational_prec_round_ref(
    ///     &x,
    ///     &Integer::ONE,
    ///     5,
    ///     20,
    ///     Floor,
    ///     Ceiling,
    /// );
    /// assert_eq!(z.to_string(), "0.812-6.2723999i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::tree_t_gaussian_rational_prec_round_ref(
    ///     &x,
    ///     &Integer::ONE,
    ///     20,
    ///     5,
    ///     Nearest,
    ///     Nearest,
    /// );
    /// assert_eq!(z.to_string(), "0.83901405-6.25i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn tree_t_gaussian_rational_prec_round_ref(
        x: &GaussianRational,
        k: &Integer,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        tree_t_gaussian_rational_helper(x, k, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes $T_k(x)$, the $k$th branch of the tree function, where $x$ is a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational) and $k$ is an
    /// [`Integer`], rounding the real part of the result to the nearest value with `prec_re` bits,
    /// and the imaginary part to the nearest value with `prec_im` bits, and returning the result as
    /// a [`ComplexFloat`]. The [`GaussianRational`] is taken by value. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded value are less
    /// than, equal to, or greater than those of the exact value. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part of the value is equidistant from two values with the specified precision, the one
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,k,p_r,p_i) = T_k(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(T_k(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(T_k(x))$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(T_k(x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(T_k(x))$ and $p_i$ in place of $\Re(T_k(x))$
    ///   and $p_r$.
    ///
    /// See [`ComplexFloat::tree_t_gaussian_rational_prec_round`] for the special cases, overflow,
    /// and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::tree_t_gaussian_rational_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of `k` and of the numerators and the denominator of `x`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::basic::traits::One;
    /// use malachite_float::ComplexFloat;
    /// use malachite_nz::integer::Integer;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::tree_t_gaussian_rational_prec(x.clone(), &Integer::ONE, 5, 20);
    /// assert_eq!(z.to_string(), "0.844-6.2724075i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::tree_t_gaussian_rational_prec(x, &Integer::ONE, 20, 5);
    /// assert_eq!(z.to_string(), "0.83901405-6.25i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn tree_t_gaussian_rational_prec(
        x: GaussianRational,
        k: &Integer,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        tree_t_gaussian_rational_helper(&x, k, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes $T_k(x)$, the $k$th branch of the tree function, where $x$ is a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational) and $k$ is an
    /// [`Integer`], rounding the real part of the result to the nearest value with `prec_re` bits,
    /// and the imaginary part to the nearest value with `prec_im` bits, and returning the result as
    /// a [`ComplexFloat`]. The [`GaussianRational`] is taken by reference. Two [`Ordering`]s are
    /// also returned, indicating whether the real and imaginary parts of the rounded value are less
    /// than, equal to, or greater than those of the exact value. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part of the value is equidistant from two values with the specified precision, the one
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,k,p_r,p_i) = T_k(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(T_k(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(T_k(x))$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(T_k(x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(T_k(x))$ and $p_i$ in place of $\Re(T_k(x))$
    ///   and $p_r$.
    ///
    /// See [`ComplexFloat::tree_t_gaussian_rational_prec_round`] for the special cases, overflow,
    /// and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::tree_t_gaussian_rational_prec_round_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of `k` and of the numerators and the denominator of `x`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::basic::traits::One;
    /// use malachite_float::ComplexFloat;
    /// use malachite_nz::integer::Integer;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::tree_t_gaussian_rational_prec_ref(&x, &Integer::ONE, 5, 20);
    /// assert_eq!(z.to_string(), "0.844-6.2724075i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::tree_t_gaussian_rational_prec_ref(&x, &Integer::ONE, 20, 5);
    /// assert_eq!(z.to_string(), "0.83901405-6.25i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn tree_t_gaussian_rational_prec_ref(
        x: &GaussianRational,
        k: &Integer,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        tree_t_gaussian_rational_helper(x, k, (prec_re, prec_im), (Nearest, Nearest))
    }
}
