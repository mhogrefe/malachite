// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::big_exponent_float::bracket::{
    Bracket, encl_add, encl_neg, encl_sub, rounding_possible, strict_bracket,
};
use crate::big_exponent_float::gamma::beta::{BetaArguments, BetaParts};
use crate::big_exponent_float::gamma::gamma::{LnGammaState, ln_of_encl};
use core::cmp::Ordering::{self, *};
use core::cmp::max;
use malachite_base::num::basic::traits::{Infinity, NaN, NegativeInfinity, Zero};
use malachite_base::num::conversion::traits::IsInteger;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_q::Rational;

// ln|B(a, b)| is computed by Ziv's loop from the same quantities as B(a, b): the logarithm of the
// beta function of two positive numbers, and that of a factor with the sines and the other numbers
// from the reflection formulas. The special values are those of Azurite's
// `AzBigExpFloat/LnBeta.lean`.
//
// If |B(a, b)| is close to 1, the logarithm is close to 0, and the loop needs more precision. |B(a,
// b)| is only equal to 1 if a = b = 1: if a or b is an integer, this follows from
// `beta_int_dyadic_cases` from `Theory/Transcendental/BetaIntDyadic.lean`, Azurite, and otherwise
// B(a, b) is 0 or transcendental.
//
// If a or b is an integer, the other values of the logarithm are transcendental by Lindemann's
// theorem, because B(a, b) is rational. It isn't known whether the logarithm can be a number with
// few bits in the other cases. If it could, the loop would not terminate.
impl BetaArguments {
    // An enclosure of ln|B(a, b)|. The error is about 2^-w relative to the greatest term.
    fn ln_abs_encl(&self, w: u64, state: &LnGammaState) -> Option<Bracket> {
        let BetaParts {
            is_reciprocal,
            factor,
            ln,
            ..
        } = self.parts(w, true, state)?;
        let prec = w + 16;
        let ln_factor = if factor.0 == 1u32 && factor.1 == 1u32 {
            (BigExponentFloat::ZERO, BigExponentFloat::ZERO)
        } else {
            ln_of_encl(&factor, prec)
        };
        Some(if is_reciprocal {
            encl_sub(prec, &ln_factor, &ln)
        } else {
            encl_add(prec, &ln_factor, &ln)
        })
    }

    // Whether B(a, b) is negative, where it is not 0
    fn is_negative(&self, state: &LnGammaState) -> bool {
        if self.a > 0u32 && self.b > 0u32 {
            return false;
        }
        let mut w = 64;
        loop {
            if let Some(parts) = self.parts(w, true, state) {
                return parts.is_negative;
            }
            w <<= 1;
        }
    }

    // ln|B(a, b)|, rounded to `prec` bits with `rm`, and whether B(a, b) is positive (`true` if it
    // is 0). If `abs` is not set and B(a, b) is negative, the logarithm is NaN.
    pub(crate) fn ln_abs_beta(
        &self,
        abs: bool,
        prec: u64,
        rm: RoundingMode,
    ) -> (BigExponentFloat, bool, Ordering) {
        if self.is_zero {
            return (BigExponentFloat::NEGATIVE_INFINITY, true, Equal);
        }
        let state = LnGammaState::new(false);
        let d = self.d();
        // B(x, 1) = 1 / x
        let reciprocal = if self.b == d {
            Some(&self.a)
        } else if self.a == d {
            Some(&self.b)
        } else {
            None
        };
        let is_positive = if let Some(x) = reciprocal {
            *x > 0u32
        } else {
            !self.is_negative(&state)
        };
        if !abs && !is_positive {
            return (BigExponentFloat::NAN, false, Equal);
        }
        if let Some(x) = reciprocal
            && *x == d
        {
            return (BigExponentFloat::ZERO, true, Equal);
        }
        if abs {
            assert_ne!(
                rm, Exact,
                "Inexact logarithm of the absolute value of the beta function"
            );
        } else {
            assert_ne!(rm, Exact, "Inexact logarithm of the beta function");
        }
        let mut w = max(64, prec + 32);
        loop {
            let encl = if let Some(x) = reciprocal {
                let prec = w + 16;
                let mut x = self.quotient(&[x], prec);
                if !is_positive {
                    x = encl_neg(&x);
                }
                Some(encl_neg(&ln_of_encl(&x, prec)))
            } else {
                self.ln_abs_encl(w, &state)
            };
            let (lo, hi) = strict_bracket(encl, w);
            if let Some((y, o)) = rounding_possible(
                &|p, rm| lo.round_to_prec_round_ref(p, rm),
                &|p, rm| hi.round_to_prec_round_ref(p, rm),
                prec,
                rm,
            ) {
                return (y, is_positive, o);
            }
            w <<= 1;
        }
    }
}

// Whether x is a negative integer
fn is_pole(x: &BigExponentFloat) -> bool {
    *x < 0u32 && x.is_integer()
}

fn is_rational_pole(x: &Rational) -> bool {
    *x < 0u32 && x.is_integer()
}

const NAN: (BigExponentFloat, bool, Ordering) = (BigExponentFloat::NAN, true, Equal);
const INFINITY: (BigExponentFloat, bool, Ordering) = (BigExponentFloat::INFINITY, true, Equal);
const NEGATIVE_INFINITY: (BigExponentFloat, bool, Ordering) =
    (BigExponentFloat::NEGATIVE_INFINITY, true, Equal);

// ln|B(x, y)|, rounded to `prec` bits with `rm`, and whether B(x, y) is positive (`true` where the
// sign is not defined). If `abs` is not set, the logarithm is NaN if B(x, y) is negative.
//
// This is equivalent to `lnAbsBetaPrecRound` and `lnBetaPrecRound` from
// `AzBigExpFloat/LnBeta.lean`, Azurite, except that it has no fuel.
pub(crate) fn ln_beta_helper(
    abs: bool,
    x: &BigExponentFloat,
    y: &BigExponentFloat,
    prec: u64,
    rm: RoundingMode,
) -> (BigExponentFloat, bool, Ordering) {
    assert_ne!(prec, 0);
    if !x.is_finite() || !y.is_finite() {
        if *x > 0u32 && *y > 0u32 {
            NEGATIVE_INFINITY
        } else {
            NAN
        }
    } else if is_pole(x) || is_pole(y) {
        NAN
    } else if *x == 0u32 || *y == 0u32 {
        INFINITY
    } else {
        BetaArguments::from_floats(x.clone(), y.clone()).ln_abs_beta(abs, prec, rm)
    }
}

// This is equivalent to `lnAbsBetaFloatRatPrecRound` and `lnBetaFloatRatPrecRound` from
// `AzBigExpFloat/BetaFloatRat.lean`, Azurite, except that it has no fuel.
pub(crate) fn ln_beta_big_exponent_float_rational_helper(
    abs: bool,
    x: &BigExponentFloat,
    y: &Rational,
    prec: u64,
    rm: RoundingMode,
) -> (BigExponentFloat, bool, Ordering) {
    assert_ne!(prec, 0);
    if *x == BigExponentFloat::INFINITY && *y > 0u32 {
        NEGATIVE_INFINITY
    } else if !x.is_finite() || is_pole(x) || is_rational_pole(y) {
        NAN
    } else if *x == 0u32 || *y == 0u32 {
        INFINITY
    } else {
        BetaArguments::from_float_and_rational(x.clone(), y).ln_abs_beta(abs, prec, rm)
    }
}

// This is equivalent to `lnAbsBetaRatPrecRound` and `lnBetaRatPrecRound` from
// `AzBigExpFloat/LnBetaRat.lean`, Azurite, except that it has no fuel.
pub(crate) fn ln_beta_rational_helper(
    abs: bool,
    x: &Rational,
    y: &Rational,
    prec: u64,
    rm: RoundingMode,
) -> (BigExponentFloat, bool, Ordering) {
    assert_ne!(prec, 0);
    if is_rational_pole(x) || is_rational_pole(y) {
        NAN
    } else if *x == 0u32 || *y == 0u32 {
        INFINITY
    } else {
        BetaArguments::from_rationals(x, y).ln_abs_beta(abs, prec, rm)
    }
}

#[inline]
fn ln_beta_prec_round_helper(
    x: &BigExponentFloat,
    y: &BigExponentFloat,
    prec: u64,
    rm: RoundingMode,
) -> (BigExponentFloat, Ordering) {
    let (z, _, o) = ln_beta_helper(false, x, y, prec, rm);
    (z, o)
}

#[inline]
fn ln_beta_big_exponent_float_rational_prec_round_helper(
    x: &BigExponentFloat,
    y: &Rational,
    prec: u64,
    rm: RoundingMode,
) -> (BigExponentFloat, Ordering) {
    let (z, _, o) = ln_beta_big_exponent_float_rational_helper(false, x, y, prec, rm);
    (z, o)
}

#[inline]
fn ln_beta_rational_prec_round_helper(
    x: &Rational,
    y: &Rational,
    prec: u64,
    rm: RoundingMode,
) -> (BigExponentFloat, Ordering) {
    let (z, _, o) = ln_beta_rational_helper(false, x, y, prec, rm);
    (z, o)
}

impl BigExponentFloat {
    /// Computes $\ln \mathrm{B}(x,y)$, the logarithm of the beta function, of two
    /// [`BigExponentFloat`]s, rounding the result to the specified precision and with the specified
    /// rounding mode. Both [`BigExponentFloat`]s are taken by value. An [`Ordering`] is also
    /// returned, indicating whether the rounded value is less than, equal to, or greater than the
    /// exact value. Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever this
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
    /// The beta function is
    /// $$
    /// \mathrm{B}(x,y) = \frac{\Gamma(x)\Gamma(y)}{\Gamma(x+y)},
    /// $$
    /// where $\Gamma$ is the gamma function. If it is negative, which is only possible if $x$ or
    /// $y$ is, the result is `NaN`; see [`BigExponentFloat::ln_abs_beta_prec_round`] for the
    /// logarithm of its absolute value. The logarithm is representable in many cases where the beta
    /// function itself is too large or too small. The result is rounded only once.
    ///
    /// Special cases:
    /// - $f(\text{NaN},x,p,m)=f(x,\text{NaN},p,m)=f(-\infty,x,p,m)=f(x,-\infty,p,m)=\text{NaN}$
    /// - $f(\infty,x,p,m)=f(x,\infty,p,m)=-\infty$ if $x>0$, and $\text{NaN}$ if $x\leq 0$
    /// - $f(0,x,p,m)=f(x,0,p,m)=\infty$ if $x$ is finite and not a negative integer
    /// - $f(x,y,p,m)=\text{NaN}$ if $x$ or $y$ is a negative integer
    /// - $f(x,y,p,m)=\text{NaN}$ if $\mathrm{B}(x,y)<0$
    /// - $f(x,y,p,m)=-\infty$ if $x+y$ is a nonpositive integer and neither $x$ nor $y$ is an
    ///   integer
    /// - $f(1,1,p,m)=0$
    ///
    /// The result is correctly rounded. Finding it takes the logarithm not to be a rounding
    /// boundary, which is a number with at most `prec + 1` significant bits. This is known if $x$
    /// or $y$ is an integer: then the beta function is rational, and its logarithm is 0 or
    /// irrational. Nothing suggests that it ever fails, but it has not been proven for all $x$ and
    /// $y$, and this function would not terminate if it did fail.
    ///
    /// If you know you'll be using `Nearest`, consider using [`BigExponentFloat::ln_beta_prec`]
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
    /// let y = BigExponentFloat::from_str("2.3").unwrap();
    ///
    /// let (z, o) = x.clone().ln_beta_prec_round(y.clone(), 5, Floor);
    /// assert_eq!(z.to_string(), "-0.391");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x.clone().ln_beta_prec_round(y.clone(), 20, Ceiling);
    /// assert_eq!(z.to_string(), "-0.3865728");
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

    /// Computes $\ln \mathrm{B}(x,y)$, the logarithm of the beta function, of two
    /// [`BigExponentFloat`]s, rounding the result to the specified precision and with the specified
    /// rounding mode. The first [`BigExponentFloat`] is taken by value and the second by reference.
    /// An [`Ordering`] is also returned, indicating whether the rounded value is less than, equal
    /// to, or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`BigExponentFloat`], whenever this function returns a `NaN` it also returns `Equal`.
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
    /// See [`BigExponentFloat::ln_beta_prec_round`] for the definition of the beta function and the
    /// special cases.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::ln_beta_prec_val_ref`] instead.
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
    /// let y = BigExponentFloat::from_str("2.3").unwrap();
    ///
    /// let (z, o) = x.clone().ln_beta_prec_round_val_ref(&y, 5, Floor);
    /// assert_eq!(z.to_string(), "-0.391");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x.clone().ln_beta_prec_round_val_ref(&y, 20, Ceiling);
    /// assert_eq!(z.to_string(), "-0.3865728");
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

    /// Computes $\ln \mathrm{B}(x,y)$, the logarithm of the beta function, of two
    /// [`BigExponentFloat`]s, rounding the result to the specified precision and with the specified
    /// rounding mode. The first [`BigExponentFloat`] is taken by reference and the second by value.
    /// An [`Ordering`] is also returned, indicating whether the rounded value is less than, equal
    /// to, or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`BigExponentFloat`], whenever this function returns a `NaN` it also returns `Equal`.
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
    /// See [`BigExponentFloat::ln_beta_prec_round`] for the definition of the beta function and the
    /// special cases.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::ln_beta_prec_ref_val`] instead.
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
    /// let y = BigExponentFloat::from_str("2.3").unwrap();
    ///
    /// let (z, o) = x.ln_beta_prec_round_ref_val(y.clone(), 5, Floor);
    /// assert_eq!(z.to_string(), "-0.391");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x.ln_beta_prec_round_ref_val(y.clone(), 20, Ceiling);
    /// assert_eq!(z.to_string(), "-0.3865728");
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

    /// Computes $\ln \mathrm{B}(x,y)$, the logarithm of the beta function, of two
    /// [`BigExponentFloat`]s, rounding the result to the specified precision and with the specified
    /// rounding mode. Both [`BigExponentFloat`]s are taken by reference. An [`Ordering`] is also
    /// returned, indicating whether the rounded value is less than, equal to, or greater than the
    /// exact value. Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever this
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
    /// See [`BigExponentFloat::ln_beta_prec_round`] for the definition of the beta function and the
    /// special cases.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::ln_beta_prec_ref_ref`] instead.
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
    /// let y = BigExponentFloat::from_str("2.3").unwrap();
    ///
    /// let (z, o) = x.ln_beta_prec_round_ref_ref(&y, 5, Floor);
    /// assert_eq!(z.to_string(), "-0.391");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x.ln_beta_prec_round_ref_ref(&y, 20, Ceiling);
    /// assert_eq!(z.to_string(), "-0.3865728");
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

    /// Replaces a [`BigExponentFloat`] with $\ln \mathrm{B}(x,y)$, the logarithm of the beta
    /// function of it and another [`BigExponentFloat`], rounding the result to the specified
    /// precision and with the specified rounding mode. The [`BigExponentFloat`] on the right-hand
    /// side is taken by value. An [`Ordering`] is returned, indicating whether the rounded value is
    /// less than, equal to, or greater than the exact value. Although `NaN`s are not comparable to
    /// any [`BigExponentFloat`], whenever this function sets the [`BigExponentFloat`] to `NaN` it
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
    /// See [`BigExponentFloat::ln_beta_prec_round`] for the definition of the beta function and the
    /// special cases.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::ln_beta_prec_assign`] instead.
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
    /// let y = BigExponentFloat::from_str("2.3").unwrap();
    ///
    /// let mut x = BigExponentFloat::from_str("0.75").unwrap();
    /// assert_eq!(x.ln_beta_prec_round_assign(y.clone(), 5, Floor), Less);
    /// assert_eq!(x.to_string(), "-0.391");
    ///
    /// let mut x = BigExponentFloat::from_str("0.75").unwrap();
    /// assert_eq!(x.ln_beta_prec_round_assign(y.clone(), 20, Ceiling), Greater);
    /// assert_eq!(x.to_string(), "-0.3865728");
    ///
    /// let mut x = BigExponentFloat::from_str("0.75").unwrap();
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

    /// Replaces a [`BigExponentFloat`] with $\ln \mathrm{B}(x,y)$, the logarithm of the beta
    /// function of it and another [`BigExponentFloat`], rounding the result to the specified
    /// precision and with the specified rounding mode. The [`BigExponentFloat`] on the right-hand
    /// side is taken by reference. An [`Ordering`] is returned, indicating whether the rounded
    /// value is less than, equal to, or greater than the exact value. Although `NaN`s are not
    /// comparable to any [`BigExponentFloat`], whenever this function sets the [`BigExponentFloat`]
    /// to `NaN` it also returns `Equal`.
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
    /// See [`BigExponentFloat::ln_beta_prec_round`] for the definition of the beta function and the
    /// special cases.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::ln_beta_prec_assign_ref`] instead.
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
    /// let y = BigExponentFloat::from_str("2.3").unwrap();
    ///
    /// let mut x = BigExponentFloat::from_str("0.75").unwrap();
    /// assert_eq!(x.ln_beta_prec_round_assign_ref(&y, 5, Floor), Less);
    /// assert_eq!(x.to_string(), "-0.391");
    ///
    /// let mut x = BigExponentFloat::from_str("0.75").unwrap();
    /// assert_eq!(x.ln_beta_prec_round_assign_ref(&y, 20, Ceiling), Greater);
    /// assert_eq!(x.to_string(), "-0.3865728");
    ///
    /// let mut x = BigExponentFloat::from_str("0.75").unwrap();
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

    /// Computes $\ln \mathrm{B}(x,y)$, the logarithm of the beta function, of two
    /// [`BigExponentFloat`]s, rounding the result to the nearest value of the specified precision.
    /// Both [`BigExponentFloat`]s are taken by value. An [`Ordering`] is also returned, indicating
    /// whether the rounded value is less than, equal to, or greater than the exact value. Although
    /// `NaN`s are not comparable to any [`BigExponentFloat`], whenever this function returns a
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
    /// See [`BigExponentFloat::ln_beta_prec_round`] for the definition of the beta function and the
    /// special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::ln_beta_prec_round`] instead.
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
    /// let y = BigExponentFloat::from_str("2.3").unwrap();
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

    /// Computes $\ln \mathrm{B}(x,y)$, the logarithm of the beta function, of two
    /// [`BigExponentFloat`]s, rounding the result to the nearest value of the specified precision.
    /// The first [`BigExponentFloat`] is taken by value and the second by reference. An
    /// [`Ordering`] is also returned, indicating whether the rounded value is less than, equal to,
    /// or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`BigExponentFloat`], whenever this function returns a `NaN` it also returns `Equal`.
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
    /// See [`BigExponentFloat::ln_beta_prec_round`] for the definition of the beta function and the
    /// special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::ln_beta_prec_round_val_ref`] instead.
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
    /// let y = BigExponentFloat::from_str("2.3").unwrap();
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

    /// Computes $\ln \mathrm{B}(x,y)$, the logarithm of the beta function, of two
    /// [`BigExponentFloat`]s, rounding the result to the nearest value of the specified precision.
    /// The first [`BigExponentFloat`] is taken by reference and the second by value. An
    /// [`Ordering`] is also returned, indicating whether the rounded value is less than, equal to,
    /// or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`BigExponentFloat`], whenever this function returns a `NaN` it also returns `Equal`.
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
    /// See [`BigExponentFloat::ln_beta_prec_round`] for the definition of the beta function and the
    /// special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::ln_beta_prec_round_ref_val`] instead.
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
    /// let y = BigExponentFloat::from_str("2.3").unwrap();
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

    /// Computes $\ln \mathrm{B}(x,y)$, the logarithm of the beta function, of two
    /// [`BigExponentFloat`]s, rounding the result to the nearest value of the specified precision.
    /// Both [`BigExponentFloat`]s are taken by reference. An [`Ordering`] is also returned,
    /// indicating whether the rounded value is less than, equal to, or greater than the exact
    /// value. Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever this
    /// function returns a `NaN` it also returns `Equal`.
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
    /// See [`BigExponentFloat::ln_beta_prec_round`] for the definition of the beta function and the
    /// special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::ln_beta_prec_round_ref_ref`] instead.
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
    /// let y = BigExponentFloat::from_str("2.3").unwrap();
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

    /// Replaces a [`BigExponentFloat`] with $\ln \mathrm{B}(x,y)$, the logarithm of the beta
    /// function of it and another [`BigExponentFloat`], rounding the result to the nearest value of
    /// the specified precision. The [`BigExponentFloat`] on the right-hand side is taken by value.
    /// An [`Ordering`] is returned, indicating whether the rounded value is less than, equal to, or
    /// greater than the exact value. Although `NaN`s are not comparable to any
    /// [`BigExponentFloat`], whenever this function sets the [`BigExponentFloat`] to `NaN` it also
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
    /// See [`BigExponentFloat::ln_beta_prec_round`] for the definition of the beta function and the
    /// special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::ln_beta_prec_round_assign`] instead.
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
    /// let y = BigExponentFloat::from_str("2.3").unwrap();
    ///
    /// let mut x = BigExponentFloat::from_str("0.75").unwrap();
    /// assert_eq!(x.ln_beta_prec_assign(y.clone(), 5), Less);
    /// assert_eq!(x.to_string(), "-0.391");
    ///
    /// let mut x = BigExponentFloat::from_str("0.75").unwrap();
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

    /// Replaces a [`BigExponentFloat`] with $\ln \mathrm{B}(x,y)$, the logarithm of the beta
    /// function of it and another [`BigExponentFloat`], rounding the result to the nearest value of
    /// the specified precision. The [`BigExponentFloat`] on the right-hand side is taken by
    /// reference. An [`Ordering`] is returned, indicating whether the rounded value is less than,
    /// equal to, or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`BigExponentFloat`], whenever this function sets the [`BigExponentFloat`] to `NaN` it also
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
    /// See [`BigExponentFloat::ln_beta_prec_round`] for the definition of the beta function and the
    /// special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::ln_beta_prec_round_assign_ref`] instead.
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
    /// let y = BigExponentFloat::from_str("2.3").unwrap();
    ///
    /// let mut x = BigExponentFloat::from_str("0.75").unwrap();
    /// assert_eq!(x.ln_beta_prec_assign_ref(&y, 5), Less);
    /// assert_eq!(x.to_string(), "-0.391");
    ///
    /// let mut x = BigExponentFloat::from_str("0.75").unwrap();
    /// assert_eq!(x.ln_beta_prec_assign_ref(&y, 20), Less);
    /// assert_eq!(x.to_string(), "-0.38657331");
    /// ```
    #[inline]
    pub fn ln_beta_prec_assign_ref(&mut self, other: &Self, prec: u64) -> Ordering {
        let (z, o) = ln_beta_prec_round_helper(self, other, prec, Nearest);
        *self = z;
        o
    }

    /// Computes $\ln \mathrm{B}(x,y)$, the logarithm of the beta function, of two [`Rational`]s,
    /// rounding the result to the specified precision and with the specified rounding mode, and
    /// returning the result as a [`BigExponentFloat`]. Both [`Rational`]s are taken by value. An
    /// [`Ordering`] is also returned, indicating whether the rounded value is less than, equal to,
    /// or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`BigExponentFloat`], whenever this function returns a `NaN` it also returns `Equal`.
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
    /// The beta function is
    /// $$
    /// \mathrm{B}(x,y) = \frac{\Gamma(x)\Gamma(y)}{\Gamma(x+y)},
    /// $$
    /// where $\Gamma$ is the gamma function. If it is negative, which is only possible if $x$ or
    /// $y$ is, the result is `NaN`; see [`BigExponentFloat::ln_abs_beta_rational_prec_round`] for
    /// the logarithm of its absolute value. The logarithm is representable in many cases where the
    /// beta function itself is too large or too small. The result is rounded only once.
    ///
    /// Special cases:
    /// - $f(0,x,p,m)=f(x,0,p,m)=\infty$ if $x$ is not a negative integer
    /// - $f(x,y,p,m)=\text{NaN}$ if $x$ or $y$ is a negative integer
    /// - $f(x,y,p,m)=\text{NaN}$ if $\mathrm{B}(x,y)<0$
    /// - $f(x,y,p,m)=-\infty$ if $x+y$ is a nonpositive integer and neither $x$ nor $y$ is an
    ///   integer
    /// - $f(1,1,p,m)=0$
    ///
    /// The result is correctly rounded. Finding it takes the logarithm not to be a rounding
    /// boundary, which is a number with at most `prec + 1` significant bits. This is known if $x$
    /// or $y$ is an integer: then the beta function is rational, and its logarithm is 0 or
    /// irrational. Nothing suggests that it ever fails, but it has not been proven for all $x$ and
    /// $y$, and this function would not terminate if it did fail.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::ln_beta_rational_prec`] instead.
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
    /// let y = Rational::from_str("7/5").unwrap();
    ///
    /// let (z, o) = BigExponentFloat::ln_beta_rational_prec_round(x.clone(), y.clone(), 5, Floor);
    /// assert_eq!(z.to_string(), "0.148");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) =
    ///     BigExponentFloat::ln_beta_rational_prec_round(x.clone(), y.clone(), 20, Ceiling);
    /// assert_eq!(z.to_string(), "0.153938");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = BigExponentFloat::ln_beta_rational_prec_round(x, y, 20, Nearest);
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
    /// returning the result as a [`BigExponentFloat`]. The first [`Rational`] is taken by value and
    /// the second by reference. An [`Ordering`] is also returned, indicating whether the rounded
    /// value is less than, equal to, or greater than the exact value. Although `NaN`s are not
    /// comparable to any [`BigExponentFloat`], whenever this function returns a `NaN` it also
    /// returns `Equal`.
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
    /// See [`BigExponentFloat::ln_beta_rational_prec_round`] for the definition of the beta
    /// function and the special cases.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::ln_beta_rational_prec_val_ref`] instead.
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
    /// let y = Rational::from_str("7/5").unwrap();
    ///
    /// let (z, o) = BigExponentFloat::ln_beta_rational_prec_round_val_ref(x.clone(), &y, 5, Floor);
    /// assert_eq!(z.to_string(), "0.148");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) =
    ///     BigExponentFloat::ln_beta_rational_prec_round_val_ref(x.clone(), &y, 20, Ceiling);
    /// assert_eq!(z.to_string(), "0.153938");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = BigExponentFloat::ln_beta_rational_prec_round_val_ref(x, &y, 20, Nearest);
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
    /// returning the result as a [`BigExponentFloat`]. The first [`Rational`] is taken by reference
    /// and the second by value. An [`Ordering`] is also returned, indicating whether the rounded
    /// value is less than, equal to, or greater than the exact value. Although `NaN`s are not
    /// comparable to any [`BigExponentFloat`], whenever this function returns a `NaN` it also
    /// returns `Equal`.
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
    /// See [`BigExponentFloat::ln_beta_rational_prec_round`] for the definition of the beta
    /// function and the special cases.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::ln_beta_rational_prec_ref_val`] instead.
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
    /// let y = Rational::from_str("7/5").unwrap();
    ///
    /// let (z, o) = BigExponentFloat::ln_beta_rational_prec_round_ref_val(&x, y.clone(), 5, Floor);
    /// assert_eq!(z.to_string(), "0.148");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) =
    ///     BigExponentFloat::ln_beta_rational_prec_round_ref_val(&x, y.clone(), 20, Ceiling);
    /// assert_eq!(z.to_string(), "0.153938");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = BigExponentFloat::ln_beta_rational_prec_round_ref_val(&x, y, 20, Nearest);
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
    /// returning the result as a [`BigExponentFloat`]. Both [`Rational`]s are taken by reference.
    /// An [`Ordering`] is also returned, indicating whether the rounded value is less than, equal
    /// to, or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`BigExponentFloat`], whenever this function returns a `NaN` it also returns `Equal`.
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
    /// See [`BigExponentFloat::ln_beta_rational_prec_round`] for the definition of the beta
    /// function and the special cases.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::ln_beta_rational_prec_ref_ref`] instead.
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
    /// let y = Rational::from_str("7/5").unwrap();
    ///
    /// let (z, o) = BigExponentFloat::ln_beta_rational_prec_round_ref_ref(&x, &y, 5, Floor);
    /// assert_eq!(z.to_string(), "0.148");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = BigExponentFloat::ln_beta_rational_prec_round_ref_ref(&x, &y, 20, Ceiling);
    /// assert_eq!(z.to_string(), "0.153938");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = BigExponentFloat::ln_beta_rational_prec_round_ref_ref(&x, &y, 20, Nearest);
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
    /// result as a [`BigExponentFloat`]. Both [`Rational`]s are taken by value. An [`Ordering`] is
    /// also returned, indicating whether the rounded value is less than, equal to, or greater than
    /// the exact value. Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever
    /// this function returns a `NaN` it also returns `Equal`.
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
    /// See [`BigExponentFloat::ln_beta_rational_prec_round`] for the definition of the beta
    /// function and the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::ln_beta_rational_prec_round`] instead.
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
    /// let y = Rational::from_str("7/5").unwrap();
    ///
    /// let (z, o) = BigExponentFloat::ln_beta_rational_prec(x.clone(), y.clone(), 5);
    /// assert_eq!(z.to_string(), "0.16");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = BigExponentFloat::ln_beta_rational_prec(x, y, 20);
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
    /// result as a [`BigExponentFloat`]. The first [`Rational`] is taken by value and the second by
    /// reference. An [`Ordering`] is also returned, indicating whether the rounded value is less
    /// than, equal to, or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`BigExponentFloat`], whenever this function returns a `NaN` it also returns `Equal`.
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
    /// See [`BigExponentFloat::ln_beta_rational_prec_round`] for the definition of the beta
    /// function and the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::ln_beta_rational_prec_round_val_ref`] instead.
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
    /// let y = Rational::from_str("7/5").unwrap();
    ///
    /// let (z, o) = BigExponentFloat::ln_beta_rational_prec_val_ref(x.clone(), &y, 5);
    /// assert_eq!(z.to_string(), "0.16");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = BigExponentFloat::ln_beta_rational_prec_val_ref(x, &y, 20);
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
    /// result as a [`BigExponentFloat`]. The first [`Rational`] is taken by reference and the
    /// second by value. An [`Ordering`] is also returned, indicating whether the rounded value is
    /// less than, equal to, or greater than the exact value. Although `NaN`s are not comparable to
    /// any [`BigExponentFloat`], whenever this function returns a `NaN` it also returns `Equal`.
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
    /// See [`BigExponentFloat::ln_beta_rational_prec_round`] for the definition of the beta
    /// function and the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::ln_beta_rational_prec_round_ref_val`] instead.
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
    /// let y = Rational::from_str("7/5").unwrap();
    ///
    /// let (z, o) = BigExponentFloat::ln_beta_rational_prec_ref_val(&x, y.clone(), 5);
    /// assert_eq!(z.to_string(), "0.16");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = BigExponentFloat::ln_beta_rational_prec_ref_val(&x, y, 20);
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
    /// result as a [`BigExponentFloat`]. Both [`Rational`]s are taken by reference. An [`Ordering`]
    /// is also returned, indicating whether the rounded value is less than, equal to, or greater
    /// than the exact value. Although `NaN`s are not comparable to any [`BigExponentFloat`],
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
    /// See [`BigExponentFloat::ln_beta_rational_prec_round`] for the definition of the beta
    /// function and the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::ln_beta_rational_prec_round_ref_ref`] instead.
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
    /// let y = Rational::from_str("7/5").unwrap();
    ///
    /// let (z, o) = BigExponentFloat::ln_beta_rational_prec_ref_ref(&x, &y, 5);
    /// assert_eq!(z.to_string(), "0.16");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = BigExponentFloat::ln_beta_rational_prec_ref_ref(&x, &y, 20);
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

    /// Computes $\ln \mathrm{B}(x,y)$, the logarithm of the beta function, of a
    /// [`BigExponentFloat`] and a [`Rational`], rounding the result to the specified precision and
    /// with the specified rounding mode. Both the [`BigExponentFloat`] and the [`Rational`] are
    /// taken by value. An [`Ordering`] is also returned, indicating whether the rounded value is
    /// less than, equal to, or greater than the exact value. Although `NaN`s are not comparable to
    /// any [`BigExponentFloat`], whenever this function returns a `NaN` it also returns `Equal`.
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
    /// The beta function is
    /// $$
    /// \mathrm{B}(x,y) = \frac{\Gamma(x)\Gamma(y)}{\Gamma(x+y)},
    /// $$
    /// where $\Gamma$ is the gamma function. If it is negative, which is only possible if $x$ or
    /// $y$ is, the result is `NaN`; see
    /// [`BigExponentFloat::ln_abs_beta_big_exponent_float_rational_prec_round`] for the logarithm
    /// of its absolute value. The logarithm is representable in many cases where the beta function
    /// itself is too large or too small. The result is rounded only once.
    ///
    /// Special cases:
    /// - $f(\text{NaN},x,p,m)=f(-\infty,x,p,m)=\text{NaN}$
    /// - $f(\infty,x,p,m)=-\infty$ if $x>0$, and $\text{NaN}$ if $x\leq 0$
    /// - $f(0,x,p,m)=f(x,0,p,m)=\infty$ if $x$ is finite and not a negative integer
    /// - $f(x,y,p,m)=\text{NaN}$ if $x$ or $y$ is a negative integer
    /// - $f(x,y,p,m)=\text{NaN}$ if $\mathrm{B}(x,y)<0$
    /// - $f(x,y,p,m)=-\infty$ if $x+y$ is a nonpositive integer and neither $x$ nor $y$ is an
    ///   integer
    /// - $f(1,1,p,m)=0$
    ///
    /// The result is correctly rounded. Finding it takes the logarithm not to be a rounding
    /// boundary, which is a number with at most `prec + 1` significant bits. This is known if $x$
    /// or $y$ is an integer: then the beta function is rational, and its logarithm is 0 or
    /// irrational. Nothing suggests that it ever fails, but it has not been proven for all $x$ and
    /// $y$, and this function would not terminate if it did fail.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::ln_beta_big_exponent_float_rational_prec`] instead.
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
    /// let y = Rational::from_str("7/3").unwrap();
    ///
    /// let (z, o) = x
    ///     .clone()
    ///     .ln_beta_big_exponent_float_rational_prec_round(y.clone(), 5, Floor);
    /// assert_eq!(z.to_string(), "-0.406");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) =
    ///     x.clone()
    ///         .ln_beta_big_exponent_float_rational_prec_round(y.clone(), 20, Ceiling);
    /// assert_eq!(z.to_string(), "-0.393631");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = x.ln_beta_big_exponent_float_rational_prec_round(y, 20, Nearest);
    /// assert_eq!(z.to_string(), "-0.393631");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_beta_big_exponent_float_rational_prec_round(
        self,
        other: Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        ln_beta_big_exponent_float_rational_prec_round_helper(&self, &other, prec, rm)
    }

    /// Computes $\ln \mathrm{B}(x,y)$, the logarithm of the beta function, of a
    /// [`BigExponentFloat`] and a [`Rational`], rounding the result to the specified precision and
    /// with the specified rounding mode. The [`BigExponentFloat`] is taken by value and the
    /// [`Rational`] by reference. An [`Ordering`] is also returned, indicating whether the rounded
    /// value is less than, equal to, or greater than the exact value. Although `NaN`s are not
    /// comparable to any [`BigExponentFloat`], whenever this function returns a `NaN` it also
    /// returns `Equal`.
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
    /// See [`BigExponentFloat::ln_beta_big_exponent_float_rational_prec_round`] for the definition
    /// of the beta function and the special cases.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::ln_beta_big_exponent_float_rational_prec_val_ref`] instead.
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
    /// let y = Rational::from_str("7/3").unwrap();
    ///
    /// let (z, o) = x
    ///     .clone()
    ///     .ln_beta_big_exponent_float_rational_prec_round_val_ref(&y, 5, Floor);
    /// assert_eq!(z.to_string(), "-0.406");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x
    ///     .clone()
    ///     .ln_beta_big_exponent_float_rational_prec_round_val_ref(&y, 20, Ceiling);
    /// assert_eq!(z.to_string(), "-0.393631");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = x.ln_beta_big_exponent_float_rational_prec_round_val_ref(&y, 20, Nearest);
    /// assert_eq!(z.to_string(), "-0.393631");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn ln_beta_big_exponent_float_rational_prec_round_val_ref(
        self,
        other: &Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        ln_beta_big_exponent_float_rational_prec_round_helper(&self, other, prec, rm)
    }

    /// Computes $\ln \mathrm{B}(x,y)$, the logarithm of the beta function, of a
    /// [`BigExponentFloat`] and a [`Rational`], rounding the result to the specified precision and
    /// with the specified rounding mode. The [`BigExponentFloat`] is taken by reference and the
    /// [`Rational`] by value. An [`Ordering`] is also returned, indicating whether the rounded
    /// value is less than, equal to, or greater than the exact value. Although `NaN`s are not
    /// comparable to any [`BigExponentFloat`], whenever this function returns a `NaN` it also
    /// returns `Equal`.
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
    /// See [`BigExponentFloat::ln_beta_big_exponent_float_rational_prec_round`] for the definition
    /// of the beta function and the special cases.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::ln_beta_big_exponent_float_rational_prec_ref_val`] instead.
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
    /// let y = Rational::from_str("7/3").unwrap();
    ///
    /// let (z, o) = x.ln_beta_big_exponent_float_rational_prec_round_ref_val(y.clone(), 5, Floor);
    /// assert_eq!(z.to_string(), "-0.406");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) =
    ///     x.ln_beta_big_exponent_float_rational_prec_round_ref_val(y.clone(), 20, Ceiling);
    /// assert_eq!(z.to_string(), "-0.393631");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = x.ln_beta_big_exponent_float_rational_prec_round_ref_val(y, 20, Nearest);
    /// assert_eq!(z.to_string(), "-0.393631");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_beta_big_exponent_float_rational_prec_round_ref_val(
        &self,
        other: Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        ln_beta_big_exponent_float_rational_prec_round_helper(self, &other, prec, rm)
    }

    /// Computes $\ln \mathrm{B}(x,y)$, the logarithm of the beta function, of a
    /// [`BigExponentFloat`] and a [`Rational`], rounding the result to the specified precision and
    /// with the specified rounding mode. Both the [`BigExponentFloat`] and the [`Rational`] are
    /// taken by reference. An [`Ordering`] is also returned, indicating whether the rounded value
    /// is less than, equal to, or greater than the exact value. Although `NaN`s are not comparable
    /// to any [`BigExponentFloat`], whenever this function returns a `NaN` it also returns `Equal`.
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
    /// See [`BigExponentFloat::ln_beta_big_exponent_float_rational_prec_round`] for the definition
    /// of the beta function and the special cases.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::ln_beta_big_exponent_float_rational_prec_ref_ref`] instead.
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
    /// let y = Rational::from_str("7/3").unwrap();
    ///
    /// let (z, o) = x.ln_beta_big_exponent_float_rational_prec_round_ref_ref(&y, 5, Floor);
    /// assert_eq!(z.to_string(), "-0.406");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x.ln_beta_big_exponent_float_rational_prec_round_ref_ref(&y, 20, Ceiling);
    /// assert_eq!(z.to_string(), "-0.393631");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = x.ln_beta_big_exponent_float_rational_prec_round_ref_ref(&y, 20, Nearest);
    /// assert_eq!(z.to_string(), "-0.393631");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn ln_beta_big_exponent_float_rational_prec_round_ref_ref(
        &self,
        other: &Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        ln_beta_big_exponent_float_rational_prec_round_helper(self, other, prec, rm)
    }

    /// Replaces a [`BigExponentFloat`] with $\ln \mathrm{B}(x,y)$, the logarithm of the beta
    /// function of it and a [`Rational`], rounding the result to the specified precision and with
    /// the specified rounding mode. The [`Rational`] is taken by value. An [`Ordering`] is
    /// returned, indicating whether the rounded value is less than, equal to, or greater than the
    /// exact value. Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever this
    /// function sets the [`BigExponentFloat`] to `NaN` it also returns `Equal`.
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
    /// See [`BigExponentFloat::ln_beta_big_exponent_float_rational_prec_round`] for the definition
    /// of the beta function and the special cases.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::ln_beta_big_exponent_float_rational_prec_assign`] instead.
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
    /// let y = Rational::from_str("7/3").unwrap();
    ///
    /// let mut x = BigExponentFloat::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.ln_beta_big_exponent_float_rational_prec_round_assign(y.clone(), 5, Floor),
    ///     Less
    /// );
    /// assert_eq!(x.to_string(), "-0.406");
    ///
    /// let mut x = BigExponentFloat::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.ln_beta_big_exponent_float_rational_prec_round_assign(y.clone(), 20, Ceiling),
    ///     Greater
    /// );
    /// assert_eq!(x.to_string(), "-0.393631");
    ///
    /// let mut x = BigExponentFloat::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.ln_beta_big_exponent_float_rational_prec_round_assign(y, 20, Nearest),
    ///     Greater
    /// );
    /// assert_eq!(x.to_string(), "-0.393631");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_beta_big_exponent_float_rational_prec_round_assign(
        &mut self,
        other: Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> Ordering {
        let (z, o) = ln_beta_big_exponent_float_rational_prec_round_helper(self, &other, prec, rm);
        *self = z;
        o
    }

    /// Replaces a [`BigExponentFloat`] with $\ln \mathrm{B}(x,y)$, the logarithm of the beta
    /// function of it and a [`Rational`], rounding the result to the specified precision and with
    /// the specified rounding mode. The [`Rational`] is taken by reference. An [`Ordering`] is
    /// returned, indicating whether the rounded value is less than, equal to, or greater than the
    /// exact value. Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever this
    /// function sets the [`BigExponentFloat`] to `NaN` it also returns `Equal`.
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
    /// See [`BigExponentFloat::ln_beta_big_exponent_float_rational_prec_round`] for the definition
    /// of the beta function and the special cases.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::ln_beta_big_exponent_float_rational_prec_assign_ref`] instead.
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
    /// let y = Rational::from_str("7/3").unwrap();
    ///
    /// let mut x = BigExponentFloat::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.ln_beta_big_exponent_float_rational_prec_round_assign_ref(&y, 5, Floor),
    ///     Less
    /// );
    /// assert_eq!(x.to_string(), "-0.406");
    ///
    /// let mut x = BigExponentFloat::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.ln_beta_big_exponent_float_rational_prec_round_assign_ref(&y, 20, Ceiling),
    ///     Greater
    /// );
    /// assert_eq!(x.to_string(), "-0.393631");
    ///
    /// let mut x = BigExponentFloat::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.ln_beta_big_exponent_float_rational_prec_round_assign_ref(&y, 20, Nearest),
    ///     Greater
    /// );
    /// assert_eq!(x.to_string(), "-0.393631");
    /// ```
    #[inline]
    pub fn ln_beta_big_exponent_float_rational_prec_round_assign_ref(
        &mut self,
        other: &Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> Ordering {
        let (z, o) = ln_beta_big_exponent_float_rational_prec_round_helper(self, other, prec, rm);
        *self = z;
        o
    }

    /// Computes $\ln \mathrm{B}(x,y)$, the logarithm of the beta function, of a
    /// [`BigExponentFloat`] and a [`Rational`], rounding the result to the nearest value of the
    /// specified precision. Both the [`BigExponentFloat`] and the [`Rational`] are taken by value.
    /// An [`Ordering`] is also returned, indicating whether the rounded value is less than, equal
    /// to, or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`BigExponentFloat`], whenever this function returns a `NaN` it also returns `Equal`.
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
    /// See [`BigExponentFloat::ln_beta_big_exponent_float_rational_prec_round`] for the definition
    /// of the beta function and the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::ln_beta_big_exponent_float_rational_prec_round`] instead.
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
    /// let y = Rational::from_str("7/3").unwrap();
    ///
    /// let (z, o) = x
    ///     .clone()
    ///     .ln_beta_big_exponent_float_rational_prec(y.clone(), 5);
    /// assert_eq!(z.to_string(), "-0.391");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = x.ln_beta_big_exponent_float_rational_prec(y, 20);
    /// assert_eq!(z.to_string(), "-0.393631");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_beta_big_exponent_float_rational_prec(
        self,
        other: Rational,
        prec: u64,
    ) -> (Self, Ordering) {
        ln_beta_big_exponent_float_rational_prec_round_helper(&self, &other, prec, Nearest)
    }

    /// Computes $\ln \mathrm{B}(x,y)$, the logarithm of the beta function, of a
    /// [`BigExponentFloat`] and a [`Rational`], rounding the result to the nearest value of the
    /// specified precision. The [`BigExponentFloat`] is taken by value and the [`Rational`] by
    /// reference. An [`Ordering`] is also returned, indicating whether the rounded value is less
    /// than, equal to, or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`BigExponentFloat`], whenever this function returns a `NaN` it also returns `Equal`.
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
    /// See [`BigExponentFloat::ln_beta_big_exponent_float_rational_prec_round`] for the definition
    /// of the beta function and the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::ln_beta_big_exponent_float_rational_prec_round_val_ref`] instead.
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
    /// let y = Rational::from_str("7/3").unwrap();
    ///
    /// let (z, o) = x
    ///     .clone()
    ///     .ln_beta_big_exponent_float_rational_prec_val_ref(&y, 5);
    /// assert_eq!(z.to_string(), "-0.391");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = x.ln_beta_big_exponent_float_rational_prec_val_ref(&y, 20);
    /// assert_eq!(z.to_string(), "-0.393631");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn ln_beta_big_exponent_float_rational_prec_val_ref(
        self,
        other: &Rational,
        prec: u64,
    ) -> (Self, Ordering) {
        ln_beta_big_exponent_float_rational_prec_round_helper(&self, other, prec, Nearest)
    }

    /// Computes $\ln \mathrm{B}(x,y)$, the logarithm of the beta function, of a
    /// [`BigExponentFloat`] and a [`Rational`], rounding the result to the nearest value of the
    /// specified precision. The [`BigExponentFloat`] is taken by reference and the [`Rational`] by
    /// value. An [`Ordering`] is also returned, indicating whether the rounded value is less than,
    /// equal to, or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`BigExponentFloat`], whenever this function returns a `NaN` it also returns `Equal`.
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
    /// See [`BigExponentFloat::ln_beta_big_exponent_float_rational_prec_round`] for the definition
    /// of the beta function and the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::ln_beta_big_exponent_float_rational_prec_round_ref_val`] instead.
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
    /// let y = Rational::from_str("7/3").unwrap();
    ///
    /// let (z, o) = x.ln_beta_big_exponent_float_rational_prec_ref_val(y.clone(), 5);
    /// assert_eq!(z.to_string(), "-0.391");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = x.ln_beta_big_exponent_float_rational_prec_ref_val(y, 20);
    /// assert_eq!(z.to_string(), "-0.393631");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_beta_big_exponent_float_rational_prec_ref_val(
        &self,
        other: Rational,
        prec: u64,
    ) -> (Self, Ordering) {
        ln_beta_big_exponent_float_rational_prec_round_helper(self, &other, prec, Nearest)
    }

    /// Computes $\ln \mathrm{B}(x,y)$, the logarithm of the beta function, of a
    /// [`BigExponentFloat`] and a [`Rational`], rounding the result to the nearest value of the
    /// specified precision. Both the [`BigExponentFloat`] and the [`Rational`] are taken by
    /// reference. An [`Ordering`] is also returned, indicating whether the rounded value is less
    /// than, equal to, or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`BigExponentFloat`], whenever this function returns a `NaN` it also returns `Equal`.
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
    /// See [`BigExponentFloat::ln_beta_big_exponent_float_rational_prec_round`] for the definition
    /// of the beta function and the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::ln_beta_big_exponent_float_rational_prec_round_ref_ref`] instead.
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
    /// let y = Rational::from_str("7/3").unwrap();
    ///
    /// let (z, o) = x.ln_beta_big_exponent_float_rational_prec_ref_ref(&y, 5);
    /// assert_eq!(z.to_string(), "-0.391");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = x.ln_beta_big_exponent_float_rational_prec_ref_ref(&y, 20);
    /// assert_eq!(z.to_string(), "-0.393631");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn ln_beta_big_exponent_float_rational_prec_ref_ref(
        &self,
        other: &Rational,
        prec: u64,
    ) -> (Self, Ordering) {
        ln_beta_big_exponent_float_rational_prec_round_helper(self, other, prec, Nearest)
    }

    /// Replaces a [`BigExponentFloat`] with $\ln \mathrm{B}(x,y)$, the logarithm of the beta
    /// function of it and a [`Rational`], rounding the result to the nearest value of the specified
    /// precision. The [`Rational`] is taken by value. An [`Ordering`] is returned, indicating
    /// whether the rounded value is less than, equal to, or greater than the exact value. Although
    /// `NaN`s are not comparable to any [`BigExponentFloat`], whenever this function sets the
    /// [`BigExponentFloat`] to `NaN` it also returns `Equal`.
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
    /// See [`BigExponentFloat::ln_beta_big_exponent_float_rational_prec_round`] for the definition
    /// of the beta function and the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::ln_beta_big_exponent_float_rational_prec_round_assign`] instead.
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
    /// let y = Rational::from_str("7/3").unwrap();
    ///
    /// let mut x = BigExponentFloat::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.ln_beta_big_exponent_float_rational_prec_assign(y.clone(), 5),
    ///     Greater
    /// );
    /// assert_eq!(x.to_string(), "-0.391");
    ///
    /// let mut x = BigExponentFloat::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.ln_beta_big_exponent_float_rational_prec_assign(y, 20),
    ///     Greater
    /// );
    /// assert_eq!(x.to_string(), "-0.393631");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_beta_big_exponent_float_rational_prec_assign(
        &mut self,
        other: Rational,
        prec: u64,
    ) -> Ordering {
        let (z, o) =
            ln_beta_big_exponent_float_rational_prec_round_helper(self, &other, prec, Nearest);
        *self = z;
        o
    }

    /// Replaces a [`BigExponentFloat`] with $\ln \mathrm{B}(x,y)$, the logarithm of the beta
    /// function of it and a [`Rational`], rounding the result to the nearest value of the specified
    /// precision. The [`Rational`] is taken by reference. An [`Ordering`] is returned, indicating
    /// whether the rounded value is less than, equal to, or greater than the exact value. Although
    /// `NaN`s are not comparable to any [`BigExponentFloat`], whenever this function sets the
    /// [`BigExponentFloat`] to `NaN` it also returns `Equal`.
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
    /// See [`BigExponentFloat::ln_beta_big_exponent_float_rational_prec_round`] for the definition
    /// of the beta function and the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::ln_beta_big_exponent_float_rational_prec_round_assign_ref`] instead.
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
    /// let y = Rational::from_str("7/3").unwrap();
    ///
    /// let mut x = BigExponentFloat::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.ln_beta_big_exponent_float_rational_prec_assign_ref(&y, 5),
    ///     Greater
    /// );
    /// assert_eq!(x.to_string(), "-0.391");
    ///
    /// let mut x = BigExponentFloat::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.ln_beta_big_exponent_float_rational_prec_assign_ref(&y, 20),
    ///     Greater
    /// );
    /// assert_eq!(x.to_string(), "-0.393631");
    /// ```
    #[inline]
    pub fn ln_beta_big_exponent_float_rational_prec_assign_ref(
        &mut self,
        other: &Rational,
        prec: u64,
    ) -> Ordering {
        let (z, o) =
            ln_beta_big_exponent_float_rational_prec_round_helper(self, other, prec, Nearest);
        *self = z;
        o
    }
}
