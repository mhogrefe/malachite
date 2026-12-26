// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::rounding::{nudged, refine, working_prec};
use crate::complex_big_exponent_float::trigonometric::from_polar_form::{
    cos_and_sin, from_polar_form_helper,
};
use core::cmp::Ordering::{self, *};
use core::cmp::max;
use malachite_base::num::arithmetic::traits::Square;
use malachite_base::num::basic::traits::{Infinity, NaN, One, Two, Zero};
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::integer::Integer;

// Whether e^a cos(b) > 1 (if n is 2), or e^a sin(b) / b > 1 (if n is 6), or `None` if it is too
// close to call. b is nonzero, and |a| and |b| are at most 1/2.
//
// Taking logarithms, a is compared with -ln(cos(b)) = b^2/2 + b^4/12 + b^6/45 + ..., which is
// greater than b^2/2 and less than b^2/2 + b^4/8, or with -ln(sin(b)/b) = b^2/6 + b^4/180 +
// b^6/2835 + ..., which is greater than b^2/6 and less than b^2/6 + b^4/24. (All the coefficients
// of both series are positive, and the bounds hold when |b| = 1/2.) So the answer is no if na - b^2
// <= 0, and yes if na - b^2 >= b^4/4.
//
// If the answer is `None`, then 0 < na - b^2 < b^4/4, and the precision of a or of b is at least
// about -log_2|b|, since na - b^2 has a nonzero bit that is so much smaller than b^2.
fn exceeds_limit(a: &BigExponentFloat, b: &BigExponentFloat, n: u32) -> Option<bool> {
    let d = BigExponentFloat::dot_prec_round(
        &[a.clone(), b.clone()],
        &[BigExponentFloat::from(n), -b],
        10,
        Floor,
    )
    .0;
    if d <= 0u32 {
        return Some(false);
    }
    let b_squared = b.round_to_prec_round_ref(10, Up).0.square();
    if d >= b_squared.round_to_prec_round(10, Up).0.square() >> 2u32 {
        Some(true)
    } else {
        None
    }
}

// A g such that e^a cos(b) and e^a sin(b) / b differ from 1 by less than 2^g, if g < 1. |a| is less
// than 2^`a_exponent`, or 0 if that is `None`, and |b| is less than 2^`b_exponent`. See
// `unrounded_exp`.
pub(crate) fn exp_error_exponent(a_exponent: Option<Integer>, b_exponent: Integer) -> Integer {
    let b_squared_exponent = b_exponent << 1u32;
    let e = match a_exponent {
        Some(e) => max(e, b_squared_exponent),
        None => b_squared_exponent,
    };
    e + Integer::TWO
}

// If a + bi is tiny, returns a number that rounds to `prec` bits, with any rounding mode, in the
// same way as e^a sin(b). g is as in `unrounded_exp`.
pub(crate) fn nudged_imaginary_part(
    a: &BigExponentFloat,
    b: &BigExponentFloat,
    g: &Integer,
    prec: u64,
) -> Option<BigExponentFloat> {
    if *g <= -Integer::from(prec) {
        exceeds_limit(a, b, 6).and_then(|e| nudged(b.clone(), !e, g, prec))
    } else {
        None
    }
}

// The parts of e^(a + bi) = e^a cos(b) + e^a sin(b) i, not yet rounded: rounding either part of the
// result to the corresponding precision, with any rounding mode, gives the same value and
// `Ordering` as rounding that part of the exact exponential. a and b are finite, and b is nonzero.
//
// Each part is computed in a Ziv loop. The loop ends, because neither part is a dyadic rational: 0,
// a + bi, and a - bi are distinct algebraic numbers, so by the Lindemann-Weierstrass theorem 1,
// e^(a + bi), and e^(a - bi) are linearly independent over the algebraic numbers. But if a part
// were algebraic, then a combination of e^(a + bi) and e^(a - bi) would be.
//
// The loop would take too long if a and b were tiny, because the real part would be very close to 1
// and the imaginary part to b. If |a| < 2^g and b^2 < 2^g, where g < -1, then e^a cos(b) and e^a
// sin(b) / b differ from 1 by less than 1.3|a| + 1.7b^2/2 < 2^(g + 2), so that the parts can be
// replaced by numbers that differ slightly from 1 and b in the right direction.
pub(crate) fn unrounded_exp(
    a: &BigExponentFloat,
    b: &BigExponentFloat,
    (prec_re, prec_im): (u64, u64),
) -> ComplexBigExponentFloat {
    let g = exp_error_exponent(a.get_exponent().cloned(), b.get_exponent().unwrap().clone());
    let real = if g <= -Integer::from(prec_re) {
        exceeds_limit(a, b, 2).and_then(|e| nudged(BigExponentFloat::ONE, !e, &g, prec_re))
    } else {
        None
    };
    let imaginary = nudged_imaginary_part(a, b, &g, prec_im);
    let (real, imaginary) = match (real, imaginary) {
        (Some(real), Some(imaginary)) => return ComplexBigExponentFloat { real, imaginary },
        parts => parts,
    };
    let w = working_prec(max(prec_re, prec_im));
    let r = a.exp_prec_ref(w).0;
    let [(cos, _), (sin, _)] = cos_and_sin(b, None, w);
    // Three roundings give a relative error of slightly over 3 * 2^-w at most.
    ComplexBigExponentFloat {
        real: real.unwrap_or_else(|| {
            refine(cos.mul_prec_val_ref(&r, w).0, prec_re, w, |w| {
                b.cos_prec_ref(w).0.mul_prec(a.exp_prec_ref(w).0, w).0
            })
        }),
        imaginary: imaginary.unwrap_or_else(|| {
            refine(sin.mul_prec_val_ref(&r, w).0, prec_im, w, |w| {
                b.sin_prec_ref(w).0.mul_prec(a.exp_prec_ref(w).0, w).0
            })
        }),
    }
}

pub(crate) fn exp_helper(
    x: &ComplexBigExponentFloat,
    (prec_re, prec_im): (u64, u64),
    (rm_re, rm_im): (RoundingMode, RoundingMode),
) -> (ComplexBigExponentFloat, Ordering, Ordering) {
    assert_ne!(prec_re, 0);
    assert_ne!(prec_im, 0);
    let (a, b) = (&x.real, &x.imaginary);
    if !a.is_finite() || !b.is_finite() {
        // The exponential of the real part, but 1 stands for any finite nonzero value.
        let r = if a.is_nan() {
            BigExponentFloat::NAN
        } else if a.is_finite() {
            BigExponentFloat::ONE
        } else if *a > 0u32 {
            BigExponentFloat::INFINITY
        } else {
            BigExponentFloat::ZERO
        };
        return from_polar_form_helper(&r, b, None, (prec_re, prec_im), (rm_re, rm_im));
    }
    if *b == 0u32 {
        let (real, o_re) = a.exp_prec_round_ref(prec_re, rm_re);
        return (
            ComplexBigExponentFloat {
                real,
                imaginary: BigExponentFloat::ZERO,
            },
            o_re,
            Equal,
        );
    }
    unrounded_exp(a, b, (prec_re, prec_im)).round_to_prec_round(prec_re, prec_im, rm_re, rm_im)
}

impl ComplexBigExponentFloat {
    /// Computes the exponential of a [`ComplexBigExponentFloat`], rounding each part of the result:
    /// the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with
    /// `rm_im`. The [`ComplexBigExponentFloat`] is taken by value. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded exponential are
    /// less than, equal to, or greater than those of the exact exponential. Whenever a part of the
    /// result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = e^x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(e^x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(e^x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(e^x)|\rfloor-p_r+1}$.
    /// - If $\Re(e^x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(e^x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(e^x)$, $p_i$, and $m_i$ in place of
    ///   $\Re(e^x)$, $p_r$, and $m_r$.
    ///
    /// If $x=a+bi$, the exponential is $e^a\cos b+e^a\sin(b)i$. Each part is rounded only once.
    ///
    /// Special cases:
    /// - $f(a)=e^a$, even if $a$ is NaN
    /// - $f(-\infty+bi)=0$, even if $b$ is NaN or infinite
    /// - $f(\infty+bi)=\pm\infty\pm\infty i$ if $b$ is finite and nonzero, with the signs of $\cos
    ///   b$ and $\sin b$, and $\infty+\text{NaN}i$ if $b$ is NaN or infinite
    /// - $f(a+bi)=\text{NaN}+\text{NaN}i$ in all other cases where $a$ or $b$ is NaN, or $b$ is
    ///   infinite
    ///
    /// The result never overflows or underflows, but the exponent of its parts may be very large.
    ///
    /// Warning: if $a$ or $b$ has an exponent $e > 0$, it is reduced modulo $\log 2$ or $\pi/2$,
    /// which takes about $e$ bits of $\log 2$ or $\pi$. The time and memory needed therefore grow
    /// with the exponent, without any limit.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::exp_prec`] instead.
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
    /// corresponding part of the exponential cannot be represented exactly with the given
    /// precision.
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
    /// let (z, o_re, o_im) = x.clone().exp_prec_round(5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-1.31-0.57329082i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.exp_prec_round(20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-1.272427-0.562i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn exp_prec_round(
        self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        exp_helper(&self, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes the exponential of a [`ComplexBigExponentFloat`], rounding each part of the result:
    /// the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with
    /// `rm_im`. The [`ComplexBigExponentFloat`] is taken by reference. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded exponential are
    /// less than, equal to, or greater than those of the exact exponential. Whenever a part of the
    /// result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = e^x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(e^x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(e^x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(e^x)|\rfloor-p_r+1}$.
    /// - If $\Re(e^x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(e^x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(e^x)$, $p_i$, and $m_i$ in place of
    ///   $\Re(e^x)$, $p_r$, and $m_r$.
    ///
    /// If $x=a+bi$, the exponential is $e^a\cos b+e^a\sin(b)i$. Each part is rounded only once.
    ///
    /// Special cases:
    /// - $f(a)=e^a$, even if $a$ is NaN
    /// - $f(-\infty+bi)=0$, even if $b$ is NaN or infinite
    /// - $f(\infty+bi)=\pm\infty\pm\infty i$ if $b$ is finite and nonzero, with the signs of $\cos
    ///   b$ and $\sin b$, and $\infty+\text{NaN}i$ if $b$ is NaN or infinite
    /// - $f(a+bi)=\text{NaN}+\text{NaN}i$ in all other cases where $a$ or $b$ is NaN, or $b$ is
    ///   infinite
    ///
    /// The result never overflows or underflows, but the exponent of its parts may be very large.
    ///
    /// Warning: if $a$ or $b$ has an exponent $e > 0$, it is reduced modulo $\log 2$ or $\pi/2$,
    /// which takes about $e$ bits of $\log 2$ or $\pi$. The time and memory needed therefore grow
    /// with the exponent, without any limit.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::exp_prec_ref`] instead.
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
    /// corresponding part of the exponential cannot be represented exactly with the given
    /// precision.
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
    /// let (z, o_re, o_im) = x.exp_prec_round_ref(5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-1.31-0.57329082i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.exp_prec_round_ref(20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-1.272427-0.562i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn exp_prec_round_ref(
        &self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        exp_helper(self, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Replaces a [`ComplexBigExponentFloat`] with its exponential, rounding each part of the
    /// result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im`
    /// bits with `rm_im`. Two [`Ordering`]s are returned, indicating whether the real and imaginary
    /// parts of the rounded exponential are less than, equal to, or greater than those of the exact
    /// exponential. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets e^x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(e^x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(e^x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(e^x)|\rfloor-p_r+1}$.
    /// - If $\Re(e^x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(e^x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(e^x)$, $p_i$, and $m_i$ in place of
    ///   $\Re(e^x)$, $p_r$, and $m_r$.
    ///
    /// See [`ComplexBigExponentFloat::exp_prec_round`] for the special cases.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::exp_prec_assign`] instead.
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
    /// corresponding part of the exponential cannot be represented exactly with the given
    /// precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.exp_prec_round_assign(5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "-1.31-0.57329082i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.exp_prec_round_assign(20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "-1.272427-0.562i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    pub fn exp_prec_round_assign(
        &mut self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) = exp_helper(self, (prec_re, prec_im), (rm_re, rm_im));
        (o_re, o_im)
    }

    /// Computes the exponential of a [`ComplexBigExponentFloat`], rounding the real part of the
    /// result to the nearest value with `prec_re` bits, and the imaginary part to the nearest value
    /// with `prec_im` bits. The [`ComplexBigExponentFloat`] is taken by value. Two [`Ordering`]s
    /// are also returned, indicating whether the real and imaginary parts of the rounded
    /// exponential are less than, equal to, or greater than those of the exact exponential.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,p_r,p_i) = e^x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(e^x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(e^x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(e^x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(e^x)$ and $p_i$ in place of $\Re(e^x)$ and
    ///   $p_r$.
    ///
    /// See [`ComplexBigExponentFloat::exp_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::exp_prec_round`] instead.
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
    /// let (z, o_re, o_im) = x.clone().exp_prec(5, 20);
    /// assert_eq!(z.to_string(), "-1.2-0.5732918i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = x.exp_prec(20, 5);
    /// assert_eq!(z.to_string(), "-1.272427-0.562i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn exp_prec(self, prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        exp_helper(&self, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes the exponential of a [`ComplexBigExponentFloat`], rounding the real part of the
    /// result to the nearest value with `prec_re` bits, and the imaginary part to the nearest value
    /// with `prec_im` bits. The [`ComplexBigExponentFloat`] is taken by reference. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded exponential are less than, equal to, or greater than those of the exact exponential.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,p_r,p_i) = e^x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(e^x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(e^x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(e^x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(e^x)$ and $p_i$ in place of $\Re(e^x)$ and
    ///   $p_r$.
    ///
    /// See [`ComplexBigExponentFloat::exp_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::exp_prec_round_ref`] instead.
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
    /// let (z, o_re, o_im) = x.exp_prec_ref(5, 20);
    /// assert_eq!(z.to_string(), "-1.2-0.5732918i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = x.exp_prec_ref(20, 5);
    /// assert_eq!(z.to_string(), "-1.272427-0.562i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn exp_prec_ref(&self, prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        exp_helper(self, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Replaces a [`ComplexBigExponentFloat`] with its exponential, rounding the real part of the
    /// result to the nearest value with `prec_re` bits, and the imaginary part to the nearest value
    /// with `prec_im` bits. Two [`Ordering`]s are returned, indicating whether the real and
    /// imaginary parts of the rounded exponential are less than, equal to, or greater than those of
    /// the exact exponential. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// x \gets e^x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(e^x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(e^x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(e^x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(e^x)$ and $p_i$ in place of $\Re(e^x)$ and
    ///   $p_r$.
    ///
    /// See [`ComplexBigExponentFloat::exp_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::exp_prec_round_assign`] instead.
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
    /// let (o_re, o_im) = x.exp_prec_assign(5, 20);
    /// assert_eq!(x.to_string(), "-1.2-0.5732918i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.exp_prec_assign(20, 5);
    /// assert_eq!(x.to_string(), "-1.272427-0.562i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    pub fn exp_prec_assign(&mut self, prec_re: u64, prec_im: u64) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) = exp_helper(self, (prec_re, prec_im), (Nearest, Nearest));
        (o_re, o_im)
    }
}
