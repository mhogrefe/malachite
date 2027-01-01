// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::InnerFloat::{NaN, Zero};
use crate::big_exponent_float::BigExponentFloat;
use crate::big_exponent_float::conversion::float_from_big_exponent_float::*;
use crate::big_exponent_float::gamma::ln_beta::{
    ln_beta_big_exponent_float_rational_helper, ln_beta_helper, ln_beta_rational_helper,
};
use crate::{Float, emulate_float_float_to_float_fn, emulate_rational_rational_to_float_fn};
use core::cmp::Ordering::{self, *};
use core::cmp::max;
use malachite_base::num::basic::floats::PrimitiveFloat;
use malachite_base::num::basic::traits::Infinity;
use malachite_base::num::conversion::traits::{ExactFrom, RoundingFrom};
use malachite_base::num::gamma::traits::{LnBeta, LnBetaAssign};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_q::Rational;

// ln|B(x, y)|, and whether B(x, y) is positive, as in `ln_beta_helper`. ln|B(x, y)| is close to
// -ln|x| if x is close to 0, so it is infinity at 0, but the sign depends on that of the zero.
//
// This is equivalent to `lnAbsBetaPrecRound` and `lnBetaPrecRound` from `AzFloat/Special.lean`,
// Azurite, except that it has no fuel.
pub(crate) fn ln_beta_float_helper(
    abs: bool,
    x: &Float,
    y: &Float,
    prec: u64,
    rm: RoundingMode,
) -> (Float, bool, Ordering) {
    let (big_x, big_y) = (BigExponentFloat::from(x), BigExponentFloat::from(y));
    let (z, mut sign, o) = ln_beta_helper(abs, &big_x, &big_y, prec, rm);
    if z == BigExponentFloat::INFINITY {
        match (x, y) {
            (Float(Zero { sign: x_sign }), Float(Zero { sign: y_sign })) if x_sign != y_sign => {
                return (float_nan!(), true, Equal);
            }
            (Float(Zero { sign: s }), _) | (_, Float(Zero { sign: s })) => sign = *s,
            _ => {}
        }
    }
    let (z, o) = float_from_rounded_big_exponent_float(z, o, prec, rm);
    (z, sign, o)
}

// This is equivalent to `lnAbsBetaFloatRatPrecRound` and `lnBetaFloatRatPrecRound` from
// `AzFloat/Special.lean`, Azurite, except that it has no fuel. 0 is treated as a positive zero.
pub(crate) fn ln_beta_float_rational_helper(
    abs: bool,
    x: &Float,
    y: &Rational,
    prec: u64,
    rm: RoundingMode,
) -> (Float, bool, Ordering) {
    let big_x = BigExponentFloat::from(x);
    let (z, mut sign, o) = ln_beta_big_exponent_float_rational_helper(abs, &big_x, y, prec, rm);
    if let Float(Zero { sign: false }) = x
        && z == BigExponentFloat::INFINITY
    {
        if *y == 0u32 {
            return (float_nan!(), true, Equal);
        }
        sign = false;
    }
    let (z, o) = float_from_rounded_big_exponent_float(z, o, prec, rm);
    (z, sign, o)
}

// This is equivalent to `lnAbsBetaRatPrecRound` and `lnBetaRatPrecRound` from
// `AzFloat/Special.lean`, Azurite, except that it has no fuel.
pub(crate) fn ln_beta_rational_float_helper(
    abs: bool,
    x: &Rational,
    y: &Rational,
    prec: u64,
    rm: RoundingMode,
) -> (Float, bool, Ordering) {
    let (z, sign, o) = ln_beta_rational_helper(abs, x, y, prec, rm);
    let (z, o) = float_from_rounded_big_exponent_float(z, o, prec, rm);
    (z, sign, o)
}

#[inline]
fn ln_beta_prec_round_helper(
    x: &Float,
    y: &Float,
    prec: u64,
    rm: RoundingMode,
) -> (Float, Ordering) {
    let (z, _, o) = ln_beta_float_helper(false, x, y, prec, rm);
    (z, o)
}

#[inline]
fn ln_beta_float_rational_prec_round_helper(
    x: &Float,
    y: &Rational,
    prec: u64,
    rm: RoundingMode,
) -> (Float, Ordering) {
    let (z, _, o) = ln_beta_float_rational_helper(false, x, y, prec, rm);
    (z, o)
}

#[inline]
fn ln_beta_rational_prec_round_helper(
    x: &Rational,
    y: &Rational,
    prec: u64,
    rm: RoundingMode,
) -> (Float, Ordering) {
    let (z, _, o) = ln_beta_rational_float_helper(false, x, y, prec, rm);
    (z, o)
}

impl Float {
    /// Computes $\ln \mathrm{B}(x,y)$, the logarithm of the beta function, of two [`Float`]s,
    /// rounding the result to the specified precision and with the specified rounding mode. Both
    /// [`Float`]s are taken by value. An [`Ordering`] is also returned, indicating whether the
    /// rounded value is less than, equal to, or greater than the exact value. Although `NaN`s are
    /// not comparable to any [`Float`], whenever this function returns a `NaN` it also returns
    /// `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = \ln \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\ln \mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, and $m$ is not `Nearest`, then
    ///   $|\varepsilon| < 2^{\lfloor\log_2 |\ln \mathrm{B}(x,y)|\rfloor-p+1}$.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon|
    ///   \leq 2^{\lfloor\log_2 |\ln \mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// If the output has a precision, it is `prec`.
    ///
    /// The beta function is
    /// $$
    /// \mathrm{B}(x,y) = \frac{\Gamma(x)\Gamma(y)}{\Gamma(x+y)},
    /// $$
    /// where $\Gamma$ is the gamma function. If it is negative, which is only possible if $x$ or
    /// $y$ is, the result is `NaN`; see [`Float::ln_abs_beta_prec_round`] for the logarithm of its
    /// absolute value. The logarithm is representable in many cases where the beta function itself
    /// is too large or too small. The result is rounded only once.
    ///
    /// Special cases:
    /// - $f(\text{NaN},x,p,m)=f(x,\text{NaN},p,m)=f(-\infty,x,p,m)=f(x,-\infty,p,m)=\text{NaN}$
    /// - $f(\infty,x,p,m)=f(x,\infty,p,m)=-\infty$ if $x>0$, and $\text{NaN}$ if $x\leq 0$
    /// - $f(\pm0.0,x,p,m)=f(x,\pm0.0,p,m)=\infty$ if $x$ is finite, nonzero, and not a negative
    ///   integer
    /// - $f(0.0,0.0,p,m)=f(-0.0,-0.0,p,m)=\infty$ and $f(0.0,-0.0,p,m)=f(-0.0,0.0,p,m)=\text{NaN}$
    /// - $f(x,y,p,m)=\text{NaN}$ if $x$ or $y$ is a negative integer
    /// - $f(x,y,p,m)=\text{NaN}$ if $\mathrm{B}(x,y)<0$
    /// - $f(x,y,p,m)=-\infty$ if $x+y$ is a nonpositive integer and neither $x$ nor $y$ is an
    ///   integer
    /// - $f(1,1,p,m)=0.0$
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
    /// If you know you'll be using `Nearest`, consider using [`Float::ln_beta_prec`] instead. If
    /// you know that your target precision is the maximum of the precisions of the inputs, consider
    /// using [`Float::ln_beta_round`] instead.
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
    /// let y = Float::from_str("2.3").unwrap();
    ///
    /// let (z, o) = x.clone().ln_beta_prec_round(y.clone(), 5, Floor);
    /// assert_eq!(z.to_string(), "-0.391");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x.clone().ln_beta_prec_round(y.clone(), 20, Ceiling);
    /// assert_eq!(z.to_string(), "-0.38657284");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = x.ln_beta_prec_round(y, 20, Nearest);
    /// assert_eq!(z.to_string(), "-0.38657331");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_beta_prec_round(self, other: Self, prec: u64, rm: RoundingMode) -> (Self, Ordering) {
        ln_beta_prec_round_helper(&self, &other, prec, rm)
    }

    /// Computes $\ln \mathrm{B}(x,y)$, the logarithm of the beta function, of two [`Float`]s,
    /// rounding the result to the specified precision and with the specified rounding mode. The
    /// first [`Float`] is taken by value and the second by reference. An [`Ordering`] is also
    /// returned, indicating whether the rounded value is less than, equal to, or greater than the
    /// exact value. Although `NaN`s are not comparable to any [`Float`], whenever this function
    /// returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = \ln \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\ln \mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, and $m$ is not `Nearest`, then
    ///   $|\varepsilon| < 2^{\lfloor\log_2 |\ln \mathrm{B}(x,y)|\rfloor-p+1}$.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon|
    ///   \leq 2^{\lfloor\log_2 |\ln \mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`Float::ln_beta_prec_round`] for the definition of the beta function, the special
    /// cases, and overflow and underflow.
    ///
    /// If you know you'll be using `Nearest`, consider using [`Float::ln_beta_prec_val_ref`]
    /// instead. If you know that your target precision is the maximum of the precisions of the
    /// inputs, consider using [`Float::ln_beta_round_val_ref`] instead.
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
    /// let y = Float::from_str("2.3").unwrap();
    ///
    /// let (z, o) = x.clone().ln_beta_prec_round_val_ref(&y, 5, Floor);
    /// assert_eq!(z.to_string(), "-0.391");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x.clone().ln_beta_prec_round_val_ref(&y, 20, Ceiling);
    /// assert_eq!(z.to_string(), "-0.38657284");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = x.ln_beta_prec_round_val_ref(&y, 20, Nearest);
    /// assert_eq!(z.to_string(), "-0.38657331");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn ln_beta_prec_round_val_ref(
        self,
        other: &Self,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        ln_beta_prec_round_helper(&self, other, prec, rm)
    }

    /// Computes $\ln \mathrm{B}(x,y)$, the logarithm of the beta function, of two [`Float`]s,
    /// rounding the result to the specified precision and with the specified rounding mode. The
    /// first [`Float`] is taken by reference and the second by value. An [`Ordering`] is also
    /// returned, indicating whether the rounded value is less than, equal to, or greater than the
    /// exact value. Although `NaN`s are not comparable to any [`Float`], whenever this function
    /// returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = \ln \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\ln \mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, and $m$ is not `Nearest`, then
    ///   $|\varepsilon| < 2^{\lfloor\log_2 |\ln \mathrm{B}(x,y)|\rfloor-p+1}$.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon|
    ///   \leq 2^{\lfloor\log_2 |\ln \mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`Float::ln_beta_prec_round`] for the definition of the beta function, the special
    /// cases, and overflow and underflow.
    ///
    /// If you know you'll be using `Nearest`, consider using [`Float::ln_beta_prec_ref_val`]
    /// instead. If you know that your target precision is the maximum of the precisions of the
    /// inputs, consider using [`Float::ln_beta_round_ref_val`] instead.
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
    /// let y = Float::from_str("2.3").unwrap();
    ///
    /// let (z, o) = x.ln_beta_prec_round_ref_val(y.clone(), 5, Floor);
    /// assert_eq!(z.to_string(), "-0.391");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x.ln_beta_prec_round_ref_val(y.clone(), 20, Ceiling);
    /// assert_eq!(z.to_string(), "-0.38657284");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = x.ln_beta_prec_round_ref_val(y, 20, Nearest);
    /// assert_eq!(z.to_string(), "-0.38657331");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_beta_prec_round_ref_val(
        &self,
        other: Self,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        ln_beta_prec_round_helper(self, &other, prec, rm)
    }

    /// Computes $\ln \mathrm{B}(x,y)$, the logarithm of the beta function, of two [`Float`]s,
    /// rounding the result to the specified precision and with the specified rounding mode. Both
    /// [`Float`]s are taken by reference. An [`Ordering`] is also returned, indicating whether the
    /// rounded value is less than, equal to, or greater than the exact value. Although `NaN`s are
    /// not comparable to any [`Float`], whenever this function returns a `NaN` it also returns
    /// `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = \ln \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\ln \mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, and $m$ is not `Nearest`, then
    ///   $|\varepsilon| < 2^{\lfloor\log_2 |\ln \mathrm{B}(x,y)|\rfloor-p+1}$.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon|
    ///   \leq 2^{\lfloor\log_2 |\ln \mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`Float::ln_beta_prec_round`] for the definition of the beta function, the special
    /// cases, and overflow and underflow.
    ///
    /// If you know you'll be using `Nearest`, consider using [`Float::ln_beta_prec_ref_ref`]
    /// instead. If you know that your target precision is the maximum of the precisions of the
    /// inputs, consider using [`Float::ln_beta_round_ref_ref`] instead.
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
    /// let y = Float::from_str("2.3").unwrap();
    ///
    /// let (z, o) = x.ln_beta_prec_round_ref_ref(&y, 5, Floor);
    /// assert_eq!(z.to_string(), "-0.391");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x.ln_beta_prec_round_ref_ref(&y, 20, Ceiling);
    /// assert_eq!(z.to_string(), "-0.38657284");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = x.ln_beta_prec_round_ref_ref(&y, 20, Nearest);
    /// assert_eq!(z.to_string(), "-0.38657331");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn ln_beta_prec_round_ref_ref(
        &self,
        other: &Self,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        ln_beta_prec_round_helper(self, other, prec, rm)
    }

    /// Replaces a [`Float`] with $\ln \mathrm{B}(x,y)$, the logarithm of the beta function of it
    /// and another [`Float`], rounding the result to the specified precision and with the specified
    /// rounding mode. The [`Float`] on the right-hand side is taken by value. An [`Ordering`] is
    /// returned, indicating whether the rounded value is less than, equal to, or greater than the
    /// exact value. Although `NaN`s are not comparable to any [`Float`], whenever this function
    /// sets the [`Float`] to `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \ln \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\ln \mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, and $m$ is not `Nearest`, then
    ///   $|\varepsilon| < 2^{\lfloor\log_2 |\ln \mathrm{B}(x,y)|\rfloor-p+1}$.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon|
    ///   \leq 2^{\lfloor\log_2 |\ln \mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`Float::ln_beta_prec_round`] for the definition of the beta function, the special
    /// cases, and overflow and underflow.
    ///
    /// If you know you'll be using `Nearest`, consider using [`Float::ln_beta_prec_assign`]
    /// instead. If you know that your target precision is the maximum of the precisions of the
    /// inputs, consider using [`Float::ln_beta_round_assign`] instead.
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
    /// let y = Float::from_str("2.3").unwrap();
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(x.ln_beta_prec_round_assign(y.clone(), 5, Floor), Less);
    /// assert_eq!(x.to_string(), "-0.391");
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(x.ln_beta_prec_round_assign(y.clone(), 20, Ceiling), Greater);
    /// assert_eq!(x.to_string(), "-0.38657284");
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(x.ln_beta_prec_round_assign(y, 20, Nearest), Less);
    /// assert_eq!(x.to_string(), "-0.38657331");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_beta_prec_round_assign(
        &mut self,
        other: Self,
        prec: u64,
        rm: RoundingMode,
    ) -> Ordering {
        let (z, o) = ln_beta_prec_round_helper(self, &other, prec, rm);
        *self = z;
        o
    }

    /// Replaces a [`Float`] with $\ln \mathrm{B}(x,y)$, the logarithm of the beta function of it
    /// and another [`Float`], rounding the result to the specified precision and with the specified
    /// rounding mode. The [`Float`] on the right-hand side is taken by reference. An [`Ordering`]
    /// is returned, indicating whether the rounded value is less than, equal to, or greater than
    /// the exact value. Although `NaN`s are not comparable to any [`Float`], whenever this function
    /// sets the [`Float`] to `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \ln \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\ln \mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, and $m$ is not `Nearest`, then
    ///   $|\varepsilon| < 2^{\lfloor\log_2 |\ln \mathrm{B}(x,y)|\rfloor-p+1}$.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon|
    ///   \leq 2^{\lfloor\log_2 |\ln \mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`Float::ln_beta_prec_round`] for the definition of the beta function, the special
    /// cases, and overflow and underflow.
    ///
    /// If you know you'll be using `Nearest`, consider using [`Float::ln_beta_prec_assign_ref`]
    /// instead. If you know that your target precision is the maximum of the precisions of the
    /// inputs, consider using [`Float::ln_beta_round_assign_ref`] instead.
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
    /// let y = Float::from_str("2.3").unwrap();
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(x.ln_beta_prec_round_assign_ref(&y, 5, Floor), Less);
    /// assert_eq!(x.to_string(), "-0.391");
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(x.ln_beta_prec_round_assign_ref(&y, 20, Ceiling), Greater);
    /// assert_eq!(x.to_string(), "-0.38657284");
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(x.ln_beta_prec_round_assign_ref(&y, 20, Nearest), Less);
    /// assert_eq!(x.to_string(), "-0.38657331");
    /// ```
    #[inline]
    pub fn ln_beta_prec_round_assign_ref(
        &mut self,
        other: &Self,
        prec: u64,
        rm: RoundingMode,
    ) -> Ordering {
        let (z, o) = ln_beta_prec_round_helper(self, other, prec, rm);
        *self = z;
        o
    }

    /// Computes $\ln \mathrm{B}(x,y)$, the logarithm of the beta function, of two [`Float`]s,
    /// rounding the result to the nearest value of the specified precision. Both [`Float`]s are
    /// taken by value. An [`Ordering`] is also returned, indicating whether the rounded value is
    /// less than, equal to, or greater than the exact value. Although `NaN`s are not comparable to
    /// any [`Float`], whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p) = \ln \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\ln \mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\ln \mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`Float::ln_beta_prec_round`] for the definition of the beta function, the special
    /// cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::ln_beta_prec_round`] instead.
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
    /// let y = Float::from_str("2.3").unwrap();
    ///
    /// let (z, o) = x.clone().ln_beta_prec(y.clone(), 5);
    /// assert_eq!(z.to_string(), "-0.391");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x.ln_beta_prec(y, 20);
    /// assert_eq!(z.to_string(), "-0.38657331");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_beta_prec(self, other: Self, prec: u64) -> (Self, Ordering) {
        ln_beta_prec_round_helper(&self, &other, prec, Nearest)
    }

    /// Computes $\ln \mathrm{B}(x,y)$, the logarithm of the beta function, of two [`Float`]s,
    /// rounding the result to the nearest value of the specified precision. The first [`Float`] is
    /// taken by value and the second by reference. An [`Ordering`] is also returned, indicating
    /// whether the rounded value is less than, equal to, or greater than the exact value. Although
    /// `NaN`s are not comparable to any [`Float`], whenever this function returns a `NaN` it also
    /// returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p) = \ln \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\ln \mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\ln \mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`Float::ln_beta_prec_round`] for the definition of the beta function, the special
    /// cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::ln_beta_prec_round_val_ref`] instead.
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
    /// let y = Float::from_str("2.3").unwrap();
    ///
    /// let (z, o) = x.clone().ln_beta_prec_val_ref(&y, 5);
    /// assert_eq!(z.to_string(), "-0.391");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x.ln_beta_prec_val_ref(&y, 20);
    /// assert_eq!(z.to_string(), "-0.38657331");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn ln_beta_prec_val_ref(self, other: &Self, prec: u64) -> (Self, Ordering) {
        ln_beta_prec_round_helper(&self, other, prec, Nearest)
    }

    /// Computes $\ln \mathrm{B}(x,y)$, the logarithm of the beta function, of two [`Float`]s,
    /// rounding the result to the nearest value of the specified precision. The first [`Float`] is
    /// taken by reference and the second by value. An [`Ordering`] is also returned, indicating
    /// whether the rounded value is less than, equal to, or greater than the exact value. Although
    /// `NaN`s are not comparable to any [`Float`], whenever this function returns a `NaN` it also
    /// returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p) = \ln \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\ln \mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\ln \mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`Float::ln_beta_prec_round`] for the definition of the beta function, the special
    /// cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::ln_beta_prec_round_ref_val`] instead.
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
    /// let y = Float::from_str("2.3").unwrap();
    ///
    /// let (z, o) = x.ln_beta_prec_ref_val(y.clone(), 5);
    /// assert_eq!(z.to_string(), "-0.391");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x.ln_beta_prec_ref_val(y, 20);
    /// assert_eq!(z.to_string(), "-0.38657331");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_beta_prec_ref_val(&self, other: Self, prec: u64) -> (Self, Ordering) {
        ln_beta_prec_round_helper(self, &other, prec, Nearest)
    }

    /// Computes $\ln \mathrm{B}(x,y)$, the logarithm of the beta function, of two [`Float`]s,
    /// rounding the result to the nearest value of the specified precision. Both [`Float`]s are
    /// taken by reference. An [`Ordering`] is also returned, indicating whether the rounded value
    /// is less than, equal to, or greater than the exact value. Although `NaN`s are not comparable
    /// to any [`Float`], whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p) = \ln \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\ln \mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\ln \mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`Float::ln_beta_prec_round`] for the definition of the beta function, the special
    /// cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::ln_beta_prec_round_ref_ref`] instead.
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
    /// let y = Float::from_str("2.3").unwrap();
    ///
    /// let (z, o) = x.ln_beta_prec_ref_ref(&y, 5);
    /// assert_eq!(z.to_string(), "-0.391");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x.ln_beta_prec_ref_ref(&y, 20);
    /// assert_eq!(z.to_string(), "-0.38657331");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn ln_beta_prec_ref_ref(&self, other: &Self, prec: u64) -> (Self, Ordering) {
        ln_beta_prec_round_helper(self, other, prec, Nearest)
    }

    /// Replaces a [`Float`] with $\ln \mathrm{B}(x,y)$, the logarithm of the beta function of it
    /// and another [`Float`], rounding the result to the nearest value of the specified precision.
    /// The [`Float`] on the right-hand side is taken by value. An [`Ordering`] is returned,
    /// indicating whether the rounded value is less than, equal to, or greater than the exact
    /// value. Although `NaN`s are not comparable to any [`Float`], whenever this function sets the
    /// [`Float`] to `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets \ln \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\ln \mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\ln \mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`Float::ln_beta_prec_round`] for the definition of the beta function, the special
    /// cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::ln_beta_prec_round_assign`] instead.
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
    /// let y = Float::from_str("2.3").unwrap();
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(x.ln_beta_prec_assign(y.clone(), 5), Less);
    /// assert_eq!(x.to_string(), "-0.391");
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(x.ln_beta_prec_assign(y, 20), Less);
    /// assert_eq!(x.to_string(), "-0.38657331");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_beta_prec_assign(&mut self, other: Self, prec: u64) -> Ordering {
        let (z, o) = ln_beta_prec_round_helper(self, &other, prec, Nearest);
        *self = z;
        o
    }

    /// Replaces a [`Float`] with $\ln \mathrm{B}(x,y)$, the logarithm of the beta function of it
    /// and another [`Float`], rounding the result to the nearest value of the specified precision.
    /// The [`Float`] on the right-hand side is taken by reference. An [`Ordering`] is returned,
    /// indicating whether the rounded value is less than, equal to, or greater than the exact
    /// value. Although `NaN`s are not comparable to any [`Float`], whenever this function sets the
    /// [`Float`] to `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets \ln \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\ln \mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\ln \mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`Float::ln_beta_prec_round`] for the definition of the beta function, the special
    /// cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::ln_beta_prec_round_assign_ref`] instead.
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
    /// let y = Float::from_str("2.3").unwrap();
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(x.ln_beta_prec_assign_ref(&y, 5), Less);
    /// assert_eq!(x.to_string(), "-0.391");
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(x.ln_beta_prec_assign_ref(&y, 20), Less);
    /// assert_eq!(x.to_string(), "-0.38657331");
    /// ```
    #[inline]
    pub fn ln_beta_prec_assign_ref(&mut self, other: &Self, prec: u64) -> Ordering {
        let (z, o) = ln_beta_prec_round_helper(self, other, prec, Nearest);
        *self = z;
        o
    }

    /// Computes $\ln \mathrm{B}(x,y)$, the logarithm of the beta function, of two [`Float`]s,
    /// rounding the result with the specified rounding mode. Both [`Float`]s are taken by value. An
    /// [`Ordering`] is also returned, indicating whether the rounded value is less than, equal to,
    /// or greater than the exact value. Although `NaN`s are not comparable to any [`Float`],
    /// whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m) = \ln \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\ln \mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, and $m$ is not `Nearest`, then
    ///   $|\varepsilon| < 2^{\lfloor\log_2 |\ln \mathrm{B}(x,y)|\rfloor-p+1}$.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon|
    ///   \leq 2^{\lfloor\log_2 |\ln \mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the maximum of the precisions of the
    /// inputs.
    ///
    /// See [`Float::ln_beta_prec_round`] for the definition of the beta function, the special
    /// cases, and overflow and underflow.
    ///
    /// If you want to specify an output precision, consider using [`Float::ln_beta_prec_round`]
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
    /// let y = Float::from_str("2.3").unwrap();
    ///
    /// let (z, o) = x.clone().ln_beta_round(y.clone(), Floor);
    /// assert_eq!(z.to_string(), "-0.3867");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x.ln_beta_round(y, Ceiling);
    /// assert_eq!(z.to_string(), "-0.3828");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_beta_round(self, other: Self, rm: RoundingMode) -> (Self, Ordering) {
        let prec = max(self.significant_bits(), other.significant_bits());
        ln_beta_prec_round_helper(&self, &other, prec, rm)
    }

    /// Computes $\ln \mathrm{B}(x,y)$, the logarithm of the beta function, of two [`Float`]s,
    /// rounding the result with the specified rounding mode. The first [`Float`] is taken by value
    /// and the second by reference. An [`Ordering`] is also returned, indicating whether the
    /// rounded value is less than, equal to, or greater than the exact value. Although `NaN`s are
    /// not comparable to any [`Float`], whenever this function returns a `NaN` it also returns
    /// `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m) = \ln \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\ln \mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, and $m$ is not `Nearest`, then
    ///   $|\varepsilon| < 2^{\lfloor\log_2 |\ln \mathrm{B}(x,y)|\rfloor-p+1}$.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon|
    ///   \leq 2^{\lfloor\log_2 |\ln \mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the maximum of the precisions of the
    /// inputs.
    ///
    /// See [`Float::ln_beta_prec_round`] for the definition of the beta function, the special
    /// cases, and overflow and underflow.
    ///
    /// If you want to specify an output precision, consider using
    /// [`Float::ln_beta_prec_round_val_ref`] instead.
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
    /// let y = Float::from_str("2.3").unwrap();
    ///
    /// let (z, o) = x.clone().ln_beta_round_val_ref(&y, Floor);
    /// assert_eq!(z.to_string(), "-0.3867");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x.ln_beta_round_val_ref(&y, Ceiling);
    /// assert_eq!(z.to_string(), "-0.3828");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn ln_beta_round_val_ref(self, other: &Self, rm: RoundingMode) -> (Self, Ordering) {
        let prec = max(self.significant_bits(), other.significant_bits());
        ln_beta_prec_round_helper(&self, other, prec, rm)
    }

    /// Computes $\ln \mathrm{B}(x,y)$, the logarithm of the beta function, of two [`Float`]s,
    /// rounding the result with the specified rounding mode. The first [`Float`] is taken by
    /// reference and the second by value. An [`Ordering`] is also returned, indicating whether the
    /// rounded value is less than, equal to, or greater than the exact value. Although `NaN`s are
    /// not comparable to any [`Float`], whenever this function returns a `NaN` it also returns
    /// `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m) = \ln \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\ln \mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, and $m$ is not `Nearest`, then
    ///   $|\varepsilon| < 2^{\lfloor\log_2 |\ln \mathrm{B}(x,y)|\rfloor-p+1}$.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon|
    ///   \leq 2^{\lfloor\log_2 |\ln \mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the maximum of the precisions of the
    /// inputs.
    ///
    /// See [`Float::ln_beta_prec_round`] for the definition of the beta function, the special
    /// cases, and overflow and underflow.
    ///
    /// If you want to specify an output precision, consider using
    /// [`Float::ln_beta_prec_round_ref_val`] instead.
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
    /// let y = Float::from_str("2.3").unwrap();
    ///
    /// let (z, o) = x.ln_beta_round_ref_val(y.clone(), Floor);
    /// assert_eq!(z.to_string(), "-0.3867");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x.ln_beta_round_ref_val(y, Ceiling);
    /// assert_eq!(z.to_string(), "-0.3828");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_beta_round_ref_val(&self, other: Self, rm: RoundingMode) -> (Self, Ordering) {
        let prec = max(self.significant_bits(), other.significant_bits());
        ln_beta_prec_round_helper(self, &other, prec, rm)
    }

    /// Computes $\ln \mathrm{B}(x,y)$, the logarithm of the beta function, of two [`Float`]s,
    /// rounding the result with the specified rounding mode. Both [`Float`]s are taken by
    /// reference. An [`Ordering`] is also returned, indicating whether the rounded value is less
    /// than, equal to, or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`Float`], whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m) = \ln \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\ln \mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, and $m$ is not `Nearest`, then
    ///   $|\varepsilon| < 2^{\lfloor\log_2 |\ln \mathrm{B}(x,y)|\rfloor-p+1}$.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon|
    ///   \leq 2^{\lfloor\log_2 |\ln \mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the maximum of the precisions of the
    /// inputs.
    ///
    /// See [`Float::ln_beta_prec_round`] for the definition of the beta function, the special
    /// cases, and overflow and underflow.
    ///
    /// If you want to specify an output precision, consider using
    /// [`Float::ln_beta_prec_round_ref_ref`] instead.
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
    /// let y = Float::from_str("2.3").unwrap();
    ///
    /// let (z, o) = x.ln_beta_round_ref_ref(&y, Floor);
    /// assert_eq!(z.to_string(), "-0.3867");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x.ln_beta_round_ref_ref(&y, Ceiling);
    /// assert_eq!(z.to_string(), "-0.3828");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn ln_beta_round_ref_ref(&self, other: &Self, rm: RoundingMode) -> (Self, Ordering) {
        let prec = max(self.significant_bits(), other.significant_bits());
        ln_beta_prec_round_helper(self, other, prec, rm)
    }

    /// Replaces a [`Float`] with $\ln \mathrm{B}(x,y)$, the logarithm of the beta function of it
    /// and another [`Float`], rounding the result with the specified rounding mode. The [`Float`]
    /// on the right-hand side is taken by value. An [`Ordering`] is returned, indicating whether
    /// the rounded value is less than, equal to, or greater than the exact value. Although `NaN`s
    /// are not comparable to any [`Float`], whenever this function sets the [`Float`] to `NaN` it
    /// also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \ln \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\ln \mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, and $m$ is not `Nearest`, then
    ///   $|\varepsilon| < 2^{\lfloor\log_2 |\ln \mathrm{B}(x,y)|\rfloor-p+1}$.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon|
    ///   \leq 2^{\lfloor\log_2 |\ln \mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the maximum of the precisions of the
    /// inputs.
    ///
    /// See [`Float::ln_beta_prec_round`] for the definition of the beta function, the special
    /// cases, and overflow and underflow.
    ///
    /// If you want to specify an output precision, consider using
    /// [`Float::ln_beta_prec_round_assign`] instead.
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
    /// let y = Float::from_str("2.3").unwrap();
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(x.ln_beta_round_assign(y.clone(), Floor), Less);
    /// assert_eq!(x.to_string(), "-0.3867");
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(x.ln_beta_round_assign(y, Ceiling), Greater);
    /// assert_eq!(x.to_string(), "-0.3828");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_beta_round_assign(&mut self, other: Self, rm: RoundingMode) -> Ordering {
        let prec = max(self.significant_bits(), other.significant_bits());
        let (z, o) = ln_beta_prec_round_helper(self, &other, prec, rm);
        *self = z;
        o
    }

    /// Replaces a [`Float`] with $\ln \mathrm{B}(x,y)$, the logarithm of the beta function of it
    /// and another [`Float`], rounding the result with the specified rounding mode. The [`Float`]
    /// on the right-hand side is taken by reference. An [`Ordering`] is returned, indicating
    /// whether the rounded value is less than, equal to, or greater than the exact value. Although
    /// `NaN`s are not comparable to any [`Float`], whenever this function sets the [`Float`] to
    /// `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \ln \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\ln \mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, and $m$ is not `Nearest`, then
    ///   $|\varepsilon| < 2^{\lfloor\log_2 |\ln \mathrm{B}(x,y)|\rfloor-p+1}$.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon|
    ///   \leq 2^{\lfloor\log_2 |\ln \mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the maximum of the precisions of the
    /// inputs.
    ///
    /// See [`Float::ln_beta_prec_round`] for the definition of the beta function, the special
    /// cases, and overflow and underflow.
    ///
    /// If you want to specify an output precision, consider using
    /// [`Float::ln_beta_prec_round_assign_ref`] instead.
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
    /// let y = Float::from_str("2.3").unwrap();
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(x.ln_beta_round_assign_ref(&y, Floor), Less);
    /// assert_eq!(x.to_string(), "-0.3867");
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(x.ln_beta_round_assign_ref(&y, Ceiling), Greater);
    /// assert_eq!(x.to_string(), "-0.3828");
    /// ```
    #[inline]
    pub fn ln_beta_round_assign_ref(&mut self, other: &Self, rm: RoundingMode) -> Ordering {
        let prec = max(self.significant_bits(), other.significant_bits());
        let (z, o) = ln_beta_prec_round_helper(self, other, prec, rm);
        *self = z;
        o
    }

    /// Computes $\ln \mathrm{B}(x,y)$, the logarithm of the beta function, of two [`Rational`]s,
    /// rounding the result to the specified precision and with the specified rounding mode, and
    /// returning the result as a [`Float`]. Both [`Rational`]s are taken by value. An [`Ordering`]
    /// is also returned, indicating whether the rounded value is less than, equal to, or greater
    /// than the exact value. Although `NaN`s are not comparable to any [`Float`], whenever this
    /// function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = \ln \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\ln \mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, and $m$ is not `Nearest`, then
    ///   $|\varepsilon| < 2^{\lfloor\log_2 |\ln \mathrm{B}(x,y)|\rfloor-p+1}$.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon|
    ///   \leq 2^{\lfloor\log_2 |\ln \mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// If the output has a precision, it is `prec`.
    ///
    /// The beta function is
    /// $$
    /// \mathrm{B}(x,y) = \frac{\Gamma(x)\Gamma(y)}{\Gamma(x+y)},
    /// $$
    /// where $\Gamma$ is the gamma function. If it is negative, which is only possible if $x$ or
    /// $y$ is, the result is `NaN`; see [`Float::ln_abs_beta_rational_prec_round`] for the
    /// logarithm of its absolute value. The logarithm is representable in many cases where the beta
    /// function itself is too large or too small. The result is rounded only once.
    ///
    /// Special cases:
    /// - $f(0,x,p,m)=f(x,0,p,m)=\infty$ if $x$ is not a negative integer
    /// - $f(x,y,p,m)=\text{NaN}$ if $x$ or $y$ is a negative integer
    /// - $f(x,y,p,m)=\text{NaN}$ if $\mathrm{B}(x,y)<0$
    /// - $f(x,y,p,m)=-\infty$ if $x+y$ is a nonpositive integer and neither $x$ nor $y$ is an
    ///   integer
    /// - $f(1,1,p,m)=0.0$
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
    /// If you know you'll be using `Nearest`, consider using [`Float::ln_beta_rational_prec`]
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
    /// let y = Rational::from_str("7/5").unwrap();
    ///
    /// let (z, o) = Float::ln_beta_rational_prec_round(x.clone(), y.clone(), 5, Floor);
    /// assert_eq!(z.to_string(), "0.148");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = Float::ln_beta_rational_prec_round(x.clone(), y.clone(), 20, Ceiling);
    /// assert_eq!(z.to_string(), "0.15393829");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = Float::ln_beta_rational_prec_round(x, y, 20, Nearest);
    /// assert_eq!(z.to_string(), "0.15393806");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_beta_rational_prec_round(
        x: Rational,
        y: Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        ln_beta_rational_prec_round_helper(&x, &y, prec, rm)
    }

    /// Computes $\ln \mathrm{B}(x,y)$, the logarithm of the beta function, of two [`Rational`]s,
    /// rounding the result to the specified precision and with the specified rounding mode, and
    /// returning the result as a [`Float`]. The first [`Rational`] is taken by value and the second
    /// by reference. An [`Ordering`] is also returned, indicating whether the rounded value is less
    /// than, equal to, or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`Float`], whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = \ln \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\ln \mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, and $m$ is not `Nearest`, then
    ///   $|\varepsilon| < 2^{\lfloor\log_2 |\ln \mathrm{B}(x,y)|\rfloor-p+1}$.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon|
    ///   \leq 2^{\lfloor\log_2 |\ln \mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`Float::ln_beta_rational_prec_round`] for the definition of the beta function, the
    /// special cases, and overflow and underflow.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`Float::ln_beta_rational_prec_val_ref`] instead.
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
    /// let y = Rational::from_str("7/5").unwrap();
    ///
    /// let (z, o) = Float::ln_beta_rational_prec_round_val_ref(x.clone(), &y, 5, Floor);
    /// assert_eq!(z.to_string(), "0.148");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = Float::ln_beta_rational_prec_round_val_ref(x.clone(), &y, 20, Ceiling);
    /// assert_eq!(z.to_string(), "0.15393829");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = Float::ln_beta_rational_prec_round_val_ref(x, &y, 20, Nearest);
    /// assert_eq!(z.to_string(), "0.15393806");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_beta_rational_prec_round_val_ref(
        x: Rational,
        y: &Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        ln_beta_rational_prec_round_helper(&x, y, prec, rm)
    }

    /// Computes $\ln \mathrm{B}(x,y)$, the logarithm of the beta function, of two [`Rational`]s,
    /// rounding the result to the specified precision and with the specified rounding mode, and
    /// returning the result as a [`Float`]. The first [`Rational`] is taken by reference and the
    /// second by value. An [`Ordering`] is also returned, indicating whether the rounded value is
    /// less than, equal to, or greater than the exact value. Although `NaN`s are not comparable to
    /// any [`Float`], whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = \ln \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\ln \mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, and $m$ is not `Nearest`, then
    ///   $|\varepsilon| < 2^{\lfloor\log_2 |\ln \mathrm{B}(x,y)|\rfloor-p+1}$.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon|
    ///   \leq 2^{\lfloor\log_2 |\ln \mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`Float::ln_beta_rational_prec_round`] for the definition of the beta function, the
    /// special cases, and overflow and underflow.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`Float::ln_beta_rational_prec_ref_val`] instead.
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
    /// let y = Rational::from_str("7/5").unwrap();
    ///
    /// let (z, o) = Float::ln_beta_rational_prec_round_ref_val(&x, y.clone(), 5, Floor);
    /// assert_eq!(z.to_string(), "0.148");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = Float::ln_beta_rational_prec_round_ref_val(&x, y.clone(), 20, Ceiling);
    /// assert_eq!(z.to_string(), "0.15393829");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = Float::ln_beta_rational_prec_round_ref_val(&x, y, 20, Nearest);
    /// assert_eq!(z.to_string(), "0.15393806");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_beta_rational_prec_round_ref_val(
        x: &Rational,
        y: Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        ln_beta_rational_prec_round_helper(x, &y, prec, rm)
    }

    /// Computes $\ln \mathrm{B}(x,y)$, the logarithm of the beta function, of two [`Rational`]s,
    /// rounding the result to the specified precision and with the specified rounding mode, and
    /// returning the result as a [`Float`]. Both [`Rational`]s are taken by reference. An
    /// [`Ordering`] is also returned, indicating whether the rounded value is less than, equal to,
    /// or greater than the exact value. Although `NaN`s are not comparable to any [`Float`],
    /// whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = \ln \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\ln \mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, and $m$ is not `Nearest`, then
    ///   $|\varepsilon| < 2^{\lfloor\log_2 |\ln \mathrm{B}(x,y)|\rfloor-p+1}$.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon|
    ///   \leq 2^{\lfloor\log_2 |\ln \mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`Float::ln_beta_rational_prec_round`] for the definition of the beta function, the
    /// special cases, and overflow and underflow.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`Float::ln_beta_rational_prec_ref_ref`] instead.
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
    /// let y = Rational::from_str("7/5").unwrap();
    ///
    /// let (z, o) = Float::ln_beta_rational_prec_round_ref_ref(&x, &y, 5, Floor);
    /// assert_eq!(z.to_string(), "0.148");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = Float::ln_beta_rational_prec_round_ref_ref(&x, &y, 20, Ceiling);
    /// assert_eq!(z.to_string(), "0.15393829");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = Float::ln_beta_rational_prec_round_ref_ref(&x, &y, 20, Nearest);
    /// assert_eq!(z.to_string(), "0.15393806");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn ln_beta_rational_prec_round_ref_ref(
        x: &Rational,
        y: &Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        ln_beta_rational_prec_round_helper(x, y, prec, rm)
    }

    /// Computes $\ln \mathrm{B}(x,y)$, the logarithm of the beta function, of two [`Rational`]s,
    /// rounding the result to the nearest value of the specified precision, and returning the
    /// result as a [`Float`]. Both [`Rational`]s are taken by value. An [`Ordering`] is also
    /// returned, indicating whether the rounded value is less than, equal to, or greater than the
    /// exact value. Although `NaN`s are not comparable to any [`Float`], whenever this function
    /// returns a `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p) = \ln \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\ln \mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\ln \mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`Float::ln_beta_rational_prec_round`] for the definition of the beta function, the
    /// special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::ln_beta_rational_prec_round`] instead.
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
    /// let y = Rational::from_str("7/5").unwrap();
    ///
    /// let (z, o) = Float::ln_beta_rational_prec(x.clone(), y.clone(), 5);
    /// assert_eq!(z.to_string(), "0.156");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = Float::ln_beta_rational_prec(x, y, 20);
    /// assert_eq!(z.to_string(), "0.15393806");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_beta_rational_prec(x: Rational, y: Rational, prec: u64) -> (Self, Ordering) {
        ln_beta_rational_prec_round_helper(&x, &y, prec, Nearest)
    }

    /// Computes $\ln \mathrm{B}(x,y)$, the logarithm of the beta function, of two [`Rational`]s,
    /// rounding the result to the nearest value of the specified precision, and returning the
    /// result as a [`Float`]. The first [`Rational`] is taken by value and the second by reference.
    /// An [`Ordering`] is also returned, indicating whether the rounded value is less than, equal
    /// to, or greater than the exact value. Although `NaN`s are not comparable to any [`Float`],
    /// whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p) = \ln \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\ln \mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\ln \mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`Float::ln_beta_rational_prec_round`] for the definition of the beta function, the
    /// special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::ln_beta_rational_prec_round_val_ref`] instead.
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
    /// let y = Rational::from_str("7/5").unwrap();
    ///
    /// let (z, o) = Float::ln_beta_rational_prec_val_ref(x.clone(), &y, 5);
    /// assert_eq!(z.to_string(), "0.156");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = Float::ln_beta_rational_prec_val_ref(x, &y, 20);
    /// assert_eq!(z.to_string(), "0.15393806");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_beta_rational_prec_val_ref(x: Rational, y: &Rational, prec: u64) -> (Self, Ordering) {
        ln_beta_rational_prec_round_helper(&x, y, prec, Nearest)
    }

    /// Computes $\ln \mathrm{B}(x,y)$, the logarithm of the beta function, of two [`Rational`]s,
    /// rounding the result to the nearest value of the specified precision, and returning the
    /// result as a [`Float`]. The first [`Rational`] is taken by reference and the second by value.
    /// An [`Ordering`] is also returned, indicating whether the rounded value is less than, equal
    /// to, or greater than the exact value. Although `NaN`s are not comparable to any [`Float`],
    /// whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p) = \ln \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\ln \mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\ln \mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`Float::ln_beta_rational_prec_round`] for the definition of the beta function, the
    /// special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::ln_beta_rational_prec_round_ref_val`] instead.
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
    /// let y = Rational::from_str("7/5").unwrap();
    ///
    /// let (z, o) = Float::ln_beta_rational_prec_ref_val(&x, y.clone(), 5);
    /// assert_eq!(z.to_string(), "0.156");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = Float::ln_beta_rational_prec_ref_val(&x, y, 20);
    /// assert_eq!(z.to_string(), "0.15393806");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_beta_rational_prec_ref_val(x: &Rational, y: Rational, prec: u64) -> (Self, Ordering) {
        ln_beta_rational_prec_round_helper(x, &y, prec, Nearest)
    }

    /// Computes $\ln \mathrm{B}(x,y)$, the logarithm of the beta function, of two [`Rational`]s,
    /// rounding the result to the nearest value of the specified precision, and returning the
    /// result as a [`Float`]. Both [`Rational`]s are taken by reference. An [`Ordering`] is also
    /// returned, indicating whether the rounded value is less than, equal to, or greater than the
    /// exact value. Although `NaN`s are not comparable to any [`Float`], whenever this function
    /// returns a `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p) = \ln \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\ln \mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\ln \mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`Float::ln_beta_rational_prec_round`] for the definition of the beta function, the
    /// special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::ln_beta_rational_prec_round_ref_ref`] instead.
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
    /// let y = Rational::from_str("7/5").unwrap();
    ///
    /// let (z, o) = Float::ln_beta_rational_prec_ref_ref(&x, &y, 5);
    /// assert_eq!(z.to_string(), "0.156");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = Float::ln_beta_rational_prec_ref_ref(&x, &y, 20);
    /// assert_eq!(z.to_string(), "0.15393806");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn ln_beta_rational_prec_ref_ref(
        x: &Rational,
        y: &Rational,
        prec: u64,
    ) -> (Self, Ordering) {
        ln_beta_rational_prec_round_helper(x, y, prec, Nearest)
    }

    /// Computes $\ln \mathrm{B}(x,y)$, the logarithm of the beta function, of a [`Float`] and a
    /// [`Rational`], rounding the result to the specified precision and with the specified rounding
    /// mode. Both the [`Float`] and the [`Rational`] are taken by value. An [`Ordering`] is also
    /// returned, indicating whether the rounded value is less than, equal to, or greater than the
    /// exact value. Although `NaN`s are not comparable to any [`Float`], whenever this function
    /// returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = \ln \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\ln \mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, and $m$ is not `Nearest`, then
    ///   $|\varepsilon| < 2^{\lfloor\log_2 |\ln \mathrm{B}(x,y)|\rfloor-p+1}$.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon|
    ///   \leq 2^{\lfloor\log_2 |\ln \mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// If the output has a precision, it is `prec`.
    ///
    /// The beta function is
    /// $$
    /// \mathrm{B}(x,y) = \frac{\Gamma(x)\Gamma(y)}{\Gamma(x+y)},
    /// $$
    /// where $\Gamma$ is the gamma function. If it is negative, which is only possible if $x$ or
    /// $y$ is, the result is `NaN`; see [`Float::ln_abs_beta_float_rational_prec_round`] for the
    /// logarithm of its absolute value. The logarithm is representable in many cases where the beta
    /// function itself is too large or too small. The result is rounded only once.
    ///
    /// Special cases:
    /// - $f(\text{NaN},x,p,m)=f(-\infty,x,p,m)=\text{NaN}$
    /// - $f(\infty,x,p,m)=-\infty$ if $x>0$, and $\text{NaN}$ if $x\leq 0$
    /// - $f(\pm0.0,x,p,m)=\infty$ if $x$ is nonzero and not a negative integer
    /// - $f(x,0,p,m)=\infty$ if $x$ is finite, nonzero, and not a negative integer
    /// - $f(0.0,0,p,m)=\infty$ and $f(-0.0,0,p,m)=\text{NaN}$
    /// - $f(x,y,p,m)=\text{NaN}$ if $x$ or $y$ is a negative integer
    /// - $f(x,y,p,m)=\text{NaN}$ if $\mathrm{B}(x,y)<0$
    /// - $f(x,y,p,m)=-\infty$ if $x+y$ is a nonpositive integer and neither $x$ nor $y$ is an
    ///   integer
    /// - $f(1,1,p,m)=0.0$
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
    /// If you know you'll be using `Nearest`, consider using [`Float::ln_beta_float_rational_prec`]
    /// instead. If you know that your target precision is the precision of the [`Float`], consider
    /// using [`Float::ln_beta_float_rational_round`] instead.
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
    /// let y = Rational::from_str("7/3").unwrap();
    ///
    /// let (z, o) = x
    ///     .clone()
    ///     .ln_beta_float_rational_prec_round(y.clone(), 5, Floor);
    /// assert_eq!(z.to_string(), "-0.406");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x
    ///     .clone()
    ///     .ln_beta_float_rational_prec_round(y.clone(), 20, Ceiling);
    /// assert_eq!(z.to_string(), "-0.39363098");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = x.ln_beta_float_rational_prec_round(y, 20, Nearest);
    /// assert_eq!(z.to_string(), "-0.39363098");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_beta_float_rational_prec_round(
        self,
        other: Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        ln_beta_float_rational_prec_round_helper(&self, &other, prec, rm)
    }

    /// Computes $\ln \mathrm{B}(x,y)$, the logarithm of the beta function, of a [`Float`] and a
    /// [`Rational`], rounding the result to the specified precision and with the specified rounding
    /// mode. The [`Float`] is taken by value and the [`Rational`] by reference. An [`Ordering`] is
    /// also returned, indicating whether the rounded value is less than, equal to, or greater than
    /// the exact value. Although `NaN`s are not comparable to any [`Float`], whenever this function
    /// returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = \ln \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\ln \mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, and $m$ is not `Nearest`, then
    ///   $|\varepsilon| < 2^{\lfloor\log_2 |\ln \mathrm{B}(x,y)|\rfloor-p+1}$.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon|
    ///   \leq 2^{\lfloor\log_2 |\ln \mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`Float::ln_beta_float_rational_prec_round`] for the definition of the beta function,
    /// the special cases, and overflow and underflow.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`Float::ln_beta_float_rational_prec_val_ref`] instead. If you know that your target
    /// precision is the precision of the [`Float`], consider using
    /// [`Float::ln_beta_float_rational_round_val_ref`] instead.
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
    /// let y = Rational::from_str("7/3").unwrap();
    ///
    /// let (z, o) = x
    ///     .clone()
    ///     .ln_beta_float_rational_prec_round_val_ref(&y, 5, Floor);
    /// assert_eq!(z.to_string(), "-0.406");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x
    ///     .clone()
    ///     .ln_beta_float_rational_prec_round_val_ref(&y, 20, Ceiling);
    /// assert_eq!(z.to_string(), "-0.39363098");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = x.ln_beta_float_rational_prec_round_val_ref(&y, 20, Nearest);
    /// assert_eq!(z.to_string(), "-0.39363098");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn ln_beta_float_rational_prec_round_val_ref(
        self,
        other: &Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        ln_beta_float_rational_prec_round_helper(&self, other, prec, rm)
    }

    /// Computes $\ln \mathrm{B}(x,y)$, the logarithm of the beta function, of a [`Float`] and a
    /// [`Rational`], rounding the result to the specified precision and with the specified rounding
    /// mode. The [`Float`] is taken by reference and the [`Rational`] by value. An [`Ordering`] is
    /// also returned, indicating whether the rounded value is less than, equal to, or greater than
    /// the exact value. Although `NaN`s are not comparable to any [`Float`], whenever this function
    /// returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = \ln \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\ln \mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, and $m$ is not `Nearest`, then
    ///   $|\varepsilon| < 2^{\lfloor\log_2 |\ln \mathrm{B}(x,y)|\rfloor-p+1}$.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon|
    ///   \leq 2^{\lfloor\log_2 |\ln \mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`Float::ln_beta_float_rational_prec_round`] for the definition of the beta function,
    /// the special cases, and overflow and underflow.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`Float::ln_beta_float_rational_prec_ref_val`] instead. If you know that your target
    /// precision is the precision of the [`Float`], consider using
    /// [`Float::ln_beta_float_rational_round_ref_val`] instead.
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
    /// let y = Rational::from_str("7/3").unwrap();
    ///
    /// let (z, o) = x.ln_beta_float_rational_prec_round_ref_val(y.clone(), 5, Floor);
    /// assert_eq!(z.to_string(), "-0.406");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x.ln_beta_float_rational_prec_round_ref_val(y.clone(), 20, Ceiling);
    /// assert_eq!(z.to_string(), "-0.39363098");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = x.ln_beta_float_rational_prec_round_ref_val(y, 20, Nearest);
    /// assert_eq!(z.to_string(), "-0.39363098");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_beta_float_rational_prec_round_ref_val(
        &self,
        other: Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        ln_beta_float_rational_prec_round_helper(self, &other, prec, rm)
    }

    /// Computes $\ln \mathrm{B}(x,y)$, the logarithm of the beta function, of a [`Float`] and a
    /// [`Rational`], rounding the result to the specified precision and with the specified rounding
    /// mode. Both the [`Float`] and the [`Rational`] are taken by reference. An [`Ordering`] is
    /// also returned, indicating whether the rounded value is less than, equal to, or greater than
    /// the exact value. Although `NaN`s are not comparable to any [`Float`], whenever this function
    /// returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = \ln \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\ln \mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, and $m$ is not `Nearest`, then
    ///   $|\varepsilon| < 2^{\lfloor\log_2 |\ln \mathrm{B}(x,y)|\rfloor-p+1}$.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon|
    ///   \leq 2^{\lfloor\log_2 |\ln \mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`Float::ln_beta_float_rational_prec_round`] for the definition of the beta function,
    /// the special cases, and overflow and underflow.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`Float::ln_beta_float_rational_prec_ref_ref`] instead. If you know that your target
    /// precision is the precision of the [`Float`], consider using
    /// [`Float::ln_beta_float_rational_round_ref_ref`] instead.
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
    /// let y = Rational::from_str("7/3").unwrap();
    ///
    /// let (z, o) = x.ln_beta_float_rational_prec_round_ref_ref(&y, 5, Floor);
    /// assert_eq!(z.to_string(), "-0.406");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x.ln_beta_float_rational_prec_round_ref_ref(&y, 20, Ceiling);
    /// assert_eq!(z.to_string(), "-0.39363098");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = x.ln_beta_float_rational_prec_round_ref_ref(&y, 20, Nearest);
    /// assert_eq!(z.to_string(), "-0.39363098");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn ln_beta_float_rational_prec_round_ref_ref(
        &self,
        other: &Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        ln_beta_float_rational_prec_round_helper(self, other, prec, rm)
    }

    /// Replaces a [`Float`] with $\ln \mathrm{B}(x,y)$, the logarithm of the beta function of it
    /// and a [`Rational`], rounding the result to the specified precision and with the specified
    /// rounding mode. The [`Rational`] is taken by value. An [`Ordering`] is returned, indicating
    /// whether the rounded value is less than, equal to, or greater than the exact value. Although
    /// `NaN`s are not comparable to any [`Float`], whenever this function sets the [`Float`] to
    /// `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \ln \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\ln \mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, and $m$ is not `Nearest`, then
    ///   $|\varepsilon| < 2^{\lfloor\log_2 |\ln \mathrm{B}(x,y)|\rfloor-p+1}$.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon|
    ///   \leq 2^{\lfloor\log_2 |\ln \mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`Float::ln_beta_float_rational_prec_round`] for the definition of the beta function,
    /// the special cases, and overflow and underflow.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`Float::ln_beta_float_rational_prec_assign`] instead. If you know that your target
    /// precision is the precision of the [`Float`], consider using
    /// [`Float::ln_beta_float_rational_round_assign`] instead.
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
    /// let y = Rational::from_str("7/3").unwrap();
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.ln_beta_float_rational_prec_round_assign(y.clone(), 5, Floor),
    ///     Less
    /// );
    /// assert_eq!(x.to_string(), "-0.406");
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.ln_beta_float_rational_prec_round_assign(y.clone(), 20, Ceiling),
    ///     Greater
    /// );
    /// assert_eq!(x.to_string(), "-0.39363098");
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.ln_beta_float_rational_prec_round_assign(y, 20, Nearest),
    ///     Greater
    /// );
    /// assert_eq!(x.to_string(), "-0.39363098");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_beta_float_rational_prec_round_assign(
        &mut self,
        other: Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> Ordering {
        let (z, o) = ln_beta_float_rational_prec_round_helper(self, &other, prec, rm);
        *self = z;
        o
    }

    /// Replaces a [`Float`] with $\ln \mathrm{B}(x,y)$, the logarithm of the beta function of it
    /// and a [`Rational`], rounding the result to the specified precision and with the specified
    /// rounding mode. The [`Rational`] is taken by reference. An [`Ordering`] is returned,
    /// indicating whether the rounded value is less than, equal to, or greater than the exact
    /// value. Although `NaN`s are not comparable to any [`Float`], whenever this function sets the
    /// [`Float`] to `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \ln \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\ln \mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, and $m$ is not `Nearest`, then
    ///   $|\varepsilon| < 2^{\lfloor\log_2 |\ln \mathrm{B}(x,y)|\rfloor-p+1}$.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon|
    ///   \leq 2^{\lfloor\log_2 |\ln \mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`Float::ln_beta_float_rational_prec_round`] for the definition of the beta function,
    /// the special cases, and overflow and underflow.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`Float::ln_beta_float_rational_prec_assign_ref`] instead. If you know that your target
    /// precision is the precision of the [`Float`], consider using
    /// [`Float::ln_beta_float_rational_round_assign_ref`] instead.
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
    /// let y = Rational::from_str("7/3").unwrap();
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.ln_beta_float_rational_prec_round_assign_ref(&y, 5, Floor),
    ///     Less
    /// );
    /// assert_eq!(x.to_string(), "-0.406");
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.ln_beta_float_rational_prec_round_assign_ref(&y, 20, Ceiling),
    ///     Greater
    /// );
    /// assert_eq!(x.to_string(), "-0.39363098");
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.ln_beta_float_rational_prec_round_assign_ref(&y, 20, Nearest),
    ///     Greater
    /// );
    /// assert_eq!(x.to_string(), "-0.39363098");
    /// ```
    #[inline]
    pub fn ln_beta_float_rational_prec_round_assign_ref(
        &mut self,
        other: &Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> Ordering {
        let (z, o) = ln_beta_float_rational_prec_round_helper(self, other, prec, rm);
        *self = z;
        o
    }

    /// Computes $\ln \mathrm{B}(x,y)$, the logarithm of the beta function, of a [`Float`] and a
    /// [`Rational`], rounding the result to the nearest value of the specified precision. Both the
    /// [`Float`] and the [`Rational`] are taken by value. An [`Ordering`] is also returned,
    /// indicating whether the rounded value is less than, equal to, or greater than the exact
    /// value. Although `NaN`s are not comparable to any [`Float`], whenever this function returns a
    /// `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p) = \ln \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\ln \mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\ln \mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`Float::ln_beta_float_rational_prec_round`] for the definition of the beta function,
    /// the special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::ln_beta_float_rational_prec_round`] instead.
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
    /// let y = Rational::from_str("7/3").unwrap();
    ///
    /// let (z, o) = x.clone().ln_beta_float_rational_prec(y.clone(), 5);
    /// assert_eq!(z.to_string(), "-0.391");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = x.ln_beta_float_rational_prec(y, 20);
    /// assert_eq!(z.to_string(), "-0.39363098");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_beta_float_rational_prec(self, other: Rational, prec: u64) -> (Self, Ordering) {
        ln_beta_float_rational_prec_round_helper(&self, &other, prec, Nearest)
    }

    /// Computes $\ln \mathrm{B}(x,y)$, the logarithm of the beta function, of a [`Float`] and a
    /// [`Rational`], rounding the result to the nearest value of the specified precision. The
    /// [`Float`] is taken by value and the [`Rational`] by reference. An [`Ordering`] is also
    /// returned, indicating whether the rounded value is less than, equal to, or greater than the
    /// exact value. Although `NaN`s are not comparable to any [`Float`], whenever this function
    /// returns a `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p) = \ln \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\ln \mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\ln \mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`Float::ln_beta_float_rational_prec_round`] for the definition of the beta function,
    /// the special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::ln_beta_float_rational_prec_round_val_ref`] instead.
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
    /// let y = Rational::from_str("7/3").unwrap();
    ///
    /// let (z, o) = x.clone().ln_beta_float_rational_prec_val_ref(&y, 5);
    /// assert_eq!(z.to_string(), "-0.391");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = x.ln_beta_float_rational_prec_val_ref(&y, 20);
    /// assert_eq!(z.to_string(), "-0.39363098");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn ln_beta_float_rational_prec_val_ref(
        self,
        other: &Rational,
        prec: u64,
    ) -> (Self, Ordering) {
        ln_beta_float_rational_prec_round_helper(&self, other, prec, Nearest)
    }

    /// Computes $\ln \mathrm{B}(x,y)$, the logarithm of the beta function, of a [`Float`] and a
    /// [`Rational`], rounding the result to the nearest value of the specified precision. The
    /// [`Float`] is taken by reference and the [`Rational`] by value. An [`Ordering`] is also
    /// returned, indicating whether the rounded value is less than, equal to, or greater than the
    /// exact value. Although `NaN`s are not comparable to any [`Float`], whenever this function
    /// returns a `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p) = \ln \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\ln \mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\ln \mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`Float::ln_beta_float_rational_prec_round`] for the definition of the beta function,
    /// the special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::ln_beta_float_rational_prec_round_ref_val`] instead.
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
    /// let y = Rational::from_str("7/3").unwrap();
    ///
    /// let (z, o) = x.ln_beta_float_rational_prec_ref_val(y.clone(), 5);
    /// assert_eq!(z.to_string(), "-0.391");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = x.ln_beta_float_rational_prec_ref_val(y, 20);
    /// assert_eq!(z.to_string(), "-0.39363098");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_beta_float_rational_prec_ref_val(
        &self,
        other: Rational,
        prec: u64,
    ) -> (Self, Ordering) {
        ln_beta_float_rational_prec_round_helper(self, &other, prec, Nearest)
    }

    /// Computes $\ln \mathrm{B}(x,y)$, the logarithm of the beta function, of a [`Float`] and a
    /// [`Rational`], rounding the result to the nearest value of the specified precision. Both the
    /// [`Float`] and the [`Rational`] are taken by reference. An [`Ordering`] is also returned,
    /// indicating whether the rounded value is less than, equal to, or greater than the exact
    /// value. Although `NaN`s are not comparable to any [`Float`], whenever this function returns a
    /// `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p) = \ln \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\ln \mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\ln \mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`Float::ln_beta_float_rational_prec_round`] for the definition of the beta function,
    /// the special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::ln_beta_float_rational_prec_round_ref_ref`] instead.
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
    /// let y = Rational::from_str("7/3").unwrap();
    ///
    /// let (z, o) = x.ln_beta_float_rational_prec_ref_ref(&y, 5);
    /// assert_eq!(z.to_string(), "-0.391");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = x.ln_beta_float_rational_prec_ref_ref(&y, 20);
    /// assert_eq!(z.to_string(), "-0.39363098");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn ln_beta_float_rational_prec_ref_ref(
        &self,
        other: &Rational,
        prec: u64,
    ) -> (Self, Ordering) {
        ln_beta_float_rational_prec_round_helper(self, other, prec, Nearest)
    }

    /// Replaces a [`Float`] with $\ln \mathrm{B}(x,y)$, the logarithm of the beta function of it
    /// and a [`Rational`], rounding the result to the nearest value of the specified precision. The
    /// [`Rational`] is taken by value. An [`Ordering`] is returned, indicating whether the rounded
    /// value is less than, equal to, or greater than the exact value. Although `NaN`s are not
    /// comparable to any [`Float`], whenever this function sets the [`Float`] to `NaN` it also
    /// returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets \ln \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\ln \mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\ln \mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`Float::ln_beta_float_rational_prec_round`] for the definition of the beta function,
    /// the special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::ln_beta_float_rational_prec_round_assign`] instead.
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
    /// let y = Rational::from_str("7/3").unwrap();
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(x.ln_beta_float_rational_prec_assign(y.clone(), 5), Greater);
    /// assert_eq!(x.to_string(), "-0.391");
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(x.ln_beta_float_rational_prec_assign(y, 20), Greater);
    /// assert_eq!(x.to_string(), "-0.39363098");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_beta_float_rational_prec_assign(&mut self, other: Rational, prec: u64) -> Ordering {
        let (z, o) = ln_beta_float_rational_prec_round_helper(self, &other, prec, Nearest);
        *self = z;
        o
    }

    /// Replaces a [`Float`] with $\ln \mathrm{B}(x,y)$, the logarithm of the beta function of it
    /// and a [`Rational`], rounding the result to the nearest value of the specified precision. The
    /// [`Rational`] is taken by reference. An [`Ordering`] is returned, indicating whether the
    /// rounded value is less than, equal to, or greater than the exact value. Although `NaN`s are
    /// not comparable to any [`Float`], whenever this function sets the [`Float`] to `NaN` it also
    /// returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets \ln \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\ln \mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\ln \mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`Float::ln_beta_float_rational_prec_round`] for the definition of the beta function,
    /// the special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::ln_beta_float_rational_prec_round_assign_ref`] instead.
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
    /// let y = Rational::from_str("7/3").unwrap();
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(x.ln_beta_float_rational_prec_assign_ref(&y, 5), Greater);
    /// assert_eq!(x.to_string(), "-0.391");
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(x.ln_beta_float_rational_prec_assign_ref(&y, 20), Greater);
    /// assert_eq!(x.to_string(), "-0.39363098");
    /// ```
    #[inline]
    pub fn ln_beta_float_rational_prec_assign_ref(
        &mut self,
        other: &Rational,
        prec: u64,
    ) -> Ordering {
        let (z, o) = ln_beta_float_rational_prec_round_helper(self, other, prec, Nearest);
        *self = z;
        o
    }

    /// Computes $\ln \mathrm{B}(x,y)$, the logarithm of the beta function, of a [`Float`] and a
    /// [`Rational`], rounding the result with the specified rounding mode. Both the [`Float`] and
    /// the [`Rational`] are taken by value. An [`Ordering`] is also returned, indicating whether
    /// the rounded value is less than, equal to, or greater than the exact value. Although `NaN`s
    /// are not comparable to any [`Float`], whenever this function returns a `NaN` it also returns
    /// `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m) = \ln \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\ln \mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, and $m$ is not `Nearest`, then
    ///   $|\varepsilon| < 2^{\lfloor\log_2 |\ln \mathrm{B}(x,y)|\rfloor-p+1}$.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon|
    ///   \leq 2^{\lfloor\log_2 |\ln \mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the precision of the [`Float`].
    ///
    /// See [`Float::ln_beta_float_rational_prec_round`] for the definition of the beta function,
    /// the special cases, and overflow and underflow.
    ///
    /// If you want to specify an output precision, consider using
    /// [`Float::ln_beta_float_rational_prec_round`] instead.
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
    /// let y = Rational::from_str("7/3").unwrap();
    ///
    /// let (z, o) = x.clone().ln_beta_float_rational_round(y.clone(), Floor);
    /// assert_eq!(z.to_string(), "-0.50");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x.ln_beta_float_rational_round(y, Ceiling);
    /// assert_eq!(z.to_string(), "-0.38");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_beta_float_rational_round(
        self,
        other: Rational,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        let prec = self.significant_bits();
        ln_beta_float_rational_prec_round_helper(&self, &other, prec, rm)
    }

    /// Computes $\ln \mathrm{B}(x,y)$, the logarithm of the beta function, of a [`Float`] and a
    /// [`Rational`], rounding the result with the specified rounding mode. The [`Float`] is taken
    /// by value and the [`Rational`] by reference. An [`Ordering`] is also returned, indicating
    /// whether the rounded value is less than, equal to, or greater than the exact value. Although
    /// `NaN`s are not comparable to any [`Float`], whenever this function returns a `NaN` it also
    /// returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m) = \ln \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\ln \mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, and $m$ is not `Nearest`, then
    ///   $|\varepsilon| < 2^{\lfloor\log_2 |\ln \mathrm{B}(x,y)|\rfloor-p+1}$.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon|
    ///   \leq 2^{\lfloor\log_2 |\ln \mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the precision of the [`Float`].
    ///
    /// See [`Float::ln_beta_float_rational_prec_round`] for the definition of the beta function,
    /// the special cases, and overflow and underflow.
    ///
    /// If you want to specify an output precision, consider using
    /// [`Float::ln_beta_float_rational_prec_round_val_ref`] instead.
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
    /// let y = Rational::from_str("7/3").unwrap();
    ///
    /// let (z, o) = x.clone().ln_beta_float_rational_round_val_ref(&y, Floor);
    /// assert_eq!(z.to_string(), "-0.50");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x.ln_beta_float_rational_round_val_ref(&y, Ceiling);
    /// assert_eq!(z.to_string(), "-0.38");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn ln_beta_float_rational_round_val_ref(
        self,
        other: &Rational,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        let prec = self.significant_bits();
        ln_beta_float_rational_prec_round_helper(&self, other, prec, rm)
    }

    /// Computes $\ln \mathrm{B}(x,y)$, the logarithm of the beta function, of a [`Float`] and a
    /// [`Rational`], rounding the result with the specified rounding mode. The [`Float`] is taken
    /// by reference and the [`Rational`] by value. An [`Ordering`] is also returned, indicating
    /// whether the rounded value is less than, equal to, or greater than the exact value. Although
    /// `NaN`s are not comparable to any [`Float`], whenever this function returns a `NaN` it also
    /// returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m) = \ln \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\ln \mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, and $m$ is not `Nearest`, then
    ///   $|\varepsilon| < 2^{\lfloor\log_2 |\ln \mathrm{B}(x,y)|\rfloor-p+1}$.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon|
    ///   \leq 2^{\lfloor\log_2 |\ln \mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the precision of the [`Float`].
    ///
    /// See [`Float::ln_beta_float_rational_prec_round`] for the definition of the beta function,
    /// the special cases, and overflow and underflow.
    ///
    /// If you want to specify an output precision, consider using
    /// [`Float::ln_beta_float_rational_prec_round_ref_val`] instead.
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
    /// let y = Rational::from_str("7/3").unwrap();
    ///
    /// let (z, o) = x.ln_beta_float_rational_round_ref_val(y.clone(), Floor);
    /// assert_eq!(z.to_string(), "-0.50");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x.ln_beta_float_rational_round_ref_val(y, Ceiling);
    /// assert_eq!(z.to_string(), "-0.38");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_beta_float_rational_round_ref_val(
        &self,
        other: Rational,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        let prec = self.significant_bits();
        ln_beta_float_rational_prec_round_helper(self, &other, prec, rm)
    }

    /// Computes $\ln \mathrm{B}(x,y)$, the logarithm of the beta function, of a [`Float`] and a
    /// [`Rational`], rounding the result with the specified rounding mode. Both the [`Float`] and
    /// the [`Rational`] are taken by reference. An [`Ordering`] is also returned, indicating
    /// whether the rounded value is less than, equal to, or greater than the exact value. Although
    /// `NaN`s are not comparable to any [`Float`], whenever this function returns a `NaN` it also
    /// returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m) = \ln \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\ln \mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, and $m$ is not `Nearest`, then
    ///   $|\varepsilon| < 2^{\lfloor\log_2 |\ln \mathrm{B}(x,y)|\rfloor-p+1}$.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon|
    ///   \leq 2^{\lfloor\log_2 |\ln \mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the precision of the [`Float`].
    ///
    /// See [`Float::ln_beta_float_rational_prec_round`] for the definition of the beta function,
    /// the special cases, and overflow and underflow.
    ///
    /// If you want to specify an output precision, consider using
    /// [`Float::ln_beta_float_rational_prec_round_ref_ref`] instead.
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
    /// let y = Rational::from_str("7/3").unwrap();
    ///
    /// let (z, o) = x.ln_beta_float_rational_round_ref_ref(&y, Floor);
    /// assert_eq!(z.to_string(), "-0.50");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x.ln_beta_float_rational_round_ref_ref(&y, Ceiling);
    /// assert_eq!(z.to_string(), "-0.38");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn ln_beta_float_rational_round_ref_ref(
        &self,
        other: &Rational,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        let prec = self.significant_bits();
        ln_beta_float_rational_prec_round_helper(self, other, prec, rm)
    }

    /// Replaces a [`Float`] with $\ln \mathrm{B}(x,y)$, the logarithm of the beta function of it
    /// and a [`Rational`], rounding the result with the specified rounding mode. The [`Rational`]
    /// is taken by value. An [`Ordering`] is returned, indicating whether the rounded value is less
    /// than, equal to, or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`Float`], whenever this function sets the [`Float`] to `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \ln \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\ln \mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, and $m$ is not `Nearest`, then
    ///   $|\varepsilon| < 2^{\lfloor\log_2 |\ln \mathrm{B}(x,y)|\rfloor-p+1}$.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon|
    ///   \leq 2^{\lfloor\log_2 |\ln \mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the precision of the [`Float`].
    ///
    /// See [`Float::ln_beta_float_rational_prec_round`] for the definition of the beta function,
    /// the special cases, and overflow and underflow.
    ///
    /// If you want to specify an output precision, consider using
    /// [`Float::ln_beta_float_rational_prec_round_assign`] instead.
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
    /// let y = Rational::from_str("7/3").unwrap();
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.ln_beta_float_rational_round_assign(y.clone(), Floor),
    ///     Less
    /// );
    /// assert_eq!(x.to_string(), "-0.50");
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(x.ln_beta_float_rational_round_assign(y, Ceiling), Greater);
    /// assert_eq!(x.to_string(), "-0.38");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_beta_float_rational_round_assign(
        &mut self,
        other: Rational,
        rm: RoundingMode,
    ) -> Ordering {
        let prec = self.significant_bits();
        let (z, o) = ln_beta_float_rational_prec_round_helper(self, &other, prec, rm);
        *self = z;
        o
    }

    /// Replaces a [`Float`] with $\ln \mathrm{B}(x,y)$, the logarithm of the beta function of it
    /// and a [`Rational`], rounding the result with the specified rounding mode. The [`Rational`]
    /// is taken by reference. An [`Ordering`] is returned, indicating whether the rounded value is
    /// less than, equal to, or greater than the exact value. Although `NaN`s are not comparable to
    /// any [`Float`], whenever this function sets the [`Float`] to `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \ln \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\ln \mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, and $m$ is not `Nearest`, then
    ///   $|\varepsilon| < 2^{\lfloor\log_2 |\ln \mathrm{B}(x,y)|\rfloor-p+1}$.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon|
    ///   \leq 2^{\lfloor\log_2 |\ln \mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the precision of the [`Float`].
    ///
    /// See [`Float::ln_beta_float_rational_prec_round`] for the definition of the beta function,
    /// the special cases, and overflow and underflow.
    ///
    /// If you want to specify an output precision, consider using
    /// [`Float::ln_beta_float_rational_prec_round_assign_ref`] instead.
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
    /// let y = Rational::from_str("7/3").unwrap();
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(x.ln_beta_float_rational_round_assign_ref(&y, Floor), Less);
    /// assert_eq!(x.to_string(), "-0.50");
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.ln_beta_float_rational_round_assign_ref(&y, Ceiling),
    ///     Greater
    /// );
    /// assert_eq!(x.to_string(), "-0.38");
    /// ```
    #[inline]
    pub fn ln_beta_float_rational_round_assign_ref(
        &mut self,
        other: &Rational,
        rm: RoundingMode,
    ) -> Ordering {
        let prec = self.significant_bits();
        let (z, o) = ln_beta_float_rational_prec_round_helper(self, other, prec, rm);
        *self = z;
        o
    }
}

impl LnBeta<Self> for Float {
    type Output = Self;

    /// Computes $\ln \mathrm{B}(x,y)$, the logarithm of the beta function, of two [`Float`]s. Both
    /// [`Float`]s are taken by value.
    ///
    /// If the exact value is equidistant from two values with the output precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y) = \ln \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\ln \mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\ln \mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the maximum of the precisions of the
    /// inputs.
    ///
    /// See [`Float::ln_beta_prec_round`] for the definition of the beta function, the special
    /// cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::ln_beta_round`] instead. If you want to specify the output precision, consider
    /// using [`Float::ln_beta_prec`]. If you want both of these things, consider using
    /// [`Float::ln_beta_prec_round`].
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
    /// use malachite_base::num::gamma::traits::LnBeta;
    /// use malachite_float::Float;
    ///
    /// let x = Float::from_str("0.75").unwrap();
    /// let y = Float::from_str("2.3").unwrap();
    /// assert_eq!(x.ln_beta(y).to_string(), "-0.3867");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    fn ln_beta(self, other: Self) -> Self {
        let prec = max(self.significant_bits(), other.significant_bits());
        ln_beta_prec_round_helper(&self, &other, prec, Nearest).0
    }
}

impl LnBeta<&Self> for Float {
    type Output = Self;

    /// Computes $\ln \mathrm{B}(x,y)$, the logarithm of the beta function, of two [`Float`]s. The
    /// first [`Float`] is taken by value and the second by reference.
    ///
    /// If the exact value is equidistant from two values with the output precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y) = \ln \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\ln \mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\ln \mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the maximum of the precisions of the
    /// inputs.
    ///
    /// See [`Float::ln_beta_prec_round`] for the definition of the beta function, the special
    /// cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::ln_beta_round_val_ref`] instead. If you want to specify the output precision,
    /// consider using [`Float::ln_beta_prec_val_ref`]. If you want both of these things, consider
    /// using [`Float::ln_beta_prec_round_val_ref`].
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
    /// use malachite_base::num::gamma::traits::LnBeta;
    /// use malachite_float::Float;
    ///
    /// let x = Float::from_str("0.75").unwrap();
    /// let y = Float::from_str("2.3").unwrap();
    /// assert_eq!(x.ln_beta(&y).to_string(), "-0.3867");
    /// ```
    #[inline]
    fn ln_beta(self, other: &Self) -> Self {
        let prec = max(self.significant_bits(), other.significant_bits());
        ln_beta_prec_round_helper(&self, other, prec, Nearest).0
    }
}

impl LnBeta<Float> for &Float {
    type Output = Float;

    /// Computes $\ln \mathrm{B}(x,y)$, the logarithm of the beta function, of two [`Float`]s. The
    /// first [`Float`] is taken by reference and the second by value.
    ///
    /// If the exact value is equidistant from two values with the output precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y) = \ln \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\ln \mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\ln \mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the maximum of the precisions of the
    /// inputs.
    ///
    /// See [`Float::ln_beta_prec_round`] for the definition of the beta function, the special
    /// cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::ln_beta_round_ref_val`] instead. If you want to specify the output precision,
    /// consider using [`Float::ln_beta_prec_ref_val`]. If you want both of these things, consider
    /// using [`Float::ln_beta_prec_round_ref_val`].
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
    /// use malachite_base::num::gamma::traits::LnBeta;
    /// use malachite_float::Float;
    ///
    /// let x = Float::from_str("0.75").unwrap();
    /// let y = Float::from_str("2.3").unwrap();
    /// assert_eq!((&x).ln_beta(y).to_string(), "-0.3867");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    fn ln_beta(self, other: Float) -> Float {
        let prec = max(self.significant_bits(), other.significant_bits());
        ln_beta_prec_round_helper(self, &other, prec, Nearest).0
    }
}

impl LnBeta<&Float> for &Float {
    type Output = Float;

    /// Computes $\ln \mathrm{B}(x,y)$, the logarithm of the beta function, of two [`Float`]s. Both
    /// [`Float`]s are taken by reference.
    ///
    /// If the exact value is equidistant from two values with the output precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y) = \ln \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\ln \mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\ln \mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the maximum of the precisions of the
    /// inputs.
    ///
    /// See [`Float::ln_beta_prec_round`] for the definition of the beta function, the special
    /// cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::ln_beta_round_ref_ref`] instead. If you want to specify the output precision,
    /// consider using [`Float::ln_beta_prec_ref_ref`]. If you want both of these things, consider
    /// using [`Float::ln_beta_prec_round_ref_ref`].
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
    /// use malachite_base::num::gamma::traits::LnBeta;
    /// use malachite_float::Float;
    ///
    /// let x = Float::from_str("0.75").unwrap();
    /// let y = Float::from_str("2.3").unwrap();
    /// assert_eq!((&x).ln_beta(&y).to_string(), "-0.3867");
    /// ```
    #[inline]
    fn ln_beta(self, other: &Float) -> Float {
        let prec = max(self.significant_bits(), other.significant_bits());
        ln_beta_prec_round_helper(self, other, prec, Nearest).0
    }
}

impl LnBetaAssign<Self> for Float {
    /// Replaces a [`Float`] with $\ln \mathrm{B}(x,y)$, the logarithm of the beta function of it
    /// and another [`Float`]. The [`Float`] on the right-hand side is taken by value.
    ///
    /// If the exact value is equidistant from two values with the output precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets \ln \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\ln \mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\ln \mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the maximum of the precisions of the
    /// inputs.
    ///
    /// See [`Float::ln_beta_prec_round`] for the definition of the beta function, the special
    /// cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::ln_beta_round_assign`] instead. If you want to specify the output precision,
    /// consider using [`Float::ln_beta_prec_assign`]. If you want both of these things, consider
    /// using [`Float::ln_beta_prec_round_assign`].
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
    /// use malachite_base::num::gamma::traits::LnBetaAssign;
    /// use malachite_float::Float;
    ///
    /// let y = Float::from_str("2.3").unwrap();
    /// let mut x = Float::from_str("0.75").unwrap();
    /// x.ln_beta_assign(y);
    /// assert_eq!(x.to_string(), "-0.3867");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    fn ln_beta_assign(&mut self, other: Self) {
        let prec = max(self.significant_bits(), other.significant_bits());
        *self = ln_beta_prec_round_helper(self, &other, prec, Nearest).0;
    }
}

impl LnBetaAssign<&Self> for Float {
    /// Replaces a [`Float`] with $\ln \mathrm{B}(x,y)$, the logarithm of the beta function of it
    /// and another [`Float`]. The [`Float`] on the right-hand side is taken by reference.
    ///
    /// If the exact value is equidistant from two values with the output precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets \ln \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\ln \mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\ln \mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the maximum of the precisions of the
    /// inputs.
    ///
    /// See [`Float::ln_beta_prec_round`] for the definition of the beta function, the special
    /// cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::ln_beta_round_assign_ref`] instead. If you want to specify the output precision,
    /// consider using [`Float::ln_beta_prec_assign_ref`]. If you want both of these things,
    /// consider using [`Float::ln_beta_prec_round_assign_ref`].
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
    /// use malachite_base::num::gamma::traits::LnBetaAssign;
    /// use malachite_float::Float;
    ///
    /// let y = Float::from_str("2.3").unwrap();
    /// let mut x = Float::from_str("0.75").unwrap();
    /// x.ln_beta_assign(&y);
    /// assert_eq!(x.to_string(), "-0.3867");
    /// ```
    #[inline]
    fn ln_beta_assign(&mut self, other: &Self) {
        let prec = max(self.significant_bits(), other.significant_bits());
        *self = ln_beta_prec_round_helper(self, other, prec, Nearest).0;
    }
}

impl LnBeta<Rational> for Float {
    type Output = Self;

    /// Computes $\ln \mathrm{B}(x,y)$, the logarithm of the beta function, of a [`Float`] and a
    /// [`Rational`]. Both the [`Float`] and the [`Rational`] are taken by value.
    ///
    /// If the exact value is equidistant from two values with the output precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y) = \ln \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\ln \mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\ln \mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the precision of the [`Float`].
    ///
    /// See [`Float::ln_beta_float_rational_prec_round`] for the definition of the beta function,
    /// the special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::ln_beta_float_rational_round`] instead. If you want to specify the output
    /// precision, consider using [`Float::ln_beta_float_rational_prec`]. If you want both of these
    /// things, consider using [`Float::ln_beta_float_rational_prec_round`].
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
    /// use malachite_base::num::gamma::traits::LnBeta;
    /// use malachite_float::Float;
    /// use malachite_q::Rational;
    ///
    /// let x = Float::from_str("0.75").unwrap();
    /// let y = Rational::from_str("7/3").unwrap();
    /// assert_eq!(x.ln_beta(y).to_string(), "-0.38");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    fn ln_beta(self, other: Rational) -> Self {
        let prec = self.significant_bits();
        ln_beta_float_rational_prec_round_helper(&self, &other, prec, Nearest).0
    }
}

impl LnBeta<&Rational> for Float {
    type Output = Self;

    /// Computes $\ln \mathrm{B}(x,y)$, the logarithm of the beta function, of a [`Float`] and a
    /// [`Rational`]. The [`Float`] is taken by value and the [`Rational`] by reference.
    ///
    /// If the exact value is equidistant from two values with the output precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y) = \ln \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\ln \mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\ln \mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the precision of the [`Float`].
    ///
    /// See [`Float::ln_beta_float_rational_prec_round`] for the definition of the beta function,
    /// the special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::ln_beta_float_rational_round_val_ref`] instead. If you want to specify the output
    /// precision, consider using [`Float::ln_beta_float_rational_prec_val_ref`]. If you want both
    /// of these things, consider using [`Float::ln_beta_float_rational_prec_round_val_ref`].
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
    /// use malachite_base::num::gamma::traits::LnBeta;
    /// use malachite_float::Float;
    /// use malachite_q::Rational;
    ///
    /// let x = Float::from_str("0.75").unwrap();
    /// let y = Rational::from_str("7/3").unwrap();
    /// assert_eq!(x.ln_beta(&y).to_string(), "-0.38");
    /// ```
    #[inline]
    fn ln_beta(self, other: &Rational) -> Self {
        let prec = self.significant_bits();
        ln_beta_float_rational_prec_round_helper(&self, other, prec, Nearest).0
    }
}

impl LnBeta<Rational> for &Float {
    type Output = Float;

    /// Computes $\ln \mathrm{B}(x,y)$, the logarithm of the beta function, of a [`Float`] and a
    /// [`Rational`]. The [`Float`] is taken by reference and the [`Rational`] by value.
    ///
    /// If the exact value is equidistant from two values with the output precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y) = \ln \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\ln \mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\ln \mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the precision of the [`Float`].
    ///
    /// See [`Float::ln_beta_float_rational_prec_round`] for the definition of the beta function,
    /// the special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::ln_beta_float_rational_round_ref_val`] instead. If you want to specify the output
    /// precision, consider using [`Float::ln_beta_float_rational_prec_ref_val`]. If you want both
    /// of these things, consider using [`Float::ln_beta_float_rational_prec_round_ref_val`].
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
    /// use malachite_base::num::gamma::traits::LnBeta;
    /// use malachite_float::Float;
    /// use malachite_q::Rational;
    ///
    /// let x = Float::from_str("0.75").unwrap();
    /// let y = Rational::from_str("7/3").unwrap();
    /// assert_eq!((&x).ln_beta(y).to_string(), "-0.38");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    fn ln_beta(self, other: Rational) -> Float {
        let prec = self.significant_bits();
        ln_beta_float_rational_prec_round_helper(self, &other, prec, Nearest).0
    }
}

impl LnBeta<&Rational> for &Float {
    type Output = Float;

    /// Computes $\ln \mathrm{B}(x,y)$, the logarithm of the beta function, of a [`Float`] and a
    /// [`Rational`]. Both the [`Float`] and the [`Rational`] are taken by reference.
    ///
    /// If the exact value is equidistant from two values with the output precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y) = \ln \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\ln \mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\ln \mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the precision of the [`Float`].
    ///
    /// See [`Float::ln_beta_float_rational_prec_round`] for the definition of the beta function,
    /// the special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::ln_beta_float_rational_round_ref_ref`] instead. If you want to specify the output
    /// precision, consider using [`Float::ln_beta_float_rational_prec_ref_ref`]. If you want both
    /// of these things, consider using [`Float::ln_beta_float_rational_prec_round_ref_ref`].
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
    /// use malachite_base::num::gamma::traits::LnBeta;
    /// use malachite_float::Float;
    /// use malachite_q::Rational;
    ///
    /// let x = Float::from_str("0.75").unwrap();
    /// let y = Rational::from_str("7/3").unwrap();
    /// assert_eq!((&x).ln_beta(&y).to_string(), "-0.38");
    /// ```
    #[inline]
    fn ln_beta(self, other: &Rational) -> Float {
        let prec = self.significant_bits();
        ln_beta_float_rational_prec_round_helper(self, other, prec, Nearest).0
    }
}

impl LnBetaAssign<Rational> for Float {
    /// Replaces a [`Float`] with $\ln \mathrm{B}(x,y)$, the logarithm of the beta function of it
    /// and a [`Rational`]. The [`Rational`] is taken by value.
    ///
    /// If the exact value is equidistant from two values with the output precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets \ln \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\ln \mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\ln \mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the precision of the [`Float`].
    ///
    /// See [`Float::ln_beta_float_rational_prec_round`] for the definition of the beta function,
    /// the special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::ln_beta_float_rational_round_assign`] instead. If you want to specify the output
    /// precision, consider using [`Float::ln_beta_float_rational_prec_assign`]. If you want both of
    /// these things, consider using [`Float::ln_beta_float_rational_prec_round_assign`].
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
    /// use malachite_base::num::gamma::traits::LnBetaAssign;
    /// use malachite_float::Float;
    /// use malachite_q::Rational;
    ///
    /// let y = Rational::from_str("7/3").unwrap();
    /// let mut x = Float::from_str("0.75").unwrap();
    /// x.ln_beta_assign(y);
    /// assert_eq!(x.to_string(), "-0.38");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    fn ln_beta_assign(&mut self, other: Rational) {
        let prec = self.significant_bits();
        *self = ln_beta_float_rational_prec_round_helper(self, &other, prec, Nearest).0;
    }
}

impl LnBetaAssign<&Rational> for Float {
    /// Replaces a [`Float`] with $\ln \mathrm{B}(x,y)$, the logarithm of the beta function of it
    /// and a [`Rational`]. The [`Rational`] is taken by reference.
    ///
    /// If the exact value is equidistant from two values with the output precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets \ln \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\ln \mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\ln \mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the precision of the [`Float`].
    ///
    /// See [`Float::ln_beta_float_rational_prec_round`] for the definition of the beta function,
    /// the special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::ln_beta_float_rational_round_assign_ref`] instead. If you want to specify the
    /// output precision, consider using [`Float::ln_beta_float_rational_prec_assign_ref`]. If you
    /// want both of these things, consider using
    /// [`Float::ln_beta_float_rational_prec_round_assign_ref`].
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
    /// use malachite_base::num::gamma::traits::LnBetaAssign;
    /// use malachite_float::Float;
    /// use malachite_q::Rational;
    ///
    /// let y = Rational::from_str("7/3").unwrap();
    /// let mut x = Float::from_str("0.75").unwrap();
    /// x.ln_beta_assign(&y);
    /// assert_eq!(x.to_string(), "-0.38");
    /// ```
    #[inline]
    fn ln_beta_assign(&mut self, other: &Rational) {
        let prec = self.significant_bits();
        *self = ln_beta_float_rational_prec_round_helper(self, other, prec, Nearest).0;
    }
}

/// Computes $\ln \mathrm{B}(x,y)$, the logarithm of the beta function, of two primitive floats.
///
/// $$
/// f(x,y) = \ln \mathrm{B}(x,y)+\varepsilon.
/// $$
/// - If $\ln \mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
///   to be 0.
/// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| < 2^{\lfloor\log_2 |\ln
///   \mathrm{B}(x,y)|\rfloor-p}$.
///
/// Here $p$ is the precision of the output (typically 24 if `T` is a [`f32`] and 53 if `T` is a
/// [`f64`], but less if the output is subnormal).
///
/// See [`Float::ln_beta_prec_round`] for the definition of the beta function.
///
/// Special cases:
/// - $f(\text{NaN},x)=f(x,\text{NaN})=f(-\infty,x)=f(x,-\infty)=\text{NaN}$
/// - $f(\infty,x)=f(x,\infty)=-\infty$ if $x>0$, and $\text{NaN}$ if $x\leq 0$
/// - $f(\pm0.0,x)=f(x,\pm0.0)=\infty$ if $x$ is finite, nonzero, and not a negative integer
/// - $f(0.0,0.0)=f(-0.0,-0.0)=\infty$ and $f(0.0,-0.0)=f(-0.0,0.0)=\text{NaN}$
/// - $f(x,y)=\text{NaN}$ if $x$ or $y$ is a negative integer
/// - $f(x,y)=\text{NaN}$ if $\mathrm{B}(x,y)<0$
/// - $f(x,y)=-\infty$ if $x+y$ is a nonpositive integer and neither $x$ nor $y$ is an integer
/// - $f(1,1)=0.0$
///
/// # Worst-case complexity
/// Constant time and additional memory.
///
/// # Examples
/// ```
/// use malachite_base::num::float::NiceFloat;
/// use malachite_float::float::gamma::ln_beta::primitive_float_ln_beta;
///
/// assert_eq!(
///     NiceFloat(primitive_float_ln_beta(0.75f32, 2.3)),
///     NiceFloat(-0.38230646)
/// );
/// assert_eq!(
///     NiceFloat(primitive_float_ln_beta(0.75f64, 2.3)),
///     NiceFloat(-0.3823064784265626)
/// );
/// ```
#[allow(clippy::type_repetition_in_bounds)]
#[inline]
pub fn primitive_float_ln_beta<T: PrimitiveFloat>(x: T, y: T) -> T
where
    Float: From<T> + PartialOrd<T>,
    for<'a> T: ExactFrom<&'a Float> + RoundingFrom<&'a Float>,
{
    emulate_float_float_to_float_fn(Float::ln_beta_prec, x, y)
}

/// Computes $\ln \mathrm{B}(x,y)$, the logarithm of the beta function, of two [`Rational`]s,
/// returning the result as a primitive float.
///
/// $$
/// f(x,y) = \ln \mathrm{B}(x,y)+\varepsilon.
/// $$
/// - If $\ln \mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
///   to be 0.
/// - If $\ln \mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| < 2^{\lfloor\log_2 |\ln
///   \mathrm{B}(x,y)|\rfloor-p}$.
///
/// Here $p$ is the precision of the output (typically 24 if `T` is a [`f32`] and 53 if `T` is a
/// [`f64`], but less if the output is subnormal).
///
/// See [`Float::ln_beta_prec_round`] for the definition of the beta function.
///
/// Special cases:
/// - $f(0,x)=f(x,0)=\infty$ if $x$ is not a negative integer
/// - $f(x,y)=\text{NaN}$ if $x$ or $y$ is a negative integer
/// - $f(x,y)=\text{NaN}$ if $\mathrm{B}(x,y)<0$
/// - $f(x,y)=-\infty$ if $x+y$ is a nonpositive integer and neither $x$ nor $y$ is an integer
/// - $f(1,1)=0.0$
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
/// use malachite_float::float::gamma::ln_beta::primitive_float_ln_beta_rational;
/// use malachite_q::Rational;
///
/// let x = Rational::from_signeds(2, 3);
/// let y = Rational::from_signeds(7, 5);
/// assert_eq!(
///     NiceFloat(primitive_float_ln_beta_rational::<f32>(&x, &y)),
///     NiceFloat(0.15393811)
/// );
/// assert_eq!(
///     NiceFloat(primitive_float_ln_beta_rational::<f64>(&x, &y)),
///     NiceFloat(0.15393811100175178)
/// );
/// ```
#[allow(clippy::type_repetition_in_bounds)]
#[inline]
pub fn primitive_float_ln_beta_rational<T: PrimitiveFloat>(x: &Rational, y: &Rational) -> T
where
    Float: PartialOrd<T>,
    for<'a> T: ExactFrom<&'a Float> + RoundingFrom<&'a Float>,
{
    emulate_rational_rational_to_float_fn(Float::ln_beta_rational_prec_ref_ref, x, y)
}
