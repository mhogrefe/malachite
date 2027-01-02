// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::InnerFloat::{Finite, Infinity, NaN, Zero};
use crate::big_exponent_float::BigExponentFloat;
use crate::big_exponent_float::conversion::float_from_big_exponent_float::*;
use crate::big_exponent_float::exponential::exp::power_of_2_integer;
use crate::big_exponent_float::gamma::barnes_g::{barnes_g_helper, barnes_g_rational_helper};
use crate::{Float, emulate_float_to_float_fn, emulate_rational_to_float_fn};
use core::cmp::Ordering::{self, *};
use malachite_base::num::arithmetic::traits::PowerOf2;
use malachite_base::num::basic::floats::PrimitiveFloat;
use malachite_base::num::conversion::traits::{ExactFrom, RoundingFrom};
use malachite_base::num::gamma::traits::{BarnesG, BarnesGAssign};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::integer::Integer;
use malachite_q::Rational;

// G(x) is too large to be a `Float` when x >= 2^14, since G(2^14) > 2^(2^30) and G increases from
// there on.
const BARNES_G_HUGE_LOG: u64 = 14;

fn far_overflow(prec: u64, rm: RoundingMode) -> (Float, Ordering) {
    assert_ne!(rm, Exact, "Inexact Barnes G-function");
    float_from_rounded_big_exponent_float(
        power_of_2_integer(Integer::power_of_2(40)),
        if rm == Ceiling || rm == Up {
            Greater
        } else {
            Less
        },
        prec,
        rm,
    )
}

// G(x), rounded to `prec` bits with `rm`.
//
// This is equivalent to `barnesGPrecRound` from `AzFloat/Special.lean`, Azurite, except that it has
// no fuel.
fn barnes_g_prec_round_helper(x: &Float, prec: u64, rm: RoundingMode) -> (Float, Ordering) {
    assert_ne!(prec, 0);
    match x {
        Float(NaN | Infinity { sign: false }) => (float_nan!(), Equal),
        Float(Infinity { sign: true }) => (float_infinity!(), Equal),
        Float(Zero { .. }) => (x.clone(), Equal),
        Float(Finite { .. }) => {
            if *x >= const { Float::const_from_unsigned(1 << BARNES_G_HUGE_LOG) } {
                return far_overflow(prec, rm);
            }
            let (g, o) = barnes_g_helper(&BigExponentFloat::from(x), prec, rm);
            float_from_rounded_big_exponent_float(g, o, prec, rm)
        }
    }
}

// G(q) for a `Rational` q, rounded to `prec` bits with `rm`.
//
// This is equivalent to `barnesGRatPrecRound` from `AzFloat/Special.lean`, Azurite, except that it
// has no fuel.
fn barnes_g_rational_prec_round_helper(
    q: &Rational,
    prec: u64,
    rm: RoundingMode,
) -> (Float, Ordering) {
    assert_ne!(prec, 0);
    if *q >= const { Rational::const_from_unsigned(1 << BARNES_G_HUGE_LOG) } {
        return far_overflow(prec, rm);
    }
    let (g, o) = barnes_g_rational_helper(q, prec, rm);
    float_from_rounded_big_exponent_float(g, o, prec, rm)
}

impl Float {
    /// Computes $G(x)$, the Barnes G-function, of a [`Float`], rounding the result to the specified
    /// precision and with the specified rounding mode. The [`Float`] is taken by value. An
    /// [`Ordering`] is also returned, indicating whether the rounded value is less than, equal to,
    /// or greater than the exact value. Although `NaN`s are not comparable to any [`Float`],
    /// whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// $G(x)$ satisfies $G(1) = 1$ and $G(x+1) = \Gamma(x) G(x)$, where $\Gamma$ is the gamma
    /// function, so if $n$ is an integer and $n > 1$, $G(n) = 1!\,2!\cdots (n-2)!$. It is defined
    /// for every real $x$, and its only zeros are $0, -1, -2, \ldots$.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p,m) = G(x)+\varepsilon.
    /// $$
    /// - If $G(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $G(x)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |G(x)|\rfloor-p+1}$.
    /// - If $G(x)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |G(x)|\rfloor-p}$.
    ///
    /// If the output has a precision, it is `prec`.
    ///
    /// Special cases:
    /// - $f(\text{NaN},p,m)=\text{NaN}$
    /// - $f(\infty,p,m)=\infty$
    /// - $f(-\infty,p,m)=\text{NaN}$
    /// - $f(\pm0.0,p,m)=\pm0.0$
    /// - $f(x,p,m)=0.0$ if $x$ is a negative integer
    ///
    /// Overflow and underflow:
    /// - If $f(x,p,m)\geq 2^{2^{30}-1}$ and $m$ is `Ceiling`, `Up`, or `Nearest`, $\infty$ is
    ///   returned instead.
    /// - If $f(x,p,m)\geq 2^{2^{30}-1}$ and $m$ is `Floor` or `Down`, $(1-(1/2)^p)2^{2^{30}-1}$ is
    ///   returned instead.
    /// - If $f(x,p,m)\leq -2^{2^{30}-1}$ and $m$ is `Floor`, `Up`, or `Nearest`, $-\infty$ is
    ///   returned instead.
    /// - If $f(x,p,m)\leq -2^{2^{30}-1}$ and $m$ is `Ceiling` or `Down`, $-(1-(1/2)^p)2^{2^{30}-1}$
    ///   is returned instead.
    /// - If $0<f(x,p,m)<2^{-2^{30}}$, and $m$ is `Floor` or `Down`, $0.0$ is returned instead.
    /// - If $0<f(x,p,m)<2^{-2^{30}}$, and $m$ is `Ceiling` or `Up`, $2^{-2^{30}}$ is returned
    ///   instead.
    /// - If $0<f(x,p,m)\leq2^{-2^{30}-1}$, and $m$ is `Nearest`, $0.0$ is returned instead.
    /// - If $2^{-2^{30}-1}<f(x,p,m)<2^{-2^{30}}$, and $m$ is `Nearest`, $2^{-2^{30}}$ is returned
    ///   instead.
    /// - If $-2^{-2^{30}}<f(x,p,m)<0$, and $m$ is `Ceiling` or `Down`, $-0.0$ is returned instead.
    /// - If $-2^{-2^{30}}<f(x,p,m)<0$, and $m$ is `Floor` or `Up`, $-2^{-2^{30}}$ is returned
    ///   instead.
    /// - If $-2^{-2^{30}-1}\leq f(x,p,m)<0$, and $m$ is `Nearest`, $-0.0$ is returned instead.
    /// - If $-2^{-2^{30}}<f(x,p,m)<-2^{-2^{30}-1}$, and $m$ is `Nearest`, $-2^{-2^{30}}$ is
    ///   returned instead.
    ///
    /// Overflow happens for arguments above about $1.36\times10^4$, and for most arguments below
    /// about $-1.36\times10^4$ that are not integers. Underflow happens only for negative arguments
    /// that are extremely close to an integer, and for the negative [`Float`]s closest to zero,
    /// $-2^{-2^{30}}$ at any precision: there $G(x)$ is slightly closer to zero than $x$.
    ///
    /// The result is correctly rounded. Finding it takes $G(x)$ not to be a rounding boundary,
    /// which is a number with at most `prec + 1` significant bits. This is known when $x$ is an
    /// integer. Nothing suggests that it ever fails, but it has not been proven for any other $x$,
    /// and this function would not terminate if it did fail.
    ///
    /// If you know you'll be using `Nearest`, consider using [`Float::barnes_g_prec`] instead. If
    /// you know that your target precision is the precision of the input, consider using
    /// [`Float::barnes_g_round`] instead. If both of these things are true, consider using
    /// [`Float::barnes_g`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec,
    /// self.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with the given precision (it can only when it is zero, infinite, or `NaN`, or when $x$ is a
    /// positive integer and $G(x)$ fits in the precision).
    ///
    /// # Examples
    /// ```
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use std::cmp::Ordering::*;
    ///
    /// let (g, o) = Float::one_half_prec(100).barnes_g_prec_round(5, Floor);
    /// assert_eq!(g.to_string(), "0.594");
    /// assert_eq!(o, Less);
    ///
    /// let (g, o) = Float::one_half_prec(100).barnes_g_prec_round(5, Ceiling);
    /// assert_eq!(g.to_string(), "0.625");
    /// assert_eq!(o, Greater);
    ///
    /// let (g, o) = Float::one_half_prec(100).barnes_g_prec_round(5, Nearest);
    /// assert_eq!(g.to_string(), "0.594");
    /// assert_eq!(o, Less);
    ///
    /// let (g, o) = Float::one_half_prec(100).barnes_g_prec_round(20, Floor);
    /// assert_eq!(g.to_string(), "0.60324383");
    /// assert_eq!(o, Less);
    ///
    /// let (g, o) = Float::one_half_prec(100).barnes_g_prec_round(20, Ceiling);
    /// assert_eq!(g.to_string(), "0.60324478");
    /// assert_eq!(o, Greater);
    ///
    /// let (g, o) = Float::one_half_prec(100).barnes_g_prec_round(20, Nearest);
    /// assert_eq!(g.to_string(), "0.60324383");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn barnes_g_prec_round(self, prec: u64, rm: RoundingMode) -> (Self, Ordering) {
        barnes_g_prec_round_helper(&self, prec, rm)
    }

    /// Computes $G(x)$, the Barnes G-function, of a [`Float`], rounding the result to the specified
    /// precision and with the specified rounding mode. The [`Float`] is taken by reference. An
    /// [`Ordering`] is also returned, indicating whether the rounded value is less than, equal to,
    /// or greater than the exact value. Although `NaN`s are not comparable to any [`Float`],
    /// whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// $G(x)$ satisfies $G(1) = 1$ and $G(x+1) = \Gamma(x) G(x)$, where $\Gamma$ is the gamma
    /// function, so if $n$ is an integer and $n > 1$, $G(n) = 1!\,2!\cdots (n-2)!$. It is defined
    /// for every real $x$, and its only zeros are $0, -1, -2, \ldots$.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p,m) = G(x)+\varepsilon.
    /// $$
    /// - If $G(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $G(x)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |G(x)|\rfloor-p+1}$.
    /// - If $G(x)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |G(x)|\rfloor-p}$.
    ///
    /// If the output has a precision, it is `prec`.
    ///
    /// Special cases:
    /// - $f(\text{NaN},p,m)=\text{NaN}$
    /// - $f(\infty,p,m)=\infty$
    /// - $f(-\infty,p,m)=\text{NaN}$
    /// - $f(\pm0.0,p,m)=\pm0.0$
    /// - $f(x,p,m)=0.0$ if $x$ is a negative integer
    ///
    /// Overflow and underflow:
    /// - If $f(x,p,m)\geq 2^{2^{30}-1}$ and $m$ is `Ceiling`, `Up`, or `Nearest`, $\infty$ is
    ///   returned instead.
    /// - If $f(x,p,m)\geq 2^{2^{30}-1}$ and $m$ is `Floor` or `Down`, $(1-(1/2)^p)2^{2^{30}-1}$ is
    ///   returned instead.
    /// - If $f(x,p,m)\leq -2^{2^{30}-1}$ and $m$ is `Floor`, `Up`, or `Nearest`, $-\infty$ is
    ///   returned instead.
    /// - If $f(x,p,m)\leq -2^{2^{30}-1}$ and $m$ is `Ceiling` or `Down`, $-(1-(1/2)^p)2^{2^{30}-1}$
    ///   is returned instead.
    /// - If $0<f(x,p,m)<2^{-2^{30}}$, and $m$ is `Floor` or `Down`, $0.0$ is returned instead.
    /// - If $0<f(x,p,m)<2^{-2^{30}}$, and $m$ is `Ceiling` or `Up`, $2^{-2^{30}}$ is returned
    ///   instead.
    /// - If $0<f(x,p,m)\leq2^{-2^{30}-1}$, and $m$ is `Nearest`, $0.0$ is returned instead.
    /// - If $2^{-2^{30}-1}<f(x,p,m)<2^{-2^{30}}$, and $m$ is `Nearest`, $2^{-2^{30}}$ is returned
    ///   instead.
    /// - If $-2^{-2^{30}}<f(x,p,m)<0$, and $m$ is `Ceiling` or `Down`, $-0.0$ is returned instead.
    /// - If $-2^{-2^{30}}<f(x,p,m)<0$, and $m$ is `Floor` or `Up`, $-2^{-2^{30}}$ is returned
    ///   instead.
    /// - If $-2^{-2^{30}-1}\leq f(x,p,m)<0$, and $m$ is `Nearest`, $-0.0$ is returned instead.
    /// - If $-2^{-2^{30}}<f(x,p,m)<-2^{-2^{30}-1}$, and $m$ is `Nearest`, $-2^{-2^{30}}$ is
    ///   returned instead.
    ///
    /// Overflow happens for arguments above about $1.36\times10^4$, and for most arguments below
    /// about $-1.36\times10^4$ that are not integers. Underflow happens only for negative arguments
    /// that are extremely close to an integer, and for the negative [`Float`]s closest to zero,
    /// $-2^{-2^{30}}$ at any precision: there $G(x)$ is slightly closer to zero than $x$.
    ///
    /// The result is correctly rounded. Finding it takes $G(x)$ not to be a rounding boundary,
    /// which is a number with at most `prec + 1` significant bits. This is known when $x$ is an
    /// integer. Nothing suggests that it ever fails, but it has not been proven for any other $x$,
    /// and this function would not terminate if it did fail.
    ///
    /// If you know you'll be using `Nearest`, consider using [`Float::barnes_g_prec_ref`] instead.
    /// If you know that your target precision is the precision of the input, consider using
    /// [`Float::barnes_g_round_ref`] instead. If both of these things are true, consider using
    /// `(&Float).barnes_g()` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec,
    /// self.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with the given precision (it can only when it is zero, infinite, or `NaN`, or when $x$ is a
    /// positive integer and $G(x)$ fits in the precision).
    ///
    /// # Examples
    /// ```
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use std::cmp::Ordering::*;
    ///
    /// let (g, o) = Float::one_half_prec(100).barnes_g_prec_round_ref(5, Floor);
    /// assert_eq!(g.to_string(), "0.594");
    /// assert_eq!(o, Less);
    ///
    /// let (g, o) = Float::one_half_prec(100).barnes_g_prec_round_ref(5, Ceiling);
    /// assert_eq!(g.to_string(), "0.625");
    /// assert_eq!(o, Greater);
    ///
    /// let (g, o) = Float::one_half_prec(100).barnes_g_prec_round_ref(5, Nearest);
    /// assert_eq!(g.to_string(), "0.594");
    /// assert_eq!(o, Less);
    ///
    /// let (g, o) = Float::one_half_prec(100).barnes_g_prec_round_ref(20, Floor);
    /// assert_eq!(g.to_string(), "0.60324383");
    /// assert_eq!(o, Less);
    ///
    /// let (g, o) = Float::one_half_prec(100).barnes_g_prec_round_ref(20, Ceiling);
    /// assert_eq!(g.to_string(), "0.60324478");
    /// assert_eq!(o, Greater);
    ///
    /// let (g, o) = Float::one_half_prec(100).barnes_g_prec_round_ref(20, Nearest);
    /// assert_eq!(g.to_string(), "0.60324383");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn barnes_g_prec_round_ref(&self, prec: u64, rm: RoundingMode) -> (Self, Ordering) {
        barnes_g_prec_round_helper(self, prec, rm)
    }

    /// Computes $G(x)$, the Barnes G-function, of a [`Float`], rounding the result to the nearest
    /// value of the specified precision. The [`Float`] is taken by value. An [`Ordering`] is also
    /// returned, indicating whether the rounded value is less than, equal to, or greater than the
    /// exact value. Although `NaN`s are not comparable to any [`Float`], whenever this function
    /// returns a `NaN` it also returns `Equal`.
    ///
    /// $G(x)$ satisfies $G(1) = 1$ and $G(x+1) = \Gamma(x) G(x)$, where $\Gamma$ is the gamma
    /// function, so if $n$ is an integer and $n > 1$, $G(n) = 1!\,2!\cdots (n-2)!$. It is defined
    /// for every real $x$, and its only zeros are $0, -1, -2, \ldots$.
    ///
    /// If the value is equidistant from two [`Float`]s with the specified precision, the [`Float`]
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,p) = G(x)+\varepsilon.
    /// $$
    /// - If $G(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $G(x)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |G(x)|\rfloor-p}$.
    ///
    /// If the output has a precision, it is `prec`.
    ///
    /// Special cases:
    /// - $f(\text{NaN},p)=\text{NaN}$
    /// - $f(\infty,p)=\infty$
    /// - $f(-\infty,p)=\text{NaN}$
    /// - $f(\pm0.0,p)=\pm0.0$
    /// - $f(x,p)=0.0$ if $x$ is a negative integer
    ///
    /// Overflow and underflow:
    /// - If $f(x,p)\geq 2^{2^{30}-1}$, $\infty$ is returned instead.
    /// - If $f(x,p)\leq -2^{2^{30}-1}$, $-\infty$ is returned instead.
    /// - If $0<f(x,p)\leq2^{-2^{30}-1}$, $0.0$ is returned instead.
    /// - If $2^{-2^{30}-1}<f(x,p)<2^{-2^{30}}$, $2^{-2^{30}}$ is returned instead.
    /// - If $-2^{-2^{30}-1}\leq f(x,p)<0$, $-0.0$ is returned instead.
    /// - If $-2^{-2^{30}}<f(x,p)<-2^{-2^{30}-1}$, $-2^{-2^{30}}$ is returned instead.
    ///
    /// Overflow happens for arguments above about $1.36\times10^4$, and for most arguments below
    /// about $-1.36\times10^4$ that are not integers. Underflow happens only for negative arguments
    /// that are extremely close to an integer, and for the negative [`Float`]s closest to zero,
    /// $-2^{-2^{30}}$ at any precision: there $G(x)$ is slightly closer to zero than $x$.
    ///
    /// The result is correctly rounded. Finding it takes $G(x)$ not to be a rounding boundary,
    /// which is a number with at most `prec + 1` significant bits. This is known when $x$ is an
    /// integer. Nothing suggests that it ever fails, but it has not been proven for any other $x$,
    /// and this function would not terminate if it did fail.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::barnes_g_prec_round`] instead. If you know that your target precision is the
    /// precision of the input, consider using [`Float::barnes_g`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec,
    /// self.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use malachite_float::Float;
    /// use std::cmp::Ordering::*;
    ///
    /// let (g, o) = Float::one_half_prec(100).barnes_g_prec(5);
    /// assert_eq!(g.to_string(), "0.594");
    /// assert_eq!(o, Less);
    ///
    /// let (g, o) = Float::one_half_prec(100).barnes_g_prec(20);
    /// assert_eq!(g.to_string(), "0.60324383");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn barnes_g_prec(self, prec: u64) -> (Self, Ordering) {
        self.barnes_g_prec_round(prec, Nearest)
    }

    /// Computes $G(x)$, the Barnes G-function, of a [`Float`], rounding the result to the nearest
    /// value of the specified precision. The [`Float`] is taken by reference. An [`Ordering`] is
    /// also returned, indicating whether the rounded value is less than, equal to, or greater than
    /// the exact value. Although `NaN`s are not comparable to any [`Float`], whenever this function
    /// returns a `NaN` it also returns `Equal`.
    ///
    /// $G(x)$ satisfies $G(1) = 1$ and $G(x+1) = \Gamma(x) G(x)$, where $\Gamma$ is the gamma
    /// function, so if $n$ is an integer and $n > 1$, $G(n) = 1!\,2!\cdots (n-2)!$. It is defined
    /// for every real $x$, and its only zeros are $0, -1, -2, \ldots$.
    ///
    /// If the value is equidistant from two [`Float`]s with the specified precision, the [`Float`]
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,p) = G(x)+\varepsilon.
    /// $$
    /// - If $G(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $G(x)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |G(x)|\rfloor-p}$.
    ///
    /// If the output has a precision, it is `prec`.
    ///
    /// Special cases:
    /// - $f(\text{NaN},p)=\text{NaN}$
    /// - $f(\infty,p)=\infty$
    /// - $f(-\infty,p)=\text{NaN}$
    /// - $f(\pm0.0,p)=\pm0.0$
    /// - $f(x,p)=0.0$ if $x$ is a negative integer
    ///
    /// Overflow and underflow:
    /// - If $f(x,p)\geq 2^{2^{30}-1}$, $\infty$ is returned instead.
    /// - If $f(x,p)\leq -2^{2^{30}-1}$, $-\infty$ is returned instead.
    /// - If $0<f(x,p)\leq2^{-2^{30}-1}$, $0.0$ is returned instead.
    /// - If $2^{-2^{30}-1}<f(x,p)<2^{-2^{30}}$, $2^{-2^{30}}$ is returned instead.
    /// - If $-2^{-2^{30}-1}\leq f(x,p)<0$, $-0.0$ is returned instead.
    /// - If $-2^{-2^{30}}<f(x,p)<-2^{-2^{30}-1}$, $-2^{-2^{30}}$ is returned instead.
    ///
    /// Overflow happens for arguments above about $1.36\times10^4$, and for most arguments below
    /// about $-1.36\times10^4$ that are not integers. Underflow happens only for negative arguments
    /// that are extremely close to an integer, and for the negative [`Float`]s closest to zero,
    /// $-2^{-2^{30}}$ at any precision: there $G(x)$ is slightly closer to zero than $x$.
    ///
    /// The result is correctly rounded. Finding it takes $G(x)$ not to be a rounding boundary,
    /// which is a number with at most `prec + 1` significant bits. This is known when $x$ is an
    /// integer. Nothing suggests that it ever fails, but it has not been proven for any other $x$,
    /// and this function would not terminate if it did fail.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::barnes_g_prec_round_ref`] instead. If you know that your target precision is the
    /// precision of the input, consider using `(&Float).barnes_g()` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec,
    /// self.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use malachite_float::Float;
    /// use std::cmp::Ordering::*;
    ///
    /// let (g, o) = Float::one_half_prec(100).barnes_g_prec_ref(5);
    /// assert_eq!(g.to_string(), "0.594");
    /// assert_eq!(o, Less);
    ///
    /// let (g, o) = Float::one_half_prec(100).barnes_g_prec_ref(20);
    /// assert_eq!(g.to_string(), "0.60324383");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn barnes_g_prec_ref(&self, prec: u64) -> (Self, Ordering) {
        self.barnes_g_prec_round_ref(prec, Nearest)
    }

    /// Computes $G(x)$, the Barnes G-function, of a [`Float`], rounding the result with the
    /// specified rounding mode. The [`Float`] is taken by value. An [`Ordering`] is also returned,
    /// indicating whether the rounded value is less than, equal to, or greater than the exact
    /// value. Although `NaN`s are not comparable to any [`Float`], whenever this function returns a
    /// `NaN` it also returns `Equal`.
    ///
    /// $G(x)$ satisfies $G(1) = 1$ and $G(x+1) = \Gamma(x) G(x)$, where $\Gamma$ is the gamma
    /// function, so if $n$ is an integer and $n > 1$, $G(n) = 1!\,2!\cdots (n-2)!$. It is defined
    /// for every real $x$, and its only zeros are $0, -1, -2, \ldots$.
    ///
    /// The precision of the output is the precision of the input. See [`RoundingMode`] for a
    /// description of the possible rounding modes.
    ///
    /// $$
    /// f(x,m) = G(x)+\varepsilon.
    /// $$
    /// - If $G(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $G(x)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |G(x)|\rfloor-p+1}$, where $p$ is the precision of the input.
    /// - If $G(x)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |G(x)|\rfloor-p}$, where $p$ is the precision of the input.
    ///
    /// If the output has a precision, it is the precision of the input.
    ///
    /// Special cases:
    /// - $f(\text{NaN},m)=\text{NaN}$
    /// - $f(\infty,m)=\infty$
    /// - $f(-\infty,m)=\text{NaN}$
    /// - $f(\pm0.0,m)=\pm0.0$
    /// - $f(x,m)=0.0$ if $x$ is a negative integer
    ///
    /// See the [`Float::barnes_g_prec_round`] documentation for information on overflow and
    /// underflow, and on termination.
    ///
    /// If you want to specify an output precision, consider using [`Float::barnes_g_prec_round`]
    /// instead. If you know you'll be using the `Nearest` rounding mode, consider using
    /// [`Float::barnes_g`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `self.significant_bits()`.
    ///
    /// # Panics
    /// Panics if `rm` is `Exact` but the result cannot be represented exactly with the input
    /// precision (it can only when it is zero, infinite, or `NaN`, or when $x$ is a positive
    /// integer and $G(x)$ fits in the precision).
    ///
    /// # Examples
    /// ```
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use std::cmp::Ordering::*;
    ///
    /// let (g, o) = Float::one_half_prec(100).barnes_g_round(Floor);
    /// assert_eq!(g.to_string(), "0.60324428120944620619142922453453");
    /// assert_eq!(o, Less);
    ///
    /// let (g, o) = Float::one_half_prec(100).barnes_g_round(Ceiling);
    /// assert_eq!(g.to_string(), "0.60324428120944620619142922453532");
    /// assert_eq!(o, Greater);
    ///
    /// let (g, o) = Float::one_half_prec(100).barnes_g_round(Nearest);
    /// assert_eq!(g.to_string(), "0.60324428120944620619142922453453");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn barnes_g_round(self, rm: RoundingMode) -> (Self, Ordering) {
        let prec = self.significant_bits();
        self.barnes_g_prec_round(prec, rm)
    }

    /// Computes $G(x)$, the Barnes G-function, of a [`Float`], rounding the result with the
    /// specified rounding mode. The [`Float`] is taken by reference. An [`Ordering`] is also
    /// returned, indicating whether the rounded value is less than, equal to, or greater than the
    /// exact value. Although `NaN`s are not comparable to any [`Float`], whenever this function
    /// returns a `NaN` it also returns `Equal`.
    ///
    /// $G(x)$ satisfies $G(1) = 1$ and $G(x+1) = \Gamma(x) G(x)$, where $\Gamma$ is the gamma
    /// function, so if $n$ is an integer and $n > 1$, $G(n) = 1!\,2!\cdots (n-2)!$. It is defined
    /// for every real $x$, and its only zeros are $0, -1, -2, \ldots$.
    ///
    /// The precision of the output is the precision of the input. See [`RoundingMode`] for a
    /// description of the possible rounding modes.
    ///
    /// $$
    /// f(x,m) = G(x)+\varepsilon.
    /// $$
    /// - If $G(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $G(x)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |G(x)|\rfloor-p+1}$, where $p$ is the precision of the input.
    /// - If $G(x)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |G(x)|\rfloor-p}$, where $p$ is the precision of the input.
    ///
    /// If the output has a precision, it is the precision of the input.
    ///
    /// Special cases:
    /// - $f(\text{NaN},m)=\text{NaN}$
    /// - $f(\infty,m)=\infty$
    /// - $f(-\infty,m)=\text{NaN}$
    /// - $f(\pm0.0,m)=\pm0.0$
    /// - $f(x,m)=0.0$ if $x$ is a negative integer
    ///
    /// See the [`Float::barnes_g_prec_round`] documentation for information on overflow and
    /// underflow, and on termination.
    ///
    /// If you want to specify an output precision, consider using
    /// [`Float::barnes_g_prec_round_ref`] instead. If you know you'll be using the `Nearest`
    /// rounding mode, consider using `(&Float).barnes_g()` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `self.significant_bits()`.
    ///
    /// # Panics
    /// Panics if `rm` is `Exact` but the result cannot be represented exactly with the input
    /// precision (it can only when it is zero, infinite, or `NaN`, or when $x$ is a positive
    /// integer and $G(x)$ fits in the precision).
    ///
    /// # Examples
    /// ```
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use std::cmp::Ordering::*;
    ///
    /// let (g, o) = Float::one_half_prec(100).barnes_g_round_ref(Floor);
    /// assert_eq!(g.to_string(), "0.60324428120944620619142922453453");
    /// assert_eq!(o, Less);
    ///
    /// let (g, o) = Float::one_half_prec(100).barnes_g_round_ref(Ceiling);
    /// assert_eq!(g.to_string(), "0.60324428120944620619142922453532");
    /// assert_eq!(o, Greater);
    ///
    /// let (g, o) = Float::one_half_prec(100).barnes_g_round_ref(Nearest);
    /// assert_eq!(g.to_string(), "0.60324428120944620619142922453453");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn barnes_g_round_ref(&self, rm: RoundingMode) -> (Self, Ordering) {
        self.barnes_g_prec_round_ref(self.significant_bits(), rm)
    }

    /// Computes $G(x)$, the Barnes G-function, of a [`Float`] in place, rounding the result to the
    /// specified precision and with the specified rounding mode. An [`Ordering`] is returned,
    /// indicating whether the rounded value is less than, equal to, or greater than the exact
    /// value. Although `NaN`s are not comparable to any [`Float`], whenever this function sets the
    /// [`Float`] to `NaN` it also returns `Equal`.
    ///
    /// $G(x)$ satisfies $G(1) = 1$ and $G(x+1) = \Gamma(x) G(x)$, where $\Gamma$ is the gamma
    /// function, so if $n$ is an integer and $n > 1$, $G(n) = 1!\,2!\cdots (n-2)!$. It is defined
    /// for every real $x$, and its only zeros are $0, -1, -2, \ldots$.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets G(x)+\varepsilon.
    /// $$
    /// - If $G(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $G(x)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |G(x)|\rfloor-p+1}$.
    /// - If $G(x)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |G(x)|\rfloor-p}$.
    ///
    /// If the output has a precision, it is `prec`.
    ///
    /// See the [`Float::barnes_g_prec_round`] documentation for information on special cases,
    /// overflow and underflow, and termination.
    ///
    /// If you know you'll be using `Nearest`, consider using [`Float::barnes_g_prec_assign`]
    /// instead. If you know that your target precision is the precision of the input, consider
    /// using [`Float::barnes_g_round_assign`] instead. If both of these things are true, consider
    /// using [`Float::barnes_g_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec,
    /// self.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with the given precision (it can only when it is zero, infinite, or `NaN`, or when $x$ is a
    /// positive integer and $G(x)$ fits in the precision).
    ///
    /// # Examples
    /// ```
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use std::cmp::Ordering::*;
    ///
    /// let mut x = Float::one_half_prec(100);
    /// assert_eq!(x.barnes_g_prec_round_assign(5, Floor), Less);
    /// assert_eq!(x.to_string(), "0.594");
    ///
    /// let mut x = Float::one_half_prec(100);
    /// assert_eq!(x.barnes_g_prec_round_assign(5, Ceiling), Greater);
    /// assert_eq!(x.to_string(), "0.625");
    ///
    /// let mut x = Float::one_half_prec(100);
    /// assert_eq!(x.barnes_g_prec_round_assign(5, Nearest), Less);
    /// assert_eq!(x.to_string(), "0.594");
    ///
    /// let mut x = Float::one_half_prec(100);
    /// assert_eq!(x.barnes_g_prec_round_assign(20, Floor), Less);
    /// assert_eq!(x.to_string(), "0.60324383");
    ///
    /// let mut x = Float::one_half_prec(100);
    /// assert_eq!(x.barnes_g_prec_round_assign(20, Ceiling), Greater);
    /// assert_eq!(x.to_string(), "0.60324478");
    ///
    /// let mut x = Float::one_half_prec(100);
    /// assert_eq!(x.barnes_g_prec_round_assign(20, Nearest), Less);
    /// assert_eq!(x.to_string(), "0.60324383");
    /// ```
    #[inline]
    pub fn barnes_g_prec_round_assign(&mut self, prec: u64, rm: RoundingMode) -> Ordering {
        let (result, o) = core::mem::take(self).barnes_g_prec_round(prec, rm);
        *self = result;
        o
    }

    /// Computes $G(x)$, the Barnes G-function, of a [`Float`] in place, rounding the result to the
    /// nearest value of the specified precision. An [`Ordering`] is returned, indicating whether
    /// the rounded value is less than, equal to, or greater than the exact value. Although `NaN`s
    /// are not comparable to any [`Float`], whenever this function sets the [`Float`] to `NaN` it
    /// also returns `Equal`.
    ///
    /// $G(x)$ satisfies $G(1) = 1$ and $G(x+1) = \Gamma(x) G(x)$, where $\Gamma$ is the gamma
    /// function, so if $n$ is an integer and $n > 1$, $G(n) = 1!\,2!\cdots (n-2)!$. It is defined
    /// for every real $x$, and its only zeros are $0, -1, -2, \ldots$.
    ///
    /// If the value is equidistant from two [`Float`]s with the specified precision, the [`Float`]
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets G(x)+\varepsilon.
    /// $$
    /// - If $G(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $G(x)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |G(x)|\rfloor-p}$.
    ///
    /// If the output has a precision, it is `prec`.
    ///
    /// See the [`Float::barnes_g_prec_round`] documentation for information on special cases,
    /// overflow and underflow, and termination.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::barnes_g_prec_round_assign`] instead. If you know that your target precision is the
    /// precision of the input, consider using [`Float::barnes_g_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec,
    /// self.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use malachite_float::Float;
    /// use std::cmp::Ordering::*;
    ///
    /// let mut x = Float::one_half_prec(100);
    /// assert_eq!(x.barnes_g_prec_assign(5), Less);
    /// assert_eq!(x.to_string(), "0.594");
    ///
    /// let mut x = Float::one_half_prec(100);
    /// assert_eq!(x.barnes_g_prec_assign(20), Less);
    /// assert_eq!(x.to_string(), "0.60324383");
    /// ```
    #[inline]
    pub fn barnes_g_prec_assign(&mut self, prec: u64) -> Ordering {
        self.barnes_g_prec_round_assign(prec, Nearest)
    }

    /// Computes $G(x)$, the Barnes G-function, of a [`Float`] in place, rounding the result with
    /// the specified rounding mode. An [`Ordering`] is returned, indicating whether the rounded
    /// value is less than, equal to, or greater than the exact value. Although `NaN`s are not
    /// comparable to any [`Float`], whenever this function sets the [`Float`] to `NaN` it also
    /// returns `Equal`.
    ///
    /// $G(x)$ satisfies $G(1) = 1$ and $G(x+1) = \Gamma(x) G(x)$, where $\Gamma$ is the gamma
    /// function, so if $n$ is an integer and $n > 1$, $G(n) = 1!\,2!\cdots (n-2)!$. It is defined
    /// for every real $x$, and its only zeros are $0, -1, -2, \ldots$.
    ///
    /// The precision of the output is the precision of the input. See [`RoundingMode`] for a
    /// description of the possible rounding modes.
    ///
    /// $$
    /// x \gets G(x)+\varepsilon.
    /// $$
    /// - If $G(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $G(x)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |G(x)|\rfloor-p+1}$, where $p$ is the precision of the input.
    /// - If $G(x)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |G(x)|\rfloor-p}$, where $p$ is the precision of the input.
    ///
    /// If the output has a precision, it is the precision of the input.
    ///
    /// See the [`Float::barnes_g_prec_round`] documentation for information on special cases,
    /// overflow and underflow, and termination.
    ///
    /// If you want to specify an output precision, consider using
    /// [`Float::barnes_g_prec_round_assign`] instead. If you know you'll be using the `Nearest`
    /// rounding mode, consider using [`Float::barnes_g_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `self.significant_bits()`.
    ///
    /// # Panics
    /// Panics if `rm` is `Exact` but the result cannot be represented exactly with the input
    /// precision (it can only when it is zero, infinite, or `NaN`, or when $x$ is a positive
    /// integer and $G(x)$ fits in the precision).
    ///
    /// # Examples
    /// ```
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use std::cmp::Ordering::*;
    ///
    /// let mut x = Float::one_half_prec(100);
    /// assert_eq!(x.barnes_g_round_assign(Floor), Less);
    /// assert_eq!(x.to_string(), "0.60324428120944620619142922453453");
    ///
    /// let mut x = Float::one_half_prec(100);
    /// assert_eq!(x.barnes_g_round_assign(Ceiling), Greater);
    /// assert_eq!(x.to_string(), "0.60324428120944620619142922453532");
    ///
    /// let mut x = Float::one_half_prec(100);
    /// assert_eq!(x.barnes_g_round_assign(Nearest), Less);
    /// assert_eq!(x.to_string(), "0.60324428120944620619142922453453");
    /// ```
    #[inline]
    pub fn barnes_g_round_assign(&mut self, rm: RoundingMode) -> Ordering {
        let prec = self.significant_bits();
        self.barnes_g_prec_round_assign(prec, rm)
    }

    /// Computes $G(x)$, the Barnes G-function, of a [`Rational`], rounding the result to the
    /// specified precision and with the specified rounding mode and returning the result as a
    /// [`Float`]. The [`Rational`] is taken by value. An [`Ordering`] is also returned, indicating
    /// whether the rounded value is less than, equal to, or greater than the exact value. Although
    /// `NaN`s are not comparable to any [`Float`], whenever this function returns a `NaN` it also
    /// returns `Equal`.
    ///
    /// $G(x)$ satisfies $G(1) = 1$ and $G(x+1) = \Gamma(x) G(x)$, where $\Gamma$ is the gamma
    /// function, so if $n$ is an integer and $n > 1$, $G(n) = 1!\,2!\cdots (n-2)!$. It is defined
    /// for every real $x$, and its only zeros are $0, -1, -2, \ldots$.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p,m) = G(x)+\varepsilon.
    /// $$
    /// - If $G(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $G(x)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |G(x)|\rfloor-p+1}$.
    /// - If $G(x)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |G(x)|\rfloor-p}$.
    ///
    /// If the output has a precision, it is `prec`.
    ///
    /// Special cases:
    /// - $f(x,p,m)=0.0$ if $x$ is 0 or a negative integer
    ///
    /// Overflow and underflow:
    /// - If $f(x,p,m)\geq 2^{2^{30}-1}$ and $m$ is `Ceiling`, `Up`, or `Nearest`, $\infty$ is
    ///   returned instead.
    /// - If $f(x,p,m)\geq 2^{2^{30}-1}$ and $m$ is `Floor` or `Down`, $(1-(1/2)^p)2^{2^{30}-1}$ is
    ///   returned instead.
    /// - If $f(x,p,m)\leq -2^{2^{30}-1}$ and $m$ is `Floor`, `Up`, or `Nearest`, $-\infty$ is
    ///   returned instead.
    /// - If $f(x,p,m)\leq -2^{2^{30}-1}$ and $m$ is `Ceiling` or `Down`, $-(1-(1/2)^p)2^{2^{30}-1}$
    ///   is returned instead.
    /// - If $0<f(x,p,m)<2^{-2^{30}}$, and $m$ is `Floor` or `Down`, $0.0$ is returned instead.
    /// - If $0<f(x,p,m)<2^{-2^{30}}$, and $m$ is `Ceiling` or `Up`, $2^{-2^{30}}$ is returned
    ///   instead.
    /// - If $0<f(x,p,m)\leq2^{-2^{30}-1}$, and $m$ is `Nearest`, $0.0$ is returned instead.
    /// - If $2^{-2^{30}-1}<f(x,p,m)<2^{-2^{30}}$, and $m$ is `Nearest`, $2^{-2^{30}}$ is returned
    ///   instead.
    /// - If $-2^{-2^{30}}<f(x,p,m)<0$, and $m$ is `Ceiling` or `Down`, $-0.0$ is returned instead.
    /// - If $-2^{-2^{30}}<f(x,p,m)<0$, and $m$ is `Floor` or `Up`, $-2^{-2^{30}}$ is returned
    ///   instead.
    /// - If $-2^{-2^{30}-1}\leq f(x,p,m)<0$, and $m$ is `Nearest`, $-0.0$ is returned instead.
    /// - If $-2^{-2^{30}}<f(x,p,m)<-2^{-2^{30}-1}$, and $m$ is `Nearest`, $-2^{-2^{30}}$ is
    ///   returned instead.
    ///
    /// Overflow happens for arguments above about $1.36\times10^4$, and for most arguments below
    /// about $-1.36\times10^4$ that are not integers. Underflow happens only for negative arguments
    /// that are extremely close to an integer, and for arguments of magnitude less than about
    /// $2^{-2^{30}}$.
    ///
    /// The result is correctly rounded. Finding it takes $G(x)$ not to be a rounding boundary,
    /// which is a number with at most `prec + 1` significant bits. This is known when $x$ is an
    /// integer. Nothing suggests that it ever fails, but it has not been proven for any other $x$,
    /// and this function would not terminate if it did fail.
    ///
    /// If you know you'll be using `Nearest`, consider using [`Float::barnes_g_rational_prec`]
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec, x.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with the given precision (it can only when it is zero, infinite, or `NaN`, or when $x$ is a
    /// positive integer and $G(x)$ fits in the precision).
    ///
    /// # Examples
    /// ```
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let (g, o) =
    ///     Float::barnes_g_rational_prec_round(Rational::from_unsigneds(1u8, 3), 5, Floor);
    /// assert_eq!(g.to_string(), "0.391");
    /// assert_eq!(o, Less);
    ///
    /// let (g, o) =
    ///     Float::barnes_g_rational_prec_round(Rational::from_unsigneds(1u8, 3), 5, Ceiling);
    /// assert_eq!(g.to_string(), "0.406");
    /// assert_eq!(o, Greater);
    ///
    /// let (g, o) =
    ///     Float::barnes_g_rational_prec_round(Rational::from_unsigneds(1u8, 3), 5, Nearest);
    /// assert_eq!(g.to_string(), "0.406");
    /// assert_eq!(o, Greater);
    ///
    /// let (g, o) =
    ///     Float::barnes_g_rational_prec_round(Rational::from_unsigneds(1u8, 3), 20, Floor);
    /// assert_eq!(g.to_string(), "0.40007830");
    /// assert_eq!(o, Less);
    ///
    /// let (g, o) =
    ///     Float::barnes_g_rational_prec_round(Rational::from_unsigneds(1u8, 3), 20, Ceiling);
    /// assert_eq!(g.to_string(), "0.40007877");
    /// assert_eq!(o, Greater);
    ///
    /// let (g, o) =
    ///     Float::barnes_g_rational_prec_round(Rational::from_unsigneds(1u8, 3), 20, Nearest);
    /// assert_eq!(g.to_string(), "0.40007830");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn barnes_g_rational_prec_round(
        x: Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        barnes_g_rational_prec_round_helper(&x, prec, rm)
    }

    /// Computes $G(x)$, the Barnes G-function, of a [`Rational`], rounding the result to the
    /// specified precision and with the specified rounding mode and returning the result as a
    /// [`Float`]. The [`Rational`] is taken by reference. An [`Ordering`] is also returned,
    /// indicating whether the rounded value is less than, equal to, or greater than the exact
    /// value. Although `NaN`s are not comparable to any [`Float`], whenever this function returns a
    /// `NaN` it also returns `Equal`.
    ///
    /// $G(x)$ satisfies $G(1) = 1$ and $G(x+1) = \Gamma(x) G(x)$, where $\Gamma$ is the gamma
    /// function, so if $n$ is an integer and $n > 1$, $G(n) = 1!\,2!\cdots (n-2)!$. It is defined
    /// for every real $x$, and its only zeros are $0, -1, -2, \ldots$.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p,m) = G(x)+\varepsilon.
    /// $$
    /// - If $G(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $G(x)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |G(x)|\rfloor-p+1}$.
    /// - If $G(x)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |G(x)|\rfloor-p}$.
    ///
    /// If the output has a precision, it is `prec`.
    ///
    /// Special cases:
    /// - $f(x,p,m)=0.0$ if $x$ is 0 or a negative integer
    ///
    /// Overflow and underflow:
    /// - If $f(x,p,m)\geq 2^{2^{30}-1}$ and $m$ is `Ceiling`, `Up`, or `Nearest`, $\infty$ is
    ///   returned instead.
    /// - If $f(x,p,m)\geq 2^{2^{30}-1}$ and $m$ is `Floor` or `Down`, $(1-(1/2)^p)2^{2^{30}-1}$ is
    ///   returned instead.
    /// - If $f(x,p,m)\leq -2^{2^{30}-1}$ and $m$ is `Floor`, `Up`, or `Nearest`, $-\infty$ is
    ///   returned instead.
    /// - If $f(x,p,m)\leq -2^{2^{30}-1}$ and $m$ is `Ceiling` or `Down`, $-(1-(1/2)^p)2^{2^{30}-1}$
    ///   is returned instead.
    /// - If $0<f(x,p,m)<2^{-2^{30}}$, and $m$ is `Floor` or `Down`, $0.0$ is returned instead.
    /// - If $0<f(x,p,m)<2^{-2^{30}}$, and $m$ is `Ceiling` or `Up`, $2^{-2^{30}}$ is returned
    ///   instead.
    /// - If $0<f(x,p,m)\leq2^{-2^{30}-1}$, and $m$ is `Nearest`, $0.0$ is returned instead.
    /// - If $2^{-2^{30}-1}<f(x,p,m)<2^{-2^{30}}$, and $m$ is `Nearest`, $2^{-2^{30}}$ is returned
    ///   instead.
    /// - If $-2^{-2^{30}}<f(x,p,m)<0$, and $m$ is `Ceiling` or `Down`, $-0.0$ is returned instead.
    /// - If $-2^{-2^{30}}<f(x,p,m)<0$, and $m$ is `Floor` or `Up`, $-2^{-2^{30}}$ is returned
    ///   instead.
    /// - If $-2^{-2^{30}-1}\leq f(x,p,m)<0$, and $m$ is `Nearest`, $-0.0$ is returned instead.
    /// - If $-2^{-2^{30}}<f(x,p,m)<-2^{-2^{30}-1}$, and $m$ is `Nearest`, $-2^{-2^{30}}$ is
    ///   returned instead.
    ///
    /// Overflow happens for arguments above about $1.36\times10^4$, and for most arguments below
    /// about $-1.36\times10^4$ that are not integers. Underflow happens only for negative arguments
    /// that are extremely close to an integer, and for arguments of magnitude less than about
    /// $2^{-2^{30}}$.
    ///
    /// The result is correctly rounded. Finding it takes $G(x)$ not to be a rounding boundary,
    /// which is a number with at most `prec + 1` significant bits. This is known when $x$ is an
    /// integer. Nothing suggests that it ever fails, but it has not been proven for any other $x$,
    /// and this function would not terminate if it did fail.
    ///
    /// If you know you'll be using `Nearest`, consider using [`Float::barnes_g_rational_prec_ref`]
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec, x.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with the given precision (it can only when it is zero, infinite, or `NaN`, or when $x$ is a
    /// positive integer and $G(x)$ fits in the precision).
    ///
    /// # Examples
    /// ```
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let (g, o) =
    ///     Float::barnes_g_rational_prec_round_ref(&Rational::from_unsigneds(1u8, 3), 5, Floor);
    /// assert_eq!(g.to_string(), "0.391");
    /// assert_eq!(o, Less);
    ///
    /// let (g, o) =
    ///     Float::barnes_g_rational_prec_round_ref(&Rational::from_unsigneds(1u8, 3), 5, Ceiling);
    /// assert_eq!(g.to_string(), "0.406");
    /// assert_eq!(o, Greater);
    ///
    /// let (g, o) =
    ///     Float::barnes_g_rational_prec_round_ref(&Rational::from_unsigneds(1u8, 3), 5, Nearest);
    /// assert_eq!(g.to_string(), "0.406");
    /// assert_eq!(o, Greater);
    ///
    /// let (g, o) =
    ///     Float::barnes_g_rational_prec_round_ref(&Rational::from_unsigneds(1u8, 3), 20, Floor);
    /// assert_eq!(g.to_string(), "0.40007830");
    /// assert_eq!(o, Less);
    ///
    /// let (g, o) =
    ///     Float::barnes_g_rational_prec_round_ref(&Rational::from_unsigneds(1u8, 3), 20, Ceiling);
    /// assert_eq!(g.to_string(), "0.40007877");
    /// assert_eq!(o, Greater);
    ///
    /// let (g, o) =
    ///     Float::barnes_g_rational_prec_round_ref(&Rational::from_unsigneds(1u8, 3), 20, Nearest);
    /// assert_eq!(g.to_string(), "0.40007830");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn barnes_g_rational_prec_round_ref(
        x: &Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        barnes_g_rational_prec_round_helper(x, prec, rm)
    }

    /// Computes $G(x)$, the Barnes G-function, of a [`Rational`], rounding the result to the
    /// nearest value of the specified precision and returning the result as a [`Float`]. The
    /// [`Rational`] is taken by value. An [`Ordering`] is also returned, indicating whether the
    /// rounded value is less than, equal to, or greater than the exact value. Although `NaN`s are
    /// not comparable to any [`Float`], whenever this function returns a `NaN` it also returns
    /// `Equal`.
    ///
    /// $G(x)$ satisfies $G(1) = 1$ and $G(x+1) = \Gamma(x) G(x)$, where $\Gamma$ is the gamma
    /// function, so if $n$ is an integer and $n > 1$, $G(n) = 1!\,2!\cdots (n-2)!$. It is defined
    /// for every real $x$, and its only zeros are $0, -1, -2, \ldots$.
    ///
    /// If the value is equidistant from two [`Float`]s with the specified precision, the [`Float`]
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,p) = G(x)+\varepsilon.
    /// $$
    /// - If $G(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $G(x)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |G(x)|\rfloor-p}$.
    ///
    /// If the output has a precision, it is `prec`.
    ///
    /// Special cases:
    /// - $f(x,p)=0.0$ if $x$ is 0 or a negative integer
    ///
    /// Overflow and underflow:
    /// - If $f(x,p)\geq 2^{2^{30}-1}$, $\infty$ is returned instead.
    /// - If $f(x,p)\leq -2^{2^{30}-1}$, $-\infty$ is returned instead.
    /// - If $0<f(x,p)\leq2^{-2^{30}-1}$, $0.0$ is returned instead.
    /// - If $2^{-2^{30}-1}<f(x,p)<2^{-2^{30}}$, $2^{-2^{30}}$ is returned instead.
    /// - If $-2^{-2^{30}-1}\leq f(x,p)<0$, $-0.0$ is returned instead.
    /// - If $-2^{-2^{30}}<f(x,p)<-2^{-2^{30}-1}$, $-2^{-2^{30}}$ is returned instead.
    ///
    /// Overflow happens for arguments above about $1.36\times10^4$, and for most arguments below
    /// about $-1.36\times10^4$ that are not integers. Underflow happens only for negative arguments
    /// that are extremely close to an integer, and for arguments of magnitude less than about
    /// $2^{-2^{30}}$.
    ///
    /// The result is correctly rounded. Finding it takes $G(x)$ not to be a rounding boundary,
    /// which is a number with at most `prec + 1` significant bits. This is known when $x$ is an
    /// integer. Nothing suggests that it ever fails, but it has not been proven for any other $x$,
    /// and this function would not terminate if it did fail.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::barnes_g_rational_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec, x.significant_bits())`.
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
    /// let (g, o) = Float::barnes_g_rational_prec(Rational::from_unsigneds(1u8, 3), 5);
    /// assert_eq!(g.to_string(), "0.406");
    /// assert_eq!(o, Greater);
    ///
    /// let (g, o) = Float::barnes_g_rational_prec(Rational::from_unsigneds(1u8, 3), 20);
    /// assert_eq!(g.to_string(), "0.40007830");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn barnes_g_rational_prec(x: Rational, prec: u64) -> (Self, Ordering) {
        Self::barnes_g_rational_prec_round(x, prec, Nearest)
    }

    /// Computes $G(x)$, the Barnes G-function, of a [`Rational`], rounding the result to the
    /// nearest value of the specified precision and returning the result as a [`Float`]. The
    /// [`Rational`] is taken by reference. An [`Ordering`] is also returned, indicating whether the
    /// rounded value is less than, equal to, or greater than the exact value. Although `NaN`s are
    /// not comparable to any [`Float`], whenever this function returns a `NaN` it also returns
    /// `Equal`.
    ///
    /// $G(x)$ satisfies $G(1) = 1$ and $G(x+1) = \Gamma(x) G(x)$, where $\Gamma$ is the gamma
    /// function, so if $n$ is an integer and $n > 1$, $G(n) = 1!\,2!\cdots (n-2)!$. It is defined
    /// for every real $x$, and its only zeros are $0, -1, -2, \ldots$.
    ///
    /// If the value is equidistant from two [`Float`]s with the specified precision, the [`Float`]
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,p) = G(x)+\varepsilon.
    /// $$
    /// - If $G(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $G(x)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |G(x)|\rfloor-p}$.
    ///
    /// If the output has a precision, it is `prec`.
    ///
    /// Special cases:
    /// - $f(x,p)=0.0$ if $x$ is 0 or a negative integer
    ///
    /// Overflow and underflow:
    /// - If $f(x,p)\geq 2^{2^{30}-1}$, $\infty$ is returned instead.
    /// - If $f(x,p)\leq -2^{2^{30}-1}$, $-\infty$ is returned instead.
    /// - If $0<f(x,p)\leq2^{-2^{30}-1}$, $0.0$ is returned instead.
    /// - If $2^{-2^{30}-1}<f(x,p)<2^{-2^{30}}$, $2^{-2^{30}}$ is returned instead.
    /// - If $-2^{-2^{30}-1}\leq f(x,p)<0$, $-0.0$ is returned instead.
    /// - If $-2^{-2^{30}}<f(x,p)<-2^{-2^{30}-1}$, $-2^{-2^{30}}$ is returned instead.
    ///
    /// Overflow happens for arguments above about $1.36\times10^4$, and for most arguments below
    /// about $-1.36\times10^4$ that are not integers. Underflow happens only for negative arguments
    /// that are extremely close to an integer, and for arguments of magnitude less than about
    /// $2^{-2^{30}}$.
    ///
    /// The result is correctly rounded. Finding it takes $G(x)$ not to be a rounding boundary,
    /// which is a number with at most `prec + 1` significant bits. This is known when $x$ is an
    /// integer. Nothing suggests that it ever fails, but it has not been proven for any other $x$,
    /// and this function would not terminate if it did fail.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::barnes_g_rational_prec_round_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec, x.significant_bits())`.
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
    /// let (g, o) = Float::barnes_g_rational_prec_ref(&Rational::from_unsigneds(1u8, 3), 5);
    /// assert_eq!(g.to_string(), "0.406");
    /// assert_eq!(o, Greater);
    ///
    /// let (g, o) = Float::barnes_g_rational_prec_ref(&Rational::from_unsigneds(1u8, 3), 20);
    /// assert_eq!(g.to_string(), "0.40007830");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn barnes_g_rational_prec_ref(x: &Rational, prec: u64) -> (Self, Ordering) {
        Self::barnes_g_rational_prec_round_ref(x, prec, Nearest)
    }
}

impl BarnesG for Float {
    type Output = Self;

    /// Computes $G(x)$, the Barnes G-function, of a [`Float`], taking it by value.
    ///
    /// $G(x)$ satisfies $G(1) = 1$ and $G(x+1) = \Gamma(x) G(x)$, where $\Gamma$ is the gamma
    /// function, so if $n$ is an integer and $n > 1$, $G(n) = 1!\,2!\cdots (n-2)!$. It is defined
    /// for every real $x$, and its only zeros are $0, -1, -2, \ldots$.
    ///
    /// If the output has a precision, it is the precision of the input. If the value is equidistant
    /// from two [`Float`]s with the specified precision, the [`Float`] with fewer 1s in its binary
    /// expansion is chosen. See [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x) = G(x)+\varepsilon.
    /// $$
    /// - If $G(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $G(x)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |G(x)|\rfloor-p}$, where $p$ is the precision of the input.
    ///
    /// Special cases:
    /// - $f(\text{NaN})=\text{NaN}$
    /// - $f(\infty)=\infty$
    /// - $f(-\infty)=\text{NaN}$
    /// - $f(\pm0.0)=\pm0.0$
    /// - $f(x)=0.0$ if $x$ is a negative integer
    ///
    /// See the [`Float::barnes_g_prec_round`] documentation for information on overflow and
    /// underflow, and on termination.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::barnes_g_round`] instead. If you want to specify the output precision, consider
    /// using [`Float::barnes_g_prec`]. If you want both of these things, consider using
    /// [`Float::barnes_g_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `self.significant_bits()`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::{Infinity, NaN, NegativeOne, Zero};
    /// use malachite_base::num::gamma::traits::BarnesG;
    /// use malachite_float::Float;
    ///
    /// assert!(Float::NAN.barnes_g().is_nan());
    /// assert_eq!(Float::INFINITY.barnes_g(), Float::INFINITY);
    /// assert_eq!(Float::NEGATIVE_ONE.barnes_g(), Float::ZERO);
    /// assert_eq!(
    ///     Float::one_half_prec(100).barnes_g().to_string(),
    ///     "0.60324428120944620619142922453453"
    /// );
    /// ```
    #[inline]
    fn barnes_g(self) -> Self {
        let prec = self.significant_bits();
        self.barnes_g_prec(prec).0
    }
}

impl BarnesG for &Float {
    type Output = Float;

    /// Computes $G(x)$, the Barnes G-function, of a [`Float`], taking it by reference.
    ///
    /// $G(x)$ satisfies $G(1) = 1$ and $G(x+1) = \Gamma(x) G(x)$, where $\Gamma$ is the gamma
    /// function, so if $n$ is an integer and $n > 1$, $G(n) = 1!\,2!\cdots (n-2)!$. It is defined
    /// for every real $x$, and its only zeros are $0, -1, -2, \ldots$.
    ///
    /// If the output has a precision, it is the precision of the input. If the value is equidistant
    /// from two [`Float`]s with the specified precision, the [`Float`] with fewer 1s in its binary
    /// expansion is chosen. See [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x) = G(x)+\varepsilon.
    /// $$
    /// - If $G(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $G(x)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |G(x)|\rfloor-p}$, where $p$ is the precision of the input.
    ///
    /// Special cases:
    /// - $f(\text{NaN})=\text{NaN}$
    /// - $f(\infty)=\infty$
    /// - $f(-\infty)=\text{NaN}$
    /// - $f(\pm0.0)=\pm0.0$
    /// - $f(x)=0.0$ if $x$ is a negative integer
    ///
    /// See the [`Float::barnes_g_prec_round`] documentation for information on overflow and
    /// underflow, and on termination.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::barnes_g_round_ref`] instead. If you want to specify the output precision, consider
    /// using [`Float::barnes_g_prec_ref`]. If you want both of these things, consider using
    /// [`Float::barnes_g_prec_round_ref`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `self.significant_bits()`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::{Infinity, NaN, NegativeOne, Zero};
    /// use malachite_base::num::gamma::traits::BarnesG;
    /// use malachite_float::Float;
    ///
    /// assert!((&Float::NAN).barnes_g().is_nan());
    /// assert_eq!((&Float::INFINITY).barnes_g(), Float::INFINITY);
    /// assert_eq!((&Float::NEGATIVE_ONE).barnes_g(), Float::ZERO);
    /// assert_eq!(
    ///     (&Float::one_half_prec(100)).barnes_g().to_string(),
    ///     "0.60324428120944620619142922453453"
    /// );
    /// ```
    #[inline]
    fn barnes_g(self) -> Float {
        self.barnes_g_prec_ref(self.significant_bits()).0
    }
}

impl BarnesGAssign for Float {
    /// Computes $G(x)$, the Barnes G-function, of a [`Float`] in place.
    ///
    /// $G(x)$ satisfies $G(1) = 1$ and $G(x+1) = \Gamma(x) G(x)$, where $\Gamma$ is the gamma
    /// function, so if $n$ is an integer and $n > 1$, $G(n) = 1!\,2!\cdots (n-2)!$. It is defined
    /// for every real $x$, and its only zeros are $0, -1, -2, \ldots$.
    ///
    /// If the output has a precision, it is the precision of the input. If the value is equidistant
    /// from two [`Float`]s with the specified precision, the [`Float`] with fewer 1s in its binary
    /// expansion is chosen. See [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets G(x)+\varepsilon.
    /// $$
    /// - If $G(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $G(x)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |G(x)|\rfloor-p}$, where $p$ is the precision of the input.
    ///
    /// See the [`Float::barnes_g_prec_round`] documentation for information on special cases,
    /// overflow and underflow, and termination.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::barnes_g_round_assign`] instead. If you want to specify the output precision,
    /// consider using [`Float::barnes_g_prec_assign`]. If you want both of these things, consider
    /// using [`Float::barnes_g_prec_round_assign`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `self.significant_bits()`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::{Infinity, NaN, NegativeOne, Zero};
    /// use malachite_base::num::gamma::traits::BarnesGAssign;
    /// use malachite_float::Float;
    ///
    /// let mut x = Float::NAN;
    /// x.barnes_g_assign();
    /// assert!(x.is_nan());
    ///
    /// let mut x = Float::INFINITY;
    /// x.barnes_g_assign();
    /// assert_eq!(x, Float::INFINITY);
    ///
    /// let mut x = Float::NEGATIVE_ONE;
    /// x.barnes_g_assign();
    /// assert_eq!(x, Float::ZERO);
    ///
    /// let mut x = Float::one_half_prec(100);
    /// x.barnes_g_assign();
    /// assert_eq!(x.to_string(), "0.60324428120944620619142922453453");
    /// ```
    #[inline]
    fn barnes_g_assign(&mut self) {
        let prec = self.significant_bits();
        self.barnes_g_prec_assign(prec);
    }
}

/// Computes $G(x)$, the Barnes G-function, of a primitive float.
///
/// $G(x)$ satisfies $G(1) = 1$ and $G(x+1) = \Gamma(x) G(x)$, where $\Gamma$ is the gamma function,
/// so if $n$ is an integer and $n > 1$, $G(n) = 1!\,2!\cdots (n-2)!$. It is defined for every real
/// $x$, and its only zeros are $0, -1, -2, \ldots$.
///
/// $$
/// f(x) = G(x)+\varepsilon.
/// $$
/// - If $G(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
/// - If $G(x)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2 |G(x)|\rfloor-p}$,
///   where $p$ is the precision of the output (typically 24 if `T` is a [`f32`] and 53 if `T` is a
///   [`f64`], but less if the output is subnormal).
///
/// Special cases:
/// - $f(\text{NaN})=\text{NaN}$
/// - $f(\infty)=\infty$
/// - $f(-\infty)=\text{NaN}$
/// - $f(\pm0.0)=\pm0.0$
/// - $f(x)=0.0$ if $x$ is a negative integer
///
/// The result is $\infty$ when $G(x)$ is too large for `T`, which happens for $x$ above about 13.37
/// (`f32`) or 28.48 (`f64`). It is usually $\pm\infty$ for a negative $x$ of large enough magnitude
/// that is not an integer.
///
/// See the [`Float::barnes_g_prec_round`] documentation for information on termination.
///
/// # Worst-case complexity
/// Constant time and additional memory.
///
/// # Examples
/// ```
/// use malachite_base::num::basic::traits::{Infinity, NaN};
/// use malachite_base::num::float::NiceFloat;
/// use malachite_float::float::gamma::barnes_g::primitive_float_barnes_g;
///
/// assert!(primitive_float_barnes_g(f32::NAN).is_nan());
/// assert_eq!(
///     NiceFloat(primitive_float_barnes_g(f32::INFINITY)),
///     NiceFloat(f32::INFINITY)
/// );
/// assert_eq!(NiceFloat(primitive_float_barnes_g(0.0f32)), NiceFloat(0.0));
/// assert_eq!(
///     NiceFloat(primitive_float_barnes_g(-0.0f32)),
///     NiceFloat(-0.0)
/// );
/// assert_eq!(
///     NiceFloat(primitive_float_barnes_g(0.5f32)),
///     NiceFloat(0.6032443)
/// );
/// assert_eq!(NiceFloat(primitive_float_barnes_g(5.0f32)), NiceFloat(12.0));
/// assert_eq!(NiceFloat(primitive_float_barnes_g(-1.0f32)), NiceFloat(0.0));
/// assert_eq!(
///     NiceFloat(primitive_float_barnes_g(-0.5f32)),
///     NiceFloat(-0.17017207)
/// );
/// ```
#[inline]
#[allow(clippy::type_repetition_in_bounds)]
pub fn primitive_float_barnes_g<T: PrimitiveFloat>(x: T) -> T
where
    Float: From<T> + PartialOrd<T>,
    for<'a> T: ExactFrom<&'a Float> + RoundingFrom<&'a Float>,
{
    emulate_float_to_float_fn(Float::barnes_g_prec, x)
}

/// Computes $G(x)$, the Barnes G-function, of a [`Rational`], returning the result as a primitive
/// float.
///
/// $G(x)$ satisfies $G(1) = 1$ and $G(x+1) = \Gamma(x) G(x)$, where $\Gamma$ is the gamma function,
/// so if $n$ is an integer and $n > 1$, $G(n) = 1!\,2!\cdots (n-2)!$. It is defined for every real
/// $x$, and its only zeros are $0, -1, -2, \ldots$.
///
/// $$
/// f(x) = G(x)+\varepsilon.
/// $$
/// - If $G(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
/// - If $G(x)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2 |G(x)|\rfloor-p}$,
///   where $p$ is the precision of the output (typically 24 if `T` is a [`f32`] and 53 if `T` is a
///   [`f64`], but less if the output is subnormal).
///
/// Special cases:
/// - $f(x)=0.0$ if $x$ is 0 or a negative integer
///
/// The result is $\infty$ when $G(x)$ is too large for `T`, which happens for $x$ above about 13.37
/// (`f32`) or 28.48 (`f64`). It is usually $\pm\infty$ for a negative $x$ of large enough magnitude
/// that is not an integer. It is $\pm0.0$ for an $x$ close enough to zero.
///
/// See the [`Float::barnes_g_rational_prec_round`] documentation for information on termination.
///
/// # Worst-case complexity
/// $T(n) = O(n^3 \log n)$
///
/// $M(n) = O(n^2 \log n)$
///
/// where $T$ is time, $M$ is additional memory, and $n$ is `x.significant_bits()`.
///
/// # Examples
/// ```
/// use malachite_base::num::basic::traits::{NegativeOne, Zero};
/// use malachite_base::num::float::NiceFloat;
/// use malachite_float::float::gamma::barnes_g::primitive_float_barnes_g_rational;
/// use malachite_q::Rational;
///
/// assert_eq!(
///     NiceFloat(primitive_float_barnes_g_rational::<f64>(&Rational::ZERO)),
///     NiceFloat(0.0)
/// );
/// assert_eq!(
///     NiceFloat(primitive_float_barnes_g_rational::<f64>(
///         &Rational::from_unsigneds(1u8, 3)
///     )),
///     NiceFloat(0.4000785230907682)
/// );
/// assert_eq!(
///     NiceFloat(primitive_float_barnes_g_rational::<f64>(
///         &Rational::NEGATIVE_ONE
///     )),
///     NiceFloat(0.0)
/// );
/// assert_eq!(
///     NiceFloat(primitive_float_barnes_g_rational::<f64>(&Rational::from(5))),
///     NiceFloat(12.0)
/// );
/// ```
#[inline]
#[allow(clippy::type_repetition_in_bounds)]
pub fn primitive_float_barnes_g_rational<T: PrimitiveFloat>(x: &Rational) -> T
where
    Float: PartialOrd<T>,
    for<'a> T: ExactFrom<&'a Float> + RoundingFrom<&'a Float>,
{
    emulate_rational_to_float_fn(Float::barnes_g_rational_prec_ref, x)
}
