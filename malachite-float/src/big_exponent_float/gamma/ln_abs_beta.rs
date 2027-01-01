// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::big_exponent_float::gamma::ln_beta::{
    ln_beta_big_exponent_float_rational_helper, ln_beta_helper, ln_beta_rational_helper,
};
use core::cmp::Ordering;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_q::Rational;

#[inline]
fn ln_abs_beta_prec_round_helper(
    x: &BigExponentFloat,
    y: &BigExponentFloat,
    prec: u64,
    rm: RoundingMode,
) -> (BigExponentFloat, bool, Ordering) {
    ln_beta_helper(true, x, y, prec, rm)
}

#[inline]
fn ln_abs_beta_big_exponent_float_rational_prec_round_helper(
    x: &BigExponentFloat,
    y: &Rational,
    prec: u64,
    rm: RoundingMode,
) -> (BigExponentFloat, bool, Ordering) {
    ln_beta_big_exponent_float_rational_helper(true, x, y, prec, rm)
}

#[inline]
fn ln_abs_beta_rational_prec_round_helper(
    x: &Rational,
    y: &Rational,
    prec: u64,
    rm: RoundingMode,
) -> (BigExponentFloat, bool, Ordering) {
    ln_beta_rational_helper(true, x, y, prec, rm)
}

impl BigExponentFloat {
    /// Computes $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the beta function,
    /// of two [`BigExponentFloat`]s, rounding the result to the specified precision and with the
    /// specified rounding mode. Both [`BigExponentFloat`]s are taken by value. The sign of
    /// $\mathrm{B}(x,y)$ (`true` if it is positive) and an [`Ordering`] are also returned, the
    /// latter indicating whether the rounded value is less than, equal to, or greater than the
    /// exact value. Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever this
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
    /// - $f(0,x,p,m)=f(x,0,p,m)=(\infty,\text{true})$ if $x$ is finite and not a negative integer
    /// - $f(x,y,p,m)=(\text{NaN},\text{true})$ if $x$ or $y$ is a negative integer
    /// - $f(x,y,p,m)=(-\infty,\text{true})$ if $x+y$ is a nonpositive integer and neither $x$ nor
    ///   $y$ is an integer
    /// - $f(1,1,p,m)=(0,\text{true})$
    ///
    /// The result is correctly rounded. Finding it takes the logarithm not to be a rounding
    /// boundary, which is a number with at most `prec + 1` significant bits. This is known if $x$
    /// or $y$ is an integer: then the beta function is rational, and its logarithm is 0 or
    /// irrational. Nothing suggests that it ever fails, but it has not been proven for all $x$ and
    /// $y$, and this function would not terminate if it did fail.
    ///
    /// If you know you'll be using `Nearest`, consider using [`BigExponentFloat::ln_abs_beta_prec`]
    /// instead.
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
    /// use malachite_float::BigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = BigExponentFloat::from_str("0.75").unwrap();
    /// let y = BigExponentFloat::from_str("-2.3").unwrap();
    ///
    /// let (z, sign, o) = x.clone().ln_abs_beta_prec_round(y.clone(), 5, Floor);
    /// assert_eq!(z.to_string(), "-0.31");
    /// assert!(!sign);
    /// assert_eq!(o, Less);
    ///
    /// let (z, sign, o) = x.clone().ln_abs_beta_prec_round(y.clone(), 20, Ceiling);
    /// assert_eq!(z.to_string(), "-0.3020430");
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
    /// of two [`BigExponentFloat`]s, rounding the result to the specified precision and with the
    /// specified rounding mode. The first [`BigExponentFloat`] is taken by value and the second by
    /// reference. The sign of $\mathrm{B}(x,y)$ (`true` if it is positive) and an [`Ordering`] are
    /// also returned, the latter indicating whether the rounded value is less than, equal to, or
    /// greater than the exact value. Although `NaN`s are not comparable to any
    /// [`BigExponentFloat`], whenever this function returns a `NaN` it also returns `Equal`.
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
    /// See [`BigExponentFloat::ln_abs_beta_prec_round`] for the definition of the beta function and
    /// the special cases.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::ln_abs_beta_prec_val_ref`] instead.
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
    /// use malachite_float::BigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = BigExponentFloat::from_str("0.75").unwrap();
    /// let y = BigExponentFloat::from_str("-2.3").unwrap();
    ///
    /// let (z, sign, o) = x.clone().ln_abs_beta_prec_round_val_ref(&y, 5, Floor);
    /// assert_eq!(z.to_string(), "-0.31");
    /// assert!(!sign);
    /// assert_eq!(o, Less);
    ///
    /// let (z, sign, o) = x.clone().ln_abs_beta_prec_round_val_ref(&y, 20, Ceiling);
    /// assert_eq!(z.to_string(), "-0.3020430");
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
    /// of two [`BigExponentFloat`]s, rounding the result to the specified precision and with the
    /// specified rounding mode. The first [`BigExponentFloat`] is taken by reference and the second
    /// by value. The sign of $\mathrm{B}(x,y)$ (`true` if it is positive) and an [`Ordering`] are
    /// also returned, the latter indicating whether the rounded value is less than, equal to, or
    /// greater than the exact value. Although `NaN`s are not comparable to any
    /// [`BigExponentFloat`], whenever this function returns a `NaN` it also returns `Equal`.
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
    /// See [`BigExponentFloat::ln_abs_beta_prec_round`] for the definition of the beta function and
    /// the special cases.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::ln_abs_beta_prec_ref_val`] instead.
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
    /// use malachite_float::BigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = BigExponentFloat::from_str("0.75").unwrap();
    /// let y = BigExponentFloat::from_str("-2.3").unwrap();
    ///
    /// let (z, sign, o) = x.ln_abs_beta_prec_round_ref_val(y.clone(), 5, Floor);
    /// assert_eq!(z.to_string(), "-0.31");
    /// assert!(!sign);
    /// assert_eq!(o, Less);
    ///
    /// let (z, sign, o) = x.ln_abs_beta_prec_round_ref_val(y.clone(), 20, Ceiling);
    /// assert_eq!(z.to_string(), "-0.3020430");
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
    /// of two [`BigExponentFloat`]s, rounding the result to the specified precision and with the
    /// specified rounding mode. Both [`BigExponentFloat`]s are taken by reference. The sign of
    /// $\mathrm{B}(x,y)$ (`true` if it is positive) and an [`Ordering`] are also returned, the
    /// latter indicating whether the rounded value is less than, equal to, or greater than the
    /// exact value. Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever this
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
    /// See [`BigExponentFloat::ln_abs_beta_prec_round`] for the definition of the beta function and
    /// the special cases.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::ln_abs_beta_prec_ref_ref`] instead.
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
    /// use malachite_float::BigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = BigExponentFloat::from_str("0.75").unwrap();
    /// let y = BigExponentFloat::from_str("-2.3").unwrap();
    ///
    /// let (z, sign, o) = x.ln_abs_beta_prec_round_ref_ref(&y, 5, Floor);
    /// assert_eq!(z.to_string(), "-0.31");
    /// assert!(!sign);
    /// assert_eq!(o, Less);
    ///
    /// let (z, sign, o) = x.ln_abs_beta_prec_round_ref_ref(&y, 20, Ceiling);
    /// assert_eq!(z.to_string(), "-0.3020430");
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

    /// Replaces a [`BigExponentFloat`] with $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute
    /// value of the beta function of it and another [`BigExponentFloat`], rounding the result to
    /// the specified precision and with the specified rounding mode. The [`BigExponentFloat`] on
    /// the right-hand side is taken by value. The sign of $\mathrm{B}(x,y)$ (`true` if it is
    /// positive) and an [`Ordering`] are returned, the latter indicating whether the rounded value
    /// is less than, equal to, or greater than the exact value. Although `NaN`s are not comparable
    /// to any [`BigExponentFloat`], whenever this function sets the [`BigExponentFloat`] to `NaN`
    /// it also returns `Equal`.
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
    /// See [`BigExponentFloat::ln_abs_beta_prec_round`] for the definition of the beta function and
    /// the special cases.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::ln_abs_beta_prec_assign`] instead.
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
    /// use malachite_float::BigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = BigExponentFloat::from_str("-2.3").unwrap();
    ///
    /// let mut x = BigExponentFloat::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.ln_abs_beta_prec_round_assign(y.clone(), 5, Floor),
    ///     (false, Less)
    /// );
    /// assert_eq!(x.to_string(), "-0.31");
    ///
    /// let mut x = BigExponentFloat::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.ln_abs_beta_prec_round_assign(y.clone(), 20, Ceiling),
    ///     (false, Greater)
    /// );
    /// assert_eq!(x.to_string(), "-0.3020430");
    ///
    /// let mut x = BigExponentFloat::from_str("0.75").unwrap();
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

    /// Replaces a [`BigExponentFloat`] with $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute
    /// value of the beta function of it and another [`BigExponentFloat`], rounding the result to
    /// the specified precision and with the specified rounding mode. The [`BigExponentFloat`] on
    /// the right-hand side is taken by reference. The sign of $\mathrm{B}(x,y)$ (`true` if it is
    /// positive) and an [`Ordering`] are returned, the latter indicating whether the rounded value
    /// is less than, equal to, or greater than the exact value. Although `NaN`s are not comparable
    /// to any [`BigExponentFloat`], whenever this function sets the [`BigExponentFloat`] to `NaN`
    /// it also returns `Equal`.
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
    /// See [`BigExponentFloat::ln_abs_beta_prec_round`] for the definition of the beta function and
    /// the special cases.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::ln_abs_beta_prec_assign_ref`] instead.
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
    /// use malachite_float::BigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = BigExponentFloat::from_str("-2.3").unwrap();
    ///
    /// let mut x = BigExponentFloat::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.ln_abs_beta_prec_round_assign_ref(&y, 5, Floor),
    ///     (false, Less)
    /// );
    /// assert_eq!(x.to_string(), "-0.31");
    ///
    /// let mut x = BigExponentFloat::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.ln_abs_beta_prec_round_assign_ref(&y, 20, Ceiling),
    ///     (false, Greater)
    /// );
    /// assert_eq!(x.to_string(), "-0.3020430");
    ///
    /// let mut x = BigExponentFloat::from_str("0.75").unwrap();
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
    /// of two [`BigExponentFloat`]s, rounding the result to the nearest value of the specified
    /// precision. Both [`BigExponentFloat`]s are taken by value. The sign of $\mathrm{B}(x,y)$
    /// (`true` if it is positive) and an [`Ordering`] are also returned, the latter indicating
    /// whether the rounded value is less than, equal to, or greater than the exact value. Although
    /// `NaN`s are not comparable to any [`BigExponentFloat`], whenever this function returns a
    /// `NaN` it also returns `Equal`.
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
    /// See [`BigExponentFloat::ln_abs_beta_prec_round`] for the definition of the beta function and
    /// the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::ln_abs_beta_prec_round`] instead.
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
    /// use malachite_float::BigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = BigExponentFloat::from_str("0.75").unwrap();
    /// let y = BigExponentFloat::from_str("-2.3").unwrap();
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
    /// of two [`BigExponentFloat`]s, rounding the result to the nearest value of the specified
    /// precision. The first [`BigExponentFloat`] is taken by value and the second by reference. The
    /// sign of $\mathrm{B}(x,y)$ (`true` if it is positive) and an [`Ordering`] are also returned,
    /// the latter indicating whether the rounded value is less than, equal to, or greater than the
    /// exact value. Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever this
    /// function returns a `NaN` it also returns `Equal`.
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
    /// See [`BigExponentFloat::ln_abs_beta_prec_round`] for the definition of the beta function and
    /// the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::ln_abs_beta_prec_round_val_ref`] instead.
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
    /// use malachite_float::BigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = BigExponentFloat::from_str("0.75").unwrap();
    /// let y = BigExponentFloat::from_str("-2.3").unwrap();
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
    /// of two [`BigExponentFloat`]s, rounding the result to the nearest value of the specified
    /// precision. The first [`BigExponentFloat`] is taken by reference and the second by value. The
    /// sign of $\mathrm{B}(x,y)$ (`true` if it is positive) and an [`Ordering`] are also returned,
    /// the latter indicating whether the rounded value is less than, equal to, or greater than the
    /// exact value. Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever this
    /// function returns a `NaN` it also returns `Equal`.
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
    /// See [`BigExponentFloat::ln_abs_beta_prec_round`] for the definition of the beta function and
    /// the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::ln_abs_beta_prec_round_ref_val`] instead.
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
    /// use malachite_float::BigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = BigExponentFloat::from_str("0.75").unwrap();
    /// let y = BigExponentFloat::from_str("-2.3").unwrap();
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
    /// of two [`BigExponentFloat`]s, rounding the result to the nearest value of the specified
    /// precision. Both [`BigExponentFloat`]s are taken by reference. The sign of $\mathrm{B}(x,y)$
    /// (`true` if it is positive) and an [`Ordering`] are also returned, the latter indicating
    /// whether the rounded value is less than, equal to, or greater than the exact value. Although
    /// `NaN`s are not comparable to any [`BigExponentFloat`], whenever this function returns a
    /// `NaN` it also returns `Equal`.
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
    /// See [`BigExponentFloat::ln_abs_beta_prec_round`] for the definition of the beta function and
    /// the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::ln_abs_beta_prec_round_ref_ref`] instead.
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
    /// use malachite_float::BigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = BigExponentFloat::from_str("0.75").unwrap();
    /// let y = BigExponentFloat::from_str("-2.3").unwrap();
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

    /// Replaces a [`BigExponentFloat`] with $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute
    /// value of the beta function of it and another [`BigExponentFloat`], rounding the result to
    /// the nearest value of the specified precision. The [`BigExponentFloat`] on the right-hand
    /// side is taken by value. The sign of $\mathrm{B}(x,y)$ (`true` if it is positive) and an
    /// [`Ordering`] are returned, the latter indicating whether the rounded value is less than,
    /// equal to, or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`BigExponentFloat`], whenever this function sets the [`BigExponentFloat`] to `NaN` it also
    /// returns `Equal`.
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
    /// See [`BigExponentFloat::ln_abs_beta_prec_round`] for the definition of the beta function and
    /// the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::ln_abs_beta_prec_round_assign`] instead.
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
    /// use malachite_float::BigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = BigExponentFloat::from_str("-2.3").unwrap();
    ///
    /// let mut x = BigExponentFloat::from_str("0.75").unwrap();
    /// assert_eq!(x.ln_abs_beta_prec_assign(y.clone(), 5), (false, Greater));
    /// assert_eq!(x.to_string(), "-0.297");
    ///
    /// let mut x = BigExponentFloat::from_str("0.75").unwrap();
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

    /// Replaces a [`BigExponentFloat`] with $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute
    /// value of the beta function of it and another [`BigExponentFloat`], rounding the result to
    /// the nearest value of the specified precision. The [`BigExponentFloat`] on the right-hand
    /// side is taken by reference. The sign of $\mathrm{B}(x,y)$ (`true` if it is positive) and an
    /// [`Ordering`] are returned, the latter indicating whether the rounded value is less than,
    /// equal to, or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`BigExponentFloat`], whenever this function sets the [`BigExponentFloat`] to `NaN` it also
    /// returns `Equal`.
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
    /// See [`BigExponentFloat::ln_abs_beta_prec_round`] for the definition of the beta function and
    /// the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::ln_abs_beta_prec_round_assign_ref`] instead.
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
    /// use malachite_float::BigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = BigExponentFloat::from_str("-2.3").unwrap();
    ///
    /// let mut x = BigExponentFloat::from_str("0.75").unwrap();
    /// assert_eq!(x.ln_abs_beta_prec_assign_ref(&y, 5), (false, Greater));
    /// assert_eq!(x.to_string(), "-0.297");
    ///
    /// let mut x = BigExponentFloat::from_str("0.75").unwrap();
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
    /// of two [`Rational`]s, rounding the result to the specified precision and with the specified
    /// rounding mode, and returning the result as a [`BigExponentFloat`]. Both [`Rational`]s are
    /// taken by value. The sign of $\mathrm{B}(x,y)$ (`true` if it is positive) and an [`Ordering`]
    /// are also returned, the latter indicating whether the rounded value is less than, equal to,
    /// or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`BigExponentFloat`], whenever this function returns a `NaN` it also returns `Equal`.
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
    /// - $f(1,1,p,m)=(0,\text{true})$
    ///
    /// The result is correctly rounded. Finding it takes the logarithm not to be a rounding
    /// boundary, which is a number with at most `prec + 1` significant bits. This is known if $x$
    /// or $y$ is an integer: then the beta function is rational, and its logarithm is 0 or
    /// irrational. Nothing suggests that it ever fails, but it has not been proven for all $x$ and
    /// $y$, and this function would not terminate if it did fail.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::ln_abs_beta_rational_prec`] instead.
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
    /// use malachite_float::BigExponentFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("2/3").unwrap();
    /// let y = Rational::from_str("-7/5").unwrap();
    ///
    /// let (z, sign, o) =
    ///     BigExponentFloat::ln_abs_beta_rational_prec_round(x.clone(), y.clone(), 5, Floor);
    /// assert_eq!(z.to_string(), "-0.25");
    /// assert!(!sign);
    /// assert_eq!(o, Less);
    ///
    /// let (z, sign, o) =
    ///     BigExponentFloat::ln_abs_beta_rational_prec_round(x.clone(), y.clone(), 20, Ceiling);
    /// assert_eq!(z.to_string(), "-0.24881053");
    /// assert!(!sign);
    /// assert_eq!(o, Greater);
    ///
    /// let (z, sign, o) = BigExponentFloat::ln_abs_beta_rational_prec_round(x, y, 20, Nearest);
    /// assert_eq!(z.to_string(), "-0.2488108");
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
    /// rounding mode, and returning the result as a [`BigExponentFloat`]. The first [`Rational`] is
    /// taken by value and the second by reference. The sign of $\mathrm{B}(x,y)$ (`true` if it is
    /// positive) and an [`Ordering`] are also returned, the latter indicating whether the rounded
    /// value is less than, equal to, or greater than the exact value. Although `NaN`s are not
    /// comparable to any [`BigExponentFloat`], whenever this function returns a `NaN` it also
    /// returns `Equal`.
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
    /// See [`BigExponentFloat::ln_abs_beta_rational_prec_round`] for the definition of the beta
    /// function and the special cases.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::ln_abs_beta_rational_prec_val_ref`] instead.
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
    /// use malachite_float::BigExponentFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("2/3").unwrap();
    /// let y = Rational::from_str("-7/5").unwrap();
    ///
    /// let (z, sign, o) =
    ///     BigExponentFloat::ln_abs_beta_rational_prec_round_val_ref(x.clone(), &y, 5, Floor);
    /// assert_eq!(z.to_string(), "-0.25");
    /// assert!(!sign);
    /// assert_eq!(o, Less);
    ///
    /// let (z, sign, o) =
    ///     BigExponentFloat::ln_abs_beta_rational_prec_round_val_ref(x.clone(), &y, 20, Ceiling);
    /// assert_eq!(z.to_string(), "-0.24881053");
    /// assert!(!sign);
    /// assert_eq!(o, Greater);
    ///
    /// let (z, sign, o) =
    ///     BigExponentFloat::ln_abs_beta_rational_prec_round_val_ref(x, &y, 20, Nearest);
    /// assert_eq!(z.to_string(), "-0.2488108");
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
    /// rounding mode, and returning the result as a [`BigExponentFloat`]. The first [`Rational`] is
    /// taken by reference and the second by value. The sign of $\mathrm{B}(x,y)$ (`true` if it is
    /// positive) and an [`Ordering`] are also returned, the latter indicating whether the rounded
    /// value is less than, equal to, or greater than the exact value. Although `NaN`s are not
    /// comparable to any [`BigExponentFloat`], whenever this function returns a `NaN` it also
    /// returns `Equal`.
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
    /// See [`BigExponentFloat::ln_abs_beta_rational_prec_round`] for the definition of the beta
    /// function and the special cases.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::ln_abs_beta_rational_prec_ref_val`] instead.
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
    /// use malachite_float::BigExponentFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("2/3").unwrap();
    /// let y = Rational::from_str("-7/5").unwrap();
    ///
    /// let (z, sign, o) =
    ///     BigExponentFloat::ln_abs_beta_rational_prec_round_ref_val(&x, y.clone(), 5, Floor);
    /// assert_eq!(z.to_string(), "-0.25");
    /// assert!(!sign);
    /// assert_eq!(o, Less);
    ///
    /// let (z, sign, o) =
    ///     BigExponentFloat::ln_abs_beta_rational_prec_round_ref_val(&x, y.clone(), 20, Ceiling);
    /// assert_eq!(z.to_string(), "-0.24881053");
    /// assert!(!sign);
    /// assert_eq!(o, Greater);
    ///
    /// let (z, sign, o) =
    ///     BigExponentFloat::ln_abs_beta_rational_prec_round_ref_val(&x, y, 20, Nearest);
    /// assert_eq!(z.to_string(), "-0.2488108");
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
    /// rounding mode, and returning the result as a [`BigExponentFloat`]. Both [`Rational`]s are
    /// taken by reference. The sign of $\mathrm{B}(x,y)$ (`true` if it is positive) and an
    /// [`Ordering`] are also returned, the latter indicating whether the rounded value is less
    /// than, equal to, or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`BigExponentFloat`], whenever this function returns a `NaN` it also returns `Equal`.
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
    /// See [`BigExponentFloat::ln_abs_beta_rational_prec_round`] for the definition of the beta
    /// function and the special cases.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::ln_abs_beta_rational_prec_ref_ref`] instead.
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
    /// use malachite_float::BigExponentFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("2/3").unwrap();
    /// let y = Rational::from_str("-7/5").unwrap();
    ///
    /// let (z, sign, o) =
    ///     BigExponentFloat::ln_abs_beta_rational_prec_round_ref_ref(&x, &y, 5, Floor);
    /// assert_eq!(z.to_string(), "-0.25");
    /// assert!(!sign);
    /// assert_eq!(o, Less);
    ///
    /// let (z, sign, o) =
    ///     BigExponentFloat::ln_abs_beta_rational_prec_round_ref_ref(&x, &y, 20, Ceiling);
    /// assert_eq!(z.to_string(), "-0.24881053");
    /// assert!(!sign);
    /// assert_eq!(o, Greater);
    ///
    /// let (z, sign, o) =
    ///     BigExponentFloat::ln_abs_beta_rational_prec_round_ref_ref(&x, &y, 20, Nearest);
    /// assert_eq!(z.to_string(), "-0.2488108");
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
    /// and returning the result as a [`BigExponentFloat`]. Both [`Rational`]s are taken by value.
    /// The sign of $\mathrm{B}(x,y)$ (`true` if it is positive) and an [`Ordering`] are also
    /// returned, the latter indicating whether the rounded value is less than, equal to, or greater
    /// than the exact value. Although `NaN`s are not comparable to any [`BigExponentFloat`],
    /// whenever this function returns a `NaN` it also returns `Equal`.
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
    /// See [`BigExponentFloat::ln_abs_beta_rational_prec_round`] for the definition of the beta
    /// function and the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::ln_abs_beta_rational_prec_round`] instead.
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
    /// use malachite_float::BigExponentFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("2/3").unwrap();
    /// let y = Rational::from_str("-7/5").unwrap();
    ///
    /// let (z, sign, o) = BigExponentFloat::ln_abs_beta_rational_prec(x.clone(), y.clone(), 5);
    /// assert_eq!(z.to_string(), "-0.25");
    /// assert!(!sign);
    /// assert_eq!(o, Less);
    ///
    /// let (z, sign, o) = BigExponentFloat::ln_abs_beta_rational_prec(x, y, 20);
    /// assert_eq!(z.to_string(), "-0.2488108");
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
    /// and returning the result as a [`BigExponentFloat`]. The first [`Rational`] is taken by value
    /// and the second by reference. The sign of $\mathrm{B}(x,y)$ (`true` if it is positive) and an
    /// [`Ordering`] are also returned, the latter indicating whether the rounded value is less
    /// than, equal to, or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`BigExponentFloat`], whenever this function returns a `NaN` it also returns `Equal`.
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
    /// See [`BigExponentFloat::ln_abs_beta_rational_prec_round`] for the definition of the beta
    /// function and the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::ln_abs_beta_rational_prec_round_val_ref`] instead.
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
    /// use malachite_float::BigExponentFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("2/3").unwrap();
    /// let y = Rational::from_str("-7/5").unwrap();
    ///
    /// let (z, sign, o) = BigExponentFloat::ln_abs_beta_rational_prec_val_ref(x.clone(), &y, 5);
    /// assert_eq!(z.to_string(), "-0.25");
    /// assert!(!sign);
    /// assert_eq!(o, Less);
    ///
    /// let (z, sign, o) = BigExponentFloat::ln_abs_beta_rational_prec_val_ref(x, &y, 20);
    /// assert_eq!(z.to_string(), "-0.2488108");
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
    /// and returning the result as a [`BigExponentFloat`]. The first [`Rational`] is taken by
    /// reference and the second by value. The sign of $\mathrm{B}(x,y)$ (`true` if it is positive)
    /// and an [`Ordering`] are also returned, the latter indicating whether the rounded value is
    /// less than, equal to, or greater than the exact value. Although `NaN`s are not comparable to
    /// any [`BigExponentFloat`], whenever this function returns a `NaN` it also returns `Equal`.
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
    /// See [`BigExponentFloat::ln_abs_beta_rational_prec_round`] for the definition of the beta
    /// function and the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::ln_abs_beta_rational_prec_round_ref_val`] instead.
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
    /// use malachite_float::BigExponentFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("2/3").unwrap();
    /// let y = Rational::from_str("-7/5").unwrap();
    ///
    /// let (z, sign, o) = BigExponentFloat::ln_abs_beta_rational_prec_ref_val(&x, y.clone(), 5);
    /// assert_eq!(z.to_string(), "-0.25");
    /// assert!(!sign);
    /// assert_eq!(o, Less);
    ///
    /// let (z, sign, o) = BigExponentFloat::ln_abs_beta_rational_prec_ref_val(&x, y, 20);
    /// assert_eq!(z.to_string(), "-0.2488108");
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
    /// and returning the result as a [`BigExponentFloat`]. Both [`Rational`]s are taken by
    /// reference. The sign of $\mathrm{B}(x,y)$ (`true` if it is positive) and an [`Ordering`] are
    /// also returned, the latter indicating whether the rounded value is less than, equal to, or
    /// greater than the exact value. Although `NaN`s are not comparable to any
    /// [`BigExponentFloat`], whenever this function returns a `NaN` it also returns `Equal`.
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
    /// See [`BigExponentFloat::ln_abs_beta_rational_prec_round`] for the definition of the beta
    /// function and the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::ln_abs_beta_rational_prec_round_ref_ref`] instead.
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
    /// use malachite_float::BigExponentFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("2/3").unwrap();
    /// let y = Rational::from_str("-7/5").unwrap();
    ///
    /// let (z, sign, o) = BigExponentFloat::ln_abs_beta_rational_prec_ref_ref(&x, &y, 5);
    /// assert_eq!(z.to_string(), "-0.25");
    /// assert!(!sign);
    /// assert_eq!(o, Less);
    ///
    /// let (z, sign, o) = BigExponentFloat::ln_abs_beta_rational_prec_ref_ref(&x, &y, 20);
    /// assert_eq!(z.to_string(), "-0.2488108");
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
    /// of a [`BigExponentFloat`] and a [`Rational`], rounding the result to the specified precision
    /// and with the specified rounding mode. Both the [`BigExponentFloat`] and the [`Rational`] are
    /// taken by value. The sign of $\mathrm{B}(x,y)$ (`true` if it is positive) and an [`Ordering`]
    /// are also returned, the latter indicating whether the rounded value is less than, equal to,
    /// or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`BigExponentFloat`], whenever this function returns a `NaN` it also returns `Equal`.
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
    /// - $f(0,x,p,m)=f(x,0,p,m)=(\infty,\text{true})$ if $x$ is finite and not a negative integer
    /// - $f(x,y,p,m)=(\text{NaN},\text{true})$ if $x$ or $y$ is a negative integer
    /// - $f(x,y,p,m)=(-\infty,\text{true})$ if $x+y$ is a nonpositive integer and neither $x$ nor
    ///   $y$ is an integer
    /// - $f(1,1,p,m)=(0,\text{true})$
    ///
    /// The result is correctly rounded. Finding it takes the logarithm not to be a rounding
    /// boundary, which is a number with at most `prec + 1` significant bits. This is known if $x$
    /// or $y$ is an integer: then the beta function is rational, and its logarithm is 0 or
    /// irrational. Nothing suggests that it ever fails, but it has not been proven for all $x$ and
    /// $y$, and this function would not terminate if it did fail.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::ln_abs_beta_big_exponent_float_rational_prec`] instead.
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
    /// use malachite_float::BigExponentFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = BigExponentFloat::from_str("0.75").unwrap();
    /// let y = Rational::from_str("-7/3").unwrap();
    ///
    /// let (z, sign, o) = x
    ///     .clone()
    ///     .ln_abs_beta_big_exponent_float_rational_prec_round(y.clone(), 5, Floor);
    /// assert_eq!(z.to_string(), "-0.38");
    /// assert!(!sign);
    /// assert_eq!(o, Less);
    ///
    /// let (z, sign, o) = x
    ///     .clone()
    ///     .ln_abs_beta_big_exponent_float_rational_prec_round(y.clone(), 20, Ceiling);
    /// assert_eq!(z.to_string(), "-0.36437464");
    /// assert!(!sign);
    /// assert_eq!(o, Greater);
    ///
    /// let (z, sign, o) = x.ln_abs_beta_big_exponent_float_rational_prec_round(y, 20, Nearest);
    /// assert_eq!(z.to_string(), "-0.3643751");
    /// assert!(!sign);
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_abs_beta_big_exponent_float_rational_prec_round(
        self,
        other: Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, bool, Ordering) {
        ln_abs_beta_big_exponent_float_rational_prec_round_helper(&self, &other, prec, rm)
    }

    /// Computes $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the beta function,
    /// of a [`BigExponentFloat`] and a [`Rational`], rounding the result to the specified precision
    /// and with the specified rounding mode. The [`BigExponentFloat`] is taken by value and the
    /// [`Rational`] by reference. The sign of $\mathrm{B}(x,y)$ (`true` if it is positive) and an
    /// [`Ordering`] are also returned, the latter indicating whether the rounded value is less
    /// than, equal to, or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`BigExponentFloat`], whenever this function returns a `NaN` it also returns `Equal`.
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
    /// See [`BigExponentFloat::ln_abs_beta_big_exponent_float_rational_prec_round`] for the
    /// definition of the beta function and the special cases.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::ln_abs_beta_big_exponent_float_rational_prec_val_ref`] instead.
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
    /// use malachite_float::BigExponentFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = BigExponentFloat::from_str("0.75").unwrap();
    /// let y = Rational::from_str("-7/3").unwrap();
    ///
    /// let (z, sign, o) = x
    ///     .clone()
    ///     .ln_abs_beta_big_exponent_float_rational_prec_round_val_ref(&y, 5, Floor);
    /// assert_eq!(z.to_string(), "-0.38");
    /// assert!(!sign);
    /// assert_eq!(o, Less);
    ///
    /// let (z, sign, o) = x
    ///     .clone()
    ///     .ln_abs_beta_big_exponent_float_rational_prec_round_val_ref(&y, 20, Ceiling);
    /// assert_eq!(z.to_string(), "-0.36437464");
    /// assert!(!sign);
    /// assert_eq!(o, Greater);
    ///
    /// let (z, sign, o) =
    ///     x.ln_abs_beta_big_exponent_float_rational_prec_round_val_ref(&y, 20, Nearest);
    /// assert_eq!(z.to_string(), "-0.3643751");
    /// assert!(!sign);
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn ln_abs_beta_big_exponent_float_rational_prec_round_val_ref(
        self,
        other: &Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, bool, Ordering) {
        ln_abs_beta_big_exponent_float_rational_prec_round_helper(&self, other, prec, rm)
    }

    /// Computes $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the beta function,
    /// of a [`BigExponentFloat`] and a [`Rational`], rounding the result to the specified precision
    /// and with the specified rounding mode. The [`BigExponentFloat`] is taken by reference and the
    /// [`Rational`] by value. The sign of $\mathrm{B}(x,y)$ (`true` if it is positive) and an
    /// [`Ordering`] are also returned, the latter indicating whether the rounded value is less
    /// than, equal to, or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`BigExponentFloat`], whenever this function returns a `NaN` it also returns `Equal`.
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
    /// See [`BigExponentFloat::ln_abs_beta_big_exponent_float_rational_prec_round`] for the
    /// definition of the beta function and the special cases.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::ln_abs_beta_big_exponent_float_rational_prec_ref_val`] instead.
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
    /// use malachite_float::BigExponentFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = BigExponentFloat::from_str("0.75").unwrap();
    /// let y = Rational::from_str("-7/3").unwrap();
    ///
    /// let (z, sign, o) =
    ///     x.ln_abs_beta_big_exponent_float_rational_prec_round_ref_val(y.clone(), 5, Floor);
    /// assert_eq!(z.to_string(), "-0.38");
    /// assert!(!sign);
    /// assert_eq!(o, Less);
    ///
    /// let (z, sign, o) =
    ///     x.ln_abs_beta_big_exponent_float_rational_prec_round_ref_val(y.clone(), 20, Ceiling);
    /// assert_eq!(z.to_string(), "-0.36437464");
    /// assert!(!sign);
    /// assert_eq!(o, Greater);
    ///
    /// let (z, sign, o) =
    ///     x.ln_abs_beta_big_exponent_float_rational_prec_round_ref_val(y, 20, Nearest);
    /// assert_eq!(z.to_string(), "-0.3643751");
    /// assert!(!sign);
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_abs_beta_big_exponent_float_rational_prec_round_ref_val(
        &self,
        other: Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, bool, Ordering) {
        ln_abs_beta_big_exponent_float_rational_prec_round_helper(self, &other, prec, rm)
    }

    /// Computes $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the beta function,
    /// of a [`BigExponentFloat`] and a [`Rational`], rounding the result to the specified precision
    /// and with the specified rounding mode. Both the [`BigExponentFloat`] and the [`Rational`] are
    /// taken by reference. The sign of $\mathrm{B}(x,y)$ (`true` if it is positive) and an
    /// [`Ordering`] are also returned, the latter indicating whether the rounded value is less
    /// than, equal to, or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`BigExponentFloat`], whenever this function returns a `NaN` it also returns `Equal`.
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
    /// See [`BigExponentFloat::ln_abs_beta_big_exponent_float_rational_prec_round`] for the
    /// definition of the beta function and the special cases.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::ln_abs_beta_big_exponent_float_rational_prec_ref_ref`] instead.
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
    /// use malachite_float::BigExponentFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = BigExponentFloat::from_str("0.75").unwrap();
    /// let y = Rational::from_str("-7/3").unwrap();
    ///
    /// let (z, sign, o) =
    ///     x.ln_abs_beta_big_exponent_float_rational_prec_round_ref_ref(&y, 5, Floor);
    /// assert_eq!(z.to_string(), "-0.38");
    /// assert!(!sign);
    /// assert_eq!(o, Less);
    ///
    /// let (z, sign, o) =
    ///     x.ln_abs_beta_big_exponent_float_rational_prec_round_ref_ref(&y, 20, Ceiling);
    /// assert_eq!(z.to_string(), "-0.36437464");
    /// assert!(!sign);
    /// assert_eq!(o, Greater);
    ///
    /// let (z, sign, o) =
    ///     x.ln_abs_beta_big_exponent_float_rational_prec_round_ref_ref(&y, 20, Nearest);
    /// assert_eq!(z.to_string(), "-0.3643751");
    /// assert!(!sign);
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn ln_abs_beta_big_exponent_float_rational_prec_round_ref_ref(
        &self,
        other: &Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, bool, Ordering) {
        ln_abs_beta_big_exponent_float_rational_prec_round_helper(self, other, prec, rm)
    }

    /// Replaces a [`BigExponentFloat`] with $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute
    /// value of the beta function of it and a [`Rational`], rounding the result to the specified
    /// precision and with the specified rounding mode. The [`Rational`] is taken by value. The sign
    /// of $\mathrm{B}(x,y)$ (`true` if it is positive) and an [`Ordering`] are returned, the latter
    /// indicating whether the rounded value is less than, equal to, or greater than the exact
    /// value. Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever this
    /// function sets the [`BigExponentFloat`] to `NaN` it also returns `Equal`.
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
    /// See [`BigExponentFloat::ln_abs_beta_big_exponent_float_rational_prec_round`] for the
    /// definition of the beta function and the special cases.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::ln_abs_beta_big_exponent_float_rational_prec_assign`] instead.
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
    /// use malachite_float::BigExponentFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = Rational::from_str("-7/3").unwrap();
    ///
    /// let mut x = BigExponentFloat::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.ln_abs_beta_big_exponent_float_rational_prec_round_assign(y.clone(), 5, Floor),
    ///     (false, Less)
    /// );
    /// assert_eq!(x.to_string(), "-0.38");
    ///
    /// let mut x = BigExponentFloat::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.ln_abs_beta_big_exponent_float_rational_prec_round_assign(y.clone(), 20, Ceiling),
    ///     (false, Greater)
    /// );
    /// assert_eq!(x.to_string(), "-0.36437464");
    ///
    /// let mut x = BigExponentFloat::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.ln_abs_beta_big_exponent_float_rational_prec_round_assign(y, 20, Nearest),
    ///     (false, Less)
    /// );
    /// assert_eq!(x.to_string(), "-0.3643751");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_abs_beta_big_exponent_float_rational_prec_round_assign(
        &mut self,
        other: Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (bool, Ordering) {
        let (z, sign, o) =
            ln_abs_beta_big_exponent_float_rational_prec_round_helper(self, &other, prec, rm);
        *self = z;
        (sign, o)
    }

    /// Replaces a [`BigExponentFloat`] with $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute
    /// value of the beta function of it and a [`Rational`], rounding the result to the specified
    /// precision and with the specified rounding mode. The [`Rational`] is taken by reference. The
    /// sign of $\mathrm{B}(x,y)$ (`true` if it is positive) and an [`Ordering`] are returned, the
    /// latter indicating whether the rounded value is less than, equal to, or greater than the
    /// exact value. Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever this
    /// function sets the [`BigExponentFloat`] to `NaN` it also returns `Equal`.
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
    /// See [`BigExponentFloat::ln_abs_beta_big_exponent_float_rational_prec_round`] for the
    /// definition of the beta function and the special cases.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::ln_abs_beta_big_exponent_float_rational_prec_assign_ref`] instead.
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
    /// use malachite_float::BigExponentFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = Rational::from_str("-7/3").unwrap();
    ///
    /// let mut x = BigExponentFloat::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.ln_abs_beta_big_exponent_float_rational_prec_round_assign_ref(&y, 5, Floor),
    ///     (false, Less)
    /// );
    /// assert_eq!(x.to_string(), "-0.38");
    ///
    /// let mut x = BigExponentFloat::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.ln_abs_beta_big_exponent_float_rational_prec_round_assign_ref(&y, 20, Ceiling),
    ///     (false, Greater)
    /// );
    /// assert_eq!(x.to_string(), "-0.36437464");
    ///
    /// let mut x = BigExponentFloat::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.ln_abs_beta_big_exponent_float_rational_prec_round_assign_ref(&y, 20, Nearest),
    ///     (false, Less)
    /// );
    /// assert_eq!(x.to_string(), "-0.3643751");
    /// ```
    #[inline]
    pub fn ln_abs_beta_big_exponent_float_rational_prec_round_assign_ref(
        &mut self,
        other: &Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (bool, Ordering) {
        let (z, sign, o) =
            ln_abs_beta_big_exponent_float_rational_prec_round_helper(self, other, prec, rm);
        *self = z;
        (sign, o)
    }

    /// Computes $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the beta function,
    /// of a [`BigExponentFloat`] and a [`Rational`], rounding the result to the nearest value of
    /// the specified precision. Both the [`BigExponentFloat`] and the [`Rational`] are taken by
    /// value. The sign of $\mathrm{B}(x,y)$ (`true` if it is positive) and an [`Ordering`] are also
    /// returned, the latter indicating whether the rounded value is less than, equal to, or greater
    /// than the exact value. Although `NaN`s are not comparable to any [`BigExponentFloat`],
    /// whenever this function returns a `NaN` it also returns `Equal`.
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
    /// See [`BigExponentFloat::ln_abs_beta_big_exponent_float_rational_prec_round`] for the
    /// definition of the beta function and the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::ln_abs_beta_big_exponent_float_rational_prec_round`] instead.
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
    /// use malachite_float::BigExponentFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = BigExponentFloat::from_str("0.75").unwrap();
    /// let y = Rational::from_str("-7/3").unwrap();
    ///
    /// let (z, sign, o) = x
    ///     .clone()
    ///     .ln_abs_beta_big_exponent_float_rational_prec(y.clone(), 5);
    /// assert_eq!(z.to_string(), "-0.359");
    /// assert!(!sign);
    /// assert_eq!(o, Greater);
    ///
    /// let (z, sign, o) = x.ln_abs_beta_big_exponent_float_rational_prec(y, 20);
    /// assert_eq!(z.to_string(), "-0.3643751");
    /// assert!(!sign);
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_abs_beta_big_exponent_float_rational_prec(
        self,
        other: Rational,
        prec: u64,
    ) -> (Self, bool, Ordering) {
        ln_abs_beta_big_exponent_float_rational_prec_round_helper(&self, &other, prec, Nearest)
    }

    /// Computes $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the beta function,
    /// of a [`BigExponentFloat`] and a [`Rational`], rounding the result to the nearest value of
    /// the specified precision. The [`BigExponentFloat`] is taken by value and the [`Rational`] by
    /// reference. The sign of $\mathrm{B}(x,y)$ (`true` if it is positive) and an [`Ordering`] are
    /// also returned, the latter indicating whether the rounded value is less than, equal to, or
    /// greater than the exact value. Although `NaN`s are not comparable to any
    /// [`BigExponentFloat`], whenever this function returns a `NaN` it also returns `Equal`.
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
    /// See [`BigExponentFloat::ln_abs_beta_big_exponent_float_rational_prec_round`] for the
    /// definition of the beta function and the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::ln_abs_beta_big_exponent_float_rational_prec_round_val_ref`] instead.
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
    /// use malachite_float::BigExponentFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = BigExponentFloat::from_str("0.75").unwrap();
    /// let y = Rational::from_str("-7/3").unwrap();
    ///
    /// let (z, sign, o) = x
    ///     .clone()
    ///     .ln_abs_beta_big_exponent_float_rational_prec_val_ref(&y, 5);
    /// assert_eq!(z.to_string(), "-0.359");
    /// assert!(!sign);
    /// assert_eq!(o, Greater);
    ///
    /// let (z, sign, o) = x.ln_abs_beta_big_exponent_float_rational_prec_val_ref(&y, 20);
    /// assert_eq!(z.to_string(), "-0.3643751");
    /// assert!(!sign);
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn ln_abs_beta_big_exponent_float_rational_prec_val_ref(
        self,
        other: &Rational,
        prec: u64,
    ) -> (Self, bool, Ordering) {
        ln_abs_beta_big_exponent_float_rational_prec_round_helper(&self, other, prec, Nearest)
    }

    /// Computes $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the beta function,
    /// of a [`BigExponentFloat`] and a [`Rational`], rounding the result to the nearest value of
    /// the specified precision. The [`BigExponentFloat`] is taken by reference and the [`Rational`]
    /// by value. The sign of $\mathrm{B}(x,y)$ (`true` if it is positive) and an [`Ordering`] are
    /// also returned, the latter indicating whether the rounded value is less than, equal to, or
    /// greater than the exact value. Although `NaN`s are not comparable to any
    /// [`BigExponentFloat`], whenever this function returns a `NaN` it also returns `Equal`.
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
    /// See [`BigExponentFloat::ln_abs_beta_big_exponent_float_rational_prec_round`] for the
    /// definition of the beta function and the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::ln_abs_beta_big_exponent_float_rational_prec_round_ref_val`] instead.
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
    /// use malachite_float::BigExponentFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = BigExponentFloat::from_str("0.75").unwrap();
    /// let y = Rational::from_str("-7/3").unwrap();
    ///
    /// let (z, sign, o) = x.ln_abs_beta_big_exponent_float_rational_prec_ref_val(y.clone(), 5);
    /// assert_eq!(z.to_string(), "-0.359");
    /// assert!(!sign);
    /// assert_eq!(o, Greater);
    ///
    /// let (z, sign, o) = x.ln_abs_beta_big_exponent_float_rational_prec_ref_val(y, 20);
    /// assert_eq!(z.to_string(), "-0.3643751");
    /// assert!(!sign);
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_abs_beta_big_exponent_float_rational_prec_ref_val(
        &self,
        other: Rational,
        prec: u64,
    ) -> (Self, bool, Ordering) {
        ln_abs_beta_big_exponent_float_rational_prec_round_helper(self, &other, prec, Nearest)
    }

    /// Computes $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the beta function,
    /// of a [`BigExponentFloat`] and a [`Rational`], rounding the result to the nearest value of
    /// the specified precision. Both the [`BigExponentFloat`] and the [`Rational`] are taken by
    /// reference. The sign of $\mathrm{B}(x,y)$ (`true` if it is positive) and an [`Ordering`] are
    /// also returned, the latter indicating whether the rounded value is less than, equal to, or
    /// greater than the exact value. Although `NaN`s are not comparable to any
    /// [`BigExponentFloat`], whenever this function returns a `NaN` it also returns `Equal`.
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
    /// See [`BigExponentFloat::ln_abs_beta_big_exponent_float_rational_prec_round`] for the
    /// definition of the beta function and the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::ln_abs_beta_big_exponent_float_rational_prec_round_ref_ref`] instead.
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
    /// use malachite_float::BigExponentFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = BigExponentFloat::from_str("0.75").unwrap();
    /// let y = Rational::from_str("-7/3").unwrap();
    ///
    /// let (z, sign, o) = x.ln_abs_beta_big_exponent_float_rational_prec_ref_ref(&y, 5);
    /// assert_eq!(z.to_string(), "-0.359");
    /// assert!(!sign);
    /// assert_eq!(o, Greater);
    ///
    /// let (z, sign, o) = x.ln_abs_beta_big_exponent_float_rational_prec_ref_ref(&y, 20);
    /// assert_eq!(z.to_string(), "-0.3643751");
    /// assert!(!sign);
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn ln_abs_beta_big_exponent_float_rational_prec_ref_ref(
        &self,
        other: &Rational,
        prec: u64,
    ) -> (Self, bool, Ordering) {
        ln_abs_beta_big_exponent_float_rational_prec_round_helper(self, other, prec, Nearest)
    }

    /// Replaces a [`BigExponentFloat`] with $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute
    /// value of the beta function of it and a [`Rational`], rounding the result to the nearest
    /// value of the specified precision. The [`Rational`] is taken by value. The sign of
    /// $\mathrm{B}(x,y)$ (`true` if it is positive) and an [`Ordering`] are returned, the latter
    /// indicating whether the rounded value is less than, equal to, or greater than the exact
    /// value. Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever this
    /// function sets the [`BigExponentFloat`] to `NaN` it also returns `Equal`.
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
    /// See [`BigExponentFloat::ln_abs_beta_big_exponent_float_rational_prec_round`] for the
    /// definition of the beta function and the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::ln_abs_beta_big_exponent_float_rational_prec_round_assign`] instead.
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
    /// use malachite_float::BigExponentFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = Rational::from_str("-7/3").unwrap();
    ///
    /// let mut x = BigExponentFloat::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.ln_abs_beta_big_exponent_float_rational_prec_assign(y.clone(), 5),
    ///     (false, Greater)
    /// );
    /// assert_eq!(x.to_string(), "-0.359");
    ///
    /// let mut x = BigExponentFloat::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.ln_abs_beta_big_exponent_float_rational_prec_assign(y, 20),
    ///     (false, Less)
    /// );
    /// assert_eq!(x.to_string(), "-0.3643751");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_abs_beta_big_exponent_float_rational_prec_assign(
        &mut self,
        other: Rational,
        prec: u64,
    ) -> (bool, Ordering) {
        let (z, sign, o) =
            ln_abs_beta_big_exponent_float_rational_prec_round_helper(self, &other, prec, Nearest);
        *self = z;
        (sign, o)
    }

    /// Replaces a [`BigExponentFloat`] with $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute
    /// value of the beta function of it and a [`Rational`], rounding the result to the nearest
    /// value of the specified precision. The [`Rational`] is taken by reference. The sign of
    /// $\mathrm{B}(x,y)$ (`true` if it is positive) and an [`Ordering`] are returned, the latter
    /// indicating whether the rounded value is less than, equal to, or greater than the exact
    /// value. Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever this
    /// function sets the [`BigExponentFloat`] to `NaN` it also returns `Equal`.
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
    /// See [`BigExponentFloat::ln_abs_beta_big_exponent_float_rational_prec_round`] for the
    /// definition of the beta function and the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::ln_abs_beta_big_exponent_float_rational_prec_round_assign_ref`] instead.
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
    /// use malachite_float::BigExponentFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = Rational::from_str("-7/3").unwrap();
    ///
    /// let mut x = BigExponentFloat::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.ln_abs_beta_big_exponent_float_rational_prec_assign_ref(&y, 5),
    ///     (false, Greater)
    /// );
    /// assert_eq!(x.to_string(), "-0.359");
    ///
    /// let mut x = BigExponentFloat::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.ln_abs_beta_big_exponent_float_rational_prec_assign_ref(&y, 20),
    ///     (false, Less)
    /// );
    /// assert_eq!(x.to_string(), "-0.3643751");
    /// ```
    #[inline]
    pub fn ln_abs_beta_big_exponent_float_rational_prec_assign_ref(
        &mut self,
        other: &Rational,
        prec: u64,
    ) -> (bool, Ordering) {
        let (z, sign, o) =
            ln_abs_beta_big_exponent_float_rational_prec_round_helper(self, other, prec, Nearest);
        *self = z;
        (sign, o)
    }
}
