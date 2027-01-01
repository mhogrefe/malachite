// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::complex_big_exponent_float::exponential::power_of_2_of_complex_big_exponent_float::*;
use crate::complex_big_exponent_float::exponential::power_of_2_x_minus_1::PowerAndDifference;
use crate::complex_big_exponent_float::rounding::{beside, refine_absolute, working_prec};
use core::cmp::Ordering::{self, *};
use malachite_base::num::arithmetic::traits::Pow;
use malachite_base::num::basic::traits::{Infinity, NegativeOne, One, Zero};
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::integer::Integer;
use malachite_nz::natural::Natural;
use malachite_q::Rational;

// B^a - 1 for a nonzero rational a, not yet rounded: rounding the result to `prec` bits, with any
// rounding mode, gives the same value and `Ordering` as rounding the exact number. B is not a
// perfect power or a power of 2.
//
// `power` and `a` round B^a and a to the nearest numbers with a given precision, and `integer` is
// a, if a is an integer. If a <= -`prec` - 2, `is_very_negative` is true.
//
// If a is not an integer, B^a is irrational, since B is not a perfect power. If a is a negative
// integer, B^a isn't dyadic. If a is a positive integer greater than `prec` + 66, B^a - 1 has more
// than `prec` + 1 bits (see `beside_integer_power`). So the loop ends.
fn unrounded<C: Fn(u64) -> BigExponentFloat, D: Fn(u64) -> BigExponentFloat>(
    base: PowerBase,
    power: C,
    a: D,
    integer: Option<Integer>,
    is_very_negative: bool,
    prec: u64,
) -> BigExponentFloat {
    if is_very_negative {
        // 0 < B^a < 2^(-`prec` - 2)
        return beside(BigExponentFloat::NEGATIVE_ONE, true, prec);
    }
    if let (PowerBase::Unsigned(b), Some(n)) = (base, integer)
        && let Ok(n) = u64::try_from(&n)
        && n <= prec + 66
    {
        return BigExponentFloat::from(Natural::from(b).pow(n) - Natural::ONE);
    }
    let approximate = |w| {
        // The relative error of t is less than 2^(1 - w).
        let t = a(w).mul_prec(base.ln(w), w).0;
        if *t.get_exponent().unwrap() <= 0u32 {
            // Since |t| < 1, the relative error of e^t - 1 is less than twice that of t, plus 2^-w.
            let q = t.exp_x_minus_1_prec(w).0;
            let error_exponent = q.get_exponent().unwrap()
                + const { Integer::const_from_unsigned(3) }
                - Integer::from(w);
            (q, error_exponent)
        } else {
            let r = PowerAndDifference::from_power(power(w), w);
            (r.difference, r.error_exponent.unwrap())
        }
    };
    let w = working_prec(prec);
    refine_absolute(approximate(w), prec, w, approximate)
}

// `unrounded` for any base greater than 1, and a finite a.
pub(crate) fn unrounded_unsigned_power_x_minus_1(
    base: PowerBase,
    a: &BigExponentFloat,
    prec: u64,
) -> BigExponentFloat {
    if let Some((root, k)) = base.root() {
        return unrounded_unsigned_power_x_minus_1(root, &(a * BigExponentFloat::from(k)), prec);
    }
    if *a == 0u32 {
        return BigExponentFloat::ZERO;
    }
    if !matches!(base, PowerBase::Unsigned(_)) {
        return unrounded_from_rounded(
            |prec, rm| base.power_x_minus_1_prec_round(a, prec, rm),
            prec,
        );
    }
    unrounded(
        base,
        |w| base.power_prec_round(a, w, Nearest).0,
        |w| a.round_to_prec_ref(w).0,
        Integer::try_from(a).ok(),
        *a <= -Integer::from(prec + 2),
        prec,
    )
}

// `unrounded` for any base greater than 1, and any `Rational` a.
pub(crate) fn unrounded_unsigned_power_x_minus_1_rational(
    base: PowerBase,
    a: &Rational,
    prec: u64,
) -> BigExponentFloat {
    if let Some((root, k)) = base.root() {
        return unrounded_unsigned_power_x_minus_1_rational(root, &(a * Rational::from(k)), prec);
    }
    if *a == 0u32 {
        return BigExponentFloat::ZERO;
    }
    if !matches!(base, PowerBase::Unsigned(_)) {
        return unrounded_from_rounded(
            |prec, rm| base.power_x_minus_1_rational_prec_round(a, prec, rm),
            prec,
        );
    }
    unrounded(
        base,
        |w| base.power_rational_prec_round(a, w, Nearest).0,
        |w| BigExponentFloat::from_rational_prec_ref(a, w).0,
        Integer::try_from(a).ok(),
        *a <= -Integer::from(prec + 2),
        prec,
    )
}

// A number that rounds to `prec` bits, with any rounding mode, in the same way as the nonzero
// number that `f` rounds.
fn unrounded_from_rounded<F: Fn(u64, RoundingMode) -> (BigExponentFloat, Ordering)>(
    f: F,
    prec: u64,
) -> BigExponentFloat {
    // If t is inexact, no number with `prec` + 1 bits is strictly between it and the next number
    // with `prec` + 2 bits, and the exact number is.
    let (t, o) = f(prec + 2, Down);
    if o == Ordering::Equal {
        return t;
    }
    let greater = t > 0u32;
    beside(t, greater, prec)
}

pub(crate) fn unsigned_power_x_minus_1_prec_round(
    base: PowerBase,
    a: &BigExponentFloat,
    prec: u64,
    rm: RoundingMode,
) -> (BigExponentFloat, Ordering) {
    unrounded_unsigned_power_x_minus_1(base, a, prec).round_to_prec_round(prec, rm)
}

pub(crate) fn unsigned_power_x_minus_1_rational_prec_round(
    base: PowerBase,
    a: &Rational,
    prec: u64,
    rm: RoundingMode,
) -> (BigExponentFloat, Ordering) {
    unrounded_unsigned_power_x_minus_1_rational(base, a, prec).round_to_prec_round(prec, rm)
}

// 0^x - 1 or 1^x - 1, given 0^x or 1^x, which is 0, 1, infinite, or NaN.
fn trivial_power_x_minus_1(power: BigExponentFloat) -> (BigExponentFloat, Ordering) {
    let y = if power == 0u32 {
        BigExponentFloat::NEGATIVE_ONE
    } else if power == 1u32 {
        BigExponentFloat::ZERO
    } else {
        power
    };
    (y, Equal)
}

fn unsigned_pow_x_minus_1_helper(
    base: u64,
    x: &BigExponentFloat,
    prec: u64,
    rm: RoundingMode,
) -> (BigExponentFloat, Ordering) {
    assert_ne!(prec, 0);
    if base < 2 {
        trivial_power_x_minus_1(BigExponentFloat::unsigned_pow_prec_ref(base, x, 1).0)
    } else if x.is_finite() {
        PowerBase::from_unsigned(base).power_x_minus_1_prec_round(x, prec, rm)
    } else if *x == BigExponentFloat::INFINITY || x.is_nan() {
        (x.clone(), Equal)
    } else {
        (BigExponentFloat::NEGATIVE_ONE, Equal)
    }
}

fn unsigned_pow_x_minus_1_rational_helper(
    base: u64,
    x: &Rational,
    prec: u64,
    rm: RoundingMode,
) -> (BigExponentFloat, Ordering) {
    assert_ne!(prec, 0);
    if base < 2 {
        trivial_power_x_minus_1(BigExponentFloat::unsigned_pow_rational_prec_ref(base, x, 1).0)
    } else {
        PowerBase::from_unsigned(base).power_x_minus_1_rational_prec_round(x, prec, rm)
    }
}

impl BigExponentFloat {
    /// Computes $u^x-1$, where $u$ is a [`u64`] and $x$ is a [`BigExponentFloat`], rounding the
    /// result to the specified precision and with the specified rounding mode. The
    /// [`BigExponentFloat`] is taken by value. An [`Ordering`] is also returned, indicating whether
    /// the rounded value is less than, equal to, or greater than the exact value. Although `NaN`s
    /// are not comparable to any [`BigExponentFloat`], whenever this function returns a `NaN` it
    /// also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(u,x,p,m) = u^x-1+\varepsilon.
    /// $$
    /// - If $u^x-1$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $u^x-1$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |u^x-1|\rfloor-p+1}$.
    /// - If $u^x-1$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |u^x-1|\rfloor-p}$.
    ///
    /// The result is accurate even if $x$ is close to 0, in which case computing $u^x$ and then
    /// subtracting 1 would lose precision.
    ///
    /// Special cases:
    /// - $f(u,0,p,m)=0$ for any $u$
    /// - $f(1,x,p,m)=0$ for any $x$, even `NaN`
    /// - $f(u,\text{NaN},p,m)=\text{NaN}$ if $u \neq 1$
    /// - $f(u,\infty,p,m)=\infty$ if $u>1$, and $-1$ if $u=0$
    /// - $f(u,-\infty,p,m)=-1$ if $u>1$, and $\infty$ if $u=0$
    /// - $f(0,x,p,m)=-1$ if $x>0$, $\infty$ if $x<0$ and $x$ is not an odd integer, and
    ///   $\text{NaN}$ if $x$ is a negative odd integer
    ///
    /// Unlike [its `Float` counterpart](crate::Float::unsigned_pow_x_minus_1_prec_round), this
    /// function never overflows or underflows.
    ///
    /// A [`BigExponentFloat`] has no negative zero, so for a negative odd integer $x$, $0^x$, whose
    /// one-sided limits are $\infty$ and $-\infty$, is `NaN`, as $1/0$ is, where the `Float`
    /// function gives an infinity.
    ///
    /// Warning: if $u>1$, a positive argument with exponent $e > 0$ makes $u^x$ be computed from
    /// $\log_2 u$ with about $e$ more bits of precision. The time and memory needed therefore grow
    /// with the exponent, without any limit: an argument near $2^{2^{40}}$ needs about $2^{40}$
    /// bits, or 128 GiB, of $\log_2 u$.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::unsigned_pow_x_minus_1_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^{3/2} \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec, x.significant_bits())`,
    /// plus the exponent of `x` if it is positive.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with `prec` bits.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::BigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = BigExponentFloat::from_str("0.33333333").unwrap();
    /// let (y, o) = BigExponentFloat::unsigned_pow_x_minus_1_prec_round(3, x.clone(), 5, Floor);
    /// assert_eq!(y.to_string(), "0.44");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = BigExponentFloat::unsigned_pow_x_minus_1_prec_round(3, x.clone(), 20, Ceiling);
    /// assert_eq!(y.to_string(), "0.44224977");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = BigExponentFloat::unsigned_pow_x_minus_1_prec_round(3, x, 20, Nearest);
    /// assert_eq!(y.to_string(), "0.44224977");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn unsigned_pow_x_minus_1_prec_round(
        base: u64,
        x: Self,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        unsigned_pow_x_minus_1_helper(base, &x, prec, rm)
    }

    /// Computes $u^x-1$, where $u$ is a [`u64`] and $x$ is a [`BigExponentFloat`], rounding the
    /// result to the specified precision and with the specified rounding mode. The
    /// [`BigExponentFloat`] is taken by reference. An [`Ordering`] is also returned, indicating
    /// whether the rounded value is less than, equal to, or greater than the exact value. Although
    /// `NaN`s are not comparable to any [`BigExponentFloat`], whenever this function returns a
    /// `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(u,x,p,m) = u^x-1+\varepsilon.
    /// $$
    /// - If $u^x-1$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $u^x-1$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |u^x-1|\rfloor-p+1}$.
    /// - If $u^x-1$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |u^x-1|\rfloor-p}$.
    ///
    /// See the [`BigExponentFloat::unsigned_pow_x_minus_1_prec_round`] documentation for
    /// information on special cases, and on the time and memory needed for a large argument.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^{3/2} \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec, x.significant_bits())`,
    /// plus the exponent of `x` if it is positive.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with `prec` bits.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::BigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = BigExponentFloat::from_str("0.33333333").unwrap();
    /// let (y, o) = BigExponentFloat::unsigned_pow_x_minus_1_prec_round_ref(3, &x, 5, Floor);
    /// assert_eq!(y.to_string(), "0.44");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = BigExponentFloat::unsigned_pow_x_minus_1_prec_round_ref(3, &x, 20, Ceiling);
    /// assert_eq!(y.to_string(), "0.44224977");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = BigExponentFloat::unsigned_pow_x_minus_1_prec_round_ref(3, &x, 20, Nearest);
    /// assert_eq!(y.to_string(), "0.44224977");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn unsigned_pow_x_minus_1_prec_round_ref(
        base: u64,
        x: &Self,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        unsigned_pow_x_minus_1_helper(base, x, prec, rm)
    }

    /// Computes $u^x-1$, where $u$ is a [`u64`] and $x$ is a [`BigExponentFloat`], rounding the
    /// result to the nearest value of the specified precision. The [`BigExponentFloat`] is taken by
    /// value. An [`Ordering`] is also returned, indicating whether the rounded value is less than,
    /// equal to, or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`BigExponentFloat`], whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// $$
    /// f(u,x,p) = u^x-1+\varepsilon.
    /// $$
    /// - If $u^x-1$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $u^x-1$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |u^x-1|\rfloor-p}$.
    ///
    /// See the [`BigExponentFloat::unsigned_pow_x_minus_1_prec_round`] documentation for
    /// information on special cases, and on the time and memory needed for a large argument.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::unsigned_pow_x_minus_1_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^{3/2} \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec, x.significant_bits())`,
    /// plus the exponent of `x` if it is positive.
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
    /// let x = BigExponentFloat::from_str("0.33333333").unwrap();
    /// let (y, o) = BigExponentFloat::unsigned_pow_x_minus_1_prec(3, x.clone(), 5);
    /// assert_eq!(y.to_string(), "0.44");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = BigExponentFloat::unsigned_pow_x_minus_1_prec(3, x, 20);
    /// assert_eq!(y.to_string(), "0.44224977");
    /// assert_eq!(o, Greater);
    ///
    /// let x = BigExponentFloat::from_str("1.00000000e-30").unwrap();
    /// let (y, o) = BigExponentFloat::unsigned_pow_x_minus_1_prec(3, x, 20);
    /// assert_eq!(y.to_string(), "1.0986121e-30");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn unsigned_pow_x_minus_1_prec(base: u64, x: Self, prec: u64) -> (Self, Ordering) {
        unsigned_pow_x_minus_1_helper(base, &x, prec, Nearest)
    }

    /// Computes $u^x-1$, where $u$ is a [`u64`] and $x$ is a [`BigExponentFloat`], rounding the
    /// result to the nearest value of the specified precision. The [`BigExponentFloat`] is taken by
    /// reference. An [`Ordering`] is also returned, indicating whether the rounded value is less
    /// than, equal to, or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`BigExponentFloat`], whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// $$
    /// f(u,x,p) = u^x-1+\varepsilon.
    /// $$
    /// - If $u^x-1$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $u^x-1$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |u^x-1|\rfloor-p}$.
    ///
    /// See the [`BigExponentFloat::unsigned_pow_x_minus_1_prec_round`] documentation for
    /// information on special cases, and on the time and memory needed for a large argument.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::unsigned_pow_x_minus_1_prec_round_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^{3/2} \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec, x.significant_bits())`,
    /// plus the exponent of `x` if it is positive.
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
    /// let x = BigExponentFloat::from_str("0.33333333").unwrap();
    /// let (y, o) = BigExponentFloat::unsigned_pow_x_minus_1_prec_ref(3, &x, 5);
    /// assert_eq!(y.to_string(), "0.44");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = BigExponentFloat::unsigned_pow_x_minus_1_prec_ref(3, &x, 20);
    /// assert_eq!(y.to_string(), "0.44224977");
    /// assert_eq!(o, Greater);
    ///
    /// let x = BigExponentFloat::from_str("1.00000000e-30").unwrap();
    /// let (y, o) = BigExponentFloat::unsigned_pow_x_minus_1_prec_ref(3, &x, 20);
    /// assert_eq!(y.to_string(), "1.0986121e-30");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn unsigned_pow_x_minus_1_prec_ref(base: u64, x: &Self, prec: u64) -> (Self, Ordering) {
        unsigned_pow_x_minus_1_helper(base, x, prec, Nearest)
    }

    /// Computes $u^x-1$, where $u$ is a [`u64`] and $x$ is a [`Rational`], rounding the result to
    /// the specified precision and with the specified rounding mode, and returning the result as a
    /// [`BigExponentFloat`]. The [`Rational`] is taken by value. An [`Ordering`] is also returned,
    /// indicating whether the rounded value is less than, equal to, or greater than the exact
    /// value. Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever this
    /// function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(u,x,p,m) = u^x-1+\varepsilon.
    /// $$
    /// - If $u^x-1$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $u^x-1$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |u^x-1|\rfloor-p+1}$.
    /// - If $u^x-1$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |u^x-1|\rfloor-p}$.
    ///
    /// The result is accurate even if $x$ is close to 0, in which case computing $u^x$ and then
    /// subtracting 1 would lose precision.
    ///
    /// Special cases:
    /// - $f(u,0,p,m)=0$ for any $u$
    /// - $f(1,x,p,m)=0$ for any $x$
    /// - $f(0,x,p,m)=-1$ if $x>0$, $\infty$ if $x<0$ and $x$ is not an odd integer, and
    ///   $\text{NaN}$ if $x$ is a negative odd integer
    ///
    /// Unlike [its `Float` counterpart](crate::Float::unsigned_pow_x_minus_1_rational_prec_round),
    /// this function never overflows or underflows.
    ///
    /// A [`BigExponentFloat`] has no negative zero, so for a negative odd integer $x$, $0^x$, whose
    /// one-sided limits are $\infty$ and $-\infty$, is `NaN`, as $1/0$ is, where the `Float`
    /// function gives an infinity.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::unsigned_pow_x_minus_1_rational_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^{3/2} \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec, x.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with `prec` bits.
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
    /// let (y, o) =
    ///     BigExponentFloat::unsigned_pow_x_minus_1_rational_prec_round(3, x.clone(), 5, Floor);
    /// assert_eq!(y.to_string(), "1.06");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) =
    ///     BigExponentFloat::unsigned_pow_x_minus_1_rational_prec_round(3, x.clone(), 20, Ceiling);
    /// assert_eq!(y.to_string(), "1.0800838");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) =
    ///     BigExponentFloat::unsigned_pow_x_minus_1_rational_prec_round(3, x, 20, Nearest);
    /// assert_eq!(y.to_string(), "1.0800838");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn unsigned_pow_x_minus_1_rational_prec_round(
        base: u64,
        x: Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        unsigned_pow_x_minus_1_rational_helper(base, &x, prec, rm)
    }

    /// Computes $u^x-1$, where $u$ is a [`u64`] and $x$ is a [`Rational`], rounding the result to
    /// the specified precision and with the specified rounding mode, and returning the result as a
    /// [`BigExponentFloat`]. The [`Rational`] is taken by reference. An [`Ordering`] is also
    /// returned, indicating whether the rounded value is less than, equal to, or greater than the
    /// exact value. Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever this
    /// function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(u,x,p,m) = u^x-1+\varepsilon.
    /// $$
    /// - If $u^x-1$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $u^x-1$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |u^x-1|\rfloor-p+1}$.
    /// - If $u^x-1$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |u^x-1|\rfloor-p}$.
    ///
    /// See the [`BigExponentFloat::unsigned_pow_x_minus_1_rational_prec_round`] documentation for
    /// information on special cases.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^{3/2} \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec, x.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with `prec` bits.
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
    /// let (y, o) =
    ///     BigExponentFloat::unsigned_pow_x_minus_1_rational_prec_round_ref(3, &x, 5, Floor);
    /// assert_eq!(y.to_string(), "1.06");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) =
    ///     BigExponentFloat::unsigned_pow_x_minus_1_rational_prec_round_ref(3, &x, 20, Ceiling);
    /// assert_eq!(y.to_string(), "1.0800838");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) =
    ///     BigExponentFloat::unsigned_pow_x_minus_1_rational_prec_round_ref(3, &x, 20, Nearest);
    /// assert_eq!(y.to_string(), "1.0800838");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn unsigned_pow_x_minus_1_rational_prec_round_ref(
        base: u64,
        x: &Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        unsigned_pow_x_minus_1_rational_helper(base, x, prec, rm)
    }

    /// Computes $u^x-1$, where $u$ is a [`u64`] and $x$ is a [`Rational`], rounding the result to
    /// the nearest value of the specified precision, and returning the result as a
    /// [`BigExponentFloat`]. The [`Rational`] is taken by value. An [`Ordering`] is also returned,
    /// indicating whether the rounded value is less than, equal to, or greater than the exact
    /// value. Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever this
    /// function returns a `NaN` it also returns `Equal`.
    ///
    /// $$
    /// f(u,x,p) = u^x-1+\varepsilon.
    /// $$
    /// - If $u^x-1$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $u^x-1$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |u^x-1|\rfloor-p}$.
    ///
    /// See the [`BigExponentFloat::unsigned_pow_x_minus_1_rational_prec_round`] documentation for
    /// information on special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::unsigned_pow_x_minus_1_rational_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^{3/2} \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec, x.significant_bits())`.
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
    /// let (y, o) = BigExponentFloat::unsigned_pow_x_minus_1_rational_prec(3, x.clone(), 5);
    /// assert_eq!(y.to_string(), "1.06");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = BigExponentFloat::unsigned_pow_x_minus_1_rational_prec(3, x, 20);
    /// assert_eq!(y.to_string(), "1.0800838");
    /// assert_eq!(o, Greater);
    ///
    /// let x = Rational::from_str("1/1000000000000").unwrap();
    /// let (y, o) = BigExponentFloat::unsigned_pow_x_minus_1_rational_prec(3, x, 20);
    /// assert_eq!(y.to_string(), "1.0986125e-12");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn unsigned_pow_x_minus_1_rational_prec(
        base: u64,
        x: Rational,
        prec: u64,
    ) -> (Self, Ordering) {
        unsigned_pow_x_minus_1_rational_helper(base, &x, prec, Nearest)
    }

    /// Computes $u^x-1$, where $u$ is a [`u64`] and $x$ is a [`Rational`], rounding the result to
    /// the nearest value of the specified precision, and returning the result as a
    /// [`BigExponentFloat`]. The [`Rational`] is taken by reference. An [`Ordering`] is also
    /// returned, indicating whether the rounded value is less than, equal to, or greater than the
    /// exact value. Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever this
    /// function returns a `NaN` it also returns `Equal`.
    ///
    /// $$
    /// f(u,x,p) = u^x-1+\varepsilon.
    /// $$
    /// - If $u^x-1$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $u^x-1$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |u^x-1|\rfloor-p}$.
    ///
    /// See the [`BigExponentFloat::unsigned_pow_x_minus_1_rational_prec_round`] documentation for
    /// information on special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::unsigned_pow_x_minus_1_rational_prec_round_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^{3/2} \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec, x.significant_bits())`.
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
    /// let (y, o) = BigExponentFloat::unsigned_pow_x_minus_1_rational_prec_ref(3, &x, 5);
    /// assert_eq!(y.to_string(), "1.06");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = BigExponentFloat::unsigned_pow_x_minus_1_rational_prec_ref(3, &x, 20);
    /// assert_eq!(y.to_string(), "1.0800838");
    /// assert_eq!(o, Greater);
    ///
    /// let x = Rational::from_str("1/1000000000000").unwrap();
    /// let (y, o) = BigExponentFloat::unsigned_pow_x_minus_1_rational_prec_ref(3, &x, 20);
    /// assert_eq!(y.to_string(), "1.0986125e-12");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn unsigned_pow_x_minus_1_rational_prec_ref(
        base: u64,
        x: &Rational,
        prec: u64,
    ) -> (Self, Ordering) {
        unsigned_pow_x_minus_1_rational_helper(base, x, prec, Nearest)
    }
}
