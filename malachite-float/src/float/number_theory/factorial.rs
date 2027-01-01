// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::Float;
use crate::big_exponent_float::BigExponentFloat;
use crate::big_exponent_float::conversion::float_from_big_exponent_float::*;
use crate::big_exponent_float::number_theory::factorial::factorial_helper;
use core::cmp::Ordering::{self, *};
use malachite_base::num::arithmetic::traits::PowerOf2;
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::natural::Natural;

// This is equivalent to `factorialPrecRound` from `AzFloat/Special.lean`, Azurite.
fn factorial_prec_round_helper(n: &Natural, prec: u64, rm: RoundingMode) -> (Float, Ordering) {
    assert_ne!(prec, 0);
    let (f, o) = if n.significant_bits() > 27 {
        // n! > (n / e)^n >= 2^(24 * 2^27), which is far out of the range of `Float`, and so is this
        // power of 2.
        assert_ne!(rm, Exact, "Inexact factorial");
        (BigExponentFloat::power_of_2(1i64 << 31), Equal)
    } else {
        factorial_helper(n, prec, rm)
    };
    float_from_rounded_big_exponent_float(f, o, prec, rm)
}

impl Float {
    /// Computes the factorial of a [`Natural`], rounding the result to the specified precision and
    /// with the specified rounding mode. The [`Natural`] is taken by value. An [`Ordering`] is also
    /// returned, indicating whether the rounded factorial is less than, equal to, or greater than
    /// the exact factorial.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(n,p,m) = n!+\varepsilon.
    /// $$
    /// - If $n!$ is representable with $p$ bits, $\varepsilon$ is 0.
    /// - Otherwise, if $m$ is not `Nearest`, then $|\varepsilon| < 2^{\lfloor\log_2
    ///   n!\rfloor-p+1}$.
    /// - Otherwise, if $m$ is `Nearest`, then $|\varepsilon| \leq 2^{\lfloor\log_2 n!\rfloor-p}$.
    ///
    /// If the output has a precision, it is `prec`.
    ///
    /// Overflow:
    /// - If $f(n,p,m)\geq 2^{2^{30}-1}$ and $m$ is `Ceiling`, `Up`, or `Nearest`, $\infty$ is
    ///   returned instead.
    /// - If $f(n,p,m)\geq 2^{2^{30}-1}$ and $m$ is `Floor` or `Down`, $(1-(1/2)^p)2^{2^{30}-1}$ is
    ///   returned instead, where $p$ is `prec`.
    ///
    /// The result is the same as that of rounding the exact factorial. But if $n$ is large, the
    /// exact factorial isn't computed, and the time that this function takes depends on the number
    /// of bits of $n$, but not otherwise on how large $n$ is.
    ///
    /// If you know you'll be using `Nearest`, consider using [`Float::factorial_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(m) = O(m^3 \log m)$
    ///
    /// $M(m) = O(m^2 \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $m$ is `max(prec, n.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the factorial cannot be represented
    /// exactly with the specified precision.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let (f, o) = Float::factorial_prec_round(Natural::from(5u32), 4, Exact);
    /// assert_eq!(f.to_string(), "120.0");
    /// assert_eq!(o, Equal);
    ///
    /// let (f, o) = Float::factorial_prec_round(Natural::from(100u32), 10, Floor);
    /// assert_eq!(f.to_string(), "9.3318e157");
    /// assert_eq!(o, Less);
    ///
    /// let (f, o) = Float::factorial_prec_round(Natural::from(100u32), 10, Ceiling);
    /// assert_eq!(f.to_string(), "9.3426e157");
    /// assert_eq!(o, Greater);
    ///
    /// let (f, o) = Float::factorial_prec_round(Natural::from(1000000u32), 100, Nearest);
    /// assert_eq!(f.to_string(), "8.2639316883312400623766461031720e5565708");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn factorial_prec_round(n: Natural, prec: u64, rm: RoundingMode) -> (Self, Ordering) {
        factorial_prec_round_helper(&n, prec, rm)
    }

    /// Computes the factorial of a [`Natural`], rounding the result to the specified precision and
    /// with the specified rounding mode. The [`Natural`] is taken by reference. An [`Ordering`] is
    /// also returned, indicating whether the rounded factorial is less than, equal to, or greater
    /// than the exact factorial.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(n,p,m) = n!+\varepsilon.
    /// $$
    /// - If $n!$ is representable with $p$ bits, $\varepsilon$ is 0.
    /// - Otherwise, if $m$ is not `Nearest`, then $|\varepsilon| < 2^{\lfloor\log_2
    ///   n!\rfloor-p+1}$.
    /// - Otherwise, if $m$ is `Nearest`, then $|\varepsilon| \leq 2^{\lfloor\log_2 n!\rfloor-p}$.
    ///
    /// If the output has a precision, it is `prec`.
    ///
    /// Overflow:
    /// - If $f(n,p,m)\geq 2^{2^{30}-1}$ and $m$ is `Ceiling`, `Up`, or `Nearest`, $\infty$ is
    ///   returned instead.
    /// - If $f(n,p,m)\geq 2^{2^{30}-1}$ and $m$ is `Floor` or `Down`, $(1-(1/2)^p)2^{2^{30}-1}$ is
    ///   returned instead, where $p$ is `prec`.
    ///
    /// The result is the same as that of rounding the exact factorial. But if $n$ is large, the
    /// exact factorial isn't computed, and the time that this function takes depends on the number
    /// of bits of $n$, but not otherwise on how large $n$ is.
    ///
    /// If you know you'll be using `Nearest`, consider using [`Float::factorial_prec_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(m) = O(m^3 \log m)$
    ///
    /// $M(m) = O(m^2 \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $m$ is `max(prec, n.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the factorial cannot be represented
    /// exactly with the specified precision.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let (f, o) = Float::factorial_prec_round_ref(&Natural::from(5u32), 4, Exact);
    /// assert_eq!(f.to_string(), "120.0");
    /// assert_eq!(o, Equal);
    ///
    /// let (f, o) = Float::factorial_prec_round_ref(&Natural::from(100u32), 10, Floor);
    /// assert_eq!(f.to_string(), "9.3318e157");
    /// assert_eq!(o, Less);
    ///
    /// let (f, o) = Float::factorial_prec_round_ref(&Natural::from(100u32), 10, Ceiling);
    /// assert_eq!(f.to_string(), "9.3426e157");
    /// assert_eq!(o, Greater);
    ///
    /// let (f, o) = Float::factorial_prec_round_ref(&Natural::from(1000000u32), 100, Nearest);
    /// assert_eq!(f.to_string(), "8.2639316883312400623766461031720e5565708");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn factorial_prec_round_ref(n: &Natural, prec: u64, rm: RoundingMode) -> (Self, Ordering) {
        factorial_prec_round_helper(n, prec, rm)
    }

    /// Computes the factorial of a [`Natural`], rounding the result to the nearest value of the
    /// specified precision. The [`Natural`] is taken by value. An [`Ordering`] is also returned,
    /// indicating whether the rounded factorial is less than, equal to, or greater than the exact
    /// factorial.
    ///
    /// If the factorial is equidistant from two [`Float`]s with the specified precision, the
    /// [`Float`] with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a
    /// description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(n,p) = n!+\varepsilon.
    /// $$
    /// - If $n!$ is representable with $p$ bits, $\varepsilon$ is 0.
    /// - Otherwise, $|\varepsilon| \leq 2^{\lfloor\log_2 n!\rfloor-p}$.
    ///
    /// If the output has a precision, it is `prec`.
    ///
    /// See [`Float::factorial_prec_round`] for overflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::factorial_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(m) = O(m^3 \log m)$
    ///
    /// $M(m) = O(m^2 \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $m$ is `max(prec, n.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let (f, o) = Float::factorial_prec(Natural::from(10u32), 20);
    /// assert_eq!(f.to_string(), "3628800.0");
    /// assert_eq!(o, Equal);
    ///
    /// let (f, o) = Float::factorial_prec(Natural::from(20u32), 30);
    /// assert_eq!(f.to_string(), "2.4329020103e18");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn factorial_prec(n: Natural, prec: u64) -> (Self, Ordering) {
        factorial_prec_round_helper(&n, prec, Nearest)
    }

    /// Computes the factorial of a [`Natural`], rounding the result to the nearest value of the
    /// specified precision. The [`Natural`] is taken by reference. An [`Ordering`] is also
    /// returned, indicating whether the rounded factorial is less than, equal to, or greater than
    /// the exact factorial.
    ///
    /// If the factorial is equidistant from two [`Float`]s with the specified precision, the
    /// [`Float`] with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a
    /// description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(n,p) = n!+\varepsilon.
    /// $$
    /// - If $n!$ is representable with $p$ bits, $\varepsilon$ is 0.
    /// - Otherwise, $|\varepsilon| \leq 2^{\lfloor\log_2 n!\rfloor-p}$.
    ///
    /// If the output has a precision, it is `prec`.
    ///
    /// See [`Float::factorial_prec_round`] for overflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::factorial_prec_round_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(m) = O(m^3 \log m)$
    ///
    /// $M(m) = O(m^2 \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $m$ is `max(prec, n.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let (f, o) = Float::factorial_prec_ref(&Natural::from(10u32), 20);
    /// assert_eq!(f.to_string(), "3628800.0");
    /// assert_eq!(o, Equal);
    ///
    /// let (f, o) = Float::factorial_prec_ref(&Natural::from(20u32), 30);
    /// assert_eq!(f.to_string(), "2.4329020103e18");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn factorial_prec_ref(n: &Natural, prec: u64) -> (Self, Ordering) {
        factorial_prec_round_helper(n, prec, Nearest)
    }
}
