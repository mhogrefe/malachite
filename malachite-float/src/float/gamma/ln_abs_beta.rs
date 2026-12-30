// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::float::gamma::ln_beta::{
    ln_beta_float_helper, ln_beta_float_rational_helper, ln_beta_rational_float_helper,
};
use crate::{Float, emulate_float_float_to_float_fn, emulate_rational_rational_to_float_fn};
use core::cell::Cell;
use core::cmp::{Ordering, max};
use malachite_base::num::basic::floats::PrimitiveFloat;
use malachite_base::num::conversion::traits::{ExactFrom, RoundingFrom};
use malachite_base::num::gamma::traits::{LnAbsBeta, LnAbsBetaAssign};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_q::Rational;

#[inline]
fn ln_abs_beta_prec_round_helper(
    x: &Float,
    y: &Float,
    prec: u64,
    rm: RoundingMode,
) -> (Float, bool, Ordering) {
    ln_beta_float_helper(true, x, y, prec, rm)
}

#[inline]
fn ln_abs_beta_float_rational_prec_round_helper(
    x: &Float,
    y: &Rational,
    prec: u64,
    rm: RoundingMode,
) -> (Float, bool, Ordering) {
    ln_beta_float_rational_helper(true, x, y, prec, rm)
}

#[inline]
fn ln_abs_beta_rational_prec_round_helper(
    x: &Rational,
    y: &Rational,
    prec: u64,
    rm: RoundingMode,
) -> (Float, bool, Ordering) {
    ln_beta_rational_float_helper(true, x, y, prec, rm)
}

impl Float {
    /// Computes $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the beta function,
    /// of two [`Float`]s, rounding the result to the specified precision and with the specified
    /// rounding mode. Both [`Float`]s are taken by value. The sign of $\mathrm{B}(x,y)$ (`true` if
    /// it is positive) and an [`Ordering`] are also returned, the latter indicating whether the
    /// rounded value is less than, equal to, or greater than the exact value. Although `NaN`s are
    /// not comparable to any [`Float`], whenever this function returns a `NaN` it also returns
    /// `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = (\ln|\mathrm{B}(x,y)|+\varepsilon, \operatorname{sgn} \mathrm{B}(x,y)).
    /// $$
    /// - If $\ln|\mathrm{B}(x,y)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, and $m$ is not `Nearest`, then
    ///   $|\varepsilon| < 2^{\lfloor\log_2 |\ln|\mathrm{B}(x,y)||\rfloor-p+1}$.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon|
    ///   \leq 2^{\lfloor\log_2 |\ln|\mathrm{B}(x,y)||\rfloor-p}$.
    ///
    /// If the output has a precision, it is `prec`.
    ///
    /// The beta function is
    /// $$
    /// \mathrm{B}(x,y) = \frac{\Gamma(x)\Gamma(y)}{\Gamma(x+y)},
    /// $$
    /// where $\Gamma$ is the gamma function. It may be negative if $x$ or $y$ is. The `bool` is its
    /// sign: `true` if it is positive, and also where it has no sign. The logarithm is
    /// representable in many cases where the beta function itself is too large or too small. The
    /// result is rounded only once.
    ///
    /// Special cases:
    /// - $f(\text{NaN},x,p,m)=f(x,\text{NaN},p,m)=(\text{NaN},\text{true})$ and
    ///   $f(-\infty,x,p,m)=f(x,-\infty,p,m)=(\text{NaN},\text{true})$
    /// - $f(\infty,x,p,m)=f(x,\infty,p,m)=(-\infty,\text{true})$ if $x>0$, and
    ///   $(\text{NaN},\text{true})$ if $x\leq 0$
    /// - $f(0.0,x,p,m)=f(x,0.0,p,m)=(\infty,\text{true})$ and
    ///   $f(-0.0,x,p,m)=f(x,-0.0,p,m)=(\infty,\text{false})$ if $x$ is finite, nonzero, and not a
    ///   negative integer
    /// - $f(0.0,0.0,p,m)=(\infty,\text{true})$, $f(-0.0,-0.0,p,m)=(\infty,\text{false})$, and
    ///   $f(0.0,-0.0,p,m)=f(-0.0,0.0,p,m)=(\text{NaN},\text{true})$
    /// - $f(x,y,p,m)=(\text{NaN},\text{true})$ if $x$ or $y$ is a negative integer
    /// - $f(x,y,p,m)=(-\infty,\text{true})$ if $x+y$ is a nonpositive integer and neither $x$ nor
    ///   $y$ is an integer
    /// - $f(1,1,p,m)=(0.0,\text{true})$
    ///
    /// This function may overflow or underflow; this is handled as in [`Float::mul_prec_round`].
    /// Underflow is only possible if an argument has more than $2^{29}$ significant bits.
    ///
    /// The result is correctly rounded. Finding it takes the logarithm not to be a rounding
    /// boundary, which is a number with at most `prec + 1` significant bits. This is known if $x$
    /// or $y$ is an integer: then the beta function is rational, and its logarithm is 0 or
    /// irrational. Nothing suggests that it ever fails, but it has not been proven for all $x$ and
    /// $y$, and this function would not terminate if it did fail.
    ///
    /// If you know you'll be using `Nearest`, consider using [`Float::ln_abs_beta_prec`] instead.
    /// If you know that your target precision is the maximum of the precisions of the inputs,
    /// consider using [`Float::ln_abs_beta_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec, self.significant_bits(),
    /// other.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with the specified precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Float::from_str("0.75").unwrap();
    /// let y = Float::from_str("-2.3").unwrap();
    ///
    /// let (z, sign, o) = x.clone().ln_abs_beta_prec_round(y.clone(), 5, Floor);
    /// assert_eq!(z.to_string(), "-0.312");
    /// assert!(!sign);
    /// assert_eq!(o, Less);
    ///
    /// let (z, sign, o) = x.clone().ln_abs_beta_prec_round(y.clone(), 20, Ceiling);
    /// assert_eq!(z.to_string(), "-0.30204296");
    /// assert!(!sign);
    /// assert_eq!(o, Greater);
    ///
    /// let (z, sign, o) = x.ln_abs_beta_prec_round(y, 20, Nearest);
    /// assert_eq!(z.to_string(), "-0.30204344");
    /// assert!(!sign);
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_abs_beta_prec_round(
        self,
        other: Self,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, bool, Ordering) {
        ln_abs_beta_prec_round_helper(&self, &other, prec, rm)
    }

    /// Computes $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the beta function,
    /// of two [`Float`]s, rounding the result to the specified precision and with the specified
    /// rounding mode. The first [`Float`] is taken by value and the second by reference. The sign
    /// of $\mathrm{B}(x,y)$ (`true` if it is positive) and an [`Ordering`] are also returned, the
    /// latter indicating whether the rounded value is less than, equal to, or greater than the
    /// exact value. Although `NaN`s are not comparable to any [`Float`], whenever this function
    /// returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = (\ln|\mathrm{B}(x,y)|+\varepsilon, \operatorname{sgn} \mathrm{B}(x,y)).
    /// $$
    /// - If $\ln|\mathrm{B}(x,y)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, and $m$ is not `Nearest`, then
    ///   $|\varepsilon| < 2^{\lfloor\log_2 |\ln|\mathrm{B}(x,y)||\rfloor-p+1}$.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon|
    ///   \leq 2^{\lfloor\log_2 |\ln|\mathrm{B}(x,y)||\rfloor-p}$.
    ///
    /// See [`Float::ln_abs_beta_prec_round`] for the definition of the beta function, the special
    /// cases, and overflow and underflow.
    ///
    /// If you know you'll be using `Nearest`, consider using [`Float::ln_abs_beta_prec_val_ref`]
    /// instead. If you know that your target precision is the maximum of the precisions of the
    /// inputs, consider using [`Float::ln_abs_beta_round_val_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec, self.significant_bits(),
    /// other.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with the specified precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Float::from_str("0.75").unwrap();
    /// let y = Float::from_str("-2.3").unwrap();
    ///
    /// let (z, sign, o) = x.clone().ln_abs_beta_prec_round_val_ref(&y, 5, Floor);
    /// assert_eq!(z.to_string(), "-0.312");
    /// assert!(!sign);
    /// assert_eq!(o, Less);
    ///
    /// let (z, sign, o) = x.clone().ln_abs_beta_prec_round_val_ref(&y, 20, Ceiling);
    /// assert_eq!(z.to_string(), "-0.30204296");
    /// assert!(!sign);
    /// assert_eq!(o, Greater);
    ///
    /// let (z, sign, o) = x.ln_abs_beta_prec_round_val_ref(&y, 20, Nearest);
    /// assert_eq!(z.to_string(), "-0.30204344");
    /// assert!(!sign);
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn ln_abs_beta_prec_round_val_ref(
        self,
        other: &Self,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, bool, Ordering) {
        ln_abs_beta_prec_round_helper(&self, other, prec, rm)
    }

    /// Computes $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the beta function,
    /// of two [`Float`]s, rounding the result to the specified precision and with the specified
    /// rounding mode. The first [`Float`] is taken by reference and the second by value. The sign
    /// of $\mathrm{B}(x,y)$ (`true` if it is positive) and an [`Ordering`] are also returned, the
    /// latter indicating whether the rounded value is less than, equal to, or greater than the
    /// exact value. Although `NaN`s are not comparable to any [`Float`], whenever this function
    /// returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = (\ln|\mathrm{B}(x,y)|+\varepsilon, \operatorname{sgn} \mathrm{B}(x,y)).
    /// $$
    /// - If $\ln|\mathrm{B}(x,y)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, and $m$ is not `Nearest`, then
    ///   $|\varepsilon| < 2^{\lfloor\log_2 |\ln|\mathrm{B}(x,y)||\rfloor-p+1}$.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon|
    ///   \leq 2^{\lfloor\log_2 |\ln|\mathrm{B}(x,y)||\rfloor-p}$.
    ///
    /// See [`Float::ln_abs_beta_prec_round`] for the definition of the beta function, the special
    /// cases, and overflow and underflow.
    ///
    /// If you know you'll be using `Nearest`, consider using [`Float::ln_abs_beta_prec_ref_val`]
    /// instead. If you know that your target precision is the maximum of the precisions of the
    /// inputs, consider using [`Float::ln_abs_beta_round_ref_val`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec, self.significant_bits(),
    /// other.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with the specified precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Float::from_str("0.75").unwrap();
    /// let y = Float::from_str("-2.3").unwrap();
    ///
    /// let (z, sign, o) = x.ln_abs_beta_prec_round_ref_val(y.clone(), 5, Floor);
    /// assert_eq!(z.to_string(), "-0.312");
    /// assert!(!sign);
    /// assert_eq!(o, Less);
    ///
    /// let (z, sign, o) = x.ln_abs_beta_prec_round_ref_val(y.clone(), 20, Ceiling);
    /// assert_eq!(z.to_string(), "-0.30204296");
    /// assert!(!sign);
    /// assert_eq!(o, Greater);
    ///
    /// let (z, sign, o) = x.ln_abs_beta_prec_round_ref_val(y, 20, Nearest);
    /// assert_eq!(z.to_string(), "-0.30204344");
    /// assert!(!sign);
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_abs_beta_prec_round_ref_val(
        &self,
        other: Self,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, bool, Ordering) {
        ln_abs_beta_prec_round_helper(self, &other, prec, rm)
    }

    /// Computes $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the beta function,
    /// of two [`Float`]s, rounding the result to the specified precision and with the specified
    /// rounding mode. Both [`Float`]s are taken by reference. The sign of $\mathrm{B}(x,y)$ (`true`
    /// if it is positive) and an [`Ordering`] are also returned, the latter indicating whether the
    /// rounded value is less than, equal to, or greater than the exact value. Although `NaN`s are
    /// not comparable to any [`Float`], whenever this function returns a `NaN` it also returns
    /// `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = (\ln|\mathrm{B}(x,y)|+\varepsilon, \operatorname{sgn} \mathrm{B}(x,y)).
    /// $$
    /// - If $\ln|\mathrm{B}(x,y)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, and $m$ is not `Nearest`, then
    ///   $|\varepsilon| < 2^{\lfloor\log_2 |\ln|\mathrm{B}(x,y)||\rfloor-p+1}$.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon|
    ///   \leq 2^{\lfloor\log_2 |\ln|\mathrm{B}(x,y)||\rfloor-p}$.
    ///
    /// See [`Float::ln_abs_beta_prec_round`] for the definition of the beta function, the special
    /// cases, and overflow and underflow.
    ///
    /// If you know you'll be using `Nearest`, consider using [`Float::ln_abs_beta_prec_ref_ref`]
    /// instead. If you know that your target precision is the maximum of the precisions of the
    /// inputs, consider using [`Float::ln_abs_beta_round_ref_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec, self.significant_bits(),
    /// other.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with the specified precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Float::from_str("0.75").unwrap();
    /// let y = Float::from_str("-2.3").unwrap();
    ///
    /// let (z, sign, o) = x.ln_abs_beta_prec_round_ref_ref(&y, 5, Floor);
    /// assert_eq!(z.to_string(), "-0.312");
    /// assert!(!sign);
    /// assert_eq!(o, Less);
    ///
    /// let (z, sign, o) = x.ln_abs_beta_prec_round_ref_ref(&y, 20, Ceiling);
    /// assert_eq!(z.to_string(), "-0.30204296");
    /// assert!(!sign);
    /// assert_eq!(o, Greater);
    ///
    /// let (z, sign, o) = x.ln_abs_beta_prec_round_ref_ref(&y, 20, Nearest);
    /// assert_eq!(z.to_string(), "-0.30204344");
    /// assert!(!sign);
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn ln_abs_beta_prec_round_ref_ref(
        &self,
        other: &Self,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, bool, Ordering) {
        ln_abs_beta_prec_round_helper(self, other, prec, rm)
    }

    /// Replaces a [`Float`] with $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the
    /// beta function of it and another [`Float`], rounding the result to the specified precision
    /// and with the specified rounding mode. The [`Float`] on the right-hand side is taken by
    /// value. The sign of $\mathrm{B}(x,y)$ (`true` if it is positive) and an [`Ordering`] are
    /// returned, the latter indicating whether the rounded value is less than, equal to, or greater
    /// than the exact value. Although `NaN`s are not comparable to any [`Float`], whenever this
    /// function sets the [`Float`] to `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \ln|\mathrm{B}(x,y)|+\varepsilon.
    /// $$
    /// - If $\ln|\mathrm{B}(x,y)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, and $m$ is not `Nearest`, then
    ///   $|\varepsilon| < 2^{\lfloor\log_2 |\ln|\mathrm{B}(x,y)||\rfloor-p+1}$.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon|
    ///   \leq 2^{\lfloor\log_2 |\ln|\mathrm{B}(x,y)||\rfloor-p}$.
    ///
    /// See [`Float::ln_abs_beta_prec_round`] for the definition of the beta function, the special
    /// cases, and overflow and underflow.
    ///
    /// If you know you'll be using `Nearest`, consider using [`Float::ln_abs_beta_prec_assign`]
    /// instead. If you know that your target precision is the maximum of the precisions of the
    /// inputs, consider using [`Float::ln_abs_beta_round_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec, self.significant_bits(),
    /// other.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with the specified precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = Float::from_str("-2.3").unwrap();
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.ln_abs_beta_prec_round_assign(y.clone(), 5, Floor),
    ///     (false, Less)
    /// );
    /// assert_eq!(x.to_string(), "-0.312");
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.ln_abs_beta_prec_round_assign(y.clone(), 20, Ceiling),
    ///     (false, Greater)
    /// );
    /// assert_eq!(x.to_string(), "-0.30204296");
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.ln_abs_beta_prec_round_assign(y, 20, Nearest),
    ///     (false, Less)
    /// );
    /// assert_eq!(x.to_string(), "-0.30204344");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_abs_beta_prec_round_assign(
        &mut self,
        other: Self,
        prec: u64,
        rm: RoundingMode,
    ) -> (bool, Ordering) {
        let (z, sign, o) = ln_abs_beta_prec_round_helper(self, &other, prec, rm);
        *self = z;
        (sign, o)
    }

    /// Replaces a [`Float`] with $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the
    /// beta function of it and another [`Float`], rounding the result to the specified precision
    /// and with the specified rounding mode. The [`Float`] on the right-hand side is taken by
    /// reference. The sign of $\mathrm{B}(x,y)$ (`true` if it is positive) and an [`Ordering`] are
    /// returned, the latter indicating whether the rounded value is less than, equal to, or greater
    /// than the exact value. Although `NaN`s are not comparable to any [`Float`], whenever this
    /// function sets the [`Float`] to `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \ln|\mathrm{B}(x,y)|+\varepsilon.
    /// $$
    /// - If $\ln|\mathrm{B}(x,y)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, and $m$ is not `Nearest`, then
    ///   $|\varepsilon| < 2^{\lfloor\log_2 |\ln|\mathrm{B}(x,y)||\rfloor-p+1}$.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon|
    ///   \leq 2^{\lfloor\log_2 |\ln|\mathrm{B}(x,y)||\rfloor-p}$.
    ///
    /// See [`Float::ln_abs_beta_prec_round`] for the definition of the beta function, the special
    /// cases, and overflow and underflow.
    ///
    /// If you know you'll be using `Nearest`, consider using [`Float::ln_abs_beta_prec_assign_ref`]
    /// instead. If you know that your target precision is the maximum of the precisions of the
    /// inputs, consider using [`Float::ln_abs_beta_round_assign_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec, self.significant_bits(),
    /// other.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with the specified precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = Float::from_str("-2.3").unwrap();
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.ln_abs_beta_prec_round_assign_ref(&y, 5, Floor),
    ///     (false, Less)
    /// );
    /// assert_eq!(x.to_string(), "-0.312");
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.ln_abs_beta_prec_round_assign_ref(&y, 20, Ceiling),
    ///     (false, Greater)
    /// );
    /// assert_eq!(x.to_string(), "-0.30204296");
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.ln_abs_beta_prec_round_assign_ref(&y, 20, Nearest),
    ///     (false, Less)
    /// );
    /// assert_eq!(x.to_string(), "-0.30204344");
    /// ```
    #[inline]
    pub fn ln_abs_beta_prec_round_assign_ref(
        &mut self,
        other: &Self,
        prec: u64,
        rm: RoundingMode,
    ) -> (bool, Ordering) {
        let (z, sign, o) = ln_abs_beta_prec_round_helper(self, other, prec, rm);
        *self = z;
        (sign, o)
    }

    /// Computes $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the beta function,
    /// of two [`Float`]s, rounding the result to the nearest value of the specified precision. Both
    /// [`Float`]s are taken by value. The sign of $\mathrm{B}(x,y)$ (`true` if it is positive) and
    /// an [`Ordering`] are also returned, the latter indicating whether the rounded value is less
    /// than, equal to, or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`Float`], whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p) = (\ln|\mathrm{B}(x,y)|+\varepsilon, \operatorname{sgn} \mathrm{B}(x,y)).
    /// $$
    /// - If $\ln|\mathrm{B}(x,y)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\ln|\mathrm{B}(x,y)||\rfloor-p}$.
    ///
    /// See [`Float::ln_abs_beta_prec_round`] for the definition of the beta function, the special
    /// cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::ln_abs_beta_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec, self.significant_bits(),
    /// other.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::Float;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Float::from_str("0.75").unwrap();
    /// let y = Float::from_str("-2.3").unwrap();
    ///
    /// let (z, sign, o) = x.clone().ln_abs_beta_prec(y.clone(), 5);
    /// assert_eq!(z.to_string(), "-0.297");
    /// assert!(!sign);
    /// assert_eq!(o, Greater);
    ///
    /// let (z, sign, o) = x.ln_abs_beta_prec(y, 20);
    /// assert_eq!(z.to_string(), "-0.30204344");
    /// assert!(!sign);
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_abs_beta_prec(self, other: Self, prec: u64) -> (Self, bool, Ordering) {
        ln_abs_beta_prec_round_helper(&self, &other, prec, Nearest)
    }

    /// Computes $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the beta function,
    /// of two [`Float`]s, rounding the result to the nearest value of the specified precision. The
    /// first [`Float`] is taken by value and the second by reference. The sign of $\mathrm{B}(x,y)$
    /// (`true` if it is positive) and an [`Ordering`] are also returned, the latter indicating
    /// whether the rounded value is less than, equal to, or greater than the exact value. Although
    /// `NaN`s are not comparable to any [`Float`], whenever this function returns a `NaN` it also
    /// returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p) = (\ln|\mathrm{B}(x,y)|+\varepsilon, \operatorname{sgn} \mathrm{B}(x,y)).
    /// $$
    /// - If $\ln|\mathrm{B}(x,y)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\ln|\mathrm{B}(x,y)||\rfloor-p}$.
    ///
    /// See [`Float::ln_abs_beta_prec_round`] for the definition of the beta function, the special
    /// cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::ln_abs_beta_prec_round_val_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec, self.significant_bits(),
    /// other.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::Float;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Float::from_str("0.75").unwrap();
    /// let y = Float::from_str("-2.3").unwrap();
    ///
    /// let (z, sign, o) = x.clone().ln_abs_beta_prec_val_ref(&y, 5);
    /// assert_eq!(z.to_string(), "-0.297");
    /// assert!(!sign);
    /// assert_eq!(o, Greater);
    ///
    /// let (z, sign, o) = x.ln_abs_beta_prec_val_ref(&y, 20);
    /// assert_eq!(z.to_string(), "-0.30204344");
    /// assert!(!sign);
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn ln_abs_beta_prec_val_ref(self, other: &Self, prec: u64) -> (Self, bool, Ordering) {
        ln_abs_beta_prec_round_helper(&self, other, prec, Nearest)
    }

    /// Computes $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the beta function,
    /// of two [`Float`]s, rounding the result to the nearest value of the specified precision. The
    /// first [`Float`] is taken by reference and the second by value. The sign of $\mathrm{B}(x,y)$
    /// (`true` if it is positive) and an [`Ordering`] are also returned, the latter indicating
    /// whether the rounded value is less than, equal to, or greater than the exact value. Although
    /// `NaN`s are not comparable to any [`Float`], whenever this function returns a `NaN` it also
    /// returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p) = (\ln|\mathrm{B}(x,y)|+\varepsilon, \operatorname{sgn} \mathrm{B}(x,y)).
    /// $$
    /// - If $\ln|\mathrm{B}(x,y)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\ln|\mathrm{B}(x,y)||\rfloor-p}$.
    ///
    /// See [`Float::ln_abs_beta_prec_round`] for the definition of the beta function, the special
    /// cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::ln_abs_beta_prec_round_ref_val`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec, self.significant_bits(),
    /// other.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::Float;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Float::from_str("0.75").unwrap();
    /// let y = Float::from_str("-2.3").unwrap();
    ///
    /// let (z, sign, o) = x.ln_abs_beta_prec_ref_val(y.clone(), 5);
    /// assert_eq!(z.to_string(), "-0.297");
    /// assert!(!sign);
    /// assert_eq!(o, Greater);
    ///
    /// let (z, sign, o) = x.ln_abs_beta_prec_ref_val(y, 20);
    /// assert_eq!(z.to_string(), "-0.30204344");
    /// assert!(!sign);
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_abs_beta_prec_ref_val(&self, other: Self, prec: u64) -> (Self, bool, Ordering) {
        ln_abs_beta_prec_round_helper(self, &other, prec, Nearest)
    }

    /// Computes $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the beta function,
    /// of two [`Float`]s, rounding the result to the nearest value of the specified precision. Both
    /// [`Float`]s are taken by reference. The sign of $\mathrm{B}(x,y)$ (`true` if it is positive)
    /// and an [`Ordering`] are also returned, the latter indicating whether the rounded value is
    /// less than, equal to, or greater than the exact value. Although `NaN`s are not comparable to
    /// any [`Float`], whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p) = (\ln|\mathrm{B}(x,y)|+\varepsilon, \operatorname{sgn} \mathrm{B}(x,y)).
    /// $$
    /// - If $\ln|\mathrm{B}(x,y)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\ln|\mathrm{B}(x,y)||\rfloor-p}$.
    ///
    /// See [`Float::ln_abs_beta_prec_round`] for the definition of the beta function, the special
    /// cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::ln_abs_beta_prec_round_ref_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec, self.significant_bits(),
    /// other.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::Float;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Float::from_str("0.75").unwrap();
    /// let y = Float::from_str("-2.3").unwrap();
    ///
    /// let (z, sign, o) = x.ln_abs_beta_prec_ref_ref(&y, 5);
    /// assert_eq!(z.to_string(), "-0.297");
    /// assert!(!sign);
    /// assert_eq!(o, Greater);
    ///
    /// let (z, sign, o) = x.ln_abs_beta_prec_ref_ref(&y, 20);
    /// assert_eq!(z.to_string(), "-0.30204344");
    /// assert!(!sign);
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn ln_abs_beta_prec_ref_ref(&self, other: &Self, prec: u64) -> (Self, bool, Ordering) {
        ln_abs_beta_prec_round_helper(self, other, prec, Nearest)
    }

    /// Replaces a [`Float`] with $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the
    /// beta function of it and another [`Float`], rounding the result to the nearest value of the
    /// specified precision. The [`Float`] on the right-hand side is taken by value. The sign of
    /// $\mathrm{B}(x,y)$ (`true` if it is positive) and an [`Ordering`] are returned, the latter
    /// indicating whether the rounded value is less than, equal to, or greater than the exact
    /// value. Although `NaN`s are not comparable to any [`Float`], whenever this function sets the
    /// [`Float`] to `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets \ln|\mathrm{B}(x,y)|+\varepsilon.
    /// $$
    /// - If $\ln|\mathrm{B}(x,y)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\ln|\mathrm{B}(x,y)||\rfloor-p}$.
    ///
    /// See [`Float::ln_abs_beta_prec_round`] for the definition of the beta function, the special
    /// cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::ln_abs_beta_prec_round_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec, self.significant_bits(),
    /// other.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::Float;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = Float::from_str("-2.3").unwrap();
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(x.ln_abs_beta_prec_assign(y.clone(), 5), (false, Greater));
    /// assert_eq!(x.to_string(), "-0.297");
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(x.ln_abs_beta_prec_assign(y, 20), (false, Less));
    /// assert_eq!(x.to_string(), "-0.30204344");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_abs_beta_prec_assign(&mut self, other: Self, prec: u64) -> (bool, Ordering) {
        let (z, sign, o) = ln_abs_beta_prec_round_helper(self, &other, prec, Nearest);
        *self = z;
        (sign, o)
    }

    /// Replaces a [`Float`] with $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the
    /// beta function of it and another [`Float`], rounding the result to the nearest value of the
    /// specified precision. The [`Float`] on the right-hand side is taken by reference. The sign of
    /// $\mathrm{B}(x,y)$ (`true` if it is positive) and an [`Ordering`] are returned, the latter
    /// indicating whether the rounded value is less than, equal to, or greater than the exact
    /// value. Although `NaN`s are not comparable to any [`Float`], whenever this function sets the
    /// [`Float`] to `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets \ln|\mathrm{B}(x,y)|+\varepsilon.
    /// $$
    /// - If $\ln|\mathrm{B}(x,y)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\ln|\mathrm{B}(x,y)||\rfloor-p}$.
    ///
    /// See [`Float::ln_abs_beta_prec_round`] for the definition of the beta function, the special
    /// cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::ln_abs_beta_prec_round_assign_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec, self.significant_bits(),
    /// other.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::Float;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = Float::from_str("-2.3").unwrap();
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(x.ln_abs_beta_prec_assign_ref(&y, 5), (false, Greater));
    /// assert_eq!(x.to_string(), "-0.297");
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(x.ln_abs_beta_prec_assign_ref(&y, 20), (false, Less));
    /// assert_eq!(x.to_string(), "-0.30204344");
    /// ```
    #[inline]
    pub fn ln_abs_beta_prec_assign_ref(&mut self, other: &Self, prec: u64) -> (bool, Ordering) {
        let (z, sign, o) = ln_abs_beta_prec_round_helper(self, other, prec, Nearest);
        *self = z;
        (sign, o)
    }

    /// Computes $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the beta function,
    /// of two [`Float`]s, rounding the result with the specified rounding mode. Both [`Float`]s are
    /// taken by value. The sign of $\mathrm{B}(x,y)$ (`true` if it is positive) and an [`Ordering`]
    /// are also returned, the latter indicating whether the rounded value is less than, equal to,
    /// or greater than the exact value. Although `NaN`s are not comparable to any [`Float`],
    /// whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m) = (\ln|\mathrm{B}(x,y)|+\varepsilon, \operatorname{sgn} \mathrm{B}(x,y)).
    /// $$
    /// - If $\ln|\mathrm{B}(x,y)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, and $m$ is not `Nearest`, then
    ///   $|\varepsilon| < 2^{\lfloor\log_2 |\ln|\mathrm{B}(x,y)||\rfloor-p+1}$.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon|
    ///   \leq 2^{\lfloor\log_2 |\ln|\mathrm{B}(x,y)||\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the maximum of the precisions of the
    /// inputs.
    ///
    /// See [`Float::ln_abs_beta_prec_round`] for the definition of the beta function, the special
    /// cases, and overflow and underflow.
    ///
    /// If you want to specify an output precision, consider using [`Float::ln_abs_beta_prec_round`]
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(self.significant_bits(),
    /// other.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `rm` is `Exact` but the result cannot be represented exactly with the output
    /// precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Float::from_str("0.75").unwrap();
    /// let y = Float::from_str("-2.3").unwrap();
    ///
    /// let (z, sign, o) = x.clone().ln_abs_beta_round(y.clone(), Floor);
    /// assert_eq!(z.to_string(), "-0.3047");
    /// assert!(!sign);
    /// assert_eq!(o, Less);
    ///
    /// let (z, sign, o) = x.ln_abs_beta_round(y, Ceiling);
    /// assert_eq!(z.to_string(), "-0.3008");
    /// assert!(!sign);
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_abs_beta_round(self, other: Self, rm: RoundingMode) -> (Self, bool, Ordering) {
        let prec = max(self.significant_bits(), other.significant_bits());
        ln_abs_beta_prec_round_helper(&self, &other, prec, rm)
    }

    /// Computes $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the beta function,
    /// of two [`Float`]s, rounding the result with the specified rounding mode. The first [`Float`]
    /// is taken by value and the second by reference. The sign of $\mathrm{B}(x,y)$ (`true` if it
    /// is positive) and an [`Ordering`] are also returned, the latter indicating whether the
    /// rounded value is less than, equal to, or greater than the exact value. Although `NaN`s are
    /// not comparable to any [`Float`], whenever this function returns a `NaN` it also returns
    /// `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m) = (\ln|\mathrm{B}(x,y)|+\varepsilon, \operatorname{sgn} \mathrm{B}(x,y)).
    /// $$
    /// - If $\ln|\mathrm{B}(x,y)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, and $m$ is not `Nearest`, then
    ///   $|\varepsilon| < 2^{\lfloor\log_2 |\ln|\mathrm{B}(x,y)||\rfloor-p+1}$.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon|
    ///   \leq 2^{\lfloor\log_2 |\ln|\mathrm{B}(x,y)||\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the maximum of the precisions of the
    /// inputs.
    ///
    /// See [`Float::ln_abs_beta_prec_round`] for the definition of the beta function, the special
    /// cases, and overflow and underflow.
    ///
    /// If you want to specify an output precision, consider using
    /// [`Float::ln_abs_beta_prec_round_val_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(self.significant_bits(),
    /// other.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `rm` is `Exact` but the result cannot be represented exactly with the output
    /// precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Float::from_str("0.75").unwrap();
    /// let y = Float::from_str("-2.3").unwrap();
    ///
    /// let (z, sign, o) = x.clone().ln_abs_beta_round_val_ref(&y, Floor);
    /// assert_eq!(z.to_string(), "-0.3047");
    /// assert!(!sign);
    /// assert_eq!(o, Less);
    ///
    /// let (z, sign, o) = x.ln_abs_beta_round_val_ref(&y, Ceiling);
    /// assert_eq!(z.to_string(), "-0.3008");
    /// assert!(!sign);
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn ln_abs_beta_round_val_ref(
        self,
        other: &Self,
        rm: RoundingMode,
    ) -> (Self, bool, Ordering) {
        let prec = max(self.significant_bits(), other.significant_bits());
        ln_abs_beta_prec_round_helper(&self, other, prec, rm)
    }

    /// Computes $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the beta function,
    /// of two [`Float`]s, rounding the result with the specified rounding mode. The first [`Float`]
    /// is taken by reference and the second by value. The sign of $\mathrm{B}(x,y)$ (`true` if it
    /// is positive) and an [`Ordering`] are also returned, the latter indicating whether the
    /// rounded value is less than, equal to, or greater than the exact value. Although `NaN`s are
    /// not comparable to any [`Float`], whenever this function returns a `NaN` it also returns
    /// `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m) = (\ln|\mathrm{B}(x,y)|+\varepsilon, \operatorname{sgn} \mathrm{B}(x,y)).
    /// $$
    /// - If $\ln|\mathrm{B}(x,y)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, and $m$ is not `Nearest`, then
    ///   $|\varepsilon| < 2^{\lfloor\log_2 |\ln|\mathrm{B}(x,y)||\rfloor-p+1}$.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon|
    ///   \leq 2^{\lfloor\log_2 |\ln|\mathrm{B}(x,y)||\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the maximum of the precisions of the
    /// inputs.
    ///
    /// See [`Float::ln_abs_beta_prec_round`] for the definition of the beta function, the special
    /// cases, and overflow and underflow.
    ///
    /// If you want to specify an output precision, consider using
    /// [`Float::ln_abs_beta_prec_round_ref_val`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(self.significant_bits(),
    /// other.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `rm` is `Exact` but the result cannot be represented exactly with the output
    /// precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Float::from_str("0.75").unwrap();
    /// let y = Float::from_str("-2.3").unwrap();
    ///
    /// let (z, sign, o) = x.ln_abs_beta_round_ref_val(y.clone(), Floor);
    /// assert_eq!(z.to_string(), "-0.3047");
    /// assert!(!sign);
    /// assert_eq!(o, Less);
    ///
    /// let (z, sign, o) = x.ln_abs_beta_round_ref_val(y, Ceiling);
    /// assert_eq!(z.to_string(), "-0.3008");
    /// assert!(!sign);
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_abs_beta_round_ref_val(
        &self,
        other: Self,
        rm: RoundingMode,
    ) -> (Self, bool, Ordering) {
        let prec = max(self.significant_bits(), other.significant_bits());
        ln_abs_beta_prec_round_helper(self, &other, prec, rm)
    }

    /// Computes $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the beta function,
    /// of two [`Float`]s, rounding the result with the specified rounding mode. Both [`Float`]s are
    /// taken by reference. The sign of $\mathrm{B}(x,y)$ (`true` if it is positive) and an
    /// [`Ordering`] are also returned, the latter indicating whether the rounded value is less
    /// than, equal to, or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`Float`], whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m) = (\ln|\mathrm{B}(x,y)|+\varepsilon, \operatorname{sgn} \mathrm{B}(x,y)).
    /// $$
    /// - If $\ln|\mathrm{B}(x,y)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, and $m$ is not `Nearest`, then
    ///   $|\varepsilon| < 2^{\lfloor\log_2 |\ln|\mathrm{B}(x,y)||\rfloor-p+1}$.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon|
    ///   \leq 2^{\lfloor\log_2 |\ln|\mathrm{B}(x,y)||\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the maximum of the precisions of the
    /// inputs.
    ///
    /// See [`Float::ln_abs_beta_prec_round`] for the definition of the beta function, the special
    /// cases, and overflow and underflow.
    ///
    /// If you want to specify an output precision, consider using
    /// [`Float::ln_abs_beta_prec_round_ref_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(self.significant_bits(),
    /// other.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `rm` is `Exact` but the result cannot be represented exactly with the output
    /// precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Float::from_str("0.75").unwrap();
    /// let y = Float::from_str("-2.3").unwrap();
    ///
    /// let (z, sign, o) = x.ln_abs_beta_round_ref_ref(&y, Floor);
    /// assert_eq!(z.to_string(), "-0.3047");
    /// assert!(!sign);
    /// assert_eq!(o, Less);
    ///
    /// let (z, sign, o) = x.ln_abs_beta_round_ref_ref(&y, Ceiling);
    /// assert_eq!(z.to_string(), "-0.3008");
    /// assert!(!sign);
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn ln_abs_beta_round_ref_ref(
        &self,
        other: &Self,
        rm: RoundingMode,
    ) -> (Self, bool, Ordering) {
        let prec = max(self.significant_bits(), other.significant_bits());
        ln_abs_beta_prec_round_helper(self, other, prec, rm)
    }

    /// Replaces a [`Float`] with $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the
    /// beta function of it and another [`Float`], rounding the result with the specified rounding
    /// mode. The [`Float`] on the right-hand side is taken by value. The sign of $\mathrm{B}(x,y)$
    /// (`true` if it is positive) and an [`Ordering`] are returned, the latter indicating whether
    /// the rounded value is less than, equal to, or greater than the exact value. Although `NaN`s
    /// are not comparable to any [`Float`], whenever this function sets the [`Float`] to `NaN` it
    /// also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \ln|\mathrm{B}(x,y)|+\varepsilon.
    /// $$
    /// - If $\ln|\mathrm{B}(x,y)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, and $m$ is not `Nearest`, then
    ///   $|\varepsilon| < 2^{\lfloor\log_2 |\ln|\mathrm{B}(x,y)||\rfloor-p+1}$.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon|
    ///   \leq 2^{\lfloor\log_2 |\ln|\mathrm{B}(x,y)||\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the maximum of the precisions of the
    /// inputs.
    ///
    /// See [`Float::ln_abs_beta_prec_round`] for the definition of the beta function, the special
    /// cases, and overflow and underflow.
    ///
    /// If you want to specify an output precision, consider using
    /// [`Float::ln_abs_beta_prec_round_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(self.significant_bits(),
    /// other.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `rm` is `Exact` but the result cannot be represented exactly with the output
    /// precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = Float::from_str("-2.3").unwrap();
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(x.ln_abs_beta_round_assign(y.clone(), Floor), (false, Less));
    /// assert_eq!(x.to_string(), "-0.3047");
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(x.ln_abs_beta_round_assign(y, Ceiling), (false, Greater));
    /// assert_eq!(x.to_string(), "-0.3008");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_abs_beta_round_assign(&mut self, other: Self, rm: RoundingMode) -> (bool, Ordering) {
        let prec = max(self.significant_bits(), other.significant_bits());
        let (z, sign, o) = ln_abs_beta_prec_round_helper(self, &other, prec, rm);
        *self = z;
        (sign, o)
    }

    /// Replaces a [`Float`] with $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the
    /// beta function of it and another [`Float`], rounding the result with the specified rounding
    /// mode. The [`Float`] on the right-hand side is taken by reference. The sign of
    /// $\mathrm{B}(x,y)$ (`true` if it is positive) and an [`Ordering`] are returned, the latter
    /// indicating whether the rounded value is less than, equal to, or greater than the exact
    /// value. Although `NaN`s are not comparable to any [`Float`], whenever this function sets the
    /// [`Float`] to `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \ln|\mathrm{B}(x,y)|+\varepsilon.
    /// $$
    /// - If $\ln|\mathrm{B}(x,y)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, and $m$ is not `Nearest`, then
    ///   $|\varepsilon| < 2^{\lfloor\log_2 |\ln|\mathrm{B}(x,y)||\rfloor-p+1}$.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon|
    ///   \leq 2^{\lfloor\log_2 |\ln|\mathrm{B}(x,y)||\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the maximum of the precisions of the
    /// inputs.
    ///
    /// See [`Float::ln_abs_beta_prec_round`] for the definition of the beta function, the special
    /// cases, and overflow and underflow.
    ///
    /// If you want to specify an output precision, consider using
    /// [`Float::ln_abs_beta_prec_round_assign_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(self.significant_bits(),
    /// other.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `rm` is `Exact` but the result cannot be represented exactly with the output
    /// precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = Float::from_str("-2.3").unwrap();
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(x.ln_abs_beta_round_assign_ref(&y, Floor), (false, Less));
    /// assert_eq!(x.to_string(), "-0.3047");
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.ln_abs_beta_round_assign_ref(&y, Ceiling),
    ///     (false, Greater)
    /// );
    /// assert_eq!(x.to_string(), "-0.3008");
    /// ```
    #[inline]
    pub fn ln_abs_beta_round_assign_ref(
        &mut self,
        other: &Self,
        rm: RoundingMode,
    ) -> (bool, Ordering) {
        let prec = max(self.significant_bits(), other.significant_bits());
        let (z, sign, o) = ln_abs_beta_prec_round_helper(self, other, prec, rm);
        *self = z;
        (sign, o)
    }

    /// Computes $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the beta function,
    /// of two [`Rational`]s, rounding the result to the specified precision and with the specified
    /// rounding mode, and returning the result as a [`Float`]. Both [`Rational`]s are taken by
    /// value. The sign of $\mathrm{B}(x,y)$ (`true` if it is positive) and an [`Ordering`] are also
    /// returned, the latter indicating whether the rounded value is less than, equal to, or greater
    /// than the exact value. Although `NaN`s are not comparable to any [`Float`], whenever this
    /// function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = (\ln|\mathrm{B}(x,y)|+\varepsilon, \operatorname{sgn} \mathrm{B}(x,y)).
    /// $$
    /// - If $\ln|\mathrm{B}(x,y)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, and $m$ is not `Nearest`, then
    ///   $|\varepsilon| < 2^{\lfloor\log_2 |\ln|\mathrm{B}(x,y)||\rfloor-p+1}$.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon|
    ///   \leq 2^{\lfloor\log_2 |\ln|\mathrm{B}(x,y)||\rfloor-p}$.
    ///
    /// If the output has a precision, it is `prec`.
    ///
    /// The beta function is
    /// $$
    /// \mathrm{B}(x,y) = \frac{\Gamma(x)\Gamma(y)}{\Gamma(x+y)},
    /// $$
    /// where $\Gamma$ is the gamma function. It may be negative if $x$ or $y$ is. The `bool` is its
    /// sign: `true` if it is positive, and also where it has no sign. The logarithm is
    /// representable in many cases where the beta function itself is too large or too small. The
    /// result is rounded only once.
    ///
    /// Special cases:
    /// - $f(0,x,p,m)=f(x,0,p,m)=(\infty,\text{true})$ if $x$ is not a negative integer
    /// - $f(x,y,p,m)=(\text{NaN},\text{true})$ if $x$ or $y$ is a negative integer
    /// - $f(x,y,p,m)=(-\infty,\text{true})$ if $x+y$ is a nonpositive integer and neither $x$ nor
    ///   $y$ is an integer
    /// - $f(1,1,p,m)=(0.0,\text{true})$
    ///
    /// This function may overflow or underflow; this is handled as in [`Float::mul_prec_round`].
    /// Underflow is only possible if an argument has more than $2^{29}$ significant bits.
    ///
    /// The result is correctly rounded. Finding it takes the logarithm not to be a rounding
    /// boundary, which is a number with at most `prec + 1` significant bits. This is known if $x$
    /// or $y$ is an integer: then the beta function is rational, and its logarithm is 0 or
    /// irrational. Nothing suggests that it ever fails, but it has not been proven for all $x$ and
    /// $y$, and this function would not terminate if it did fail.
    ///
    /// If you know you'll be using `Nearest`, consider using [`Float::ln_abs_beta_rational_prec`]
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec, x.significant_bits(),
    /// y.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with the specified precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("2/3").unwrap();
    /// let y = Rational::from_str("-7/5").unwrap();
    ///
    /// let (z, sign, o) = Float::ln_abs_beta_rational_prec_round(x.clone(), y.clone(), 5, Floor);
    /// assert_eq!(z.to_string(), "-0.250");
    /// assert!(!sign);
    /// assert_eq!(o, Less);
    ///
    /// let (z, sign, o) =
    ///     Float::ln_abs_beta_rational_prec_round(x.clone(), y.clone(), 20, Ceiling);
    /// assert_eq!(z.to_string(), "-0.24881053");
    /// assert!(!sign);
    /// assert_eq!(o, Greater);
    ///
    /// let (z, sign, o) = Float::ln_abs_beta_rational_prec_round(x, y, 20, Nearest);
    /// assert_eq!(z.to_string(), "-0.24881077");
    /// assert!(!sign);
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_abs_beta_rational_prec_round(
        x: Rational,
        y: Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, bool, Ordering) {
        ln_abs_beta_rational_prec_round_helper(&x, &y, prec, rm)
    }

    /// Computes $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the beta function,
    /// of two [`Rational`]s, rounding the result to the specified precision and with the specified
    /// rounding mode, and returning the result as a [`Float`]. The first [`Rational`] is taken by
    /// value and the second by reference. The sign of $\mathrm{B}(x,y)$ (`true` if it is positive)
    /// and an [`Ordering`] are also returned, the latter indicating whether the rounded value is
    /// less than, equal to, or greater than the exact value. Although `NaN`s are not comparable to
    /// any [`Float`], whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = (\ln|\mathrm{B}(x,y)|+\varepsilon, \operatorname{sgn} \mathrm{B}(x,y)).
    /// $$
    /// - If $\ln|\mathrm{B}(x,y)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, and $m$ is not `Nearest`, then
    ///   $|\varepsilon| < 2^{\lfloor\log_2 |\ln|\mathrm{B}(x,y)||\rfloor-p+1}$.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon|
    ///   \leq 2^{\lfloor\log_2 |\ln|\mathrm{B}(x,y)||\rfloor-p}$.
    ///
    /// See [`Float::ln_abs_beta_rational_prec_round`] for the definition of the beta function, the
    /// special cases, and overflow and underflow.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`Float::ln_abs_beta_rational_prec_val_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec, x.significant_bits(),
    /// y.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with the specified precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("2/3").unwrap();
    /// let y = Rational::from_str("-7/5").unwrap();
    ///
    /// let (z, sign, o) = Float::ln_abs_beta_rational_prec_round_val_ref(x.clone(), &y, 5, Floor);
    /// assert_eq!(z.to_string(), "-0.250");
    /// assert!(!sign);
    /// assert_eq!(o, Less);
    ///
    /// let (z, sign, o) =
    ///     Float::ln_abs_beta_rational_prec_round_val_ref(x.clone(), &y, 20, Ceiling);
    /// assert_eq!(z.to_string(), "-0.24881053");
    /// assert!(!sign);
    /// assert_eq!(o, Greater);
    ///
    /// let (z, sign, o) = Float::ln_abs_beta_rational_prec_round_val_ref(x, &y, 20, Nearest);
    /// assert_eq!(z.to_string(), "-0.24881077");
    /// assert!(!sign);
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_abs_beta_rational_prec_round_val_ref(
        x: Rational,
        y: &Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, bool, Ordering) {
        ln_abs_beta_rational_prec_round_helper(&x, y, prec, rm)
    }

    /// Computes $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the beta function,
    /// of two [`Rational`]s, rounding the result to the specified precision and with the specified
    /// rounding mode, and returning the result as a [`Float`]. The first [`Rational`] is taken by
    /// reference and the second by value. The sign of $\mathrm{B}(x,y)$ (`true` if it is positive)
    /// and an [`Ordering`] are also returned, the latter indicating whether the rounded value is
    /// less than, equal to, or greater than the exact value. Although `NaN`s are not comparable to
    /// any [`Float`], whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = (\ln|\mathrm{B}(x,y)|+\varepsilon, \operatorname{sgn} \mathrm{B}(x,y)).
    /// $$
    /// - If $\ln|\mathrm{B}(x,y)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, and $m$ is not `Nearest`, then
    ///   $|\varepsilon| < 2^{\lfloor\log_2 |\ln|\mathrm{B}(x,y)||\rfloor-p+1}$.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon|
    ///   \leq 2^{\lfloor\log_2 |\ln|\mathrm{B}(x,y)||\rfloor-p}$.
    ///
    /// See [`Float::ln_abs_beta_rational_prec_round`] for the definition of the beta function, the
    /// special cases, and overflow and underflow.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`Float::ln_abs_beta_rational_prec_ref_val`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec, x.significant_bits(),
    /// y.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with the specified precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("2/3").unwrap();
    /// let y = Rational::from_str("-7/5").unwrap();
    ///
    /// let (z, sign, o) = Float::ln_abs_beta_rational_prec_round_ref_val(&x, y.clone(), 5, Floor);
    /// assert_eq!(z.to_string(), "-0.250");
    /// assert!(!sign);
    /// assert_eq!(o, Less);
    ///
    /// let (z, sign, o) =
    ///     Float::ln_abs_beta_rational_prec_round_ref_val(&x, y.clone(), 20, Ceiling);
    /// assert_eq!(z.to_string(), "-0.24881053");
    /// assert!(!sign);
    /// assert_eq!(o, Greater);
    ///
    /// let (z, sign, o) = Float::ln_abs_beta_rational_prec_round_ref_val(&x, y, 20, Nearest);
    /// assert_eq!(z.to_string(), "-0.24881077");
    /// assert!(!sign);
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_abs_beta_rational_prec_round_ref_val(
        x: &Rational,
        y: Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, bool, Ordering) {
        ln_abs_beta_rational_prec_round_helper(x, &y, prec, rm)
    }

    /// Computes $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the beta function,
    /// of two [`Rational`]s, rounding the result to the specified precision and with the specified
    /// rounding mode, and returning the result as a [`Float`]. Both [`Rational`]s are taken by
    /// reference. The sign of $\mathrm{B}(x,y)$ (`true` if it is positive) and an [`Ordering`] are
    /// also returned, the latter indicating whether the rounded value is less than, equal to, or
    /// greater than the exact value. Although `NaN`s are not comparable to any [`Float`], whenever
    /// this function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = (\ln|\mathrm{B}(x,y)|+\varepsilon, \operatorname{sgn} \mathrm{B}(x,y)).
    /// $$
    /// - If $\ln|\mathrm{B}(x,y)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, and $m$ is not `Nearest`, then
    ///   $|\varepsilon| < 2^{\lfloor\log_2 |\ln|\mathrm{B}(x,y)||\rfloor-p+1}$.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon|
    ///   \leq 2^{\lfloor\log_2 |\ln|\mathrm{B}(x,y)||\rfloor-p}$.
    ///
    /// See [`Float::ln_abs_beta_rational_prec_round`] for the definition of the beta function, the
    /// special cases, and overflow and underflow.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`Float::ln_abs_beta_rational_prec_ref_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec, x.significant_bits(),
    /// y.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with the specified precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("2/3").unwrap();
    /// let y = Rational::from_str("-7/5").unwrap();
    ///
    /// let (z, sign, o) = Float::ln_abs_beta_rational_prec_round_ref_ref(&x, &y, 5, Floor);
    /// assert_eq!(z.to_string(), "-0.250");
    /// assert!(!sign);
    /// assert_eq!(o, Less);
    ///
    /// let (z, sign, o) = Float::ln_abs_beta_rational_prec_round_ref_ref(&x, &y, 20, Ceiling);
    /// assert_eq!(z.to_string(), "-0.24881053");
    /// assert!(!sign);
    /// assert_eq!(o, Greater);
    ///
    /// let (z, sign, o) = Float::ln_abs_beta_rational_prec_round_ref_ref(&x, &y, 20, Nearest);
    /// assert_eq!(z.to_string(), "-0.24881077");
    /// assert!(!sign);
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn ln_abs_beta_rational_prec_round_ref_ref(
        x: &Rational,
        y: &Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, bool, Ordering) {
        ln_abs_beta_rational_prec_round_helper(x, y, prec, rm)
    }

    /// Computes $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the beta function,
    /// of two [`Rational`]s, rounding the result to the nearest value of the specified precision,
    /// and returning the result as a [`Float`]. Both [`Rational`]s are taken by value. The sign of
    /// $\mathrm{B}(x,y)$ (`true` if it is positive) and an [`Ordering`] are also returned, the
    /// latter indicating whether the rounded value is less than, equal to, or greater than the
    /// exact value. Although `NaN`s are not comparable to any [`Float`], whenever this function
    /// returns a `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p) = (\ln|\mathrm{B}(x,y)|+\varepsilon, \operatorname{sgn} \mathrm{B}(x,y)).
    /// $$
    /// - If $\ln|\mathrm{B}(x,y)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\ln|\mathrm{B}(x,y)||\rfloor-p}$.
    ///
    /// See [`Float::ln_abs_beta_rational_prec_round`] for the definition of the beta function, the
    /// special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::ln_abs_beta_rational_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec, x.significant_bits(),
    /// y.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::Float;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("2/3").unwrap();
    /// let y = Rational::from_str("-7/5").unwrap();
    ///
    /// let (z, sign, o) = Float::ln_abs_beta_rational_prec(x.clone(), y.clone(), 5);
    /// assert_eq!(z.to_string(), "-0.250");
    /// assert!(!sign);
    /// assert_eq!(o, Less);
    ///
    /// let (z, sign, o) = Float::ln_abs_beta_rational_prec(x, y, 20);
    /// assert_eq!(z.to_string(), "-0.24881077");
    /// assert!(!sign);
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_abs_beta_rational_prec(
        x: Rational,
        y: Rational,
        prec: u64,
    ) -> (Self, bool, Ordering) {
        ln_abs_beta_rational_prec_round_helper(&x, &y, prec, Nearest)
    }

    /// Computes $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the beta function,
    /// of two [`Rational`]s, rounding the result to the nearest value of the specified precision,
    /// and returning the result as a [`Float`]. The first [`Rational`] is taken by value and the
    /// second by reference. The sign of $\mathrm{B}(x,y)$ (`true` if it is positive) and an
    /// [`Ordering`] are also returned, the latter indicating whether the rounded value is less
    /// than, equal to, or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`Float`], whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p) = (\ln|\mathrm{B}(x,y)|+\varepsilon, \operatorname{sgn} \mathrm{B}(x,y)).
    /// $$
    /// - If $\ln|\mathrm{B}(x,y)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\ln|\mathrm{B}(x,y)||\rfloor-p}$.
    ///
    /// See [`Float::ln_abs_beta_rational_prec_round`] for the definition of the beta function, the
    /// special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::ln_abs_beta_rational_prec_round_val_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec, x.significant_bits(),
    /// y.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::Float;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("2/3").unwrap();
    /// let y = Rational::from_str("-7/5").unwrap();
    ///
    /// let (z, sign, o) = Float::ln_abs_beta_rational_prec_val_ref(x.clone(), &y, 5);
    /// assert_eq!(z.to_string(), "-0.250");
    /// assert!(!sign);
    /// assert_eq!(o, Less);
    ///
    /// let (z, sign, o) = Float::ln_abs_beta_rational_prec_val_ref(x, &y, 20);
    /// assert_eq!(z.to_string(), "-0.24881077");
    /// assert!(!sign);
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_abs_beta_rational_prec_val_ref(
        x: Rational,
        y: &Rational,
        prec: u64,
    ) -> (Self, bool, Ordering) {
        ln_abs_beta_rational_prec_round_helper(&x, y, prec, Nearest)
    }

    /// Computes $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the beta function,
    /// of two [`Rational`]s, rounding the result to the nearest value of the specified precision,
    /// and returning the result as a [`Float`]. The first [`Rational`] is taken by reference and
    /// the second by value. The sign of $\mathrm{B}(x,y)$ (`true` if it is positive) and an
    /// [`Ordering`] are also returned, the latter indicating whether the rounded value is less
    /// than, equal to, or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`Float`], whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p) = (\ln|\mathrm{B}(x,y)|+\varepsilon, \operatorname{sgn} \mathrm{B}(x,y)).
    /// $$
    /// - If $\ln|\mathrm{B}(x,y)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\ln|\mathrm{B}(x,y)||\rfloor-p}$.
    ///
    /// See [`Float::ln_abs_beta_rational_prec_round`] for the definition of the beta function, the
    /// special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::ln_abs_beta_rational_prec_round_ref_val`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec, x.significant_bits(),
    /// y.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::Float;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("2/3").unwrap();
    /// let y = Rational::from_str("-7/5").unwrap();
    ///
    /// let (z, sign, o) = Float::ln_abs_beta_rational_prec_ref_val(&x, y.clone(), 5);
    /// assert_eq!(z.to_string(), "-0.250");
    /// assert!(!sign);
    /// assert_eq!(o, Less);
    ///
    /// let (z, sign, o) = Float::ln_abs_beta_rational_prec_ref_val(&x, y, 20);
    /// assert_eq!(z.to_string(), "-0.24881077");
    /// assert!(!sign);
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_abs_beta_rational_prec_ref_val(
        x: &Rational,
        y: Rational,
        prec: u64,
    ) -> (Self, bool, Ordering) {
        ln_abs_beta_rational_prec_round_helper(x, &y, prec, Nearest)
    }

    /// Computes $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the beta function,
    /// of two [`Rational`]s, rounding the result to the nearest value of the specified precision,
    /// and returning the result as a [`Float`]. Both [`Rational`]s are taken by reference. The sign
    /// of $\mathrm{B}(x,y)$ (`true` if it is positive) and an [`Ordering`] are also returned, the
    /// latter indicating whether the rounded value is less than, equal to, or greater than the
    /// exact value. Although `NaN`s are not comparable to any [`Float`], whenever this function
    /// returns a `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p) = (\ln|\mathrm{B}(x,y)|+\varepsilon, \operatorname{sgn} \mathrm{B}(x,y)).
    /// $$
    /// - If $\ln|\mathrm{B}(x,y)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\ln|\mathrm{B}(x,y)||\rfloor-p}$.
    ///
    /// See [`Float::ln_abs_beta_rational_prec_round`] for the definition of the beta function, the
    /// special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::ln_abs_beta_rational_prec_round_ref_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec, x.significant_bits(),
    /// y.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::Float;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("2/3").unwrap();
    /// let y = Rational::from_str("-7/5").unwrap();
    ///
    /// let (z, sign, o) = Float::ln_abs_beta_rational_prec_ref_ref(&x, &y, 5);
    /// assert_eq!(z.to_string(), "-0.250");
    /// assert!(!sign);
    /// assert_eq!(o, Less);
    ///
    /// let (z, sign, o) = Float::ln_abs_beta_rational_prec_ref_ref(&x, &y, 20);
    /// assert_eq!(z.to_string(), "-0.24881077");
    /// assert!(!sign);
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn ln_abs_beta_rational_prec_ref_ref(
        x: &Rational,
        y: &Rational,
        prec: u64,
    ) -> (Self, bool, Ordering) {
        ln_abs_beta_rational_prec_round_helper(x, y, prec, Nearest)
    }

    /// Computes $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the beta function,
    /// of a [`Float`] and a [`Rational`], rounding the result to the specified precision and with
    /// the specified rounding mode. Both the [`Float`] and the [`Rational`] are taken by value. The
    /// sign of $\mathrm{B}(x,y)$ (`true` if it is positive) and an [`Ordering`] are also returned,
    /// the latter indicating whether the rounded value is less than, equal to, or greater than the
    /// exact value. Although `NaN`s are not comparable to any [`Float`], whenever this function
    /// returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = (\ln|\mathrm{B}(x,y)|+\varepsilon, \operatorname{sgn} \mathrm{B}(x,y)).
    /// $$
    /// - If $\ln|\mathrm{B}(x,y)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, and $m$ is not `Nearest`, then
    ///   $|\varepsilon| < 2^{\lfloor\log_2 |\ln|\mathrm{B}(x,y)||\rfloor-p+1}$.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon|
    ///   \leq 2^{\lfloor\log_2 |\ln|\mathrm{B}(x,y)||\rfloor-p}$.
    ///
    /// If the output has a precision, it is `prec`.
    ///
    /// The beta function is
    /// $$
    /// \mathrm{B}(x,y) = \frac{\Gamma(x)\Gamma(y)}{\Gamma(x+y)},
    /// $$
    /// where $\Gamma$ is the gamma function. It may be negative if $x$ or $y$ is. The `bool` is its
    /// sign: `true` if it is positive, and also where it has no sign. The logarithm is
    /// representable in many cases where the beta function itself is too large or too small. The
    /// result is rounded only once.
    ///
    /// Special cases:
    /// - $f(\text{NaN},x,p,m)=f(-\infty,x,p,m)=(\text{NaN},\text{true})$
    /// - $f(\infty,x,p,m)=(-\infty,\text{true})$ if $x>0$, and $(\text{NaN},\text{true})$ if $x\leq
    ///   0$
    /// - $f(0.0,x,p,m)=(\infty,\text{true})$ and $f(-0.0,x,p,m)=(\infty,\text{false})$ if $x$ is
    ///   nonzero and not a negative integer
    /// - $f(x,0,p,m)=(\infty,\text{true})$ if $x$ is finite, nonzero, and not a negative integer
    /// - $f(0.0,0,p,m)=(\infty,\text{true})$ and $f(-0.0,0,p,m)=(\text{NaN},\text{true})$
    /// - $f(x,y,p,m)=(\text{NaN},\text{true})$ if $x$ or $y$ is a negative integer
    /// - $f(x,y,p,m)=(-\infty,\text{true})$ if $x+y$ is a nonpositive integer and neither $x$ nor
    ///   $y$ is an integer
    /// - $f(1,1,p,m)=(0.0,\text{true})$
    ///
    /// This function may overflow or underflow; this is handled as in [`Float::mul_prec_round`].
    /// Underflow is only possible if an argument has more than $2^{29}$ significant bits.
    ///
    /// The result is correctly rounded. Finding it takes the logarithm not to be a rounding
    /// boundary, which is a number with at most `prec + 1` significant bits. This is known if $x$
    /// or $y$ is an integer: then the beta function is rational, and its logarithm is 0 or
    /// irrational. Nothing suggests that it ever fails, but it has not been proven for all $x$ and
    /// $y$, and this function would not terminate if it did fail.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`Float::ln_abs_beta_float_rational_prec`] instead. If you know that your target precision
    /// is the precision of the [`Float`], consider using
    /// [`Float::ln_abs_beta_float_rational_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec, self.significant_bits(),
    /// other.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with the specified precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Float::from_str("0.75").unwrap();
    /// let y = Rational::from_str("-7/3").unwrap();
    ///
    /// let (z, sign, o) = x
    ///     .clone()
    ///     .ln_abs_beta_float_rational_prec_round(y.clone(), 5, Floor);
    /// assert_eq!(z.to_string(), "-0.375");
    /// assert!(!sign);
    /// assert_eq!(o, Less);
    ///
    /// let (z, sign, o) = x
    ///     .clone()
    ///     .ln_abs_beta_float_rational_prec_round(y.clone(), 20, Ceiling);
    /// assert_eq!(z.to_string(), "-0.36437464");
    /// assert!(!sign);
    /// assert_eq!(o, Greater);
    ///
    /// let (z, sign, o) = x.ln_abs_beta_float_rational_prec_round(y, 20, Nearest);
    /// assert_eq!(z.to_string(), "-0.36437511");
    /// assert!(!sign);
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_abs_beta_float_rational_prec_round(
        self,
        other: Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, bool, Ordering) {
        ln_abs_beta_float_rational_prec_round_helper(&self, &other, prec, rm)
    }

    /// Computes $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the beta function,
    /// of a [`Float`] and a [`Rational`], rounding the result to the specified precision and with
    /// the specified rounding mode. The [`Float`] is taken by value and the [`Rational`] by
    /// reference. The sign of $\mathrm{B}(x,y)$ (`true` if it is positive) and an [`Ordering`] are
    /// also returned, the latter indicating whether the rounded value is less than, equal to, or
    /// greater than the exact value. Although `NaN`s are not comparable to any [`Float`], whenever
    /// this function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = (\ln|\mathrm{B}(x,y)|+\varepsilon, \operatorname{sgn} \mathrm{B}(x,y)).
    /// $$
    /// - If $\ln|\mathrm{B}(x,y)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, and $m$ is not `Nearest`, then
    ///   $|\varepsilon| < 2^{\lfloor\log_2 |\ln|\mathrm{B}(x,y)||\rfloor-p+1}$.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon|
    ///   \leq 2^{\lfloor\log_2 |\ln|\mathrm{B}(x,y)||\rfloor-p}$.
    ///
    /// See [`Float::ln_abs_beta_float_rational_prec_round`] for the definition of the beta
    /// function, the special cases, and overflow and underflow.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`Float::ln_abs_beta_float_rational_prec_val_ref`] instead. If you know that your target
    /// precision is the precision of the [`Float`], consider using
    /// [`Float::ln_abs_beta_float_rational_round_val_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec, self.significant_bits(),
    /// other.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with the specified precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Float::from_str("0.75").unwrap();
    /// let y = Rational::from_str("-7/3").unwrap();
    ///
    /// let (z, sign, o) = x
    ///     .clone()
    ///     .ln_abs_beta_float_rational_prec_round_val_ref(&y, 5, Floor);
    /// assert_eq!(z.to_string(), "-0.375");
    /// assert!(!sign);
    /// assert_eq!(o, Less);
    ///
    /// let (z, sign, o) = x
    ///     .clone()
    ///     .ln_abs_beta_float_rational_prec_round_val_ref(&y, 20, Ceiling);
    /// assert_eq!(z.to_string(), "-0.36437464");
    /// assert!(!sign);
    /// assert_eq!(o, Greater);
    ///
    /// let (z, sign, o) = x.ln_abs_beta_float_rational_prec_round_val_ref(&y, 20, Nearest);
    /// assert_eq!(z.to_string(), "-0.36437511");
    /// assert!(!sign);
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn ln_abs_beta_float_rational_prec_round_val_ref(
        self,
        other: &Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, bool, Ordering) {
        ln_abs_beta_float_rational_prec_round_helper(&self, other, prec, rm)
    }

    /// Computes $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the beta function,
    /// of a [`Float`] and a [`Rational`], rounding the result to the specified precision and with
    /// the specified rounding mode. The [`Float`] is taken by reference and the [`Rational`] by
    /// value. The sign of $\mathrm{B}(x,y)$ (`true` if it is positive) and an [`Ordering`] are also
    /// returned, the latter indicating whether the rounded value is less than, equal to, or greater
    /// than the exact value. Although `NaN`s are not comparable to any [`Float`], whenever this
    /// function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = (\ln|\mathrm{B}(x,y)|+\varepsilon, \operatorname{sgn} \mathrm{B}(x,y)).
    /// $$
    /// - If $\ln|\mathrm{B}(x,y)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, and $m$ is not `Nearest`, then
    ///   $|\varepsilon| < 2^{\lfloor\log_2 |\ln|\mathrm{B}(x,y)||\rfloor-p+1}$.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon|
    ///   \leq 2^{\lfloor\log_2 |\ln|\mathrm{B}(x,y)||\rfloor-p}$.
    ///
    /// See [`Float::ln_abs_beta_float_rational_prec_round`] for the definition of the beta
    /// function, the special cases, and overflow and underflow.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`Float::ln_abs_beta_float_rational_prec_ref_val`] instead. If you know that your target
    /// precision is the precision of the [`Float`], consider using
    /// [`Float::ln_abs_beta_float_rational_round_ref_val`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec, self.significant_bits(),
    /// other.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with the specified precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Float::from_str("0.75").unwrap();
    /// let y = Rational::from_str("-7/3").unwrap();
    ///
    /// let (z, sign, o) = x.ln_abs_beta_float_rational_prec_round_ref_val(y.clone(), 5, Floor);
    /// assert_eq!(z.to_string(), "-0.375");
    /// assert!(!sign);
    /// assert_eq!(o, Less);
    ///
    /// let (z, sign, o) = x.ln_abs_beta_float_rational_prec_round_ref_val(y.clone(), 20, Ceiling);
    /// assert_eq!(z.to_string(), "-0.36437464");
    /// assert!(!sign);
    /// assert_eq!(o, Greater);
    ///
    /// let (z, sign, o) = x.ln_abs_beta_float_rational_prec_round_ref_val(y, 20, Nearest);
    /// assert_eq!(z.to_string(), "-0.36437511");
    /// assert!(!sign);
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_abs_beta_float_rational_prec_round_ref_val(
        &self,
        other: Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, bool, Ordering) {
        ln_abs_beta_float_rational_prec_round_helper(self, &other, prec, rm)
    }

    /// Computes $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the beta function,
    /// of a [`Float`] and a [`Rational`], rounding the result to the specified precision and with
    /// the specified rounding mode. Both the [`Float`] and the [`Rational`] are taken by reference.
    /// The sign of $\mathrm{B}(x,y)$ (`true` if it is positive) and an [`Ordering`] are also
    /// returned, the latter indicating whether the rounded value is less than, equal to, or greater
    /// than the exact value. Although `NaN`s are not comparable to any [`Float`], whenever this
    /// function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = (\ln|\mathrm{B}(x,y)|+\varepsilon, \operatorname{sgn} \mathrm{B}(x,y)).
    /// $$
    /// - If $\ln|\mathrm{B}(x,y)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, and $m$ is not `Nearest`, then
    ///   $|\varepsilon| < 2^{\lfloor\log_2 |\ln|\mathrm{B}(x,y)||\rfloor-p+1}$.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon|
    ///   \leq 2^{\lfloor\log_2 |\ln|\mathrm{B}(x,y)||\rfloor-p}$.
    ///
    /// See [`Float::ln_abs_beta_float_rational_prec_round`] for the definition of the beta
    /// function, the special cases, and overflow and underflow.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`Float::ln_abs_beta_float_rational_prec_ref_ref`] instead. If you know that your target
    /// precision is the precision of the [`Float`], consider using
    /// [`Float::ln_abs_beta_float_rational_round_ref_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec, self.significant_bits(),
    /// other.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with the specified precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Float::from_str("0.75").unwrap();
    /// let y = Rational::from_str("-7/3").unwrap();
    ///
    /// let (z, sign, o) = x.ln_abs_beta_float_rational_prec_round_ref_ref(&y, 5, Floor);
    /// assert_eq!(z.to_string(), "-0.375");
    /// assert!(!sign);
    /// assert_eq!(o, Less);
    ///
    /// let (z, sign, o) = x.ln_abs_beta_float_rational_prec_round_ref_ref(&y, 20, Ceiling);
    /// assert_eq!(z.to_string(), "-0.36437464");
    /// assert!(!sign);
    /// assert_eq!(o, Greater);
    ///
    /// let (z, sign, o) = x.ln_abs_beta_float_rational_prec_round_ref_ref(&y, 20, Nearest);
    /// assert_eq!(z.to_string(), "-0.36437511");
    /// assert!(!sign);
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn ln_abs_beta_float_rational_prec_round_ref_ref(
        &self,
        other: &Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, bool, Ordering) {
        ln_abs_beta_float_rational_prec_round_helper(self, other, prec, rm)
    }

    /// Replaces a [`Float`] with $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the
    /// beta function of it and a [`Rational`], rounding the result to the specified precision and
    /// with the specified rounding mode. The [`Rational`] is taken by value. The sign of
    /// $\mathrm{B}(x,y)$ (`true` if it is positive) and an [`Ordering`] are returned, the latter
    /// indicating whether the rounded value is less than, equal to, or greater than the exact
    /// value. Although `NaN`s are not comparable to any [`Float`], whenever this function sets the
    /// [`Float`] to `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \ln|\mathrm{B}(x,y)|+\varepsilon.
    /// $$
    /// - If $\ln|\mathrm{B}(x,y)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, and $m$ is not `Nearest`, then
    ///   $|\varepsilon| < 2^{\lfloor\log_2 |\ln|\mathrm{B}(x,y)||\rfloor-p+1}$.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon|
    ///   \leq 2^{\lfloor\log_2 |\ln|\mathrm{B}(x,y)||\rfloor-p}$.
    ///
    /// See [`Float::ln_abs_beta_float_rational_prec_round`] for the definition of the beta
    /// function, the special cases, and overflow and underflow.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`Float::ln_abs_beta_float_rational_prec_assign`] instead. If you know that your target
    /// precision is the precision of the [`Float`], consider using
    /// [`Float::ln_abs_beta_float_rational_round_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec, self.significant_bits(),
    /// other.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with the specified precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = Rational::from_str("-7/3").unwrap();
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.ln_abs_beta_float_rational_prec_round_assign(y.clone(), 5, Floor),
    ///     (false, Less)
    /// );
    /// assert_eq!(x.to_string(), "-0.375");
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.ln_abs_beta_float_rational_prec_round_assign(y.clone(), 20, Ceiling),
    ///     (false, Greater)
    /// );
    /// assert_eq!(x.to_string(), "-0.36437464");
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.ln_abs_beta_float_rational_prec_round_assign(y, 20, Nearest),
    ///     (false, Less)
    /// );
    /// assert_eq!(x.to_string(), "-0.36437511");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_abs_beta_float_rational_prec_round_assign(
        &mut self,
        other: Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (bool, Ordering) {
        let (z, sign, o) = ln_abs_beta_float_rational_prec_round_helper(self, &other, prec, rm);
        *self = z;
        (sign, o)
    }

    /// Replaces a [`Float`] with $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the
    /// beta function of it and a [`Rational`], rounding the result to the specified precision and
    /// with the specified rounding mode. The [`Rational`] is taken by reference. The sign of
    /// $\mathrm{B}(x,y)$ (`true` if it is positive) and an [`Ordering`] are returned, the latter
    /// indicating whether the rounded value is less than, equal to, or greater than the exact
    /// value. Although `NaN`s are not comparable to any [`Float`], whenever this function sets the
    /// [`Float`] to `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \ln|\mathrm{B}(x,y)|+\varepsilon.
    /// $$
    /// - If $\ln|\mathrm{B}(x,y)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, and $m$ is not `Nearest`, then
    ///   $|\varepsilon| < 2^{\lfloor\log_2 |\ln|\mathrm{B}(x,y)||\rfloor-p+1}$.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon|
    ///   \leq 2^{\lfloor\log_2 |\ln|\mathrm{B}(x,y)||\rfloor-p}$.
    ///
    /// See [`Float::ln_abs_beta_float_rational_prec_round`] for the definition of the beta
    /// function, the special cases, and overflow and underflow.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`Float::ln_abs_beta_float_rational_prec_assign_ref`] instead. If you know that your target
    /// precision is the precision of the [`Float`], consider using
    /// [`Float::ln_abs_beta_float_rational_round_assign_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec, self.significant_bits(),
    /// other.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with the specified precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = Rational::from_str("-7/3").unwrap();
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.ln_abs_beta_float_rational_prec_round_assign_ref(&y, 5, Floor),
    ///     (false, Less)
    /// );
    /// assert_eq!(x.to_string(), "-0.375");
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.ln_abs_beta_float_rational_prec_round_assign_ref(&y, 20, Ceiling),
    ///     (false, Greater)
    /// );
    /// assert_eq!(x.to_string(), "-0.36437464");
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.ln_abs_beta_float_rational_prec_round_assign_ref(&y, 20, Nearest),
    ///     (false, Less)
    /// );
    /// assert_eq!(x.to_string(), "-0.36437511");
    /// ```
    #[inline]
    pub fn ln_abs_beta_float_rational_prec_round_assign_ref(
        &mut self,
        other: &Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (bool, Ordering) {
        let (z, sign, o) = ln_abs_beta_float_rational_prec_round_helper(self, other, prec, rm);
        *self = z;
        (sign, o)
    }

    /// Computes $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the beta function,
    /// of a [`Float`] and a [`Rational`], rounding the result to the nearest value of the specified
    /// precision. Both the [`Float`] and the [`Rational`] are taken by value. The sign of
    /// $\mathrm{B}(x,y)$ (`true` if it is positive) and an [`Ordering`] are also returned, the
    /// latter indicating whether the rounded value is less than, equal to, or greater than the
    /// exact value. Although `NaN`s are not comparable to any [`Float`], whenever this function
    /// returns a `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p) = (\ln|\mathrm{B}(x,y)|+\varepsilon, \operatorname{sgn} \mathrm{B}(x,y)).
    /// $$
    /// - If $\ln|\mathrm{B}(x,y)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\ln|\mathrm{B}(x,y)||\rfloor-p}$.
    ///
    /// See [`Float::ln_abs_beta_float_rational_prec_round`] for the definition of the beta
    /// function, the special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::ln_abs_beta_float_rational_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec, self.significant_bits(),
    /// other.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::Float;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Float::from_str("0.75").unwrap();
    /// let y = Rational::from_str("-7/3").unwrap();
    ///
    /// let (z, sign, o) = x.clone().ln_abs_beta_float_rational_prec(y.clone(), 5);
    /// assert_eq!(z.to_string(), "-0.359");
    /// assert!(!sign);
    /// assert_eq!(o, Greater);
    ///
    /// let (z, sign, o) = x.ln_abs_beta_float_rational_prec(y, 20);
    /// assert_eq!(z.to_string(), "-0.36437511");
    /// assert!(!sign);
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_abs_beta_float_rational_prec(
        self,
        other: Rational,
        prec: u64,
    ) -> (Self, bool, Ordering) {
        ln_abs_beta_float_rational_prec_round_helper(&self, &other, prec, Nearest)
    }

    /// Computes $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the beta function,
    /// of a [`Float`] and a [`Rational`], rounding the result to the nearest value of the specified
    /// precision. The [`Float`] is taken by value and the [`Rational`] by reference. The sign of
    /// $\mathrm{B}(x,y)$ (`true` if it is positive) and an [`Ordering`] are also returned, the
    /// latter indicating whether the rounded value is less than, equal to, or greater than the
    /// exact value. Although `NaN`s are not comparable to any [`Float`], whenever this function
    /// returns a `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p) = (\ln|\mathrm{B}(x,y)|+\varepsilon, \operatorname{sgn} \mathrm{B}(x,y)).
    /// $$
    /// - If $\ln|\mathrm{B}(x,y)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\ln|\mathrm{B}(x,y)||\rfloor-p}$.
    ///
    /// See [`Float::ln_abs_beta_float_rational_prec_round`] for the definition of the beta
    /// function, the special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::ln_abs_beta_float_rational_prec_round_val_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec, self.significant_bits(),
    /// other.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::Float;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Float::from_str("0.75").unwrap();
    /// let y = Rational::from_str("-7/3").unwrap();
    ///
    /// let (z, sign, o) = x.clone().ln_abs_beta_float_rational_prec_val_ref(&y, 5);
    /// assert_eq!(z.to_string(), "-0.359");
    /// assert!(!sign);
    /// assert_eq!(o, Greater);
    ///
    /// let (z, sign, o) = x.ln_abs_beta_float_rational_prec_val_ref(&y, 20);
    /// assert_eq!(z.to_string(), "-0.36437511");
    /// assert!(!sign);
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn ln_abs_beta_float_rational_prec_val_ref(
        self,
        other: &Rational,
        prec: u64,
    ) -> (Self, bool, Ordering) {
        ln_abs_beta_float_rational_prec_round_helper(&self, other, prec, Nearest)
    }

    /// Computes $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the beta function,
    /// of a [`Float`] and a [`Rational`], rounding the result to the nearest value of the specified
    /// precision. The [`Float`] is taken by reference and the [`Rational`] by value. The sign of
    /// $\mathrm{B}(x,y)$ (`true` if it is positive) and an [`Ordering`] are also returned, the
    /// latter indicating whether the rounded value is less than, equal to, or greater than the
    /// exact value. Although `NaN`s are not comparable to any [`Float`], whenever this function
    /// returns a `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p) = (\ln|\mathrm{B}(x,y)|+\varepsilon, \operatorname{sgn} \mathrm{B}(x,y)).
    /// $$
    /// - If $\ln|\mathrm{B}(x,y)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\ln|\mathrm{B}(x,y)||\rfloor-p}$.
    ///
    /// See [`Float::ln_abs_beta_float_rational_prec_round`] for the definition of the beta
    /// function, the special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::ln_abs_beta_float_rational_prec_round_ref_val`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec, self.significant_bits(),
    /// other.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::Float;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Float::from_str("0.75").unwrap();
    /// let y = Rational::from_str("-7/3").unwrap();
    ///
    /// let (z, sign, o) = x.ln_abs_beta_float_rational_prec_ref_val(y.clone(), 5);
    /// assert_eq!(z.to_string(), "-0.359");
    /// assert!(!sign);
    /// assert_eq!(o, Greater);
    ///
    /// let (z, sign, o) = x.ln_abs_beta_float_rational_prec_ref_val(y, 20);
    /// assert_eq!(z.to_string(), "-0.36437511");
    /// assert!(!sign);
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_abs_beta_float_rational_prec_ref_val(
        &self,
        other: Rational,
        prec: u64,
    ) -> (Self, bool, Ordering) {
        ln_abs_beta_float_rational_prec_round_helper(self, &other, prec, Nearest)
    }

    /// Computes $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the beta function,
    /// of a [`Float`] and a [`Rational`], rounding the result to the nearest value of the specified
    /// precision. Both the [`Float`] and the [`Rational`] are taken by reference. The sign of
    /// $\mathrm{B}(x,y)$ (`true` if it is positive) and an [`Ordering`] are also returned, the
    /// latter indicating whether the rounded value is less than, equal to, or greater than the
    /// exact value. Although `NaN`s are not comparable to any [`Float`], whenever this function
    /// returns a `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p) = (\ln|\mathrm{B}(x,y)|+\varepsilon, \operatorname{sgn} \mathrm{B}(x,y)).
    /// $$
    /// - If $\ln|\mathrm{B}(x,y)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\ln|\mathrm{B}(x,y)||\rfloor-p}$.
    ///
    /// See [`Float::ln_abs_beta_float_rational_prec_round`] for the definition of the beta
    /// function, the special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::ln_abs_beta_float_rational_prec_round_ref_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec, self.significant_bits(),
    /// other.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::Float;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Float::from_str("0.75").unwrap();
    /// let y = Rational::from_str("-7/3").unwrap();
    ///
    /// let (z, sign, o) = x.ln_abs_beta_float_rational_prec_ref_ref(&y, 5);
    /// assert_eq!(z.to_string(), "-0.359");
    /// assert!(!sign);
    /// assert_eq!(o, Greater);
    ///
    /// let (z, sign, o) = x.ln_abs_beta_float_rational_prec_ref_ref(&y, 20);
    /// assert_eq!(z.to_string(), "-0.36437511");
    /// assert!(!sign);
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn ln_abs_beta_float_rational_prec_ref_ref(
        &self,
        other: &Rational,
        prec: u64,
    ) -> (Self, bool, Ordering) {
        ln_abs_beta_float_rational_prec_round_helper(self, other, prec, Nearest)
    }

    /// Replaces a [`Float`] with $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the
    /// beta function of it and a [`Rational`], rounding the result to the nearest value of the
    /// specified precision. The [`Rational`] is taken by value. The sign of $\mathrm{B}(x,y)$
    /// (`true` if it is positive) and an [`Ordering`] are returned, the latter indicating whether
    /// the rounded value is less than, equal to, or greater than the exact value. Although `NaN`s
    /// are not comparable to any [`Float`], whenever this function sets the [`Float`] to `NaN` it
    /// also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets \ln|\mathrm{B}(x,y)|+\varepsilon.
    /// $$
    /// - If $\ln|\mathrm{B}(x,y)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\ln|\mathrm{B}(x,y)||\rfloor-p}$.
    ///
    /// See [`Float::ln_abs_beta_float_rational_prec_round`] for the definition of the beta
    /// function, the special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::ln_abs_beta_float_rational_prec_round_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec, self.significant_bits(),
    /// other.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::Float;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = Rational::from_str("-7/3").unwrap();
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.ln_abs_beta_float_rational_prec_assign(y.clone(), 5),
    ///     (false, Greater)
    /// );
    /// assert_eq!(x.to_string(), "-0.359");
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.ln_abs_beta_float_rational_prec_assign(y, 20),
    ///     (false, Less)
    /// );
    /// assert_eq!(x.to_string(), "-0.36437511");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_abs_beta_float_rational_prec_assign(
        &mut self,
        other: Rational,
        prec: u64,
    ) -> (bool, Ordering) {
        let (z, sign, o) =
            ln_abs_beta_float_rational_prec_round_helper(self, &other, prec, Nearest);
        *self = z;
        (sign, o)
    }

    /// Replaces a [`Float`] with $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the
    /// beta function of it and a [`Rational`], rounding the result to the nearest value of the
    /// specified precision. The [`Rational`] is taken by reference. The sign of $\mathrm{B}(x,y)$
    /// (`true` if it is positive) and an [`Ordering`] are returned, the latter indicating whether
    /// the rounded value is less than, equal to, or greater than the exact value. Although `NaN`s
    /// are not comparable to any [`Float`], whenever this function sets the [`Float`] to `NaN` it
    /// also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets \ln|\mathrm{B}(x,y)|+\varepsilon.
    /// $$
    /// - If $\ln|\mathrm{B}(x,y)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\ln|\mathrm{B}(x,y)||\rfloor-p}$.
    ///
    /// See [`Float::ln_abs_beta_float_rational_prec_round`] for the definition of the beta
    /// function, the special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::ln_abs_beta_float_rational_prec_round_assign_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec, self.significant_bits(),
    /// other.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::Float;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = Rational::from_str("-7/3").unwrap();
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.ln_abs_beta_float_rational_prec_assign_ref(&y, 5),
    ///     (false, Greater)
    /// );
    /// assert_eq!(x.to_string(), "-0.359");
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.ln_abs_beta_float_rational_prec_assign_ref(&y, 20),
    ///     (false, Less)
    /// );
    /// assert_eq!(x.to_string(), "-0.36437511");
    /// ```
    #[inline]
    pub fn ln_abs_beta_float_rational_prec_assign_ref(
        &mut self,
        other: &Rational,
        prec: u64,
    ) -> (bool, Ordering) {
        let (z, sign, o) = ln_abs_beta_float_rational_prec_round_helper(self, other, prec, Nearest);
        *self = z;
        (sign, o)
    }

    /// Computes $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the beta function,
    /// of a [`Float`] and a [`Rational`], rounding the result with the specified rounding mode.
    /// Both the [`Float`] and the [`Rational`] are taken by value. The sign of $\mathrm{B}(x,y)$
    /// (`true` if it is positive) and an [`Ordering`] are also returned, the latter indicating
    /// whether the rounded value is less than, equal to, or greater than the exact value. Although
    /// `NaN`s are not comparable to any [`Float`], whenever this function returns a `NaN` it also
    /// returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m) = (\ln|\mathrm{B}(x,y)|+\varepsilon, \operatorname{sgn} \mathrm{B}(x,y)).
    /// $$
    /// - If $\ln|\mathrm{B}(x,y)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, and $m$ is not `Nearest`, then
    ///   $|\varepsilon| < 2^{\lfloor\log_2 |\ln|\mathrm{B}(x,y)||\rfloor-p+1}$.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon|
    ///   \leq 2^{\lfloor\log_2 |\ln|\mathrm{B}(x,y)||\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the precision of the [`Float`].
    ///
    /// See [`Float::ln_abs_beta_float_rational_prec_round`] for the definition of the beta
    /// function, the special cases, and overflow and underflow.
    ///
    /// If you want to specify an output precision, consider using
    /// [`Float::ln_abs_beta_float_rational_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(self.significant_bits(),
    /// other.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `rm` is `Exact` but the result cannot be represented exactly with the output
    /// precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Float::from_str("0.75").unwrap();
    /// let y = Rational::from_str("-7/3").unwrap();
    ///
    /// let (z, sign, o) = x.clone().ln_abs_beta_float_rational_round(y.clone(), Floor);
    /// assert_eq!(z.to_string(), "-0.38");
    /// assert!(!sign);
    /// assert_eq!(o, Less);
    ///
    /// let (z, sign, o) = x.ln_abs_beta_float_rational_round(y, Ceiling);
    /// assert_eq!(z.to_string(), "-0.25");
    /// assert!(!sign);
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_abs_beta_float_rational_round(
        self,
        other: Rational,
        rm: RoundingMode,
    ) -> (Self, bool, Ordering) {
        let prec = self.significant_bits();
        ln_abs_beta_float_rational_prec_round_helper(&self, &other, prec, rm)
    }

    /// Computes $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the beta function,
    /// of a [`Float`] and a [`Rational`], rounding the result with the specified rounding mode. The
    /// [`Float`] is taken by value and the [`Rational`] by reference. The sign of $\mathrm{B}(x,y)$
    /// (`true` if it is positive) and an [`Ordering`] are also returned, the latter indicating
    /// whether the rounded value is less than, equal to, or greater than the exact value. Although
    /// `NaN`s are not comparable to any [`Float`], whenever this function returns a `NaN` it also
    /// returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m) = (\ln|\mathrm{B}(x,y)|+\varepsilon, \operatorname{sgn} \mathrm{B}(x,y)).
    /// $$
    /// - If $\ln|\mathrm{B}(x,y)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, and $m$ is not `Nearest`, then
    ///   $|\varepsilon| < 2^{\lfloor\log_2 |\ln|\mathrm{B}(x,y)||\rfloor-p+1}$.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon|
    ///   \leq 2^{\lfloor\log_2 |\ln|\mathrm{B}(x,y)||\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the precision of the [`Float`].
    ///
    /// See [`Float::ln_abs_beta_float_rational_prec_round`] for the definition of the beta
    /// function, the special cases, and overflow and underflow.
    ///
    /// If you want to specify an output precision, consider using
    /// [`Float::ln_abs_beta_float_rational_prec_round_val_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(self.significant_bits(),
    /// other.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `rm` is `Exact` but the result cannot be represented exactly with the output
    /// precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Float::from_str("0.75").unwrap();
    /// let y = Rational::from_str("-7/3").unwrap();
    ///
    /// let (z, sign, o) = x
    ///     .clone()
    ///     .ln_abs_beta_float_rational_round_val_ref(&y, Floor);
    /// assert_eq!(z.to_string(), "-0.38");
    /// assert!(!sign);
    /// assert_eq!(o, Less);
    ///
    /// let (z, sign, o) = x.ln_abs_beta_float_rational_round_val_ref(&y, Ceiling);
    /// assert_eq!(z.to_string(), "-0.25");
    /// assert!(!sign);
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn ln_abs_beta_float_rational_round_val_ref(
        self,
        other: &Rational,
        rm: RoundingMode,
    ) -> (Self, bool, Ordering) {
        let prec = self.significant_bits();
        ln_abs_beta_float_rational_prec_round_helper(&self, other, prec, rm)
    }

    /// Computes $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the beta function,
    /// of a [`Float`] and a [`Rational`], rounding the result with the specified rounding mode. The
    /// [`Float`] is taken by reference and the [`Rational`] by value. The sign of $\mathrm{B}(x,y)$
    /// (`true` if it is positive) and an [`Ordering`] are also returned, the latter indicating
    /// whether the rounded value is less than, equal to, or greater than the exact value. Although
    /// `NaN`s are not comparable to any [`Float`], whenever this function returns a `NaN` it also
    /// returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m) = (\ln|\mathrm{B}(x,y)|+\varepsilon, \operatorname{sgn} \mathrm{B}(x,y)).
    /// $$
    /// - If $\ln|\mathrm{B}(x,y)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, and $m$ is not `Nearest`, then
    ///   $|\varepsilon| < 2^{\lfloor\log_2 |\ln|\mathrm{B}(x,y)||\rfloor-p+1}$.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon|
    ///   \leq 2^{\lfloor\log_2 |\ln|\mathrm{B}(x,y)||\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the precision of the [`Float`].
    ///
    /// See [`Float::ln_abs_beta_float_rational_prec_round`] for the definition of the beta
    /// function, the special cases, and overflow and underflow.
    ///
    /// If you want to specify an output precision, consider using
    /// [`Float::ln_abs_beta_float_rational_prec_round_ref_val`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(self.significant_bits(),
    /// other.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `rm` is `Exact` but the result cannot be represented exactly with the output
    /// precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Float::from_str("0.75").unwrap();
    /// let y = Rational::from_str("-7/3").unwrap();
    ///
    /// let (z, sign, o) = x.ln_abs_beta_float_rational_round_ref_val(y.clone(), Floor);
    /// assert_eq!(z.to_string(), "-0.38");
    /// assert!(!sign);
    /// assert_eq!(o, Less);
    ///
    /// let (z, sign, o) = x.ln_abs_beta_float_rational_round_ref_val(y, Ceiling);
    /// assert_eq!(z.to_string(), "-0.25");
    /// assert!(!sign);
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_abs_beta_float_rational_round_ref_val(
        &self,
        other: Rational,
        rm: RoundingMode,
    ) -> (Self, bool, Ordering) {
        let prec = self.significant_bits();
        ln_abs_beta_float_rational_prec_round_helper(self, &other, prec, rm)
    }

    /// Computes $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the beta function,
    /// of a [`Float`] and a [`Rational`], rounding the result with the specified rounding mode.
    /// Both the [`Float`] and the [`Rational`] are taken by reference. The sign of
    /// $\mathrm{B}(x,y)$ (`true` if it is positive) and an [`Ordering`] are also returned, the
    /// latter indicating whether the rounded value is less than, equal to, or greater than the
    /// exact value. Although `NaN`s are not comparable to any [`Float`], whenever this function
    /// returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m) = (\ln|\mathrm{B}(x,y)|+\varepsilon, \operatorname{sgn} \mathrm{B}(x,y)).
    /// $$
    /// - If $\ln|\mathrm{B}(x,y)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, and $m$ is not `Nearest`, then
    ///   $|\varepsilon| < 2^{\lfloor\log_2 |\ln|\mathrm{B}(x,y)||\rfloor-p+1}$.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon|
    ///   \leq 2^{\lfloor\log_2 |\ln|\mathrm{B}(x,y)||\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the precision of the [`Float`].
    ///
    /// See [`Float::ln_abs_beta_float_rational_prec_round`] for the definition of the beta
    /// function, the special cases, and overflow and underflow.
    ///
    /// If you want to specify an output precision, consider using
    /// [`Float::ln_abs_beta_float_rational_prec_round_ref_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(self.significant_bits(),
    /// other.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `rm` is `Exact` but the result cannot be represented exactly with the output
    /// precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Float::from_str("0.75").unwrap();
    /// let y = Rational::from_str("-7/3").unwrap();
    ///
    /// let (z, sign, o) = x.ln_abs_beta_float_rational_round_ref_ref(&y, Floor);
    /// assert_eq!(z.to_string(), "-0.38");
    /// assert!(!sign);
    /// assert_eq!(o, Less);
    ///
    /// let (z, sign, o) = x.ln_abs_beta_float_rational_round_ref_ref(&y, Ceiling);
    /// assert_eq!(z.to_string(), "-0.25");
    /// assert!(!sign);
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn ln_abs_beta_float_rational_round_ref_ref(
        &self,
        other: &Rational,
        rm: RoundingMode,
    ) -> (Self, bool, Ordering) {
        let prec = self.significant_bits();
        ln_abs_beta_float_rational_prec_round_helper(self, other, prec, rm)
    }

    /// Replaces a [`Float`] with $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the
    /// beta function of it and a [`Rational`], rounding the result with the specified rounding
    /// mode. The [`Rational`] is taken by value. The sign of $\mathrm{B}(x,y)$ (`true` if it is
    /// positive) and an [`Ordering`] are returned, the latter indicating whether the rounded value
    /// is less than, equal to, or greater than the exact value. Although `NaN`s are not comparable
    /// to any [`Float`], whenever this function sets the [`Float`] to `NaN` it also returns
    /// `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \ln|\mathrm{B}(x,y)|+\varepsilon.
    /// $$
    /// - If $\ln|\mathrm{B}(x,y)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, and $m$ is not `Nearest`, then
    ///   $|\varepsilon| < 2^{\lfloor\log_2 |\ln|\mathrm{B}(x,y)||\rfloor-p+1}$.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon|
    ///   \leq 2^{\lfloor\log_2 |\ln|\mathrm{B}(x,y)||\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the precision of the [`Float`].
    ///
    /// See [`Float::ln_abs_beta_float_rational_prec_round`] for the definition of the beta
    /// function, the special cases, and overflow and underflow.
    ///
    /// If you want to specify an output precision, consider using
    /// [`Float::ln_abs_beta_float_rational_prec_round_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(self.significant_bits(),
    /// other.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `rm` is `Exact` but the result cannot be represented exactly with the output
    /// precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = Rational::from_str("-7/3").unwrap();
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.ln_abs_beta_float_rational_round_assign(y.clone(), Floor),
    ///     (false, Less)
    /// );
    /// assert_eq!(x.to_string(), "-0.38");
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.ln_abs_beta_float_rational_round_assign(y, Ceiling),
    ///     (false, Greater)
    /// );
    /// assert_eq!(x.to_string(), "-0.25");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_abs_beta_float_rational_round_assign(
        &mut self,
        other: Rational,
        rm: RoundingMode,
    ) -> (bool, Ordering) {
        let prec = self.significant_bits();
        let (z, sign, o) = ln_abs_beta_float_rational_prec_round_helper(self, &other, prec, rm);
        *self = z;
        (sign, o)
    }

    /// Replaces a [`Float`] with $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the
    /// beta function of it and a [`Rational`], rounding the result with the specified rounding
    /// mode. The [`Rational`] is taken by reference. The sign of $\mathrm{B}(x,y)$ (`true` if it is
    /// positive) and an [`Ordering`] are returned, the latter indicating whether the rounded value
    /// is less than, equal to, or greater than the exact value. Although `NaN`s are not comparable
    /// to any [`Float`], whenever this function sets the [`Float`] to `NaN` it also returns
    /// `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \ln|\mathrm{B}(x,y)|+\varepsilon.
    /// $$
    /// - If $\ln|\mathrm{B}(x,y)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, and $m$ is not `Nearest`, then
    ///   $|\varepsilon| < 2^{\lfloor\log_2 |\ln|\mathrm{B}(x,y)||\rfloor-p+1}$.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon|
    ///   \leq 2^{\lfloor\log_2 |\ln|\mathrm{B}(x,y)||\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the precision of the [`Float`].
    ///
    /// See [`Float::ln_abs_beta_float_rational_prec_round`] for the definition of the beta
    /// function, the special cases, and overflow and underflow.
    ///
    /// If you want to specify an output precision, consider using
    /// [`Float::ln_abs_beta_float_rational_prec_round_assign_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(self.significant_bits(),
    /// other.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `rm` is `Exact` but the result cannot be represented exactly with the output
    /// precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = Rational::from_str("-7/3").unwrap();
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.ln_abs_beta_float_rational_round_assign_ref(&y, Floor),
    ///     (false, Less)
    /// );
    /// assert_eq!(x.to_string(), "-0.38");
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.ln_abs_beta_float_rational_round_assign_ref(&y, Ceiling),
    ///     (false, Greater)
    /// );
    /// assert_eq!(x.to_string(), "-0.25");
    /// ```
    #[inline]
    pub fn ln_abs_beta_float_rational_round_assign_ref(
        &mut self,
        other: &Rational,
        rm: RoundingMode,
    ) -> (bool, Ordering) {
        let prec = self.significant_bits();
        let (z, sign, o) = ln_abs_beta_float_rational_prec_round_helper(self, other, prec, rm);
        *self = z;
        (sign, o)
    }
}

impl LnAbsBeta<Self> for Float {
    type Output = Self;

    /// Computes $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the beta function,
    /// of two [`Float`]s. Both [`Float`]s are taken by value.
    ///
    /// If the exact value is equidistant from two values with the output precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y) = (\ln|\mathrm{B}(x,y)|+\varepsilon, \operatorname{sgn} \mathrm{B}(x,y)).
    /// $$
    /// - If $\ln|\mathrm{B}(x,y)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\ln|\mathrm{B}(x,y)||\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the maximum of the precisions of the
    /// inputs.
    ///
    /// See [`Float::ln_abs_beta_prec_round`] for the definition of the beta function, the special
    /// cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::ln_abs_beta_round`] instead. If you want to specify the output precision, consider
    /// using [`Float::ln_abs_beta_prec`]. If you want both of these things, consider using
    /// [`Float::ln_abs_beta_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(self.significant_bits(),
    /// other.significant_bits())`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::gamma::traits::LnAbsBeta;
    /// use malachite_float::Float;
    ///
    /// let x = Float::from_str("0.75").unwrap();
    /// let y = Float::from_str("-2.3").unwrap();
    /// let (z, sign) = x.ln_abs_beta(y);
    /// assert_eq!(z.to_string(), "-0.3008");
    /// assert!(!sign);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    fn ln_abs_beta(self, other: Self) -> (Self, bool) {
        let prec = max(self.significant_bits(), other.significant_bits());
        let (z, sign, _) = ln_abs_beta_prec_round_helper(&self, &other, prec, Nearest);
        (z, sign)
    }
}

impl LnAbsBeta<&Self> for Float {
    type Output = Self;

    /// Computes $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the beta function,
    /// of two [`Float`]s. The first [`Float`] is taken by value and the second by reference.
    ///
    /// If the exact value is equidistant from two values with the output precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y) = (\ln|\mathrm{B}(x,y)|+\varepsilon, \operatorname{sgn} \mathrm{B}(x,y)).
    /// $$
    /// - If $\ln|\mathrm{B}(x,y)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\ln|\mathrm{B}(x,y)||\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the maximum of the precisions of the
    /// inputs.
    ///
    /// See [`Float::ln_abs_beta_prec_round`] for the definition of the beta function, the special
    /// cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::ln_abs_beta_round_val_ref`] instead. If you want to specify the output precision,
    /// consider using [`Float::ln_abs_beta_prec_val_ref`]. If you want both of these things,
    /// consider using [`Float::ln_abs_beta_prec_round_val_ref`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(self.significant_bits(),
    /// other.significant_bits())`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::gamma::traits::LnAbsBeta;
    /// use malachite_float::Float;
    ///
    /// let x = Float::from_str("0.75").unwrap();
    /// let y = Float::from_str("-2.3").unwrap();
    /// let (z, sign) = x.ln_abs_beta(&y);
    /// assert_eq!(z.to_string(), "-0.3008");
    /// assert!(!sign);
    /// ```
    #[inline]
    fn ln_abs_beta(self, other: &Self) -> (Self, bool) {
        let prec = max(self.significant_bits(), other.significant_bits());
        let (z, sign, _) = ln_abs_beta_prec_round_helper(&self, other, prec, Nearest);
        (z, sign)
    }
}

impl LnAbsBeta<Float> for &Float {
    type Output = Float;

    /// Computes $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the beta function,
    /// of two [`Float`]s. The first [`Float`] is taken by reference and the second by value.
    ///
    /// If the exact value is equidistant from two values with the output precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y) = (\ln|\mathrm{B}(x,y)|+\varepsilon, \operatorname{sgn} \mathrm{B}(x,y)).
    /// $$
    /// - If $\ln|\mathrm{B}(x,y)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\ln|\mathrm{B}(x,y)||\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the maximum of the precisions of the
    /// inputs.
    ///
    /// See [`Float::ln_abs_beta_prec_round`] for the definition of the beta function, the special
    /// cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::ln_abs_beta_round_ref_val`] instead. If you want to specify the output precision,
    /// consider using [`Float::ln_abs_beta_prec_ref_val`]. If you want both of these things,
    /// consider using [`Float::ln_abs_beta_prec_round_ref_val`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(self.significant_bits(),
    /// other.significant_bits())`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::gamma::traits::LnAbsBeta;
    /// use malachite_float::Float;
    ///
    /// let x = Float::from_str("0.75").unwrap();
    /// let y = Float::from_str("-2.3").unwrap();
    /// let (z, sign) = (&x).ln_abs_beta(y);
    /// assert_eq!(z.to_string(), "-0.3008");
    /// assert!(!sign);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    fn ln_abs_beta(self, other: Float) -> (Float, bool) {
        let prec = max(self.significant_bits(), other.significant_bits());
        let (z, sign, _) = ln_abs_beta_prec_round_helper(self, &other, prec, Nearest);
        (z, sign)
    }
}

impl LnAbsBeta<&Float> for &Float {
    type Output = Float;

    /// Computes $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the beta function,
    /// of two [`Float`]s. Both [`Float`]s are taken by reference.
    ///
    /// If the exact value is equidistant from two values with the output precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y) = (\ln|\mathrm{B}(x,y)|+\varepsilon, \operatorname{sgn} \mathrm{B}(x,y)).
    /// $$
    /// - If $\ln|\mathrm{B}(x,y)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\ln|\mathrm{B}(x,y)||\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the maximum of the precisions of the
    /// inputs.
    ///
    /// See [`Float::ln_abs_beta_prec_round`] for the definition of the beta function, the special
    /// cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::ln_abs_beta_round_ref_ref`] instead. If you want to specify the output precision,
    /// consider using [`Float::ln_abs_beta_prec_ref_ref`]. If you want both of these things,
    /// consider using [`Float::ln_abs_beta_prec_round_ref_ref`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(self.significant_bits(),
    /// other.significant_bits())`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::gamma::traits::LnAbsBeta;
    /// use malachite_float::Float;
    ///
    /// let x = Float::from_str("0.75").unwrap();
    /// let y = Float::from_str("-2.3").unwrap();
    /// let (z, sign) = (&x).ln_abs_beta(&y);
    /// assert_eq!(z.to_string(), "-0.3008");
    /// assert!(!sign);
    /// ```
    #[inline]
    fn ln_abs_beta(self, other: &Float) -> (Float, bool) {
        let prec = max(self.significant_bits(), other.significant_bits());
        let (z, sign, _) = ln_abs_beta_prec_round_helper(self, other, prec, Nearest);
        (z, sign)
    }
}

impl LnAbsBetaAssign<Self> for Float {
    /// Replaces a [`Float`] with $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the
    /// beta function of it and another [`Float`]. The [`Float`] on the right-hand side is taken by
    /// value.
    ///
    /// If the exact value is equidistant from two values with the output precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets \ln|\mathrm{B}(x,y)|+\varepsilon.
    /// $$
    /// - If $\ln|\mathrm{B}(x,y)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\ln|\mathrm{B}(x,y)||\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the maximum of the precisions of the
    /// inputs.
    ///
    /// See [`Float::ln_abs_beta_prec_round`] for the definition of the beta function, the special
    /// cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::ln_abs_beta_round_assign`] instead. If you want to specify the output precision,
    /// consider using [`Float::ln_abs_beta_prec_assign`]. If you want both of these things,
    /// consider using [`Float::ln_abs_beta_prec_round_assign`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(self.significant_bits(),
    /// other.significant_bits())`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::gamma::traits::LnAbsBetaAssign;
    /// use malachite_float::Float;
    ///
    /// let y = Float::from_str("-2.3").unwrap();
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert!(!x.ln_abs_beta_assign(y));
    /// assert_eq!(x.to_string(), "-0.3008");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    fn ln_abs_beta_assign(&mut self, other: Self) -> bool {
        let prec = max(self.significant_bits(), other.significant_bits());
        let (z, sign, _) = ln_abs_beta_prec_round_helper(self, &other, prec, Nearest);
        *self = z;
        sign
    }
}

impl LnAbsBetaAssign<&Self> for Float {
    /// Replaces a [`Float`] with $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the
    /// beta function of it and another [`Float`]. The [`Float`] on the right-hand side is taken by
    /// reference.
    ///
    /// If the exact value is equidistant from two values with the output precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets \ln|\mathrm{B}(x,y)|+\varepsilon.
    /// $$
    /// - If $\ln|\mathrm{B}(x,y)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\ln|\mathrm{B}(x,y)||\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the maximum of the precisions of the
    /// inputs.
    ///
    /// See [`Float::ln_abs_beta_prec_round`] for the definition of the beta function, the special
    /// cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::ln_abs_beta_round_assign_ref`] instead. If you want to specify the output
    /// precision, consider using [`Float::ln_abs_beta_prec_assign_ref`]. If you want both of these
    /// things, consider using [`Float::ln_abs_beta_prec_round_assign_ref`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(self.significant_bits(),
    /// other.significant_bits())`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::gamma::traits::LnAbsBetaAssign;
    /// use malachite_float::Float;
    ///
    /// let y = Float::from_str("-2.3").unwrap();
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert!(!x.ln_abs_beta_assign(&y));
    /// assert_eq!(x.to_string(), "-0.3008");
    /// ```
    #[inline]
    fn ln_abs_beta_assign(&mut self, other: &Self) -> bool {
        let prec = max(self.significant_bits(), other.significant_bits());
        let (z, sign, _) = ln_abs_beta_prec_round_helper(self, other, prec, Nearest);
        *self = z;
        sign
    }
}

impl LnAbsBeta<Rational> for Float {
    type Output = Self;

    /// Computes $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the beta function,
    /// of a [`Float`] and a [`Rational`]. Both the [`Float`] and the [`Rational`] are taken by
    /// value.
    ///
    /// If the exact value is equidistant from two values with the output precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y) = (\ln|\mathrm{B}(x,y)|+\varepsilon, \operatorname{sgn} \mathrm{B}(x,y)).
    /// $$
    /// - If $\ln|\mathrm{B}(x,y)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\ln|\mathrm{B}(x,y)||\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the precision of the [`Float`].
    ///
    /// See [`Float::ln_abs_beta_float_rational_prec_round`] for the definition of the beta
    /// function, the special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::ln_abs_beta_float_rational_round`] instead. If you want to specify the output
    /// precision, consider using [`Float::ln_abs_beta_float_rational_prec`]. If you want both of
    /// these things, consider using [`Float::ln_abs_beta_float_rational_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(self.significant_bits(),
    /// other.significant_bits())`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::gamma::traits::LnAbsBeta;
    /// use malachite_float::Float;
    /// use malachite_q::Rational;
    ///
    /// let x = Float::from_str("0.75").unwrap();
    /// let y = Rational::from_str("-7/3").unwrap();
    /// let (z, sign) = x.ln_abs_beta(y);
    /// assert_eq!(z.to_string(), "-0.38");
    /// assert!(!sign);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    fn ln_abs_beta(self, other: Rational) -> (Self, bool) {
        let prec = self.significant_bits();
        let (z, sign, _) =
            ln_abs_beta_float_rational_prec_round_helper(&self, &other, prec, Nearest);
        (z, sign)
    }
}

impl LnAbsBeta<&Rational> for Float {
    type Output = Self;

    /// Computes $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the beta function,
    /// of a [`Float`] and a [`Rational`]. The [`Float`] is taken by value and the [`Rational`] by
    /// reference.
    ///
    /// If the exact value is equidistant from two values with the output precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y) = (\ln|\mathrm{B}(x,y)|+\varepsilon, \operatorname{sgn} \mathrm{B}(x,y)).
    /// $$
    /// - If $\ln|\mathrm{B}(x,y)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\ln|\mathrm{B}(x,y)||\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the precision of the [`Float`].
    ///
    /// See [`Float::ln_abs_beta_float_rational_prec_round`] for the definition of the beta
    /// function, the special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::ln_abs_beta_float_rational_round_val_ref`] instead. If you want to specify the
    /// output precision, consider using [`Float::ln_abs_beta_float_rational_prec_val_ref`]. If you
    /// want both of these things, consider using
    /// [`Float::ln_abs_beta_float_rational_prec_round_val_ref`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(self.significant_bits(),
    /// other.significant_bits())`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::gamma::traits::LnAbsBeta;
    /// use malachite_float::Float;
    /// use malachite_q::Rational;
    ///
    /// let x = Float::from_str("0.75").unwrap();
    /// let y = Rational::from_str("-7/3").unwrap();
    /// let (z, sign) = x.ln_abs_beta(&y);
    /// assert_eq!(z.to_string(), "-0.38");
    /// assert!(!sign);
    /// ```
    #[inline]
    fn ln_abs_beta(self, other: &Rational) -> (Self, bool) {
        let prec = self.significant_bits();
        let (z, sign, _) =
            ln_abs_beta_float_rational_prec_round_helper(&self, other, prec, Nearest);
        (z, sign)
    }
}

impl LnAbsBeta<Rational> for &Float {
    type Output = Float;

    /// Computes $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the beta function,
    /// of a [`Float`] and a [`Rational`]. The [`Float`] is taken by reference and the [`Rational`]
    /// by value.
    ///
    /// If the exact value is equidistant from two values with the output precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y) = (\ln|\mathrm{B}(x,y)|+\varepsilon, \operatorname{sgn} \mathrm{B}(x,y)).
    /// $$
    /// - If $\ln|\mathrm{B}(x,y)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\ln|\mathrm{B}(x,y)||\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the precision of the [`Float`].
    ///
    /// See [`Float::ln_abs_beta_float_rational_prec_round`] for the definition of the beta
    /// function, the special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::ln_abs_beta_float_rational_round_ref_val`] instead. If you want to specify the
    /// output precision, consider using [`Float::ln_abs_beta_float_rational_prec_ref_val`]. If you
    /// want both of these things, consider using
    /// [`Float::ln_abs_beta_float_rational_prec_round_ref_val`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(self.significant_bits(),
    /// other.significant_bits())`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::gamma::traits::LnAbsBeta;
    /// use malachite_float::Float;
    /// use malachite_q::Rational;
    ///
    /// let x = Float::from_str("0.75").unwrap();
    /// let y = Rational::from_str("-7/3").unwrap();
    /// let (z, sign) = (&x).ln_abs_beta(y);
    /// assert_eq!(z.to_string(), "-0.38");
    /// assert!(!sign);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    fn ln_abs_beta(self, other: Rational) -> (Float, bool) {
        let prec = self.significant_bits();
        let (z, sign, _) =
            ln_abs_beta_float_rational_prec_round_helper(self, &other, prec, Nearest);
        (z, sign)
    }
}

impl LnAbsBeta<&Rational> for &Float {
    type Output = Float;

    /// Computes $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the beta function,
    /// of a [`Float`] and a [`Rational`]. Both the [`Float`] and the [`Rational`] are taken by
    /// reference.
    ///
    /// If the exact value is equidistant from two values with the output precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y) = (\ln|\mathrm{B}(x,y)|+\varepsilon, \operatorname{sgn} \mathrm{B}(x,y)).
    /// $$
    /// - If $\ln|\mathrm{B}(x,y)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\ln|\mathrm{B}(x,y)||\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the precision of the [`Float`].
    ///
    /// See [`Float::ln_abs_beta_float_rational_prec_round`] for the definition of the beta
    /// function, the special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::ln_abs_beta_float_rational_round_ref_ref`] instead. If you want to specify the
    /// output precision, consider using [`Float::ln_abs_beta_float_rational_prec_ref_ref`]. If you
    /// want both of these things, consider using
    /// [`Float::ln_abs_beta_float_rational_prec_round_ref_ref`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(self.significant_bits(),
    /// other.significant_bits())`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::gamma::traits::LnAbsBeta;
    /// use malachite_float::Float;
    /// use malachite_q::Rational;
    ///
    /// let x = Float::from_str("0.75").unwrap();
    /// let y = Rational::from_str("-7/3").unwrap();
    /// let (z, sign) = (&x).ln_abs_beta(&y);
    /// assert_eq!(z.to_string(), "-0.38");
    /// assert!(!sign);
    /// ```
    #[inline]
    fn ln_abs_beta(self, other: &Rational) -> (Float, bool) {
        let prec = self.significant_bits();
        let (z, sign, _) = ln_abs_beta_float_rational_prec_round_helper(self, other, prec, Nearest);
        (z, sign)
    }
}

impl LnAbsBetaAssign<Rational> for Float {
    /// Replaces a [`Float`] with $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the
    /// beta function of it and a [`Rational`]. The [`Rational`] is taken by value.
    ///
    /// If the exact value is equidistant from two values with the output precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets \ln|\mathrm{B}(x,y)|+\varepsilon.
    /// $$
    /// - If $\ln|\mathrm{B}(x,y)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\ln|\mathrm{B}(x,y)||\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the precision of the [`Float`].
    ///
    /// See [`Float::ln_abs_beta_float_rational_prec_round`] for the definition of the beta
    /// function, the special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::ln_abs_beta_float_rational_round_assign`] instead. If you want to specify the
    /// output precision, consider using [`Float::ln_abs_beta_float_rational_prec_assign`]. If you
    /// want both of these things, consider using
    /// [`Float::ln_abs_beta_float_rational_prec_round_assign`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(self.significant_bits(),
    /// other.significant_bits())`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::gamma::traits::LnAbsBetaAssign;
    /// use malachite_float::Float;
    /// use malachite_q::Rational;
    ///
    /// let y = Rational::from_str("-7/3").unwrap();
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert!(!x.ln_abs_beta_assign(y));
    /// assert_eq!(x.to_string(), "-0.38");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    fn ln_abs_beta_assign(&mut self, other: Rational) -> bool {
        let prec = self.significant_bits();
        let (z, sign, _) =
            ln_abs_beta_float_rational_prec_round_helper(self, &other, prec, Nearest);
        *self = z;
        sign
    }
}

impl LnAbsBetaAssign<&Rational> for Float {
    /// Replaces a [`Float`] with $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the
    /// beta function of it and a [`Rational`]. The [`Rational`] is taken by reference.
    ///
    /// If the exact value is equidistant from two values with the output precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets \ln|\mathrm{B}(x,y)|+\varepsilon.
    /// $$
    /// - If $\ln|\mathrm{B}(x,y)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\ln|\mathrm{B}(x,y)||\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the precision of the [`Float`].
    ///
    /// See [`Float::ln_abs_beta_float_rational_prec_round`] for the definition of the beta
    /// function, the special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::ln_abs_beta_float_rational_round_assign_ref`] instead. If you want to specify the
    /// output precision, consider using [`Float::ln_abs_beta_float_rational_prec_assign_ref`]. If
    /// you want both of these things, consider using
    /// [`Float::ln_abs_beta_float_rational_prec_round_assign_ref`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(self.significant_bits(),
    /// other.significant_bits())`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::gamma::traits::LnAbsBetaAssign;
    /// use malachite_float::Float;
    /// use malachite_q::Rational;
    ///
    /// let y = Rational::from_str("-7/3").unwrap();
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert!(!x.ln_abs_beta_assign(&y));
    /// assert_eq!(x.to_string(), "-0.38");
    /// ```
    #[inline]
    fn ln_abs_beta_assign(&mut self, other: &Rational) -> bool {
        let prec = self.significant_bits();
        let (z, sign, _) = ln_abs_beta_float_rational_prec_round_helper(self, other, prec, Nearest);
        *self = z;
        sign
    }
}

/// Computes $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the beta function, of
/// two primitive floats.
///
/// $$
/// f(x,y) = (\ln|\mathrm{B}(x,y)|+\varepsilon, \operatorname{sgn} \mathrm{B}(x,y)).
/// $$
/// - If $\ln|\mathrm{B}(x,y)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
///   to be 0.
/// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, then $|\varepsilon| < 2^{\lfloor\log_2
///   |\ln|\mathrm{B}(x,y)||\rfloor-p}$.
///
/// Here $p$ is the precision of the output (typically 24 if `T` is a [`f32`] and 53 if `T` is a
/// [`f64`], but less if the output is subnormal).
///
/// See [`Float::ln_abs_beta_prec_round`] for the definition of the beta function.
///
/// Special cases:
/// - $f(\text{NaN},x)=f(x,\text{NaN})=f(-\infty,x)=f(x,-\infty)=(\text{NaN},\text{true})$
/// - $f(\infty,x)=f(x,\infty)=(-\infty,\text{true})$ if $x>0$, and $(\text{NaN},\text{true})$ if
///   $x\leq 0$
/// - $f(0.0,x)=f(x,0.0)=(\infty,\text{true})$ and $f(-0.0,x)=f(x,-0.0)=(\infty,\text{false})$ if
///   $x$ is finite, nonzero, and not a negative integer
/// - $f(0.0,0.0)=(\infty,\text{true})$, $f(-0.0,-0.0)=(\infty,\text{false})$, and
///   $f(0.0,-0.0)=f(-0.0,0.0)=(\text{NaN},\text{true})$
/// - $f(x,y)=(\text{NaN},\text{true})$ if $x$ or $y$ is a negative integer
/// - $f(x,y)=(-\infty,\text{true})$ if $x+y$ is a nonpositive integer and neither $x$ nor $y$ is an
///   integer
/// - $f(1,1)=(0.0,\text{true})$
///
/// # Worst-case complexity
/// Constant time and additional memory.
///
/// # Examples
/// ```
/// use malachite_base::num::float::NiceFloat;
/// use malachite_float::float::gamma::ln_abs_beta::primitive_float_ln_abs_beta;
///
/// let (z, sign) = primitive_float_ln_abs_beta(0.75f32, -2.3);
/// assert_eq!(NiceFloat(z), NiceFloat(-0.26382142));
/// assert!(!sign);
/// let (z, sign) = primitive_float_ln_abs_beta(0.75f64, -2.3);
/// assert_eq!(NiceFloat(z), NiceFloat(-0.26382156041562654));
/// assert!(!sign);
/// ```
#[allow(clippy::type_repetition_in_bounds)]
#[inline]
pub fn primitive_float_ln_abs_beta<T: PrimitiveFloat>(x: T, y: T) -> (T, bool)
where
    Float: From<T> + PartialOrd<T>,
    for<'a> T: ExactFrom<&'a Float> + RoundingFrom<&'a Float>,
{
    let sign = Cell::new(true);
    let z = emulate_float_float_to_float_fn(
        |x, y, prec| {
            let (z, s, o) = x.ln_abs_beta_prec(y, prec);
            sign.set(s);
            (z, o)
        },
        x,
        y,
    );
    (z, sign.get())
}

/// Computes $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the beta function, of
/// two [`Rational`]s, returning the result as a primitive float.
///
/// $$
/// f(x,y) = (\ln|\mathrm{B}(x,y)|+\varepsilon, \operatorname{sgn} \mathrm{B}(x,y)).
/// $$
/// - If $\ln|\mathrm{B}(x,y)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
///   to be 0.
/// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, then $|\varepsilon| < 2^{\lfloor\log_2
///   |\ln|\mathrm{B}(x,y)||\rfloor-p}$.
///
/// Here $p$ is the precision of the output (typically 24 if `T` is a [`f32`] and 53 if `T` is a
/// [`f64`], but less if the output is subnormal).
///
/// See [`Float::ln_abs_beta_prec_round`] for the definition of the beta function.
///
/// Special cases:
/// - $f(0,x)=f(x,0)=(\infty,\text{true})$ if $x$ is not a negative integer
/// - $f(x,y)=(\text{NaN},\text{true})$ if $x$ or $y$ is a negative integer
/// - $f(x,y)=(-\infty,\text{true})$ if $x+y$ is a nonpositive integer and neither $x$ nor $y$ is an
///   integer
/// - $f(1,1)=(0.0,\text{true})$
///
/// # Worst-case complexity
/// $T(n) = O(n^3 \log n)$
///
/// $M(n) = O(n^2 \log n)$
///
/// where $T$ is time, $M$ is additional memory, and $n$ is `max(x.significant_bits(),
/// y.significant_bits())`.
///
/// # Examples
/// ```
/// use malachite_base::num::float::NiceFloat;
/// use malachite_float::float::gamma::ln_abs_beta::primitive_float_ln_abs_beta_rational;
/// use malachite_q::Rational;
///
/// let x = Rational::from_signeds(2, 3);
/// let y = Rational::from_signeds(-7, 5);
/// let (z, sign) = primitive_float_ln_abs_beta_rational::<f32>(&x, &y);
/// assert_eq!(NiceFloat(z), NiceFloat(-0.2488107));
/// assert!(!sign);
/// let (z, sign) = primitive_float_ln_abs_beta_rational::<f64>(&x, &y);
/// assert_eq!(NiceFloat(z), NiceFloat(-0.2488106912527692));
/// assert!(!sign);
/// ```
#[allow(clippy::type_repetition_in_bounds)]
#[inline]
pub fn primitive_float_ln_abs_beta_rational<T: PrimitiveFloat>(
    x: &Rational,
    y: &Rational,
) -> (T, bool)
where
    Float: PartialOrd<T>,
    for<'a> T: ExactFrom<&'a Float> + RoundingFrom<&'a Float>,
{
    let sign = Cell::new(true);
    let z = emulate_rational_rational_to_float_fn(
        |x, y, prec| {
            let (z, s, o) = Float::ln_abs_beta_rational_prec_ref_ref(x, y, prec);
            sign.set(s);
            (z, o)
        },
        x,
        y,
    );
    (z, sign.get())
}
