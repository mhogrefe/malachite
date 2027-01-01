// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::exponential::compound::unrounded_compound;
use crate::complex_big_exponent_float::rounding::round_with_signed_zeros;
use crate::complex_float::arithmetic::pow_integer::{pow_integer_helper, zero_part_signs};
use crate::complex_float::arithmetic::square::square_prec_of;
use crate::{ComplexFloat, Float};
use core::cmp::Ordering;
use malachite_base::num::basic::traits::One;
use malachite_base::num::exponential::traits::{Compound, CompoundAssign};
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::integer::Integer;

fn compound_helper(
    z: &ComplexFloat,
    n: i64,
    precs: (u64, u64),
    rms: (RoundingMode, RoundingMode),
) -> (ComplexFloat, Ordering, Ordering) {
    assert_ne!(precs.0, 0);
    assert_ne!(precs.1, 0);
    // The signs of the parts of this number are those of 1 + z, and it has the same zero, infinite,
    // and NaN parts.
    let z_plus_1 = ComplexFloat {
        real: if z.real.is_finite() {
            z.real.add_prec_round_ref_val(Float::ONE, 1, Down).0
        } else {
            z.real.clone()
        },
        imaginary: z.imaginary.clone(),
    };
    let n_integer = Integer::from(n);
    if n != 0 && z_plus_1.real.is_finite() && z_plus_1.imaginary.is_finite() && z_plus_1 != 0u32 {
        round_with_signed_zeros(
            unrounded_compound(&ComplexBigExponentFloat::from(z), n, precs),
            zero_part_signs(&z_plus_1, &n_integer),
            precs,
            rms,
        )
    } else {
        pow_integer_helper(&z_plus_1, &n_integer, precs, rms)
    }
}

impl ComplexFloat {
    /// Computes $(1+x)^n$, where $x$ is a [`ComplexFloat`] and $n$ is an [`i64`], rounding each
    /// part of the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`. The [`ComplexFloat`] is taken by value. Two [`Ordering`]s are
    /// also returned, indicating whether the real and imaginary parts of the rounded power are less
    /// than, equal to, or greater than those of the exact power. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,n,p_r,p_i,m_r,m_i) = (1+x)^n+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re((1+x)^n)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re((1+x)^n)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re((1+x)^n)|\rfloor-p_r+1}$.
    /// - If $\Re((1+x)^n)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re((1+x)^n)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im((1+x)^n)$, $p_i$, and $m_i$ in place of
    ///   $\Re((1+x)^n)$, $p_r$, and $m_r$.
    ///
    /// $1+x$ is not rounded first, so each part of the result is rounded only once, and the result
    /// is accurate even if $x$ is close to 0 or to -1.
    ///
    /// The special cases are those of [`ComplexFloat::pow_s_prec_round`] for $1+x$, where
    /// $1+(-1.0\pm0.0i)=0.0\pm0.0i$. In particular, $f(x,0)=1.0+0.0i$ for any $x$, even if a part
    /// of $x$ is NaN.
    ///
    /// The [real function](crate::Float::compound_prec_round) is NaN if $x<-1$, but this one is
    /// not: $f(-3,3)=-8$.
    ///
    /// Each part may overflow or underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::compound_prec`] instead. If you want both parts to have the precision of the
    /// most precise part of the input, consider using [`ComplexFloat::compound_round`] instead. If
    /// both of these things are true, consider using [`compound`](Compound::compound) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m(n + m) \log (n + m) \log\log (n + m))$
    ///
    /// $M(n, m) = O((n + m) \log (n + m))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self`, and $m$ is the number of significant
    /// bits of the exponent.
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
    /// let (z, o_re, o_im) = x.clone().compound_prec_round(-3, 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-0.0371-0.0072543845i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.compound_prec_round(-3, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-0.035292685-0.00732i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn compound_prec_round(
        self,
        n: i64,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        compound_helper(&self, n, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes $(1+x)^n$, where $x$ is a [`ComplexFloat`] and $n$ is an [`i64`], rounding each
    /// part of the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`. The [`ComplexFloat`] is taken by reference. Two [`Ordering`]s
    /// are also returned, indicating whether the real and imaginary parts of the rounded power are
    /// less than, equal to, or greater than those of the exact power. Whenever a part of the result
    /// is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,n,p_r,p_i,m_r,m_i) = (1+x)^n+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re((1+x)^n)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re((1+x)^n)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re((1+x)^n)|\rfloor-p_r+1}$.
    /// - If $\Re((1+x)^n)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re((1+x)^n)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im((1+x)^n)$, $p_i$, and $m_i$ in place of
    ///   $\Re((1+x)^n)$, $p_r$, and $m_r$.
    ///
    /// $1+x$ is not rounded first, so each part of the result is rounded only once, and the result
    /// is accurate even if $x$ is close to 0 or to -1.
    ///
    /// The special cases are those of [`ComplexFloat::pow_s_prec_round`] for $1+x$, where
    /// $1+(-1.0\pm0.0i)=0.0\pm0.0i$. In particular, $f(x,0)=1.0+0.0i$ for any $x$, even if a part
    /// of $x$ is NaN.
    ///
    /// The [real function](crate::Float::compound_prec_round) is NaN if $x<-1$, but this one is
    /// not: $f(-3,3)=-8$.
    ///
    /// Each part may overflow or underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::compound_prec_ref`] instead. If you want both parts to have the precision of
    /// the most precise part of the input, consider using [`ComplexFloat::compound_round_ref`]
    /// instead. If both of these things are true, consider using [`compound`](Compound::compound)
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m(n + m) \log (n + m) \log\log (n + m))$
    ///
    /// $M(n, m) = O((n + m) \log (n + m))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self`, and $m$ is the number of significant
    /// bits of the exponent.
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
    /// let (z, o_re, o_im) = x.compound_prec_round_ref(-3, 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-0.0371-0.0072543845i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.compound_prec_round_ref(-3, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-0.035292685-0.00732i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn compound_prec_round_ref(
        &self,
        n: i64,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        compound_helper(self, n, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes $(1+x)^n$ in place, where $x$ is a [`ComplexFloat`] and $n$ is an [`i64`], rounding
    /// each part of the result: the real part to `prec_re` bits with `rm_re`, and the imaginary
    /// part to `prec_im` bits with `rm_im`. Two [`Ordering`]s are returned, indicating whether the
    /// real and imaginary parts of the rounded power are less than, equal to, or greater than those
    /// of the exact power. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets (1+x)^n+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re((1+x)^n)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re((1+x)^n)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re((1+x)^n)|\rfloor-p_r+1}$.
    /// - If $\Re((1+x)^n)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re((1+x)^n)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im((1+x)^n)$, $p_i$, and $m_i$ in place of
    ///   $\Re((1+x)^n)$, $p_r$, and $m_r$.
    ///
    /// See [`ComplexFloat::compound_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::compound_prec_assign`] instead. If you want both parts to have the precision
    /// of the most precise part of the input, consider using
    /// [`ComplexFloat::compound_round_assign`] instead. If both of these things are true, consider
    /// using [`compound_assign`](CompoundAssign::compound_assign) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m(n + m) \log (n + m) \log\log (n + m))$
    ///
    /// $M(n, m) = O((n + m) \log (n + m))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self`, and $m$ is the number of significant
    /// bits of the exponent.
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
    /// let (o_re, o_im) = x.compound_prec_round_assign(-3, 5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "-0.0371-0.0072543845i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.compound_prec_round_assign(-3, 20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "-0.035292685-0.00732i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn compound_prec_round_assign(
        &mut self,
        n: i64,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let (z, o_re, o_im) = compound_helper(self, n, (prec_re, prec_im), (rm_re, rm_im));
        *self = z;
        (o_re, o_im)
    }

    /// Computes $(1+x)^n$, where $x$ is a [`ComplexFloat`] and $n$ is an [`i64`], rounding the real
    /// part of the result to the nearest value with `prec_re` bits, and the imaginary part to the
    /// nearest value with `prec_im` bits. The [`ComplexFloat`] is taken by value. Two [`Ordering`]s
    /// are also returned, indicating whether the real and imaginary parts of the rounded power are
    /// less than, equal to, or greater than those of the exact power. Whenever a part of the result
    /// is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part of the power is equidistant from two values with the specified precision, the one
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,n,p_r,p_i) = (1+x)^n+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re((1+x)^n)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re((1+x)^n)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re((1+x)^n)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im((1+x)^n)$ and $p_i$ in place of
    ///   $\Re((1+x)^n)$ and $p_r$.
    ///
    /// See [`ComplexFloat::compound_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::compound_prec_round`] instead. If you want both parts to have the precision
    /// of the most precise part of the input, consider using [`compound`](Compound::compound)
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m(n + m) \log (n + m) \log\log (n + m))$
    ///
    /// $M(n, m) = O((n + m) \log (n + m))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self`, and $m$ is the number of significant
    /// bits of the exponent.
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
    /// let (z, o_re, o_im) = x.clone().compound_prec(-3, 5, 20);
    /// assert_eq!(z.to_string(), "-0.0352-0.0072543919i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = x.compound_prec(-3, 20, 5);
    /// assert_eq!(z.to_string(), "-0.035292685-0.00732i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn compound_prec(self, n: i64, prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        compound_helper(&self, n, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes $(1+x)^n$, where $x$ is a [`ComplexFloat`] and $n$ is an [`i64`], rounding the real
    /// part of the result to the nearest value with `prec_re` bits, and the imaginary part to the
    /// nearest value with `prec_im` bits. The [`ComplexFloat`] is taken by reference. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded power are less than, equal to, or greater than those of the exact power. Whenever a
    /// part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part of the power is equidistant from two values with the specified precision, the one
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,n,p_r,p_i) = (1+x)^n+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re((1+x)^n)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re((1+x)^n)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re((1+x)^n)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im((1+x)^n)$ and $p_i$ in place of
    ///   $\Re((1+x)^n)$ and $p_r$.
    ///
    /// See [`ComplexFloat::compound_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::compound_prec_round_ref`] instead. If you want both parts to have the
    /// precision of the most precise part of the input, consider using
    /// [`compound`](Compound::compound) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m(n + m) \log (n + m) \log\log (n + m))$
    ///
    /// $M(n, m) = O((n + m) \log (n + m))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self`, and $m$ is the number of significant
    /// bits of the exponent.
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
    /// let (z, o_re, o_im) = x.compound_prec_ref(-3, 5, 20);
    /// assert_eq!(z.to_string(), "-0.0352-0.0072543919i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = x.compound_prec_ref(-3, 20, 5);
    /// assert_eq!(z.to_string(), "-0.035292685-0.00732i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn compound_prec_ref(
        &self,
        n: i64,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        compound_helper(self, n, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes $(1+x)^n$ in place, where $x$ is a [`ComplexFloat`] and $n$ is an [`i64`], rounding
    /// the real part of the result to the nearest value with `prec_re` bits, and the imaginary part
    /// to the nearest value with `prec_im` bits. Two [`Ordering`]s are returned, indicating whether
    /// the real and imaginary parts of the rounded power are less than, equal to, or greater than
    /// those of the exact power. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part of the power is equidistant from two values with the specified precision, the one
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets (1+x)^n+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re((1+x)^n)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re((1+x)^n)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re((1+x)^n)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im((1+x)^n)$ and $p_i$ in place of
    ///   $\Re((1+x)^n)$ and $p_r$.
    ///
    /// See [`ComplexFloat::compound_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::compound_prec_round_assign`] instead. If you want both parts to have the
    /// precision of the most precise part of the input, consider using
    /// [`compound_assign`](CompoundAssign::compound_assign) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m(n + m) \log (n + m) \log\log (n + m))$
    ///
    /// $M(n, m) = O((n + m) \log (n + m))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self`, and $m$ is the number of significant
    /// bits of the exponent.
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
    /// let (o_re, o_im) = x.compound_prec_assign(-3, 5, 20);
    /// assert_eq!(x.to_string(), "-0.0352-0.0072543919i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.compound_prec_assign(-3, 20, 5);
    /// assert_eq!(x.to_string(), "-0.035292685-0.00732i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn compound_prec_assign(
        &mut self,
        n: i64,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        let (z, o_re, o_im) = compound_helper(self, n, (prec_re, prec_im), (Nearest, Nearest));
        *self = z;
        (o_re, o_im)
    }

    /// Computes $(1+x)^n$, where $x$ is a [`ComplexFloat`] and $n$ is an [`i64`], rounding the real
    /// part of the result with `rm_re` and the imaginary part with `rm_im`. The [`ComplexFloat`] is
    /// taken by value. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded power are less than, equal to, or greater than those of the
    /// exact power. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the input. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,n,m_r,m_i) = (1+x)^n+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re((1+x)^n)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re((1+x)^n)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re((1+x)^n)|\rfloor-p+1}$.
    /// - If $\Re((1+x)^n)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re((1+x)^n)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im((1+x)^n)$ and $m_i$ in place of
    ///   $\Re((1+x)^n)$ and $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::compound_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::compound_prec_round`] instead. If you know you'll be using `Nearest` for
    /// both parts, consider using [`compound`](Compound::compound) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m(n + m) \log (n + m) \log\log (n + m))$
    ///
    /// $M(n, m) = O((n + m) \log (n + m))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, and $m$ is the number of significant bits of the
    /// exponent.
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
    /// let (z, o_re, o_im) = x.clone().compound_round(-3, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-0.03529270226-0.007254390686i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.compound_round(-3, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-0.03529270180-0.007254390686i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn compound_round(
        self,
        n: i64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = square_prec_of(&self);
        compound_helper(&self, n, (prec, prec), (rm_re, rm_im))
    }

    /// Computes $(1+x)^n$, where $x$ is a [`ComplexFloat`] and $n$ is an [`i64`], rounding the real
    /// part of the result with `rm_re` and the imaginary part with `rm_im`. The [`ComplexFloat`] is
    /// taken by reference. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded power are less than, equal to, or greater than those of the
    /// exact power. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the input. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,n,m_r,m_i) = (1+x)^n+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re((1+x)^n)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re((1+x)^n)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re((1+x)^n)|\rfloor-p+1}$.
    /// - If $\Re((1+x)^n)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re((1+x)^n)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im((1+x)^n)$ and $m_i$ in place of
    ///   $\Re((1+x)^n)$ and $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::compound_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::compound_prec_round_ref`] instead. If you know you'll be using `Nearest` for
    /// both parts, consider using [`compound`](Compound::compound) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m(n + m) \log (n + m) \log\log (n + m))$
    ///
    /// $M(n, m) = O((n + m) \log (n + m))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, and $m$ is the number of significant bits of the
    /// exponent.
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
    /// let (z, o_re, o_im) = x.compound_round_ref(-3, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-0.03529270226-0.007254390686i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.compound_round_ref(-3, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-0.03529270180-0.007254390686i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn compound_round_ref(
        &self,
        n: i64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = square_prec_of(self);
        compound_helper(self, n, (prec, prec), (rm_re, rm_im))
    }

    /// Computes $(1+x)^n$ in place, where $x$ is a [`ComplexFloat`] and $n$ is an [`i64`], rounding
    /// the real part of the result with `rm_re` and the imaginary part with `rm_im`. Two
    /// [`Ordering`]s are returned, indicating whether the real and imaginary parts of the rounded
    /// power are less than, equal to, or greater than those of the exact power. Whenever a part of
    /// the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the input. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets (1+x)^n+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re((1+x)^n)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re((1+x)^n)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re((1+x)^n)|\rfloor-p+1}$.
    /// - If $\Re((1+x)^n)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re((1+x)^n)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im((1+x)^n)$ and $m_i$ in place of
    ///   $\Re((1+x)^n)$ and $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::compound_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::compound_prec_round_assign`] instead. If you know you'll be using `Nearest`
    /// for both parts, consider using [`compound_assign`](CompoundAssign::compound_assign) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m(n + m) \log (n + m) \log\log (n + m))$
    ///
    /// $M(n, m) = O((n + m) \log (n + m))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, and $m$ is the number of significant bits of the
    /// exponent.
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
    /// let (o_re, o_im) = x.compound_round_assign(-3, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "-0.03529270226-0.007254390686i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.compound_round_assign(-3, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "-0.03529270180-0.007254390686i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn compound_round_assign(
        &mut self,
        n: i64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let prec = square_prec_of(self);
        let (z, o_re, o_im) = compound_helper(self, n, (prec, prec), (rm_re, rm_im));
        *self = z;
        (o_re, o_im)
    }
}

impl Compound<i64> for ComplexFloat {
    type Output = Self;

    /// Computes $(1+x)^n$, where $x$ is a [`ComplexFloat`] and $n$ is an [`i64`], rounding both
    /// parts of the result to the nearest value. The [`ComplexFloat`] is taken by value.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the input. If a part of the power is equidistant from two [`Float`](crate::Float)s with
    /// that precision, the one with fewer 1s in its binary expansion is chosen. See
    /// [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,n) = (1+x)^n+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re((1+x)^n)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re((1+x)^n)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re((1+x)^n)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im((1+x)^n)$ in place of $\Re((1+x)^n)$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::compound_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::compound_round`]
    /// instead. If you want to specify the output precisions, consider using
    /// [`ComplexFloat::compound_prec`]. If you want both of these things, consider using
    /// [`ComplexFloat::compound_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m(n + m) \log (n + m) \log\log (n + m))$
    ///
    /// $M(n, m) = O((n + m) \log (n + m))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, and $m$ is the number of significant bits of the
    /// exponent.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::exponential::traits::Compound;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     ComplexFloat::from_str("0.33333333-2.7182818i")
    ///         .unwrap()
    ///         .compound(-3)
    ///         .to_string(),
    ///     "-0.03529270180-0.007254390686i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("-8.000")
    ///         .unwrap()
    ///         .compound(-3)
    ///         .to_string(),
    ///     "-0.0020-0.0i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("1.000i")
    ///         .unwrap()
    ///         .compound(-3)
    ///         .to_string(),
    ///     "-0.25-0.25i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("-Infinity+2.0i")
    ///         .unwrap()
    ///         .compound(-3)
    ///         .to_string(),
    ///     "-0.0-0.0i"
    /// );
    /// ```
    #[inline]
    fn compound(self, n: i64) -> Self {
        self.compound_round(n, Nearest, Nearest).0
    }
}

impl Compound<i64> for &ComplexFloat {
    type Output = ComplexFloat;

    /// Computes $(1+x)^n$, where $x$ is a [`ComplexFloat`] and $n$ is an [`i64`], rounding both
    /// parts of the result to the nearest value. The [`ComplexFloat`] is taken by reference.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the input. If a part of the power is equidistant from two [`Float`](crate::Float)s with
    /// that precision, the one with fewer 1s in its binary expansion is chosen. See
    /// [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,n) = (1+x)^n+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re((1+x)^n)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re((1+x)^n)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re((1+x)^n)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im((1+x)^n)$ in place of $\Re((1+x)^n)$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::compound_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::compound_round`]
    /// instead. If you want to specify the output precisions, consider using
    /// [`ComplexFloat::compound_prec`]. If you want both of these things, consider using
    /// [`ComplexFloat::compound_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m(n + m) \log (n + m) \log\log (n + m))$
    ///
    /// $M(n, m) = O((n + m) \log (n + m))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, and $m$ is the number of significant bits of the
    /// exponent.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::exponential::traits::Compound;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("0.33333333-2.7182818i").unwrap())
    ///         .compound(-3)
    ///         .to_string(),
    ///     "-0.03529270180-0.007254390686i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("-8.000").unwrap())
    ///         .compound(-3)
    ///         .to_string(),
    ///     "-0.0020-0.0i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("1.000i").unwrap())
    ///         .compound(-3)
    ///         .to_string(),
    ///     "-0.25-0.25i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("-Infinity+2.0i").unwrap())
    ///         .compound(-3)
    ///         .to_string(),
    ///     "-0.0-0.0i"
    /// );
    /// ```
    #[inline]
    fn compound(self, n: i64) -> ComplexFloat {
        self.compound_round_ref(n, Nearest, Nearest).0
    }
}

impl CompoundAssign<i64> for ComplexFloat {
    /// Computes $(1+x)^n$ in place, where $x$ is a [`ComplexFloat`] and $n$ is an [`i64`], rounding
    /// both parts of the result to the nearest value.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the input. If a part of the power is equidistant from two [`Float`](crate::Float)s with
    /// that precision, the one with fewer 1s in its binary expansion is chosen. See
    /// [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets (1+x)^n+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re((1+x)^n)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re((1+x)^n)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re((1+x)^n)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im((1+x)^n)$ in place of $\Re((1+x)^n)$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::compound_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::compound_round_assign`] instead. If you want to specify the output
    /// precisions, consider using [`ComplexFloat::compound_prec_assign`]. If you want both of these
    /// things, consider using [`ComplexFloat::compound_prec_round_assign`].
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m(n + m) \log (n + m) \log\log (n + m))$
    ///
    /// $M(n, m) = O((n + m) \log (n + m))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, and $m$ is the number of significant bits of the
    /// exponent.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::exponential::traits::CompoundAssign;
    /// use malachite_float::ComplexFloat;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// x.compound_assign(-3);
    /// assert_eq!(x.to_string(), "-0.03529270180-0.007254390686i");
    /// ```
    #[inline]
    fn compound_assign(&mut self, n: i64) {
        self.compound_round_assign(n, Nearest, Nearest);
    }
}
