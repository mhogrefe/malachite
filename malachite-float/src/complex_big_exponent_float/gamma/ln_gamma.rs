// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::gamma::ln_gamma_parts::{
    unrounded_ln_gamma, unrounded_multiple_of_pi,
};
use core::cmp::Ordering::{self, *};
use malachite_base::num::basic::traits::{Infinity, NaN, NegativeInfinity, Zero};
use malachite_base::num::conversion::traits::{IsInteger, RoundingFrom};
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::integer::Integer;

fn ln_gamma_helper(
    x: &ComplexBigExponentFloat,
    (prec_re, prec_im): (u64, u64),
    (rm_re, rm_im): (RoundingMode, RoundingMode),
) -> (ComplexBigExponentFloat, Ordering, Ordering) {
    assert_ne!(prec_re, 0);
    assert_ne!(prec_im, 0);
    let (a, b) = (&x.real, &x.imaginary);
    const NAN: ComplexBigExponentFloat = ComplexBigExponentFloat {
        real: BigExponentFloat::NAN,
        imaginary: BigExponentFloat::NAN,
    };
    if a.is_nan() || b.is_nan() {
        return (NAN, Equal, Equal);
    }
    if *b == 0u32 {
        let (real, _, o_re) = a.ln_abs_gamma_prec_round_ref(prec_re, rm_re);
        let (imaginary, o_im) = if *a > 0u32 {
            (BigExponentFloat::ZERO, Equal)
        } else if a.is_finite() && !a.is_integer() {
            let y = unrounded_multiple_of_pi(&Integer::rounding_from(a, Floor).0, prec_im);
            y.round_to_prec_round(prec_im, rm_im)
        } else {
            (BigExponentFloat::NAN, Equal)
        };
        (ComplexBigExponentFloat { real, imaginary }, o_re, o_im)
    } else if a.is_finite() && b.is_finite() {
        let [mut real, mut imaginary] = unrounded_ln_gamma(x.clone(), [prec_re, prec_im]);
        let o_re = real.round_to_prec_round_assign(prec_re, rm_re);
        let o_im = imaginary.round_to_prec_round_assign(prec_im, rm_im);
        (ComplexBigExponentFloat { real, imaginary }, o_re, o_im)
    } else if a.is_finite() || b.is_finite() {
        // The real part is infinity if a is infinity, and negative infinity otherwise. The sign of
        // the imaginary part is that of b, or the opposite if a is negative infinity.
        let infinity = |negative| {
            if negative {
                BigExponentFloat::NEGATIVE_INFINITY
            } else {
                BigExponentFloat::INFINITY
            }
        };
        let z = ComplexBigExponentFloat {
            real: infinity(a.is_finite() || *a < 0u32),
            imaginary: infinity((*b < 0u32) != (!a.is_finite() && *a < 0u32)),
        };
        (z, Equal, Equal)
    } else {
        (NAN, Equal, Equal)
    }
}

impl ComplexBigExponentFloat {
    /// Computes $\ln\Gamma(x)$, the logarithm of the gamma function at a
    /// [`ComplexBigExponentFloat`] $x$, rounding each part of the result: the real part to
    /// `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. The
    /// [`ComplexBigExponentFloat`] is taken by value. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the rounded value are less than, equal
    /// to, or greater than those of the exact value. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = \ln\Gamma(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\ln\Gamma(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\ln\Gamma(x))$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\ln\Gamma(x))|\rfloor-p_r+1}$.
    /// - If $\Re(\ln\Gamma(x))$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\ln\Gamma(x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\ln\Gamma(x))$, $p_i$, and $m_i$ in place of
    ///   $\Re(\ln\Gamma(x))$, $p_r$, and $m_r$.
    ///
    /// This is the branch that is real if $x$ is a positive real number, and analytic everywhere
    /// except where $x$ is a nonpositive real number. Its imaginary part may be any real number, so
    /// it is not always the principal logarithm of $\Gamma(x)$. $\ln\Gamma(\overline
    /// x)=\overline{\ln\Gamma(x)}$ if $x$ is not a negative real number, and
    /// $e^{\ln\Gamma(x)}=\Gamma(x)$. Each part is rounded only once, even if the parts of $x$ have
    /// very different sizes.
    ///
    /// If $x$ is real, the real part of the result is $\ln|\Gamma(x)|$, as computed by the [real
    /// function](crate::BigExponentFloat::ln_abs_gamma_prec_round). If $x$ is negative and not an
    /// integer, the imaginary part of the result is $\pi\lfloor x\rfloor$, the limit from above the
    /// real axis.
    ///
    /// Special cases:
    /// - $f(x)=\text{NaN}+\text{NaN}i$ if a part of $x$ is NaN
    /// - $f(x)=\infty+\text{NaN}i$ if $x$ is 0, a negative integer, or $-\infty$
    /// - $f(1)=f(2)=0$
    /// - $f(\infty)=\infty$
    /// - $f(\infty+bi)=\infty\pm\infty i$ if $b$ is finite and nonzero, where the sign is that of
    ///   $b$
    /// - $f(-\infty+bi)=-\infty\mp\infty i$ if $b$ is finite and nonzero, where the sign is the
    ///   opposite of that of $b$
    /// - $f(a\pm\infty i)=-\infty\pm\infty i$ if $a$ is finite
    /// - $f(x)=\text{NaN}+\text{NaN}i$ if both parts of $x$ are infinite
    ///
    /// The result never overflows or underflows.
    ///
    /// Computing a part of the result requires that, if $x$ is not real, the exact part is not zero
    /// and is not a rounding boundary, that is, a number with at most one more bit than the
    /// precision. Nothing suggests that this ever happens, but it has not been proven for every
    /// $x$, and this function would not terminate if it did.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::ln_gamma_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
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
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().ln_gamma_prec_round(5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-3.62+0.25151110i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.ln_gamma_prec_round(20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-3.516739+0.25i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn ln_gamma_prec_round(
        self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        ln_gamma_helper(&self, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes $\ln\Gamma(x)$, the logarithm of the gamma function at a
    /// [`ComplexBigExponentFloat`] $x$, rounding each part of the result: the real part to
    /// `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. The
    /// [`ComplexBigExponentFloat`] is taken by reference. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the rounded value are less than, equal
    /// to, or greater than those of the exact value. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = \ln\Gamma(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\ln\Gamma(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\ln\Gamma(x))$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\ln\Gamma(x))|\rfloor-p_r+1}$.
    /// - If $\Re(\ln\Gamma(x))$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\ln\Gamma(x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\ln\Gamma(x))$, $p_i$, and $m_i$ in place of
    ///   $\Re(\ln\Gamma(x))$, $p_r$, and $m_r$.
    ///
    /// This is the branch that is real if $x$ is a positive real number, and analytic everywhere
    /// except where $x$ is a nonpositive real number. Its imaginary part may be any real number, so
    /// it is not always the principal logarithm of $\Gamma(x)$. $\ln\Gamma(\overline
    /// x)=\overline{\ln\Gamma(x)}$ if $x$ is not a negative real number, and
    /// $e^{\ln\Gamma(x)}=\Gamma(x)$. Each part is rounded only once, even if the parts of $x$ have
    /// very different sizes.
    ///
    /// If $x$ is real, the real part of the result is $\ln|\Gamma(x)|$, as computed by the [real
    /// function](crate::BigExponentFloat::ln_abs_gamma_prec_round). If $x$ is negative and not an
    /// integer, the imaginary part of the result is $\pi\lfloor x\rfloor$, the limit from above the
    /// real axis.
    ///
    /// Special cases:
    /// - $f(x)=\text{NaN}+\text{NaN}i$ if a part of $x$ is NaN
    /// - $f(x)=\infty+\text{NaN}i$ if $x$ is 0, a negative integer, or $-\infty$
    /// - $f(1)=f(2)=0$
    /// - $f(\infty)=\infty$
    /// - $f(\infty+bi)=\infty\pm\infty i$ if $b$ is finite and nonzero, where the sign is that of
    ///   $b$
    /// - $f(-\infty+bi)=-\infty\mp\infty i$ if $b$ is finite and nonzero, where the sign is the
    ///   opposite of that of $b$
    /// - $f(a\pm\infty i)=-\infty\pm\infty i$ if $a$ is finite
    /// - $f(x)=\text{NaN}+\text{NaN}i$ if both parts of $x$ are infinite
    ///
    /// The result never overflows or underflows.
    ///
    /// Computing a part of the result requires that, if $x$ is not real, the exact part is not zero
    /// and is not a rounding boundary, that is, a number with at most one more bit than the
    /// precision. Nothing suggests that this ever happens, but it has not been proven for every
    /// $x$, and this function would not terminate if it did.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::ln_gamma_prec_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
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
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.ln_gamma_prec_round_ref(5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-3.62+0.25151110i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.ln_gamma_prec_round_ref(20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-3.516739+0.25i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn ln_gamma_prec_round_ref(
        &self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        ln_gamma_helper(self, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Replaces a [`ComplexBigExponentFloat`] $x$ with $\ln\Gamma(x)$, the logarithm of the gamma
    /// function, rounding each part of the result: the real part to `prec_re` bits with `rm_re`,
    /// and the imaginary part to `prec_im` bits with `rm_im`. Two [`Ordering`]s are returned,
    /// indicating whether the real and imaginary parts of the rounded value are less than, equal
    /// to, or greater than those of the exact value. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \ln\Gamma(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\ln\Gamma(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\ln\Gamma(x))$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\ln\Gamma(x))|\rfloor-p_r+1}$.
    /// - If $\Re(\ln\Gamma(x))$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\ln\Gamma(x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\ln\Gamma(x))$, $p_i$, and $m_i$ in place of
    ///   $\Re(\ln\Gamma(x))$, $p_r$, and $m_r$.
    ///
    /// See [`ComplexBigExponentFloat::ln_gamma_prec_round`] for the special cases.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::ln_gamma_prec_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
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
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.ln_gamma_prec_round_assign(5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "-3.62+0.25151110i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.ln_gamma_prec_round_assign(20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "-3.516739+0.25i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn ln_gamma_prec_round_assign(
        &mut self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let (z, o_re, o_im) = ln_gamma_helper(self, (prec_re, prec_im), (rm_re, rm_im));
        *self = z;
        (o_re, o_im)
    }

    /// Computes $\ln\Gamma(x)$, the logarithm of the gamma function at a
    /// [`ComplexBigExponentFloat`] $x$, rounding the real part of the result to the nearest value
    /// with `prec_re` bits, and the imaginary part to the nearest value with `prec_im` bits. The
    /// [`ComplexBigExponentFloat`] is taken by value. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the rounded value are less than, equal
    /// to, or greater than those of the exact value. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// If a part of the value is equidistant from two values with the specified precision, the one
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,p_r,p_i) = \ln\Gamma(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\ln\Gamma(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\ln\Gamma(x))$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\ln\Gamma(x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\ln\Gamma(x))$ and $p_i$ in place of
    ///   $\Re(\ln\Gamma(x))$ and $p_r$.
    ///
    /// See [`ComplexBigExponentFloat::ln_gamma_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::ln_gamma_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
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
    /// let (z, o_re, o_im) = x.clone().ln_gamma_prec(5, 20);
    /// assert_eq!(z.to_string(), "-3.5+0.25151110i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.ln_gamma_prec(20, 5);
    /// assert_eq!(z.to_string(), "-3.516739+0.25i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn ln_gamma_prec(self, prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        ln_gamma_helper(&self, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes $\ln\Gamma(x)$, the logarithm of the gamma function at a
    /// [`ComplexBigExponentFloat`] $x$, rounding the real part of the result to the nearest value
    /// with `prec_re` bits, and the imaginary part to the nearest value with `prec_im` bits. The
    /// [`ComplexBigExponentFloat`] is taken by reference. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the rounded value are less than, equal
    /// to, or greater than those of the exact value. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// If a part of the value is equidistant from two values with the specified precision, the one
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,p_r,p_i) = \ln\Gamma(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\ln\Gamma(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\ln\Gamma(x))$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\ln\Gamma(x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\ln\Gamma(x))$ and $p_i$ in place of
    ///   $\Re(\ln\Gamma(x))$ and $p_r$.
    ///
    /// See [`ComplexBigExponentFloat::ln_gamma_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::ln_gamma_prec_round_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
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
    /// let (z, o_re, o_im) = x.ln_gamma_prec_ref(5, 20);
    /// assert_eq!(z.to_string(), "-3.5+0.25151110i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.ln_gamma_prec_ref(20, 5);
    /// assert_eq!(z.to_string(), "-3.516739+0.25i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn ln_gamma_prec_ref(&self, prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        ln_gamma_helper(self, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Replaces a [`ComplexBigExponentFloat`] $x$ with $\ln\Gamma(x)$, the logarithm of the gamma
    /// function, rounding the real part of the result to the nearest value with `prec_re` bits, and
    /// the imaginary part to the nearest value with `prec_im` bits. Two [`Ordering`]s are returned,
    /// indicating whether the real and imaginary parts of the rounded value are less than, equal
    /// to, or greater than those of the exact value. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// If a part of the value is equidistant from two values with the specified precision, the one
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets \ln\Gamma(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\ln\Gamma(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\ln\Gamma(x))$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\ln\Gamma(x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\ln\Gamma(x))$ and $p_i$ in place of
    ///   $\Re(\ln\Gamma(x))$ and $p_r$.
    ///
    /// See [`ComplexBigExponentFloat::ln_gamma_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::ln_gamma_prec_round_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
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
    /// let (o_re, o_im) = x.ln_gamma_prec_assign(5, 20);
    /// assert_eq!(x.to_string(), "-3.5+0.25151110i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.ln_gamma_prec_assign(20, 5);
    /// assert_eq!(x.to_string(), "-3.516739+0.25i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn ln_gamma_prec_assign(&mut self, prec_re: u64, prec_im: u64) -> (Ordering, Ordering) {
        let (z, o_re, o_im) = ln_gamma_helper(self, (prec_re, prec_im), (Nearest, Nearest));
        *self = z;
        (o_re, o_im)
    }
}
