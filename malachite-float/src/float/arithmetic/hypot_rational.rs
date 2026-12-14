// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::Float;
use crate::big_exponent_float::BigExponentFloat;
use crate::big_exponent_float::arithmetic::hypot_rational::hypot_big_exponent_float_rational_helper;
use crate::big_exponent_float::conversion::float_from_big_exponent_float::*;
use core::cmp::Ordering;
use malachite_base::num::arithmetic::traits::{Hypot, HypotAssign, Square};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_q::Rational;

// sqrt(x^2 + y^2) for `Rational`s x and y, rounded to `prec` bits with `rm`. Both arguments are
// already `Rational`s, so the sum of their squares is formed exactly, and its square root is
// rounded by `Float::sqrt_rational_prec_round`, which handles overflow and underflow.
fn hypot_rational_float(
    x: &Rational,
    y: &Rational,
    prec: u64,
    rm: RoundingMode,
) -> (Float, Ordering) {
    assert_ne!(prec, 0);
    Float::sqrt_rational_prec_round(x.square() + y.square(), prec, rm)
}

// sqrt(x^2 + q^2) for a `Float` x and a `Rational` q, rounded to `prec` bits with `rm`. The result
// is computed as a `BigExponentFloat`, which cannot overflow or underflow, and then converted to a
// `Float`, taking the rounding that has already happened into account.
fn hypot_float_rational_float(
    x: &Float,
    q: &Rational,
    prec: u64,
    rm: RoundingMode,
) -> (Float, Ordering) {
    let (z, o) = hypot_big_exponent_float_rational_helper(&BigExponentFloat::from(x), q, prec, rm);
    float_from_rounded_big_exponent_float(z, o, prec, rm)
}

impl Float {
    /// Computes the hypotenuse of two [`Rational`]s, $\sqrt{x^2+y^2}$, rounding the result to the
    /// specified precision and with the specified rounding mode, and returning the result as a
    /// [`Float`]. Both [`Rational`]s are taken by value. An [`Ordering`] is also returned,
    /// indicating whether the rounded hypotenuse is less than, equal to, or greater than the exact
    /// hypotenuse.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = \sqrt{x^2+y^2}+\varepsilon.
    /// $$
    /// - If $\sqrt{x^2+y^2}$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\sqrt{x^2+y^2}$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 \sqrt{x^2+y^2}\rfloor-p+1}$.
    /// - If $\sqrt{x^2+y^2}$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 \sqrt{x^2+y^2}\rfloor-p}$.
    ///
    /// If the output has a precision, it is `prec`.
    ///
    /// Special cases:
    /// - $f(0,0,p,m)=0.0$
    ///
    /// Overflow and underflow:
    /// - If $f(x,y,p,m)\geq 2^{2^{30}-1}$ and $m$ is `Ceiling`, `Up`, or `Nearest`, $\infty$ is
    ///   returned instead.
    /// - If $f(x,y,p,m)\geq 2^{2^{30}-1}$ and $m$ is `Floor` or `Down`, $(1-(1/2)^p)2^{2^{30}-1}$
    ///   is returned instead.
    /// - If $0<f(x,y,p,m)<2^{-2^{30}}$, and $m$ is `Floor` or `Down`, $0.0$ is returned instead.
    /// - If $0<f(x,y,p,m)<2^{-2^{30}}$, and $m$ is `Ceiling` or `Up`, $2^{-2^{30}}$ is returned
    ///   instead.
    /// - If $0<f(x,y,p,m)\leq2^{-2^{30}-1}$, and $m$ is `Nearest`, $0.0$ is returned instead.
    /// - If $2^{-2^{30}-1}<f(x,y,p,m)<2^{-2^{30}}$, and $m$ is `Nearest`, $2^{-2^{30}}$ is returned
    ///   instead.
    ///
    /// Since the result is never negative, negative overflow and underflow cannot occur.
    ///
    /// If you know you'll be using `Nearest`, consider using [`Float::hypot_rational_prec`]
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O((n + m) \log (n + m) \log\log (n + m))$
    ///
    /// $M(n, m) = O(n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `prec`, and $m$ is
    /// `max(x.significant_bits(), y.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the hypotenuse cannot be represented
    /// exactly with `prec` bits.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let (hypot, o) = Float::hypot_rational_prec_round(
    ///     Rational::from_unsigneds(1u8, 3),
    ///     Rational::from_unsigneds(1u8, 5),
    ///     20,
    ///     Floor,
    /// );
    /// assert_eq!(hypot.to_string(), "0.38873005");
    /// assert_eq!(o, Less);
    ///
    /// let (hypot, o) = Float::hypot_rational_prec_round(
    ///     Rational::from_unsigneds(1u8, 3),
    ///     Rational::from_unsigneds(1u8, 5),
    ///     20,
    ///     Ceiling,
    /// );
    /// assert_eq!(hypot.to_string(), "0.38873053");
    /// assert_eq!(o, Greater);
    ///
    /// let (hypot, o) = Float::hypot_rational_prec_round(
    ///     Rational::from_unsigneds(1u8, 3),
    ///     Rational::from_unsigneds(1u8, 5),
    ///     20,
    ///     Nearest,
    /// );
    /// assert_eq!(hypot.to_string(), "0.38873005");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn hypot_rational_prec_round(
        x: Rational,
        y: Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        hypot_rational_float(&x, &y, prec, rm)
    }

    /// Computes the hypotenuse of two [`Rational`]s, $\sqrt{x^2+y^2}$, rounding the result to the
    /// specified precision and with the specified rounding mode, and returning the result as a
    /// [`Float`]. The first [`Rational`] is taken by value and the second by reference. An
    /// [`Ordering`] is also returned, indicating whether the rounded hypotenuse is less than, equal
    /// to, or greater than the exact hypotenuse.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = \sqrt{x^2+y^2}+\varepsilon.
    /// $$
    /// - If $\sqrt{x^2+y^2}$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\sqrt{x^2+y^2}$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 \sqrt{x^2+y^2}\rfloor-p+1}$.
    /// - If $\sqrt{x^2+y^2}$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 \sqrt{x^2+y^2}\rfloor-p}$.
    ///
    /// If the output has a precision, it is `prec`.
    ///
    /// Special cases:
    /// - $f(0,0,p,m)=0.0$
    ///
    /// Overflow and underflow:
    /// - If $f(x,y,p,m)\geq 2^{2^{30}-1}$ and $m$ is `Ceiling`, `Up`, or `Nearest`, $\infty$ is
    ///   returned instead.
    /// - If $f(x,y,p,m)\geq 2^{2^{30}-1}$ and $m$ is `Floor` or `Down`, $(1-(1/2)^p)2^{2^{30}-1}$
    ///   is returned instead.
    /// - If $0<f(x,y,p,m)<2^{-2^{30}}$, and $m$ is `Floor` or `Down`, $0.0$ is returned instead.
    /// - If $0<f(x,y,p,m)<2^{-2^{30}}$, and $m$ is `Ceiling` or `Up`, $2^{-2^{30}}$ is returned
    ///   instead.
    /// - If $0<f(x,y,p,m)\leq2^{-2^{30}-1}$, and $m$ is `Nearest`, $0.0$ is returned instead.
    /// - If $2^{-2^{30}-1}<f(x,y,p,m)<2^{-2^{30}}$, and $m$ is `Nearest`, $2^{-2^{30}}$ is returned
    ///   instead.
    ///
    /// Since the result is never negative, negative overflow and underflow cannot occur.
    ///
    /// If you know you'll be using `Nearest`, consider using [`Float::hypot_rational_prec_val_ref`]
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O((n + m) \log (n + m) \log\log (n + m))$
    ///
    /// $M(n, m) = O(n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `prec`, and $m$ is
    /// `max(x.significant_bits(), y.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the hypotenuse cannot be represented
    /// exactly with `prec` bits.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let (hypot, o) = Float::hypot_rational_prec_round_val_ref(
    ///     Rational::from_unsigneds(1u8, 3),
    ///     &Rational::from_unsigneds(1u8, 5),
    ///     20,
    ///     Floor,
    /// );
    /// assert_eq!(hypot.to_string(), "0.38873005");
    /// assert_eq!(o, Less);
    ///
    /// let (hypot, o) = Float::hypot_rational_prec_round_val_ref(
    ///     Rational::from_unsigneds(1u8, 3),
    ///     &Rational::from_unsigneds(1u8, 5),
    ///     20,
    ///     Ceiling,
    /// );
    /// assert_eq!(hypot.to_string(), "0.38873053");
    /// assert_eq!(o, Greater);
    ///
    /// let (hypot, o) = Float::hypot_rational_prec_round_val_ref(
    ///     Rational::from_unsigneds(1u8, 3),
    ///     &Rational::from_unsigneds(1u8, 5),
    ///     20,
    ///     Nearest,
    /// );
    /// assert_eq!(hypot.to_string(), "0.38873005");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn hypot_rational_prec_round_val_ref(
        x: Rational,
        y: &Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        hypot_rational_float(&x, y, prec, rm)
    }

    /// Computes the hypotenuse of two [`Rational`]s, $\sqrt{x^2+y^2}$, rounding the result to the
    /// specified precision and with the specified rounding mode, and returning the result as a
    /// [`Float`]. The first [`Rational`] is taken by reference and the second by value. An
    /// [`Ordering`] is also returned, indicating whether the rounded hypotenuse is less than, equal
    /// to, or greater than the exact hypotenuse.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = \sqrt{x^2+y^2}+\varepsilon.
    /// $$
    /// - If $\sqrt{x^2+y^2}$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\sqrt{x^2+y^2}$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 \sqrt{x^2+y^2}\rfloor-p+1}$.
    /// - If $\sqrt{x^2+y^2}$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 \sqrt{x^2+y^2}\rfloor-p}$.
    ///
    /// If the output has a precision, it is `prec`.
    ///
    /// Special cases:
    /// - $f(0,0,p,m)=0.0$
    ///
    /// Overflow and underflow:
    /// - If $f(x,y,p,m)\geq 2^{2^{30}-1}$ and $m$ is `Ceiling`, `Up`, or `Nearest`, $\infty$ is
    ///   returned instead.
    /// - If $f(x,y,p,m)\geq 2^{2^{30}-1}$ and $m$ is `Floor` or `Down`, $(1-(1/2)^p)2^{2^{30}-1}$
    ///   is returned instead.
    /// - If $0<f(x,y,p,m)<2^{-2^{30}}$, and $m$ is `Floor` or `Down`, $0.0$ is returned instead.
    /// - If $0<f(x,y,p,m)<2^{-2^{30}}$, and $m$ is `Ceiling` or `Up`, $2^{-2^{30}}$ is returned
    ///   instead.
    /// - If $0<f(x,y,p,m)\leq2^{-2^{30}-1}$, and $m$ is `Nearest`, $0.0$ is returned instead.
    /// - If $2^{-2^{30}-1}<f(x,y,p,m)<2^{-2^{30}}$, and $m$ is `Nearest`, $2^{-2^{30}}$ is returned
    ///   instead.
    ///
    /// Since the result is never negative, negative overflow and underflow cannot occur.
    ///
    /// If you know you'll be using `Nearest`, consider using [`Float::hypot_rational_prec_ref_val`]
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O((n + m) \log (n + m) \log\log (n + m))$
    ///
    /// $M(n, m) = O(n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `prec`, and $m$ is
    /// `max(x.significant_bits(), y.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the hypotenuse cannot be represented
    /// exactly with `prec` bits.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let (hypot, o) = Float::hypot_rational_prec_round_ref_val(
    ///     &Rational::from_unsigneds(1u8, 3),
    ///     Rational::from_unsigneds(1u8, 5),
    ///     20,
    ///     Floor,
    /// );
    /// assert_eq!(hypot.to_string(), "0.38873005");
    /// assert_eq!(o, Less);
    ///
    /// let (hypot, o) = Float::hypot_rational_prec_round_ref_val(
    ///     &Rational::from_unsigneds(1u8, 3),
    ///     Rational::from_unsigneds(1u8, 5),
    ///     20,
    ///     Ceiling,
    /// );
    /// assert_eq!(hypot.to_string(), "0.38873053");
    /// assert_eq!(o, Greater);
    ///
    /// let (hypot, o) = Float::hypot_rational_prec_round_ref_val(
    ///     &Rational::from_unsigneds(1u8, 3),
    ///     Rational::from_unsigneds(1u8, 5),
    ///     20,
    ///     Nearest,
    /// );
    /// assert_eq!(hypot.to_string(), "0.38873005");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn hypot_rational_prec_round_ref_val(
        x: &Rational,
        y: Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        hypot_rational_float(x, &y, prec, rm)
    }

    /// Computes the hypotenuse of two [`Rational`]s, $\sqrt{x^2+y^2}$, rounding the result to the
    /// specified precision and with the specified rounding mode, and returning the result as a
    /// [`Float`]. Both [`Rational`]s are taken by reference. An [`Ordering`] is also returned,
    /// indicating whether the rounded hypotenuse is less than, equal to, or greater than the exact
    /// hypotenuse.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = \sqrt{x^2+y^2}+\varepsilon.
    /// $$
    /// - If $\sqrt{x^2+y^2}$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\sqrt{x^2+y^2}$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 \sqrt{x^2+y^2}\rfloor-p+1}$.
    /// - If $\sqrt{x^2+y^2}$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 \sqrt{x^2+y^2}\rfloor-p}$.
    ///
    /// If the output has a precision, it is `prec`.
    ///
    /// Special cases:
    /// - $f(0,0,p,m)=0.0$
    ///
    /// Overflow and underflow:
    /// - If $f(x,y,p,m)\geq 2^{2^{30}-1}$ and $m$ is `Ceiling`, `Up`, or `Nearest`, $\infty$ is
    ///   returned instead.
    /// - If $f(x,y,p,m)\geq 2^{2^{30}-1}$ and $m$ is `Floor` or `Down`, $(1-(1/2)^p)2^{2^{30}-1}$
    ///   is returned instead.
    /// - If $0<f(x,y,p,m)<2^{-2^{30}}$, and $m$ is `Floor` or `Down`, $0.0$ is returned instead.
    /// - If $0<f(x,y,p,m)<2^{-2^{30}}$, and $m$ is `Ceiling` or `Up`, $2^{-2^{30}}$ is returned
    ///   instead.
    /// - If $0<f(x,y,p,m)\leq2^{-2^{30}-1}$, and $m$ is `Nearest`, $0.0$ is returned instead.
    /// - If $2^{-2^{30}-1}<f(x,y,p,m)<2^{-2^{30}}$, and $m$ is `Nearest`, $2^{-2^{30}}$ is returned
    ///   instead.
    ///
    /// Since the result is never negative, negative overflow and underflow cannot occur.
    ///
    /// If you know you'll be using `Nearest`, consider using [`Float::hypot_rational_prec_ref_ref`]
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O((n + m) \log (n + m) \log\log (n + m))$
    ///
    /// $M(n, m) = O(n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `prec`, and $m$ is
    /// `max(x.significant_bits(), y.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the hypotenuse cannot be represented
    /// exactly with `prec` bits.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let (hypot, o) = Float::hypot_rational_prec_round_ref_ref(
    ///     &Rational::from_unsigneds(1u8, 3),
    ///     &Rational::from_unsigneds(1u8, 5),
    ///     20,
    ///     Floor,
    /// );
    /// assert_eq!(hypot.to_string(), "0.38873005");
    /// assert_eq!(o, Less);
    ///
    /// let (hypot, o) = Float::hypot_rational_prec_round_ref_ref(
    ///     &Rational::from_unsigneds(1u8, 3),
    ///     &Rational::from_unsigneds(1u8, 5),
    ///     20,
    ///     Ceiling,
    /// );
    /// assert_eq!(hypot.to_string(), "0.38873053");
    /// assert_eq!(o, Greater);
    ///
    /// let (hypot, o) = Float::hypot_rational_prec_round_ref_ref(
    ///     &Rational::from_unsigneds(1u8, 3),
    ///     &Rational::from_unsigneds(1u8, 5),
    ///     20,
    ///     Nearest,
    /// );
    /// assert_eq!(hypot.to_string(), "0.38873005");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn hypot_rational_prec_round_ref_ref(
        x: &Rational,
        y: &Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        hypot_rational_float(x, y, prec, rm)
    }

    /// Computes the hypotenuse of two [`Rational`]s, $\sqrt{x^2+y^2}$, rounding the result to the
    /// nearest value of the specified precision, and returning the result as a [`Float`]. Both
    /// [`Rational`]s are taken by value. An [`Ordering`] is also returned, indicating whether the
    /// rounded hypotenuse is less than, equal to, or greater than the exact hypotenuse.
    ///
    /// If the hypotenuse is equidistant from two [`Float`]s with the specified precision, the
    /// [`Float`] with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a
    /// description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p) = \sqrt{x^2+y^2}+\varepsilon.
    /// $$
    /// - If $\sqrt{x^2+y^2}$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\sqrt{x^2+y^2}$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   \sqrt{x^2+y^2}\rfloor-p}$.
    ///
    /// If the output has a precision, it is `prec`.
    ///
    /// Special cases:
    /// - $f(0,0,p,m)=0.0$
    ///
    /// Overflow and underflow:
    /// - If $f(x,y,p)\geq 2^{2^{30}-1}$, $\infty$ is returned instead.
    /// - If $0<f(x,y,p)\leq2^{-2^{30}-1}$, $0.0$ is returned instead.
    /// - If $2^{-2^{30}-1}<f(x,y,p)<2^{-2^{30}}$, $2^{-2^{30}}$ is returned instead.
    ///
    /// Since the result is never negative, negative overflow and underflow cannot occur.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::hypot_rational_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O((n + m) \log (n + m) \log\log (n + m))$
    ///
    /// $M(n, m) = O(n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `prec`, and $m$ is
    /// `max(x.significant_bits(), y.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use malachite_float::Float;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let (hypot, o) = Float::hypot_rational_prec(
    ///     Rational::from_unsigneds(1u8, 3),
    ///     Rational::from_unsigneds(1u8, 5),
    ///     5,
    /// );
    /// assert_eq!(hypot.to_string(), "0.391");
    /// assert_eq!(o, Greater);
    ///
    /// let (hypot, o) = Float::hypot_rational_prec(
    ///     Rational::from_unsigneds(1u8, 3),
    ///     Rational::from_unsigneds(1u8, 5),
    ///     20,
    /// );
    /// assert_eq!(hypot.to_string(), "0.38873005");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn hypot_rational_prec(x: Rational, y: Rational, prec: u64) -> (Self, Ordering) {
        Self::hypot_rational_prec_round_ref_ref(&x, &y, prec, Nearest)
    }

    /// Computes the hypotenuse of two [`Rational`]s, $\sqrt{x^2+y^2}$, rounding the result to the
    /// nearest value of the specified precision, and returning the result as a [`Float`]. The first
    /// [`Rational`] is taken by value and the second by reference. An [`Ordering`] is also
    /// returned, indicating whether the rounded hypotenuse is less than, equal to, or greater than
    /// the exact hypotenuse.
    ///
    /// If the hypotenuse is equidistant from two [`Float`]s with the specified precision, the
    /// [`Float`] with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a
    /// description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p) = \sqrt{x^2+y^2}+\varepsilon.
    /// $$
    /// - If $\sqrt{x^2+y^2}$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\sqrt{x^2+y^2}$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   \sqrt{x^2+y^2}\rfloor-p}$.
    ///
    /// If the output has a precision, it is `prec`.
    ///
    /// Special cases:
    /// - $f(0,0,p,m)=0.0$
    ///
    /// Overflow and underflow:
    /// - If $f(x,y,p)\geq 2^{2^{30}-1}$, $\infty$ is returned instead.
    /// - If $0<f(x,y,p)\leq2^{-2^{30}-1}$, $0.0$ is returned instead.
    /// - If $2^{-2^{30}-1}<f(x,y,p)<2^{-2^{30}}$, $2^{-2^{30}}$ is returned instead.
    ///
    /// Since the result is never negative, negative overflow and underflow cannot occur.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::hypot_rational_prec_round_val_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O((n + m) \log (n + m) \log\log (n + m))$
    ///
    /// $M(n, m) = O(n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `prec`, and $m$ is
    /// `max(x.significant_bits(), y.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use malachite_float::Float;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let (hypot, o) = Float::hypot_rational_prec_val_ref(
    ///     Rational::from_unsigneds(1u8, 3),
    ///     &Rational::from_unsigneds(1u8, 5),
    ///     5,
    /// );
    /// assert_eq!(hypot.to_string(), "0.391");
    /// assert_eq!(o, Greater);
    ///
    /// let (hypot, o) = Float::hypot_rational_prec_val_ref(
    ///     Rational::from_unsigneds(1u8, 3),
    ///     &Rational::from_unsigneds(1u8, 5),
    ///     20,
    /// );
    /// assert_eq!(hypot.to_string(), "0.38873005");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn hypot_rational_prec_val_ref(x: Rational, y: &Rational, prec: u64) -> (Self, Ordering) {
        Self::hypot_rational_prec_round_ref_ref(&x, y, prec, Nearest)
    }

    /// Computes the hypotenuse of two [`Rational`]s, $\sqrt{x^2+y^2}$, rounding the result to the
    /// nearest value of the specified precision, and returning the result as a [`Float`]. The first
    /// [`Rational`] is taken by reference and the second by value. An [`Ordering`] is also
    /// returned, indicating whether the rounded hypotenuse is less than, equal to, or greater than
    /// the exact hypotenuse.
    ///
    /// If the hypotenuse is equidistant from two [`Float`]s with the specified precision, the
    /// [`Float`] with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a
    /// description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p) = \sqrt{x^2+y^2}+\varepsilon.
    /// $$
    /// - If $\sqrt{x^2+y^2}$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\sqrt{x^2+y^2}$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   \sqrt{x^2+y^2}\rfloor-p}$.
    ///
    /// If the output has a precision, it is `prec`.
    ///
    /// Special cases:
    /// - $f(0,0,p,m)=0.0$
    ///
    /// Overflow and underflow:
    /// - If $f(x,y,p)\geq 2^{2^{30}-1}$, $\infty$ is returned instead.
    /// - If $0<f(x,y,p)\leq2^{-2^{30}-1}$, $0.0$ is returned instead.
    /// - If $2^{-2^{30}-1}<f(x,y,p)<2^{-2^{30}}$, $2^{-2^{30}}$ is returned instead.
    ///
    /// Since the result is never negative, negative overflow and underflow cannot occur.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::hypot_rational_prec_round_ref_val`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O((n + m) \log (n + m) \log\log (n + m))$
    ///
    /// $M(n, m) = O(n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `prec`, and $m$ is
    /// `max(x.significant_bits(), y.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use malachite_float::Float;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let (hypot, o) = Float::hypot_rational_prec_ref_val(
    ///     &Rational::from_unsigneds(1u8, 3),
    ///     Rational::from_unsigneds(1u8, 5),
    ///     5,
    /// );
    /// assert_eq!(hypot.to_string(), "0.391");
    /// assert_eq!(o, Greater);
    ///
    /// let (hypot, o) = Float::hypot_rational_prec_ref_val(
    ///     &Rational::from_unsigneds(1u8, 3),
    ///     Rational::from_unsigneds(1u8, 5),
    ///     20,
    /// );
    /// assert_eq!(hypot.to_string(), "0.38873005");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn hypot_rational_prec_ref_val(x: &Rational, y: Rational, prec: u64) -> (Self, Ordering) {
        Self::hypot_rational_prec_round_ref_ref(x, &y, prec, Nearest)
    }

    /// Computes the hypotenuse of two [`Rational`]s, $\sqrt{x^2+y^2}$, rounding the result to the
    /// nearest value of the specified precision, and returning the result as a [`Float`]. Both
    /// [`Rational`]s are taken by reference. An [`Ordering`] is also returned, indicating whether
    /// the rounded hypotenuse is less than, equal to, or greater than the exact hypotenuse.
    ///
    /// If the hypotenuse is equidistant from two [`Float`]s with the specified precision, the
    /// [`Float`] with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a
    /// description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p) = \sqrt{x^2+y^2}+\varepsilon.
    /// $$
    /// - If $\sqrt{x^2+y^2}$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\sqrt{x^2+y^2}$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   \sqrt{x^2+y^2}\rfloor-p}$.
    ///
    /// If the output has a precision, it is `prec`.
    ///
    /// Special cases:
    /// - $f(0,0,p,m)=0.0$
    ///
    /// Overflow and underflow:
    /// - If $f(x,y,p)\geq 2^{2^{30}-1}$, $\infty$ is returned instead.
    /// - If $0<f(x,y,p)\leq2^{-2^{30}-1}$, $0.0$ is returned instead.
    /// - If $2^{-2^{30}-1}<f(x,y,p)<2^{-2^{30}}$, $2^{-2^{30}}$ is returned instead.
    ///
    /// Since the result is never negative, negative overflow and underflow cannot occur.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::hypot_rational_prec_round_ref_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O((n + m) \log (n + m) \log\log (n + m))$
    ///
    /// $M(n, m) = O(n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `prec`, and $m$ is
    /// `max(x.significant_bits(), y.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use malachite_float::Float;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let (hypot, o) = Float::hypot_rational_prec_ref_ref(
    ///     &Rational::from_unsigneds(1u8, 3),
    ///     &Rational::from_unsigneds(1u8, 5),
    ///     5,
    /// );
    /// assert_eq!(hypot.to_string(), "0.391");
    /// assert_eq!(o, Greater);
    ///
    /// let (hypot, o) = Float::hypot_rational_prec_ref_ref(
    ///     &Rational::from_unsigneds(1u8, 3),
    ///     &Rational::from_unsigneds(1u8, 5),
    ///     20,
    /// );
    /// assert_eq!(hypot.to_string(), "0.38873005");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn hypot_rational_prec_ref_ref(x: &Rational, y: &Rational, prec: u64) -> (Self, Ordering) {
        Self::hypot_rational_prec_round_ref_ref(x, y, prec, Nearest)
    }

    /// Computes the hypotenuse of a [`Float`] and a [`Rational`], $\sqrt{x^2+y^2}$, rounding the
    /// result to the specified precision and with the specified rounding mode. The [`Float`] and
    /// the [`Rational`] are both taken by value. An [`Ordering`] is also returned, indicating
    /// whether the rounded hypotenuse is less than, equal to, or greater than the exact hypotenuse.
    /// Although `NaN`s are not comparable to any [`Float`], whenever this function returns a `NaN`
    /// it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = \sqrt{x^2+y^2}+\varepsilon.
    /// $$
    /// - If $\sqrt{x^2+y^2}$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\sqrt{x^2+y^2}$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 \sqrt{x^2+y^2}\rfloor-p+1}$.
    /// - If $\sqrt{x^2+y^2}$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 \sqrt{x^2+y^2}\rfloor-p}$.
    ///
    /// If the output has a precision, it is `prec`.
    ///
    /// Special cases:
    /// - $f(\text{NaN},y,p,m)=\text{NaN}$
    /// - $f(\pm\infty,y,p,m)=\infty$
    /// - $f(\pm0.0,0,p,m)=0.0$
    ///
    /// Overflow and underflow:
    /// - If $f(x,y,p,m)\geq 2^{2^{30}-1}$ and $m$ is `Ceiling`, `Up`, or `Nearest`, $\infty$ is
    ///   returned instead.
    /// - If $f(x,y,p,m)\geq 2^{2^{30}-1}$ and $m$ is `Floor` or `Down`, $(1-(1/2)^p)2^{2^{30}-1}$
    ///   is returned instead.
    /// - If $0<f(x,y,p,m)<2^{-2^{30}}$, and $m$ is `Floor` or `Down`, $0.0$ is returned instead.
    /// - If $0<f(x,y,p,m)<2^{-2^{30}}$, and $m$ is `Ceiling` or `Up`, $2^{-2^{30}}$ is returned
    ///   instead.
    /// - If $0<f(x,y,p,m)\leq2^{-2^{30}-1}$, and $m$ is `Nearest`, $0.0$ is returned instead.
    /// - If $2^{-2^{30}-1}<f(x,y,p,m)<2^{-2^{30}}$, and $m$ is `Nearest`, $2^{-2^{30}}$ is returned
    ///   instead.
    ///
    /// Since the result is never negative, negative overflow and underflow cannot occur.
    ///
    /// If you know you'll be using `Nearest`, consider using [`Float::hypot_float_rational_prec`]
    /// instead. If you know that your target precision is the precision of the [`Float`] input,
    /// consider using [`Float::hypot_float_rational_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O((n + m) \log (n + m) \log\log (n + m))$
    ///
    /// $M(n, m) = O(n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec, self.significant_bits())`,
    /// and $m$ is `other.significant_bits()`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the hypotenuse cannot be represented
    /// exactly with `prec` bits.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let (hypot, o) = Float::from(24).hypot_float_rational_prec_round(
    ///     Rational::from_unsigneds(1u8, 3),
    ///     20,
    ///     Floor,
    /// );
    /// assert_eq!(hypot.to_string(), "24.002289");
    /// assert_eq!(o, Less);
    ///
    /// let (hypot, o) = Float::from(24).hypot_float_rational_prec_round(
    ///     Rational::from_unsigneds(1u8, 3),
    ///     20,
    ///     Ceiling,
    /// );
    /// assert_eq!(hypot.to_string(), "24.002319");
    /// assert_eq!(o, Greater);
    ///
    /// let (hypot, o) = Float::from(24).hypot_float_rational_prec_round(
    ///     Rational::from_unsigneds(1u8, 3),
    ///     20,
    ///     Nearest,
    /// );
    /// assert_eq!(hypot.to_string(), "24.002319");
    /// assert_eq!(o, Greater);
    ///
    /// // The hypotenuse of 3 and 4 is exactly 5
    /// let (hypot, o) =
    ///     Float::from(3).hypot_float_rational_prec_round(Rational::from(4), 10, Exact);
    /// assert_eq!(hypot.to_string(), "5.0000");
    /// assert_eq!(o, Equal);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn hypot_float_rational_prec_round(
        self,
        other: Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        hypot_float_rational_float(&self, &other, prec, rm)
    }

    /// Computes the hypotenuse of a [`Float`] and a [`Rational`], $\sqrt{x^2+y^2}$, rounding the
    /// result to the specified precision and with the specified rounding mode. The [`Float`] is
    /// taken by value and the [`Rational`] by reference. An [`Ordering`] is also returned,
    /// indicating whether the rounded hypotenuse is less than, equal to, or greater than the exact
    /// hypotenuse. Although `NaN`s are not comparable to any [`Float`], whenever this function
    /// returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// See the [`Float::hypot_float_rational_prec_round`] documentation for information on special
    /// cases, overflow, and underflow.
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn hypot_float_rational_prec_round_val_ref(
        self,
        other: &Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        hypot_float_rational_float(&self, other, prec, rm)
    }

    /// Computes the hypotenuse of a [`Float`] and a [`Rational`], $\sqrt{x^2+y^2}$, rounding the
    /// result to the specified precision and with the specified rounding mode. The [`Float`] is
    /// taken by reference and the [`Rational`] by value. An [`Ordering`] is also returned,
    /// indicating whether the rounded hypotenuse is less than, equal to, or greater than the exact
    /// hypotenuse. Although `NaN`s are not comparable to any [`Float`], whenever this function
    /// returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// See the [`Float::hypot_float_rational_prec_round`] documentation for information on special
    /// cases, overflow, and underflow.
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn hypot_float_rational_prec_round_ref_val(
        &self,
        other: Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        hypot_float_rational_float(self, &other, prec, rm)
    }

    /// Computes the hypotenuse of a [`Float`] and a [`Rational`], $\sqrt{x^2+y^2}$, rounding the
    /// result to the specified precision and with the specified rounding mode. The [`Float`] and
    /// the [`Rational`] are both taken by reference. An [`Ordering`] is also returned, indicating
    /// whether the rounded hypotenuse is less than, equal to, or greater than the exact hypotenuse.
    /// Although `NaN`s are not comparable to any [`Float`], whenever this function returns a `NaN`
    /// it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// See the [`Float::hypot_float_rational_prec_round`] documentation for information on special
    /// cases, overflow, and underflow.
    #[inline]
    pub fn hypot_float_rational_prec_round_ref_ref(
        &self,
        other: &Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        hypot_float_rational_float(self, other, prec, rm)
    }

    /// Computes the hypotenuse of a [`Float`] and a [`Rational`], $\sqrt{x^2+y^2}$, rounding the
    /// result to the nearest value of the specified precision. The [`Float`] and the [`Rational`]
    /// are both taken by value. An [`Ordering`] is also returned, indicating whether the rounded
    /// hypotenuse is less than, equal to, or greater than the exact hypotenuse. Although `NaN`s are
    /// not comparable to any [`Float`], whenever this function returns a `NaN` it also returns
    /// `Equal`.
    ///
    /// If the hypotenuse is equidistant from two [`Float`]s with the specified precision, the
    /// [`Float`] with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a
    /// description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p) = \sqrt{x^2+y^2}+\varepsilon.
    /// $$
    /// - If $\sqrt{x^2+y^2}$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\sqrt{x^2+y^2}$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   \sqrt{x^2+y^2}\rfloor-p}$.
    ///
    /// If the output has a precision, it is `prec`.
    ///
    /// See the [`Float::hypot_float_rational_prec_round`] documentation for information on special
    /// cases, overflow, and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::hypot_float_rational_prec_round`] instead. If you know that your target precision
    /// is the precision of the [`Float`] input, consider using [`Hypot::hypot`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O((n + m) \log (n + m) \log\log (n + m))$
    ///
    /// $M(n, m) = O(n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec, self.significant_bits())`,
    /// and $m$ is `other.significant_bits()`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use malachite_float::Float;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let (hypot, o) =
    ///     Float::from(24).hypot_float_rational_prec(Rational::from_unsigneds(1u8, 3), 5);
    /// assert_eq!(hypot.to_string(), "24.0");
    /// assert_eq!(o, Less);
    ///
    /// let (hypot, o) =
    ///     Float::from(24).hypot_float_rational_prec(Rational::from_unsigneds(1u8, 3), 20);
    /// assert_eq!(hypot.to_string(), "24.002319");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn hypot_float_rational_prec(self, other: Rational, prec: u64) -> (Self, Ordering) {
        hypot_float_rational_float(&self, &other, prec, Nearest)
    }

    /// Computes the hypotenuse of a [`Float`] and a [`Rational`], $\sqrt{x^2+y^2}$, rounding the
    /// result to the nearest value of the specified precision. The [`Float`] is taken by value and
    /// the [`Rational`] by reference. An [`Ordering`] is also returned, indicating whether the
    /// rounded hypotenuse is less than, equal to, or greater than the exact hypotenuse. Although
    /// `NaN`s are not comparable to any [`Float`], whenever this function returns a `NaN` it also
    /// returns `Equal`.
    ///
    /// If the hypotenuse is equidistant from two [`Float`]s with the specified precision, the
    /// [`Float`] with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a
    /// description of the `Nearest` rounding mode.
    ///
    /// See the [`Float::hypot_float_rational_prec_round`] documentation for information on special
    /// cases, overflow, and underflow.
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn hypot_float_rational_prec_val_ref(
        self,
        other: &Rational,
        prec: u64,
    ) -> (Self, Ordering) {
        hypot_float_rational_float(&self, other, prec, Nearest)
    }

    /// Computes the hypotenuse of a [`Float`] and a [`Rational`], $\sqrt{x^2+y^2}$, rounding the
    /// result to the nearest value of the specified precision. The [`Float`] is taken by reference
    /// and the [`Rational`] by value. An [`Ordering`] is also returned, indicating whether the
    /// rounded hypotenuse is less than, equal to, or greater than the exact hypotenuse. Although
    /// `NaN`s are not comparable to any [`Float`], whenever this function returns a `NaN` it also
    /// returns `Equal`.
    ///
    /// If the hypotenuse is equidistant from two [`Float`]s with the specified precision, the
    /// [`Float`] with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a
    /// description of the `Nearest` rounding mode.
    ///
    /// See the [`Float::hypot_float_rational_prec_round`] documentation for information on special
    /// cases, overflow, and underflow.
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn hypot_float_rational_prec_ref_val(
        &self,
        other: Rational,
        prec: u64,
    ) -> (Self, Ordering) {
        hypot_float_rational_float(self, &other, prec, Nearest)
    }

    /// Computes the hypotenuse of a [`Float`] and a [`Rational`], $\sqrt{x^2+y^2}$, rounding the
    /// result to the nearest value of the specified precision. The [`Float`] and the [`Rational`]
    /// are both taken by reference. An [`Ordering`] is also returned, indicating whether the
    /// rounded hypotenuse is less than, equal to, or greater than the exact hypotenuse. Although
    /// `NaN`s are not comparable to any [`Float`], whenever this function returns a `NaN` it also
    /// returns `Equal`.
    ///
    /// If the hypotenuse is equidistant from two [`Float`]s with the specified precision, the
    /// [`Float`] with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a
    /// description of the `Nearest` rounding mode.
    ///
    /// See the [`Float::hypot_float_rational_prec_round`] documentation for information on special
    /// cases, overflow, and underflow.
    #[inline]
    pub fn hypot_float_rational_prec_ref_ref(
        &self,
        other: &Rational,
        prec: u64,
    ) -> (Self, Ordering) {
        hypot_float_rational_float(self, other, prec, Nearest)
    }

    /// Computes the hypotenuse of a [`Float`] and a [`Rational`], $\sqrt{x^2+y^2}$, rounding the
    /// result to the precision of the [`Float`] and with the specified rounding mode. The [`Float`]
    /// and the [`Rational`] are both taken by value. An [`Ordering`] is also returned, indicating
    /// whether the rounded hypotenuse is less than, equal to, or greater than the exact hypotenuse.
    /// Although `NaN`s are not comparable to any [`Float`], whenever this function returns a `NaN`
    /// it also returns `Equal`.
    ///
    /// The output precision is the precision of `self`. See [`RoundingMode`] for a description of
    /// the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = \sqrt{x^2+y^2}+\varepsilon.
    /// $$
    /// - If $\sqrt{x^2+y^2}$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\sqrt{x^2+y^2}$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 \sqrt{x^2+y^2}\rfloor-p+1}$.
    /// - If $\sqrt{x^2+y^2}$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 \sqrt{x^2+y^2}\rfloor-p}$.
    ///
    /// If the output has a precision, it is the precision of `self`.
    ///
    /// See the [`Float::hypot_float_rational_prec_round`] documentation for information on special
    /// cases, overflow, and underflow.
    ///
    /// If you know you'll be using `Nearest`, consider using [`Hypot::hypot`] instead. If you want
    /// to specify the output precision, consider using [`Float::hypot_float_rational_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O((n + m) \log (n + m) \log\log (n + m))$
    ///
    /// $M(n, m) = O(n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `self.significant_bits()`, and $m$ is
    /// `other.significant_bits()`.
    ///
    /// # Panics
    /// Panics if `rm` is `Exact` but the hypotenuse cannot be represented exactly with the
    /// precision of the [`Float`].
    ///
    /// # Examples
    /// ```
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// // The output precision is the precision of the Float, here 2 bits.
    /// let (hypot, o) =
    ///     Float::from(24).hypot_float_rational_round(Rational::from_unsigneds(1u8, 3), Floor);
    /// assert_eq!(hypot.to_string(), "24.0");
    /// assert_eq!(o, Less);
    ///
    /// let (hypot, o) =
    ///     Float::from(24).hypot_float_rational_round(Rational::from_unsigneds(1u8, 3), Ceiling);
    /// assert_eq!(hypot.to_string(), "32.0");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn hypot_float_rational_round(self, other: Rational, rm: RoundingMode) -> (Self, Ordering) {
        let prec = self.significant_bits();
        hypot_float_rational_float(&self, &other, prec, rm)
    }

    /// Computes the hypotenuse of a [`Float`] and a [`Rational`], $\sqrt{x^2+y^2}$, rounding the
    /// result to the precision of the [`Float`] and with the specified rounding mode. The [`Float`]
    /// is taken by value and the [`Rational`] by reference. An [`Ordering`] is also returned,
    /// indicating whether the rounded hypotenuse is less than, equal to, or greater than the exact
    /// hypotenuse. Although `NaN`s are not comparable to any [`Float`], whenever this function
    /// returns a `NaN` it also returns `Equal`.
    ///
    /// The output precision is the precision of `self`. See [`RoundingMode`] for a description of
    /// the possible rounding modes.
    ///
    /// See the [`Float::hypot_float_rational_prec_round`] documentation for information on special
    /// cases, overflow, and underflow.
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn hypot_float_rational_round_val_ref(
        self,
        other: &Rational,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        let prec = self.significant_bits();
        hypot_float_rational_float(&self, other, prec, rm)
    }

    /// Computes the hypotenuse of a [`Float`] and a [`Rational`], $\sqrt{x^2+y^2}$, rounding the
    /// result to the precision of the [`Float`] and with the specified rounding mode. The [`Float`]
    /// is taken by reference and the [`Rational`] by value. An [`Ordering`] is also returned,
    /// indicating whether the rounded hypotenuse is less than, equal to, or greater than the exact
    /// hypotenuse. Although `NaN`s are not comparable to any [`Float`], whenever this function
    /// returns a `NaN` it also returns `Equal`.
    ///
    /// The output precision is the precision of `self`. See [`RoundingMode`] for a description of
    /// the possible rounding modes.
    ///
    /// See the [`Float::hypot_float_rational_prec_round`] documentation for information on special
    /// cases, overflow, and underflow.
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn hypot_float_rational_round_ref_val(
        &self,
        other: Rational,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        let prec = self.significant_bits();
        hypot_float_rational_float(self, &other, prec, rm)
    }

    /// Computes the hypotenuse of a [`Float`] and a [`Rational`], $\sqrt{x^2+y^2}$, rounding the
    /// result to the precision of the [`Float`] and with the specified rounding mode. The [`Float`]
    /// and the [`Rational`] are both taken by reference. An [`Ordering`] is also returned,
    /// indicating whether the rounded hypotenuse is less than, equal to, or greater than the exact
    /// hypotenuse. Although `NaN`s are not comparable to any [`Float`], whenever this function
    /// returns a `NaN` it also returns `Equal`.
    ///
    /// The output precision is the precision of `self`. See [`RoundingMode`] for a description of
    /// the possible rounding modes.
    ///
    /// See the [`Float::hypot_float_rational_prec_round`] documentation for information on special
    /// cases, overflow, and underflow.
    #[inline]
    pub fn hypot_float_rational_round_ref_ref(
        &self,
        other: &Rational,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        let prec = self.significant_bits();
        hypot_float_rational_float(self, other, prec, rm)
    }

    /// Computes the hypotenuse of a [`Float`] and a [`Rational`], $\sqrt{x^2+y^2}$, in place,
    /// rounding the result to the specified precision and with the specified rounding mode,
    /// mutating the [`Float`] in place and taking the [`Rational`] by value. An [`Ordering`] is
    /// returned, indicating whether the rounded hypotenuse is less than, equal to, or greater than
    /// the exact hypotenuse. Although `NaN`s are not comparable to any [`Float`], whenever this
    /// function sets the [`Float`] to `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \sqrt{x^2+y^2}+\varepsilon.
    /// $$
    /// - If $\sqrt{x^2+y^2}$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\sqrt{x^2+y^2}$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 \sqrt{x^2+y^2}\rfloor-p+1}$.
    /// - If $\sqrt{x^2+y^2}$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 \sqrt{x^2+y^2}\rfloor-p}$.
    ///
    /// See the [`Float::hypot_float_rational_prec_round`] documentation for information on special
    /// cases, overflow, and underflow.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`Float::hypot_float_rational_prec_assign`] instead. If you know that your target precision
    /// is the precision of the [`Float`] input, consider using
    /// [`Float::hypot_float_rational_round_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O((n + m) \log (n + m) \log\log (n + m))$
    ///
    /// $M(n, m) = O(n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec, self.significant_bits())`,
    /// and $m$ is `other.significant_bits()`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the hypotenuse cannot be represented
    /// exactly with `prec` bits.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let mut x = Float::from(24);
    /// assert_eq!(
    ///     x.hypot_float_rational_prec_round_assign(Rational::from_unsigneds(1u8, 3), 20, Floor),
    ///     Less
    /// );
    /// assert_eq!(x.to_string(), "24.002289");
    ///
    /// let mut x = Float::from(24);
    /// assert_eq!(
    ///     x.hypot_float_rational_prec_round_assign(Rational::from_unsigneds(1u8, 3), 20, Ceiling),
    ///     Greater
    /// );
    /// assert_eq!(x.to_string(), "24.002319");
    ///
    /// let mut x = Float::from(24);
    /// assert_eq!(
    ///     x.hypot_float_rational_prec_round_assign(Rational::from_unsigneds(1u8, 3), 20, Nearest),
    ///     Greater
    /// );
    /// assert_eq!(x.to_string(), "24.002319");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn hypot_float_rational_prec_round_assign(
        &mut self,
        other: Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> Ordering {
        let o;
        (*self, o) = hypot_float_rational_float(self, &other, prec, rm);
        o
    }

    /// Computes the hypotenuse of a [`Float`] and a [`Rational`], $\sqrt{x^2+y^2}$, in place,
    /// rounding the result to the specified precision and with the specified rounding mode,
    /// mutating the [`Float`] in place and taking the [`Rational`] by reference. An [`Ordering`] is
    /// returned, indicating whether the rounded hypotenuse is less than, equal to, or greater than
    /// the exact hypotenuse. Although `NaN`s are not comparable to any [`Float`], whenever this
    /// function sets the [`Float`] to `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// See the [`Float::hypot_float_rational_prec_round`] documentation for information on special
    /// cases, overflow, and underflow.
    #[inline]
    pub fn hypot_float_rational_prec_round_assign_ref(
        &mut self,
        other: &Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> Ordering {
        let o;
        (*self, o) = hypot_float_rational_float(self, other, prec, rm);
        o
    }

    /// Computes the hypotenuse of a [`Float`] and a [`Rational`], $\sqrt{x^2+y^2}$, in place,
    /// rounding the result to the nearest value of the specified precision, mutating the [`Float`]
    /// in place and taking the [`Rational`] by value. An [`Ordering`] is returned, indicating
    /// whether the rounded hypotenuse is less than, equal to, or greater than the exact hypotenuse.
    /// Although `NaN`s are not comparable to any [`Float`], whenever this function sets the
    /// [`Float`] to `NaN` it also returns `Equal`.
    ///
    /// If the hypotenuse is equidistant from two [`Float`]s with the specified precision, the
    /// [`Float`] with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a
    /// description of the `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets \sqrt{x^2+y^2}+\varepsilon.
    /// $$
    /// - If $\sqrt{x^2+y^2}$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\sqrt{x^2+y^2}$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 \sqrt{x^2+y^2}\rfloor-p+1}$.
    /// - If $\sqrt{x^2+y^2}$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 \sqrt{x^2+y^2}\rfloor-p}$.
    ///
    /// See the [`Float::hypot_float_rational_prec_round`] documentation for information on special
    /// cases, overflow, and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::hypot_float_rational_prec_round_assign`] instead. If you know that your target
    /// precision is the precision of the [`Float`] input, consider using
    /// [`HypotAssign::hypot_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O((n + m) \log (n + m) \log\log (n + m))$
    ///
    /// $M(n, m) = O(n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec, self.significant_bits())`,
    /// and $m$ is `other.significant_bits()`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use malachite_float::Float;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let mut x = Float::from(24);
    /// assert_eq!(
    ///     x.hypot_float_rational_prec_assign(Rational::from_unsigneds(1u8, 3), 5),
    ///     Less
    /// );
    /// assert_eq!(x.to_string(), "24.0");
    ///
    /// let mut x = Float::from(24);
    /// assert_eq!(
    ///     x.hypot_float_rational_prec_assign(Rational::from_unsigneds(1u8, 3), 20),
    ///     Greater
    /// );
    /// assert_eq!(x.to_string(), "24.002319");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn hypot_float_rational_prec_assign(&mut self, other: Rational, prec: u64) -> Ordering {
        let o;
        (*self, o) = hypot_float_rational_float(self, &other, prec, Nearest);
        o
    }

    /// Computes the hypotenuse of a [`Float`] and a [`Rational`], $\sqrt{x^2+y^2}$, in place,
    /// rounding the result to the nearest value of the specified precision, mutating the [`Float`]
    /// in place and taking the [`Rational`] by reference. An [`Ordering`] is returned, indicating
    /// whether the rounded hypotenuse is less than, equal to, or greater than the exact hypotenuse.
    /// Although `NaN`s are not comparable to any [`Float`], whenever this function sets the
    /// [`Float`] to `NaN` it also returns `Equal`.
    ///
    /// If the hypotenuse is equidistant from two [`Float`]s with the specified precision, the
    /// [`Float`] with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a
    /// description of the `Nearest` rounding mode.
    ///
    /// See the [`Float::hypot_float_rational_prec_round`] documentation for information on special
    /// cases, overflow, and underflow.
    #[inline]
    pub fn hypot_float_rational_prec_assign_ref(
        &mut self,
        other: &Rational,
        prec: u64,
    ) -> Ordering {
        let o;
        (*self, o) = hypot_float_rational_float(self, other, prec, Nearest);
        o
    }

    /// Computes the hypotenuse of a [`Float`] and a [`Rational`], $\sqrt{x^2+y^2}$, in place,
    /// rounding the result to the precision of the [`Float`] and with the specified rounding mode,
    /// mutating the [`Float`] in place and taking the [`Rational`] by value. An [`Ordering`] is
    /// returned, indicating whether the rounded hypotenuse is less than, equal to, or greater than
    /// the exact hypotenuse. Although `NaN`s are not comparable to any [`Float`], whenever this
    /// function sets the [`Float`] to `NaN` it also returns `Equal`.
    ///
    /// The output precision is the precision of the input [`Float`]. See [`RoundingMode`] for a
    /// description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \sqrt{x^2+y^2}+\varepsilon.
    /// $$
    /// - If $\sqrt{x^2+y^2}$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\sqrt{x^2+y^2}$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 \sqrt{x^2+y^2}\rfloor-p+1}$.
    /// - If $\sqrt{x^2+y^2}$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 \sqrt{x^2+y^2}\rfloor-p}$.
    ///
    /// See the [`Float::hypot_float_rational_prec_round`] documentation for information on special
    /// cases, overflow, and underflow.
    ///
    /// If you know you'll be using `Nearest`, consider using [`HypotAssign::hypot_assign`] instead.
    /// If you want to specify the output precision, consider using
    /// [`Float::hypot_float_rational_prec_round_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O((n + m) \log (n + m) \log\log (n + m))$
    ///
    /// $M(n, m) = O(n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `self.significant_bits()`, and $m$ is
    /// `other.significant_bits()`.
    ///
    /// # Panics
    /// Panics if `rm` is `Exact` but the hypotenuse cannot be represented exactly with the
    /// precision of the [`Float`].
    ///
    /// # Examples
    /// ```
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let mut x = Float::from(24);
    /// assert_eq!(
    ///     x.hypot_float_rational_round_assign(Rational::from_unsigneds(1u8, 3), Floor),
    ///     Less
    /// );
    /// assert_eq!(x.to_string(), "24.0");
    ///
    /// let mut x = Float::from(24);
    /// assert_eq!(
    ///     x.hypot_float_rational_round_assign(Rational::from_unsigneds(1u8, 3), Ceiling),
    ///     Greater
    /// );
    /// assert_eq!(x.to_string(), "32.0");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn hypot_float_rational_round_assign(
        &mut self,
        other: Rational,
        rm: RoundingMode,
    ) -> Ordering {
        let prec = self.significant_bits();
        let o;
        (*self, o) = hypot_float_rational_float(self, &other, prec, rm);
        o
    }

    /// Computes the hypotenuse of a [`Float`] and a [`Rational`], $\sqrt{x^2+y^2}$, in place,
    /// rounding the result to the precision of the [`Float`] and with the specified rounding mode,
    /// mutating the [`Float`] in place and taking the [`Rational`] by reference. An [`Ordering`] is
    /// returned, indicating whether the rounded hypotenuse is less than, equal to, or greater than
    /// the exact hypotenuse. Although `NaN`s are not comparable to any [`Float`], whenever this
    /// function sets the [`Float`] to `NaN` it also returns `Equal`.
    ///
    /// The output precision is the precision of the input [`Float`]. See [`RoundingMode`] for a
    /// description of the possible rounding modes.
    ///
    /// See the [`Float::hypot_float_rational_prec_round`] documentation for information on special
    /// cases, overflow, and underflow.
    #[inline]
    pub fn hypot_float_rational_round_assign_ref(
        &mut self,
        other: &Rational,
        rm: RoundingMode,
    ) -> Ordering {
        let prec = self.significant_bits();
        let o;
        (*self, o) = hypot_float_rational_float(self, other, prec, rm);
        o
    }
}

impl Hypot<Rational> for Float {
    type Output = Self;

    /// Computes the hypotenuse of a [`Float`] and a [`Rational`], $\sqrt{x^2+y^2}$, taking both by
    /// value.
    ///
    /// If the output has a precision, it is the precision of the [`Float`]. If the hypotenuse is
    /// equidistant from two [`Float`]s with that precision, the [`Float`] with fewer 1s in its
    /// binary expansion is chosen. See [`RoundingMode`] for a description of the `Nearest` rounding
    /// mode.
    ///
    /// See the [`Float::hypot_float_rational_prec_round`] documentation for information on special
    /// cases, overflow, and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::hypot_float_rational_round`] instead. If you want to specify the output precision,
    /// consider using [`Float::hypot_float_rational_prec`]. If you want both of these things,
    /// consider using [`Float::hypot_float_rational_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O((n + m) \log (n + m) \log\log (n + m))$
    ///
    /// $M(n, m) = O(n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `self.significant_bits()`, and $m$ is
    /// `other.significant_bits()`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::arithmetic::traits::Hypot;
    /// use malachite_float::Float;
    /// use malachite_q::Rational;
    ///
    /// assert_eq!(
    ///     Float::from_unsigned_prec(24u8, 100)
    ///         .0
    ///         .hypot(Rational::from_unsigneds(1u8, 3))
    ///         .to_string(),
    ///     "24.002314703192921662278604370809"
    /// );
    /// ```
    #[inline]
    fn hypot(self, other: Rational) -> Self {
        let prec = self.significant_bits();
        hypot_float_rational_float(&self, &other, prec, Nearest).0
    }
}

impl Hypot<&Rational> for Float {
    type Output = Self;

    /// Computes the hypotenuse of a [`Float`] and a [`Rational`], $\sqrt{x^2+y^2}$, taking the
    /// [`Float`] by value and the [`Rational`] by reference.
    ///
    /// If the output has a precision, it is the precision of the [`Float`]. If the hypotenuse is
    /// equidistant from two [`Float`]s with that precision, the [`Float`] with fewer 1s in its
    /// binary expansion is chosen. See [`RoundingMode`] for a description of the `Nearest` rounding
    /// mode.
    ///
    /// See the [`Float::hypot_float_rational_prec_round`] documentation for information on special
    /// cases, overflow, and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::hypot_float_rational_round_val_ref`] instead. If you want to specify the output
    /// precision, consider using [`Float::hypot_float_rational_prec_val_ref`]. If you want both of
    /// these things, consider using [`Float::hypot_float_rational_prec_round_val_ref`].
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O((n + m) \log (n + m) \log\log (n + m))$
    ///
    /// $M(n, m) = O(n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `self.significant_bits()`, and $m$ is
    /// `other.significant_bits()`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::arithmetic::traits::Hypot;
    /// use malachite_float::Float;
    /// use malachite_q::Rational;
    ///
    /// assert_eq!(
    ///     Float::from_unsigned_prec(24u8, 100)
    ///         .0
    ///         .hypot(&Rational::from_unsigneds(1u8, 3))
    ///         .to_string(),
    ///     "24.002314703192921662278604370809"
    /// );
    /// ```
    #[inline]
    fn hypot(self, other: &Rational) -> Self {
        let prec = self.significant_bits();
        hypot_float_rational_float(&self, other, prec, Nearest).0
    }
}

impl Hypot<Rational> for &Float {
    type Output = Float;

    /// Computes the hypotenuse of a [`Float`] and a [`Rational`], $\sqrt{x^2+y^2}$, taking the
    /// [`Float`] by reference and the [`Rational`] by value.
    ///
    /// If the output has a precision, it is the precision of the [`Float`]. If the hypotenuse is
    /// equidistant from two [`Float`]s with that precision, the [`Float`] with fewer 1s in its
    /// binary expansion is chosen. See [`RoundingMode`] for a description of the `Nearest` rounding
    /// mode.
    ///
    /// See the [`Float::hypot_float_rational_prec_round`] documentation for information on special
    /// cases, overflow, and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::hypot_float_rational_round_ref_val`] instead. If you want to specify the output
    /// precision, consider using [`Float::hypot_float_rational_prec_ref_val`]. If you want both of
    /// these things, consider using [`Float::hypot_float_rational_prec_round_ref_val`].
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O((n + m) \log (n + m) \log\log (n + m))$
    ///
    /// $M(n, m) = O(n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `self.significant_bits()`, and $m$ is
    /// `other.significant_bits()`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::arithmetic::traits::Hypot;
    /// use malachite_float::Float;
    /// use malachite_q::Rational;
    ///
    /// assert_eq!(
    ///     (&Float::from_unsigned_prec(24u8, 100).0)
    ///         .hypot(Rational::from_unsigneds(1u8, 3))
    ///         .to_string(),
    ///     "24.002314703192921662278604370809"
    /// );
    /// ```
    #[inline]
    fn hypot(self, other: Rational) -> Float {
        let prec = self.significant_bits();
        hypot_float_rational_float(self, &other, prec, Nearest).0
    }
}

impl Hypot<&Rational> for &Float {
    type Output = Float;

    /// Computes the hypotenuse of a [`Float`] and a [`Rational`], $\sqrt{x^2+y^2}$, taking both by
    /// reference.
    ///
    /// If the output has a precision, it is the precision of the [`Float`]. If the hypotenuse is
    /// equidistant from two [`Float`]s with that precision, the [`Float`] with fewer 1s in its
    /// binary expansion is chosen. See [`RoundingMode`] for a description of the `Nearest` rounding
    /// mode.
    ///
    /// See the [`Float::hypot_float_rational_prec_round`] documentation for information on special
    /// cases, overflow, and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::hypot_float_rational_round_ref_ref`] instead. If you want to specify the output
    /// precision, consider using [`Float::hypot_float_rational_prec_ref_ref`]. If you want both of
    /// these things, consider using [`Float::hypot_float_rational_prec_round_ref_ref`].
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O((n + m) \log (n + m) \log\log (n + m))$
    ///
    /// $M(n, m) = O(n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `self.significant_bits()`, and $m$ is
    /// `other.significant_bits()`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::arithmetic::traits::Hypot;
    /// use malachite_float::Float;
    /// use malachite_q::Rational;
    ///
    /// assert_eq!(
    ///     (&Float::from_unsigned_prec(24u8, 100).0)
    ///         .hypot(&Rational::from_unsigneds(1u8, 3))
    ///         .to_string(),
    ///     "24.002314703192921662278604370809"
    /// );
    /// ```
    #[inline]
    fn hypot(self, other: &Rational) -> Float {
        let prec = self.significant_bits();
        hypot_float_rational_float(self, other, prec, Nearest).0
    }
}

impl HypotAssign<Rational> for Float {
    /// Computes the hypotenuse of a [`Float`] and a [`Rational`], $\sqrt{x^2+y^2}$, mutating the
    /// [`Float`] in place and taking the [`Rational`] by value.
    ///
    /// If the output has a precision, it is the precision of the [`Float`]. If the hypotenuse is
    /// equidistant from two [`Float`]s with that precision, the [`Float`] with fewer 1s in its
    /// binary expansion is chosen. See [`RoundingMode`] for a description of the `Nearest` rounding
    /// mode.
    ///
    /// See the [`Float::hypot_float_rational_prec_round`] documentation for information on special
    /// cases, overflow, and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::hypot_float_rational_round_assign`] instead. If you want to specify the output
    /// precision, consider using [`Float::hypot_float_rational_prec_assign`]. If you want both of
    /// these things, consider using [`Float::hypot_float_rational_prec_round_assign`].
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O((n + m) \log (n + m) \log\log (n + m))$
    ///
    /// $M(n, m) = O(n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `self.significant_bits()`, and $m$ is
    /// `other.significant_bits()`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::arithmetic::traits::HypotAssign;
    /// use malachite_float::Float;
    /// use malachite_q::Rational;
    ///
    /// let mut x = Float::from_unsigned_prec(24u8, 100).0;
    /// x.hypot_assign(Rational::from_unsigneds(1u8, 3));
    /// assert_eq!(x.to_string(), "24.002314703192921662278604370809");
    /// ```
    #[inline]
    fn hypot_assign(&mut self, other: Rational) {
        let prec = self.significant_bits();
        *self = hypot_float_rational_float(self, &other, prec, Nearest).0;
    }
}

impl HypotAssign<&Rational> for Float {
    /// Computes the hypotenuse of a [`Float`] and a [`Rational`], $\sqrt{x^2+y^2}$, mutating the
    /// [`Float`] in place and taking the [`Rational`] by reference.
    ///
    /// If the output has a precision, it is the precision of the [`Float`]. If the hypotenuse is
    /// equidistant from two [`Float`]s with that precision, the [`Float`] with fewer 1s in its
    /// binary expansion is chosen. See [`RoundingMode`] for a description of the `Nearest` rounding
    /// mode.
    ///
    /// See the [`Float::hypot_float_rational_prec_round`] documentation for information on special
    /// cases, overflow, and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::hypot_float_rational_round_assign_ref`] instead. If you want to specify the output
    /// precision, consider using [`Float::hypot_float_rational_prec_assign_ref`]. If you want both
    /// of these things, consider using [`Float::hypot_float_rational_prec_round_assign_ref`].
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O((n + m) \log (n + m) \log\log (n + m))$
    ///
    /// $M(n, m) = O(n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `self.significant_bits()`, and $m$ is
    /// `other.significant_bits()`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::arithmetic::traits::HypotAssign;
    /// use malachite_float::Float;
    /// use malachite_q::Rational;
    ///
    /// let mut x = Float::from_unsigned_prec(24u8, 100).0;
    /// x.hypot_assign(&Rational::from_unsigneds(1u8, 3));
    /// assert_eq!(x.to_string(), "24.002314703192921662278604370809");
    /// ```
    #[inline]
    fn hypot_assign(&mut self, other: &Rational) {
        let prec = self.significant_bits();
        *self = hypot_float_rational_float(self, other, prec, Nearest).0;
    }
}
