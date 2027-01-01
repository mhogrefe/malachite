// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::ComplexFloat;
use crate::complex_float::arithmetic::square::square_prec_of;
use crate::complex_float::exponential::lambert_w::lambert_w_helper;
use core::cmp::Ordering;
use malachite_base::num::exponential::traits::{TreeT, TreeTAssign};
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::integer::Integer;

fn tree_t_helper(
    x: &ComplexFloat,
    k: &Integer,
    precs: (u64, u64),
    (rm_re, rm_im): (RoundingMode, RoundingMode),
) -> (ComplexFloat, Ordering, Ordering) {
    let (w, o_re, o_im) = lambert_w_helper(&-x, k, precs, (-rm_re, -rm_im));
    (-w, o_re.reverse(), o_im.reverse())
}

impl ComplexFloat {
    /// Computes $T_k(x)$, the $k$th branch of the tree function, where $x$ is a [`ComplexFloat`]
    /// and $k$ is an [`Integer`], rounding each part of the result: the real part to `prec_re` bits
    /// with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. The [`ComplexFloat`] is
    /// taken by value. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded value are less than, equal to, or greater than those of the
    /// exact value. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// function; see [`ComplexFloat::lambert_w_prec_round`]. The values of $T_k(x)$ for all
    /// integers $k$ are the solutions $t$ of $te^{-t}=x$. $T_0$ is the principal branch. Each part
    /// is rounded only once.
    ///
    /// The branch cut of $T_0$ consists of the real numbers greater than $1/e$, and the others have
    /// their cuts on the positive real numbers. If $x$ is on a cut, the sign of its zero imaginary
    /// part determines the side, so that $T_{-k}(\overline x)=\overline{T_k(x)}$ for all $x$.
    ///
    /// If $a\leq 1/e$, $T_0(a\pm0.0i)$ is real, and if $0<a<1/e$, $T_{-1}(a-0.0i)$ and
    /// $T_1(a+0.0i)$ are real. The real functions are
    /// [`Float::tree_t0_prec_round`](crate::Float::tree_t0_prec_round) and
    /// [`Float::tree_t_minus_1_prec_round`](crate::Float::tree_t_minus_1_prec_round).
    ///
    /// Special cases:
    /// - $f(x,0)=x$ if $x$ is zero
    /// - $f(x,k)=\infty-(\theta+(2k-1)\pi)i$ if $x$ is zero and $k>0$, and
    ///   $\infty-(\theta+(2k+1)\pi)i$ if $x$ is zero and $k<0$, where $\theta$ is the argument of
    ///   $-x$, with the special cases of [`ComplexFloat::arg_prec_round`]
    /// - $f(x,k)=-\infty-(\theta+2\pi k)i$ if $x$ is infinite and has no NaN part, where $\theta$
    ///   is the argument of $-x$, with the special cases of [`ComplexFloat::arg_prec_round`]
    /// - $f(x,k)=-\infty+\text{NaN}i$ if one part of $x$ is infinite and the other is NaN
    /// - $f(x,k)=\text{NaN}+\text{NaN}i$ if one part of $x$ is NaN and the other is not infinite
    ///
    /// If the imaginary part of the result is zero, its sign is the opposite of that of $k$, or, if
    /// $k=0$, that of the imaginary part of $x$.
    ///
    /// Each part may underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::tree_t_prec`] instead. If you want both parts to have the precision of the
    /// most precise part of the input, consider using [`ComplexFloat::tree_t_round`] instead. If
    /// both of these things are true, consider using [`tree_t`](TreeT::tree_t) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of `k` and of the parts of `self`.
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
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x
    ///     .clone()
    ///     .tree_t_prec_round(&Integer::ONE, 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.812-6.2724533i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.tree_t_prec_round(&Integer::ONE, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.83754253-6.25i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn tree_t_prec_round(
        self,
        k: &Integer,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        tree_t_helper(&self, k, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes $T_k(x)$, the $k$th branch of the tree function, where $x$ is a [`ComplexFloat`]
    /// and $k$ is an [`Integer`], rounding each part of the result: the real part to `prec_re` bits
    /// with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. The [`ComplexFloat`] is
    /// taken by reference. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded value are less than, equal to, or greater than those of the
    /// exact value. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// function; see [`ComplexFloat::lambert_w_prec_round`]. The values of $T_k(x)$ for all
    /// integers $k$ are the solutions $t$ of $te^{-t}=x$. $T_0$ is the principal branch. Each part
    /// is rounded only once.
    ///
    /// The branch cut of $T_0$ consists of the real numbers greater than $1/e$, and the others have
    /// their cuts on the positive real numbers. If $x$ is on a cut, the sign of its zero imaginary
    /// part determines the side, so that $T_{-k}(\overline x)=\overline{T_k(x)}$ for all $x$.
    ///
    /// If $a\leq 1/e$, $T_0(a\pm0.0i)$ is real, and if $0<a<1/e$, $T_{-1}(a-0.0i)$ and
    /// $T_1(a+0.0i)$ are real. The real functions are
    /// [`Float::tree_t0_prec_round`](crate::Float::tree_t0_prec_round) and
    /// [`Float::tree_t_minus_1_prec_round`](crate::Float::tree_t_minus_1_prec_round).
    ///
    /// Special cases:
    /// - $f(x,0)=x$ if $x$ is zero
    /// - $f(x,k)=\infty-(\theta+(2k-1)\pi)i$ if $x$ is zero and $k>0$, and
    ///   $\infty-(\theta+(2k+1)\pi)i$ if $x$ is zero and $k<0$, where $\theta$ is the argument of
    ///   $-x$, with the special cases of [`ComplexFloat::arg_prec_round`]
    /// - $f(x,k)=-\infty-(\theta+2\pi k)i$ if $x$ is infinite and has no NaN part, where $\theta$
    ///   is the argument of $-x$, with the special cases of [`ComplexFloat::arg_prec_round`]
    /// - $f(x,k)=-\infty+\text{NaN}i$ if one part of $x$ is infinite and the other is NaN
    /// - $f(x,k)=\text{NaN}+\text{NaN}i$ if one part of $x$ is NaN and the other is not infinite
    ///
    /// If the imaginary part of the result is zero, its sign is the opposite of that of $k$, or, if
    /// $k=0$, that of the imaginary part of $x$.
    ///
    /// Each part may underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::tree_t_prec_ref`] instead. If you want both parts to have the precision of
    /// the most precise part of the input, consider using [`ComplexFloat::tree_t_round_ref`]
    /// instead. If both of these things are true, consider using [`tree_t`](TreeT::tree_t) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of `k` and of the parts of `self`.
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
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.tree_t_prec_round_ref(&Integer::ONE, 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.812-6.2724533i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.tree_t_prec_round_ref(&Integer::ONE, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.83754253-6.25i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn tree_t_prec_round_ref(
        &self,
        k: &Integer,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        tree_t_helper(self, k, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Replaces a [`ComplexFloat`] $x$ with $T_k(x)$, the $k$th branch of the tree function, where
    /// $k$ is an [`Integer`], rounding each part of the result: the real part to `prec_re` bits
    /// with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. Two [`Ordering`]s are
    /// returned, indicating whether the real and imaginary parts of the rounded value are less
    /// than, equal to, or greater than those of the exact value. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets T_k(x)+\varepsilon_r+\varepsilon_i i.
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
    /// See [`ComplexFloat::tree_t_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::tree_t_prec_assign`] instead. If you want both parts to have the precision
    /// of the most precise part of the input, consider using [`ComplexFloat::tree_t_round_assign`]
    /// instead. If both of these things are true, consider using
    /// [`tree_t_assign`](TreeTAssign::tree_t_assign) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of `k` and of the parts of `self`.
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
    /// use std::cmp::Ordering::*;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.tree_t_prec_round_assign(&Integer::ONE, 5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "0.812-6.2724533i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.tree_t_prec_round_assign(&Integer::ONE, 20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "0.83754253-6.25i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn tree_t_prec_round_assign(
        &mut self,
        k: &Integer,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let (z, o_re, o_im) = tree_t_helper(self, k, (prec_re, prec_im), (rm_re, rm_im));
        *self = z;
        (o_re, o_im)
    }

    /// Computes $T_k(x)$, the $k$th branch of the tree function, where $x$ is a [`ComplexFloat`]
    /// and $k$ is an [`Integer`], rounding the real part of the result to the nearest value with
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
    /// f(x,k,p_r,p_i) = T_k(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(T_k(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(T_k(x))$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(T_k(x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(T_k(x))$ and $p_i$ in place of $\Re(T_k(x))$
    ///   and $p_r$.
    ///
    /// See [`ComplexFloat::tree_t_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::tree_t_prec_round`] instead. If you want both parts to have the precision of
    /// the most precise part of the input, consider using [`tree_t`](TreeT::tree_t) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of `k` and of the parts of `self`.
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
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().tree_t_prec(&Integer::ONE, 5, 20);
    /// assert_eq!(z.to_string(), "0.844-6.2724609i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = x.tree_t_prec(&Integer::ONE, 20, 5);
    /// assert_eq!(z.to_string(), "0.83754253-6.25i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn tree_t_prec(
        self,
        k: &Integer,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        tree_t_helper(&self, k, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes $T_k(x)$, the $k$th branch of the tree function, where $x$ is a [`ComplexFloat`]
    /// and $k$ is an [`Integer`], rounding the real part of the result to the nearest value with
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
    /// f(x,k,p_r,p_i) = T_k(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(T_k(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(T_k(x))$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(T_k(x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(T_k(x))$ and $p_i$ in place of $\Re(T_k(x))$
    ///   and $p_r$.
    ///
    /// See [`ComplexFloat::tree_t_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::tree_t_prec_round_ref`] instead. If you want both parts to have the
    /// precision of the most precise part of the input, consider using [`tree_t`](TreeT::tree_t)
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of `k` and of the parts of `self`.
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
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.tree_t_prec_ref(&Integer::ONE, 5, 20);
    /// assert_eq!(z.to_string(), "0.844-6.2724609i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = x.tree_t_prec_ref(&Integer::ONE, 20, 5);
    /// assert_eq!(z.to_string(), "0.83754253-6.25i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn tree_t_prec_ref(
        &self,
        k: &Integer,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        tree_t_helper(self, k, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Replaces a [`ComplexFloat`] $x$ with $T_k(x)$, the $k$th branch of the tree function, where
    /// $k$ is an [`Integer`], rounding the real part of the result to the nearest value with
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
    /// x \gets T_k(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(T_k(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(T_k(x))$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(T_k(x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(T_k(x))$ and $p_i$ in place of $\Re(T_k(x))$
    ///   and $p_r$.
    ///
    /// See [`ComplexFloat::tree_t_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::tree_t_prec_round_assign`] instead. If you want both parts to have the
    /// precision of the most precise part of the input, consider using
    /// [`tree_t_assign`](TreeTAssign::tree_t_assign) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of `k` and of the parts of `self`.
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
    /// use std::cmp::Ordering::*;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.tree_t_prec_assign(&Integer::ONE, 5, 20);
    /// assert_eq!(x.to_string(), "0.844-6.2724609i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.tree_t_prec_assign(&Integer::ONE, 20, 5);
    /// assert_eq!(x.to_string(), "0.83754253-6.25i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn tree_t_prec_assign(
        &mut self,
        k: &Integer,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        let (z, o_re, o_im) = tree_t_helper(self, k, (prec_re, prec_im), (Nearest, Nearest));
        *self = z;
        (o_re, o_im)
    }

    /// Computes $T_k(x)$, the $k$th branch of the tree function, where $x$ is a [`ComplexFloat`]
    /// and $k$ is an [`Integer`], rounding the real part of the result with `rm_re` and the
    /// imaginary part with `rm_im`. The [`ComplexFloat`] is taken by value. Two [`Ordering`]s are
    /// also returned, indicating whether the real and imaginary parts of the rounded value are less
    /// than, equal to, or greater than those of the exact value. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the input. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,k,m_r,m_i) = T_k(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(T_k(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(T_k(x))$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re(T_k(x))|\rfloor-p+1}$.
    /// - If $\Re(T_k(x))$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(T_k(x))|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(T_k(x))$ and $m_i$ in place of $\Re(T_k(x))$
    ///   and $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::tree_t_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::tree_t_prec_round`] instead. If you know you'll be using `Nearest` for both
    /// parts, consider using [`tree_t`](TreeT::tree_t) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of `k` and of the parts of `self`.
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the result cannot be
    /// represented exactly with the precision of the result.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::basic::traits::One;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use malachite_nz::integer::Integer;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().tree_t_round(&Integer::ONE, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.8375422880-6.272460878i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.tree_t_round(&Integer::ONE, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.8375422955-6.272460878i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn tree_t_round(
        self,
        k: &Integer,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = square_prec_of(&self);
        tree_t_helper(&self, k, (prec, prec), (rm_re, rm_im))
    }

    /// Computes $T_k(x)$, the $k$th branch of the tree function, where $x$ is a [`ComplexFloat`]
    /// and $k$ is an [`Integer`], rounding the real part of the result with `rm_re` and the
    /// imaginary part with `rm_im`. The [`ComplexFloat`] is taken by reference. Two [`Ordering`]s
    /// are also returned, indicating whether the real and imaginary parts of the rounded value are
    /// less than, equal to, or greater than those of the exact value. Whenever a part of the result
    /// is NaN, its [`Ordering`] is `Equal`.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the input. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,k,m_r,m_i) = T_k(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(T_k(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(T_k(x))$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re(T_k(x))|\rfloor-p+1}$.
    /// - If $\Re(T_k(x))$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(T_k(x))|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(T_k(x))$ and $m_i$ in place of $\Re(T_k(x))$
    ///   and $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::tree_t_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::tree_t_prec_round_ref`] instead. If you know you'll be using `Nearest` for
    /// both parts, consider using [`tree_t`](TreeT::tree_t) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of `k` and of the parts of `self`.
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the result cannot be
    /// represented exactly with the precision of the result.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::basic::traits::One;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use malachite_nz::integer::Integer;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.tree_t_round_ref(&Integer::ONE, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.8375422880-6.272460878i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.tree_t_round_ref(&Integer::ONE, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.8375422955-6.272460878i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn tree_t_round_ref(
        &self,
        k: &Integer,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = square_prec_of(self);
        tree_t_helper(self, k, (prec, prec), (rm_re, rm_im))
    }

    /// Replaces a [`ComplexFloat`] $x$ with $T_k(x)$, the $k$th branch of the tree function, where
    /// $k$ is an [`Integer`], rounding the real part of the result with `rm_re` and the imaginary
    /// part with `rm_im`. Two [`Ordering`]s are returned, indicating whether the real and imaginary
    /// parts of the rounded value are less than, equal to, or greater than those of the exact
    /// value. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the input. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets T_k(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(T_k(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(T_k(x))$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re(T_k(x))|\rfloor-p+1}$.
    /// - If $\Re(T_k(x))$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(T_k(x))|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(T_k(x))$ and $m_i$ in place of $\Re(T_k(x))$
    ///   and $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::tree_t_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::tree_t_prec_round_assign`] instead. If you know you'll be using `Nearest`
    /// for both parts, consider using [`tree_t_assign`](TreeTAssign::tree_t_assign) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of `k` and of the parts of `self`.
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the result cannot be
    /// represented exactly with the precision of the result.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::basic::traits::One;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use malachite_nz::integer::Integer;
    /// use std::cmp::Ordering::*;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.tree_t_round_assign(&Integer::ONE, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "0.8375422880-6.272460878i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.tree_t_round_assign(&Integer::ONE, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "0.8375422955-6.272460878i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn tree_t_round_assign(
        &mut self,
        k: &Integer,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let prec = square_prec_of(self);
        let (z, o_re, o_im) = tree_t_helper(self, k, (prec, prec), (rm_re, rm_im));
        *self = z;
        (o_re, o_im)
    }
}

impl TreeT<&Integer> for ComplexFloat {
    type Output = Self;

    /// Computes $T_k(x)$, the $k$th branch of the tree function, where $x$ is a [`ComplexFloat`]
    /// and $k$ is an [`Integer`], rounding both parts of the result to the nearest value. The
    /// [`ComplexFloat`] is taken by value.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the input. If a part of the value is equidistant from two [`Float`](crate::Float)s with
    /// that precision, the one with fewer 1s in its binary expansion is chosen. See
    /// [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,k) = T_k(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(T_k(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(T_k(x))$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(T_k(x))|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(T_k(x))$ in place of $\Re(T_k(x))$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::tree_t_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::tree_t_round`]
    /// instead. If you want to specify the output precisions, consider using
    /// [`ComplexFloat::tree_t_prec`]. If you want both of these things, consider using
    /// [`ComplexFloat::tree_t_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of `k` and of the parts of `self`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::basic::traits::One;
    /// use malachite_base::num::exponential::traits::TreeT;
    /// use malachite_float::ComplexFloat;
    /// use malachite_nz::integer::Integer;
    ///
    /// assert_eq!(
    ///     ComplexFloat::from_str("0.33333333-2.7182818i")
    ///         .unwrap()
    ///         .tree_t(&Integer::ONE)
    ///         .to_string(),
    ///     "0.8375422955-6.272460878i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("1.000")
    ///         .unwrap()
    ///         .tree_t(&Integer::ONE)
    ///         .to_string(),
    ///     "0.25-1.0i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("0.0")
    ///         .unwrap()
    ///         .tree_t(&Integer::ONE)
    ///         .to_string(),
    ///     "Infinity-0.0i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("Infinity+1.0i")
    ///         .unwrap()
    ///         .tree_t(&Integer::ONE)
    ///         .to_string(),
    ///     "-Infinity-4.0i"
    /// );
    /// ```
    #[inline]
    fn tree_t(self, k: &Integer) -> Self {
        self.tree_t_round(k, Nearest, Nearest).0
    }
}

impl TreeT<&Integer> for &ComplexFloat {
    type Output = ComplexFloat;

    /// Computes $T_k(x)$, the $k$th branch of the tree function, where $x$ is a [`ComplexFloat`]
    /// and $k$ is an [`Integer`], rounding both parts of the result to the nearest value. The
    /// [`ComplexFloat`] is taken by reference.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the input. If a part of the value is equidistant from two [`Float`](crate::Float)s with
    /// that precision, the one with fewer 1s in its binary expansion is chosen. See
    /// [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,k) = T_k(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(T_k(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(T_k(x))$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(T_k(x))|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(T_k(x))$ in place of $\Re(T_k(x))$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::tree_t_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::tree_t_round`]
    /// instead. If you want to specify the output precisions, consider using
    /// [`ComplexFloat::tree_t_prec`]. If you want both of these things, consider using
    /// [`ComplexFloat::tree_t_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of `k` and of the parts of `self`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::basic::traits::One;
    /// use malachite_base::num::exponential::traits::TreeT;
    /// use malachite_float::ComplexFloat;
    /// use malachite_nz::integer::Integer;
    ///
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("0.33333333-2.7182818i").unwrap())
    ///         .tree_t(&Integer::ONE)
    ///         .to_string(),
    ///     "0.8375422955-6.272460878i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("1.000").unwrap())
    ///         .tree_t(&Integer::ONE)
    ///         .to_string(),
    ///     "0.25-1.0i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("0.0").unwrap())
    ///         .tree_t(&Integer::ONE)
    ///         .to_string(),
    ///     "Infinity-0.0i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("Infinity+1.0i").unwrap())
    ///         .tree_t(&Integer::ONE)
    ///         .to_string(),
    ///     "-Infinity-4.0i"
    /// );
    /// ```
    #[inline]
    fn tree_t(self, k: &Integer) -> ComplexFloat {
        self.tree_t_round_ref(k, Nearest, Nearest).0
    }
}

impl TreeTAssign<&Integer> for ComplexFloat {
    /// Replaces a [`ComplexFloat`] $x$ with $T_k(x)$, the $k$th branch of the tree function, where
    /// $k$ is an [`Integer`], rounding both parts of the result to the nearest value.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the input. If a part of the value is equidistant from two [`Float`](crate::Float)s with
    /// that precision, the one with fewer 1s in its binary expansion is chosen. See
    /// [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets T_k(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(T_k(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(T_k(x))$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(T_k(x))|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(T_k(x))$ in place of $\Re(T_k(x))$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::tree_t_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::tree_t_round_assign`] instead. If you want to specify the output precisions,
    /// consider using [`ComplexFloat::tree_t_prec_assign`]. If you want both of these things,
    /// consider using [`ComplexFloat::tree_t_prec_round_assign`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of `k` and of the parts of `self`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::basic::traits::One;
    /// use malachite_base::num::exponential::traits::TreeTAssign;
    /// use malachite_float::ComplexFloat;
    /// use malachite_nz::integer::Integer;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// x.tree_t_assign(&Integer::ONE);
    /// assert_eq!(x.to_string(), "0.8375422955-6.272460878i");
    /// ```
    #[inline]
    fn tree_t_assign(&mut self, k: &Integer) {
        self.tree_t_round_assign(k, Nearest, Nearest);
    }
}
