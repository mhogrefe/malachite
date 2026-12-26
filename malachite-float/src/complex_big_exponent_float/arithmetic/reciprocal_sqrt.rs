// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::arithmetic::sqrt::{SqrtPart, sqrt_from_approximations};
use crate::complex_big_exponent_float::rounding::working_prec;
use core::cmp::Ordering::{self, *};
use core::cmp::max;
use malachite_base::num::arithmetic::traits::{Abs, NegAssign, Sign, Square};
use malachite_base::rounding_modes::RoundingMode::{self, *};

// The absolute values of the parts of the reciprocal of the square root of x = a + bi, not yet
// rounded, as in `unrounded_sqrt`. a and b are not both zero.
//
// Let u and v be as in `unrounded_sqrt`, U = u / |x|, and V = v / |x|. These are the absolute
// values of the parts. Computing them with a working precision of w bits gives a relative error of
// less than 2^(3 - w). Let s be |x|^2. To compare a number t with U or V, let T = 2st^2. Since U^2
// - V^2 = |a| / s and UV = |b| / (2s),
// - T^2 - 2|a|T - b^2 = 4s^2(t^2 - U^2)(t^2 + V^2), which has the sign of t - U, and
// - T^2 + 2|a|T - b^2 = 4s^2(t^2 - V^2)(t^2 + U^2), which has the sign of t - V.
//
// The exponents of a and b may be very different, so T isn't computed. Instead, it is written as
// the sum of p = 2a^2t^2 and q = 2b^2t^2, so that T^2 -+ 2|a|T - b^2 is a sum of six products.
pub(crate) fn unrounded_reciprocal_sqrt(
    a: &BigExponentFloat,
    b: &BigExponentFloat,
    (prec_re, prec_im): (u64, u64),
) -> ComplexBigExponentFloat {
    let w = working_prec(max(prec_re, prec_im));
    let abs = a.hypot_prec_ref_ref(b, w).0;
    sqrt_from_approximations(&abs, a, b, (prec_re, prec_im), true, |t, part| {
        let two_t_squared = t.square() << 1u32;
        let p = a.square() * &two_t_squared;
        let q = b.square() * two_t_squared;
        let mut two_a = a.abs() << 1u32;
        if part == SqrtPart::Larger {
            two_a.neg_assign();
        }
        BigExponentFloat::dot_prec(
            &[p.clone(), &p << 1u32, q.clone(), p.clone(), q.clone(), b.clone()],
            &[p, q.clone(), q, two_a.clone(), two_a, -b],
            1,
        )
        .0
        .sign()
    })
}

fn reciprocal_sqrt_helper(
    x: &ComplexBigExponentFloat,
    (prec_re, prec_im): (u64, u64),
    (rm_re, rm_im): (RoundingMode, RoundingMode),
) -> (ComplexBigExponentFloat, Ordering, Ordering) {
    assert_ne!(prec_re, 0);
    assert_ne!(prec_im, 0);
    let (a, b) = (&x.real, &x.imaginary);
    if !a.is_finite() || !b.is_finite() || *a == 0u32 && *b == 0u32 {
        // The square root is infinite, NaN, or zero.
        return (
            x.sqrt_prec_ref(1, 1).0.reciprocal_prec(1, 1).0,
            Equal,
            Equal,
        );
    }
    let mut z = unrounded_reciprocal_sqrt(a, b, (prec_re, prec_im));
    if *b >= 0u32 {
        z.imaginary.neg_assign();
    }
    z.round_to_prec_round(prec_re, prec_im, rm_re, rm_im)
}

impl ComplexBigExponentFloat {
    /// Takes the reciprocal of the square root of a [`ComplexBigExponentFloat`], rounding each part
    /// of the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`. The [`ComplexBigExponentFloat`] is taken by value. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded result are less than, equal to, or greater than those of the exact result. Whenever
    /// a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// This is the reciprocal of the principal square root: its real part is nonnegative, and if
    /// that is zero, its imaginary part is negative. If $x=a+bi$, let $u=\sqrt{(|x|+|a|)/2}/|x|$
    /// and $v=|b|/(2u|x|^2)$. If $a\geq 0$, the result is $u\pm vi$, and if $a<0$, it is $v\pm ui$,
    /// where the sign is opposite to that of $b$, or negative if $b=0$. Each part is rounded only
    /// once.
    ///
    /// Special cases:
    /// - $f(x)=0$ if a part of $x$ is infinite, even if the other part is NaN
    /// - $f(a+bi)=\text{NaN}+\text{NaN}i$ in all other cases where $a$ or $b$ is NaN
    /// - $f(0)=\text{NaN}+\text{NaN}i$
    ///
    /// In each case, the result is the reciprocal of the square root: see
    /// [`ComplexBigExponentFloat::sqrt_prec_round`] and
    /// [`ComplexBigExponentFloat::reciprocal_prec_round`].
    ///
    /// The result never overflows or underflows.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::reciprocal_sqrt_prec`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// // (1 + i)^2 = 2i, and 1 / (1 + i) = 1/2 - i/2
    /// let x = ComplexBigExponentFloat::from_str("2.0i").unwrap();
    /// let (z, o_re, o_im) = x.reciprocal_sqrt_prec_round(1, 1, Exact, Exact);
    /// assert_eq!(z.to_string(), "0.50-0.50i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Equal);
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().reciprocal_sqrt_prec_round(5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.44+0.40043783i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.reciprocal_sqrt_prec_round(20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.4525414+0.406i");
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

    /// Takes the reciprocal of the square root of a [`ComplexBigExponentFloat`], rounding each part
    /// of the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`. The [`ComplexBigExponentFloat`] is taken by reference. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded result are less than, equal to, or greater than those of the exact result. Whenever
    /// a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// This is the reciprocal of the principal square root: its real part is nonnegative, and if
    /// that is zero, its imaginary part is negative. If $x=a+bi$, let $u=\sqrt{(|x|+|a|)/2}/|x|$
    /// and $v=|b|/(2u|x|^2)$. If $a\geq 0$, the result is $u\pm vi$, and if $a<0$, it is $v\pm ui$,
    /// where the sign is opposite to that of $b$, or negative if $b=0$. Each part is rounded only
    /// once.
    ///
    /// Special cases:
    /// - $f(x)=0$ if a part of $x$ is infinite, even if the other part is NaN
    /// - $f(a+bi)=\text{NaN}+\text{NaN}i$ in all other cases where $a$ or $b$ is NaN
    /// - $f(0)=\text{NaN}+\text{NaN}i$
    ///
    /// In each case, the result is the reciprocal of the square root: see
    /// [`ComplexBigExponentFloat::sqrt_prec_round`] and
    /// [`ComplexBigExponentFloat::reciprocal_prec_round`].
    ///
    /// The result never overflows or underflows.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::reciprocal_sqrt_prec_ref`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// // (1 + i)^2 = 2i, and 1 / (1 + i) = 1/2 - i/2
    /// let x = ComplexBigExponentFloat::from_str("2.0i").unwrap();
    /// let (z, o_re, o_im) = x.reciprocal_sqrt_prec_round_ref(1, 1, Exact, Exact);
    /// assert_eq!(z.to_string(), "0.50-0.50i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Equal);
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.reciprocal_sqrt_prec_round_ref(5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.44+0.40043783i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.reciprocal_sqrt_prec_round_ref(20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.4525414+0.406i");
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

    /// Replaces a [`ComplexBigExponentFloat`] with the reciprocal of its square root, rounding each
    /// part of the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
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
    /// See [`ComplexBigExponentFloat::reciprocal_sqrt_prec_round`] for the branch cut and the
    /// special cases.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::reciprocal_sqrt_prec_assign`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// // (1 + i)^2 = 2i, and 1 / (1 + i) = 1/2 - i/2
    /// let mut x = ComplexBigExponentFloat::from_str("2.0i").unwrap();
    /// let (o_re, o_im) = x.reciprocal_sqrt_prec_round_assign(1, 1, Exact, Exact);
    /// assert_eq!(x.to_string(), "0.50-0.50i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Equal);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.reciprocal_sqrt_prec_round_assign(5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "0.44+0.40043783i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.reciprocal_sqrt_prec_round_assign(20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "0.4525414+0.406i");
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

    /// Takes the reciprocal of the square root of a [`ComplexBigExponentFloat`], rounding the real
    /// part of the result to the nearest value with `prec_re` bits, and the imaginary part to the
    /// nearest value with `prec_im` bits. The [`ComplexBigExponentFloat`] is taken by value. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded result are less than, equal to, or greater than those of the exact result. Whenever
    /// a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// See [`ComplexBigExponentFloat::reciprocal_sqrt_prec_round`] for the branch cut and the
    /// special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::reciprocal_sqrt_prec_round`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().reciprocal_sqrt_prec(5, 20);
    /// assert_eq!(z.to_string(), "0.453+0.40043783i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.reciprocal_sqrt_prec(20, 5);
    /// assert_eq!(z.to_string(), "0.4525414+0.406i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn reciprocal_sqrt_prec(self, prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        reciprocal_sqrt_helper(&self, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Takes the reciprocal of the square root of a [`ComplexBigExponentFloat`], rounding the real
    /// part of the result to the nearest value with `prec_re` bits, and the imaginary part to the
    /// nearest value with `prec_im` bits. The [`ComplexBigExponentFloat`] is taken by reference.
    /// Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded result are less than, equal to, or greater than those of the exact result. Whenever
    /// a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// See [`ComplexBigExponentFloat::reciprocal_sqrt_prec_round`] for the branch cut and the
    /// special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::reciprocal_sqrt_prec_round_ref`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.reciprocal_sqrt_prec_ref(5, 20);
    /// assert_eq!(z.to_string(), "0.453+0.40043783i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.reciprocal_sqrt_prec_ref(20, 5);
    /// assert_eq!(z.to_string(), "0.4525414+0.406i");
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

    /// Replaces a [`ComplexBigExponentFloat`] with the reciprocal of its square root, rounding the
    /// real part of the result to the nearest value with `prec_re` bits, and the imaginary part to
    /// the nearest value with `prec_im` bits. Two [`Ordering`]s are returned, indicating whether
    /// the real and imaginary parts of the rounded result are less than, equal to, or greater than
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
    /// See [`ComplexBigExponentFloat::reciprocal_sqrt_prec_round`] for the branch cut and the
    /// special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::reciprocal_sqrt_prec_round_assign`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.reciprocal_sqrt_prec_assign(5, 20);
    /// assert_eq!(x.to_string(), "0.453+0.40043783i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.reciprocal_sqrt_prec_assign(20, 5);
    /// assert_eq!(x.to_string(), "0.4525414+0.406i");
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
}
