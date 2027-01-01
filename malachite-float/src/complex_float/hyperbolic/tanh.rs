// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::complex_big_exponent_float::hyperbolic::tanh::*;
use crate::complex_float::arithmetic::square::square_prec_of;
use crate::complex_float::exponential::exp::clamped_real_part;
use crate::{ComplexFloat, Float};
use core::cmp::Ordering::{self, *};
use malachite_base::num::basic::traits::{NegativeZero, Zero};
use malachite_base::num::hyperbolic::traits::{Tanh, TanhAssign};
use malachite_base::rounding_modes::RoundingMode::{self, *};

// The parts of tanh(a + bi), correctly rounded.
//
// If |a| is so large that it is clamped, the real part is extremely close to 1 or -1, on a side
// that doesn't depend on a, and a nonzero imaginary part underflows, as in the case of the
// exponential.
pub(crate) fn tanh_parts(
    a: &Float,
    b: &Float,
    precs: TanhParts<u64>,
    rms: TanhParts<RoundingMode>,
) -> TanhParts<(Float, Ordering)> {
    assert!(!precs.contains(&0));
    let big_a = clamped_real_part(a);
    let big_b = BigExponentFloat::from(b);
    let is_finite = a.is_finite() && b.is_finite();
    let [(real, real_is_negative), (imaginary, imaginary_is_negative)] =
        if is_finite && *a != 0u32 && *b != 0u32 {
            unrounded_tanh(&big_a, &big_b, precs).map(|x| (x, false))
        } else {
            let mut parts = special_tanh(
                (&big_a, a.is_sign_negative()),
                (&big_b, b.is_sign_negative()),
            );
            if is_finite {
                // Only the signs of the zeros are needed.
                for (part, x) in parts.iter_mut().zip(unrounded_tanh(&big_a, &big_b, precs)) {
                    part.0 = x;
                }
            }
            parts
        };
    let round = |x: BigExponentFloat, is_negative: bool, prec: u64, rm: RoundingMode| {
        if x != 0u32 {
            Float::from_big_exponent_float_prec_round(x, prec, rm)
        } else if is_negative {
            (Float::NEGATIVE_ZERO, Equal)
        } else {
            (Float::ZERO, Equal)
        }
    };
    [
        round(real, real_is_negative, precs[0], rms[0]),
        round(imaginary, imaginary_is_negative, precs[1], rms[1]),
    ]
}

fn tanh_helper(
    x: &ComplexFloat,
    (prec_re, prec_im): (u64, u64),
    (rm_re, rm_im): (RoundingMode, RoundingMode),
) -> (ComplexFloat, Ordering, Ordering) {
    let [(real, o_re), (imaginary, o_im)] =
        tanh_parts(&x.real, &x.imaginary, [prec_re, prec_im], [rm_re, rm_im]);
    (ComplexFloat { real, imaginary }, o_re, o_im)
}

impl ComplexFloat {
    /// Computes the hyperbolic tangent of a [`ComplexFloat`], rounding each part of the result: the
    /// real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with
    /// `rm_im`. The [`ComplexFloat`] is taken by value. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the rounded hyperbolic tangent are less
    /// than, equal to, or greater than those of the exact hyperbolic tangent. Whenever a part of
    /// the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = \tanh x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\tanh x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\tanh x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re(\tanh x)|\rfloor-p_r+1}$.
    /// - If $\Re(\tanh x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re(\tanh x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\tanh x)$, $p_i$, and $m_i$ in place of
    ///   $\Re(\tanh x)$, $p_r$, and $m_r$.
    ///
    /// If $x=a+bi$, the hyperbolic tangent is $(\sinh(a)\cosh a+\sin(b)\cos(b)i)/(\sinh^2 a+\cos^2
    /// b)$. Each part is rounded only once.
    ///
    /// Special cases:
    /// - $f(a\pm0.0i)=\tanh a\pm0.0i$, even if $a$ is infinite or NaN
    /// - $f(\pm0.0+bi)=\pm0.0+\text{NaN}i$ if $b$ is infinite or NaN
    /// - $f(\pm\infty+bi)=\pm1.0+0.0i$, up to the sign of the zero, if $b$ is nonzero, even if it
    ///   is infinite or NaN
    /// - $f(a+bi)=\text{NaN}+\text{NaN}i$ in all other cases where $a$ or $b$ is infinite or NaN
    ///
    /// A zero real part has the sign of $a$. A zero imaginary part has the sign of $b$ if $b$ is
    /// zero, and otherwise that of $\sin(2b)$, where NaN counts as positive and $\sin(\pm\infty)$
    /// as $\pm1$.
    ///
    /// These are the special cases of `ctanh` in Annex G of the C17 standard. (C99 has a NaN
    /// instead of the zero real part if $a$ is zero and $b$ is infinite or NaN.)
    ///
    /// Each part may overflow or underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::tanh_prec`] instead. If you want both parts to have the precision of the
    /// most precise part of the input, consider using [`ComplexFloat::tanh_round`] instead. If both
    /// of these things are true, consider using [`tanh`](Tanh::tanh) instead.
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().tanh_prec_round(5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.375+0.39567375i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.tanh_prec_round(20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.37882900+0.391i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn tanh_prec_round(
        self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        tanh_helper(&self, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes the hyperbolic tangent of a [`ComplexFloat`], rounding each part of the result: the
    /// real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with
    /// `rm_im`. The [`ComplexFloat`] is taken by reference. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the rounded hyperbolic tangent are less
    /// than, equal to, or greater than those of the exact hyperbolic tangent. Whenever a part of
    /// the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = \tanh x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\tanh x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\tanh x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re(\tanh x)|\rfloor-p_r+1}$.
    /// - If $\Re(\tanh x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re(\tanh x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\tanh x)$, $p_i$, and $m_i$ in place of
    ///   $\Re(\tanh x)$, $p_r$, and $m_r$.
    ///
    /// If $x=a+bi$, the hyperbolic tangent is $(\sinh(a)\cosh a+\sin(b)\cos(b)i)/(\sinh^2 a+\cos^2
    /// b)$. Each part is rounded only once.
    ///
    /// Special cases:
    /// - $f(a\pm0.0i)=\tanh a\pm0.0i$, even if $a$ is infinite or NaN
    /// - $f(\pm0.0+bi)=\pm0.0+\text{NaN}i$ if $b$ is infinite or NaN
    /// - $f(\pm\infty+bi)=\pm1.0+0.0i$, up to the sign of the zero, if $b$ is nonzero, even if it
    ///   is infinite or NaN
    /// - $f(a+bi)=\text{NaN}+\text{NaN}i$ in all other cases where $a$ or $b$ is infinite or NaN
    ///
    /// A zero real part has the sign of $a$. A zero imaginary part has the sign of $b$ if $b$ is
    /// zero, and otherwise that of $\sin(2b)$, where NaN counts as positive and $\sin(\pm\infty)$
    /// as $\pm1$.
    ///
    /// These are the special cases of `ctanh` in Annex G of the C17 standard. (C99 has a NaN
    /// instead of the zero real part if $a$ is zero and $b$ is infinite or NaN.)
    ///
    /// Each part may overflow or underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::tanh_prec_ref`] instead. If you want both parts to have the precision of the
    /// most precise part of the input, consider using [`ComplexFloat::tanh_round_ref`] instead. If
    /// both of these things are true, consider using [`tanh`](Tanh::tanh) instead.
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.tanh_prec_round_ref(5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.375+0.39567375i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.tanh_prec_round_ref(20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.37882900+0.391i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn tanh_prec_round_ref(
        &self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        tanh_helper(self, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Replaces a [`ComplexFloat`] with its hyperbolic tangent, rounding each part of the result:
    /// the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with
    /// `rm_im`. Two [`Ordering`]s are returned, indicating whether the real and imaginary parts of
    /// the rounded hyperbolic tangent are less than, equal to, or greater than those of the exact
    /// hyperbolic tangent. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \tanh x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\tanh x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\tanh x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re(\tanh x)|\rfloor-p_r+1}$.
    /// - If $\Re(\tanh x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re(\tanh x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\tanh x)$, $p_i$, and $m_i$ in place of
    ///   $\Re(\tanh x)$, $p_r$, and $m_r$.
    ///
    /// See [`ComplexFloat::tanh_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::tanh_prec_assign`] instead. If you want both parts to have the precision of
    /// the most precise part of the input, consider using [`ComplexFloat::tanh_round_assign`]
    /// instead. If both of these things are true, consider using
    /// [`tanh_assign`](TanhAssign::tanh_assign) instead.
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.tanh_prec_round_assign(5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "0.375+0.39567375i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.tanh_prec_round_assign(20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "0.37882900+0.391i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn tanh_prec_round_assign(
        &mut self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let (z, o_re, o_im) = tanh_helper(self, (prec_re, prec_im), (rm_re, rm_im));
        *self = z;
        (o_re, o_im)
    }

    /// Computes the hyperbolic tangent of a [`ComplexFloat`], rounding each part of the result: the
    /// real part to the nearest value with `prec_re` bits, and the imaginary part to the nearest
    /// value with `prec_im` bits. The [`ComplexFloat`] is taken by value. Two [`Ordering`]s are
    /// also returned, indicating whether the real and imaginary parts of the rounded hyperbolic
    /// tangent are less than, equal to, or greater than those of the exact hyperbolic tangent.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part is equidistant from two values with the specified precision, the one with fewer 1s
    /// in its binary expansion is chosen. See [`RoundingMode`] for a description of the `Nearest`
    /// rounding mode.
    ///
    /// $$
    /// f(x,p_r,p_i) = \tanh x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\tanh x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\tanh x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\tanh x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\tanh x)$ and $p_i$ in place of $\Re(\tanh
    ///   x)$ and $p_r$.
    ///
    /// See [`ComplexFloat::tanh_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::tanh_prec_round`] instead. If you want both parts to have the precision of
    /// the most precise part of the input, consider using [`tanh`](Tanh::tanh) instead.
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().tanh_prec(5, 20);
    /// assert_eq!(z.to_string(), "0.375+0.39567327i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = x.tanh_prec(20, 5);
    /// assert_eq!(z.to_string(), "0.37882900+0.391i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn tanh_prec(self, prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        tanh_helper(&self, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes the hyperbolic tangent of a [`ComplexFloat`], rounding each part of the result: the
    /// real part to the nearest value with `prec_re` bits, and the imaginary part to the nearest
    /// value with `prec_im` bits. The [`ComplexFloat`] is taken by reference. Two [`Ordering`]s are
    /// also returned, indicating whether the real and imaginary parts of the rounded hyperbolic
    /// tangent are less than, equal to, or greater than those of the exact hyperbolic tangent.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part is equidistant from two values with the specified precision, the one with fewer 1s
    /// in its binary expansion is chosen. See [`RoundingMode`] for a description of the `Nearest`
    /// rounding mode.
    ///
    /// $$
    /// f(x,p_r,p_i) = \tanh x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\tanh x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\tanh x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\tanh x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\tanh x)$ and $p_i$ in place of $\Re(\tanh
    ///   x)$ and $p_r$.
    ///
    /// See [`ComplexFloat::tanh_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::tanh_prec_round_ref`] instead. If you want both parts to have the precision
    /// of the most precise part of the input, consider using [`tanh`](Tanh::tanh) instead.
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.tanh_prec_ref(5, 20);
    /// assert_eq!(z.to_string(), "0.375+0.39567327i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = x.tanh_prec_ref(20, 5);
    /// assert_eq!(z.to_string(), "0.37882900+0.391i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn tanh_prec_ref(&self, prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        tanh_helper(self, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Replaces a [`ComplexFloat`] with its hyperbolic tangent, rounding each part of the result:
    /// the real part to the nearest value with `prec_re` bits, and the imaginary part to the
    /// nearest value with `prec_im` bits. Two [`Ordering`]s are returned, indicating whether the
    /// real and imaginary parts of the rounded hyperbolic tangent are less than, equal to, or
    /// greater than those of the exact hyperbolic tangent. Whenever a part of the result is NaN,
    /// its [`Ordering`] is `Equal`.
    ///
    /// If a part is equidistant from two values with the specified precision, the one with fewer 1s
    /// in its binary expansion is chosen. See [`RoundingMode`] for a description of the `Nearest`
    /// rounding mode.
    ///
    /// $$
    /// x \gets \tanh x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\tanh x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\tanh x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\tanh x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\tanh x)$ and $p_i$ in place of $\Re(\tanh
    ///   x)$ and $p_r$.
    ///
    /// See [`ComplexFloat::tanh_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::tanh_prec_round_assign`] instead. If you want both parts to have the
    /// precision of the most precise part of the input, consider using
    /// [`tanh_assign`](TanhAssign::tanh_assign) instead.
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.tanh_prec_assign(5, 20);
    /// assert_eq!(x.to_string(), "0.375+0.39567327i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.tanh_prec_assign(20, 5);
    /// assert_eq!(x.to_string(), "0.37882900+0.391i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn tanh_prec_assign(&mut self, prec_re: u64, prec_im: u64) -> (Ordering, Ordering) {
        let (z, o_re, o_im) = tanh_helper(self, (prec_re, prec_im), (Nearest, Nearest));
        *self = z;
        (o_re, o_im)
    }

    /// Computes the hyperbolic tangent of a [`ComplexFloat`], rounding each part of the result: the
    /// real part with `rm_re` and the imaginary part with `rm_im`. The [`ComplexFloat`] is taken by
    /// value. Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts
    /// of the rounded hyperbolic tangent are less than, equal to, or greater than those of the
    /// exact hyperbolic tangent. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of the parts of
    /// the input. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,m_r,m_i) = \tanh x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\tanh x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\tanh x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re(\tanh x)|\rfloor-p+1}$.
    /// - If $\Re(\tanh x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re(\tanh x)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\tanh x)$ and $m_i$ in place of $\Re(\tanh
    ///   x)$ and $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::tanh_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::tanh_prec_round`] instead. If you know you'll be using `Nearest` for both
    /// parts, consider using [`tanh`](Tanh::tanh) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum number of significant bits
    /// of the parts of `self`, and $e$ is the maximum of the exponents of the parts of `self` (0 if
    /// they are negative).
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
    /// let (z, o_re, o_im) = x.clone().tanh_round(Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.3788289577+0.3956733793i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.tanh_round(Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.3788289577+0.3956733756i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn tanh_round(
        self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = square_prec_of(&self);
        tanh_helper(&self, (prec, prec), (rm_re, rm_im))
    }

    /// Computes the hyperbolic tangent of a [`ComplexFloat`], rounding each part of the result: the
    /// real part with `rm_re` and the imaginary part with `rm_im`. The [`ComplexFloat`] is taken by
    /// reference. Two [`Ordering`]s are also returned, indicating whether the real and imaginary
    /// parts of the rounded hyperbolic tangent are less than, equal to, or greater than those of
    /// the exact hyperbolic tangent. Whenever a part of the result is NaN, its [`Ordering`] is
    /// `Equal`.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of the parts of
    /// the input. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,m_r,m_i) = \tanh x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\tanh x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\tanh x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re(\tanh x)|\rfloor-p+1}$.
    /// - If $\Re(\tanh x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re(\tanh x)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\tanh x)$ and $m_i$ in place of $\Re(\tanh
    ///   x)$ and $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::tanh_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::tanh_prec_round_ref`] instead. If you know you'll be using `Nearest` for
    /// both parts, consider using [`tanh`](Tanh::tanh) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum number of significant bits
    /// of the parts of `self`, and $e$ is the maximum of the exponents of the parts of `self` (0 if
    /// they are negative).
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
    /// let (z, o_re, o_im) = x.tanh_round_ref(Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.3788289577+0.3956733793i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.tanh_round_ref(Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.3788289577+0.3956733756i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn tanh_round_ref(
        &self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = square_prec_of(self);
        tanh_helper(self, (prec, prec), (rm_re, rm_im))
    }

    /// Replaces a [`ComplexFloat`] with its hyperbolic tangent, rounding each part of the result:
    /// the real part with `rm_re` and the imaginary part with `rm_im`. Two [`Ordering`]s are
    /// returned, indicating whether the real and imaginary parts of the rounded hyperbolic tangent
    /// are less than, equal to, or greater than those of the exact hyperbolic tangent. Whenever a
    /// part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of the parts of
    /// the input. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \tanh x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\tanh x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\tanh x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re(\tanh x)|\rfloor-p+1}$.
    /// - If $\Re(\tanh x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re(\tanh x)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\tanh x)$ and $m_i$ in place of $\Re(\tanh
    ///   x)$ and $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::tanh_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::tanh_prec_round_assign`] instead. If you know you'll be using `Nearest` for
    /// both parts, consider using [`tanh_assign`](TanhAssign::tanh_assign) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum number of significant bits
    /// of the parts of `self`, and $e$ is the maximum of the exponents of the parts of `self` (0 if
    /// they are negative).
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
    /// let (o_re, o_im) = x.tanh_round_assign(Floor, Ceiling);
    /// assert_eq!(x.to_string(), "0.3788289577+0.3956733793i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.tanh_round_assign(Nearest, Nearest);
    /// assert_eq!(x.to_string(), "0.3788289577+0.3956733756i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn tanh_round_assign(
        &mut self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let prec = square_prec_of(self);
        let (z, o_re, o_im) = tanh_helper(self, (prec, prec), (rm_re, rm_im));
        *self = z;
        (o_re, o_im)
    }
}

impl Tanh for ComplexFloat {
    type Output = Self;

    /// Computes the hyperbolic tangent of a [`ComplexFloat`], rounding both parts of the result to
    /// the nearest values. The [`ComplexFloat`] is taken by value.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of the parts of
    /// the input. If a part is equidistant from two [`Float`](crate::Float)s with that precision,
    /// the one with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a
    /// description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x) = \tanh x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\tanh x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\tanh x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\tanh x)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\tanh x)$ in place of $\Re(\tanh x)$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::tanh_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::tanh_round`]
    /// instead. If you want to specify the output precisions, consider using
    /// [`ComplexFloat::tanh_prec`]. If you want both of these things, consider using
    /// [`ComplexFloat::tanh_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum number of significant bits
    /// of the parts of `self`, and $e$ is the maximum of the exponents of the parts of `self` (0 if
    /// they are negative).
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::hyperbolic::traits::Tanh;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     ComplexFloat::from_str("0.33333333-2.7182818i")
    ///         .unwrap()
    ///         .tanh()
    ///         .to_string(),
    ///     "0.3788289577+0.3956733756i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("1.000i").unwrap().tanh().to_string(),
    ///     "2.0i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("Infinity+1.0i")
    ///         .unwrap()
    ///         .tanh()
    ///         .to_string(),
    ///     "1.0"
    /// );
    /// ```
    #[inline]
    fn tanh(self) -> Self {
        self.tanh_round(Nearest, Nearest).0
    }
}

impl Tanh for &ComplexFloat {
    type Output = ComplexFloat;

    /// Computes the hyperbolic tangent of a [`ComplexFloat`], rounding both parts of the result to
    /// the nearest values. The [`ComplexFloat`] is taken by reference.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of the parts of
    /// the input. If a part is equidistant from two [`Float`](crate::Float)s with that precision,
    /// the one with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a
    /// description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x) = \tanh x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\tanh x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\tanh x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\tanh x)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\tanh x)$ in place of $\Re(\tanh x)$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::tanh_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::tanh_round`]
    /// instead. If you want to specify the output precisions, consider using
    /// [`ComplexFloat::tanh_prec`]. If you want both of these things, consider using
    /// [`ComplexFloat::tanh_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum number of significant bits
    /// of the parts of `self`, and $e$ is the maximum of the exponents of the parts of `self` (0 if
    /// they are negative).
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::hyperbolic::traits::Tanh;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("0.33333333-2.7182818i").unwrap())
    ///         .tanh()
    ///         .to_string(),
    ///     "0.3788289577+0.3956733756i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("1.000i").unwrap())
    ///         .tanh()
    ///         .to_string(),
    ///     "2.0i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("Infinity+1.0i").unwrap())
    ///         .tanh()
    ///         .to_string(),
    ///     "1.0"
    /// );
    /// ```
    #[inline]
    fn tanh(self) -> ComplexFloat {
        self.tanh_round_ref(Nearest, Nearest).0
    }
}

impl TanhAssign for ComplexFloat {
    /// Replaces a [`ComplexFloat`] with its hyperbolic tangent, rounding both parts of the result
    /// to the nearest values.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of the parts of
    /// the input. If a part is equidistant from two [`Float`](crate::Float)s with that precision,
    /// the one with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a
    /// description of the `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets \tanh x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\tanh x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\tanh x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\tanh x)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\tanh x)$ in place of $\Re(\tanh x)$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::tanh_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::tanh_round_assign`]
    /// instead. If you want to specify the output precisions, consider using
    /// [`ComplexFloat::tanh_prec_assign`]. If you want both of these things, consider using
    /// [`ComplexFloat::tanh_prec_round_assign`].
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum number of significant bits
    /// of the parts of `self`, and $e$ is the maximum of the exponents of the parts of `self` (0 if
    /// they are negative).
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::hyperbolic::traits::TanhAssign;
    /// use malachite_float::ComplexFloat;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// x.tanh_assign();
    /// assert_eq!(x.to_string(), "0.3788289577+0.3956733756i");
    /// ```
    #[inline]
    fn tanh_assign(&mut self) {
        self.tanh_round_assign(Nearest, Nearest);
    }
}
