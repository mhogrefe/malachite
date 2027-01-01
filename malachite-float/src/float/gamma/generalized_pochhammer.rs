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
use crate::big_exponent_float::gamma::generalized_pochhammer::GeneralizedPochhammerArguments;
use crate::float::gamma::pochhammer::{
    pochhammer_prec_round_helper, pochhammer_rational_prec_round_helper,
};
use crate::{Float, emulate_float_float_to_float_fn, emulate_rational_rational_to_float_fn};
use core::cmp::Ordering::{self, *};
use core::cmp::max;
use malachite_base::num::arithmetic::traits::Parity;
use malachite_base::num::basic::floats::PrimitiveFloat;
use malachite_base::num::conversion::traits::{ExactFrom, IsInteger, RoundingFrom};
use malachite_base::num::gamma::traits::{GeneralizedPochhammer, GeneralizedPochhammerAssign};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::integer::Integer;
use malachite_nz::natural::Natural;
use malachite_q::Rational;

fn generalized_pochhammer_of_arguments(
    x: &GeneralizedPochhammerArguments,
    prec: u64,
    rm: RoundingMode,
) -> (Float, Ordering) {
    let (z, o) = x.generalized_pochhammer(prec, rm, true);
    if z.is_nan() {
        (float_nan!(), Equal)
    } else {
        float_from_rounded_big_exponent_float(z, o, prec, rm)
    }
}

// This is equivalent to `genPochhammerPrecRound` from `AzFloat/Special.lean`, Azurite, except that
// it has no fuel.
fn generalized_pochhammer_prec_round_helper(
    x: &Float,
    y: &Float,
    prec: u64,
    rm: RoundingMode,
) -> (Float, Ordering) {
    assert_ne!(prec, 0);
    match (x, y) {
        (Float(NaN | Infinity { .. }), _) | (_, Float(NaN | Infinity { .. })) => {
            (float_nan!(), Equal)
        }
        // A greater y would have too many bits.
        _ if *y >= 0u32 && y.is_integer() && y.get_exponent().is_none_or(|e| e <= 64) => {
            pochhammer_prec_round_helper(x, &Natural::exact_from(y), prec, rm)
        }
        (Float(Zero { sign }), _) if *y > 0u32 || !y.is_integer() => {
            // (x)_y is close to x * Gamma(y).
            let gamma_y_is_negative = *y < 0u32 && Integer::rounding_from(y, Floor).0.odd();
            (
                Float(Zero {
                    sign: *sign != gamma_y_is_negative,
                }),
                Equal,
            )
        }
        _ => {
            let x = BigExponentFloat::from(x);
            let y = BigExponentFloat::from(y);
            generalized_pochhammer_of_arguments(
                &GeneralizedPochhammerArguments::from_floats(x, y),
                prec,
                rm,
            )
        }
    }
}

// This is equivalent to `genPochhammerRatPrecRound` from `AzFloat/Special.lean`, Azurite, except
// that it has no fuel.
fn generalized_pochhammer_rational_prec_round_helper(
    x: &Rational,
    y: &Rational,
    prec: u64,
    rm: RoundingMode,
) -> (Float, Ordering) {
    assert_ne!(prec, 0);
    if *y >= 0u32 && y.is_integer() {
        pochhammer_rational_prec_round_helper(x, y.numerator_ref(), prec, rm)
    } else {
        generalized_pochhammer_of_arguments(
            &GeneralizedPochhammerArguments::from_rationals(x, y),
            prec,
            rm,
        )
    }
}

impl Float {
    /// Computes the generalized Pochhammer symbol $(x)_y$ of two [`Float`]s, rounding the result to
    /// the specified precision and with the specified rounding mode. Both [`Float`]s are taken by
    /// value. An [`Ordering`] is also returned, indicating whether the rounded value is less than,
    /// equal to, or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`Float`], whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = (x)_y+\varepsilon.
    /// $$
    /// - If $(x)_y$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_y$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |(x)_y|\rfloor-p+1}$.
    /// - If $(x)_y$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |(x)_y|\rfloor-p}$.
    ///
    /// If the output has a precision, it is `prec`.
    ///
    /// The generalized Pochhammer symbol is
    /// $$
    /// (x)_y = \frac{\Gamma(x+y)}{\Gamma(x)},
    /// $$
    /// where $\Gamma$ is the gamma function. If $y$ is a nonnegative integer, this is Pochhammer's
    /// symbol $x(x+1)\cdots(x+y-1)$, and if $y$ is a negative integer, it is
    /// $1/((x-1)(x-2)\cdots(x+y))$. These formulas also give the value if both $x$ and $x+y$ are
    /// poles of the gamma function. The result is rounded only once.
    ///
    /// Special cases:
    /// - $f(\text{NaN},x,p,m)=f(x,\text{NaN},p,m)=\text{NaN}$
    /// - $f(\pm\infty,x,p,m)=f(x,\pm\infty,p,m)=\text{NaN}$
    /// - $f(x,0,p,m)=1$ if $x$ is finite
    /// - $f(\pm0.0,y,p,m)=\pm0.0$ if $y$ is positive, or if $y$ is not an integer and
    ///   $\Gamma(y)>0$; and $\mp0.0$ if $y$ is not an integer and $\Gamma(y)<0$
    /// - $f(x,y,p,m)=0.0$ if $x$ is a negative integer, and $y$ is not an integer or $y>-x$
    /// - $f(x,y,p,m)=\text{NaN}$ if $x+y$ is a nonpositive integer, but $x$ is not
    ///
    /// This function may overflow or underflow; this is handled as in [`Float::mul_prec_round`].
    ///
    /// The result is correctly rounded. If $y$ is an integer, this function always terminates: the
    /// cases where the result has few bits are found exactly. Otherwise, finding the result takes
    /// $(x)_y$ not to be a rounding boundary, which is a number with at most `prec + 1` significant
    /// bits. Nothing suggests that this ever fails, but this function would not terminate if it did
    /// fail.
    ///
    /// If you know you'll be using `Nearest`, consider using [`Float::generalized_pochhammer_prec`]
    /// instead. If you know that your target precision is the maximum of the precisions of the
    /// inputs, consider using [`Float::generalized_pochhammer_round`] instead.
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
    /// let (z, o) = x
    ///     .clone()
    ///     .generalized_pochhammer_prec_round(y.clone(), 5, Floor);
    /// assert_eq!(z.to_string(), "1.88");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x
    ///     .clone()
    ///     .generalized_pochhammer_prec_round(y.clone(), 20, Ceiling);
    /// assert_eq!(z.to_string(), "1.8800011");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = x.generalized_pochhammer_prec_round(y, 20, Nearest);
    /// assert_eq!(z.to_string(), "1.8800011");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn generalized_pochhammer_prec_round(
        self,
        other: Self,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        generalized_pochhammer_prec_round_helper(&self, &other, prec, rm)
    }

    /// Computes the generalized Pochhammer symbol $(x)_y$ of two [`Float`]s, rounding the result to
    /// the specified precision and with the specified rounding mode. The first [`Float`] is taken
    /// by value and the second by reference. An [`Ordering`] is also returned, indicating whether
    /// the rounded value is less than, equal to, or greater than the exact value. Although `NaN`s
    /// are not comparable to any [`Float`], whenever this function returns a `NaN` it also returns
    /// `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = (x)_y+\varepsilon.
    /// $$
    /// - If $(x)_y$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_y$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |(x)_y|\rfloor-p+1}$.
    /// - If $(x)_y$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |(x)_y|\rfloor-p}$.
    ///
    /// See [`Float::generalized_pochhammer_prec_round`] for the definition of the generalized
    /// Pochhammer symbol, the special cases, and overflow and underflow.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`Float::generalized_pochhammer_prec_val_ref`] instead. If you know that your target
    /// precision is the maximum of the precisions of the inputs, consider using
    /// [`Float::generalized_pochhammer_round_val_ref`] instead.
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
    /// let (z, o) = x
    ///     .clone()
    ///     .generalized_pochhammer_prec_round_val_ref(&y, 5, Floor);
    /// assert_eq!(z.to_string(), "1.88");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x
    ///     .clone()
    ///     .generalized_pochhammer_prec_round_val_ref(&y, 20, Ceiling);
    /// assert_eq!(z.to_string(), "1.8800011");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = x.generalized_pochhammer_prec_round_val_ref(&y, 20, Nearest);
    /// assert_eq!(z.to_string(), "1.8800011");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn generalized_pochhammer_prec_round_val_ref(
        self,
        other: &Self,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        generalized_pochhammer_prec_round_helper(&self, other, prec, rm)
    }

    /// Computes the generalized Pochhammer symbol $(x)_y$ of two [`Float`]s, rounding the result to
    /// the specified precision and with the specified rounding mode. The first [`Float`] is taken
    /// by reference and the second by value. An [`Ordering`] is also returned, indicating whether
    /// the rounded value is less than, equal to, or greater than the exact value. Although `NaN`s
    /// are not comparable to any [`Float`], whenever this function returns a `NaN` it also returns
    /// `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = (x)_y+\varepsilon.
    /// $$
    /// - If $(x)_y$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_y$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |(x)_y|\rfloor-p+1}$.
    /// - If $(x)_y$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |(x)_y|\rfloor-p}$.
    ///
    /// See [`Float::generalized_pochhammer_prec_round`] for the definition of the generalized
    /// Pochhammer symbol, the special cases, and overflow and underflow.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`Float::generalized_pochhammer_prec_ref_val`] instead. If you know that your target
    /// precision is the maximum of the precisions of the inputs, consider using
    /// [`Float::generalized_pochhammer_round_ref_val`] instead.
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
    /// let (z, o) = x.generalized_pochhammer_prec_round_ref_val(y.clone(), 5, Floor);
    /// assert_eq!(z.to_string(), "1.88");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x.generalized_pochhammer_prec_round_ref_val(y.clone(), 20, Ceiling);
    /// assert_eq!(z.to_string(), "1.8800011");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = x.generalized_pochhammer_prec_round_ref_val(y, 20, Nearest);
    /// assert_eq!(z.to_string(), "1.8800011");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn generalized_pochhammer_prec_round_ref_val(
        &self,
        other: Self,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        generalized_pochhammer_prec_round_helper(self, &other, prec, rm)
    }

    /// Computes the generalized Pochhammer symbol $(x)_y$ of two [`Float`]s, rounding the result to
    /// the specified precision and with the specified rounding mode. Both [`Float`]s are taken by
    /// reference. An [`Ordering`] is also returned, indicating whether the rounded value is less
    /// than, equal to, or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`Float`], whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = (x)_y+\varepsilon.
    /// $$
    /// - If $(x)_y$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_y$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |(x)_y|\rfloor-p+1}$.
    /// - If $(x)_y$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |(x)_y|\rfloor-p}$.
    ///
    /// See [`Float::generalized_pochhammer_prec_round`] for the definition of the generalized
    /// Pochhammer symbol, the special cases, and overflow and underflow.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`Float::generalized_pochhammer_prec_ref_ref`] instead. If you know that your target
    /// precision is the maximum of the precisions of the inputs, consider using
    /// [`Float::generalized_pochhammer_round_ref_ref`] instead.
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
    /// let (z, o) = x.generalized_pochhammer_prec_round_ref_ref(&y, 5, Floor);
    /// assert_eq!(z.to_string(), "1.88");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x.generalized_pochhammer_prec_round_ref_ref(&y, 20, Ceiling);
    /// assert_eq!(z.to_string(), "1.8800011");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = x.generalized_pochhammer_prec_round_ref_ref(&y, 20, Nearest);
    /// assert_eq!(z.to_string(), "1.8800011");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn generalized_pochhammer_prec_round_ref_ref(
        &self,
        other: &Self,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        generalized_pochhammer_prec_round_helper(self, other, prec, rm)
    }

    /// Replaces a [`Float`] with the generalized Pochhammer symbol $(x)_y$ of it and another
    /// [`Float`], rounding the result to the specified precision and with the specified rounding
    /// mode. The [`Float`] on the right-hand side is taken by value. An [`Ordering`] is returned,
    /// indicating whether the rounded value is less than, equal to, or greater than the exact
    /// value. Although `NaN`s are not comparable to any [`Float`], whenever this function sets the
    /// [`Float`] to `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets (x)_y+\varepsilon.
    /// $$
    /// - If $(x)_y$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_y$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |(x)_y|\rfloor-p+1}$.
    /// - If $(x)_y$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |(x)_y|\rfloor-p}$.
    ///
    /// See [`Float::generalized_pochhammer_prec_round`] for the definition of the generalized
    /// Pochhammer symbol, the special cases, and overflow and underflow.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`Float::generalized_pochhammer_prec_assign`] instead. If you know that your target
    /// precision is the maximum of the precisions of the inputs, consider using
    /// [`Float::generalized_pochhammer_round_assign`] instead.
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
    ///     x.generalized_pochhammer_prec_round_assign(y.clone(), 5, Floor),
    ///     Less
    /// );
    /// assert_eq!(x.to_string(), "1.88");
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.generalized_pochhammer_prec_round_assign(y.clone(), 20, Ceiling),
    ///     Greater
    /// );
    /// assert_eq!(x.to_string(), "1.8800011");
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.generalized_pochhammer_prec_round_assign(y, 20, Nearest),
    ///     Greater
    /// );
    /// assert_eq!(x.to_string(), "1.8800011");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn generalized_pochhammer_prec_round_assign(
        &mut self,
        other: Self,
        prec: u64,
        rm: RoundingMode,
    ) -> Ordering {
        let (z, o) = generalized_pochhammer_prec_round_helper(self, &other, prec, rm);
        *self = z;
        o
    }

    /// Replaces a [`Float`] with the generalized Pochhammer symbol $(x)_y$ of it and another
    /// [`Float`], rounding the result to the specified precision and with the specified rounding
    /// mode. The [`Float`] on the right-hand side is taken by reference. An [`Ordering`] is
    /// returned, indicating whether the rounded value is less than, equal to, or greater than the
    /// exact value. Although `NaN`s are not comparable to any [`Float`], whenever this function
    /// sets the [`Float`] to `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets (x)_y+\varepsilon.
    /// $$
    /// - If $(x)_y$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_y$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |(x)_y|\rfloor-p+1}$.
    /// - If $(x)_y$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |(x)_y|\rfloor-p}$.
    ///
    /// See [`Float::generalized_pochhammer_prec_round`] for the definition of the generalized
    /// Pochhammer symbol, the special cases, and overflow and underflow.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`Float::generalized_pochhammer_prec_assign_ref`] instead. If you know that your target
    /// precision is the maximum of the precisions of the inputs, consider using
    /// [`Float::generalized_pochhammer_round_assign_ref`] instead.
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
    ///     x.generalized_pochhammer_prec_round_assign_ref(&y, 5, Floor),
    ///     Less
    /// );
    /// assert_eq!(x.to_string(), "1.88");
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.generalized_pochhammer_prec_round_assign_ref(&y, 20, Ceiling),
    ///     Greater
    /// );
    /// assert_eq!(x.to_string(), "1.8800011");
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.generalized_pochhammer_prec_round_assign_ref(&y, 20, Nearest),
    ///     Greater
    /// );
    /// assert_eq!(x.to_string(), "1.8800011");
    /// ```
    #[inline]
    pub fn generalized_pochhammer_prec_round_assign_ref(
        &mut self,
        other: &Self,
        prec: u64,
        rm: RoundingMode,
    ) -> Ordering {
        let (z, o) = generalized_pochhammer_prec_round_helper(self, other, prec, rm);
        *self = z;
        o
    }

    /// Computes the generalized Pochhammer symbol $(x)_y$ of two [`Float`]s, rounding the result to
    /// the nearest value of the specified precision. Both [`Float`]s are taken by value. An
    /// [`Ordering`] is also returned, indicating whether the rounded value is less than, equal to,
    /// or greater than the exact value. Although `NaN`s are not comparable to any [`Float`],
    /// whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p) = (x)_y+\varepsilon.
    /// $$
    /// - If $(x)_y$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_y$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |(x)_y|\rfloor-p}$.
    ///
    /// See [`Float::generalized_pochhammer_prec_round`] for the definition of the generalized
    /// Pochhammer symbol, the special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::generalized_pochhammer_prec_round`] instead.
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
    /// let (z, o) = x.clone().generalized_pochhammer_prec(y.clone(), 5);
    /// assert_eq!(z.to_string(), "1.88");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x.generalized_pochhammer_prec(y, 20);
    /// assert_eq!(z.to_string(), "1.8800011");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn generalized_pochhammer_prec(self, other: Self, prec: u64) -> (Self, Ordering) {
        generalized_pochhammer_prec_round_helper(&self, &other, prec, Nearest)
    }

    /// Computes the generalized Pochhammer symbol $(x)_y$ of two [`Float`]s, rounding the result to
    /// the nearest value of the specified precision. The first [`Float`] is taken by value and the
    /// second by reference. An [`Ordering`] is also returned, indicating whether the rounded value
    /// is less than, equal to, or greater than the exact value. Although `NaN`s are not comparable
    /// to any [`Float`], whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p) = (x)_y+\varepsilon.
    /// $$
    /// - If $(x)_y$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_y$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |(x)_y|\rfloor-p}$.
    ///
    /// See [`Float::generalized_pochhammer_prec_round`] for the definition of the generalized
    /// Pochhammer symbol, the special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::generalized_pochhammer_prec_round_val_ref`] instead.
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
    /// let (z, o) = x.clone().generalized_pochhammer_prec_val_ref(&y, 5);
    /// assert_eq!(z.to_string(), "1.88");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x.generalized_pochhammer_prec_val_ref(&y, 20);
    /// assert_eq!(z.to_string(), "1.8800011");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn generalized_pochhammer_prec_val_ref(self, other: &Self, prec: u64) -> (Self, Ordering) {
        generalized_pochhammer_prec_round_helper(&self, other, prec, Nearest)
    }

    /// Computes the generalized Pochhammer symbol $(x)_y$ of two [`Float`]s, rounding the result to
    /// the nearest value of the specified precision. The first [`Float`] is taken by reference and
    /// the second by value. An [`Ordering`] is also returned, indicating whether the rounded value
    /// is less than, equal to, or greater than the exact value. Although `NaN`s are not comparable
    /// to any [`Float`], whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p) = (x)_y+\varepsilon.
    /// $$
    /// - If $(x)_y$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_y$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |(x)_y|\rfloor-p}$.
    ///
    /// See [`Float::generalized_pochhammer_prec_round`] for the definition of the generalized
    /// Pochhammer symbol, the special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::generalized_pochhammer_prec_round_ref_val`] instead.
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
    /// let (z, o) = x.generalized_pochhammer_prec_ref_val(y.clone(), 5);
    /// assert_eq!(z.to_string(), "1.88");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x.generalized_pochhammer_prec_ref_val(y, 20);
    /// assert_eq!(z.to_string(), "1.8800011");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn generalized_pochhammer_prec_ref_val(&self, other: Self, prec: u64) -> (Self, Ordering) {
        generalized_pochhammer_prec_round_helper(self, &other, prec, Nearest)
    }

    /// Computes the generalized Pochhammer symbol $(x)_y$ of two [`Float`]s, rounding the result to
    /// the nearest value of the specified precision. Both [`Float`]s are taken by reference. An
    /// [`Ordering`] is also returned, indicating whether the rounded value is less than, equal to,
    /// or greater than the exact value. Although `NaN`s are not comparable to any [`Float`],
    /// whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p) = (x)_y+\varepsilon.
    /// $$
    /// - If $(x)_y$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_y$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |(x)_y|\rfloor-p}$.
    ///
    /// See [`Float::generalized_pochhammer_prec_round`] for the definition of the generalized
    /// Pochhammer symbol, the special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::generalized_pochhammer_prec_round_ref_ref`] instead.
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
    /// let (z, o) = x.generalized_pochhammer_prec_ref_ref(&y, 5);
    /// assert_eq!(z.to_string(), "1.88");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x.generalized_pochhammer_prec_ref_ref(&y, 20);
    /// assert_eq!(z.to_string(), "1.8800011");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn generalized_pochhammer_prec_ref_ref(&self, other: &Self, prec: u64) -> (Self, Ordering) {
        generalized_pochhammer_prec_round_helper(self, other, prec, Nearest)
    }

    /// Replaces a [`Float`] with the generalized Pochhammer symbol $(x)_y$ of it and another
    /// [`Float`], rounding the result to the nearest value of the specified precision. The
    /// [`Float`] on the right-hand side is taken by value. An [`Ordering`] is returned, indicating
    /// whether the rounded value is less than, equal to, or greater than the exact value. Although
    /// `NaN`s are not comparable to any [`Float`], whenever this function sets the [`Float`] to
    /// `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets (x)_y+\varepsilon.
    /// $$
    /// - If $(x)_y$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_y$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |(x)_y|\rfloor-p}$.
    ///
    /// See [`Float::generalized_pochhammer_prec_round`] for the definition of the generalized
    /// Pochhammer symbol, the special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::generalized_pochhammer_prec_round_assign`] instead.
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
    /// assert_eq!(x.generalized_pochhammer_prec_assign(y.clone(), 5), Less);
    /// assert_eq!(x.to_string(), "1.88");
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(x.generalized_pochhammer_prec_assign(y, 20), Greater);
    /// assert_eq!(x.to_string(), "1.8800011");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn generalized_pochhammer_prec_assign(&mut self, other: Self, prec: u64) -> Ordering {
        let (z, o) = generalized_pochhammer_prec_round_helper(self, &other, prec, Nearest);
        *self = z;
        o
    }

    /// Replaces a [`Float`] with the generalized Pochhammer symbol $(x)_y$ of it and another
    /// [`Float`], rounding the result to the nearest value of the specified precision. The
    /// [`Float`] on the right-hand side is taken by reference. An [`Ordering`] is returned,
    /// indicating whether the rounded value is less than, equal to, or greater than the exact
    /// value. Although `NaN`s are not comparable to any [`Float`], whenever this function sets the
    /// [`Float`] to `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets (x)_y+\varepsilon.
    /// $$
    /// - If $(x)_y$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_y$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |(x)_y|\rfloor-p}$.
    ///
    /// See [`Float::generalized_pochhammer_prec_round`] for the definition of the generalized
    /// Pochhammer symbol, the special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::generalized_pochhammer_prec_round_assign_ref`] instead.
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
    /// assert_eq!(x.generalized_pochhammer_prec_assign_ref(&y, 5), Less);
    /// assert_eq!(x.to_string(), "1.88");
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(x.generalized_pochhammer_prec_assign_ref(&y, 20), Greater);
    /// assert_eq!(x.to_string(), "1.8800011");
    /// ```
    #[inline]
    pub fn generalized_pochhammer_prec_assign_ref(&mut self, other: &Self, prec: u64) -> Ordering {
        let (z, o) = generalized_pochhammer_prec_round_helper(self, other, prec, Nearest);
        *self = z;
        o
    }

    /// Computes the generalized Pochhammer symbol $(x)_y$ of two [`Float`]s, rounding the result
    /// with the specified rounding mode. Both [`Float`]s are taken by value. An [`Ordering`] is
    /// also returned, indicating whether the rounded value is less than, equal to, or greater than
    /// the exact value. Although `NaN`s are not comparable to any [`Float`], whenever this function
    /// returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m) = (x)_y+\varepsilon.
    /// $$
    /// - If $(x)_y$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_y$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |(x)_y|\rfloor-p+1}$.
    /// - If $(x)_y$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |(x)_y|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the maximum of the precisions of the
    /// inputs.
    ///
    /// See [`Float::generalized_pochhammer_prec_round`] for the definition of the generalized
    /// Pochhammer symbol, the special cases, and overflow and underflow.
    ///
    /// If you want to specify an output precision, consider using
    /// [`Float::generalized_pochhammer_prec_round`] instead.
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
    /// let (z, o) = x.clone().generalized_pochhammer_round(y.clone(), Floor);
    /// assert_eq!(z.to_string(), "1.875");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x.generalized_pochhammer_round(y, Ceiling);
    /// assert_eq!(z.to_string(), "1.891");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn generalized_pochhammer_round(self, other: Self, rm: RoundingMode) -> (Self, Ordering) {
        let prec = max(self.significant_bits(), other.significant_bits());
        generalized_pochhammer_prec_round_helper(&self, &other, prec, rm)
    }

    /// Computes the generalized Pochhammer symbol $(x)_y$ of two [`Float`]s, rounding the result
    /// with the specified rounding mode. The first [`Float`] is taken by value and the second by
    /// reference. An [`Ordering`] is also returned, indicating whether the rounded value is less
    /// than, equal to, or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`Float`], whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m) = (x)_y+\varepsilon.
    /// $$
    /// - If $(x)_y$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_y$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |(x)_y|\rfloor-p+1}$.
    /// - If $(x)_y$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |(x)_y|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the maximum of the precisions of the
    /// inputs.
    ///
    /// See [`Float::generalized_pochhammer_prec_round`] for the definition of the generalized
    /// Pochhammer symbol, the special cases, and overflow and underflow.
    ///
    /// If you want to specify an output precision, consider using
    /// [`Float::generalized_pochhammer_prec_round_val_ref`] instead.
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
    /// let (z, o) = x.clone().generalized_pochhammer_round_val_ref(&y, Floor);
    /// assert_eq!(z.to_string(), "1.875");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x.generalized_pochhammer_round_val_ref(&y, Ceiling);
    /// assert_eq!(z.to_string(), "1.891");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn generalized_pochhammer_round_val_ref(
        self,
        other: &Self,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        let prec = max(self.significant_bits(), other.significant_bits());
        generalized_pochhammer_prec_round_helper(&self, other, prec, rm)
    }

    /// Computes the generalized Pochhammer symbol $(x)_y$ of two [`Float`]s, rounding the result
    /// with the specified rounding mode. The first [`Float`] is taken by reference and the second
    /// by value. An [`Ordering`] is also returned, indicating whether the rounded value is less
    /// than, equal to, or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`Float`], whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m) = (x)_y+\varepsilon.
    /// $$
    /// - If $(x)_y$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_y$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |(x)_y|\rfloor-p+1}$.
    /// - If $(x)_y$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |(x)_y|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the maximum of the precisions of the
    /// inputs.
    ///
    /// See [`Float::generalized_pochhammer_prec_round`] for the definition of the generalized
    /// Pochhammer symbol, the special cases, and overflow and underflow.
    ///
    /// If you want to specify an output precision, consider using
    /// [`Float::generalized_pochhammer_prec_round_ref_val`] instead.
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
    /// let (z, o) = x.generalized_pochhammer_round_ref_val(y.clone(), Floor);
    /// assert_eq!(z.to_string(), "1.875");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x.generalized_pochhammer_round_ref_val(y, Ceiling);
    /// assert_eq!(z.to_string(), "1.891");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn generalized_pochhammer_round_ref_val(
        &self,
        other: Self,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        let prec = max(self.significant_bits(), other.significant_bits());
        generalized_pochhammer_prec_round_helper(self, &other, prec, rm)
    }

    /// Computes the generalized Pochhammer symbol $(x)_y$ of two [`Float`]s, rounding the result
    /// with the specified rounding mode. Both [`Float`]s are taken by reference. An [`Ordering`] is
    /// also returned, indicating whether the rounded value is less than, equal to, or greater than
    /// the exact value. Although `NaN`s are not comparable to any [`Float`], whenever this function
    /// returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m) = (x)_y+\varepsilon.
    /// $$
    /// - If $(x)_y$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_y$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |(x)_y|\rfloor-p+1}$.
    /// - If $(x)_y$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |(x)_y|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the maximum of the precisions of the
    /// inputs.
    ///
    /// See [`Float::generalized_pochhammer_prec_round`] for the definition of the generalized
    /// Pochhammer symbol, the special cases, and overflow and underflow.
    ///
    /// If you want to specify an output precision, consider using
    /// [`Float::generalized_pochhammer_prec_round_ref_ref`] instead.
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
    /// let (z, o) = x.generalized_pochhammer_round_ref_ref(&y, Floor);
    /// assert_eq!(z.to_string(), "1.875");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x.generalized_pochhammer_round_ref_ref(&y, Ceiling);
    /// assert_eq!(z.to_string(), "1.891");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn generalized_pochhammer_round_ref_ref(
        &self,
        other: &Self,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        let prec = max(self.significant_bits(), other.significant_bits());
        generalized_pochhammer_prec_round_helper(self, other, prec, rm)
    }

    /// Replaces a [`Float`] with the generalized Pochhammer symbol $(x)_y$ of it and another
    /// [`Float`], rounding the result with the specified rounding mode. The [`Float`] on the
    /// right-hand side is taken by value. An [`Ordering`] is returned, indicating whether the
    /// rounded value is less than, equal to, or greater than the exact value. Although `NaN`s are
    /// not comparable to any [`Float`], whenever this function sets the [`Float`] to `NaN` it also
    /// returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets (x)_y+\varepsilon.
    /// $$
    /// - If $(x)_y$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_y$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |(x)_y|\rfloor-p+1}$.
    /// - If $(x)_y$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |(x)_y|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the maximum of the precisions of the
    /// inputs.
    ///
    /// See [`Float::generalized_pochhammer_prec_round`] for the definition of the generalized
    /// Pochhammer symbol, the special cases, and overflow and underflow.
    ///
    /// If you want to specify an output precision, consider using
    /// [`Float::generalized_pochhammer_prec_round_assign`] instead.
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
    /// assert_eq!(
    ///     x.generalized_pochhammer_round_assign(y.clone(), Floor),
    ///     Less
    /// );
    /// assert_eq!(x.to_string(), "1.875");
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(x.generalized_pochhammer_round_assign(y, Ceiling), Greater);
    /// assert_eq!(x.to_string(), "1.891");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn generalized_pochhammer_round_assign(
        &mut self,
        other: Self,
        rm: RoundingMode,
    ) -> Ordering {
        let prec = max(self.significant_bits(), other.significant_bits());
        let (z, o) = generalized_pochhammer_prec_round_helper(self, &other, prec, rm);
        *self = z;
        o
    }

    /// Replaces a [`Float`] with the generalized Pochhammer symbol $(x)_y$ of it and another
    /// [`Float`], rounding the result with the specified rounding mode. The [`Float`] on the
    /// right-hand side is taken by reference. An [`Ordering`] is returned, indicating whether the
    /// rounded value is less than, equal to, or greater than the exact value. Although `NaN`s are
    /// not comparable to any [`Float`], whenever this function sets the [`Float`] to `NaN` it also
    /// returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets (x)_y+\varepsilon.
    /// $$
    /// - If $(x)_y$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_y$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |(x)_y|\rfloor-p+1}$.
    /// - If $(x)_y$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |(x)_y|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the maximum of the precisions of the
    /// inputs.
    ///
    /// See [`Float::generalized_pochhammer_prec_round`] for the definition of the generalized
    /// Pochhammer symbol, the special cases, and overflow and underflow.
    ///
    /// If you want to specify an output precision, consider using
    /// [`Float::generalized_pochhammer_prec_round_assign_ref`] instead.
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
    /// assert_eq!(x.generalized_pochhammer_round_assign_ref(&y, Floor), Less);
    /// assert_eq!(x.to_string(), "1.875");
    ///
    /// let mut x = Float::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.generalized_pochhammer_round_assign_ref(&y, Ceiling),
    ///     Greater
    /// );
    /// assert_eq!(x.to_string(), "1.891");
    /// ```
    #[inline]
    pub fn generalized_pochhammer_round_assign_ref(
        &mut self,
        other: &Self,
        rm: RoundingMode,
    ) -> Ordering {
        let prec = max(self.significant_bits(), other.significant_bits());
        let (z, o) = generalized_pochhammer_prec_round_helper(self, other, prec, rm);
        *self = z;
        o
    }

    /// Computes the generalized Pochhammer symbol $(x)_y$ of two [`Rational`]s, rounding the result
    /// to the specified precision and with the specified rounding mode, and returning the result as
    /// a [`Float`]. Both [`Rational`]s are taken by value. An [`Ordering`] is also returned,
    /// indicating whether the rounded value is less than, equal to, or greater than the exact
    /// value. Although `NaN`s are not comparable to any [`Float`], whenever this function returns a
    /// `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = (x)_y+\varepsilon.
    /// $$
    /// - If $(x)_y$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_y$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |(x)_y|\rfloor-p+1}$.
    /// - If $(x)_y$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |(x)_y|\rfloor-p}$.
    ///
    /// If the output has a precision, it is `prec`.
    ///
    /// The generalized Pochhammer symbol is
    /// $$
    /// (x)_y = \frac{\Gamma(x+y)}{\Gamma(x)},
    /// $$
    /// where $\Gamma$ is the gamma function. If $y$ is a nonnegative integer, this is Pochhammer's
    /// symbol $x(x+1)\cdots(x+y-1)$, and if $y$ is a negative integer, it is
    /// $1/((x-1)(x-2)\cdots(x+y))$. These formulas also give the value if both $x$ and $x+y$ are
    /// poles of the gamma function. The result is rounded only once.
    ///
    /// Special cases:
    /// - $f(x,0,p,m)=1$
    /// - $f(x,y,p,m)=0.0$ if $x$ is a nonpositive integer, and $y$ is not an integer or $y>-x$
    /// - $f(x,y,p,m)=\text{NaN}$ if $x+y$ is a nonpositive integer, but $x$ is not
    ///
    /// This function may overflow or underflow; this is handled as in [`Float::mul_prec_round`].
    ///
    /// The result is correctly rounded. If $y$ is an integer, this function always terminates: the
    /// cases where the result has few bits are found exactly. Otherwise, finding the result takes
    /// $(x)_y$ not to be a rounding boundary, which is a number with at most `prec + 1` significant
    /// bits. Nothing suggests that this ever fails, but this function would not terminate if it did
    /// fail.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`Float::generalized_pochhammer_rational_prec`] instead.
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
    /// let (z, o) =
    ///     Float::generalized_pochhammer_rational_prec_round(x.clone(), y.clone(), 5, Floor);
    /// assert_eq!(z.to_string(), "-3.50");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) =
    ///     Float::generalized_pochhammer_rational_prec_round(x.clone(), y.clone(), 20, Ceiling);
    /// assert_eq!(z.to_string(), "-3.4105110");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = Float::generalized_pochhammer_rational_prec_round(x, y, 20, Nearest);
    /// assert_eq!(z.to_string(), "-3.4105148");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn generalized_pochhammer_rational_prec_round(
        x: Rational,
        y: Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        generalized_pochhammer_rational_prec_round_helper(&x, &y, prec, rm)
    }

    /// Computes the generalized Pochhammer symbol $(x)_y$ of two [`Rational`]s, rounding the result
    /// to the specified precision and with the specified rounding mode, and returning the result as
    /// a [`Float`]. The first [`Rational`] is taken by value and the second by reference. An
    /// [`Ordering`] is also returned, indicating whether the rounded value is less than, equal to,
    /// or greater than the exact value. Although `NaN`s are not comparable to any [`Float`],
    /// whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = (x)_y+\varepsilon.
    /// $$
    /// - If $(x)_y$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_y$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |(x)_y|\rfloor-p+1}$.
    /// - If $(x)_y$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |(x)_y|\rfloor-p}$.
    ///
    /// See [`Float::generalized_pochhammer_rational_prec_round`] for the definition of the
    /// generalized Pochhammer symbol, the special cases, and overflow and underflow.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`Float::generalized_pochhammer_rational_prec_val_ref`] instead.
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
    /// let (z, o) =
    ///     Float::generalized_pochhammer_rational_prec_round_val_ref(x.clone(), &y, 5, Floor);
    /// assert_eq!(z.to_string(), "-3.50");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) =
    ///     Float::generalized_pochhammer_rational_prec_round_val_ref(x.clone(), &y, 20, Ceiling);
    /// assert_eq!(z.to_string(), "-3.4105110");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = Float::generalized_pochhammer_rational_prec_round_val_ref(x, &y, 20, Nearest);
    /// assert_eq!(z.to_string(), "-3.4105148");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn generalized_pochhammer_rational_prec_round_val_ref(
        x: Rational,
        y: &Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        generalized_pochhammer_rational_prec_round_helper(&x, y, prec, rm)
    }

    /// Computes the generalized Pochhammer symbol $(x)_y$ of two [`Rational`]s, rounding the result
    /// to the specified precision and with the specified rounding mode, and returning the result as
    /// a [`Float`]. The first [`Rational`] is taken by reference and the second by value. An
    /// [`Ordering`] is also returned, indicating whether the rounded value is less than, equal to,
    /// or greater than the exact value. Although `NaN`s are not comparable to any [`Float`],
    /// whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = (x)_y+\varepsilon.
    /// $$
    /// - If $(x)_y$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_y$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |(x)_y|\rfloor-p+1}$.
    /// - If $(x)_y$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |(x)_y|\rfloor-p}$.
    ///
    /// See [`Float::generalized_pochhammer_rational_prec_round`] for the definition of the
    /// generalized Pochhammer symbol, the special cases, and overflow and underflow.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`Float::generalized_pochhammer_rational_prec_ref_val`] instead.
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
    /// let (z, o) =
    ///     Float::generalized_pochhammer_rational_prec_round_ref_val(&x, y.clone(), 5, Floor);
    /// assert_eq!(z.to_string(), "-3.50");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) =
    ///     Float::generalized_pochhammer_rational_prec_round_ref_val(&x, y.clone(), 20, Ceiling);
    /// assert_eq!(z.to_string(), "-3.4105110");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = Float::generalized_pochhammer_rational_prec_round_ref_val(&x, y, 20, Nearest);
    /// assert_eq!(z.to_string(), "-3.4105148");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn generalized_pochhammer_rational_prec_round_ref_val(
        x: &Rational,
        y: Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        generalized_pochhammer_rational_prec_round_helper(x, &y, prec, rm)
    }

    /// Computes the generalized Pochhammer symbol $(x)_y$ of two [`Rational`]s, rounding the result
    /// to the specified precision and with the specified rounding mode, and returning the result as
    /// a [`Float`]. Both [`Rational`]s are taken by reference. An [`Ordering`] is also returned,
    /// indicating whether the rounded value is less than, equal to, or greater than the exact
    /// value. Although `NaN`s are not comparable to any [`Float`], whenever this function returns a
    /// `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = (x)_y+\varepsilon.
    /// $$
    /// - If $(x)_y$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_y$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |(x)_y|\rfloor-p+1}$.
    /// - If $(x)_y$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |(x)_y|\rfloor-p}$.
    ///
    /// See [`Float::generalized_pochhammer_rational_prec_round`] for the definition of the
    /// generalized Pochhammer symbol, the special cases, and overflow and underflow.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`Float::generalized_pochhammer_rational_prec_ref_ref`] instead.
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
    /// let (z, o) = Float::generalized_pochhammer_rational_prec_round_ref_ref(&x, &y, 5, Floor);
    /// assert_eq!(z.to_string(), "-3.50");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = Float::generalized_pochhammer_rational_prec_round_ref_ref(&x, &y, 20, Ceiling);
    /// assert_eq!(z.to_string(), "-3.4105110");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = Float::generalized_pochhammer_rational_prec_round_ref_ref(&x, &y, 20, Nearest);
    /// assert_eq!(z.to_string(), "-3.4105148");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn generalized_pochhammer_rational_prec_round_ref_ref(
        x: &Rational,
        y: &Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        generalized_pochhammer_rational_prec_round_helper(x, y, prec, rm)
    }

    /// Computes the generalized Pochhammer symbol $(x)_y$ of two [`Rational`]s, rounding the result
    /// to the nearest value of the specified precision, and returning the result as a [`Float`].
    /// Both [`Rational`]s are taken by value. An [`Ordering`] is also returned, indicating whether
    /// the rounded value is less than, equal to, or greater than the exact value. Although `NaN`s
    /// are not comparable to any [`Float`], whenever this function returns a `NaN` it also returns
    /// `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p) = (x)_y+\varepsilon.
    /// $$
    /// - If $(x)_y$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_y$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |(x)_y|\rfloor-p}$.
    ///
    /// See [`Float::generalized_pochhammer_rational_prec_round`] for the definition of the
    /// generalized Pochhammer symbol, the special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::generalized_pochhammer_rational_prec_round`] instead.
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
    /// let (z, o) = Float::generalized_pochhammer_rational_prec(x.clone(), y.clone(), 5);
    /// assert_eq!(z.to_string(), "-3.38");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = Float::generalized_pochhammer_rational_prec(x, y, 20);
    /// assert_eq!(z.to_string(), "-3.4105148");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn generalized_pochhammer_rational_prec(
        x: Rational,
        y: Rational,
        prec: u64,
    ) -> (Self, Ordering) {
        generalized_pochhammer_rational_prec_round_helper(&x, &y, prec, Nearest)
    }

    /// Computes the generalized Pochhammer symbol $(x)_y$ of two [`Rational`]s, rounding the result
    /// to the nearest value of the specified precision, and returning the result as a [`Float`].
    /// The first [`Rational`] is taken by value and the second by reference. An [`Ordering`] is
    /// also returned, indicating whether the rounded value is less than, equal to, or greater than
    /// the exact value. Although `NaN`s are not comparable to any [`Float`], whenever this function
    /// returns a `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p) = (x)_y+\varepsilon.
    /// $$
    /// - If $(x)_y$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_y$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |(x)_y|\rfloor-p}$.
    ///
    /// See [`Float::generalized_pochhammer_rational_prec_round`] for the definition of the
    /// generalized Pochhammer symbol, the special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::generalized_pochhammer_rational_prec_round_val_ref`] instead.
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
    /// let (z, o) = Float::generalized_pochhammer_rational_prec_val_ref(x.clone(), &y, 5);
    /// assert_eq!(z.to_string(), "-3.38");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = Float::generalized_pochhammer_rational_prec_val_ref(x, &y, 20);
    /// assert_eq!(z.to_string(), "-3.4105148");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn generalized_pochhammer_rational_prec_val_ref(
        x: Rational,
        y: &Rational,
        prec: u64,
    ) -> (Self, Ordering) {
        generalized_pochhammer_rational_prec_round_helper(&x, y, prec, Nearest)
    }

    /// Computes the generalized Pochhammer symbol $(x)_y$ of two [`Rational`]s, rounding the result
    /// to the nearest value of the specified precision, and returning the result as a [`Float`].
    /// The first [`Rational`] is taken by reference and the second by value. An [`Ordering`] is
    /// also returned, indicating whether the rounded value is less than, equal to, or greater than
    /// the exact value. Although `NaN`s are not comparable to any [`Float`], whenever this function
    /// returns a `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p) = (x)_y+\varepsilon.
    /// $$
    /// - If $(x)_y$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_y$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |(x)_y|\rfloor-p}$.
    ///
    /// See [`Float::generalized_pochhammer_rational_prec_round`] for the definition of the
    /// generalized Pochhammer symbol, the special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::generalized_pochhammer_rational_prec_round_ref_val`] instead.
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
    /// let (z, o) = Float::generalized_pochhammer_rational_prec_ref_val(&x, y.clone(), 5);
    /// assert_eq!(z.to_string(), "-3.38");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = Float::generalized_pochhammer_rational_prec_ref_val(&x, y, 20);
    /// assert_eq!(z.to_string(), "-3.4105148");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn generalized_pochhammer_rational_prec_ref_val(
        x: &Rational,
        y: Rational,
        prec: u64,
    ) -> (Self, Ordering) {
        generalized_pochhammer_rational_prec_round_helper(x, &y, prec, Nearest)
    }

    /// Computes the generalized Pochhammer symbol $(x)_y$ of two [`Rational`]s, rounding the result
    /// to the nearest value of the specified precision, and returning the result as a [`Float`].
    /// Both [`Rational`]s are taken by reference. An [`Ordering`] is also returned, indicating
    /// whether the rounded value is less than, equal to, or greater than the exact value. Although
    /// `NaN`s are not comparable to any [`Float`], whenever this function returns a `NaN` it also
    /// returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p) = (x)_y+\varepsilon.
    /// $$
    /// - If $(x)_y$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_y$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |(x)_y|\rfloor-p}$.
    ///
    /// See [`Float::generalized_pochhammer_rational_prec_round`] for the definition of the
    /// generalized Pochhammer symbol, the special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::generalized_pochhammer_rational_prec_round_ref_ref`] instead.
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
    /// let (z, o) = Float::generalized_pochhammer_rational_prec_ref_ref(&x, &y, 5);
    /// assert_eq!(z.to_string(), "-3.38");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = Float::generalized_pochhammer_rational_prec_ref_ref(&x, &y, 20);
    /// assert_eq!(z.to_string(), "-3.4105148");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn generalized_pochhammer_rational_prec_ref_ref(
        x: &Rational,
        y: &Rational,
        prec: u64,
    ) -> (Self, Ordering) {
        generalized_pochhammer_rational_prec_round_helper(x, y, prec, Nearest)
    }
}

impl GeneralizedPochhammer<Self> for Float {
    type Output = Self;

    /// Computes the generalized Pochhammer symbol $(x)_y$ of two [`Float`]s. Both [`Float`]s are
    /// taken by value.
    ///
    /// If the exact value is equidistant from two values with the output precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y) = (x)_y+\varepsilon.
    /// $$
    /// - If $(x)_y$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_y$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |(x)_y|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the maximum of the precisions of the
    /// inputs.
    ///
    /// See [`Float::generalized_pochhammer_prec_round`] for the definition of the generalized
    /// Pochhammer symbol, the special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::generalized_pochhammer_round`] instead. If you want to specify the output
    /// precision, consider using [`Float::generalized_pochhammer_prec`]. If you want both of these
    /// things, consider using [`Float::generalized_pochhammer_prec_round`].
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
    /// use malachite_base::num::gamma::traits::GeneralizedPochhammer;
    /// use malachite_float::Float;
    ///
    /// let x = Float::from_str("0.75").unwrap();
    /// let y = Float::from_str("-2.3").unwrap();
    /// assert_eq!(x.generalized_pochhammer(y).to_string(), "1.875");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    fn generalized_pochhammer(self, other: Self) -> Self {
        let prec = max(self.significant_bits(), other.significant_bits());
        generalized_pochhammer_prec_round_helper(&self, &other, prec, Nearest).0
    }
}

impl GeneralizedPochhammer<&Self> for Float {
    type Output = Self;

    /// Computes the generalized Pochhammer symbol $(x)_y$ of two [`Float`]s. The first [`Float`] is
    /// taken by value and the second by reference.
    ///
    /// If the exact value is equidistant from two values with the output precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y) = (x)_y+\varepsilon.
    /// $$
    /// - If $(x)_y$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_y$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |(x)_y|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the maximum of the precisions of the
    /// inputs.
    ///
    /// See [`Float::generalized_pochhammer_prec_round`] for the definition of the generalized
    /// Pochhammer symbol, the special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::generalized_pochhammer_round_val_ref`] instead. If you want to specify the output
    /// precision, consider using [`Float::generalized_pochhammer_prec_val_ref`]. If you want both
    /// of these things, consider using [`Float::generalized_pochhammer_prec_round_val_ref`].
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
    /// use malachite_base::num::gamma::traits::GeneralizedPochhammer;
    /// use malachite_float::Float;
    ///
    /// let x = Float::from_str("0.75").unwrap();
    /// let y = Float::from_str("-2.3").unwrap();
    /// assert_eq!(x.generalized_pochhammer(&y).to_string(), "1.875");
    /// ```
    #[inline]
    fn generalized_pochhammer(self, other: &Self) -> Self {
        let prec = max(self.significant_bits(), other.significant_bits());
        generalized_pochhammer_prec_round_helper(&self, other, prec, Nearest).0
    }
}

impl GeneralizedPochhammer<Float> for &Float {
    type Output = Float;

    /// Computes the generalized Pochhammer symbol $(x)_y$ of two [`Float`]s. The first [`Float`] is
    /// taken by reference and the second by value.
    ///
    /// If the exact value is equidistant from two values with the output precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y) = (x)_y+\varepsilon.
    /// $$
    /// - If $(x)_y$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_y$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |(x)_y|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the maximum of the precisions of the
    /// inputs.
    ///
    /// See [`Float::generalized_pochhammer_prec_round`] for the definition of the generalized
    /// Pochhammer symbol, the special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::generalized_pochhammer_round_ref_val`] instead. If you want to specify the output
    /// precision, consider using [`Float::generalized_pochhammer_prec_ref_val`]. If you want both
    /// of these things, consider using [`Float::generalized_pochhammer_prec_round_ref_val`].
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
    /// use malachite_base::num::gamma::traits::GeneralizedPochhammer;
    /// use malachite_float::Float;
    ///
    /// let x = Float::from_str("0.75").unwrap();
    /// let y = Float::from_str("-2.3").unwrap();
    /// assert_eq!((&x).generalized_pochhammer(y).to_string(), "1.875");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    fn generalized_pochhammer(self, other: Float) -> Float {
        let prec = max(self.significant_bits(), other.significant_bits());
        generalized_pochhammer_prec_round_helper(self, &other, prec, Nearest).0
    }
}

impl GeneralizedPochhammer<&Float> for &Float {
    type Output = Float;

    /// Computes the generalized Pochhammer symbol $(x)_y$ of two [`Float`]s. Both [`Float`]s are
    /// taken by reference.
    ///
    /// If the exact value is equidistant from two values with the output precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y) = (x)_y+\varepsilon.
    /// $$
    /// - If $(x)_y$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_y$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |(x)_y|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the maximum of the precisions of the
    /// inputs.
    ///
    /// See [`Float::generalized_pochhammer_prec_round`] for the definition of the generalized
    /// Pochhammer symbol, the special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::generalized_pochhammer_round_ref_ref`] instead. If you want to specify the output
    /// precision, consider using [`Float::generalized_pochhammer_prec_ref_ref`]. If you want both
    /// of these things, consider using [`Float::generalized_pochhammer_prec_round_ref_ref`].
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
    /// use malachite_base::num::gamma::traits::GeneralizedPochhammer;
    /// use malachite_float::Float;
    ///
    /// let x = Float::from_str("0.75").unwrap();
    /// let y = Float::from_str("-2.3").unwrap();
    /// assert_eq!((&x).generalized_pochhammer(&y).to_string(), "1.875");
    /// ```
    #[inline]
    fn generalized_pochhammer(self, other: &Float) -> Float {
        let prec = max(self.significant_bits(), other.significant_bits());
        generalized_pochhammer_prec_round_helper(self, other, prec, Nearest).0
    }
}

impl GeneralizedPochhammerAssign<Self> for Float {
    /// Replaces a [`Float`] with the generalized Pochhammer symbol $(x)_y$ of it and another
    /// [`Float`]. The [`Float`] on the right-hand side is taken by value.
    ///
    /// If the exact value is equidistant from two values with the output precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets (x)_y+\varepsilon.
    /// $$
    /// - If $(x)_y$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_y$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |(x)_y|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the maximum of the precisions of the
    /// inputs.
    ///
    /// See [`Float::generalized_pochhammer_prec_round`] for the definition of the generalized
    /// Pochhammer symbol, the special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::generalized_pochhammer_round_assign`] instead. If you want to specify the output
    /// precision, consider using [`Float::generalized_pochhammer_prec_assign`]. If you want both of
    /// these things, consider using [`Float::generalized_pochhammer_prec_round_assign`].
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
    /// use malachite_base::num::gamma::traits::GeneralizedPochhammerAssign;
    /// use malachite_float::Float;
    ///
    /// let y = Float::from_str("-2.3").unwrap();
    /// let mut x = Float::from_str("0.75").unwrap();
    /// x.generalized_pochhammer_assign(y);
    /// assert_eq!(x.to_string(), "1.875");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    fn generalized_pochhammer_assign(&mut self, other: Self) {
        let prec = max(self.significant_bits(), other.significant_bits());
        *self = generalized_pochhammer_prec_round_helper(self, &other, prec, Nearest).0;
    }
}

impl GeneralizedPochhammerAssign<&Self> for Float {
    /// Replaces a [`Float`] with the generalized Pochhammer symbol $(x)_y$ of it and another
    /// [`Float`]. The [`Float`] on the right-hand side is taken by reference.
    ///
    /// If the exact value is equidistant from two values with the output precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets (x)_y+\varepsilon.
    /// $$
    /// - If $(x)_y$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_y$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |(x)_y|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the maximum of the precisions of the
    /// inputs.
    ///
    /// See [`Float::generalized_pochhammer_prec_round`] for the definition of the generalized
    /// Pochhammer symbol, the special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::generalized_pochhammer_round_assign_ref`] instead. If you want to specify the
    /// output precision, consider using [`Float::generalized_pochhammer_prec_assign_ref`]. If you
    /// want both of these things, consider using
    /// [`Float::generalized_pochhammer_prec_round_assign_ref`].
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
    /// use malachite_base::num::gamma::traits::GeneralizedPochhammerAssign;
    /// use malachite_float::Float;
    ///
    /// let y = Float::from_str("-2.3").unwrap();
    /// let mut x = Float::from_str("0.75").unwrap();
    /// x.generalized_pochhammer_assign(&y);
    /// assert_eq!(x.to_string(), "1.875");
    /// ```
    #[inline]
    fn generalized_pochhammer_assign(&mut self, other: &Self) {
        let prec = max(self.significant_bits(), other.significant_bits());
        *self = generalized_pochhammer_prec_round_helper(self, other, prec, Nearest).0;
    }
}

/// Computes the generalized Pochhammer symbol $(x)_y$ of two primitive floats.
///
/// $$
/// f(x,y) = (x)_y+\varepsilon.
/// $$
/// - If $(x)_y$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
/// - If $(x)_y$ is finite and nonzero, then $|\varepsilon| < 2^{\lfloor\log_2 |(x)_y|\rfloor-p}$.
///
/// Here $p$ is the precision of the output (typically 24 if `T` is a [`f32`] and 53 if `T` is a
/// [`f64`], but less if the output is subnormal).
///
/// See [`Float::generalized_pochhammer_prec_round`] for the definition of the generalized
/// Pochhammer symbol.
///
/// Special cases:
/// - $f(\text{NaN},x)=f(x,\text{NaN})=f(\pm\infty,x)=f(x,\pm\infty)=\text{NaN}$
/// - $f(x,0)=1.0$ if $x$ is finite
/// - $f(\pm0.0,y)=\pm0.0$ if $y$ is positive, or if $y$ is not an integer and $\Gamma(y)>0$; and
///   $\mp0.0$ if $y$ is not an integer and $\Gamma(y)<0$
/// - $f(x,y)=0.0$ if $x$ is a negative integer, and $y$ is not an integer or $y>-x$
/// - $f(x,y)=\text{NaN}$ if $x+y$ is a nonpositive integer, but $x$ is not
///
/// This function may overflow or underflow.
///
/// # Worst-case complexity
/// Constant time and additional memory.
///
/// # Examples
/// ```
/// use malachite_base::num::float::NiceFloat;
/// use malachite_float::float::gamma::generalized_pochhammer::*;
///
/// assert_eq!(
///     NiceFloat(primitive_float_generalized_pochhammer(0.75f32, -2.3)),
///     NiceFloat(1.8839831)
/// );
/// assert_eq!(
///     NiceFloat(primitive_float_generalized_pochhammer(0.75f64, -2.3)),
///     NiceFloat(1.8839831339733115)
/// );
/// ```
#[allow(clippy::type_repetition_in_bounds)]
#[inline]
pub fn primitive_float_generalized_pochhammer<T: PrimitiveFloat>(x: T, y: T) -> T
where
    Float: From<T> + PartialOrd<T>,
    for<'a> T: ExactFrom<&'a Float> + RoundingFrom<&'a Float>,
{
    emulate_float_float_to_float_fn(Float::generalized_pochhammer_prec, x, y)
}

/// Computes the generalized Pochhammer symbol $(x)_y$ of two [`Rational`]s, returning the result as
/// a primitive float.
///
/// $$
/// f(x,y) = (x)_y+\varepsilon.
/// $$
/// - If $(x)_y$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
/// - If $(x)_y$ is finite and nonzero, then $|\varepsilon| < 2^{\lfloor\log_2 |(x)_y|\rfloor-p}$.
///
/// Here $p$ is the precision of the output (typically 24 if `T` is a [`f32`] and 53 if `T` is a
/// [`f64`], but less if the output is subnormal).
///
/// See [`Float::generalized_pochhammer_prec_round`] for the definition of the generalized
/// Pochhammer symbol.
///
/// Special cases:
/// - $f(x,0)=1.0$
/// - $f(x,y)=0.0$ if $x$ is a nonpositive integer, and $y$ is not an integer or $y>-x$
/// - $f(x,y)=\text{NaN}$ if $x+y$ is a nonpositive integer, but $x$ is not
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
/// use malachite_float::float::gamma::generalized_pochhammer::*;
/// use malachite_q::Rational;
///
/// let x = Rational::from_signeds(2, 3);
/// let y = Rational::from_signeds(-7, 5);
/// assert_eq!(
///     NiceFloat(primitive_float_generalized_pochhammer_rational::<f32>(
///         &x, &y
///     )),
///     NiceFloat(-3.410514)
/// );
/// assert_eq!(
///     NiceFloat(primitive_float_generalized_pochhammer_rational::<f64>(
///         &x, &y
///     )),
///     NiceFloat(-3.410514107433883)
/// );
/// ```
#[allow(clippy::type_repetition_in_bounds)]
#[inline]
pub fn primitive_float_generalized_pochhammer_rational<T: PrimitiveFloat>(
    x: &Rational,
    y: &Rational,
) -> T
where
    Float: PartialOrd<T>,
    for<'a> T: ExactFrom<&'a Float> + RoundingFrom<&'a Float>,
{
    emulate_rational_rational_to_float_fn(Float::generalized_pochhammer_rational_prec_ref_ref, x, y)
}
