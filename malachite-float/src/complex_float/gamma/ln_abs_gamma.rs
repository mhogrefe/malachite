// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::gamma::ln_gamma_parts::unrounded_ln_abs_gamma;
use crate::complex_float::arithmetic::square::square_prec_of;
use crate::{ComplexFloat, Float};
use core::cmp::Ordering::{self, *};
use malachite_base::num::basic::traits::{Infinity, NaN, NegativeInfinity};
use malachite_base::rounding_modes::RoundingMode::{self, *};

fn ln_abs_gamma_helper(x: &ComplexFloat, prec: u64, rm: RoundingMode) -> (Float, Ordering) {
    assert_ne!(prec, 0);
    let (a, b) = (&x.real, &x.imaginary);
    if a.is_nan() || b.is_nan() {
        (Float::NAN, Equal)
    } else if *b == 0u32 {
        let (y, _, o) = a.ln_abs_gamma_prec_round_ref(prec, rm);
        (y, o)
    } else if a.is_finite() && b.is_finite() {
        let y = unrounded_ln_abs_gamma(ComplexBigExponentFloat::from(x), prec);
        Float::from_big_exponent_float_prec_round(y, prec, rm)
    } else if a.is_infinite() && b.is_infinite() {
        (Float::NAN, Equal)
    } else if *a == Float::INFINITY {
        (Float::INFINITY, Equal)
    } else {
        (Float::NEGATIVE_INFINITY, Equal)
    }
}

impl ComplexFloat {
    /// Computes $\ln|\Gamma(x)|$, the logarithm of the absolute value of the gamma function at a
    /// [`ComplexFloat`] $x$, rounding the result to the specified precision and with the specified
    /// rounding mode. The [`ComplexFloat`] is taken by value. An [`Ordering`] is also returned,
    /// indicating whether the rounded value is less than, equal to, or greater than the exact
    /// value. Although `NaN`s are not comparable to any [`Float`](crate::Float), whenever this
    /// function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p,m) = \ln|\Gamma(x)|+\varepsilon.
    /// $$
    /// - If $\ln|\Gamma(x)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\ln|\Gamma(x)|$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |\ln|\Gamma(x)||\rfloor-p+1}$.
    /// - If $\ln|\Gamma(x)|$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\ln|\Gamma(x)||\rfloor-p}$.
    ///
    /// This is the real part of [`ComplexFloat::ln_gamma_prec_round`]. If $x$ is real, it is the
    /// [real function](crate::Float::ln_abs_gamma_prec_round), without the sign of $\Gamma(x)$. The
    /// result is rounded only once, even if the parts of $x$ have very different sizes.
    ///
    /// Special cases:
    /// - $f(x)=\text{NaN}$ if a part of $x$ is NaN, or if both parts are infinite
    /// - $f(x)=\infty$ if $x$ is 0, a negative integer, or $\pm\infty$
    /// - $f(1)=f(2)=0$
    /// - $f(\infty+bi)=\infty$ and $f(-\infty+bi)=-\infty$ if $b$ is finite and nonzero
    /// - $f(a\pm\infty i)=-\infty$ if $a$ is finite
    ///
    /// The result may overflow or underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// Computing the result requires that, if $x$ is not real, the exact value is not zero and is
    /// not a rounding boundary, that is, a number with at most one more bit than the precision.
    /// Nothing suggests that this ever happens, but it has not been proven for every $x$, and this
    /// function would not terminate if it did.
    ///
    /// If you know you'll be using `Nearest`, consider using [`ComplexFloat::ln_abs_gamma_prec`]
    /// instead. If you know that your target precision is the maximum precision of the parts of the
    /// input, consider using [`ComplexFloat::ln_abs_gamma_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec` and the
    /// numbers of significant bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with the given precision.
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
    /// let (y, o) = x.clone().ln_abs_gamma_prec_round(5, Floor);
    /// assert_eq!(y.to_string(), "-3.62");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.clone().ln_abs_gamma_prec_round(5, Ceiling);
    /// assert_eq!(y.to_string(), "-3.50");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.ln_abs_gamma_prec_round(20, Nearest);
    /// assert_eq!(y.to_string(), "-3.5167389");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn ln_abs_gamma_prec_round(self, prec: u64, rm: RoundingMode) -> (Float, Ordering) {
        ln_abs_gamma_helper(&self, prec, rm)
    }

    /// Computes $\ln|\Gamma(x)|$, the logarithm of the absolute value of the gamma function at a
    /// [`ComplexFloat`] $x$, rounding the result to the specified precision and with the specified
    /// rounding mode. The [`ComplexFloat`] is taken by reference. An [`Ordering`] is also returned,
    /// indicating whether the rounded value is less than, equal to, or greater than the exact
    /// value. Although `NaN`s are not comparable to any [`Float`](crate::Float), whenever this
    /// function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p,m) = \ln|\Gamma(x)|+\varepsilon.
    /// $$
    /// - If $\ln|\Gamma(x)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\ln|\Gamma(x)|$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |\ln|\Gamma(x)||\rfloor-p+1}$.
    /// - If $\ln|\Gamma(x)|$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\ln|\Gamma(x)||\rfloor-p}$.
    ///
    /// This is the real part of [`ComplexFloat::ln_gamma_prec_round`]. If $x$ is real, it is the
    /// [real function](crate::Float::ln_abs_gamma_prec_round), without the sign of $\Gamma(x)$. The
    /// result is rounded only once, even if the parts of $x$ have very different sizes.
    ///
    /// Special cases:
    /// - $f(x)=\text{NaN}$ if a part of $x$ is NaN, or if both parts are infinite
    /// - $f(x)=\infty$ if $x$ is 0, a negative integer, or $\pm\infty$
    /// - $f(1)=f(2)=0$
    /// - $f(\infty+bi)=\infty$ and $f(-\infty+bi)=-\infty$ if $b$ is finite and nonzero
    /// - $f(a\pm\infty i)=-\infty$ if $a$ is finite
    ///
    /// The result may overflow or underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// Computing the result requires that, if $x$ is not real, the exact value is not zero and is
    /// not a rounding boundary, that is, a number with at most one more bit than the precision.
    /// Nothing suggests that this ever happens, but it has not been proven for every $x$, and this
    /// function would not terminate if it did.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`ComplexFloat::ln_abs_gamma_prec_ref`] instead. If you know that your target precision is
    /// the maximum precision of the parts of the input, consider using
    /// [`ComplexFloat::ln_abs_gamma_round_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec` and the
    /// numbers of significant bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with the given precision.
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
    /// let (y, o) = x.ln_abs_gamma_prec_round_ref(5, Floor);
    /// assert_eq!(y.to_string(), "-3.62");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.ln_abs_gamma_prec_round_ref(5, Ceiling);
    /// assert_eq!(y.to_string(), "-3.50");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.ln_abs_gamma_prec_round_ref(20, Nearest);
    /// assert_eq!(y.to_string(), "-3.5167389");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn ln_abs_gamma_prec_round_ref(&self, prec: u64, rm: RoundingMode) -> (Float, Ordering) {
        ln_abs_gamma_helper(self, prec, rm)
    }

    /// Computes $\ln|\Gamma(x)|$, the logarithm of the absolute value of the gamma function at a
    /// [`ComplexFloat`] $x$, rounding the result to the nearest value of the specified precision.
    /// The [`ComplexFloat`] is taken by value. An [`Ordering`] is also returned, indicating whether
    /// the rounded value is less than, equal to, or greater than the exact value. Although `NaN`s
    /// are not comparable to any [`Float`](crate::Float), whenever this function returns a `NaN` it
    /// also returns `Equal`.
    ///
    /// If the value is equidistant from two values with the specified precision, the one with fewer
    /// 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,p) = \ln|\Gamma(x)|+\varepsilon.
    /// $$
    /// - If $\ln|\Gamma(x)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\ln|\Gamma(x)|$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\ln|\Gamma(x)||\rfloor-p}$.
    ///
    /// See [`ComplexFloat::ln_abs_gamma_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`ComplexFloat::ln_abs_gamma_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec` and the
    /// numbers of significant bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (y, o) = x.clone().ln_abs_gamma_prec(5);
    /// assert_eq!(y.to_string(), "-3.50");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.ln_abs_gamma_prec(20);
    /// assert_eq!(y.to_string(), "-3.5167389");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn ln_abs_gamma_prec(self, prec: u64) -> (Float, Ordering) {
        ln_abs_gamma_helper(&self, prec, Nearest)
    }

    /// Computes $\ln|\Gamma(x)|$, the logarithm of the absolute value of the gamma function at a
    /// [`ComplexFloat`] $x$, rounding the result to the nearest value of the specified precision.
    /// The [`ComplexFloat`] is taken by reference. An [`Ordering`] is also returned, indicating
    /// whether the rounded value is less than, equal to, or greater than the exact value. Although
    /// `NaN`s are not comparable to any [`Float`](crate::Float), whenever this function returns a
    /// `NaN` it also returns `Equal`.
    ///
    /// If the value is equidistant from two values with the specified precision, the one with fewer
    /// 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,p) = \ln|\Gamma(x)|+\varepsilon.
    /// $$
    /// - If $\ln|\Gamma(x)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\ln|\Gamma(x)|$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\ln|\Gamma(x)||\rfloor-p}$.
    ///
    /// See [`ComplexFloat::ln_abs_gamma_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`ComplexFloat::ln_abs_gamma_prec_round_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec` and the
    /// numbers of significant bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (y, o) = x.ln_abs_gamma_prec_ref(5);
    /// assert_eq!(y.to_string(), "-3.50");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.ln_abs_gamma_prec_ref(20);
    /// assert_eq!(y.to_string(), "-3.5167389");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn ln_abs_gamma_prec_ref(&self, prec: u64) -> (Float, Ordering) {
        ln_abs_gamma_helper(self, prec, Nearest)
    }

    /// Computes $\ln|\Gamma(x)|$, the logarithm of the absolute value of the gamma function at a
    /// [`ComplexFloat`] $x$, rounding the result with the specified rounding mode. The
    /// [`ComplexFloat`] is taken by value. An [`Ordering`] is also returned, indicating whether the
    /// rounded value is less than, equal to, or greater than the exact value. Although `NaN`s are
    /// not comparable to any [`Float`](crate::Float), whenever this function returns a `NaN` it
    /// also returns `Equal`.
    ///
    /// The precision of the output is the maximum of the precisions of the parts of the input. See
    /// [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,m) = \ln|\Gamma(x)|+\varepsilon.
    /// $$
    /// - If $\ln|\Gamma(x)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\ln|\Gamma(x)|$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |\ln|\Gamma(x)||\rfloor-p+1}$.
    /// - If $\ln|\Gamma(x)|$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\ln|\Gamma(x)||\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::ln_abs_gamma_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to specify an output precision, consider using
    /// [`ComplexFloat::ln_abs_gamma_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if `rm` is `Exact` but the result cannot be represented exactly with the maximum
    /// precision of the parts of the input.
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
    /// let (y, o) = x.clone().ln_abs_gamma_round(Floor);
    /// assert_eq!(y.to_string(), "-3.516739398");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.clone().ln_abs_gamma_round(Ceiling);
    /// assert_eq!(y.to_string(), "-3.516739368");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.ln_abs_gamma_round(Nearest);
    /// assert_eq!(y.to_string(), "-3.516739368");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn ln_abs_gamma_round(self, rm: RoundingMode) -> (Float, Ordering) {
        let prec = square_prec_of(&self);
        ln_abs_gamma_helper(&self, prec, rm)
    }

    /// Computes $\ln|\Gamma(x)|$, the logarithm of the absolute value of the gamma function at a
    /// [`ComplexFloat`] $x$, rounding the result with the specified rounding mode. The
    /// [`ComplexFloat`] is taken by reference. An [`Ordering`] is also returned, indicating whether
    /// the rounded value is less than, equal to, or greater than the exact value. Although `NaN`s
    /// are not comparable to any [`Float`](crate::Float), whenever this function returns a `NaN` it
    /// also returns `Equal`.
    ///
    /// The precision of the output is the maximum of the precisions of the parts of the input. See
    /// [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,m) = \ln|\Gamma(x)|+\varepsilon.
    /// $$
    /// - If $\ln|\Gamma(x)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\ln|\Gamma(x)|$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |\ln|\Gamma(x)||\rfloor-p+1}$.
    /// - If $\ln|\Gamma(x)|$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\ln|\Gamma(x)||\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::ln_abs_gamma_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to specify an output precision, consider using
    /// [`ComplexFloat::ln_abs_gamma_prec_round_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if `rm` is `Exact` but the result cannot be represented exactly with the maximum
    /// precision of the parts of the input.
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
    /// let (y, o) = x.ln_abs_gamma_round_ref(Floor);
    /// assert_eq!(y.to_string(), "-3.516739398");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.ln_abs_gamma_round_ref(Ceiling);
    /// assert_eq!(y.to_string(), "-3.516739368");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.ln_abs_gamma_round_ref(Nearest);
    /// assert_eq!(y.to_string(), "-3.516739368");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn ln_abs_gamma_round_ref(&self, rm: RoundingMode) -> (Float, Ordering) {
        let prec = square_prec_of(self);
        ln_abs_gamma_helper(self, prec, rm)
    }
}
