// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::complex_big_exponent_float::arithmetic::sqrt::unrounded_sqrt;
use crate::complex_float::arithmetic::square::square_prec_of;
use crate::{ComplexFloat, Float};
use core::cmp::Ordering::{self, *};
use malachite_base::num::arithmetic::traits::{NegAssign, Sqrt, SqrtAssign};
use malachite_base::num::basic::traits::{Infinity, NaN, NegativeInfinity, NegativeZero, Zero};
use malachite_base::rounding_modes::RoundingMode::{self, *};

// The special values are those of `csqrt` in section G.6.4.2 of the C99 standard. Where the
// standard leaves the sign of an infinity unspecified, it is the sign of b, or positive if b is
// NaN.
//
// This is equivalent to `mpc_sqrt` from `sqrt.c`, MPC 1.4.1.
fn sqrt_helper(
    x: &ComplexFloat,
    (prec_re, prec_im): (u64, u64),
    (rm_re, rm_im): (RoundingMode, RoundingMode),
) -> (ComplexFloat, Ordering, Ordering) {
    assert_ne!(prec_re, 0);
    assert_ne!(prec_im, 0);
    let (a, b) = (&x.real, &x.imaginary);
    let negative = b.is_sign_negative();
    let infinity = || {
        if negative {
            Float::NEGATIVE_INFINITY
        } else {
            Float::INFINITY
        }
    };
    let zero = || {
        if negative {
            Float::NEGATIVE_ZERO
        } else {
            Float::ZERO
        }
    };
    let (real, imaginary) = if b.is_infinite() {
        (Float::INFINITY, infinity())
    } else if a.is_infinite() {
        match (a.is_sign_negative(), b.is_nan()) {
            (false, false) => (Float::INFINITY, zero()),
            (false, true) => (Float::INFINITY, Float::NAN),
            (true, false) => (Float::ZERO, infinity()),
            (true, true) => (Float::NAN, infinity()),
        }
    } else if a.is_nan() || b.is_nan() {
        (Float::NAN, Float::NAN)
    } else if *a == 0u32 && *b == 0u32 {
        (Float::ZERO, zero())
    } else {
        let mut z = unrounded_sqrt(
            &BigExponentFloat::from(a),
            &BigExponentFloat::from(b),
            (prec_re, prec_im),
        );
        if negative {
            z.imaginary.neg_assign();
        }
        let part = |z: BigExponentFloat, zero: Float, prec: u64, rm: RoundingMode| {
            if z == 0u32 {
                (zero, Equal)
            } else {
                Float::from_big_exponent_float_prec_round(z, prec, rm)
            }
        };
        let (real, o_re) = part(z.real, Float::ZERO, prec_re, rm_re);
        let (imaginary, o_im) = part(z.imaginary, zero(), prec_im, rm_im);
        return (ComplexFloat { real, imaginary }, o_re, o_im);
    };
    (ComplexFloat { real, imaginary }, Equal, Equal)
}

impl ComplexFloat {
    /// Takes the square root of a [`ComplexFloat`], rounding each part of the result: the real part
    /// to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. The
    /// [`ComplexFloat`] is taken by value. Two [`Ordering`]s are also returned, indicating whether
    /// the real and imaginary parts of the rounded square root are less than, equal to, or greater
    /// than those of the exact square root. Whenever a part of the result is NaN, its [`Ordering`]
    /// is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = \sqrt x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\sqrt x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\sqrt x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re(\sqrt x)|\rfloor-p_r+1}$.
    /// - If $\Re(\sqrt x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re(\sqrt x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\sqrt x)$, $p_i$, and $m_i$ in place of
    ///   $\Re(\sqrt x)$, $p_r$, and $m_r$.
    ///
    /// This is the principal square root, whose real part is never negative. The branch cut is the
    /// negative real axis: the sign of the imaginary part of the result is always that of $b$, even
    /// if $b$ is a zero. If $x=a+bi$, let $u=\sqrt{(|x|+|a|)/2}$ and $v=|b|/(2u)$. If $a\geq 0$,
    /// the square root is $u\pm vi$, and if $a<0$, it is $v\pm ui$, where the sign is that of $b$.
    /// Each part is rounded only once.
    ///
    /// Special cases:
    /// - $f(a\pm\infty i)=\infty\pm\infty i$, even if $a$ is NaN
    /// - $f(\infty+bi)=\infty\pm0.0i$ and $f(-\infty+bi)=0.0\pm\infty i$ if $b$ is finite, with the
    ///   sign of $b$
    /// - $f(\infty+\text{NaN}i)=\infty+\text{NaN}i$ and $f(-\infty+\text{NaN}i)=\text{NaN}+\infty
    ///   i$
    /// - $f(a+bi)=\text{NaN}+\text{NaN}i$ in all other cases where $a$ or $b$ is NaN
    /// - $f(\pm0.0\pm0.0i)=0.0\pm0.0i$, with the sign of $b$
    ///
    /// These are the special cases of `csqrt` in Annex G of the C99 standard.
    ///
    /// Overflow is not possible. If the absolute values of $a$ and $b$ are very different, the
    /// smaller part of the result may underflow, which is handled as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::sqrt_prec`] instead. If you want both parts to have the precision of the
    /// most precise part of the input, consider using [`ComplexFloat::sqrt_round`] instead. If both
    /// of these things are true, consider using [`sqrt`](Sqrt::sqrt) instead.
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
    /// corresponding part of the square root cannot be represented exactly with the given
    /// precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// // (1 + 2i)^2 = -3 + 4i
    /// let x = ComplexFloat::from_str("-3.0+4.0i").unwrap();
    /// let (z, o_re, o_im) = x.sqrt_prec_round(1, 2, Exact, Exact);
    /// assert_eq!(z.to_string(), "1.0+2.0i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Equal);
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().sqrt_prec_round(5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "1.19-1.0966549i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.sqrt_prec_round(20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "1.2393494-1.12i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn sqrt_prec_round(
        self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        sqrt_helper(&self, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Takes the square root of a [`ComplexFloat`], rounding each part of the result: the real part
    /// to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. The
    /// [`ComplexFloat`] is taken by reference. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded square root are less than, equal to, or
    /// greater than those of the exact square root. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = \sqrt x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\sqrt x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\sqrt x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re(\sqrt x)|\rfloor-p_r+1}$.
    /// - If $\Re(\sqrt x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re(\sqrt x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\sqrt x)$, $p_i$, and $m_i$ in place of
    ///   $\Re(\sqrt x)$, $p_r$, and $m_r$.
    ///
    /// This is the principal square root, whose real part is never negative. The branch cut is the
    /// negative real axis: the sign of the imaginary part of the result is always that of $b$, even
    /// if $b$ is a zero. If $x=a+bi$, let $u=\sqrt{(|x|+|a|)/2}$ and $v=|b|/(2u)$. If $a\geq 0$,
    /// the square root is $u\pm vi$, and if $a<0$, it is $v\pm ui$, where the sign is that of $b$.
    /// Each part is rounded only once.
    ///
    /// Special cases:
    /// - $f(a\pm\infty i)=\infty\pm\infty i$, even if $a$ is NaN
    /// - $f(\infty+bi)=\infty\pm0.0i$ and $f(-\infty+bi)=0.0\pm\infty i$ if $b$ is finite, with the
    ///   sign of $b$
    /// - $f(\infty+\text{NaN}i)=\infty+\text{NaN}i$ and $f(-\infty+\text{NaN}i)=\text{NaN}+\infty
    ///   i$
    /// - $f(a+bi)=\text{NaN}+\text{NaN}i$ in all other cases where $a$ or $b$ is NaN
    /// - $f(\pm0.0\pm0.0i)=0.0\pm0.0i$, with the sign of $b$
    ///
    /// These are the special cases of `csqrt` in Annex G of the C99 standard.
    ///
    /// Overflow is not possible. If the absolute values of $a$ and $b$ are very different, the
    /// smaller part of the result may underflow, which is handled as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::sqrt_prec_ref`] instead. If you want both parts to have the precision of the
    /// most precise part of the input, consider using [`ComplexFloat::sqrt_round_ref`] instead. If
    /// both of these things are true, consider using [`sqrt`](Sqrt::sqrt) instead.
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
    /// corresponding part of the square root cannot be represented exactly with the given
    /// precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// // (1 + 2i)^2 = -3 + 4i
    /// let x = ComplexFloat::from_str("-3.0+4.0i").unwrap();
    /// let (z, o_re, o_im) = x.sqrt_prec_round_ref(1, 2, Exact, Exact);
    /// assert_eq!(z.to_string(), "1.0+2.0i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Equal);
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.sqrt_prec_round_ref(5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "1.19-1.0966549i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.sqrt_prec_round_ref(20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "1.2393494-1.12i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn sqrt_prec_round_ref(
        &self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        sqrt_helper(self, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Replaces a [`ComplexFloat`] with its square root, rounding each part of the result: the real
    /// part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`.
    /// Two [`Ordering`]s are returned, indicating whether the real and imaginary parts of the
    /// rounded square root are less than, equal to, or greater than those of the exact square root.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \sqrt x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\sqrt x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\sqrt x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re(\sqrt x)|\rfloor-p_r+1}$.
    /// - If $\Re(\sqrt x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re(\sqrt x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\sqrt x)$, $p_i$, and $m_i$ in place of
    ///   $\Re(\sqrt x)$, $p_r$, and $m_r$.
    ///
    /// See [`ComplexFloat::sqrt_prec_round`] for the branch cut, the special cases, and underflow.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::sqrt_prec_assign`] instead. If you want both parts to have the precision of
    /// the most precise part of the input, consider using [`ComplexFloat::sqrt_round_assign`]
    /// instead. If both of these things are true, consider using
    /// [`sqrt_assign`](SqrtAssign::sqrt_assign) instead.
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
    /// corresponding part of the square root cannot be represented exactly with the given
    /// precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// // (1 + 2i)^2 = -3 + 4i
    /// let mut x = ComplexFloat::from_str("-3.0+4.0i").unwrap();
    /// let (o_re, o_im) = x.sqrt_prec_round_assign(1, 2, Exact, Exact);
    /// assert_eq!(x.to_string(), "1.0+2.0i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Equal);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.sqrt_prec_round_assign(5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "1.19-1.0966549i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.sqrt_prec_round_assign(20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "1.2393494-1.12i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    pub fn sqrt_prec_round_assign(
        &mut self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) = sqrt_helper(self, (prec_re, prec_im), (rm_re, rm_im));
        (o_re, o_im)
    }

    /// Takes the square root of a [`ComplexFloat`], rounding the real part of the result to the
    /// nearest value with `prec_re` bits, and the imaginary part to the nearest value with
    /// `prec_im` bits. The [`ComplexFloat`] is taken by value. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the rounded square root are less than,
    /// equal to, or greater than those of the exact square root. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,p_r,p_i) = \sqrt x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\sqrt x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\sqrt x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\sqrt x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\sqrt x)$ and $p_i$ in place of $\Re(\sqrt
    ///   x)$ and $p_r$.
    ///
    /// See [`ComplexFloat::sqrt_prec_round`] for the branch cut, the special cases, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::sqrt_prec_round`] instead. If you want both parts to have the precision of
    /// the most precise part of the input, consider using [`sqrt`](Sqrt::sqrt) instead.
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
    /// let (z, o_re, o_im) = x.clone().sqrt_prec(5, 20);
    /// assert_eq!(z.to_string(), "1.25-1.0966568i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = x.sqrt_prec(20, 5);
    /// assert_eq!(z.to_string(), "1.2393494-1.12i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn sqrt_prec(self, prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        sqrt_helper(&self, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Takes the square root of a [`ComplexFloat`], rounding the real part of the result to the
    /// nearest value with `prec_re` bits, and the imaginary part to the nearest value with
    /// `prec_im` bits. The [`ComplexFloat`] is taken by reference. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded square root are
    /// less than, equal to, or greater than those of the exact square root. Whenever a part of the
    /// result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,p_r,p_i) = \sqrt x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\sqrt x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\sqrt x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\sqrt x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\sqrt x)$ and $p_i$ in place of $\Re(\sqrt
    ///   x)$ and $p_r$.
    ///
    /// See [`ComplexFloat::sqrt_prec_round`] for the branch cut, the special cases, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::sqrt_prec_round_ref`] instead. If you want both parts to have the precision
    /// of the most precise part of the input, consider using [`sqrt`](Sqrt::sqrt) instead.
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
    /// let (z, o_re, o_im) = x.sqrt_prec_ref(5, 20);
    /// assert_eq!(z.to_string(), "1.25-1.0966568i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = x.sqrt_prec_ref(20, 5);
    /// assert_eq!(z.to_string(), "1.2393494-1.12i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn sqrt_prec_ref(&self, prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        sqrt_helper(self, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Replaces a [`ComplexFloat`] with its square root, rounding the real part of the result to
    /// the nearest value with `prec_re` bits, and the imaginary part to the nearest value with
    /// `prec_im` bits. Two [`Ordering`]s are returned, indicating whether the real and imaginary
    /// parts of the rounded square root are less than, equal to, or greater than those of the exact
    /// square root. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// x \gets \sqrt x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\sqrt x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\sqrt x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\sqrt x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\sqrt x)$ and $p_i$ in place of $\Re(\sqrt
    ///   x)$ and $p_r$.
    ///
    /// See [`ComplexFloat::sqrt_prec_round`] for the branch cut, the special cases, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::sqrt_prec_round_assign`] instead. If you want both parts to have the
    /// precision of the most precise part of the input, consider using
    /// [`sqrt_assign`](SqrtAssign::sqrt_assign) instead.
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
    /// let (o_re, o_im) = x.sqrt_prec_assign(5, 20);
    /// assert_eq!(x.to_string(), "1.25-1.0966568i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.sqrt_prec_assign(20, 5);
    /// assert_eq!(x.to_string(), "1.2393494-1.12i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    pub fn sqrt_prec_assign(&mut self, prec_re: u64, prec_im: u64) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) = sqrt_helper(self, (prec_re, prec_im), (Nearest, Nearest));
        (o_re, o_im)
    }

    /// Takes the square root of a [`ComplexFloat`], rounding the real part of the result with
    /// `rm_re` and the imaginary part with `rm_im`. The [`ComplexFloat`] is taken by value. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded square root are less than, equal to, or greater than those of the exact square root.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of the parts of
    /// the input. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,m_r,m_i) = \sqrt x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\sqrt x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\sqrt x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re(\sqrt x)|\rfloor-p_r+1}$.
    /// - If $\Re(\sqrt x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re(\sqrt x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\sqrt x)$, $p_i$, and $m_i$ in place of
    ///   $\Re(\sqrt x)$, $p_r$, and $m_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the parts of the input.
    ///
    /// See [`ComplexFloat::sqrt_prec_round`] for the branch cut, the special cases, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::sqrt_prec_round`] instead. If you know you'll be using `Nearest` for both
    /// parts, consider using [`sqrt`](Sqrt::sqrt) instead.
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
    /// Panics if a rounding mode is `Exact` but the corresponding part of the square root cannot be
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
    /// let (z, o_re, o_im) = x.clone().sqrt_round(Floor, Ceiling);
    /// assert_eq!(z.to_string(), "1.239349946-1.096656263i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.sqrt_round(Nearest, Nearest);
    /// assert_eq!(z.to_string(), "1.239349961-1.096656278i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn sqrt_round(
        self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = square_prec_of(&self);
        sqrt_helper(&self, (prec, prec), (rm_re, rm_im))
    }

    /// Takes the square root of a [`ComplexFloat`], rounding the real part of the result with
    /// `rm_re` and the imaginary part with `rm_im`. The [`ComplexFloat`] is taken by reference. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded square root are less than, equal to, or greater than those of the exact square root.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of the parts of
    /// the input. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,m_r,m_i) = \sqrt x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\sqrt x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\sqrt x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re(\sqrt x)|\rfloor-p_r+1}$.
    /// - If $\Re(\sqrt x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re(\sqrt x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\sqrt x)$, $p_i$, and $m_i$ in place of
    ///   $\Re(\sqrt x)$, $p_r$, and $m_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the parts of the input.
    ///
    /// See [`ComplexFloat::sqrt_prec_round`] for the branch cut, the special cases, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::sqrt_prec_round_ref`] instead. If you know you'll be using `Nearest` for
    /// both parts, consider using [`sqrt`](Sqrt::sqrt) instead.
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
    /// Panics if a rounding mode is `Exact` but the corresponding part of the square root cannot be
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
    /// let (z, o_re, o_im) = x.sqrt_round_ref(Floor, Ceiling);
    /// assert_eq!(z.to_string(), "1.239349946-1.096656263i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.sqrt_round_ref(Nearest, Nearest);
    /// assert_eq!(z.to_string(), "1.239349961-1.096656278i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn sqrt_round_ref(
        &self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = square_prec_of(self);
        sqrt_helper(self, (prec, prec), (rm_re, rm_im))
    }

    /// Replaces a [`ComplexFloat`] with its square root, rounding the real part of the result with
    /// `rm_re` and the imaginary part with `rm_im`. Two [`Ordering`]s are returned, indicating
    /// whether the real and imaginary parts of the rounded square root are less than, equal to, or
    /// greater than those of the exact square root. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of the parts of
    /// the input. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \sqrt x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\sqrt x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\sqrt x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re(\sqrt x)|\rfloor-p_r+1}$.
    /// - If $\Re(\sqrt x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re(\sqrt x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\sqrt x)$, $p_i$, and $m_i$ in place of
    ///   $\Re(\sqrt x)$, $p_r$, and $m_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the parts of the input.
    ///
    /// See [`ComplexFloat::sqrt_prec_round`] for the branch cut, the special cases, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::sqrt_prec_round_assign`] instead. If you know you'll be using `Nearest` for
    /// both parts, consider using [`sqrt_assign`](SqrtAssign::sqrt_assign) instead.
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
    /// Panics if a rounding mode is `Exact` but the corresponding part of the square root cannot be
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
    /// let (o_re, o_im) = x.sqrt_round_assign(Floor, Ceiling);
    /// assert_eq!(x.to_string(), "1.239349946-1.096656263i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.sqrt_round_assign(Nearest, Nearest);
    /// assert_eq!(x.to_string(), "1.239349961-1.096656278i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    pub fn sqrt_round_assign(
        &mut self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let prec = square_prec_of(self);
        let o_re;
        let o_im;
        (*self, o_re, o_im) = sqrt_helper(self, (prec, prec), (rm_re, rm_im));
        (o_re, o_im)
    }
}

impl Sqrt for ComplexFloat {
    type Output = Self;

    /// Takes the square root of a [`ComplexFloat`], taking it by value. Both parts of the result
    /// have the precision of the most precise part of the input, and are rounded to the nearest
    /// values of that precision.
    ///
    /// $$
    /// f(x) = \sqrt x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\sqrt x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\sqrt x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\sqrt x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\sqrt x)$ and $p_i$ in place of $\Re(\sqrt
    ///   x)$ and $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the parts of the input.
    ///
    /// See [`ComplexFloat::sqrt_prec_round`] for the branch cut, the special cases, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::sqrt_round`] instead. If you want to specify the output precisions, consider
    /// using [`ComplexFloat::sqrt_prec`]. If you want both of these things, consider using
    /// [`ComplexFloat::sqrt_prec_round`].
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
    /// use malachite_base::num::arithmetic::traits::Sqrt;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     ComplexFloat::from_str("0.33333333-2.7182818i")
    ///         .unwrap()
    ///         .sqrt()
    ///         .to_string(),
    ///     "1.239349961-1.096656278i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("-3.0+4.0i")
    ///         .unwrap()
    ///         .sqrt()
    ///         .to_string(),
    ///     "1.0+2.0i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("-4.0").unwrap().sqrt().to_string(),
    ///     "2.0i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("-4.0-0.0i")
    ///         .unwrap()
    ///         .sqrt()
    ///         .to_string(),
    ///     "-2.0i"
    /// );
    /// ```
    #[inline]
    fn sqrt(self) -> Self {
        self.sqrt_round(Nearest, Nearest).0
    }
}

impl Sqrt for &ComplexFloat {
    type Output = ComplexFloat;

    /// Takes the square root of a [`ComplexFloat`], taking it by reference. Both parts of the
    /// result have the precision of the most precise part of the input, and are rounded to the
    /// nearest values of that precision.
    ///
    /// $$
    /// f(x) = \sqrt x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\sqrt x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\sqrt x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\sqrt x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\sqrt x)$ and $p_i$ in place of $\Re(\sqrt
    ///   x)$ and $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the parts of the input.
    ///
    /// See [`ComplexFloat::sqrt_prec_round`] for the branch cut, the special cases, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::sqrt_round`] instead. If you want to specify the output precisions, consider
    /// using [`ComplexFloat::sqrt_prec`]. If you want both of these things, consider using
    /// [`ComplexFloat::sqrt_prec_round`].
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
    /// use malachite_base::num::arithmetic::traits::Sqrt;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("0.33333333-2.7182818i").unwrap())
    ///         .sqrt()
    ///         .to_string(),
    ///     "1.239349961-1.096656278i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("-3.0+4.0i").unwrap())
    ///         .sqrt()
    ///         .to_string(),
    ///     "1.0+2.0i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("-4.0").unwrap())
    ///         .sqrt()
    ///         .to_string(),
    ///     "2.0i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("-4.0-0.0i").unwrap())
    ///         .sqrt()
    ///         .to_string(),
    ///     "-2.0i"
    /// );
    /// ```
    #[inline]
    fn sqrt(self) -> ComplexFloat {
        self.sqrt_round_ref(Nearest, Nearest).0
    }
}

impl SqrtAssign for ComplexFloat {
    /// Replaces a [`ComplexFloat`] with its square root. Both parts of the result have the
    /// precision of the most precise part of the input, and are rounded to the nearest values of
    /// that precision.
    ///
    /// $$
    /// x \gets \sqrt x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\sqrt x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\sqrt x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\sqrt x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\sqrt x)$ and $p_i$ in place of $\Re(\sqrt
    ///   x)$ and $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the parts of the input.
    ///
    /// See [`ComplexFloat::sqrt_prec_round`] for the branch cut, the special cases, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::sqrt_round_assign`] instead. If you want to specify the output precisions,
    /// consider using [`ComplexFloat::sqrt_prec_assign`]. If you want both of these things,
    /// consider using [`ComplexFloat::sqrt_prec_round_assign`].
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
    /// use malachite_base::num::arithmetic::traits::SqrtAssign;
    /// use malachite_float::ComplexFloat;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// x.sqrt_assign();
    /// assert_eq!(x.to_string(), "1.239349961-1.096656278i");
    /// ```
    #[inline]
    fn sqrt_assign(&mut self) {
        self.sqrt_round_assign(Nearest, Nearest);
    }
}
