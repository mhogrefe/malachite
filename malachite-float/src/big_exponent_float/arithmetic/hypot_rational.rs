// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::big_exponent_float::InnerBigExponentFloat::{Finite, Infinity, NaN, Zero};
use crate::big_exponent_float::arithmetic::add::{add_helper, significand_prec};
use alloc::borrow::Cow;
use core::cmp::Ordering::{self, *};
use core::cmp::{max, min};
use malachite_base::num::arithmetic::traits::{Abs, PowerOf2, ShrRound, Square};
use malachite_base::num::basic::traits::{
    Infinity as InfinityTrait, NaN as NaNTrait, One, Zero as ZeroTrait,
};
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::integer::Integer;
use malachite_nz::natural::Natural;
use malachite_q::Rational;

// sqrt(x^2 + q^2) for a `BigExponentFloat` x and a `Rational` q, rounded to `prec` bits with `rm`.
//
// The value is the square root of the `Rational` x^2 + q^2, but x is never converted to a
// `Rational` when its exponent is far from q's, since the `Rational` would then be as long as the
// exponent difference. Instead:
// - If x is far above q, the result rounds as x plus an offset below the last bit that matters, as
//   in `BigExponentFloat::hypot_prec_round`.
// - If x is far below q, x is replaced by a power of 2 that is small enough that the replacement
//   cannot change the rounding: q = n/d is either a rounding boundary, so that any small enough
//   positive perturbation rounds the same way, or at least 2^min(0, t) / d from every boundary,
//   where the boundaries are the multiples of 2^t.
// - Otherwise the exponents of x and q differ by O(prec + q.significant_bits()), and so x^2 + q^2
//   is formed exactly.
pub(crate) fn hypot_big_exponent_float_rational_helper(
    x: &BigExponentFloat,
    q: &Rational,
    prec: u64,
    rm: RoundingMode,
) -> (BigExponentFloat, Ordering) {
    assert_ne!(prec, 0);
    let (e, significand) = match x {
        BigExponentFloat(NaN) => return (BigExponentFloat::NAN, Equal),
        BigExponentFloat(Infinity { .. }) => return (BigExponentFloat::INFINITY, Equal),
        BigExponentFloat(Zero) => {
            return BigExponentFloat::from_rational_prec_round(q.abs(), prec, rm);
        }
        BigExponentFloat(Finite {
            exponent,
            significand,
            ..
        }) => (exponent, significand),
    };
    if *q == 0u32 {
        return x.clone().abs().round_to_prec_round(prec, rm);
    }
    // |q| lies in [2^(f - 1), 2^f).
    let f = Integer::from(q.floor_log_base_2_abs() + 1);
    // x is far above q: x^2 + q^2 < x^2 + 2^(2f) <= x^2 + 2^(2e - p), so the result exceeds |x| by
    // less than 2^(e - p), which is no more than the spacing of |x|'s bits or of the rounding
    // boundaries.
    let p = Integer::from(max(significand_prec(significand), prec + 1));
    if (&f << 1u32) <= (e << 1u32) - &p {
        let offset = BigExponentFloat::from_parts(true, e - p, Natural::ONE);
        return add_helper(
            Cow::Owned(x.clone().abs()),
            Cow::Owned(offset),
            false,
            Some((prec, rm)),
        );
    }
    // x is far below q: the boundaries are the multiples of 2^t, and x^2 / (2|q|) < 2^(2e - f).
    let t = &f - Integer::from(prec) - Integer::ONE;
    let bound = min(t, Integer::ZERO) - Integer::from(q.denominator_ref().significant_bits());
    let x_squared = if (e << 1u32) - &f <= bound {
        // Replace x by 2^(k - 1), with 2k - f <= bound.
        let k = i64::exact_from(&(f + bound).shr_round(1u32, Floor).0);
        Rational::power_of_2((k - 1) << 1)
    } else {
        Rational::exact_from(x).square()
    };
    BigExponentFloat::sqrt_rational_prec_round(x_squared + q.square(), prec, rm)
}

// sqrt(x^2 + y^2) for `Rational`s x and y, rounded to `prec` bits with `rm`.
pub(crate) fn hypot_rational_helper(
    x: &Rational,
    y: &Rational,
    prec: u64,
    rm: RoundingMode,
) -> (BigExponentFloat, Ordering) {
    assert_ne!(prec, 0);
    BigExponentFloat::sqrt_rational_prec_round(x.square() + y.square(), prec, rm)
}

impl BigExponentFloat {
    /// Computes the hypotenuse of two [`Rational`]s, $\sqrt{x^2+y^2}$, rounding the result to the
    /// specified precision and with the specified rounding mode, and returning the result as a
    /// [`BigExponentFloat`]. Both [`Rational`]s are taken by value. An [`Ordering`] is also
    /// returned, indicating whether the rounded hypotenuse is less than, equal to, or greater than
    /// the exact hypotenuse.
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
    /// Unlike its [`Float`](crate::Float) counterpart, this function never overflows or underflows.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::hypot_rational_prec`] instead.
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
    /// use malachite_float::BigExponentFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let (hypot, o) = BigExponentFloat::hypot_rational_prec_round(
    ///     Rational::from_unsigneds(1u8, 3),
    ///     Rational::from_unsigneds(1u8, 5),
    ///     20,
    ///     Floor,
    /// );
    /// assert_eq!(hypot.to_string(), "0.3887300");
    /// assert_eq!(o, Less);
    ///
    /// let (hypot, o) = BigExponentFloat::hypot_rational_prec_round(
    ///     Rational::from_unsigneds(1u8, 3),
    ///     Rational::from_unsigneds(1u8, 5),
    ///     20,
    ///     Ceiling,
    /// );
    /// assert_eq!(hypot.to_string(), "0.38873053");
    /// assert_eq!(o, Greater);
    ///
    /// let (hypot, o) = BigExponentFloat::hypot_rational_prec_round(
    ///     Rational::from_unsigneds(1u8, 3),
    ///     Rational::from_unsigneds(1u8, 5),
    ///     20,
    ///     Nearest,
    /// );
    /// assert_eq!(hypot.to_string(), "0.3887300");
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
        hypot_rational_helper(&x, &y, prec, rm)
    }

    /// Computes the hypotenuse of two [`Rational`]s, $\sqrt{x^2+y^2}$, rounding the result to the
    /// specified precision and with the specified rounding mode, and returning the result as a
    /// [`BigExponentFloat`]. The first [`Rational`] is taken by value and the second by reference.
    /// An [`Ordering`] is also returned, indicating whether the rounded hypotenuse is less than,
    /// equal to, or greater than the exact hypotenuse.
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
    /// Unlike its [`Float`](crate::Float) counterpart, this function never overflows or underflows.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::hypot_rational_prec_val_ref`] instead.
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
    /// use malachite_float::BigExponentFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let (hypot, o) = BigExponentFloat::hypot_rational_prec_round_val_ref(
    ///     Rational::from_unsigneds(1u8, 3),
    ///     &Rational::from_unsigneds(1u8, 5),
    ///     20,
    ///     Floor,
    /// );
    /// assert_eq!(hypot.to_string(), "0.3887300");
    /// assert_eq!(o, Less);
    ///
    /// let (hypot, o) = BigExponentFloat::hypot_rational_prec_round_val_ref(
    ///     Rational::from_unsigneds(1u8, 3),
    ///     &Rational::from_unsigneds(1u8, 5),
    ///     20,
    ///     Ceiling,
    /// );
    /// assert_eq!(hypot.to_string(), "0.38873053");
    /// assert_eq!(o, Greater);
    ///
    /// let (hypot, o) = BigExponentFloat::hypot_rational_prec_round_val_ref(
    ///     Rational::from_unsigneds(1u8, 3),
    ///     &Rational::from_unsigneds(1u8, 5),
    ///     20,
    ///     Nearest,
    /// );
    /// assert_eq!(hypot.to_string(), "0.3887300");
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
        hypot_rational_helper(&x, y, prec, rm)
    }

    /// Computes the hypotenuse of two [`Rational`]s, $\sqrt{x^2+y^2}$, rounding the result to the
    /// specified precision and with the specified rounding mode, and returning the result as a
    /// [`BigExponentFloat`]. The first [`Rational`] is taken by reference and the second by value.
    /// An [`Ordering`] is also returned, indicating whether the rounded hypotenuse is less than,
    /// equal to, or greater than the exact hypotenuse.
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
    /// Unlike its [`Float`](crate::Float) counterpart, this function never overflows or underflows.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::hypot_rational_prec_ref_val`] instead.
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
    /// use malachite_float::BigExponentFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let (hypot, o) = BigExponentFloat::hypot_rational_prec_round_ref_val(
    ///     &Rational::from_unsigneds(1u8, 3),
    ///     Rational::from_unsigneds(1u8, 5),
    ///     20,
    ///     Floor,
    /// );
    /// assert_eq!(hypot.to_string(), "0.3887300");
    /// assert_eq!(o, Less);
    ///
    /// let (hypot, o) = BigExponentFloat::hypot_rational_prec_round_ref_val(
    ///     &Rational::from_unsigneds(1u8, 3),
    ///     Rational::from_unsigneds(1u8, 5),
    ///     20,
    ///     Ceiling,
    /// );
    /// assert_eq!(hypot.to_string(), "0.38873053");
    /// assert_eq!(o, Greater);
    ///
    /// let (hypot, o) = BigExponentFloat::hypot_rational_prec_round_ref_val(
    ///     &Rational::from_unsigneds(1u8, 3),
    ///     Rational::from_unsigneds(1u8, 5),
    ///     20,
    ///     Nearest,
    /// );
    /// assert_eq!(hypot.to_string(), "0.3887300");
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
        hypot_rational_helper(x, &y, prec, rm)
    }

    /// Computes the hypotenuse of two [`Rational`]s, $\sqrt{x^2+y^2}$, rounding the result to the
    /// specified precision and with the specified rounding mode, and returning the result as a
    /// [`BigExponentFloat`]. Both [`Rational`]s are taken by reference. An [`Ordering`] is also
    /// returned, indicating whether the rounded hypotenuse is less than, equal to, or greater than
    /// the exact hypotenuse.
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
    /// Unlike its [`Float`](crate::Float) counterpart, this function never overflows or underflows.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::hypot_rational_prec_ref_ref`] instead.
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
    /// use malachite_float::BigExponentFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let (hypot, o) = BigExponentFloat::hypot_rational_prec_round_ref_ref(
    ///     &Rational::from_unsigneds(1u8, 3),
    ///     &Rational::from_unsigneds(1u8, 5),
    ///     20,
    ///     Floor,
    /// );
    /// assert_eq!(hypot.to_string(), "0.3887300");
    /// assert_eq!(o, Less);
    ///
    /// let (hypot, o) = BigExponentFloat::hypot_rational_prec_round_ref_ref(
    ///     &Rational::from_unsigneds(1u8, 3),
    ///     &Rational::from_unsigneds(1u8, 5),
    ///     20,
    ///     Ceiling,
    /// );
    /// assert_eq!(hypot.to_string(), "0.38873053");
    /// assert_eq!(o, Greater);
    ///
    /// let (hypot, o) = BigExponentFloat::hypot_rational_prec_round_ref_ref(
    ///     &Rational::from_unsigneds(1u8, 3),
    ///     &Rational::from_unsigneds(1u8, 5),
    ///     20,
    ///     Nearest,
    /// );
    /// assert_eq!(hypot.to_string(), "0.3887300");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn hypot_rational_prec_round_ref_ref(
        x: &Rational,
        y: &Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        hypot_rational_helper(x, y, prec, rm)
    }

    /// Computes the hypotenuse of two [`Rational`]s, $\sqrt{x^2+y^2}$, rounding the result to the
    /// nearest value of the specified precision, and returning the result as a
    /// [`BigExponentFloat`]. Both [`Rational`]s are taken by value. An [`Ordering`] is also
    /// returned, indicating whether the rounded hypotenuse is less than, equal to, or greater than
    /// the exact hypotenuse.
    ///
    /// If the hypotenuse is equidistant from two [`BigExponentFloat`]s with the specified
    /// precision, the [`BigExponentFloat`] with fewer 1s in its binary expansion is chosen. See
    /// [`RoundingMode`] for a description of the `Nearest` rounding mode.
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
    /// Unlike its [`Float`](crate::Float) counterpart, this function never overflows or underflows.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::hypot_rational_prec_round`] instead.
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
    /// use malachite_float::BigExponentFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let (hypot, o) = BigExponentFloat::hypot_rational_prec(
    ///     Rational::from_unsigneds(1u8, 3),
    ///     Rational::from_unsigneds(1u8, 5),
    ///     5,
    /// );
    /// assert_eq!(hypot.to_string(), "0.391");
    /// assert_eq!(o, Greater);
    ///
    /// let (hypot, o) = BigExponentFloat::hypot_rational_prec(
    ///     Rational::from_unsigneds(1u8, 3),
    ///     Rational::from_unsigneds(1u8, 5),
    ///     20,
    /// );
    /// assert_eq!(hypot.to_string(), "0.3887300");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn hypot_rational_prec(x: Rational, y: Rational, prec: u64) -> (Self, Ordering) {
        Self::hypot_rational_prec_round_ref_ref(&x, &y, prec, Nearest)
    }

    /// Computes the hypotenuse of two [`Rational`]s, $\sqrt{x^2+y^2}$, rounding the result to the
    /// nearest value of the specified precision, and returning the result as a
    /// [`BigExponentFloat`]. The first [`Rational`] is taken by value and the second by reference.
    /// An [`Ordering`] is also returned, indicating whether the rounded hypotenuse is less than,
    /// equal to, or greater than the exact hypotenuse.
    ///
    /// If the hypotenuse is equidistant from two [`BigExponentFloat`]s with the specified
    /// precision, the [`BigExponentFloat`] with fewer 1s in its binary expansion is chosen. See
    /// [`RoundingMode`] for a description of the `Nearest` rounding mode.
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
    /// Unlike its [`Float`](crate::Float) counterpart, this function never overflows or underflows.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::hypot_rational_prec_round_val_ref`] instead.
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
    /// use malachite_float::BigExponentFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let (hypot, o) = BigExponentFloat::hypot_rational_prec_val_ref(
    ///     Rational::from_unsigneds(1u8, 3),
    ///     &Rational::from_unsigneds(1u8, 5),
    ///     5,
    /// );
    /// assert_eq!(hypot.to_string(), "0.391");
    /// assert_eq!(o, Greater);
    ///
    /// let (hypot, o) = BigExponentFloat::hypot_rational_prec_val_ref(
    ///     Rational::from_unsigneds(1u8, 3),
    ///     &Rational::from_unsigneds(1u8, 5),
    ///     20,
    /// );
    /// assert_eq!(hypot.to_string(), "0.3887300");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn hypot_rational_prec_val_ref(x: Rational, y: &Rational, prec: u64) -> (Self, Ordering) {
        Self::hypot_rational_prec_round_ref_ref(&x, y, prec, Nearest)
    }

    /// Computes the hypotenuse of two [`Rational`]s, $\sqrt{x^2+y^2}$, rounding the result to the
    /// nearest value of the specified precision, and returning the result as a
    /// [`BigExponentFloat`]. The first [`Rational`] is taken by reference and the second by value.
    /// An [`Ordering`] is also returned, indicating whether the rounded hypotenuse is less than,
    /// equal to, or greater than the exact hypotenuse.
    ///
    /// If the hypotenuse is equidistant from two [`BigExponentFloat`]s with the specified
    /// precision, the [`BigExponentFloat`] with fewer 1s in its binary expansion is chosen. See
    /// [`RoundingMode`] for a description of the `Nearest` rounding mode.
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
    /// Unlike its [`Float`](crate::Float) counterpart, this function never overflows or underflows.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::hypot_rational_prec_round_ref_val`] instead.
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
    /// use malachite_float::BigExponentFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let (hypot, o) = BigExponentFloat::hypot_rational_prec_ref_val(
    ///     &Rational::from_unsigneds(1u8, 3),
    ///     Rational::from_unsigneds(1u8, 5),
    ///     5,
    /// );
    /// assert_eq!(hypot.to_string(), "0.391");
    /// assert_eq!(o, Greater);
    ///
    /// let (hypot, o) = BigExponentFloat::hypot_rational_prec_ref_val(
    ///     &Rational::from_unsigneds(1u8, 3),
    ///     Rational::from_unsigneds(1u8, 5),
    ///     20,
    /// );
    /// assert_eq!(hypot.to_string(), "0.3887300");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn hypot_rational_prec_ref_val(x: &Rational, y: Rational, prec: u64) -> (Self, Ordering) {
        Self::hypot_rational_prec_round_ref_ref(x, &y, prec, Nearest)
    }

    /// Computes the hypotenuse of two [`Rational`]s, $\sqrt{x^2+y^2}$, rounding the result to the
    /// nearest value of the specified precision, and returning the result as a
    /// [`BigExponentFloat`]. Both [`Rational`]s are taken by reference. An [`Ordering`] is also
    /// returned, indicating whether the rounded hypotenuse is less than, equal to, or greater than
    /// the exact hypotenuse.
    ///
    /// If the hypotenuse is equidistant from two [`BigExponentFloat`]s with the specified
    /// precision, the [`BigExponentFloat`] with fewer 1s in its binary expansion is chosen. See
    /// [`RoundingMode`] for a description of the `Nearest` rounding mode.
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
    /// Unlike its [`Float`](crate::Float) counterpart, this function never overflows or underflows.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::hypot_rational_prec_round_ref_ref`] instead.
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
    /// use malachite_float::BigExponentFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let (hypot, o) = BigExponentFloat::hypot_rational_prec_ref_ref(
    ///     &Rational::from_unsigneds(1u8, 3),
    ///     &Rational::from_unsigneds(1u8, 5),
    ///     5,
    /// );
    /// assert_eq!(hypot.to_string(), "0.391");
    /// assert_eq!(o, Greater);
    ///
    /// let (hypot, o) = BigExponentFloat::hypot_rational_prec_ref_ref(
    ///     &Rational::from_unsigneds(1u8, 3),
    ///     &Rational::from_unsigneds(1u8, 5),
    ///     20,
    /// );
    /// assert_eq!(hypot.to_string(), "0.3887300");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn hypot_rational_prec_ref_ref(x: &Rational, y: &Rational, prec: u64) -> (Self, Ordering) {
        Self::hypot_rational_prec_round_ref_ref(x, y, prec, Nearest)
    }

    /// Computes the hypotenuse of a [`BigExponentFloat`] and a [`Rational`], $\sqrt{x^2+y^2}$,
    /// rounding the result to the specified precision and with the specified rounding mode. The
    /// [`BigExponentFloat`] and the [`Rational`] are both taken by value. An [`Ordering`] is also
    /// returned, indicating whether the rounded hypotenuse is less than, equal to, or greater than
    /// the exact hypotenuse. Although `NaN`s are not comparable to any [`BigExponentFloat`],
    /// whenever this function returns a `NaN` it also returns `Equal`.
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
    /// Special cases:
    /// - $f(\text{NaN},y,p,m)=\text{NaN}$
    /// - $f(\pm\infty,y,p,m)=\infty$
    /// - $f(0,0,p,m)=0$
    ///
    /// Unlike [its `Float` counterpart](crate::Float::hypot_float_rational_prec_round), this
    /// function accepts a [`BigExponentFloat`] with any exponent, and never overflows or
    /// underflows. A [`BigExponentFloat`] far below or far above the [`Rational`] is never
    /// converted to a [`Rational`].
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::hypot_big_exponent_float_rational_prec`] instead.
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
    /// use malachite_float::BigExponentFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let (hypot, o) = BigExponentFloat::from(24).hypot_big_exponent_float_rational_prec_round(
    ///     Rational::from_unsigneds(1u8, 3),
    ///     20,
    ///     Floor,
    /// );
    /// assert_eq!(hypot.to_string(), "24.002289");
    /// assert_eq!(o, Less);
    ///
    /// let (hypot, o) = BigExponentFloat::from(24).hypot_big_exponent_float_rational_prec_round(
    ///     Rational::from_unsigneds(1u8, 3),
    ///     20,
    ///     Ceiling,
    /// );
    /// assert_eq!(hypot.to_string(), "24.00232");
    /// assert_eq!(o, Greater);
    ///
    /// let (hypot, o) = BigExponentFloat::from(24).hypot_big_exponent_float_rational_prec_round(
    ///     Rational::from_unsigneds(1u8, 3),
    ///     20,
    ///     Nearest,
    /// );
    /// assert_eq!(hypot.to_string(), "24.00232");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn hypot_big_exponent_float_rational_prec_round(
        self,
        other: Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        hypot_big_exponent_float_rational_helper(&self, &other, prec, rm)
    }

    /// Computes the hypotenuse of a [`BigExponentFloat`] and a [`Rational`], $\sqrt{x^2+y^2}$,
    /// rounding the result to the specified precision and with the specified rounding mode. The
    /// [`BigExponentFloat`] is taken by value and the [`Rational`] by reference. An [`Ordering`] is
    /// also returned, indicating whether the rounded hypotenuse is less than, equal to, or greater
    /// than the exact hypotenuse. Although `NaN`s are not comparable to any [`BigExponentFloat`],
    /// whenever this function returns a `NaN` it also returns `Equal`.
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
    /// Special cases:
    /// - $f(\text{NaN},y,p,m)=\text{NaN}$
    /// - $f(\pm\infty,y,p,m)=\infty$
    /// - $f(0,0,p,m)=0$
    ///
    /// Unlike [its `Float` counterpart](crate::Float::hypot_float_rational_prec_round), this
    /// function accepts a [`BigExponentFloat`] with any exponent, and never overflows or
    /// underflows. A [`BigExponentFloat`] far below or far above the [`Rational`] is never
    /// converted to a [`Rational`].
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::hypot_big_exponent_float_rational_prec_val_ref`] instead.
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
    /// use malachite_float::BigExponentFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let (hypot, o) = BigExponentFloat::from(24)
    ///     .hypot_big_exponent_float_rational_prec_round_val_ref(
    ///         &Rational::from_unsigneds(1u8, 3),
    ///         20,
    ///         Floor,
    ///     );
    /// assert_eq!(hypot.to_string(), "24.002289");
    /// assert_eq!(o, Less);
    ///
    /// let (hypot, o) = BigExponentFloat::from(24)
    ///     .hypot_big_exponent_float_rational_prec_round_val_ref(
    ///         &Rational::from_unsigneds(1u8, 3),
    ///         20,
    ///         Ceiling,
    ///     );
    /// assert_eq!(hypot.to_string(), "24.00232");
    /// assert_eq!(o, Greater);
    ///
    /// let (hypot, o) = BigExponentFloat::from(24)
    ///     .hypot_big_exponent_float_rational_prec_round_val_ref(
    ///         &Rational::from_unsigneds(1u8, 3),
    ///         20,
    ///         Nearest,
    ///     );
    /// assert_eq!(hypot.to_string(), "24.00232");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn hypot_big_exponent_float_rational_prec_round_val_ref(
        self,
        other: &Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        hypot_big_exponent_float_rational_helper(&self, other, prec, rm)
    }

    /// Computes the hypotenuse of a [`BigExponentFloat`] and a [`Rational`], $\sqrt{x^2+y^2}$,
    /// rounding the result to the specified precision and with the specified rounding mode. The
    /// [`BigExponentFloat`] is taken by reference and the [`Rational`] by value. An [`Ordering`] is
    /// also returned, indicating whether the rounded hypotenuse is less than, equal to, or greater
    /// than the exact hypotenuse. Although `NaN`s are not comparable to any [`BigExponentFloat`],
    /// whenever this function returns a `NaN` it also returns `Equal`.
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
    /// Special cases:
    /// - $f(\text{NaN},y,p,m)=\text{NaN}$
    /// - $f(\pm\infty,y,p,m)=\infty$
    /// - $f(0,0,p,m)=0$
    ///
    /// Unlike [its `Float` counterpart](crate::Float::hypot_float_rational_prec_round), this
    /// function accepts a [`BigExponentFloat`] with any exponent, and never overflows or
    /// underflows. A [`BigExponentFloat`] far below or far above the [`Rational`] is never
    /// converted to a [`Rational`].
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::hypot_big_exponent_float_rational_prec_ref_val`] instead.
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
    /// use malachite_float::BigExponentFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let (hypot, o) = (&BigExponentFloat::from(24))
    ///     .hypot_big_exponent_float_rational_prec_round_ref_val(
    ///         Rational::from_unsigneds(1u8, 3),
    ///         20,
    ///         Floor,
    ///     );
    /// assert_eq!(hypot.to_string(), "24.002289");
    /// assert_eq!(o, Less);
    ///
    /// let (hypot, o) = (&BigExponentFloat::from(24))
    ///     .hypot_big_exponent_float_rational_prec_round_ref_val(
    ///         Rational::from_unsigneds(1u8, 3),
    ///         20,
    ///         Ceiling,
    ///     );
    /// assert_eq!(hypot.to_string(), "24.00232");
    /// assert_eq!(o, Greater);
    ///
    /// let (hypot, o) = (&BigExponentFloat::from(24))
    ///     .hypot_big_exponent_float_rational_prec_round_ref_val(
    ///         Rational::from_unsigneds(1u8, 3),
    ///         20,
    ///         Nearest,
    ///     );
    /// assert_eq!(hypot.to_string(), "24.00232");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn hypot_big_exponent_float_rational_prec_round_ref_val(
        &self,
        other: Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        hypot_big_exponent_float_rational_helper(self, &other, prec, rm)
    }

    /// Computes the hypotenuse of a [`BigExponentFloat`] and a [`Rational`], $\sqrt{x^2+y^2}$,
    /// rounding the result to the specified precision and with the specified rounding mode. The
    /// [`BigExponentFloat`] and the [`Rational`] are both taken by reference. An [`Ordering`] is
    /// also returned, indicating whether the rounded hypotenuse is less than, equal to, or greater
    /// than the exact hypotenuse. Although `NaN`s are not comparable to any [`BigExponentFloat`],
    /// whenever this function returns a `NaN` it also returns `Equal`.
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
    /// Special cases:
    /// - $f(\text{NaN},y,p,m)=\text{NaN}$
    /// - $f(\pm\infty,y,p,m)=\infty$
    /// - $f(0,0,p,m)=0$
    ///
    /// Unlike [its `Float` counterpart](crate::Float::hypot_float_rational_prec_round), this
    /// function accepts a [`BigExponentFloat`] with any exponent, and never overflows or
    /// underflows. A [`BigExponentFloat`] far below or far above the [`Rational`] is never
    /// converted to a [`Rational`].
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::hypot_big_exponent_float_rational_prec_ref_ref`] instead.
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
    /// use malachite_float::BigExponentFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let (hypot, o) = (&BigExponentFloat::from(24))
    ///     .hypot_big_exponent_float_rational_prec_round_ref_ref(
    ///         &Rational::from_unsigneds(1u8, 3),
    ///         20,
    ///         Floor,
    ///     );
    /// assert_eq!(hypot.to_string(), "24.002289");
    /// assert_eq!(o, Less);
    ///
    /// let (hypot, o) = (&BigExponentFloat::from(24))
    ///     .hypot_big_exponent_float_rational_prec_round_ref_ref(
    ///         &Rational::from_unsigneds(1u8, 3),
    ///         20,
    ///         Ceiling,
    ///     );
    /// assert_eq!(hypot.to_string(), "24.00232");
    /// assert_eq!(o, Greater);
    ///
    /// let (hypot, o) = (&BigExponentFloat::from(24))
    ///     .hypot_big_exponent_float_rational_prec_round_ref_ref(
    ///         &Rational::from_unsigneds(1u8, 3),
    ///         20,
    ///         Nearest,
    ///     );
    /// assert_eq!(hypot.to_string(), "24.00232");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn hypot_big_exponent_float_rational_prec_round_ref_ref(
        &self,
        other: &Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        hypot_big_exponent_float_rational_helper(self, other, prec, rm)
    }

    /// Computes the hypotenuse of a [`BigExponentFloat`] and a [`Rational`], $\sqrt{x^2+y^2}$, in
    /// place, rounding the result to the specified precision and with the specified rounding mode,
    /// mutating the [`BigExponentFloat`] in place and taking the [`Rational`] by value. An
    /// [`Ordering`] is returned, indicating whether the rounded hypotenuse is less than, equal to,
    /// or greater than the exact hypotenuse. Although `NaN`s are not comparable to any
    /// [`BigExponentFloat`], whenever this function sets the [`BigExponentFloat`] to `NaN` it also
    /// returns `Equal`.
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
    /// Special cases:
    /// - $f(\text{NaN},y,p,m)=\text{NaN}$
    /// - $f(\pm\infty,y,p,m)=\infty$
    /// - $f(0,0,p,m)=0$
    ///
    /// Unlike [its `Float` counterpart](crate::Float::hypot_float_rational_prec_round), this
    /// function accepts a [`BigExponentFloat`] with any exponent, and never overflows or
    /// underflows. A [`BigExponentFloat`] far below or far above the [`Rational`] is never
    /// converted to a [`Rational`].
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::hypot_big_exponent_float_rational_prec_assign`] instead.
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
    /// use malachite_float::BigExponentFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let mut x = BigExponentFloat::from(24);
    /// assert_eq!(
    ///     x.hypot_big_exponent_float_rational_prec_round_assign(
    ///         Rational::from_unsigneds(1u8, 3),
    ///         20,
    ///         Floor
    ///     ),
    ///     Less
    /// );
    /// assert_eq!(x.to_string(), "24.002289");
    ///
    /// let mut x = BigExponentFloat::from(24);
    /// assert_eq!(
    ///     x.hypot_big_exponent_float_rational_prec_round_assign(
    ///         Rational::from_unsigneds(1u8, 3),
    ///         20,
    ///         Ceiling
    ///     ),
    ///     Greater
    /// );
    /// assert_eq!(x.to_string(), "24.00232");
    ///
    /// let mut x = BigExponentFloat::from(24);
    /// assert_eq!(
    ///     x.hypot_big_exponent_float_rational_prec_round_assign(
    ///         Rational::from_unsigneds(1u8, 3),
    ///         20,
    ///         Nearest
    ///     ),
    ///     Greater
    /// );
    /// assert_eq!(x.to_string(), "24.00232");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn hypot_big_exponent_float_rational_prec_round_assign(
        &mut self,
        other: Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> Ordering {
        let o;
        (*self, o) = hypot_big_exponent_float_rational_helper(self, &other, prec, rm);
        o
    }

    /// Computes the hypotenuse of a [`BigExponentFloat`] and a [`Rational`], $\sqrt{x^2+y^2}$, in
    /// place, rounding the result to the specified precision and with the specified rounding mode,
    /// mutating the [`BigExponentFloat`] in place and taking the [`Rational`] by reference. An
    /// [`Ordering`] is returned, indicating whether the rounded hypotenuse is less than, equal to,
    /// or greater than the exact hypotenuse. Although `NaN`s are not comparable to any
    /// [`BigExponentFloat`], whenever this function sets the [`BigExponentFloat`] to `NaN` it also
    /// returns `Equal`.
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
    /// Special cases:
    /// - $f(\text{NaN},y,p,m)=\text{NaN}$
    /// - $f(\pm\infty,y,p,m)=\infty$
    /// - $f(0,0,p,m)=0$
    ///
    /// Unlike [its `Float` counterpart](crate::Float::hypot_float_rational_prec_round), this
    /// function accepts a [`BigExponentFloat`] with any exponent, and never overflows or
    /// underflows. A [`BigExponentFloat`] far below or far above the [`Rational`] is never
    /// converted to a [`Rational`].
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::hypot_big_exponent_float_rational_prec_assign_ref`] instead.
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
    /// use malachite_float::BigExponentFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let mut x = BigExponentFloat::from(24);
    /// assert_eq!(
    ///     x.hypot_big_exponent_float_rational_prec_round_assign_ref(
    ///         &Rational::from_unsigneds(1u8, 3),
    ///         20,
    ///         Floor
    ///     ),
    ///     Less
    /// );
    /// assert_eq!(x.to_string(), "24.002289");
    ///
    /// let mut x = BigExponentFloat::from(24);
    /// assert_eq!(
    ///     x.hypot_big_exponent_float_rational_prec_round_assign_ref(
    ///         &Rational::from_unsigneds(1u8, 3),
    ///         20,
    ///         Ceiling
    ///     ),
    ///     Greater
    /// );
    /// assert_eq!(x.to_string(), "24.00232");
    ///
    /// let mut x = BigExponentFloat::from(24);
    /// assert_eq!(
    ///     x.hypot_big_exponent_float_rational_prec_round_assign_ref(
    ///         &Rational::from_unsigneds(1u8, 3),
    ///         20,
    ///         Nearest
    ///     ),
    ///     Greater
    /// );
    /// assert_eq!(x.to_string(), "24.00232");
    /// ```
    #[inline]
    pub fn hypot_big_exponent_float_rational_prec_round_assign_ref(
        &mut self,
        other: &Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> Ordering {
        let o;
        (*self, o) = hypot_big_exponent_float_rational_helper(self, other, prec, rm);
        o
    }

    /// Computes the hypotenuse of a [`BigExponentFloat`] and a [`Rational`], $\sqrt{x^2+y^2}$,
    /// rounding the result to the nearest value of the specified precision. The
    /// [`BigExponentFloat`] and the [`Rational`] are both taken by value. An [`Ordering`] is also
    /// returned, indicating whether the rounded hypotenuse is less than, equal to, or greater than
    /// the exact hypotenuse. Although `NaN`s are not comparable to any [`BigExponentFloat`],
    /// whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// If the hypotenuse is equidistant from two [`BigExponentFloat`]s with the specified
    /// precision, the [`BigExponentFloat`] with fewer 1s in its binary expansion is chosen. See
    /// [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p) = \sqrt{x^2+y^2}+\varepsilon.
    /// $$
    /// - If $\sqrt{x^2+y^2}$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\sqrt{x^2+y^2}$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   \sqrt{x^2+y^2}\rfloor-p}$.
    ///
    /// Special cases:
    /// - $f(\text{NaN},y,p,m)=\text{NaN}$
    /// - $f(\pm\infty,y,p,m)=\infty$
    /// - $f(0,0,p,m)=0$
    ///
    /// Unlike [its `Float` counterpart](crate::Float::hypot_float_rational_prec_round), this
    /// function accepts a [`BigExponentFloat`] with any exponent, and never overflows or
    /// underflows. A [`BigExponentFloat`] far below or far above the [`Rational`] is never
    /// converted to a [`Rational`].
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::hypot_big_exponent_float_rational_prec_round`] instead.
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
    /// use malachite_float::BigExponentFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let (hypot, o) = BigExponentFloat::from(24)
    ///     .hypot_big_exponent_float_rational_prec(Rational::from_unsigneds(1u8, 3), 5);
    /// assert_eq!(hypot.to_string(), "24.0");
    /// assert_eq!(o, Less);
    ///
    /// let (hypot, o) = BigExponentFloat::from(24)
    ///     .hypot_big_exponent_float_rational_prec(Rational::from_unsigneds(1u8, 3), 20);
    /// assert_eq!(hypot.to_string(), "24.00232");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn hypot_big_exponent_float_rational_prec(
        self,
        other: Rational,
        prec: u64,
    ) -> (Self, Ordering) {
        hypot_big_exponent_float_rational_helper(&self, &other, prec, Nearest)
    }

    /// Computes the hypotenuse of a [`BigExponentFloat`] and a [`Rational`], $\sqrt{x^2+y^2}$,
    /// rounding the result to the nearest value of the specified precision. The
    /// [`BigExponentFloat`] is taken by value and the [`Rational`] by reference. An [`Ordering`] is
    /// also returned, indicating whether the rounded hypotenuse is less than, equal to, or greater
    /// than the exact hypotenuse. Although `NaN`s are not comparable to any [`BigExponentFloat`],
    /// whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// If the hypotenuse is equidistant from two [`BigExponentFloat`]s with the specified
    /// precision, the [`BigExponentFloat`] with fewer 1s in its binary expansion is chosen. See
    /// [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p) = \sqrt{x^2+y^2}+\varepsilon.
    /// $$
    /// - If $\sqrt{x^2+y^2}$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\sqrt{x^2+y^2}$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   \sqrt{x^2+y^2}\rfloor-p}$.
    ///
    /// Special cases:
    /// - $f(\text{NaN},y,p,m)=\text{NaN}$
    /// - $f(\pm\infty,y,p,m)=\infty$
    /// - $f(0,0,p,m)=0$
    ///
    /// Unlike [its `Float` counterpart](crate::Float::hypot_float_rational_prec_round), this
    /// function accepts a [`BigExponentFloat`] with any exponent, and never overflows or
    /// underflows. A [`BigExponentFloat`] far below or far above the [`Rational`] is never
    /// converted to a [`Rational`].
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::hypot_big_exponent_float_rational_prec_round_val_ref`] instead.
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
    /// use malachite_float::BigExponentFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let (hypot, o) = BigExponentFloat::from(24)
    ///     .hypot_big_exponent_float_rational_prec_val_ref(&Rational::from_unsigneds(1u8, 3), 5);
    /// assert_eq!(hypot.to_string(), "24.0");
    /// assert_eq!(o, Less);
    ///
    /// let (hypot, o) = BigExponentFloat::from(24)
    ///     .hypot_big_exponent_float_rational_prec_val_ref(&Rational::from_unsigneds(1u8, 3), 20);
    /// assert_eq!(hypot.to_string(), "24.00232");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn hypot_big_exponent_float_rational_prec_val_ref(
        self,
        other: &Rational,
        prec: u64,
    ) -> (Self, Ordering) {
        hypot_big_exponent_float_rational_helper(&self, other, prec, Nearest)
    }

    /// Computes the hypotenuse of a [`BigExponentFloat`] and a [`Rational`], $\sqrt{x^2+y^2}$,
    /// rounding the result to the nearest value of the specified precision. The
    /// [`BigExponentFloat`] is taken by reference and the [`Rational`] by value. An [`Ordering`] is
    /// also returned, indicating whether the rounded hypotenuse is less than, equal to, or greater
    /// than the exact hypotenuse. Although `NaN`s are not comparable to any [`BigExponentFloat`],
    /// whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// If the hypotenuse is equidistant from two [`BigExponentFloat`]s with the specified
    /// precision, the [`BigExponentFloat`] with fewer 1s in its binary expansion is chosen. See
    /// [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p) = \sqrt{x^2+y^2}+\varepsilon.
    /// $$
    /// - If $\sqrt{x^2+y^2}$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\sqrt{x^2+y^2}$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   \sqrt{x^2+y^2}\rfloor-p}$.
    ///
    /// Special cases:
    /// - $f(\text{NaN},y,p,m)=\text{NaN}$
    /// - $f(\pm\infty,y,p,m)=\infty$
    /// - $f(0,0,p,m)=0$
    ///
    /// Unlike [its `Float` counterpart](crate::Float::hypot_float_rational_prec_round), this
    /// function accepts a [`BigExponentFloat`] with any exponent, and never overflows or
    /// underflows. A [`BigExponentFloat`] far below or far above the [`Rational`] is never
    /// converted to a [`Rational`].
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::hypot_big_exponent_float_rational_prec_round_ref_val`] instead.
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
    /// use malachite_float::BigExponentFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let (hypot, o) = (&BigExponentFloat::from(24))
    ///     .hypot_big_exponent_float_rational_prec_ref_val(Rational::from_unsigneds(1u8, 3), 5);
    /// assert_eq!(hypot.to_string(), "24.0");
    /// assert_eq!(o, Less);
    ///
    /// let (hypot, o) = (&BigExponentFloat::from(24))
    ///     .hypot_big_exponent_float_rational_prec_ref_val(Rational::from_unsigneds(1u8, 3), 20);
    /// assert_eq!(hypot.to_string(), "24.00232");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn hypot_big_exponent_float_rational_prec_ref_val(
        &self,
        other: Rational,
        prec: u64,
    ) -> (Self, Ordering) {
        hypot_big_exponent_float_rational_helper(self, &other, prec, Nearest)
    }

    /// Computes the hypotenuse of a [`BigExponentFloat`] and a [`Rational`], $\sqrt{x^2+y^2}$,
    /// rounding the result to the nearest value of the specified precision. The
    /// [`BigExponentFloat`] and the [`Rational`] are both taken by reference. An [`Ordering`] is
    /// also returned, indicating whether the rounded hypotenuse is less than, equal to, or greater
    /// than the exact hypotenuse. Although `NaN`s are not comparable to any [`BigExponentFloat`],
    /// whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// If the hypotenuse is equidistant from two [`BigExponentFloat`]s with the specified
    /// precision, the [`BigExponentFloat`] with fewer 1s in its binary expansion is chosen. See
    /// [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p) = \sqrt{x^2+y^2}+\varepsilon.
    /// $$
    /// - If $\sqrt{x^2+y^2}$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\sqrt{x^2+y^2}$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   \sqrt{x^2+y^2}\rfloor-p}$.
    ///
    /// Special cases:
    /// - $f(\text{NaN},y,p,m)=\text{NaN}$
    /// - $f(\pm\infty,y,p,m)=\infty$
    /// - $f(0,0,p,m)=0$
    ///
    /// Unlike [its `Float` counterpart](crate::Float::hypot_float_rational_prec_round), this
    /// function accepts a [`BigExponentFloat`] with any exponent, and never overflows or
    /// underflows. A [`BigExponentFloat`] far below or far above the [`Rational`] is never
    /// converted to a [`Rational`].
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::hypot_big_exponent_float_rational_prec_round_ref_ref`] instead.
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
    /// use malachite_float::BigExponentFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let (hypot, o) = (&BigExponentFloat::from(24))
    ///     .hypot_big_exponent_float_rational_prec_ref_ref(&Rational::from_unsigneds(1u8, 3), 5);
    /// assert_eq!(hypot.to_string(), "24.0");
    /// assert_eq!(o, Less);
    ///
    /// let (hypot, o) = (&BigExponentFloat::from(24))
    ///     .hypot_big_exponent_float_rational_prec_ref_ref(&Rational::from_unsigneds(1u8, 3), 20);
    /// assert_eq!(hypot.to_string(), "24.00232");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn hypot_big_exponent_float_rational_prec_ref_ref(
        &self,
        other: &Rational,
        prec: u64,
    ) -> (Self, Ordering) {
        hypot_big_exponent_float_rational_helper(self, other, prec, Nearest)
    }

    /// Computes the hypotenuse of a [`BigExponentFloat`] and a [`Rational`], $\sqrt{x^2+y^2}$, in
    /// place, rounding the result to the nearest value of the specified precision, mutating the
    /// [`BigExponentFloat`] in place and taking the [`Rational`] by value. An [`Ordering`] is
    /// returned, indicating whether the rounded hypotenuse is less than, equal to, or greater than
    /// the exact hypotenuse. Although `NaN`s are not comparable to any [`BigExponentFloat`],
    /// whenever this function sets the [`BigExponentFloat`] to `NaN` it also returns `Equal`.
    ///
    /// If the hypotenuse is equidistant from two [`BigExponentFloat`]s with the specified
    /// precision, the [`BigExponentFloat`] with fewer 1s in its binary expansion is chosen. See
    /// [`RoundingMode`] for a description of the `Nearest` rounding mode.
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
    /// Special cases:
    /// - $f(\text{NaN},y,p,m)=\text{NaN}$
    /// - $f(\pm\infty,y,p,m)=\infty$
    /// - $f(0,0,p,m)=0$
    ///
    /// Unlike [its `Float` counterpart](crate::Float::hypot_float_rational_prec_round), this
    /// function accepts a [`BigExponentFloat`] with any exponent, and never overflows or
    /// underflows. A [`BigExponentFloat`] far below or far above the [`Rational`] is never
    /// converted to a [`Rational`].
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::hypot_big_exponent_float_rational_prec_round_assign`] instead.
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
    /// use malachite_float::BigExponentFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let mut x = BigExponentFloat::from(24);
    /// assert_eq!(
    ///     x.hypot_big_exponent_float_rational_prec_assign(Rational::from_unsigneds(1u8, 3), 5),
    ///     Less
    /// );
    /// assert_eq!(x.to_string(), "24.0");
    ///
    /// let mut x = BigExponentFloat::from(24);
    /// assert_eq!(
    ///     x.hypot_big_exponent_float_rational_prec_assign(Rational::from_unsigneds(1u8, 3), 20),
    ///     Greater
    /// );
    /// assert_eq!(x.to_string(), "24.00232");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn hypot_big_exponent_float_rational_prec_assign(
        &mut self,
        other: Rational,
        prec: u64,
    ) -> Ordering {
        let o;
        (*self, o) = hypot_big_exponent_float_rational_helper(self, &other, prec, Nearest);
        o
    }

    /// Computes the hypotenuse of a [`BigExponentFloat`] and a [`Rational`], $\sqrt{x^2+y^2}$, in
    /// place, rounding the result to the nearest value of the specified precision, mutating the
    /// [`BigExponentFloat`] in place and taking the [`Rational`] by reference. An [`Ordering`] is
    /// returned, indicating whether the rounded hypotenuse is less than, equal to, or greater than
    /// the exact hypotenuse. Although `NaN`s are not comparable to any [`BigExponentFloat`],
    /// whenever this function sets the [`BigExponentFloat`] to `NaN` it also returns `Equal`.
    ///
    /// If the hypotenuse is equidistant from two [`BigExponentFloat`]s with the specified
    /// precision, the [`BigExponentFloat`] with fewer 1s in its binary expansion is chosen. See
    /// [`RoundingMode`] for a description of the `Nearest` rounding mode.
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
    /// Special cases:
    /// - $f(\text{NaN},y,p,m)=\text{NaN}$
    /// - $f(\pm\infty,y,p,m)=\infty$
    /// - $f(0,0,p,m)=0$
    ///
    /// Unlike [its `Float` counterpart](crate::Float::hypot_float_rational_prec_round), this
    /// function accepts a [`BigExponentFloat`] with any exponent, and never overflows or
    /// underflows. A [`BigExponentFloat`] far below or far above the [`Rational`] is never
    /// converted to a [`Rational`].
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::hypot_big_exponent_float_rational_prec_round_assign_ref`] instead.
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
    /// use malachite_float::BigExponentFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let mut x = BigExponentFloat::from(24);
    /// assert_eq!(
    ///     x.hypot_big_exponent_float_rational_prec_assign_ref(
    ///         &Rational::from_unsigneds(1u8, 3),
    ///         5
    ///     ),
    ///     Less
    /// );
    /// assert_eq!(x.to_string(), "24.0");
    ///
    /// let mut x = BigExponentFloat::from(24);
    /// assert_eq!(
    ///     x.hypot_big_exponent_float_rational_prec_assign_ref(
    ///         &Rational::from_unsigneds(1u8, 3),
    ///         20
    ///     ),
    ///     Greater
    /// );
    /// assert_eq!(x.to_string(), "24.00232");
    /// ```
    #[inline]
    pub fn hypot_big_exponent_float_rational_prec_assign_ref(
        &mut self,
        other: &Rational,
        prec: u64,
    ) -> Ordering {
        let o;
        (*self, o) = hypot_big_exponent_float_rational_helper(self, other, prec, Nearest);
        o
    }
}
