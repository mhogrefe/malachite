// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::InnerFloat::{Infinity, NaN, Zero};
use crate::big_exponent_float::BigExponentFloat;
use crate::big_exponent_float::conversion::float_from_big_exponent_float::*;
use crate::big_exponent_float::gamma::beta::BetaArguments;
use crate::{Float, emulate_float_float_to_float_fn, emulate_rational_rational_to_float_fn};
use core::cmp::Ordering::{self, *};
use core::cmp::max;
use malachite_base::num::basic::floats::PrimitiveFloat;
use malachite_base::num::conversion::traits::{ExactFrom, IsInteger, RoundingFrom};
use malachite_base::num::gamma::traits::{Beta, BetaAssign};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_q::Rational;

fn beta_of_arguments(x: &BetaArguments, prec: u64, rm: RoundingMode) -> (Float, Ordering) {
    let (z, o) = x.beta(prec, rm, true);
    float_from_rounded_big_exponent_float(z, o, prec, rm)
}

// B(x, y) has a simple pole at x = 0, where it is close to 1 / x.
const fn signed_infinity(is_positive: bool) -> (Float, Ordering) {
    (
        if is_positive {
            float_infinity!()
        } else {
            float_negative_infinity!()
        },
        Equal,
    )
}

// This is equivalent to `betaPrecRound` from `AzFloat/Special.lean`, Azurite, except that it has no
// fuel.
fn beta_prec_round_helper(x: &Float, y: &Float, prec: u64, rm: RoundingMode) -> (Float, Ordering) {
    assert_ne!(prec, 0);
    match (x, y) {
        (Float(NaN | Infinity { sign: false }), _) | (_, Float(NaN | Infinity { sign: false })) => {
            (float_nan!(), Equal)
        }
        (Float(Infinity { sign: true }), z) | (z, Float(Infinity { sign: true })) => {
            if *z > 0u32 {
                (float_zero!(), Equal)
            } else {
                (float_nan!(), Equal)
            }
        }
        (Float(Zero { sign: x_sign }), Float(Zero { sign: y_sign })) => {
            if x_sign == y_sign {
                signed_infinity(*x_sign)
            } else {
                (float_nan!(), Equal)
            }
        }
        _ if *x < 0u32 && x.is_integer() || *y < 0u32 && y.is_integer() => (float_nan!(), Equal),
        (Float(Zero { sign }), _) | (_, Float(Zero { sign })) => signed_infinity(*sign),
        _ => {
            let x = BigExponentFloat::from(x);
            let y = BigExponentFloat::from(y);
            beta_of_arguments(&BetaArguments::from_floats(x, y), prec, rm)
        }
    }
}

// This is equivalent to `betaFloatRatPrecRound` from `AzFloat/Special.lean`, Azurite, except that
// it has no fuel. 0 is treated as a positive zero.
fn beta_float_rational_prec_round_helper(
    x: &Float,
    y: &Rational,
    prec: u64,
    rm: RoundingMode,
) -> (Float, Ordering) {
    assert_ne!(prec, 0);
    match x {
        Float(NaN | Infinity { sign: false }) => (float_nan!(), Equal),
        Float(Infinity { sign: true }) => {
            if *y > 0u32 {
                (float_zero!(), Equal)
            } else {
                (float_nan!(), Equal)
            }
        }
        _ if *x < 0u32 && x.is_integer() || *y < 0u32 && y.is_integer() => (float_nan!(), Equal),
        Float(Zero { sign: false }) if *y == 0u32 => (float_nan!(), Equal),
        Float(Zero { sign }) => signed_infinity(*sign),
        _ if *y == 0u32 => signed_infinity(true),
        _ => {
            let x = BigExponentFloat::from(x);
            beta_of_arguments(&BetaArguments::from_float_and_rational(x, y), prec, rm)
        }
    }
}

// This is equivalent to `betaRatPrecRound` from `AzFloat/Special.lean`, Azurite, except that it has
// no fuel. 0 is treated as a positive zero.
fn beta_rational_prec_round_helper(
    x: &Rational,
    y: &Rational,
    prec: u64,
    rm: RoundingMode,
) -> (Float, Ordering) {
    assert_ne!(prec, 0);
    if *x < 0u32 && x.is_integer() || *y < 0u32 && y.is_integer() {
        (float_nan!(), Equal)
    } else if *x == 0u32 || *y == 0u32 {
        signed_infinity(true)
    } else {
        beta_of_arguments(&BetaArguments::from_rationals(x, y), prec, rm)
    }
}

impl Float {
    /// Computes the beta function $\mathrm{B}(x,y)$ of two [`Float`]s, rounding the result to the
    /// specified precision and with the specified rounding mode. Both [`Float`]s are taken by
    /// value. An [`Ordering`] is also returned, indicating whether the rounded value is less than,
    /// equal to, or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`Float`], whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon|
    ///   < 2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p+1}$.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// If the output has a precision, it is `prec`.
    ///
    /// The beta function is
    /// $$
    /// \mathrm{B}(x,y) = \frac{\Gamma(x)\Gamma(y)}{\Gamma(x+y)},
    /// $$
    /// where $\Gamma$ is the gamma function. It is symmetric, and if $x$ and $y$ are positive it is
    /// $\int_0^1 t^{x-1}(1-t)^{y-1}\,\mathrm{d}t$. The result is rounded only once.
    ///
    /// Special cases:
    /// - $f(\text{NaN},x,p,m)=f(x,\text{NaN},p,m)=f(-\infty,x,p,m)=f(x,-\infty,p,m)=\text{NaN}$
    /// - $f(\infty,x,p,m)=f(x,\infty,p,m)=0.0$ if $x>0$, and $\text{NaN}$ if $x\leq 0$
    /// - $f(\pm0.0,x,p,m)=f(x,\pm0.0,p,m)=\pm\infty$ if $x$ is finite, nonzero, and not a negative
    ///   integer
    /// - $f(0.0,0.0,p,m)=\infty$, $f(-0.0,-0.0,p,m)=-\infty$, and $f(\pm0.0,\mp0.0,p,m)=\text{NaN}$
    /// - $f(x,y,p,m)=\text{NaN}$ if $x$ or $y$ is a negative integer
    /// - $f(x,y,p,m)=0.0$ if $x+y$ is a nonpositive integer and neither $x$ nor $y$ is an integer
    ///
    /// This function may overflow or underflow; this is handled as in [`Float::mul_prec_round`].
    ///
    /// The result is correctly rounded, and this function always terminates. If neither argument is
    /// an integer, the result is 0 or irrational; and if one is a positive integer, the cases where
    /// the result has few bits are found exactly.
    ///
    /// If you know you'll be using `Nearest`, consider using [`Float::beta_prec`] instead. If you
    /// know that your target precision is the maximum of the precisions of the inputs, consider
    /// using [`Float::beta_round`] instead.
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
    /// let (z, o) = x.clone().beta_prec_round(y.clone(), 5, Floor);
    /// assert_eq!(z.to_string(), "-0.750");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x.clone().beta_prec_round(y.clone(), 20, Ceiling);
    /// assert_eq!(z.to_string(), "-0.73930550");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = x.beta_prec_round(y, 20, Nearest);
    /// assert_eq!(z.to_string(), "-0.73930645");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn beta_prec_round(self, other: Self, prec: u64, rm: RoundingMode) -> (Self, Ordering) {
        beta_prec_round_helper(&self, &other, prec, rm)
    }

    /// Computes the beta function $\mathrm{B}(x,y)$ of two [`Float`]s, rounding the result to the
    /// specified precision and with the specified rounding mode. The first [`Float`] is taken by
    /// value and the second by reference. An [`Ordering`] is also returned, indicating whether the
    /// rounded value is less than, equal to, or greater than the exact value. Although `NaN`s are
    /// not comparable to any [`Float`], whenever this function returns a `NaN` it also returns
    /// `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon|
    ///   < 2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p+1}$.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`Float::beta_prec_round`] for the definition of the beta function, the special cases,
    /// and overflow and underflow.
    ///
    /// If you know you'll be using `Nearest`, consider using [`Float::beta_prec_val_ref`] instead.
    /// If you know that your target precision is the maximum of the precisions of the inputs,
    /// consider using [`Float::beta_round_val_ref`] instead.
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
    /// let (z, o) = x.clone().beta_prec_round_val_ref(&y, 5, Floor);
    /// assert_eq!(z.to_string(), "-0.750");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x.clone().beta_prec_round_val_ref(&y, 20, Ceiling);
    /// assert_eq!(z.to_string(), "-0.73930550");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = x.beta_prec_round_val_ref(&y, 20, Nearest);
    /// assert_eq!(z.to_string(), "-0.73930645");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn beta_prec_round_val_ref(
        self,
        other: &Self,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        beta_prec_round_helper(&self, other, prec, rm)
    }

    /// Computes the beta function $\mathrm{B}(x,y)$ of two [`Float`]s, rounding the result to the
    /// specified precision and with the specified rounding mode. The first [`Float`] is taken by
    /// reference and the second by value. An [`Ordering`] is also returned, indicating whether the
    /// rounded value is less than, equal to, or greater than the exact value. Although `NaN`s are
    /// not comparable to any [`Float`], whenever this function returns a `NaN` it also returns
    /// `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon|
    ///   < 2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p+1}$.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`Float::beta_prec_round`] for the definition of the beta function, the special cases,
    /// and overflow and underflow.
    ///
    /// If you know you'll be using `Nearest`, consider using [`Float::beta_prec_ref_val`] instead.
    /// If you know that your target precision is the maximum of the precisions of the inputs,
    /// consider using [`Float::beta_round_ref_val`] instead.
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
    /// let (z, o) = x.beta_prec_round_ref_val(y.clone(), 5, Floor);
    /// assert_eq!(z.to_string(), "-0.750");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x.beta_prec_round_ref_val(y.clone(), 20, Ceiling);
    /// assert_eq!(z.to_string(), "-0.73930550");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = x.beta_prec_round_ref_val(y, 20, Nearest);
    /// assert_eq!(z.to_string(), "-0.73930645");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn beta_prec_round_ref_val(
        &self,
        other: Self,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        beta_prec_round_helper(self, &other, prec, rm)
    }

    /// Computes the beta function $\mathrm{B}(x,y)$ of two [`Float`]s, rounding the result to the
    /// specified precision and with the specified rounding mode. Both [`Float`]s are taken by
    /// reference. An [`Ordering`] is also returned, indicating whether the rounded value is less
    /// than, equal to, or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`Float`], whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon|
    ///   < 2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p+1}$.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`Float::beta_prec_round`] for the definition of the beta function, the special cases,
    /// and overflow and underflow.
    ///
    /// If you know you'll be using `Nearest`, consider using [`Float::beta_prec_ref_ref`] instead.
    /// If you know that your target precision is the maximum of the precisions of the inputs,
    /// consider using [`Float::beta_round_ref_ref`] instead.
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
    /// let (z, o) = x.beta_prec_round_ref_ref(&y, 5, Floor);
    /// assert_eq!(z.to_string(), "-0.750");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x.beta_prec_round_ref_ref(&y, 20, Ceiling);
    /// assert_eq!(z.to_string(), "-0.73930550");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = x.beta_prec_round_ref_ref(&y, 20, Nearest);
    /// assert_eq!(z.to_string(), "-0.73930645");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn beta_prec_round_ref_ref(
        &self,
        other: &Self,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        beta_prec_round_helper(self, other, prec, rm)
    }

    /// Replaces a [`Float`] with the beta function $\mathrm{B}(x,y)$ of it and another [`Float`],
    /// rounding the result to the specified precision and with the specified rounding mode. The
    /// [`Float`] on the right-hand side is taken by value. An [`Ordering`] is returned, indicating
    /// whether the rounded value is less than, equal to, or greater than the exact value. Although
    /// `NaN`s are not comparable to any [`Float`], whenever this function sets the [`Float`] to
    /// `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon|
    ///   < 2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p+1}$.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`Float::beta_prec_round`] for the definition of the beta function, the special cases,
    /// and overflow and underflow.
    ///
    /// If you know you'll be using `Nearest`, consider using [`Float::beta_prec_assign`] instead.
    /// If you know that your target precision is the maximum of the precisions of the inputs,
    /// consider using [`Float::beta_round_assign`] instead.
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
    /// assert_eq!(x.beta_prec_round_assign(y.clone(), 5, Floor), Less);
    /// assert_eq!(x.to_string(), "-0.750");
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(x.beta_prec_round_assign(y.clone(), 20, Ceiling), Greater);
    /// assert_eq!(x.to_string(), "-0.73930550");
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(x.beta_prec_round_assign(y, 20, Nearest), Less);
    /// assert_eq!(x.to_string(), "-0.73930645");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn beta_prec_round_assign(&mut self, other: Self, prec: u64, rm: RoundingMode) -> Ordering {
        let (z, o) = beta_prec_round_helper(self, &other, prec, rm);
        *self = z;
        o
    }

    /// Replaces a [`Float`] with the beta function $\mathrm{B}(x,y)$ of it and another [`Float`],
    /// rounding the result to the specified precision and with the specified rounding mode. The
    /// [`Float`] on the right-hand side is taken by reference. An [`Ordering`] is returned,
    /// indicating whether the rounded value is less than, equal to, or greater than the exact
    /// value. Although `NaN`s are not comparable to any [`Float`], whenever this function sets the
    /// [`Float`] to `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon|
    ///   < 2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p+1}$.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`Float::beta_prec_round`] for the definition of the beta function, the special cases,
    /// and overflow and underflow.
    ///
    /// If you know you'll be using `Nearest`, consider using [`Float::beta_prec_assign_ref`]
    /// instead. If you know that your target precision is the maximum of the precisions of the
    /// inputs, consider using [`Float::beta_round_assign_ref`] instead.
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
    /// assert_eq!(x.beta_prec_round_assign_ref(&y, 5, Floor), Less);
    /// assert_eq!(x.to_string(), "-0.750");
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(x.beta_prec_round_assign_ref(&y, 20, Ceiling), Greater);
    /// assert_eq!(x.to_string(), "-0.73930550");
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(x.beta_prec_round_assign_ref(&y, 20, Nearest), Less);
    /// assert_eq!(x.to_string(), "-0.73930645");
    /// ```
    #[inline]
    pub fn beta_prec_round_assign_ref(
        &mut self,
        other: &Self,
        prec: u64,
        rm: RoundingMode,
    ) -> Ordering {
        let (z, o) = beta_prec_round_helper(self, other, prec, rm);
        *self = z;
        o
    }

    /// Computes the beta function $\mathrm{B}(x,y)$ of two [`Float`]s, rounding the result to the
    /// nearest value of the specified precision. Both [`Float`]s are taken by value. An
    /// [`Ordering`] is also returned, indicating whether the rounded value is less than, equal to,
    /// or greater than the exact value. Although `NaN`s are not comparable to any [`Float`],
    /// whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p) = \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`Float::beta_prec_round`] for the definition of the beta function, the special cases,
    /// and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::beta_prec_round`] instead.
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
    /// let (z, o) = x.clone().beta_prec(y.clone(), 5);
    /// assert_eq!(z.to_string(), "-0.750");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x.beta_prec(y, 20);
    /// assert_eq!(z.to_string(), "-0.73930645");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn beta_prec(self, other: Self, prec: u64) -> (Self, Ordering) {
        beta_prec_round_helper(&self, &other, prec, Nearest)
    }

    /// Computes the beta function $\mathrm{B}(x,y)$ of two [`Float`]s, rounding the result to the
    /// nearest value of the specified precision. The first [`Float`] is taken by value and the
    /// second by reference. An [`Ordering`] is also returned, indicating whether the rounded value
    /// is less than, equal to, or greater than the exact value. Although `NaN`s are not comparable
    /// to any [`Float`], whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p) = \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`Float::beta_prec_round`] for the definition of the beta function, the special cases,
    /// and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::beta_prec_round_val_ref`] instead.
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
    /// let (z, o) = x.clone().beta_prec_val_ref(&y, 5);
    /// assert_eq!(z.to_string(), "-0.750");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x.beta_prec_val_ref(&y, 20);
    /// assert_eq!(z.to_string(), "-0.73930645");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn beta_prec_val_ref(self, other: &Self, prec: u64) -> (Self, Ordering) {
        beta_prec_round_helper(&self, other, prec, Nearest)
    }

    /// Computes the beta function $\mathrm{B}(x,y)$ of two [`Float`]s, rounding the result to the
    /// nearest value of the specified precision. The first [`Float`] is taken by reference and the
    /// second by value. An [`Ordering`] is also returned, indicating whether the rounded value is
    /// less than, equal to, or greater than the exact value. Although `NaN`s are not comparable to
    /// any [`Float`], whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p) = \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`Float::beta_prec_round`] for the definition of the beta function, the special cases,
    /// and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::beta_prec_round_ref_val`] instead.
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
    /// let (z, o) = x.beta_prec_ref_val(y.clone(), 5);
    /// assert_eq!(z.to_string(), "-0.750");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x.beta_prec_ref_val(y, 20);
    /// assert_eq!(z.to_string(), "-0.73930645");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn beta_prec_ref_val(&self, other: Self, prec: u64) -> (Self, Ordering) {
        beta_prec_round_helper(self, &other, prec, Nearest)
    }

    /// Computes the beta function $\mathrm{B}(x,y)$ of two [`Float`]s, rounding the result to the
    /// nearest value of the specified precision. Both [`Float`]s are taken by reference. An
    /// [`Ordering`] is also returned, indicating whether the rounded value is less than, equal to,
    /// or greater than the exact value. Although `NaN`s are not comparable to any [`Float`],
    /// whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p) = \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`Float::beta_prec_round`] for the definition of the beta function, the special cases,
    /// and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::beta_prec_round_ref_ref`] instead.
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
    /// let (z, o) = x.beta_prec_ref_ref(&y, 5);
    /// assert_eq!(z.to_string(), "-0.750");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x.beta_prec_ref_ref(&y, 20);
    /// assert_eq!(z.to_string(), "-0.73930645");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn beta_prec_ref_ref(&self, other: &Self, prec: u64) -> (Self, Ordering) {
        beta_prec_round_helper(self, other, prec, Nearest)
    }

    /// Replaces a [`Float`] with the beta function $\mathrm{B}(x,y)$ of it and another [`Float`],
    /// rounding the result to the nearest value of the specified precision. The [`Float`] on the
    /// right-hand side is taken by value. An [`Ordering`] is returned, indicating whether the
    /// rounded value is less than, equal to, or greater than the exact value. Although `NaN`s are
    /// not comparable to any [`Float`], whenever this function sets the [`Float`] to `NaN` it also
    /// returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`Float::beta_prec_round`] for the definition of the beta function, the special cases,
    /// and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::beta_prec_round_assign`] instead.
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
    /// assert_eq!(x.beta_prec_assign(y.clone(), 5), Less);
    /// assert_eq!(x.to_string(), "-0.750");
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(x.beta_prec_assign(y, 20), Less);
    /// assert_eq!(x.to_string(), "-0.73930645");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn beta_prec_assign(&mut self, other: Self, prec: u64) -> Ordering {
        let (z, o) = beta_prec_round_helper(self, &other, prec, Nearest);
        *self = z;
        o
    }

    /// Replaces a [`Float`] with the beta function $\mathrm{B}(x,y)$ of it and another [`Float`],
    /// rounding the result to the nearest value of the specified precision. The [`Float`] on the
    /// right-hand side is taken by reference. An [`Ordering`] is returned, indicating whether the
    /// rounded value is less than, equal to, or greater than the exact value. Although `NaN`s are
    /// not comparable to any [`Float`], whenever this function sets the [`Float`] to `NaN` it also
    /// returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`Float::beta_prec_round`] for the definition of the beta function, the special cases,
    /// and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::beta_prec_round_assign_ref`] instead.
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
    /// assert_eq!(x.beta_prec_assign_ref(&y, 5), Less);
    /// assert_eq!(x.to_string(), "-0.750");
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(x.beta_prec_assign_ref(&y, 20), Less);
    /// assert_eq!(x.to_string(), "-0.73930645");
    /// ```
    #[inline]
    pub fn beta_prec_assign_ref(&mut self, other: &Self, prec: u64) -> Ordering {
        let (z, o) = beta_prec_round_helper(self, other, prec, Nearest);
        *self = z;
        o
    }

    /// Computes the beta function $\mathrm{B}(x,y)$ of two [`Float`]s, rounding the result with the
    /// specified rounding mode. Both [`Float`]s are taken by value. An [`Ordering`] is also
    /// returned, indicating whether the rounded value is less than, equal to, or greater than the
    /// exact value. Although `NaN`s are not comparable to any [`Float`], whenever this function
    /// returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m) = \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon|
    ///   < 2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p+1}$.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the maximum of the precisions of the
    /// inputs.
    ///
    /// See [`Float::beta_prec_round`] for the definition of the beta function, the special cases,
    /// and overflow and underflow.
    ///
    /// If you want to specify an output precision, consider using [`Float::beta_prec_round`]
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
    /// let (z, o) = x.clone().beta_round(y.clone(), Floor);
    /// assert_eq!(z.to_string(), "-0.7422");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x.beta_round(y, Ceiling);
    /// assert_eq!(z.to_string(), "-0.7344");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn beta_round(self, other: Self, rm: RoundingMode) -> (Self, Ordering) {
        let prec = max(self.significant_bits(), other.significant_bits());
        beta_prec_round_helper(&self, &other, prec, rm)
    }

    /// Computes the beta function $\mathrm{B}(x,y)$ of two [`Float`]s, rounding the result with the
    /// specified rounding mode. The first [`Float`] is taken by value and the second by reference.
    /// An [`Ordering`] is also returned, indicating whether the rounded value is less than, equal
    /// to, or greater than the exact value. Although `NaN`s are not comparable to any [`Float`],
    /// whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m) = \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon|
    ///   < 2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p+1}$.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the maximum of the precisions of the
    /// inputs.
    ///
    /// See [`Float::beta_prec_round`] for the definition of the beta function, the special cases,
    /// and overflow and underflow.
    ///
    /// If you want to specify an output precision, consider using
    /// [`Float::beta_prec_round_val_ref`] instead.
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
    /// let (z, o) = x.clone().beta_round_val_ref(&y, Floor);
    /// assert_eq!(z.to_string(), "-0.7422");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x.beta_round_val_ref(&y, Ceiling);
    /// assert_eq!(z.to_string(), "-0.7344");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn beta_round_val_ref(self, other: &Self, rm: RoundingMode) -> (Self, Ordering) {
        let prec = max(self.significant_bits(), other.significant_bits());
        beta_prec_round_helper(&self, other, prec, rm)
    }

    /// Computes the beta function $\mathrm{B}(x,y)$ of two [`Float`]s, rounding the result with the
    /// specified rounding mode. The first [`Float`] is taken by reference and the second by value.
    /// An [`Ordering`] is also returned, indicating whether the rounded value is less than, equal
    /// to, or greater than the exact value. Although `NaN`s are not comparable to any [`Float`],
    /// whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m) = \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon|
    ///   < 2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p+1}$.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the maximum of the precisions of the
    /// inputs.
    ///
    /// See [`Float::beta_prec_round`] for the definition of the beta function, the special cases,
    /// and overflow and underflow.
    ///
    /// If you want to specify an output precision, consider using
    /// [`Float::beta_prec_round_ref_val`] instead.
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
    /// let (z, o) = x.beta_round_ref_val(y.clone(), Floor);
    /// assert_eq!(z.to_string(), "-0.7422");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x.beta_round_ref_val(y, Ceiling);
    /// assert_eq!(z.to_string(), "-0.7344");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn beta_round_ref_val(&self, other: Self, rm: RoundingMode) -> (Self, Ordering) {
        let prec = max(self.significant_bits(), other.significant_bits());
        beta_prec_round_helper(self, &other, prec, rm)
    }

    /// Computes the beta function $\mathrm{B}(x,y)$ of two [`Float`]s, rounding the result with the
    /// specified rounding mode. Both [`Float`]s are taken by reference. An [`Ordering`] is also
    /// returned, indicating whether the rounded value is less than, equal to, or greater than the
    /// exact value. Although `NaN`s are not comparable to any [`Float`], whenever this function
    /// returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m) = \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon|
    ///   < 2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p+1}$.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the maximum of the precisions of the
    /// inputs.
    ///
    /// See [`Float::beta_prec_round`] for the definition of the beta function, the special cases,
    /// and overflow and underflow.
    ///
    /// If you want to specify an output precision, consider using
    /// [`Float::beta_prec_round_ref_ref`] instead.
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
    /// let (z, o) = x.beta_round_ref_ref(&y, Floor);
    /// assert_eq!(z.to_string(), "-0.7422");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x.beta_round_ref_ref(&y, Ceiling);
    /// assert_eq!(z.to_string(), "-0.7344");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn beta_round_ref_ref(&self, other: &Self, rm: RoundingMode) -> (Self, Ordering) {
        let prec = max(self.significant_bits(), other.significant_bits());
        beta_prec_round_helper(self, other, prec, rm)
    }

    /// Replaces a [`Float`] with the beta function $\mathrm{B}(x,y)$ of it and another [`Float`],
    /// rounding the result with the specified rounding mode. The [`Float`] on the right-hand side
    /// is taken by value. An [`Ordering`] is returned, indicating whether the rounded value is less
    /// than, equal to, or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`Float`], whenever this function sets the [`Float`] to `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon|
    ///   < 2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p+1}$.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the maximum of the precisions of the
    /// inputs.
    ///
    /// See [`Float::beta_prec_round`] for the definition of the beta function, the special cases,
    /// and overflow and underflow.
    ///
    /// If you want to specify an output precision, consider using [`Float::beta_prec_round_assign`]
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
    /// let y = Float::from_str("-2.3").unwrap();
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(x.beta_round_assign(y.clone(), Floor), Less);
    /// assert_eq!(x.to_string(), "-0.7422");
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(x.beta_round_assign(y, Ceiling), Greater);
    /// assert_eq!(x.to_string(), "-0.7344");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn beta_round_assign(&mut self, other: Self, rm: RoundingMode) -> Ordering {
        let prec = max(self.significant_bits(), other.significant_bits());
        let (z, o) = beta_prec_round_helper(self, &other, prec, rm);
        *self = z;
        o
    }

    /// Replaces a [`Float`] with the beta function $\mathrm{B}(x,y)$ of it and another [`Float`],
    /// rounding the result with the specified rounding mode. The [`Float`] on the right-hand side
    /// is taken by reference. An [`Ordering`] is returned, indicating whether the rounded value is
    /// less than, equal to, or greater than the exact value. Although `NaN`s are not comparable to
    /// any [`Float`], whenever this function sets the [`Float`] to `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon|
    ///   < 2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p+1}$.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the maximum of the precisions of the
    /// inputs.
    ///
    /// See [`Float::beta_prec_round`] for the definition of the beta function, the special cases,
    /// and overflow and underflow.
    ///
    /// If you want to specify an output precision, consider using
    /// [`Float::beta_prec_round_assign_ref`] instead.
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
    /// assert_eq!(x.beta_round_assign_ref(&y, Floor), Less);
    /// assert_eq!(x.to_string(), "-0.7422");
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(x.beta_round_assign_ref(&y, Ceiling), Greater);
    /// assert_eq!(x.to_string(), "-0.7344");
    /// ```
    #[inline]
    pub fn beta_round_assign_ref(&mut self, other: &Self, rm: RoundingMode) -> Ordering {
        let prec = max(self.significant_bits(), other.significant_bits());
        let (z, o) = beta_prec_round_helper(self, other, prec, rm);
        *self = z;
        o
    }

    /// Computes the beta function $\mathrm{B}(x,y)$ of two [`Rational`]s, rounding the result to
    /// the specified precision and with the specified rounding mode, and returning the result as a
    /// [`Float`]. Both [`Rational`]s are taken by value. An [`Ordering`] is also returned,
    /// indicating whether the rounded value is less than, equal to, or greater than the exact
    /// value. Although `NaN`s are not comparable to any [`Float`], whenever this function returns a
    /// `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon|
    ///   < 2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p+1}$.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// If the output has a precision, it is `prec`.
    ///
    /// The beta function is
    /// $$
    /// \mathrm{B}(x,y) = \frac{\Gamma(x)\Gamma(y)}{\Gamma(x+y)},
    /// $$
    /// where $\Gamma$ is the gamma function. It is symmetric, and if $x$ and $y$ are positive it is
    /// $\int_0^1 t^{x-1}(1-t)^{y-1}\,\mathrm{d}t$. The result is rounded only once.
    ///
    /// Special cases:
    /// - $f(0,x,p,m)=f(x,0,p,m)=\infty$ if $x$ is not a negative integer
    /// - $f(x,y,p,m)=\text{NaN}$ if $x$ or $y$ is a negative integer
    /// - $f(x,y,p,m)=0.0$ if $x+y$ is a nonpositive integer and neither $x$ nor $y$ is an integer
    ///
    /// This function may overflow or underflow; this is handled as in [`Float::mul_prec_round`].
    ///
    /// The result is correctly rounded, and this function always terminates. If neither argument is
    /// an integer, the result is 0 or irrational; and if one is a positive integer, the cases where
    /// the result has few bits are found exactly.
    ///
    /// If you know you'll be using `Nearest`, consider using [`Float::beta_rational_prec`] instead.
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
    /// let (z, o) = Float::beta_rational_prec_round(x.clone(), y.clone(), 5, Floor);
    /// assert_eq!(z.to_string(), "-0.781");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = Float::beta_rational_prec_round(x.clone(), y.clone(), 20, Ceiling);
    /// assert_eq!(z.to_string(), "-0.77972698");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = Float::beta_rational_prec_round(x, y, 20, Nearest);
    /// assert_eq!(z.to_string(), "-0.77972794");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn beta_rational_prec_round(
        x: Rational,
        y: Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        beta_rational_prec_round_helper(&x, &y, prec, rm)
    }

    /// Computes the beta function $\mathrm{B}(x,y)$ of two [`Rational`]s, rounding the result to
    /// the specified precision and with the specified rounding mode, and returning the result as a
    /// [`Float`]. The first [`Rational`] is taken by value and the second by reference. An
    /// [`Ordering`] is also returned, indicating whether the rounded value is less than, equal to,
    /// or greater than the exact value. Although `NaN`s are not comparable to any [`Float`],
    /// whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon|
    ///   < 2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p+1}$.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`Float::beta_rational_prec_round`] for the definition of the beta function, the special
    /// cases, and overflow and underflow.
    ///
    /// If you know you'll be using `Nearest`, consider using [`Float::beta_rational_prec_val_ref`]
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
    /// let (z, o) = Float::beta_rational_prec_round_val_ref(x.clone(), &y, 5, Floor);
    /// assert_eq!(z.to_string(), "-0.781");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = Float::beta_rational_prec_round_val_ref(x.clone(), &y, 20, Ceiling);
    /// assert_eq!(z.to_string(), "-0.77972698");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = Float::beta_rational_prec_round_val_ref(x, &y, 20, Nearest);
    /// assert_eq!(z.to_string(), "-0.77972794");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn beta_rational_prec_round_val_ref(
        x: Rational,
        y: &Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        beta_rational_prec_round_helper(&x, y, prec, rm)
    }

    /// Computes the beta function $\mathrm{B}(x,y)$ of two [`Rational`]s, rounding the result to
    /// the specified precision and with the specified rounding mode, and returning the result as a
    /// [`Float`]. The first [`Rational`] is taken by reference and the second by value. An
    /// [`Ordering`] is also returned, indicating whether the rounded value is less than, equal to,
    /// or greater than the exact value. Although `NaN`s are not comparable to any [`Float`],
    /// whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon|
    ///   < 2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p+1}$.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`Float::beta_rational_prec_round`] for the definition of the beta function, the special
    /// cases, and overflow and underflow.
    ///
    /// If you know you'll be using `Nearest`, consider using [`Float::beta_rational_prec_ref_val`]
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
    /// let (z, o) = Float::beta_rational_prec_round_ref_val(&x, y.clone(), 5, Floor);
    /// assert_eq!(z.to_string(), "-0.781");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = Float::beta_rational_prec_round_ref_val(&x, y.clone(), 20, Ceiling);
    /// assert_eq!(z.to_string(), "-0.77972698");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = Float::beta_rational_prec_round_ref_val(&x, y, 20, Nearest);
    /// assert_eq!(z.to_string(), "-0.77972794");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn beta_rational_prec_round_ref_val(
        x: &Rational,
        y: Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        beta_rational_prec_round_helper(x, &y, prec, rm)
    }

    /// Computes the beta function $\mathrm{B}(x,y)$ of two [`Rational`]s, rounding the result to
    /// the specified precision and with the specified rounding mode, and returning the result as a
    /// [`Float`]. Both [`Rational`]s are taken by reference. An [`Ordering`] is also returned,
    /// indicating whether the rounded value is less than, equal to, or greater than the exact
    /// value. Although `NaN`s are not comparable to any [`Float`], whenever this function returns a
    /// `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon|
    ///   < 2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p+1}$.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`Float::beta_rational_prec_round`] for the definition of the beta function, the special
    /// cases, and overflow and underflow.
    ///
    /// If you know you'll be using `Nearest`, consider using [`Float::beta_rational_prec_ref_ref`]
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
    /// let (z, o) = Float::beta_rational_prec_round_ref_ref(&x, &y, 5, Floor);
    /// assert_eq!(z.to_string(), "-0.781");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = Float::beta_rational_prec_round_ref_ref(&x, &y, 20, Ceiling);
    /// assert_eq!(z.to_string(), "-0.77972698");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = Float::beta_rational_prec_round_ref_ref(&x, &y, 20, Nearest);
    /// assert_eq!(z.to_string(), "-0.77972794");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn beta_rational_prec_round_ref_ref(
        x: &Rational,
        y: &Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        beta_rational_prec_round_helper(x, y, prec, rm)
    }

    /// Computes the beta function $\mathrm{B}(x,y)$ of two [`Rational`]s, rounding the result to
    /// the nearest value of the specified precision, and returning the result as a [`Float`]. Both
    /// [`Rational`]s are taken by value. An [`Ordering`] is also returned, indicating whether the
    /// rounded value is less than, equal to, or greater than the exact value. Although `NaN`s are
    /// not comparable to any [`Float`], whenever this function returns a `NaN` it also returns
    /// `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p) = \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`Float::beta_rational_prec_round`] for the definition of the beta function, the special
    /// cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::beta_rational_prec_round`] instead.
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
    /// let (z, o) = Float::beta_rational_prec(x.clone(), y.clone(), 5);
    /// assert_eq!(z.to_string(), "-0.781");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = Float::beta_rational_prec(x, y, 20);
    /// assert_eq!(z.to_string(), "-0.77972794");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn beta_rational_prec(x: Rational, y: Rational, prec: u64) -> (Self, Ordering) {
        beta_rational_prec_round_helper(&x, &y, prec, Nearest)
    }

    /// Computes the beta function $\mathrm{B}(x,y)$ of two [`Rational`]s, rounding the result to
    /// the nearest value of the specified precision, and returning the result as a [`Float`]. The
    /// first [`Rational`] is taken by value and the second by reference. An [`Ordering`] is also
    /// returned, indicating whether the rounded value is less than, equal to, or greater than the
    /// exact value. Although `NaN`s are not comparable to any [`Float`], whenever this function
    /// returns a `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p) = \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`Float::beta_rational_prec_round`] for the definition of the beta function, the special
    /// cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::beta_rational_prec_round_val_ref`] instead.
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
    /// let (z, o) = Float::beta_rational_prec_val_ref(x.clone(), &y, 5);
    /// assert_eq!(z.to_string(), "-0.781");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = Float::beta_rational_prec_val_ref(x, &y, 20);
    /// assert_eq!(z.to_string(), "-0.77972794");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn beta_rational_prec_val_ref(x: Rational, y: &Rational, prec: u64) -> (Self, Ordering) {
        beta_rational_prec_round_helper(&x, y, prec, Nearest)
    }

    /// Computes the beta function $\mathrm{B}(x,y)$ of two [`Rational`]s, rounding the result to
    /// the nearest value of the specified precision, and returning the result as a [`Float`]. The
    /// first [`Rational`] is taken by reference and the second by value. An [`Ordering`] is also
    /// returned, indicating whether the rounded value is less than, equal to, or greater than the
    /// exact value. Although `NaN`s are not comparable to any [`Float`], whenever this function
    /// returns a `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p) = \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`Float::beta_rational_prec_round`] for the definition of the beta function, the special
    /// cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::beta_rational_prec_round_ref_val`] instead.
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
    /// let (z, o) = Float::beta_rational_prec_ref_val(&x, y.clone(), 5);
    /// assert_eq!(z.to_string(), "-0.781");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = Float::beta_rational_prec_ref_val(&x, y, 20);
    /// assert_eq!(z.to_string(), "-0.77972794");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn beta_rational_prec_ref_val(x: &Rational, y: Rational, prec: u64) -> (Self, Ordering) {
        beta_rational_prec_round_helper(x, &y, prec, Nearest)
    }

    /// Computes the beta function $\mathrm{B}(x,y)$ of two [`Rational`]s, rounding the result to
    /// the nearest value of the specified precision, and returning the result as a [`Float`]. Both
    /// [`Rational`]s are taken by reference. An [`Ordering`] is also returned, indicating whether
    /// the rounded value is less than, equal to, or greater than the exact value. Although `NaN`s
    /// are not comparable to any [`Float`], whenever this function returns a `NaN` it also returns
    /// `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p) = \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`Float::beta_rational_prec_round`] for the definition of the beta function, the special
    /// cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::beta_rational_prec_round_ref_ref`] instead.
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
    /// let (z, o) = Float::beta_rational_prec_ref_ref(&x, &y, 5);
    /// assert_eq!(z.to_string(), "-0.781");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = Float::beta_rational_prec_ref_ref(&x, &y, 20);
    /// assert_eq!(z.to_string(), "-0.77972794");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn beta_rational_prec_ref_ref(x: &Rational, y: &Rational, prec: u64) -> (Self, Ordering) {
        beta_rational_prec_round_helper(x, y, prec, Nearest)
    }

    /// Computes the beta function $\mathrm{B}(x,y)$ of a [`Float`] and a [`Rational`], rounding the
    /// result to the specified precision and with the specified rounding mode. Both the [`Float`]
    /// and the [`Rational`] are taken by value. An [`Ordering`] is also returned, indicating
    /// whether the rounded value is less than, equal to, or greater than the exact value. Although
    /// `NaN`s are not comparable to any [`Float`], whenever this function returns a `NaN` it also
    /// returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon|
    ///   < 2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p+1}$.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// If the output has a precision, it is `prec`.
    ///
    /// The beta function is
    /// $$
    /// \mathrm{B}(x,y) = \frac{\Gamma(x)\Gamma(y)}{\Gamma(x+y)},
    /// $$
    /// where $\Gamma$ is the gamma function. It is symmetric, and if $x$ and $y$ are positive it is
    /// $\int_0^1 t^{x-1}(1-t)^{y-1}\,\mathrm{d}t$. The result is rounded only once.
    ///
    /// Special cases:
    /// - $f(\text{NaN},x,p,m)=f(-\infty,x,p,m)=\text{NaN}$
    /// - $f(\infty,x,p,m)=0.0$ if $x>0$, and $\text{NaN}$ if $x\leq 0$
    /// - $f(\pm0.0,x,p,m)=\pm\infty$ if $x$ is nonzero and not a negative integer
    /// - $f(x,0,p,m)=\infty$ if $x$ is finite, nonzero, and not a negative integer
    /// - $f(0.0,0,p,m)=\infty$ and $f(-0.0,0,p,m)=\text{NaN}$
    /// - $f(x,y,p,m)=\text{NaN}$ if $x$ or $y$ is a negative integer
    /// - $f(x,y,p,m)=0.0$ if $x+y$ is a nonpositive integer and neither $x$ nor $y$ is an integer
    ///
    /// This function may overflow or underflow; this is handled as in [`Float::mul_prec_round`].
    ///
    /// The result is correctly rounded, and this function always terminates. If neither argument is
    /// an integer, the result is 0 or irrational; and if one is a positive integer, the cases where
    /// the result has few bits are found exactly.
    ///
    /// If you know you'll be using `Nearest`, consider using [`Float::beta_float_rational_prec`]
    /// instead. If you know that your target precision is the precision of the [`Float`], consider
    /// using [`Float::beta_float_rational_round`] instead.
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
    /// let (z, o) = x
    ///     .clone()
    ///     .beta_float_rational_prec_round(y.clone(), 5, Floor);
    /// assert_eq!(z.to_string(), "-0.719");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x
    ///     .clone()
    ///     .beta_float_rational_prec_round(y.clone(), 20, Ceiling);
    /// assert_eq!(z.to_string(), "-0.69463062");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = x.beta_float_rational_prec_round(y, 20, Nearest);
    /// assert_eq!(z.to_string(), "-0.69463062");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn beta_float_rational_prec_round(
        self,
        other: Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        beta_float_rational_prec_round_helper(&self, &other, prec, rm)
    }

    /// Computes the beta function $\mathrm{B}(x,y)$ of a [`Float`] and a [`Rational`], rounding the
    /// result to the specified precision and with the specified rounding mode. The [`Float`] is
    /// taken by value and the [`Rational`] by reference. An [`Ordering`] is also returned,
    /// indicating whether the rounded value is less than, equal to, or greater than the exact
    /// value. Although `NaN`s are not comparable to any [`Float`], whenever this function returns a
    /// `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon|
    ///   < 2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p+1}$.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`Float::beta_float_rational_prec_round`] for the definition of the beta function, the
    /// special cases, and overflow and underflow.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`Float::beta_float_rational_prec_val_ref`] instead. If you know that your target precision
    /// is the precision of the [`Float`], consider using
    /// [`Float::beta_float_rational_round_val_ref`] instead.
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
    /// let (z, o) = x
    ///     .clone()
    ///     .beta_float_rational_prec_round_val_ref(&y, 5, Floor);
    /// assert_eq!(z.to_string(), "-0.719");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x
    ///     .clone()
    ///     .beta_float_rational_prec_round_val_ref(&y, 20, Ceiling);
    /// assert_eq!(z.to_string(), "-0.69463062");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = x.beta_float_rational_prec_round_val_ref(&y, 20, Nearest);
    /// assert_eq!(z.to_string(), "-0.69463062");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn beta_float_rational_prec_round_val_ref(
        self,
        other: &Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        beta_float_rational_prec_round_helper(&self, other, prec, rm)
    }

    /// Computes the beta function $\mathrm{B}(x,y)$ of a [`Float`] and a [`Rational`], rounding the
    /// result to the specified precision and with the specified rounding mode. The [`Float`] is
    /// taken by reference and the [`Rational`] by value. An [`Ordering`] is also returned,
    /// indicating whether the rounded value is less than, equal to, or greater than the exact
    /// value. Although `NaN`s are not comparable to any [`Float`], whenever this function returns a
    /// `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon|
    ///   < 2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p+1}$.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`Float::beta_float_rational_prec_round`] for the definition of the beta function, the
    /// special cases, and overflow and underflow.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`Float::beta_float_rational_prec_ref_val`] instead. If you know that your target precision
    /// is the precision of the [`Float`], consider using
    /// [`Float::beta_float_rational_round_ref_val`] instead.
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
    /// let (z, o) = x.beta_float_rational_prec_round_ref_val(y.clone(), 5, Floor);
    /// assert_eq!(z.to_string(), "-0.719");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x.beta_float_rational_prec_round_ref_val(y.clone(), 20, Ceiling);
    /// assert_eq!(z.to_string(), "-0.69463062");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = x.beta_float_rational_prec_round_ref_val(y, 20, Nearest);
    /// assert_eq!(z.to_string(), "-0.69463062");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn beta_float_rational_prec_round_ref_val(
        &self,
        other: Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        beta_float_rational_prec_round_helper(self, &other, prec, rm)
    }

    /// Computes the beta function $\mathrm{B}(x,y)$ of a [`Float`] and a [`Rational`], rounding the
    /// result to the specified precision and with the specified rounding mode. Both the [`Float`]
    /// and the [`Rational`] are taken by reference. An [`Ordering`] is also returned, indicating
    /// whether the rounded value is less than, equal to, or greater than the exact value. Although
    /// `NaN`s are not comparable to any [`Float`], whenever this function returns a `NaN` it also
    /// returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon|
    ///   < 2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p+1}$.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`Float::beta_float_rational_prec_round`] for the definition of the beta function, the
    /// special cases, and overflow and underflow.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`Float::beta_float_rational_prec_ref_ref`] instead. If you know that your target precision
    /// is the precision of the [`Float`], consider using
    /// [`Float::beta_float_rational_round_ref_ref`] instead.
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
    /// let (z, o) = x.beta_float_rational_prec_round_ref_ref(&y, 5, Floor);
    /// assert_eq!(z.to_string(), "-0.719");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x.beta_float_rational_prec_round_ref_ref(&y, 20, Ceiling);
    /// assert_eq!(z.to_string(), "-0.69463062");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = x.beta_float_rational_prec_round_ref_ref(&y, 20, Nearest);
    /// assert_eq!(z.to_string(), "-0.69463062");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn beta_float_rational_prec_round_ref_ref(
        &self,
        other: &Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        beta_float_rational_prec_round_helper(self, other, prec, rm)
    }

    /// Replaces a [`Float`] with the beta function $\mathrm{B}(x,y)$ of it and a [`Rational`],
    /// rounding the result to the specified precision and with the specified rounding mode. The
    /// [`Rational`] is taken by value. An [`Ordering`] is returned, indicating whether the rounded
    /// value is less than, equal to, or greater than the exact value. Although `NaN`s are not
    /// comparable to any [`Float`], whenever this function sets the [`Float`] to `NaN` it also
    /// returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon|
    ///   < 2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p+1}$.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`Float::beta_float_rational_prec_round`] for the definition of the beta function, the
    /// special cases, and overflow and underflow.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`Float::beta_float_rational_prec_assign`] instead. If you know that your target precision
    /// is the precision of the [`Float`], consider using
    /// [`Float::beta_float_rational_round_assign`] instead.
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
    ///     x.beta_float_rational_prec_round_assign(y.clone(), 5, Floor),
    ///     Less
    /// );
    /// assert_eq!(x.to_string(), "-0.719");
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.beta_float_rational_prec_round_assign(y.clone(), 20, Ceiling),
    ///     Greater
    /// );
    /// assert_eq!(x.to_string(), "-0.69463062");
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.beta_float_rational_prec_round_assign(y, 20, Nearest),
    ///     Greater
    /// );
    /// assert_eq!(x.to_string(), "-0.69463062");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn beta_float_rational_prec_round_assign(
        &mut self,
        other: Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> Ordering {
        let (z, o) = beta_float_rational_prec_round_helper(self, &other, prec, rm);
        *self = z;
        o
    }

    /// Replaces a [`Float`] with the beta function $\mathrm{B}(x,y)$ of it and a [`Rational`],
    /// rounding the result to the specified precision and with the specified rounding mode. The
    /// [`Rational`] is taken by reference. An [`Ordering`] is returned, indicating whether the
    /// rounded value is less than, equal to, or greater than the exact value. Although `NaN`s are
    /// not comparable to any [`Float`], whenever this function sets the [`Float`] to `NaN` it also
    /// returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon|
    ///   < 2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p+1}$.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`Float::beta_float_rational_prec_round`] for the definition of the beta function, the
    /// special cases, and overflow and underflow.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`Float::beta_float_rational_prec_assign_ref`] instead. If you know that your target
    /// precision is the precision of the [`Float`], consider using
    /// [`Float::beta_float_rational_round_assign_ref`] instead.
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
    ///     x.beta_float_rational_prec_round_assign_ref(&y, 5, Floor),
    ///     Less
    /// );
    /// assert_eq!(x.to_string(), "-0.719");
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.beta_float_rational_prec_round_assign_ref(&y, 20, Ceiling),
    ///     Greater
    /// );
    /// assert_eq!(x.to_string(), "-0.69463062");
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.beta_float_rational_prec_round_assign_ref(&y, 20, Nearest),
    ///     Greater
    /// );
    /// assert_eq!(x.to_string(), "-0.69463062");
    /// ```
    #[inline]
    pub fn beta_float_rational_prec_round_assign_ref(
        &mut self,
        other: &Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> Ordering {
        let (z, o) = beta_float_rational_prec_round_helper(self, other, prec, rm);
        *self = z;
        o
    }

    /// Computes the beta function $\mathrm{B}(x,y)$ of a [`Float`] and a [`Rational`], rounding the
    /// result to the nearest value of the specified precision. Both the [`Float`] and the
    /// [`Rational`] are taken by value. An [`Ordering`] is also returned, indicating whether the
    /// rounded value is less than, equal to, or greater than the exact value. Although `NaN`s are
    /// not comparable to any [`Float`], whenever this function returns a `NaN` it also returns
    /// `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p) = \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`Float::beta_float_rational_prec_round`] for the definition of the beta function, the
    /// special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::beta_float_rational_prec_round`] instead.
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
    /// let (z, o) = x.clone().beta_float_rational_prec(y.clone(), 5);
    /// assert_eq!(z.to_string(), "-0.688");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = x.beta_float_rational_prec(y, 20);
    /// assert_eq!(z.to_string(), "-0.69463062");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn beta_float_rational_prec(self, other: Rational, prec: u64) -> (Self, Ordering) {
        beta_float_rational_prec_round_helper(&self, &other, prec, Nearest)
    }

    /// Computes the beta function $\mathrm{B}(x,y)$ of a [`Float`] and a [`Rational`], rounding the
    /// result to the nearest value of the specified precision. The [`Float`] is taken by value and
    /// the [`Rational`] by reference. An [`Ordering`] is also returned, indicating whether the
    /// rounded value is less than, equal to, or greater than the exact value. Although `NaN`s are
    /// not comparable to any [`Float`], whenever this function returns a `NaN` it also returns
    /// `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p) = \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`Float::beta_float_rational_prec_round`] for the definition of the beta function, the
    /// special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::beta_float_rational_prec_round_val_ref`] instead.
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
    /// let (z, o) = x.clone().beta_float_rational_prec_val_ref(&y, 5);
    /// assert_eq!(z.to_string(), "-0.688");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = x.beta_float_rational_prec_val_ref(&y, 20);
    /// assert_eq!(z.to_string(), "-0.69463062");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn beta_float_rational_prec_val_ref(self, other: &Rational, prec: u64) -> (Self, Ordering) {
        beta_float_rational_prec_round_helper(&self, other, prec, Nearest)
    }

    /// Computes the beta function $\mathrm{B}(x,y)$ of a [`Float`] and a [`Rational`], rounding the
    /// result to the nearest value of the specified precision. The [`Float`] is taken by reference
    /// and the [`Rational`] by value. An [`Ordering`] is also returned, indicating whether the
    /// rounded value is less than, equal to, or greater than the exact value. Although `NaN`s are
    /// not comparable to any [`Float`], whenever this function returns a `NaN` it also returns
    /// `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p) = \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`Float::beta_float_rational_prec_round`] for the definition of the beta function, the
    /// special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::beta_float_rational_prec_round_ref_val`] instead.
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
    /// let (z, o) = x.beta_float_rational_prec_ref_val(y.clone(), 5);
    /// assert_eq!(z.to_string(), "-0.688");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = x.beta_float_rational_prec_ref_val(y, 20);
    /// assert_eq!(z.to_string(), "-0.69463062");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn beta_float_rational_prec_ref_val(&self, other: Rational, prec: u64) -> (Self, Ordering) {
        beta_float_rational_prec_round_helper(self, &other, prec, Nearest)
    }

    /// Computes the beta function $\mathrm{B}(x,y)$ of a [`Float`] and a [`Rational`], rounding the
    /// result to the nearest value of the specified precision. Both the [`Float`] and the
    /// [`Rational`] are taken by reference. An [`Ordering`] is also returned, indicating whether
    /// the rounded value is less than, equal to, or greater than the exact value. Although `NaN`s
    /// are not comparable to any [`Float`], whenever this function returns a `NaN` it also returns
    /// `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p) = \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`Float::beta_float_rational_prec_round`] for the definition of the beta function, the
    /// special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::beta_float_rational_prec_round_ref_ref`] instead.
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
    /// let (z, o) = x.beta_float_rational_prec_ref_ref(&y, 5);
    /// assert_eq!(z.to_string(), "-0.688");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = x.beta_float_rational_prec_ref_ref(&y, 20);
    /// assert_eq!(z.to_string(), "-0.69463062");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn beta_float_rational_prec_ref_ref(
        &self,
        other: &Rational,
        prec: u64,
    ) -> (Self, Ordering) {
        beta_float_rational_prec_round_helper(self, other, prec, Nearest)
    }

    /// Replaces a [`Float`] with the beta function $\mathrm{B}(x,y)$ of it and a [`Rational`],
    /// rounding the result to the nearest value of the specified precision. The [`Rational`] is
    /// taken by value. An [`Ordering`] is returned, indicating whether the rounded value is less
    /// than, equal to, or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`Float`], whenever this function sets the [`Float`] to `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`Float::beta_float_rational_prec_round`] for the definition of the beta function, the
    /// special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::beta_float_rational_prec_round_assign`] instead.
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
    /// assert_eq!(x.beta_float_rational_prec_assign(y.clone(), 5), Greater);
    /// assert_eq!(x.to_string(), "-0.688");
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(x.beta_float_rational_prec_assign(y, 20), Greater);
    /// assert_eq!(x.to_string(), "-0.69463062");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn beta_float_rational_prec_assign(&mut self, other: Rational, prec: u64) -> Ordering {
        let (z, o) = beta_float_rational_prec_round_helper(self, &other, prec, Nearest);
        *self = z;
        o
    }

    /// Replaces a [`Float`] with the beta function $\mathrm{B}(x,y)$ of it and a [`Rational`],
    /// rounding the result to the nearest value of the specified precision. The [`Rational`] is
    /// taken by reference. An [`Ordering`] is returned, indicating whether the rounded value is
    /// less than, equal to, or greater than the exact value. Although `NaN`s are not comparable to
    /// any [`Float`], whenever this function sets the [`Float`] to `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`Float::beta_float_rational_prec_round`] for the definition of the beta function, the
    /// special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::beta_float_rational_prec_round_assign_ref`] instead.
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
    /// assert_eq!(x.beta_float_rational_prec_assign_ref(&y, 5), Greater);
    /// assert_eq!(x.to_string(), "-0.688");
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(x.beta_float_rational_prec_assign_ref(&y, 20), Greater);
    /// assert_eq!(x.to_string(), "-0.69463062");
    /// ```
    #[inline]
    pub fn beta_float_rational_prec_assign_ref(&mut self, other: &Rational, prec: u64) -> Ordering {
        let (z, o) = beta_float_rational_prec_round_helper(self, other, prec, Nearest);
        *self = z;
        o
    }

    /// Computes the beta function $\mathrm{B}(x,y)$ of a [`Float`] and a [`Rational`], rounding the
    /// result with the specified rounding mode. Both the [`Float`] and the [`Rational`] are taken
    /// by value. An [`Ordering`] is also returned, indicating whether the rounded value is less
    /// than, equal to, or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`Float`], whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m) = \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon|
    ///   < 2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p+1}$.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the precision of the [`Float`].
    ///
    /// See [`Float::beta_float_rational_prec_round`] for the definition of the beta function, the
    /// special cases, and overflow and underflow.
    ///
    /// If you want to specify an output precision, consider using
    /// [`Float::beta_float_rational_prec_round`] instead.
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
    /// let (z, o) = x.clone().beta_float_rational_round(y.clone(), Floor);
    /// assert_eq!(z.to_string(), "-0.75");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x.beta_float_rational_round(y, Ceiling);
    /// assert_eq!(z.to_string(), "-0.50");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn beta_float_rational_round(self, other: Rational, rm: RoundingMode) -> (Self, Ordering) {
        let prec = self.significant_bits();
        beta_float_rational_prec_round_helper(&self, &other, prec, rm)
    }

    /// Computes the beta function $\mathrm{B}(x,y)$ of a [`Float`] and a [`Rational`], rounding the
    /// result with the specified rounding mode. The [`Float`] is taken by value and the
    /// [`Rational`] by reference. An [`Ordering`] is also returned, indicating whether the rounded
    /// value is less than, equal to, or greater than the exact value. Although `NaN`s are not
    /// comparable to any [`Float`], whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m) = \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon|
    ///   < 2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p+1}$.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the precision of the [`Float`].
    ///
    /// See [`Float::beta_float_rational_prec_round`] for the definition of the beta function, the
    /// special cases, and overflow and underflow.
    ///
    /// If you want to specify an output precision, consider using
    /// [`Float::beta_float_rational_prec_round_val_ref`] instead.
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
    /// let (z, o) = x.clone().beta_float_rational_round_val_ref(&y, Floor);
    /// assert_eq!(z.to_string(), "-0.75");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x.beta_float_rational_round_val_ref(&y, Ceiling);
    /// assert_eq!(z.to_string(), "-0.50");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn beta_float_rational_round_val_ref(
        self,
        other: &Rational,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        let prec = self.significant_bits();
        beta_float_rational_prec_round_helper(&self, other, prec, rm)
    }

    /// Computes the beta function $\mathrm{B}(x,y)$ of a [`Float`] and a [`Rational`], rounding the
    /// result with the specified rounding mode. The [`Float`] is taken by reference and the
    /// [`Rational`] by value. An [`Ordering`] is also returned, indicating whether the rounded
    /// value is less than, equal to, or greater than the exact value. Although `NaN`s are not
    /// comparable to any [`Float`], whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m) = \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon|
    ///   < 2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p+1}$.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the precision of the [`Float`].
    ///
    /// See [`Float::beta_float_rational_prec_round`] for the definition of the beta function, the
    /// special cases, and overflow and underflow.
    ///
    /// If you want to specify an output precision, consider using
    /// [`Float::beta_float_rational_prec_round_ref_val`] instead.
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
    /// let (z, o) = x.beta_float_rational_round_ref_val(y.clone(), Floor);
    /// assert_eq!(z.to_string(), "-0.75");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x.beta_float_rational_round_ref_val(y, Ceiling);
    /// assert_eq!(z.to_string(), "-0.50");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn beta_float_rational_round_ref_val(
        &self,
        other: Rational,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        let prec = self.significant_bits();
        beta_float_rational_prec_round_helper(self, &other, prec, rm)
    }

    /// Computes the beta function $\mathrm{B}(x,y)$ of a [`Float`] and a [`Rational`], rounding the
    /// result with the specified rounding mode. Both the [`Float`] and the [`Rational`] are taken
    /// by reference. An [`Ordering`] is also returned, indicating whether the rounded value is less
    /// than, equal to, or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`Float`], whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m) = \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon|
    ///   < 2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p+1}$.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the precision of the [`Float`].
    ///
    /// See [`Float::beta_float_rational_prec_round`] for the definition of the beta function, the
    /// special cases, and overflow and underflow.
    ///
    /// If you want to specify an output precision, consider using
    /// [`Float::beta_float_rational_prec_round_ref_ref`] instead.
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
    /// let (z, o) = x.beta_float_rational_round_ref_ref(&y, Floor);
    /// assert_eq!(z.to_string(), "-0.75");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x.beta_float_rational_round_ref_ref(&y, Ceiling);
    /// assert_eq!(z.to_string(), "-0.50");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn beta_float_rational_round_ref_ref(
        &self,
        other: &Rational,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        let prec = self.significant_bits();
        beta_float_rational_prec_round_helper(self, other, prec, rm)
    }

    /// Replaces a [`Float`] with the beta function $\mathrm{B}(x,y)$ of it and a [`Rational`],
    /// rounding the result with the specified rounding mode. The [`Rational`] is taken by value. An
    /// [`Ordering`] is returned, indicating whether the rounded value is less than, equal to, or
    /// greater than the exact value. Although `NaN`s are not comparable to any [`Float`], whenever
    /// this function sets the [`Float`] to `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon|
    ///   < 2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p+1}$.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the precision of the [`Float`].
    ///
    /// See [`Float::beta_float_rational_prec_round`] for the definition of the beta function, the
    /// special cases, and overflow and underflow.
    ///
    /// If you want to specify an output precision, consider using
    /// [`Float::beta_float_rational_prec_round_assign`] instead.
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
    /// assert_eq!(x.beta_float_rational_round_assign(y.clone(), Floor), Less);
    /// assert_eq!(x.to_string(), "-0.75");
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(x.beta_float_rational_round_assign(y, Ceiling), Greater);
    /// assert_eq!(x.to_string(), "-0.50");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn beta_float_rational_round_assign(
        &mut self,
        other: Rational,
        rm: RoundingMode,
    ) -> Ordering {
        let prec = self.significant_bits();
        let (z, o) = beta_float_rational_prec_round_helper(self, &other, prec, rm);
        *self = z;
        o
    }

    /// Replaces a [`Float`] with the beta function $\mathrm{B}(x,y)$ of it and a [`Rational`],
    /// rounding the result with the specified rounding mode. The [`Rational`] is taken by
    /// reference. An [`Ordering`] is returned, indicating whether the rounded value is less than,
    /// equal to, or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`Float`], whenever this function sets the [`Float`] to `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon|
    ///   < 2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p+1}$.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the precision of the [`Float`].
    ///
    /// See [`Float::beta_float_rational_prec_round`] for the definition of the beta function, the
    /// special cases, and overflow and underflow.
    ///
    /// If you want to specify an output precision, consider using
    /// [`Float::beta_float_rational_prec_round_assign_ref`] instead.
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
    /// assert_eq!(x.beta_float_rational_round_assign_ref(&y, Floor), Less);
    /// assert_eq!(x.to_string(), "-0.75");
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(x.beta_float_rational_round_assign_ref(&y, Ceiling), Greater);
    /// assert_eq!(x.to_string(), "-0.50");
    /// ```
    #[inline]
    pub fn beta_float_rational_round_assign_ref(
        &mut self,
        other: &Rational,
        rm: RoundingMode,
    ) -> Ordering {
        let prec = self.significant_bits();
        let (z, o) = beta_float_rational_prec_round_helper(self, other, prec, rm);
        *self = z;
        o
    }
}

impl Beta<Self> for Float {
    type Output = Self;

    /// Computes the beta function $\mathrm{B}(x,y)$ of two [`Float`]s. Both [`Float`]s are taken by
    /// value.
    ///
    /// If the exact value is equidistant from two values with the output precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y) = \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the maximum of the precisions of the
    /// inputs.
    ///
    /// See [`Float::beta_prec_round`] for the definition of the beta function, the special cases,
    /// and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::beta_round`] instead. If you want to specify the output precision, consider using
    /// [`Float::beta_prec`]. If you want both of these things, consider using
    /// [`Float::beta_prec_round`].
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
    /// use malachite_base::num::gamma::traits::Beta;
    /// use malachite_float::Float;
    ///
    /// let x = Float::from_str("0.75").unwrap();
    /// let y = Float::from_str("-2.3").unwrap();
    /// assert_eq!(x.beta(y).to_string(), "-0.7422");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    fn beta(self, other: Self) -> Self {
        let prec = max(self.significant_bits(), other.significant_bits());
        beta_prec_round_helper(&self, &other, prec, Nearest).0
    }
}

impl Beta<&Self> for Float {
    type Output = Self;

    /// Computes the beta function $\mathrm{B}(x,y)$ of two [`Float`]s. The first [`Float`] is taken
    /// by value and the second by reference.
    ///
    /// If the exact value is equidistant from two values with the output precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y) = \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the maximum of the precisions of the
    /// inputs.
    ///
    /// See [`Float::beta_prec_round`] for the definition of the beta function, the special cases,
    /// and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::beta_round_val_ref`] instead. If you want to specify the output precision, consider
    /// using [`Float::beta_prec_val_ref`]. If you want both of these things, consider using
    /// [`Float::beta_prec_round_val_ref`].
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
    /// use malachite_base::num::gamma::traits::Beta;
    /// use malachite_float::Float;
    ///
    /// let x = Float::from_str("0.75").unwrap();
    /// let y = Float::from_str("-2.3").unwrap();
    /// assert_eq!(x.beta(&y).to_string(), "-0.7422");
    /// ```
    #[inline]
    fn beta(self, other: &Self) -> Self {
        let prec = max(self.significant_bits(), other.significant_bits());
        beta_prec_round_helper(&self, other, prec, Nearest).0
    }
}

impl Beta<Float> for &Float {
    type Output = Float;

    /// Computes the beta function $\mathrm{B}(x,y)$ of two [`Float`]s. The first [`Float`] is taken
    /// by reference and the second by value.
    ///
    /// If the exact value is equidistant from two values with the output precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y) = \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the maximum of the precisions of the
    /// inputs.
    ///
    /// See [`Float::beta_prec_round`] for the definition of the beta function, the special cases,
    /// and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::beta_round_ref_val`] instead. If you want to specify the output precision, consider
    /// using [`Float::beta_prec_ref_val`]. If you want both of these things, consider using
    /// [`Float::beta_prec_round_ref_val`].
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
    /// use malachite_base::num::gamma::traits::Beta;
    /// use malachite_float::Float;
    ///
    /// let x = Float::from_str("0.75").unwrap();
    /// let y = Float::from_str("-2.3").unwrap();
    /// assert_eq!((&x).beta(y).to_string(), "-0.7422");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    fn beta(self, other: Float) -> Float {
        let prec = max(self.significant_bits(), other.significant_bits());
        beta_prec_round_helper(self, &other, prec, Nearest).0
    }
}

impl Beta<&Float> for &Float {
    type Output = Float;

    /// Computes the beta function $\mathrm{B}(x,y)$ of two [`Float`]s. Both [`Float`]s are taken by
    /// reference.
    ///
    /// If the exact value is equidistant from two values with the output precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y) = \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the maximum of the precisions of the
    /// inputs.
    ///
    /// See [`Float::beta_prec_round`] for the definition of the beta function, the special cases,
    /// and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::beta_round_ref_ref`] instead. If you want to specify the output precision, consider
    /// using [`Float::beta_prec_ref_ref`]. If you want both of these things, consider using
    /// [`Float::beta_prec_round_ref_ref`].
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
    /// use malachite_base::num::gamma::traits::Beta;
    /// use malachite_float::Float;
    ///
    /// let x = Float::from_str("0.75").unwrap();
    /// let y = Float::from_str("-2.3").unwrap();
    /// assert_eq!((&x).beta(&y).to_string(), "-0.7422");
    /// ```
    #[inline]
    fn beta(self, other: &Float) -> Float {
        let prec = max(self.significant_bits(), other.significant_bits());
        beta_prec_round_helper(self, other, prec, Nearest).0
    }
}

impl BetaAssign<Self> for Float {
    /// Replaces a [`Float`] with the beta function $\mathrm{B}(x,y)$ of it and another [`Float`].
    /// The [`Float`] on the right-hand side is taken by value.
    ///
    /// If the exact value is equidistant from two values with the output precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the maximum of the precisions of the
    /// inputs.
    ///
    /// See [`Float::beta_prec_round`] for the definition of the beta function, the special cases,
    /// and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::beta_round_assign`] instead. If you want to specify the output precision, consider
    /// using [`Float::beta_prec_assign`]. If you want both of these things, consider using
    /// [`Float::beta_prec_round_assign`].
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
    /// use malachite_base::num::gamma::traits::BetaAssign;
    /// use malachite_float::Float;
    ///
    /// let y = Float::from_str("-2.3").unwrap();
    /// let mut x = Float::from_str("0.75").unwrap();
    /// x.beta_assign(y);
    /// assert_eq!(x.to_string(), "-0.7422");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    fn beta_assign(&mut self, other: Self) {
        let prec = max(self.significant_bits(), other.significant_bits());
        *self = beta_prec_round_helper(self, &other, prec, Nearest).0;
    }
}

impl BetaAssign<&Self> for Float {
    /// Replaces a [`Float`] with the beta function $\mathrm{B}(x,y)$ of it and another [`Float`].
    /// The [`Float`] on the right-hand side is taken by reference.
    ///
    /// If the exact value is equidistant from two values with the output precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the maximum of the precisions of the
    /// inputs.
    ///
    /// See [`Float::beta_prec_round`] for the definition of the beta function, the special cases,
    /// and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::beta_round_assign_ref`] instead. If you want to specify the output precision,
    /// consider using [`Float::beta_prec_assign_ref`]. If you want both of these things, consider
    /// using [`Float::beta_prec_round_assign_ref`].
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
    /// use malachite_base::num::gamma::traits::BetaAssign;
    /// use malachite_float::Float;
    ///
    /// let y = Float::from_str("-2.3").unwrap();
    /// let mut x = Float::from_str("0.75").unwrap();
    /// x.beta_assign(&y);
    /// assert_eq!(x.to_string(), "-0.7422");
    /// ```
    #[inline]
    fn beta_assign(&mut self, other: &Self) {
        let prec = max(self.significant_bits(), other.significant_bits());
        *self = beta_prec_round_helper(self, other, prec, Nearest).0;
    }
}

impl Beta<Rational> for Float {
    type Output = Self;

    /// Computes the beta function $\mathrm{B}(x,y)$ of a [`Float`] and a [`Rational`]. Both the
    /// [`Float`] and the [`Rational`] are taken by value.
    ///
    /// If the exact value is equidistant from two values with the output precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y) = \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the precision of the [`Float`].
    ///
    /// See [`Float::beta_float_rational_prec_round`] for the definition of the beta function, the
    /// special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::beta_float_rational_round`] instead. If you want to specify the output precision,
    /// consider using [`Float::beta_float_rational_prec`]. If you want both of these things,
    /// consider using [`Float::beta_float_rational_prec_round`].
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
    /// use malachite_base::num::gamma::traits::Beta;
    /// use malachite_float::Float;
    /// use malachite_q::Rational;
    ///
    /// let x = Float::from_str("0.75").unwrap();
    /// let y = Rational::from_str("-7/3").unwrap();
    /// assert_eq!(x.beta(y).to_string(), "-0.75");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    fn beta(self, other: Rational) -> Self {
        let prec = self.significant_bits();
        beta_float_rational_prec_round_helper(&self, &other, prec, Nearest).0
    }
}

impl Beta<&Rational> for Float {
    type Output = Self;

    /// Computes the beta function $\mathrm{B}(x,y)$ of a [`Float`] and a [`Rational`]. The
    /// [`Float`] is taken by value and the [`Rational`] by reference.
    ///
    /// If the exact value is equidistant from two values with the output precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y) = \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the precision of the [`Float`].
    ///
    /// See [`Float::beta_float_rational_prec_round`] for the definition of the beta function, the
    /// special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::beta_float_rational_round_val_ref`] instead. If you want to specify the output
    /// precision, consider using [`Float::beta_float_rational_prec_val_ref`]. If you want both of
    /// these things, consider using [`Float::beta_float_rational_prec_round_val_ref`].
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
    /// use malachite_base::num::gamma::traits::Beta;
    /// use malachite_float::Float;
    /// use malachite_q::Rational;
    ///
    /// let x = Float::from_str("0.75").unwrap();
    /// let y = Rational::from_str("-7/3").unwrap();
    /// assert_eq!(x.beta(&y).to_string(), "-0.75");
    /// ```
    #[inline]
    fn beta(self, other: &Rational) -> Self {
        let prec = self.significant_bits();
        beta_float_rational_prec_round_helper(&self, other, prec, Nearest).0
    }
}

impl Beta<Rational> for &Float {
    type Output = Float;

    /// Computes the beta function $\mathrm{B}(x,y)$ of a [`Float`] and a [`Rational`]. The
    /// [`Float`] is taken by reference and the [`Rational`] by value.
    ///
    /// If the exact value is equidistant from two values with the output precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y) = \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the precision of the [`Float`].
    ///
    /// See [`Float::beta_float_rational_prec_round`] for the definition of the beta function, the
    /// special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::beta_float_rational_round_ref_val`] instead. If you want to specify the output
    /// precision, consider using [`Float::beta_float_rational_prec_ref_val`]. If you want both of
    /// these things, consider using [`Float::beta_float_rational_prec_round_ref_val`].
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
    /// use malachite_base::num::gamma::traits::Beta;
    /// use malachite_float::Float;
    /// use malachite_q::Rational;
    ///
    /// let x = Float::from_str("0.75").unwrap();
    /// let y = Rational::from_str("-7/3").unwrap();
    /// assert_eq!((&x).beta(y).to_string(), "-0.75");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    fn beta(self, other: Rational) -> Float {
        let prec = self.significant_bits();
        beta_float_rational_prec_round_helper(self, &other, prec, Nearest).0
    }
}

impl Beta<&Rational> for &Float {
    type Output = Float;

    /// Computes the beta function $\mathrm{B}(x,y)$ of a [`Float`] and a [`Rational`]. Both the
    /// [`Float`] and the [`Rational`] are taken by reference.
    ///
    /// If the exact value is equidistant from two values with the output precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y) = \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the precision of the [`Float`].
    ///
    /// See [`Float::beta_float_rational_prec_round`] for the definition of the beta function, the
    /// special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::beta_float_rational_round_ref_ref`] instead. If you want to specify the output
    /// precision, consider using [`Float::beta_float_rational_prec_ref_ref`]. If you want both of
    /// these things, consider using [`Float::beta_float_rational_prec_round_ref_ref`].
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
    /// use malachite_base::num::gamma::traits::Beta;
    /// use malachite_float::Float;
    /// use malachite_q::Rational;
    ///
    /// let x = Float::from_str("0.75").unwrap();
    /// let y = Rational::from_str("-7/3").unwrap();
    /// assert_eq!((&x).beta(&y).to_string(), "-0.75");
    /// ```
    #[inline]
    fn beta(self, other: &Rational) -> Float {
        let prec = self.significant_bits();
        beta_float_rational_prec_round_helper(self, other, prec, Nearest).0
    }
}

impl BetaAssign<Rational> for Float {
    /// Replaces a [`Float`] with the beta function $\mathrm{B}(x,y)$ of it and a [`Rational`]. The
    /// [`Rational`] is taken by value.
    ///
    /// If the exact value is equidistant from two values with the output precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the precision of the [`Float`].
    ///
    /// See [`Float::beta_float_rational_prec_round`] for the definition of the beta function, the
    /// special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::beta_float_rational_round_assign`] instead. If you want to specify the output
    /// precision, consider using [`Float::beta_float_rational_prec_assign`]. If you want both of
    /// these things, consider using [`Float::beta_float_rational_prec_round_assign`].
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
    /// use malachite_base::num::gamma::traits::BetaAssign;
    /// use malachite_float::Float;
    /// use malachite_q::Rational;
    ///
    /// let y = Rational::from_str("-7/3").unwrap();
    /// let mut x = Float::from_str("0.75").unwrap();
    /// x.beta_assign(y);
    /// assert_eq!(x.to_string(), "-0.75");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    fn beta_assign(&mut self, other: Rational) {
        let prec = self.significant_bits();
        *self = beta_float_rational_prec_round_helper(self, &other, prec, Nearest).0;
    }
}

impl BetaAssign<&Rational> for Float {
    /// Replaces a [`Float`] with the beta function $\mathrm{B}(x,y)$ of it and a [`Rational`]. The
    /// [`Rational`] is taken by reference.
    ///
    /// If the exact value is equidistant from two values with the output precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the precision of the [`Float`].
    ///
    /// See [`Float::beta_float_rational_prec_round`] for the definition of the beta function, the
    /// special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::beta_float_rational_round_assign_ref`] instead. If you want to specify the output
    /// precision, consider using [`Float::beta_float_rational_prec_assign_ref`]. If you want both
    /// of these things, consider using [`Float::beta_float_rational_prec_round_assign_ref`].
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
    /// use malachite_base::num::gamma::traits::BetaAssign;
    /// use malachite_float::Float;
    /// use malachite_q::Rational;
    ///
    /// let y = Rational::from_str("-7/3").unwrap();
    /// let mut x = Float::from_str("0.75").unwrap();
    /// x.beta_assign(&y);
    /// assert_eq!(x.to_string(), "-0.75");
    /// ```
    #[inline]
    fn beta_assign(&mut self, other: &Rational) {
        let prec = self.significant_bits();
        *self = beta_float_rational_prec_round_helper(self, other, prec, Nearest).0;
    }
}

/// Computes the beta function $\mathrm{B}(x,y)$ of two primitive floats.
///
/// $$
/// f(x,y) = \mathrm{B}(x,y)+\varepsilon.
/// $$
/// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to
///   be 0.
/// - If $\mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| < 2^{\lfloor\log_2
///   |\mathrm{B}(x,y)|\rfloor-p}$.
///
/// Here $p$ is the precision of the output (typically 24 if `T` is a [`f32`] and 53 if `T` is a
/// [`f64`], but less if the output is subnormal).
///
/// See [`Float::beta_prec_round`] for the definition of the beta function.
///
/// Special cases:
/// - $f(\text{NaN},x)=f(x,\text{NaN})=f(-\infty,x)=f(x,-\infty)=\text{NaN}$
/// - $f(\infty,x)=f(x,\infty)=0.0$ if $x>0$, and $\text{NaN}$ if $x\leq 0$
/// - $f(\pm0.0,x)=f(x,\pm0.0)=\pm\infty$ if $x$ is finite, nonzero, and not a negative integer
/// - $f(0.0,0.0)=\infty$, $f(-0.0,-0.0)=-\infty$, and $f(\pm0.0,\mp0.0)=\text{NaN}$
/// - $f(x,y)=\text{NaN}$ if $x$ or $y$ is a negative integer
/// - $f(x,y)=0.0$ if $x+y$ is a nonpositive integer and neither $x$ nor $y$ is an integer
///
/// This function may overflow or underflow.
///
/// # Worst-case complexity
/// Constant time and additional memory.
///
/// # Examples
/// ```
/// use malachite_base::num::float::NiceFloat;
/// use malachite_float::float::gamma::beta::primitive_float_beta;
///
/// assert_eq!(
///     NiceFloat(primitive_float_beta(0.75f32, -2.3)),
///     NiceFloat(-0.7681107)
/// );
/// assert_eq!(
///     NiceFloat(primitive_float_beta(0.75f64, -2.3)),
///     NiceFloat(-0.7681105887630615)
/// );
/// ```
#[allow(clippy::type_repetition_in_bounds)]
#[inline]
pub fn primitive_float_beta<T: PrimitiveFloat>(x: T, y: T) -> T
where
    Float: From<T> + PartialOrd<T>,
    for<'a> T: ExactFrom<&'a Float> + RoundingFrom<&'a Float>,
{
    emulate_float_float_to_float_fn(Float::beta_prec, x, y)
}

/// Computes the beta function $\mathrm{B}(x,y)$ of two [`Rational`]s, returning the result as a
/// primitive float.
///
/// $$
/// f(x,y) = \mathrm{B}(x,y)+\varepsilon.
/// $$
/// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to
///   be 0.
/// - If $\mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| < 2^{\lfloor\log_2
///   |\mathrm{B}(x,y)|\rfloor-p}$.
///
/// Here $p$ is the precision of the output (typically 24 if `T` is a [`f32`] and 53 if `T` is a
/// [`f64`], but less if the output is subnormal).
///
/// See [`Float::beta_prec_round`] for the definition of the beta function.
///
/// Special cases:
/// - $f(0,x)=f(x,0)=\infty$ if $x$ is not a negative integer
/// - $f(x,y)=\text{NaN}$ if $x$ or $y$ is a negative integer
/// - $f(x,y)=0.0$ if $x+y$ is a nonpositive integer and neither $x$ nor $y$ is an integer
///
/// This function may overflow or underflow.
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
/// use malachite_float::float::gamma::beta::primitive_float_beta_rational;
/// use malachite_q::Rational;
///
/// let x = Rational::from_signeds(2, 3);
/// let y = Rational::from_signeds(-7, 5);
/// assert_eq!(
///     NiceFloat(primitive_float_beta_rational::<f32>(&x, &y)),
///     NiceFloat(-0.7797276)
/// );
/// assert_eq!(
///     NiceFloat(primitive_float_beta_rational::<f64>(&x, &y)),
///     NiceFloat(-0.7797275686629259)
/// );
/// ```
#[allow(clippy::type_repetition_in_bounds)]
#[inline]
pub fn primitive_float_beta_rational<T: PrimitiveFloat>(x: &Rational, y: &Rational) -> T
where
    Float: PartialOrd<T>,
    for<'a> T: ExactFrom<&'a Float> + RoundingFrom<&'a Float>,
{
    emulate_rational_rational_to_float_fn(Float::beta_rational_prec_ref_ref, x, y)
}
