// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::exponential::unsigned_pow_x_minus_1::*;
use crate::complex_big_exponent_float::exponential::power_of_2_of_complex_big_exponent_float::*;
use crate::complex_float::exponential::exp::clamped_real_part;
use crate::complex_float::exponential::exp_gaussian_rational::clamped_real_part_rational;
use crate::{Float, emulate_float_to_float_fn, emulate_rational_to_float_fn};
use core::cmp::Ordering::{self, *};
use malachite_base::num::basic::floats::PrimitiveFloat;
use malachite_base::num::basic::traits::{Infinity, Zero};
use malachite_base::num::conversion::traits::{ExactFrom, RoundingFrom};
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_q::Rational;

// B^x - 1, where B > 1.
pub(crate) fn power_x_minus_1_prec_round(
    base: PowerBase,
    x: &Float,
    prec: u64,
    rm: RoundingMode,
) -> (Float, Ordering) {
    match base {
        PowerBase::Two => x.power_of_2_x_minus_1_prec_round_ref(prec, rm),
        PowerBase::Ten => x.power_of_10_x_minus_1_prec_round_ref(prec, rm),
        PowerBase::Unsigned(_) => {
            if x.is_nan() || *x == 0u32 || *x == Float::INFINITY {
                (x.clone(), Equal)
            } else if x.is_infinite() {
                (Float::negative_one_prec(prec), Equal)
            } else {
                // If x is clamped, the result overflows or is next to -1.
                Float::from_big_exponent_float_prec_round(
                    unrounded_unsigned_power_x_minus_1(base, &clamped_real_part(x), prec),
                    prec,
                    rm,
                )
            }
        }
    }
}

// B^x - 1, where B > 1.
pub(crate) fn power_x_minus_1_rational_prec_round(
    base: PowerBase,
    x: &Rational,
    prec: u64,
    rm: RoundingMode,
) -> (Float, Ordering) {
    match base {
        PowerBase::Two => Float::power_of_2_x_minus_1_rational_prec_round_ref(x, prec, rm),
        PowerBase::Ten => Float::power_of_10_x_minus_1_rational_prec_round_ref(x, prec, rm),
        // If x is clamped, the result overflows or is next to -1.
        PowerBase::Unsigned(_) => Float::from_big_exponent_float_prec_round(
            unrounded_unsigned_power_x_minus_1_rational(
                base,
                &clamped_real_part_rational(x.clone()),
                prec,
            ),
            prec,
            rm,
        ),
    }
}

// 0^x - 1 or 1^x - 1, given 0^x or 1^x, which is 0, 1, infinite, or NaN.
fn trivial_power_x_minus_1(power: Float, prec: u64) -> (Float, Ordering) {
    let y = if power == 0u32 {
        Float::negative_one_prec(prec)
    } else if power == 1u32 {
        Float::ZERO
    } else {
        power
    };
    (y, Equal)
}

fn unsigned_pow_x_minus_1_helper(
    base: u64,
    x: &Float,
    prec: u64,
    rm: RoundingMode,
) -> (Float, Ordering) {
    assert_ne!(prec, 0);
    if *x == 0u32 {
        (x.clone(), Equal)
    } else if base < 2 {
        trivial_power_x_minus_1(Float::unsigned_pow_prec_ref(base, x, 1).0, prec)
    } else {
        power_x_minus_1_prec_round(PowerBase::from_unsigned(base), x, prec, rm)
    }
}

fn unsigned_pow_x_minus_1_rational_helper(
    base: u64,
    x: &Rational,
    prec: u64,
    rm: RoundingMode,
) -> (Float, Ordering) {
    assert_ne!(prec, 0);
    if base < 2 {
        trivial_power_x_minus_1(Float::unsigned_pow_rational_prec_ref(base, x, 1).0, prec)
    } else {
        power_x_minus_1_rational_prec_round(PowerBase::from_unsigned(base), x, prec, rm)
    }
}

impl Float {
    /// Computes $u^x-1$, where $u$ is a [`u64`] and $x$ is a [`Float`], rounding the result to the
    /// specified precision and with the specified rounding mode. The [`Float`] is taken by value.
    /// An [`Ordering`] is also returned, indicating whether the rounded value is less than, equal
    /// to, or greater than the exact value. Although `NaN`s are not comparable to any [`Float`],
    /// whenever this function returns a `NaN` it also returns `Equal`.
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
    /// These bounds do not apply when the result overflows or underflows; see below.
    ///
    /// Special cases:
    /// - $f(u,\pm0.0,p,m)=\pm0.0$ for any $u$
    /// - $f(1,x,p,m)=0.0$ for any $x$ other than $-0.0$, even `NaN`
    /// - $f(u,\text{NaN},p,m)=\text{NaN}$ if $u \neq 1$
    /// - $f(u,\infty,p,m)=\infty$ if $u>1$, and $-1$ if $u=0$
    /// - $f(u,-\infty,p,m)=-1$ if $u>1$, and $\infty$ if $u=0$
    /// - $f(0,x,p,m)=-1$ if $x>0$, and $\infty$ if $x<0$
    ///
    /// Overflow and underflow:
    /// - If $f(u,x,p,m)\geq 2^{2^{30}-1}$ and $m$ is `Ceiling`, `Up`, or `Nearest`, $\infty$ is
    ///   returned instead.
    /// - If $f(u,x,p,m)\geq 2^{2^{30}-1}$ and $m$ is `Floor` or `Down`, $(1-(1/2)^p)2^{2^{30}-1}$
    ///   is returned instead.
    /// - If $0<f(u,x,p,m)<2^{-2^{30}}$ and $m$ is `Floor` or `Down`, $0.0$ is returned instead.
    /// - If $0<f(u,x,p,m)<2^{-2^{30}}$ and $m$ is `Ceiling` or `Up`, $2^{-2^{30}}$ is returned
    ///   instead.
    /// - If $0<f(u,x,p,m)\leq2^{-2^{30}-1}$ and $m$ is `Nearest`, $0.0$ is returned instead.
    /// - If $2^{-2^{30}-1}<f(u,x,p,m)<2^{-2^{30}}$ and $m$ is `Nearest`, $2^{-2^{30}}$ is returned
    ///   instead.
    /// - If $-2^{-2^{30}}<f(u,x,p,m)<0$ and $m$ is `Ceiling` or `Down`, $-0.0$ is returned instead.
    /// - If $-2^{-2^{30}}<f(u,x,p,m)<0$ and $m$ is `Floor` or `Up`, $-2^{-2^{30}}$ is returned
    ///   instead.
    /// - If $-2^{-2^{30}-1}\leq f(u,x,p,m)<0$ and $m$ is `Nearest`, $-0.0$ is returned instead.
    /// - If $-2^{-2^{30}}<f(u,x,p,m)<-2^{-2^{30}-1}$ and $m$ is `Nearest`, $-2^{-2^{30}}$ is
    ///   returned instead.
    ///
    /// Underflow is only possible if $u=2$, since $\ln u>1$ if $u>2$.
    ///
    /// If $u>1$, the result never underflows for a large negative $x$: it tends to $-1$ instead.
    ///
    /// If you know you'll be using `Nearest`, consider using [`Float::unsigned_pow_x_minus_1_prec`]
    /// instead.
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
    /// use malachite_float::Float;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Float::from_str("0.33333333").unwrap();
    /// let (y, o) = Float::unsigned_pow_x_minus_1_prec_round(3, x.clone(), 5, Floor);
    /// assert_eq!(y.to_string(), "0.438");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = Float::unsigned_pow_x_minus_1_prec_round(3, x.clone(), 20, Ceiling);
    /// assert_eq!(y.to_string(), "0.44224977");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = Float::unsigned_pow_x_minus_1_prec_round(3, x, 20, Nearest);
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

    /// Computes $u^x-1$, where $u$ is a [`u64`] and $x$ is a [`Float`], rounding the result to the
    /// specified precision and with the specified rounding mode. The [`Float`] is taken by
    /// reference. An [`Ordering`] is also returned, indicating whether the rounded value is less
    /// than, equal to, or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`Float`], whenever this function returns a `NaN` it also returns `Equal`.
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
    /// See the [`Float::unsigned_pow_x_minus_1_prec_round`] documentation for information on
    /// special cases, overflow, and underflow.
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
    /// use malachite_float::Float;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Float::from_str("0.33333333").unwrap();
    /// let (y, o) = Float::unsigned_pow_x_minus_1_prec_round_ref(3, &x, 5, Floor);
    /// assert_eq!(y.to_string(), "0.438");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = Float::unsigned_pow_x_minus_1_prec_round_ref(3, &x, 20, Ceiling);
    /// assert_eq!(y.to_string(), "0.44224977");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = Float::unsigned_pow_x_minus_1_prec_round_ref(3, &x, 20, Nearest);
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

    /// Computes $u^x-1$, where $u$ is a [`u64`] and $x$ is a [`Float`], rounding the result to the
    /// nearest value of the specified precision. The [`Float`] is taken by value. An [`Ordering`]
    /// is also returned, indicating whether the rounded value is less than, equal to, or greater
    /// than the exact value. Although `NaN`s are not comparable to any [`Float`], whenever this
    /// function returns a `NaN` it also returns `Equal`.
    ///
    /// If the result is equidistant from two [`Float`]s with the specified precision, the [`Float`]
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// f(u,x,p) = u^x-1+\varepsilon.
    /// $$
    /// - If $u^x-1$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $u^x-1$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |u^x-1|\rfloor-p}$.
    ///
    /// See the [`Float::unsigned_pow_x_minus_1_prec_round`] documentation for information on
    /// special cases, overflow, and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::unsigned_pow_x_minus_1_prec_round`] instead.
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
    /// use malachite_float::Float;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Float::from_str("0.33333333").unwrap();
    /// let (y, o) = Float::unsigned_pow_x_minus_1_prec(3, x.clone(), 5);
    /// assert_eq!(y.to_string(), "0.438");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = Float::unsigned_pow_x_minus_1_prec(3, x, 20);
    /// assert_eq!(y.to_string(), "0.44224977");
    /// assert_eq!(o, Greater);
    ///
    /// let x = Float::from_str("1.00000000e-30").unwrap();
    /// let (y, o) = Float::unsigned_pow_x_minus_1_prec(3, x, 20);
    /// assert_eq!(y.to_string(), "1.0986121e-30");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn unsigned_pow_x_minus_1_prec(base: u64, x: Self, prec: u64) -> (Self, Ordering) {
        unsigned_pow_x_minus_1_helper(base, &x, prec, Nearest)
    }

    /// Computes $u^x-1$, where $u$ is a [`u64`] and $x$ is a [`Float`], rounding the result to the
    /// nearest value of the specified precision. The [`Float`] is taken by reference. An
    /// [`Ordering`] is also returned, indicating whether the rounded value is less than, equal to,
    /// or greater than the exact value. Although `NaN`s are not comparable to any [`Float`],
    /// whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// If the result is equidistant from two [`Float`]s with the specified precision, the [`Float`]
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// f(u,x,p) = u^x-1+\varepsilon.
    /// $$
    /// - If $u^x-1$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $u^x-1$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |u^x-1|\rfloor-p}$.
    ///
    /// See the [`Float::unsigned_pow_x_minus_1_prec_round`] documentation for information on
    /// special cases, overflow, and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::unsigned_pow_x_minus_1_prec_round_ref`] instead.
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
    /// use malachite_float::Float;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Float::from_str("0.33333333").unwrap();
    /// let (y, o) = Float::unsigned_pow_x_minus_1_prec_ref(3, &x, 5);
    /// assert_eq!(y.to_string(), "0.438");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = Float::unsigned_pow_x_minus_1_prec_ref(3, &x, 20);
    /// assert_eq!(y.to_string(), "0.44224977");
    /// assert_eq!(o, Greater);
    ///
    /// let x = Float::from_str("1.00000000e-30").unwrap();
    /// let (y, o) = Float::unsigned_pow_x_minus_1_prec_ref(3, &x, 20);
    /// assert_eq!(y.to_string(), "1.0986121e-30");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn unsigned_pow_x_minus_1_prec_ref(base: u64, x: &Self, prec: u64) -> (Self, Ordering) {
        unsigned_pow_x_minus_1_helper(base, x, prec, Nearest)
    }

    /// Computes $u^x-1$, where $u$ is a [`u64`] and $x$ is a [`Rational`], rounding the result to
    /// the specified precision and with the specified rounding mode, and returning the result as a
    /// [`Float`]. The [`Rational`] is taken by value. An [`Ordering`] is also returned, indicating
    /// whether the rounded value is less than, equal to, or greater than the exact value.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(u,x,p,m) = u^x-1+\varepsilon.
    /// $$
    /// - If $u^x-1$ is infinite or zero, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $u^x-1$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |u^x-1|\rfloor-p+1}$.
    /// - If $u^x-1$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |u^x-1|\rfloor-p}$.
    ///
    /// The result is accurate even if $x$ is close to 0, in which case computing $u^x$ and then
    /// subtracting 1 would lose precision.
    ///
    /// These bounds do not apply when the result overflows or underflows; see below.
    ///
    /// Special cases:
    /// - $f(u,0,p,m)=0$ for any $u$
    /// - $f(1,x,p,m)=0$ for any $x$
    /// - $f(0,x,p,m)=-1$ if $x>0$, and $\infty$ if $x<0$
    ///
    /// Overflow and underflow:
    /// - If $f(u,x,p,m)\geq 2^{2^{30}-1}$ and $m$ is `Ceiling`, `Up`, or `Nearest`, $\infty$ is
    ///   returned instead.
    /// - If $f(u,x,p,m)\geq 2^{2^{30}-1}$ and $m$ is `Floor` or `Down`, $(1-(1/2)^p)2^{2^{30}-1}$
    ///   is returned instead.
    /// - If $0<f(u,x,p,m)<2^{-2^{30}}$ and $m$ is `Floor` or `Down`, $0.0$ is returned instead.
    /// - If $0<f(u,x,p,m)<2^{-2^{30}}$ and $m$ is `Ceiling` or `Up`, $2^{-2^{30}}$ is returned
    ///   instead.
    /// - If $0<f(u,x,p,m)\leq2^{-2^{30}-1}$ and $m$ is `Nearest`, $0.0$ is returned instead.
    /// - If $2^{-2^{30}-1}<f(u,x,p,m)<2^{-2^{30}}$ and $m$ is `Nearest`, $2^{-2^{30}}$ is returned
    ///   instead.
    /// - If $-2^{-2^{30}}<f(u,x,p,m)<0$ and $m$ is `Ceiling` or `Down`, $-0.0$ is returned instead.
    /// - If $-2^{-2^{30}}<f(u,x,p,m)<0$ and $m$ is `Floor` or `Up`, $-2^{-2^{30}}$ is returned
    ///   instead.
    /// - If $-2^{-2^{30}-1}\leq f(u,x,p,m)<0$ and $m$ is `Nearest`, $-0.0$ is returned instead.
    /// - If $-2^{-2^{30}}<f(u,x,p,m)<-2^{-2^{30}-1}$ and $m$ is `Nearest`, $-2^{-2^{30}}$ is
    ///   returned instead.
    ///
    /// If $u>1$, the result never underflows for a large negative $x$: it tends to $-1$ instead.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`Float::unsigned_pow_x_minus_1_rational_prec`] instead.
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
    /// use malachite_float::Float;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("2/3").unwrap();
    /// let (y, o) = Float::unsigned_pow_x_minus_1_rational_prec_round(3, x.clone(), 5, Floor);
    /// assert_eq!(y.to_string(), "1.06");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = Float::unsigned_pow_x_minus_1_rational_prec_round(3, x.clone(), 20, Ceiling);
    /// assert_eq!(y.to_string(), "1.0800838");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = Float::unsigned_pow_x_minus_1_rational_prec_round(3, x, 20, Nearest);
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
    /// [`Float`]. The [`Rational`] is taken by reference. An [`Ordering`] is also returned,
    /// indicating whether the rounded value is less than, equal to, or greater than the exact
    /// value.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(u,x,p,m) = u^x-1+\varepsilon.
    /// $$
    /// - If $u^x-1$ is infinite or zero, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $u^x-1$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |u^x-1|\rfloor-p+1}$.
    /// - If $u^x-1$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |u^x-1|\rfloor-p}$.
    ///
    /// See the [`Float::unsigned_pow_x_minus_1_rational_prec_round`] documentation for information
    /// on special cases, overflow, and underflow.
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
    /// use malachite_float::Float;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("2/3").unwrap();
    /// let (y, o) = Float::unsigned_pow_x_minus_1_rational_prec_round_ref(3, &x, 5, Floor);
    /// assert_eq!(y.to_string(), "1.06");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = Float::unsigned_pow_x_minus_1_rational_prec_round_ref(3, &x, 20, Ceiling);
    /// assert_eq!(y.to_string(), "1.0800838");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = Float::unsigned_pow_x_minus_1_rational_prec_round_ref(3, &x, 20, Nearest);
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
    /// the nearest value of the specified precision, and returning the result as a [`Float`]. The
    /// [`Rational`] is taken by value. An [`Ordering`] is also returned, indicating whether the
    /// rounded value is less than, equal to, or greater than the exact value.
    ///
    /// If the result is equidistant from two [`Float`]s with the specified precision, the [`Float`]
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// f(u,x,p) = u^x-1+\varepsilon.
    /// $$
    /// - If $u^x-1$ is infinite or zero, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $u^x-1$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |u^x-1|\rfloor-p}$.
    ///
    /// See the [`Float::unsigned_pow_x_minus_1_rational_prec_round`] documentation for information
    /// on special cases, overflow, and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::unsigned_pow_x_minus_1_rational_prec_round`] instead.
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
    /// use malachite_float::Float;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("2/3").unwrap();
    /// let (y, o) = Float::unsigned_pow_x_minus_1_rational_prec(3, x.clone(), 5);
    /// assert_eq!(y.to_string(), "1.06");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = Float::unsigned_pow_x_minus_1_rational_prec(3, x, 20);
    /// assert_eq!(y.to_string(), "1.0800838");
    /// assert_eq!(o, Greater);
    ///
    /// let x = Rational::from_str("1/1000000000000").unwrap();
    /// let (y, o) = Float::unsigned_pow_x_minus_1_rational_prec(3, x, 20);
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
    /// the nearest value of the specified precision, and returning the result as a [`Float`]. The
    /// [`Rational`] is taken by reference. An [`Ordering`] is also returned, indicating whether the
    /// rounded value is less than, equal to, or greater than the exact value.
    ///
    /// If the result is equidistant from two [`Float`]s with the specified precision, the [`Float`]
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// f(u,x,p) = u^x-1+\varepsilon.
    /// $$
    /// - If $u^x-1$ is infinite or zero, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $u^x-1$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |u^x-1|\rfloor-p}$.
    ///
    /// See the [`Float::unsigned_pow_x_minus_1_rational_prec_round`] documentation for information
    /// on special cases, overflow, and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::unsigned_pow_x_minus_1_rational_prec_round_ref`] instead.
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
    /// use malachite_float::Float;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("2/3").unwrap();
    /// let (y, o) = Float::unsigned_pow_x_minus_1_rational_prec_ref(3, &x, 5);
    /// assert_eq!(y.to_string(), "1.06");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = Float::unsigned_pow_x_minus_1_rational_prec_ref(3, &x, 20);
    /// assert_eq!(y.to_string(), "1.0800838");
    /// assert_eq!(o, Greater);
    ///
    /// let x = Rational::from_str("1/1000000000000").unwrap();
    /// let (y, o) = Float::unsigned_pow_x_minus_1_rational_prec_ref(3, &x, 20);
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

/// Computes $u^x-1$, where $u$ is a [`u64`] and $x$ is a primitive float. The result is correctly
/// rounded. Using this function is more accurate than computing `(u as f64).powf(x) - 1.0` with the
/// primitive float functions: if $x$ is small, that subtraction loses precision, and the result of
/// `powf` is not necessarily correctly rounded.
///
/// $$
/// f(u,x) = u^x-1+\varepsilon.
/// $$
/// - If $u^x-1$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
/// - If $u^x-1$ is finite and nonzero, then $|\varepsilon| < 2^{\lfloor\log_2 |u^x-1|\rfloor-p}$,
///   where $p$ is the precision of the output (typically 24 if `T` is a [`f32`] and 53 if `T` is a
///   [`f64`], but less if the output is subnormal).
///
/// Special cases:
/// - $f(u,\pm0.0)=\pm0.0$ for any $u$
/// - $f(1,x)=0.0$ for any $x$ other than $-0.0$, even `NaN`
/// - $f(u,\text{NaN})=\text{NaN}$ if $u \neq 1$
/// - $f(u,\infty)=\infty$ if $u>1$, and $-1$ if $u=0$
/// - $f(u,-\infty)=-1$ if $u>1$, and $\infty$ if $u=0$
/// - $f(0,x)=-1$ if $x>0$, and $\infty$ if $x<0$
///
/// # Worst-case complexity
/// Constant time and additional memory.
///
/// # Examples
/// ```
/// use malachite_base::num::float::NiceFloat;
/// use malachite_float::float::exponential::unsigned_pow_x_minus_1::*;
///
/// assert_eq!(
///     NiceFloat(primitive_float_unsigned_pow_x_minus_1(3, 0.5)),
///     NiceFloat(0.7320508075688773)
/// );
/// assert_eq!(
///     NiceFloat(primitive_float_unsigned_pow_x_minus_1(3, 1.0e-20)),
///     NiceFloat(1.0986122886681096e-20)
/// );
/// assert_eq!(
///     NiceFloat(primitive_float_unsigned_pow_x_minus_1(8, -2.0)),
///     NiceFloat(-0.984375)
/// );
/// ```
#[allow(clippy::type_repetition_in_bounds)]
#[inline]
pub fn primitive_float_unsigned_pow_x_minus_1<T: PrimitiveFloat>(base: u64, x: T) -> T
where
    Float: From<T> + PartialOrd<T>,
    for<'a> T: ExactFrom<&'a Float> + RoundingFrom<&'a Float>,
{
    emulate_float_to_float_fn(
        |x, prec| Float::unsigned_pow_x_minus_1_prec(base, x, prec),
        x,
    )
}

/// Computes $u^x-1$, where $u$ is a [`u64`] and $x$ is a [`Rational`], returning the result as a
/// primitive float. The result is correctly rounded.
///
/// $$
/// f(u,x) = u^x-1+\varepsilon.
/// $$
/// - If $u^x-1$ is infinite or zero, $\varepsilon$ may be ignored or assumed to be 0.
/// - If $u^x-1$ is finite and nonzero, then $|\varepsilon| < 2^{\lfloor\log_2 |u^x-1|\rfloor-p}$,
///   where $p$ is the precision of the output (typically 24 if `T` is a [`f32`] and 53 if `T` is a
///   [`f64`], but less if the output is subnormal).
///
/// Special cases:
/// - $f(u,0)=0$ for any $u$
/// - $f(1,x)=0$ for any $x$
/// - $f(0,x)=-1$ if $x>0$, and $\infty$ if $x<0$
///
/// # Worst-case complexity
/// $T(m) = O(m (\log m)^2 \log\log m)$
///
/// $M(m) = O(m \log m)$
///
/// where $T$ is time, $M$ is additional memory, and $m$ is `x.significant_bits()`.
///
/// # Examples
/// ```
/// use core::str::FromStr;
/// use malachite_base::num::float::NiceFloat;
/// use malachite_float::float::exponential::unsigned_pow_x_minus_1::*;
/// use malachite_q::Rational;
///
/// assert_eq!(
///     NiceFloat(primitive_float_unsigned_pow_x_minus_1_rational::<f64>(
///         3,
///         &Rational::from_str("1/2").unwrap()
///     )),
///     NiceFloat(0.7320508075688773)
/// );
/// assert_eq!(
///     NiceFloat(primitive_float_unsigned_pow_x_minus_1_rational::<f64>(
///         3,
///         &Rational::from_str("1/1000000000000").unwrap()
///     )),
///     NiceFloat(1.0986122886687131e-12)
/// );
/// assert_eq!(
///     NiceFloat(primitive_float_unsigned_pow_x_minus_1_rational::<f64>(
///         8,
///         &Rational::from_str("1/3").unwrap()
///     )),
///     NiceFloat(1.0)
/// );
/// ```
#[allow(clippy::type_repetition_in_bounds)]
#[inline]
pub fn primitive_float_unsigned_pow_x_minus_1_rational<T: PrimitiveFloat>(
    base: u64,
    x: &Rational,
) -> T
where
    Float: PartialOrd<T>,
    for<'a> T: ExactFrom<&'a Float> + RoundingFrom<&'a Float>,
{
    emulate_rational_to_float_fn(
        |x, prec| Float::unsigned_pow_x_minus_1_rational_prec_ref(base, x, prec),
        x,
    )
}
