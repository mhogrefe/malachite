// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::big_exponent_float::conversion::float_from_big_exponent_float::*;
use crate::big_exponent_float::gamma::gamma_extremum::gamma_extremum_helper;
use crate::{Float, emulate_constant_to_float_fn};
use core::cmp::Ordering;
use malachite_base::num::arithmetic::traits::{Parity, PowerOf2};
use malachite_base::num::basic::floats::PrimitiveFloat;
use malachite_base::num::conversion::traits::{ExactFrom, RoundingFrom};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::natural::Natural;

// If n >= 2^26, the result underflows: the extremum is the least absolute value of the gamma
// function between -n and 1 - n, so it is at most |Gamma(1/2 - n)| = pi / Gamma(n + 1/2) < 2^-(2^30
// + 2^29). Any other tiny number with the same sign is rounded in the same way.
fn gamma_extremum_prec_round_helper(n: &Natural, prec: u64, rm: RoundingMode) -> (Float, Ordering) {
    assert_ne!(prec, 0);
    assert_ne!(rm, Exact, "Inexact gamma_extremum");
    if n.significant_bits() > 26 {
        let tiny = BigExponentFloat::power_of_2(-0x8000_0000i64);
        return Float::from_big_exponent_float_prec_round(
            if n.odd() { -tiny } else { tiny },
            prec,
            rm,
        );
    }
    let (x, o) = gamma_extremum_helper(n, prec, rm);
    float_from_rounded_big_exponent_float(x, o, prec, rm)
}

impl Float {
    /// Returns an approximation of $\Gamma(x_n)$, the $n$th local extremum of the gamma function,
    /// with the given precision and rounded using the given [`RoundingMode`]. The [`Natural`] is
    /// taken by value. An [`Ordering`] is also returned, indicating whether the rounded value is
    /// less than or greater than the exact value of the extremum.
    ///
    /// $x_n$ is the $n$th zero of the digamma function, as defined in
    /// [`Float::digamma_zero_prec_round`]. $\Gamma(x_0) = 0.8856\ldots$ is the minimum of the gamma
    /// function on the positive real numbers. For $n > 0$, $\Gamma(x_n)$ is its only local extremum
    /// between $-n$ and $1-n$: a negative local maximum if $n$ is odd, and a positive local minimum
    /// if $n$ is even. $\Gamma(x_1) = -3.5446\ldots$, $\Gamma(x_2) = 2.3024\ldots$, and
    /// $|\Gamma(x_n)|$ is of the order of $1/n!$.
    ///
    /// $$
    /// f(n,p,m) = \Gamma(x_n)+\varepsilon.
    /// $$
    /// - If $m$ is not `Nearest`, then $|\varepsilon| < 2^{\lfloor\log_2
    ///   |\Gamma(x_n)|\rfloor-p+1}$.
    /// - If $m$ is `Nearest`, then $|\varepsilon| < 2^{\lfloor\log_2 |\Gamma(x_n)|\rfloor-p}$.
    ///
    /// The output has precision `prec`.
    ///
    /// Underflow:
    /// - If $0<f(n,p,m)<2^{-2^{30}}$ and $m$ is `Floor` or `Down`, $0.0$ is returned instead.
    /// - If $0<f(n,p,m)<2^{-2^{30}}$ and $m$ is `Ceiling` or `Up`, $2^{-2^{30}}$ is returned
    ///   instead.
    /// - If $0<f(n,p,m)\leq2^{-2^{30}-1}$ and $m$ is `Nearest`, $0.0$ is returned instead.
    /// - If $2^{-2^{30}-1}<f(n,p,m)<2^{-2^{30}}$ and $m$ is `Nearest`, $2^{-2^{30}}$ is returned
    ///   instead.
    /// - If $-2^{-2^{30}}<f(n,p,m)<0$ and $m$ is `Ceiling` or `Down`, $-0.0$ is returned instead.
    /// - If $-2^{-2^{30}}<f(n,p,m)<0$ and $m$ is `Floor` or `Up`, $-2^{-2^{30}}$ is returned
    ///   instead.
    /// - If $-2^{-2^{30}-1}\leq f(n,p,m)<0$ and $m$ is `Nearest`, $-0.0$ is returned instead.
    /// - If $-2^{-2^{30}}<f(n,p,m)<-2^{-2^{30}-1}$ and $m$ is `Nearest`, $-2^{-2^{30}}$ is returned
    ///   instead.
    ///
    /// Underflow happens if $n$ is greater than about $4.5\times10^7$.
    ///
    /// Finding the result takes $\Gamma(x_n)$ not to be a rounding boundary, which is a number with
    /// at most `prec + 1` significant bits. Nothing suggests that this ever fails, but it is not
    /// even known whether $\Gamma(x_n)$ is irrational, and this function would not terminate if it
    /// did fail.
    ///
    /// If you know you'll be using `Nearest`, consider using [`Float::gamma_extremum_prec`]
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(m) = O(m^3 \log m)$
    ///
    /// $M(m) = O(m^2 \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $m$ is `prec + n.significant_bits()`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::{One, Zero};
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let (x, o) = Float::gamma_extremum_prec_round(Natural::ZERO, 100, Floor);
    /// assert_eq!(x.to_string(), "0.88560319441088870027881590058221");
    /// assert_eq!(o, Less);
    ///
    /// let (x, o) = Float::gamma_extremum_prec_round(Natural::ZERO, 100, Ceiling);
    /// assert_eq!(x.to_string(), "0.88560319441088870027881590058300");
    /// assert_eq!(o, Greater);
    ///
    /// let (x, o) = Float::gamma_extremum_prec_round(Natural::ONE, 100, Floor);
    /// assert_eq!(x.to_string(), "-3.5446436111550050891219639932782");
    /// assert_eq!(o, Less);
    ///
    /// let (x, o) = Float::gamma_extremum_prec_round(Natural::from(1000u32), 100, Nearest);
    /// assert_eq!(x.to_string(), "4.8209958563137318842328654868125e-2567");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn gamma_extremum_prec_round(n: Natural, prec: u64, rm: RoundingMode) -> (Self, Ordering) {
        gamma_extremum_prec_round_helper(&n, prec, rm)
    }

    /// Returns an approximation of $\Gamma(x_n)$, the $n$th local extremum of the gamma function,
    /// with the given precision and rounded using the given [`RoundingMode`]. The [`Natural`] is
    /// taken by reference. An [`Ordering`] is also returned, indicating whether the rounded value
    /// is less than or greater than the exact value of the extremum.
    ///
    /// $x_n$ is the $n$th zero of the digamma function, as defined in
    /// [`Float::digamma_zero_prec_round`]. $\Gamma(x_0) = 0.8856\ldots$ is the minimum of the gamma
    /// function on the positive real numbers. For $n > 0$, $\Gamma(x_n)$ is its only local extremum
    /// between $-n$ and $1-n$: a negative local maximum if $n$ is odd, and a positive local minimum
    /// if $n$ is even. $\Gamma(x_1) = -3.5446\ldots$, $\Gamma(x_2) = 2.3024\ldots$, and
    /// $|\Gamma(x_n)|$ is of the order of $1/n!$.
    ///
    /// $$
    /// f(n,p,m) = \Gamma(x_n)+\varepsilon.
    /// $$
    /// - If $m$ is not `Nearest`, then $|\varepsilon| < 2^{\lfloor\log_2
    ///   |\Gamma(x_n)|\rfloor-p+1}$.
    /// - If $m$ is `Nearest`, then $|\varepsilon| < 2^{\lfloor\log_2 |\Gamma(x_n)|\rfloor-p}$.
    ///
    /// The output has precision `prec`.
    ///
    /// Underflow:
    /// - If $0<f(n,p,m)<2^{-2^{30}}$ and $m$ is `Floor` or `Down`, $0.0$ is returned instead.
    /// - If $0<f(n,p,m)<2^{-2^{30}}$ and $m$ is `Ceiling` or `Up`, $2^{-2^{30}}$ is returned
    ///   instead.
    /// - If $0<f(n,p,m)\leq2^{-2^{30}-1}$ and $m$ is `Nearest`, $0.0$ is returned instead.
    /// - If $2^{-2^{30}-1}<f(n,p,m)<2^{-2^{30}}$ and $m$ is `Nearest`, $2^{-2^{30}}$ is returned
    ///   instead.
    /// - If $-2^{-2^{30}}<f(n,p,m)<0$ and $m$ is `Ceiling` or `Down`, $-0.0$ is returned instead.
    /// - If $-2^{-2^{30}}<f(n,p,m)<0$ and $m$ is `Floor` or `Up`, $-2^{-2^{30}}$ is returned
    ///   instead.
    /// - If $-2^{-2^{30}-1}\leq f(n,p,m)<0$ and $m$ is `Nearest`, $-0.0$ is returned instead.
    /// - If $-2^{-2^{30}}<f(n,p,m)<-2^{-2^{30}-1}$ and $m$ is `Nearest`, $-2^{-2^{30}}$ is returned
    ///   instead.
    ///
    /// Underflow happens if $n$ is greater than about $4.5\times10^7$.
    ///
    /// Finding the result takes $\Gamma(x_n)$ not to be a rounding boundary, which is a number with
    /// at most `prec + 1` significant bits. Nothing suggests that this ever fails, but it is not
    /// even known whether $\Gamma(x_n)$ is irrational, and this function would not terminate if it
    /// did fail.
    ///
    /// If you know you'll be using `Nearest`, consider using [`Float::gamma_extremum_prec_ref`]
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(m) = O(m^3 \log m)$
    ///
    /// $M(m) = O(m^2 \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $m$ is `prec + n.significant_bits()`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::{One, Zero};
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let (x, o) = Float::gamma_extremum_prec_round_ref(&Natural::ZERO, 100, Floor);
    /// assert_eq!(x.to_string(), "0.88560319441088870027881590058221");
    /// assert_eq!(o, Less);
    ///
    /// let (x, o) = Float::gamma_extremum_prec_round_ref(&Natural::ZERO, 100, Ceiling);
    /// assert_eq!(x.to_string(), "0.88560319441088870027881590058300");
    /// assert_eq!(o, Greater);
    ///
    /// let (x, o) = Float::gamma_extremum_prec_round_ref(&Natural::ONE, 100, Floor);
    /// assert_eq!(x.to_string(), "-3.5446436111550050891219639932782");
    /// assert_eq!(o, Less);
    ///
    /// let (x, o) = Float::gamma_extremum_prec_round_ref(&Natural::from(1000u32), 100, Nearest);
    /// assert_eq!(x.to_string(), "4.8209958563137318842328654868125e-2567");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn gamma_extremum_prec_round_ref(
        n: &Natural,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        gamma_extremum_prec_round_helper(n, prec, rm)
    }

    /// Returns an approximation of $\Gamma(x_n)$, the $n$th local extremum of the gamma function,
    /// with the given precision and rounded to the nearest [`Float`] of that precision. The
    /// [`Natural`] is taken by value. An [`Ordering`] is also returned, indicating whether the
    /// rounded value is less than or greater than the exact value of the extremum.
    ///
    /// See [`Float::gamma_extremum_prec_round`] for the definition of $x_n$ and for underflow.
    ///
    /// $$
    /// f(n,p) = \Gamma(x_n)+\varepsilon,
    /// $$
    /// where $|\varepsilon| < 2^{\lfloor\log_2 |\Gamma(x_n)|\rfloor-p}$.
    ///
    /// The output has precision `prec`.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::gamma_extremum_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(m) = O(m^3 \log m)$
    ///
    /// $M(m) = O(m^2 \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $m$ is `prec + n.significant_bits()`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::{One, Two, Zero};
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let (x, o) = Float::gamma_extremum_prec(Natural::ZERO, 100);
    /// assert_eq!(x.to_string(), "0.88560319441088870027881590058221");
    /// assert_eq!(o, Less);
    ///
    /// let (x, o) = Float::gamma_extremum_prec(Natural::ONE, 100);
    /// assert_eq!(x.to_string(), "-3.5446436111550050891219639932750");
    /// assert_eq!(o, Greater);
    ///
    /// let (x, o) = Float::gamma_extremum_prec(Natural::TWO, 100);
    /// assert_eq!(x.to_string(), "2.3024072583396801358235820396244");
    /// assert_eq!(o, Greater);
    ///
    /// let (x, o) = Float::gamma_extremum_prec(Natural::from(1000u32), 20);
    /// assert_eq!(x.to_string(), "4.8209980e-2567");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn gamma_extremum_prec(n: Natural, prec: u64) -> (Self, Ordering) {
        Self::gamma_extremum_prec_round(n, prec, Nearest)
    }

    /// Returns an approximation of $\Gamma(x_n)$, the $n$th local extremum of the gamma function,
    /// with the given precision and rounded to the nearest [`Float`] of that precision. The
    /// [`Natural`] is taken by reference. An [`Ordering`] is also returned, indicating whether the
    /// rounded value is less than or greater than the exact value of the extremum.
    ///
    /// See [`Float::gamma_extremum_prec_round`] for the definition of $x_n$ and for underflow.
    ///
    /// $$
    /// f(n,p) = \Gamma(x_n)+\varepsilon,
    /// $$
    /// where $|\varepsilon| < 2^{\lfloor\log_2 |\Gamma(x_n)|\rfloor-p}$.
    ///
    /// The output has precision `prec`.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::gamma_extremum_prec_round_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(m) = O(m^3 \log m)$
    ///
    /// $M(m) = O(m^2 \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $m$ is `prec + n.significant_bits()`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::{One, Two, Zero};
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let (x, o) = Float::gamma_extremum_prec_ref(&Natural::ZERO, 100);
    /// assert_eq!(x.to_string(), "0.88560319441088870027881590058221");
    /// assert_eq!(o, Less);
    ///
    /// let (x, o) = Float::gamma_extremum_prec_ref(&Natural::ONE, 100);
    /// assert_eq!(x.to_string(), "-3.5446436111550050891219639932750");
    /// assert_eq!(o, Greater);
    ///
    /// let (x, o) = Float::gamma_extremum_prec_ref(&Natural::TWO, 100);
    /// assert_eq!(x.to_string(), "2.3024072583396801358235820396244");
    /// assert_eq!(o, Greater);
    ///
    /// let (x, o) = Float::gamma_extremum_prec_ref(&Natural::from(1000u32), 20);
    /// assert_eq!(x.to_string(), "4.8209980e-2567");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn gamma_extremum_prec_ref(n: &Natural, prec: u64) -> (Self, Ordering) {
        Self::gamma_extremum_prec_round_ref(n, prec, Nearest)
    }
}

/// Computes $\Gamma(x_n)$, the $n$th local extremum of the gamma function, returning a primitive
/// float. The [`Natural`] is taken by reference.
///
/// $x_n$ is the $n$th zero of the digamma function. $\Gamma(x_0) = 0.8856\ldots$ is the minimum of
/// the gamma function on the positive real numbers, and for $n > 0$, $\Gamma(x_n)$ is its only
/// local extremum between $-n$ and $1-n$. See [`Float::gamma_extremum_prec_round`] for details.
///
/// $$
/// f(n) = \Gamma(x_n)+\varepsilon,
/// $$
/// where $|\varepsilon| < 2^{\lfloor\log_2 |\Gamma(x_n)|\rfloor-p}$ and $p$ is the precision of the
/// output (24 if `T` is a [`f32`] and 53 if `T` is a [`f64`]).
///
/// If $n$ is large, the result is subnormal and has a lower precision, or it underflows to $0.0$,
/// or to $-0.0$ if $n$ is odd.
///
/// # Worst-case complexity
/// $T(m) = O(m)$
///
/// $M(m) = O(m)$
///
/// where $T$ is time, $M$ is additional memory, and $m$ is `n.significant_bits()`.
///
/// # Examples
/// ```
/// use malachite_base::num::basic::traits::{One, Zero};
/// use malachite_base::num::float::NiceFloat;
/// use malachite_float::float::gamma::gamma_extremum::primitive_float_gamma_extremum;
/// use malachite_nz::natural::Natural;
///
/// assert_eq!(
///     NiceFloat(primitive_float_gamma_extremum::<f32>(&Natural::ZERO)),
///     NiceFloat(0.8856032)
/// );
/// assert_eq!(
///     NiceFloat(primitive_float_gamma_extremum::<f64>(&Natural::ZERO)),
///     NiceFloat(0.8856031944108887)
/// );
/// assert_eq!(
///     NiceFloat(primitive_float_gamma_extremum::<f64>(&Natural::ONE)),
///     NiceFloat(-3.544643611155005)
/// );
/// assert_eq!(
///     NiceFloat(primitive_float_gamma_extremum::<f64>(&Natural::from(20u32))),
///     NiceFloat(3.878162327139964e-18)
/// );
/// ```
#[inline]
#[allow(clippy::type_repetition_in_bounds)]
pub fn primitive_float_gamma_extremum<T: PrimitiveFloat>(n: &Natural) -> T
where
    Float: PartialOrd<T>,
    for<'a> T: ExactFrom<&'a Float> + RoundingFrom<&'a Float>,
{
    emulate_constant_to_float_fn(|prec| Float::gamma_extremum_prec_ref(n, prec))
}
