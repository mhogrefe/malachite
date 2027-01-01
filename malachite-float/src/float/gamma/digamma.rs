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
use crate::big_exponent_float::gamma::digamma::{digamma_helper, digamma_rational_helper};
use crate::{Float, emulate_float_to_float_fn, emulate_rational_to_float_fn};
use core::cmp::Ordering::{self, *};
use malachite_base::num::basic::floats::PrimitiveFloat;
use malachite_base::num::conversion::traits::{ExactFrom, RoundingFrom};
use malachite_base::num::gamma::traits::{Digamma, DigammaAssign};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_q::Rational;

// psi(x), rounded to `prec` bits with `rm`. The infinite results at the zeros are the limits from
// the sides that their signs indicate.
//
// This is equivalent to `digammaPrecRound` from `AzFloat/Special.lean`, Azurite, except that it has
// no fuel.
fn digamma_prec_round_helper(x: &Float, prec: u64, rm: RoundingMode) -> (Float, Ordering) {
    assert_ne!(prec, 0);
    match x {
        Float(NaN | Infinity { sign: false }) => (float_nan!(), Equal),
        Float(Zero { sign: true }) => (float_negative_infinity!(), Equal),
        Float(Infinity { sign: true } | Zero { sign: false }) => (float_infinity!(), Equal),
        Float(Finite { .. }) => {
            let (y, o) = digamma_helper(&BigExponentFloat::from(x), prec, rm);
            float_from_rounded_big_exponent_float(y, o, prec, rm)
        }
    }
}

// psi(q) for a `Rational` q, rounded to `prec` bits with `rm`. 0 is treated as a positive zero.
//
// This is equivalent to `digammaRatPrecRound` from `AzFloat/Special.lean`, Azurite, except that it
// has no fuel.
fn digamma_rational_prec_round_helper(
    q: &Rational,
    prec: u64,
    rm: RoundingMode,
) -> (Float, Ordering) {
    assert_ne!(prec, 0);
    if *q == 0u32 {
        return (float_negative_infinity!(), Equal);
    }
    let (y, o) = digamma_rational_helper(q, prec, rm);
    float_from_rounded_big_exponent_float(y, o, prec, rm)
}

impl Float {
    /// Computes $\psi(x)$, the digamma function, of a [`Float`], rounding the result to the
    /// specified precision and with the specified rounding mode. The [`Float`] is taken by value.
    /// An [`Ordering`] is also returned, indicating whether the rounded value is less than, equal
    /// to, or greater than the exact value. Although `NaN`s are not comparable to any [`Float`],
    /// whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// $\psi(x) = \Gamma'(x)/\Gamma(x)$ is the derivative of $\ln |\Gamma(x)|$. It has poles at $0,
    /// -1, -2, \ldots$, and $\psi(x+1) = \psi(x)+1/x$. It has one positive zero, close to 1.46, and
    /// one zero between any two consecutive poles.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p,m) = \psi(x)+\varepsilon.
    /// $$
    /// - If $\psi(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $\psi(x)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |\psi(x)|\rfloor-p+1}$.
    /// - If $\psi(x)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\psi(x)|\rfloor-p}$.
    ///
    /// If the output has a precision, it is `prec`.
    ///
    /// Special cases:
    /// - $f(\text{NaN},p,m)=\text{NaN}$
    /// - $f(\infty,p,m)=\infty$
    /// - $f(-\infty,p,m)=\text{NaN}$
    /// - $f(0.0,p,m)=-\infty$
    /// - $f(-0.0,p,m)=\infty$
    /// - $f(x,p,m)=\text{NaN}$ if $x$ is a negative integer
    ///
    /// Overflow:
    /// - If $f(x,p,m)\geq 2^{2^{30}-1}$ and $m$ is `Ceiling`, `Up`, or `Nearest`, $\infty$ is
    ///   returned instead.
    /// - If $f(x,p,m)\geq 2^{2^{30}-1}$ and $m$ is `Floor` or `Down`, $(1-(1/2)^p)2^{2^{30}-1}$ is
    ///   returned instead.
    /// - If $f(x,p,m)\leq -2^{2^{30}-1}$ and $m$ is `Floor`, `Up`, or `Nearest`, $-\infty$ is
    ///   returned instead.
    /// - If $f(x,p,m)\leq -2^{2^{30}-1}$ and $m$ is `Ceiling` or `Down`, $-(1-(1/2)^p)2^{2^{30}-1}$
    ///   is returned instead.
    ///
    /// Overflow only happens if $|x|$ is at most about $2^{-2^{30}+1}$. Underflow is only possible
    /// if $x$ is so close to a zero of $\psi$ that it has more than about $2^{30}$ bits; it is
    /// handled as in [`Float::mul_prec_round`].
    ///
    /// The result is correctly rounded. Finding it takes $\psi(x)$ not to be a rounding boundary,
    /// which is a number with at most `prec + 1` significant bits. Nothing suggests that this ever
    /// fails, but it has not been proven in general (it is not even known whether $\psi(1)$, the
    /// negative of Euler's constant, is irrational), and this function would not terminate if it
    /// did fail.
    ///
    /// If you know you'll be using `Nearest`, consider using [`Float::digamma_prec`] instead. If
    /// you know that your target precision is the precision of the input, consider using
    /// [`Float::digamma_round`] instead. If both of these things are true, consider using
    /// [`Float::digamma`] instead.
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
    /// Panics if `prec` is zero, or if `rm` is `Exact` and the result is finite.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use std::cmp::Ordering::*;
    ///
    /// let (y, o) = Float::one_half_prec(100).digamma_prec_round(5, Floor);
    /// assert_eq!(y.to_string(), "-2.00");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = Float::one_half_prec(100).digamma_prec_round(5, Ceiling);
    /// assert_eq!(y.to_string(), "-1.94");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = Float::one_half_prec(100).digamma_prec_round(5, Nearest);
    /// assert_eq!(y.to_string(), "-1.94");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = Float::one_half_prec(100).digamma_prec_round(20, Floor);
    /// assert_eq!(y.to_string(), "-1.9635105");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = Float::one_half_prec(100).digamma_prec_round(20, Ceiling);
    /// assert_eq!(y.to_string(), "-1.9635086");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = Float::one_half_prec(100).digamma_prec_round(20, Nearest);
    /// assert_eq!(y.to_string(), "-1.9635105");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn digamma_prec_round(self, prec: u64, rm: RoundingMode) -> (Self, Ordering) {
        digamma_prec_round_helper(&self, prec, rm)
    }

    /// Computes $\psi(x)$, the digamma function, of a [`Float`], rounding the result to the
    /// specified precision and with the specified rounding mode. The [`Float`] is taken by
    /// reference. An [`Ordering`] is also returned, indicating whether the rounded value is less
    /// than, equal to, or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`Float`], whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// $\psi(x) = \Gamma'(x)/\Gamma(x)$ is the derivative of $\ln |\Gamma(x)|$. It has poles at $0,
    /// -1, -2, \ldots$, and $\psi(x+1) = \psi(x)+1/x$. It has one positive zero, close to 1.46, and
    /// one zero between any two consecutive poles.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p,m) = \psi(x)+\varepsilon.
    /// $$
    /// - If $\psi(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $\psi(x)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |\psi(x)|\rfloor-p+1}$.
    /// - If $\psi(x)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\psi(x)|\rfloor-p}$.
    ///
    /// If the output has a precision, it is `prec`.
    ///
    /// Special cases:
    /// - $f(\text{NaN},p,m)=\text{NaN}$
    /// - $f(\infty,p,m)=\infty$
    /// - $f(-\infty,p,m)=\text{NaN}$
    /// - $f(0.0,p,m)=-\infty$
    /// - $f(-0.0,p,m)=\infty$
    /// - $f(x,p,m)=\text{NaN}$ if $x$ is a negative integer
    ///
    /// Overflow:
    /// - If $f(x,p,m)\geq 2^{2^{30}-1}$ and $m$ is `Ceiling`, `Up`, or `Nearest`, $\infty$ is
    ///   returned instead.
    /// - If $f(x,p,m)\geq 2^{2^{30}-1}$ and $m$ is `Floor` or `Down`, $(1-(1/2)^p)2^{2^{30}-1}$ is
    ///   returned instead.
    /// - If $f(x,p,m)\leq -2^{2^{30}-1}$ and $m$ is `Floor`, `Up`, or `Nearest`, $-\infty$ is
    ///   returned instead.
    /// - If $f(x,p,m)\leq -2^{2^{30}-1}$ and $m$ is `Ceiling` or `Down`, $-(1-(1/2)^p)2^{2^{30}-1}$
    ///   is returned instead.
    ///
    /// Overflow only happens if $|x|$ is at most about $2^{-2^{30}+1}$. Underflow is only possible
    /// if $x$ is so close to a zero of $\psi$ that it has more than about $2^{30}$ bits; it is
    /// handled as in [`Float::mul_prec_round`].
    ///
    /// The result is correctly rounded. Finding it takes $\psi(x)$ not to be a rounding boundary,
    /// which is a number with at most `prec + 1` significant bits. Nothing suggests that this ever
    /// fails, but it has not been proven in general (it is not even known whether $\psi(1)$, the
    /// negative of Euler's constant, is irrational), and this function would not terminate if it
    /// did fail.
    ///
    /// If you know you'll be using `Nearest`, consider using [`Float::digamma_prec_ref`] instead.
    /// If you know that your target precision is the precision of the input, consider using
    /// [`Float::digamma_round_ref`] instead. If both of these things are true, consider using
    /// `(&Float).digamma()` instead.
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
    /// Panics if `prec` is zero, or if `rm` is `Exact` and the result is finite.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use std::cmp::Ordering::*;
    ///
    /// let (y, o) = Float::one_half_prec(100).digamma_prec_round_ref(5, Floor);
    /// assert_eq!(y.to_string(), "-2.00");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = Float::one_half_prec(100).digamma_prec_round_ref(5, Ceiling);
    /// assert_eq!(y.to_string(), "-1.94");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = Float::one_half_prec(100).digamma_prec_round_ref(5, Nearest);
    /// assert_eq!(y.to_string(), "-1.94");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = Float::one_half_prec(100).digamma_prec_round_ref(20, Floor);
    /// assert_eq!(y.to_string(), "-1.9635105");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = Float::one_half_prec(100).digamma_prec_round_ref(20, Ceiling);
    /// assert_eq!(y.to_string(), "-1.9635086");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = Float::one_half_prec(100).digamma_prec_round_ref(20, Nearest);
    /// assert_eq!(y.to_string(), "-1.9635105");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn digamma_prec_round_ref(&self, prec: u64, rm: RoundingMode) -> (Self, Ordering) {
        digamma_prec_round_helper(self, prec, rm)
    }

    /// Computes $\psi(x)$, the digamma function, of a [`Float`], rounding the result to the nearest
    /// value of the specified precision. The [`Float`] is taken by value. An [`Ordering`] is also
    /// returned, indicating whether the rounded value is less than, equal to, or greater than the
    /// exact value. Although `NaN`s are not comparable to any [`Float`], whenever this function
    /// returns a `NaN` it also returns `Equal`.
    ///
    /// $\psi(x) = \Gamma'(x)/\Gamma(x)$ is the derivative of $\ln |\Gamma(x)|$. It has poles at $0,
    /// -1, -2, \ldots$, and $\psi(x+1) = \psi(x)+1/x$. It has one positive zero, close to 1.46, and
    /// one zero between any two consecutive poles.
    ///
    /// If the value is equidistant from two [`Float`]s with the specified precision, the [`Float`]
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,p) = \psi(x)+\varepsilon.
    /// $$
    /// - If $\psi(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $\psi(x)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\psi(x)|\rfloor-p}$.
    ///
    /// If the output has a precision, it is `prec`.
    ///
    /// Special cases:
    /// - $f(\text{NaN},p)=\text{NaN}$
    /// - $f(\infty,p)=\infty$
    /// - $f(-\infty,p)=\text{NaN}$
    /// - $f(0.0,p)=-\infty$
    /// - $f(-0.0,p)=\infty$
    /// - $f(x,p)=\text{NaN}$ if $x$ is a negative integer
    ///
    /// Overflow:
    /// - If $f(x,p)\geq 2^{2^{30}-1}$, $\infty$ is returned instead.
    /// - If $f(x,p)\leq -2^{2^{30}-1}$, $-\infty$ is returned instead.
    ///
    /// Overflow only happens if $|x|$ is at most about $2^{-2^{30}+1}$. Underflow is only possible
    /// if $x$ is so close to a zero of $\psi$ that it has more than about $2^{30}$ bits; it is
    /// handled as in [`Float::mul_prec_round`].
    ///
    /// The result is correctly rounded. Finding it takes $\psi(x)$ not to be a rounding boundary,
    /// which is a number with at most `prec + 1` significant bits. Nothing suggests that this ever
    /// fails, but it has not been proven in general (it is not even known whether $\psi(1)$, the
    /// negative of Euler's constant, is irrational), and this function would not terminate if it
    /// did fail.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::digamma_prec_round`] instead. If you know that your target precision is the
    /// precision of the input, consider using [`Float::digamma`] instead.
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
    /// let (y, o) = Float::one_half_prec(100).digamma_prec(5);
    /// assert_eq!(y.to_string(), "-1.94");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = Float::one_half_prec(100).digamma_prec(20);
    /// assert_eq!(y.to_string(), "-1.9635105");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn digamma_prec(self, prec: u64) -> (Self, Ordering) {
        self.digamma_prec_round(prec, Nearest)
    }

    /// Computes $\psi(x)$, the digamma function, of a [`Float`], rounding the result to the nearest
    /// value of the specified precision. The [`Float`] is taken by reference. An [`Ordering`] is
    /// also returned, indicating whether the rounded value is less than, equal to, or greater than
    /// the exact value. Although `NaN`s are not comparable to any [`Float`], whenever this function
    /// returns a `NaN` it also returns `Equal`.
    ///
    /// $\psi(x) = \Gamma'(x)/\Gamma(x)$ is the derivative of $\ln |\Gamma(x)|$. It has poles at $0,
    /// -1, -2, \ldots$, and $\psi(x+1) = \psi(x)+1/x$. It has one positive zero, close to 1.46, and
    /// one zero between any two consecutive poles.
    ///
    /// If the value is equidistant from two [`Float`]s with the specified precision, the [`Float`]
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,p) = \psi(x)+\varepsilon.
    /// $$
    /// - If $\psi(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $\psi(x)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\psi(x)|\rfloor-p}$.
    ///
    /// If the output has a precision, it is `prec`.
    ///
    /// Special cases:
    /// - $f(\text{NaN},p)=\text{NaN}$
    /// - $f(\infty,p)=\infty$
    /// - $f(-\infty,p)=\text{NaN}$
    /// - $f(0.0,p)=-\infty$
    /// - $f(-0.0,p)=\infty$
    /// - $f(x,p)=\text{NaN}$ if $x$ is a negative integer
    ///
    /// Overflow:
    /// - If $f(x,p)\geq 2^{2^{30}-1}$, $\infty$ is returned instead.
    /// - If $f(x,p)\leq -2^{2^{30}-1}$, $-\infty$ is returned instead.
    ///
    /// Overflow only happens if $|x|$ is at most about $2^{-2^{30}+1}$. Underflow is only possible
    /// if $x$ is so close to a zero of $\psi$ that it has more than about $2^{30}$ bits; it is
    /// handled as in [`Float::mul_prec_round`].
    ///
    /// The result is correctly rounded. Finding it takes $\psi(x)$ not to be a rounding boundary,
    /// which is a number with at most `prec + 1` significant bits. Nothing suggests that this ever
    /// fails, but it has not been proven in general (it is not even known whether $\psi(1)$, the
    /// negative of Euler's constant, is irrational), and this function would not terminate if it
    /// did fail.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::digamma_prec_round_ref`] instead. If you know that your target precision is the
    /// precision of the input, consider using `(&Float).digamma()` instead.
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
    /// let (y, o) = Float::one_half_prec(100).digamma_prec_ref(5);
    /// assert_eq!(y.to_string(), "-1.94");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = Float::one_half_prec(100).digamma_prec_ref(20);
    /// assert_eq!(y.to_string(), "-1.9635105");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn digamma_prec_ref(&self, prec: u64) -> (Self, Ordering) {
        self.digamma_prec_round_ref(prec, Nearest)
    }

    /// Computes $\psi(x)$, the digamma function, of a [`Float`], rounding the result with the
    /// specified rounding mode. The [`Float`] is taken by value. An [`Ordering`] is also returned,
    /// indicating whether the rounded value is less than, equal to, or greater than the exact
    /// value. Although `NaN`s are not comparable to any [`Float`], whenever this function returns a
    /// `NaN` it also returns `Equal`.
    ///
    /// $\psi(x) = \Gamma'(x)/\Gamma(x)$ is the derivative of $\ln |\Gamma(x)|$. It has poles at $0,
    /// -1, -2, \ldots$, and $\psi(x+1) = \psi(x)+1/x$. It has one positive zero, close to 1.46, and
    /// one zero between any two consecutive poles.
    ///
    /// The precision of the output is the precision of the input. See [`RoundingMode`] for a
    /// description of the possible rounding modes.
    ///
    /// $$
    /// f(x,m) = \psi(x)+\varepsilon.
    /// $$
    /// - If $\psi(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $\psi(x)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |\psi(x)|\rfloor-p+1}$, where $p$ is the precision of the input.
    /// - If $\psi(x)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\psi(x)|\rfloor-p}$, where $p$ is the precision of the input.
    ///
    /// If the output has a precision, it is the precision of the input.
    ///
    /// Special cases:
    /// - $f(\text{NaN},m)=\text{NaN}$
    /// - $f(\infty,m)=\infty$
    /// - $f(-\infty,m)=\text{NaN}$
    /// - $f(0.0,m)=-\infty$
    /// - $f(-0.0,m)=\infty$
    /// - $f(x,m)=\text{NaN}$ if $x$ is a negative integer
    ///
    /// See the [`Float::digamma_prec_round`] documentation for information on overflow and
    /// underflow, and on termination.
    ///
    /// If you want to specify an output precision, consider using [`Float::digamma_prec_round`]
    /// instead. If you know you'll be using the `Nearest` rounding mode, consider using
    /// [`Float::digamma`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `self.significant_bits()`.
    ///
    /// # Panics
    /// Panics if `rm` is `Exact` and the result is finite.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use std::cmp::Ordering::*;
    ///
    /// let (y, o) = Float::one_half_prec(100).digamma_round(Floor);
    /// assert_eq!(y.to_string(), "-1.9635100260214234794409763329999");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = Float::one_half_prec(100).digamma_round(Ceiling);
    /// assert_eq!(y.to_string(), "-1.9635100260214234794409763329983");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = Float::one_half_prec(100).digamma_round(Nearest);
    /// assert_eq!(y.to_string(), "-1.9635100260214234794409763329983");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn digamma_round(self, rm: RoundingMode) -> (Self, Ordering) {
        let prec = self.significant_bits();
        self.digamma_prec_round(prec, rm)
    }

    /// Computes $\psi(x)$, the digamma function, of a [`Float`], rounding the result with the
    /// specified rounding mode. The [`Float`] is taken by reference. An [`Ordering`] is also
    /// returned, indicating whether the rounded value is less than, equal to, or greater than the
    /// exact value. Although `NaN`s are not comparable to any [`Float`], whenever this function
    /// returns a `NaN` it also returns `Equal`.
    ///
    /// $\psi(x) = \Gamma'(x)/\Gamma(x)$ is the derivative of $\ln |\Gamma(x)|$. It has poles at $0,
    /// -1, -2, \ldots$, and $\psi(x+1) = \psi(x)+1/x$. It has one positive zero, close to 1.46, and
    /// one zero between any two consecutive poles.
    ///
    /// The precision of the output is the precision of the input. See [`RoundingMode`] for a
    /// description of the possible rounding modes.
    ///
    /// $$
    /// f(x,m) = \psi(x)+\varepsilon.
    /// $$
    /// - If $\psi(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $\psi(x)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |\psi(x)|\rfloor-p+1}$, where $p$ is the precision of the input.
    /// - If $\psi(x)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\psi(x)|\rfloor-p}$, where $p$ is the precision of the input.
    ///
    /// If the output has a precision, it is the precision of the input.
    ///
    /// Special cases:
    /// - $f(\text{NaN},m)=\text{NaN}$
    /// - $f(\infty,m)=\infty$
    /// - $f(-\infty,m)=\text{NaN}$
    /// - $f(0.0,m)=-\infty$
    /// - $f(-0.0,m)=\infty$
    /// - $f(x,m)=\text{NaN}$ if $x$ is a negative integer
    ///
    /// See the [`Float::digamma_prec_round`] documentation for information on overflow and
    /// underflow, and on termination.
    ///
    /// If you want to specify an output precision, consider using [`Float::digamma_prec_round_ref`]
    /// instead. If you know you'll be using the `Nearest` rounding mode, consider using
    /// `(&Float).digamma()` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `self.significant_bits()`.
    ///
    /// # Panics
    /// Panics if `rm` is `Exact` and the result is finite.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use std::cmp::Ordering::*;
    ///
    /// let (y, o) = Float::one_half_prec(100).digamma_round_ref(Floor);
    /// assert_eq!(y.to_string(), "-1.9635100260214234794409763329999");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = Float::one_half_prec(100).digamma_round_ref(Ceiling);
    /// assert_eq!(y.to_string(), "-1.9635100260214234794409763329983");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = Float::one_half_prec(100).digamma_round_ref(Nearest);
    /// assert_eq!(y.to_string(), "-1.9635100260214234794409763329983");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn digamma_round_ref(&self, rm: RoundingMode) -> (Self, Ordering) {
        self.digamma_prec_round_ref(self.significant_bits(), rm)
    }

    /// Computes $\psi(x)$, the digamma function, of a [`Float`] in place, rounding the result to
    /// the specified precision and with the specified rounding mode. An [`Ordering`] is returned,
    /// indicating whether the rounded value is less than, equal to, or greater than the exact
    /// value. Although `NaN`s are not comparable to any [`Float`], whenever this function sets the
    /// [`Float`] to `NaN` it also returns `Equal`.
    ///
    /// $\psi(x) = \Gamma'(x)/\Gamma(x)$ is the derivative of $\ln |\Gamma(x)|$. It has poles at $0,
    /// -1, -2, \ldots$, and $\psi(x+1) = \psi(x)+1/x$. It has one positive zero, close to 1.46, and
    /// one zero between any two consecutive poles.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \psi(x)+\varepsilon.
    /// $$
    /// - If $\psi(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $\psi(x)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |\psi(x)|\rfloor-p+1}$.
    /// - If $\psi(x)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\psi(x)|\rfloor-p}$.
    ///
    /// If the output has a precision, it is `prec`.
    ///
    /// See the [`Float::digamma_prec_round`] documentation for information on special cases,
    /// overflow and underflow, and termination.
    ///
    /// If you know you'll be using `Nearest`, consider using [`Float::digamma_prec_assign`]
    /// instead. If you know that your target precision is the precision of the input, consider
    /// using [`Float::digamma_round_assign`] instead. If both of these things are true, consider
    /// using [`Float::digamma_assign`] instead.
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
    /// Panics if `prec` is zero, or if `rm` is `Exact` and the result is finite.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use std::cmp::Ordering::*;
    ///
    /// let mut x = Float::one_half_prec(100);
    /// assert_eq!(x.digamma_prec_round_assign(5, Floor), Less);
    /// assert_eq!(x.to_string(), "-2.00");
    ///
    /// let mut x = Float::one_half_prec(100);
    /// assert_eq!(x.digamma_prec_round_assign(5, Ceiling), Greater);
    /// assert_eq!(x.to_string(), "-1.94");
    ///
    /// let mut x = Float::one_half_prec(100);
    /// assert_eq!(x.digamma_prec_round_assign(5, Nearest), Greater);
    /// assert_eq!(x.to_string(), "-1.94");
    ///
    /// let mut x = Float::one_half_prec(100);
    /// assert_eq!(x.digamma_prec_round_assign(20, Floor), Less);
    /// assert_eq!(x.to_string(), "-1.9635105");
    ///
    /// let mut x = Float::one_half_prec(100);
    /// assert_eq!(x.digamma_prec_round_assign(20, Ceiling), Greater);
    /// assert_eq!(x.to_string(), "-1.9635086");
    ///
    /// let mut x = Float::one_half_prec(100);
    /// assert_eq!(x.digamma_prec_round_assign(20, Nearest), Less);
    /// assert_eq!(x.to_string(), "-1.9635105");
    /// ```
    #[inline]
    pub fn digamma_prec_round_assign(&mut self, prec: u64, rm: RoundingMode) -> Ordering {
        let (result, o) = core::mem::take(self).digamma_prec_round(prec, rm);
        *self = result;
        o
    }

    /// Computes $\psi(x)$, the digamma function, of a [`Float`] in place, rounding the result to
    /// the nearest value of the specified precision. An [`Ordering`] is returned, indicating
    /// whether the rounded value is less than, equal to, or greater than the exact value. Although
    /// `NaN`s are not comparable to any [`Float`], whenever this function sets the [`Float`] to
    /// `NaN` it also returns `Equal`.
    ///
    /// $\psi(x) = \Gamma'(x)/\Gamma(x)$ is the derivative of $\ln |\Gamma(x)|$. It has poles at $0,
    /// -1, -2, \ldots$, and $\psi(x+1) = \psi(x)+1/x$. It has one positive zero, close to 1.46, and
    /// one zero between any two consecutive poles.
    ///
    /// If the value is equidistant from two [`Float`]s with the specified precision, the [`Float`]
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets \psi(x)+\varepsilon.
    /// $$
    /// - If $\psi(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $\psi(x)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\psi(x)|\rfloor-p}$.
    ///
    /// If the output has a precision, it is `prec`.
    ///
    /// See the [`Float::digamma_prec_round`] documentation for information on special cases,
    /// overflow and underflow, and termination.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::digamma_prec_round_assign`] instead. If you know that your target precision is the
    /// precision of the input, consider using [`Float::digamma_assign`] instead.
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
    /// assert_eq!(x.digamma_prec_assign(5), Greater);
    /// assert_eq!(x.to_string(), "-1.94");
    ///
    /// let mut x = Float::one_half_prec(100);
    /// assert_eq!(x.digamma_prec_assign(20), Less);
    /// assert_eq!(x.to_string(), "-1.9635105");
    /// ```
    #[inline]
    pub fn digamma_prec_assign(&mut self, prec: u64) -> Ordering {
        self.digamma_prec_round_assign(prec, Nearest)
    }

    /// Computes $\psi(x)$, the digamma function, of a [`Float`] in place, rounding the result with
    /// the specified rounding mode. An [`Ordering`] is returned, indicating whether the rounded
    /// value is less than, equal to, or greater than the exact value. Although `NaN`s are not
    /// comparable to any [`Float`], whenever this function sets the [`Float`] to `NaN` it also
    /// returns `Equal`.
    ///
    /// $\psi(x) = \Gamma'(x)/\Gamma(x)$ is the derivative of $\ln |\Gamma(x)|$. It has poles at $0,
    /// -1, -2, \ldots$, and $\psi(x+1) = \psi(x)+1/x$. It has one positive zero, close to 1.46, and
    /// one zero between any two consecutive poles.
    ///
    /// The precision of the output is the precision of the input. See [`RoundingMode`] for a
    /// description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \psi(x)+\varepsilon.
    /// $$
    /// - If $\psi(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $\psi(x)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |\psi(x)|\rfloor-p+1}$, where $p$ is the precision of the input.
    /// - If $\psi(x)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\psi(x)|\rfloor-p}$, where $p$ is the precision of the input.
    ///
    /// If the output has a precision, it is the precision of the input.
    ///
    /// See the [`Float::digamma_prec_round`] documentation for information on special cases,
    /// overflow and underflow, and termination.
    ///
    /// If you want to specify an output precision, consider using
    /// [`Float::digamma_prec_round_assign`] instead. If you know you'll be using the `Nearest`
    /// rounding mode, consider using [`Float::digamma_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `self.significant_bits()`.
    ///
    /// # Panics
    /// Panics if `rm` is `Exact` and the result is finite.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use std::cmp::Ordering::*;
    ///
    /// let mut x = Float::one_half_prec(100);
    /// assert_eq!(x.digamma_round_assign(Floor), Less);
    /// assert_eq!(x.to_string(), "-1.9635100260214234794409763329999");
    ///
    /// let mut x = Float::one_half_prec(100);
    /// assert_eq!(x.digamma_round_assign(Ceiling), Greater);
    /// assert_eq!(x.to_string(), "-1.9635100260214234794409763329983");
    ///
    /// let mut x = Float::one_half_prec(100);
    /// assert_eq!(x.digamma_round_assign(Nearest), Greater);
    /// assert_eq!(x.to_string(), "-1.9635100260214234794409763329983");
    /// ```
    #[inline]
    pub fn digamma_round_assign(&mut self, rm: RoundingMode) -> Ordering {
        let prec = self.significant_bits();
        self.digamma_prec_round_assign(prec, rm)
    }

    /// Computes $\psi(x)$, the digamma function, of a [`Rational`], rounding the result to the
    /// specified precision and with the specified rounding mode and returning the result as a
    /// [`Float`]. The [`Rational`] is taken by value. An [`Ordering`] is also returned, indicating
    /// whether the rounded value is less than, equal to, or greater than the exact value. Although
    /// `NaN`s are not comparable to any [`Float`], whenever this function returns a `NaN` it also
    /// returns `Equal`.
    ///
    /// $\psi(x) = \Gamma'(x)/\Gamma(x)$ is the derivative of $\ln |\Gamma(x)|$. It has poles at $0,
    /// -1, -2, \ldots$, and $\psi(x+1) = \psi(x)+1/x$. It has one positive zero, close to 1.46, and
    /// one zero between any two consecutive poles.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p,m) = \psi(x)+\varepsilon.
    /// $$
    /// - If $\psi(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $\psi(x)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |\psi(x)|\rfloor-p+1}$.
    /// - If $\psi(x)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\psi(x)|\rfloor-p}$.
    ///
    /// If the output has a precision, it is `prec`.
    ///
    /// Special cases:
    /// - $f(0,p,m)=-\infty$
    /// - $f(x,p,m)=\text{NaN}$ if $x$ is a negative integer
    ///
    /// Overflow:
    /// - If $f(x,p,m)\geq 2^{2^{30}-1}$ and $m$ is `Ceiling`, `Up`, or `Nearest`, $\infty$ is
    ///   returned instead.
    /// - If $f(x,p,m)\geq 2^{2^{30}-1}$ and $m$ is `Floor` or `Down`, $(1-(1/2)^p)2^{2^{30}-1}$ is
    ///   returned instead.
    /// - If $f(x,p,m)\leq -2^{2^{30}-1}$ and $m$ is `Floor`, `Up`, or `Nearest`, $-\infty$ is
    ///   returned instead.
    /// - If $f(x,p,m)\leq -2^{2^{30}-1}$ and $m$ is `Ceiling` or `Down`, $-(1-(1/2)^p)2^{2^{30}-1}$
    ///   is returned instead.
    ///
    /// Overflow only happens if $|x|$ is at most about $2^{-2^{30}+1}$. Underflow is only possible
    /// if $x$ is so close to a zero of $\psi$ that it has more than about $2^{30}$ bits; it is
    /// handled as in [`Float::mul_prec_round`].
    ///
    /// The result is correctly rounded. Finding it takes $\psi(x)$ not to be a rounding boundary,
    /// which is a number with at most `prec + 1` significant bits. Nothing suggests that this ever
    /// fails, but it has not been proven in general (it is not even known whether $\psi(1)$, the
    /// negative of Euler's constant, is irrational), and this function would not terminate if it
    /// did fail.
    ///
    /// If you know you'll be using `Nearest`, consider using [`Float::digamma_rational_prec`]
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
    /// Panics if `prec` is zero, or if `rm` is `Exact` and the result is finite.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let (y, o) = Float::digamma_rational_prec_round(Rational::from_unsigneds(1u8, 3), 5, Floor);
    /// assert_eq!(y.to_string(), "-3.25");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) =
    ///     Float::digamma_rational_prec_round(Rational::from_unsigneds(1u8, 3), 5, Ceiling);
    /// assert_eq!(y.to_string(), "-3.12");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) =
    ///     Float::digamma_rational_prec_round(Rational::from_unsigneds(1u8, 3), 5, Nearest);
    /// assert_eq!(y.to_string(), "-3.12");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) =
    ///     Float::digamma_rational_prec_round(Rational::from_unsigneds(1u8, 3), 20, Floor);
    /// assert_eq!(y.to_string(), "-3.1320343");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) =
    ///     Float::digamma_rational_prec_round(Rational::from_unsigneds(1u8, 3), 20, Ceiling);
    /// assert_eq!(y.to_string(), "-3.1320305");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) =
    ///     Float::digamma_rational_prec_round(Rational::from_unsigneds(1u8, 3), 20, Nearest);
    /// assert_eq!(y.to_string(), "-3.1320343");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn digamma_rational_prec_round(
        x: Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        digamma_rational_prec_round_helper(&x, prec, rm)
    }

    /// Computes $\psi(x)$, the digamma function, of a [`Rational`], rounding the result to the
    /// specified precision and with the specified rounding mode and returning the result as a
    /// [`Float`]. The [`Rational`] is taken by reference. An [`Ordering`] is also returned,
    /// indicating whether the rounded value is less than, equal to, or greater than the exact
    /// value. Although `NaN`s are not comparable to any [`Float`], whenever this function returns a
    /// `NaN` it also returns `Equal`.
    ///
    /// $\psi(x) = \Gamma'(x)/\Gamma(x)$ is the derivative of $\ln |\Gamma(x)|$. It has poles at $0,
    /// -1, -2, \ldots$, and $\psi(x+1) = \psi(x)+1/x$. It has one positive zero, close to 1.46, and
    /// one zero between any two consecutive poles.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p,m) = \psi(x)+\varepsilon.
    /// $$
    /// - If $\psi(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $\psi(x)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |\psi(x)|\rfloor-p+1}$.
    /// - If $\psi(x)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\psi(x)|\rfloor-p}$.
    ///
    /// If the output has a precision, it is `prec`.
    ///
    /// Special cases:
    /// - $f(0,p,m)=-\infty$
    /// - $f(x,p,m)=\text{NaN}$ if $x$ is a negative integer
    ///
    /// Overflow:
    /// - If $f(x,p,m)\geq 2^{2^{30}-1}$ and $m$ is `Ceiling`, `Up`, or `Nearest`, $\infty$ is
    ///   returned instead.
    /// - If $f(x,p,m)\geq 2^{2^{30}-1}$ and $m$ is `Floor` or `Down`, $(1-(1/2)^p)2^{2^{30}-1}$ is
    ///   returned instead.
    /// - If $f(x,p,m)\leq -2^{2^{30}-1}$ and $m$ is `Floor`, `Up`, or `Nearest`, $-\infty$ is
    ///   returned instead.
    /// - If $f(x,p,m)\leq -2^{2^{30}-1}$ and $m$ is `Ceiling` or `Down`, $-(1-(1/2)^p)2^{2^{30}-1}$
    ///   is returned instead.
    ///
    /// Overflow only happens if $|x|$ is at most about $2^{-2^{30}+1}$. Underflow is only possible
    /// if $x$ is so close to a zero of $\psi$ that it has more than about $2^{30}$ bits; it is
    /// handled as in [`Float::mul_prec_round`].
    ///
    /// The result is correctly rounded. Finding it takes $\psi(x)$ not to be a rounding boundary,
    /// which is a number with at most `prec + 1` significant bits. Nothing suggests that this ever
    /// fails, but it has not been proven in general (it is not even known whether $\psi(1)$, the
    /// negative of Euler's constant, is irrational), and this function would not terminate if it
    /// did fail.
    ///
    /// If you know you'll be using `Nearest`, consider using [`Float::digamma_rational_prec_ref`]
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
    /// Panics if `prec` is zero, or if `rm` is `Exact` and the result is finite.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let (y, o) =
    ///     Float::digamma_rational_prec_round_ref(&Rational::from_unsigneds(1u8, 3), 5, Floor);
    /// assert_eq!(y.to_string(), "-3.25");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) =
    ///     Float::digamma_rational_prec_round_ref(&Rational::from_unsigneds(1u8, 3), 5, Ceiling);
    /// assert_eq!(y.to_string(), "-3.12");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) =
    ///     Float::digamma_rational_prec_round_ref(&Rational::from_unsigneds(1u8, 3), 5, Nearest);
    /// assert_eq!(y.to_string(), "-3.12");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) =
    ///     Float::digamma_rational_prec_round_ref(&Rational::from_unsigneds(1u8, 3), 20, Floor);
    /// assert_eq!(y.to_string(), "-3.1320343");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) =
    ///     Float::digamma_rational_prec_round_ref(&Rational::from_unsigneds(1u8, 3), 20, Ceiling);
    /// assert_eq!(y.to_string(), "-3.1320305");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) =
    ///     Float::digamma_rational_prec_round_ref(&Rational::from_unsigneds(1u8, 3), 20, Nearest);
    /// assert_eq!(y.to_string(), "-3.1320343");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn digamma_rational_prec_round_ref(
        x: &Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        digamma_rational_prec_round_helper(x, prec, rm)
    }

    /// Computes $\psi(x)$, the digamma function, of a [`Rational`], rounding the result to the
    /// nearest value of the specified precision and returning the result as a [`Float`]. The
    /// [`Rational`] is taken by value. An [`Ordering`] is also returned, indicating whether the
    /// rounded value is less than, equal to, or greater than the exact value. Although `NaN`s are
    /// not comparable to any [`Float`], whenever this function returns a `NaN` it also returns
    /// `Equal`.
    ///
    /// $\psi(x) = \Gamma'(x)/\Gamma(x)$ is the derivative of $\ln |\Gamma(x)|$. It has poles at $0,
    /// -1, -2, \ldots$, and $\psi(x+1) = \psi(x)+1/x$. It has one positive zero, close to 1.46, and
    /// one zero between any two consecutive poles.
    ///
    /// If the value is equidistant from two [`Float`]s with the specified precision, the [`Float`]
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,p) = \psi(x)+\varepsilon.
    /// $$
    /// - If $\psi(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $\psi(x)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\psi(x)|\rfloor-p}$.
    ///
    /// If the output has a precision, it is `prec`.
    ///
    /// Special cases:
    /// - $f(0,p)=-\infty$
    /// - $f(x,p)=\text{NaN}$ if $x$ is a negative integer
    ///
    /// Overflow:
    /// - If $f(x,p)\geq 2^{2^{30}-1}$, $\infty$ is returned instead.
    /// - If $f(x,p)\leq -2^{2^{30}-1}$, $-\infty$ is returned instead.
    ///
    /// Overflow only happens if $|x|$ is at most about $2^{-2^{30}+1}$. Underflow is only possible
    /// if $x$ is so close to a zero of $\psi$ that it has more than about $2^{30}$ bits; it is
    /// handled as in [`Float::mul_prec_round`].
    ///
    /// The result is correctly rounded. Finding it takes $\psi(x)$ not to be a rounding boundary,
    /// which is a number with at most `prec + 1` significant bits. Nothing suggests that this ever
    /// fails, but it has not been proven in general (it is not even known whether $\psi(1)$, the
    /// negative of Euler's constant, is irrational), and this function would not terminate if it
    /// did fail.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::digamma_rational_prec_round`] instead.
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
    /// let (y, o) = Float::digamma_rational_prec(Rational::from_unsigneds(1u8, 3), 5);
    /// assert_eq!(y.to_string(), "-3.12");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = Float::digamma_rational_prec(Rational::from_unsigneds(1u8, 3), 20);
    /// assert_eq!(y.to_string(), "-3.1320343");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn digamma_rational_prec(x: Rational, prec: u64) -> (Self, Ordering) {
        Self::digamma_rational_prec_round(x, prec, Nearest)
    }

    /// Computes $\psi(x)$, the digamma function, of a [`Rational`], rounding the result to the
    /// nearest value of the specified precision and returning the result as a [`Float`]. The
    /// [`Rational`] is taken by reference. An [`Ordering`] is also returned, indicating whether the
    /// rounded value is less than, equal to, or greater than the exact value. Although `NaN`s are
    /// not comparable to any [`Float`], whenever this function returns a `NaN` it also returns
    /// `Equal`.
    ///
    /// $\psi(x) = \Gamma'(x)/\Gamma(x)$ is the derivative of $\ln |\Gamma(x)|$. It has poles at $0,
    /// -1, -2, \ldots$, and $\psi(x+1) = \psi(x)+1/x$. It has one positive zero, close to 1.46, and
    /// one zero between any two consecutive poles.
    ///
    /// If the value is equidistant from two [`Float`]s with the specified precision, the [`Float`]
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,p) = \psi(x)+\varepsilon.
    /// $$
    /// - If $\psi(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $\psi(x)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\psi(x)|\rfloor-p}$.
    ///
    /// If the output has a precision, it is `prec`.
    ///
    /// Special cases:
    /// - $f(0,p)=-\infty$
    /// - $f(x,p)=\text{NaN}$ if $x$ is a negative integer
    ///
    /// Overflow:
    /// - If $f(x,p)\geq 2^{2^{30}-1}$, $\infty$ is returned instead.
    /// - If $f(x,p)\leq -2^{2^{30}-1}$, $-\infty$ is returned instead.
    ///
    /// Overflow only happens if $|x|$ is at most about $2^{-2^{30}+1}$. Underflow is only possible
    /// if $x$ is so close to a zero of $\psi$ that it has more than about $2^{30}$ bits; it is
    /// handled as in [`Float::mul_prec_round`].
    ///
    /// The result is correctly rounded. Finding it takes $\psi(x)$ not to be a rounding boundary,
    /// which is a number with at most `prec + 1` significant bits. Nothing suggests that this ever
    /// fails, but it has not been proven in general (it is not even known whether $\psi(1)$, the
    /// negative of Euler's constant, is irrational), and this function would not terminate if it
    /// did fail.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::digamma_rational_prec_round_ref`] instead.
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
    /// let (y, o) = Float::digamma_rational_prec_ref(&Rational::from_unsigneds(1u8, 3), 5);
    /// assert_eq!(y.to_string(), "-3.12");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = Float::digamma_rational_prec_ref(&Rational::from_unsigneds(1u8, 3), 20);
    /// assert_eq!(y.to_string(), "-3.1320343");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn digamma_rational_prec_ref(x: &Rational, prec: u64) -> (Self, Ordering) {
        Self::digamma_rational_prec_round_ref(x, prec, Nearest)
    }
}

impl Digamma for Float {
    type Output = Self;

    /// Computes $\psi(x)$, the digamma function, of a [`Float`], taking it by value.
    ///
    /// $\psi(x) = \Gamma'(x)/\Gamma(x)$ is the derivative of $\ln |\Gamma(x)|$. It has poles at $0,
    /// -1, -2, \ldots$, and $\psi(x+1) = \psi(x)+1/x$. It has one positive zero, close to 1.46, and
    /// one zero between any two consecutive poles.
    ///
    /// If the output has a precision, it is the precision of the input. If the value is equidistant
    /// from two [`Float`]s with the specified precision, the [`Float`] with fewer 1s in its binary
    /// expansion is chosen. See [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x) = \psi(x)+\varepsilon.
    /// $$
    /// - If $\psi(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $\psi(x)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\psi(x)|\rfloor-p}$, where $p$ is the precision of the input.
    ///
    /// Special cases:
    /// - $f(\text{NaN})=\text{NaN}$
    /// - $f(\infty)=\infty$
    /// - $f(-\infty)=\text{NaN}$
    /// - $f(0.0)=-\infty$
    /// - $f(-0.0)=\infty$
    /// - $f(x)=\text{NaN}$ if $x$ is a negative integer
    ///
    /// See the [`Float::digamma_prec_round`] documentation for information on overflow and
    /// underflow, and on termination.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::digamma_round`] instead. If you want to specify the output precision, consider
    /// using [`Float::digamma_prec`]. If you want both of these things, consider using
    /// [`Float::digamma_prec_round`].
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
    /// use malachite_base::num::basic::traits::{
    ///     Infinity, NaN, NegativeInfinity, NegativeOne, Zero,
    /// };
    /// use malachite_base::num::gamma::traits::Digamma;
    /// use malachite_float::Float;
    ///
    /// assert!(Float::NAN.digamma().is_nan());
    /// assert_eq!(Float::INFINITY.digamma(), Float::INFINITY);
    /// assert_eq!(Float::ZERO.digamma(), Float::NEGATIVE_INFINITY);
    /// assert!(Float::NEGATIVE_ONE.digamma().is_nan());
    /// assert_eq!(
    ///     Float::one_half_prec(100).digamma().to_string(),
    ///     "-1.9635100260214234794409763329983"
    /// );
    /// ```
    #[inline]
    fn digamma(self) -> Self {
        let prec = self.significant_bits();
        self.digamma_prec(prec).0
    }
}

impl Digamma for &Float {
    type Output = Float;

    /// Computes $\psi(x)$, the digamma function, of a [`Float`], taking it by reference.
    ///
    /// $\psi(x) = \Gamma'(x)/\Gamma(x)$ is the derivative of $\ln |\Gamma(x)|$. It has poles at $0,
    /// -1, -2, \ldots$, and $\psi(x+1) = \psi(x)+1/x$. It has one positive zero, close to 1.46, and
    /// one zero between any two consecutive poles.
    ///
    /// If the output has a precision, it is the precision of the input. If the value is equidistant
    /// from two [`Float`]s with the specified precision, the [`Float`] with fewer 1s in its binary
    /// expansion is chosen. See [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x) = \psi(x)+\varepsilon.
    /// $$
    /// - If $\psi(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $\psi(x)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\psi(x)|\rfloor-p}$, where $p$ is the precision of the input.
    ///
    /// Special cases:
    /// - $f(\text{NaN})=\text{NaN}$
    /// - $f(\infty)=\infty$
    /// - $f(-\infty)=\text{NaN}$
    /// - $f(0.0)=-\infty$
    /// - $f(-0.0)=\infty$
    /// - $f(x)=\text{NaN}$ if $x$ is a negative integer
    ///
    /// See the [`Float::digamma_prec_round`] documentation for information on overflow and
    /// underflow, and on termination.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::digamma_round_ref`] instead. If you want to specify the output precision, consider
    /// using [`Float::digamma_prec_ref`]. If you want both of these things, consider using
    /// [`Float::digamma_prec_round_ref`].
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
    /// use malachite_base::num::basic::traits::{
    ///     Infinity, NaN, NegativeInfinity, NegativeOne, Zero,
    /// };
    /// use malachite_base::num::gamma::traits::Digamma;
    /// use malachite_float::Float;
    ///
    /// assert!((&Float::NAN).digamma().is_nan());
    /// assert_eq!((&Float::INFINITY).digamma(), Float::INFINITY);
    /// assert_eq!((&Float::ZERO).digamma(), Float::NEGATIVE_INFINITY);
    /// assert!((&Float::NEGATIVE_ONE).digamma().is_nan());
    /// assert_eq!(
    ///     (&Float::one_half_prec(100)).digamma().to_string(),
    ///     "-1.9635100260214234794409763329983"
    /// );
    /// ```
    #[inline]
    fn digamma(self) -> Float {
        self.digamma_prec_ref(self.significant_bits()).0
    }
}

impl DigammaAssign for Float {
    /// Computes $\psi(x)$, the digamma function, of a [`Float`] in place.
    ///
    /// $\psi(x) = \Gamma'(x)/\Gamma(x)$ is the derivative of $\ln |\Gamma(x)|$. It has poles at $0,
    /// -1, -2, \ldots$, and $\psi(x+1) = \psi(x)+1/x$. It has one positive zero, close to 1.46, and
    /// one zero between any two consecutive poles.
    ///
    /// If the output has a precision, it is the precision of the input. If the value is equidistant
    /// from two [`Float`]s with the specified precision, the [`Float`] with fewer 1s in its binary
    /// expansion is chosen. See [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets \psi(x)+\varepsilon.
    /// $$
    /// - If $\psi(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $\psi(x)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\psi(x)|\rfloor-p}$, where $p$ is the precision of the input.
    ///
    /// See the [`Float::digamma_prec_round`] documentation for information on special cases,
    /// overflow and underflow, and termination.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::digamma_round_assign`] instead. If you want to specify the output precision,
    /// consider using [`Float::digamma_prec_assign`]. If you want both of these things, consider
    /// using [`Float::digamma_prec_round_assign`].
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
    /// use malachite_base::num::basic::traits::{
    ///     Infinity, NaN, NegativeInfinity, NegativeOne, Zero,
    /// };
    /// use malachite_base::num::gamma::traits::DigammaAssign;
    /// use malachite_float::Float;
    ///
    /// let mut x = Float::NAN;
    /// x.digamma_assign();
    /// assert!(x.is_nan());
    ///
    /// let mut x = Float::INFINITY;
    /// x.digamma_assign();
    /// assert_eq!(x, Float::INFINITY);
    ///
    /// let mut x = Float::ZERO;
    /// x.digamma_assign();
    /// assert_eq!(x, Float::NEGATIVE_INFINITY);
    ///
    /// let mut x = Float::NEGATIVE_ONE;
    /// x.digamma_assign();
    /// assert!(x.is_nan());
    ///
    /// let mut x = Float::one_half_prec(100);
    /// x.digamma_assign();
    /// assert_eq!(x.to_string(), "-1.9635100260214234794409763329983");
    /// ```
    #[inline]
    fn digamma_assign(&mut self) {
        let prec = self.significant_bits();
        self.digamma_prec_assign(prec);
    }
}

/// Computes $\psi(x)$, the digamma function, of a primitive float.
///
/// $\psi(x) = \Gamma'(x)/\Gamma(x)$ is the derivative of $\ln |\Gamma(x)|$. It has poles at $0, -1,
/// -2, \ldots$, and $\psi(x+1) = \psi(x)+1/x$. It has one positive zero, close to 1.46, and one
/// zero between any two consecutive poles.
///
/// $$
/// f(x) = \psi(x)+\varepsilon.
/// $$
/// - If $\psi(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
/// - If $\psi(x)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
///   |\psi(x)|\rfloor-p}$, where $p$ is the precision of the output (typically 24 if `T` is a
///   [`f32`] and 53 if `T` is a [`f64`], but less if the output is subnormal).
///
/// Special cases:
/// - $f(\text{NaN})=\text{NaN}$
/// - $f(\infty)=\infty$
/// - $f(-\infty)=\text{NaN}$
/// - $f(0.0)=-\infty$
/// - $f(-0.0)=\infty$
/// - $f(x)=\text{NaN}$ if $x$ is a negative integer
///
/// The result is $\pm\infty$ if $x$ is so close to zero that $1/x$ is too large for `T`.
///
/// See the [`Float::digamma_prec_round`] documentation for information on termination.
///
/// # Worst-case complexity
/// Constant time and additional memory.
///
/// # Examples
/// ```
/// use malachite_base::num::basic::traits::{Infinity, NaN, NegativeInfinity};
/// use malachite_base::num::float::NiceFloat;
/// use malachite_float::float::gamma::digamma::primitive_float_digamma;
///
/// assert!(primitive_float_digamma(f32::NAN).is_nan());
/// assert_eq!(
///     NiceFloat(primitive_float_digamma(f32::INFINITY)),
///     NiceFloat(f32::INFINITY)
/// );
/// assert_eq!(
///     NiceFloat(primitive_float_digamma(0.0f32)),
///     NiceFloat(f32::NEGATIVE_INFINITY)
/// );
/// assert_eq!(
///     NiceFloat(primitive_float_digamma(-0.0f32)),
///     NiceFloat(f32::INFINITY)
/// );
/// assert_eq!(
///     NiceFloat(primitive_float_digamma(0.5f32)),
///     NiceFloat(-1.96351)
/// );
/// assert_eq!(
///     NiceFloat(primitive_float_digamma(5.0f32)),
///     NiceFloat(1.5061177)
/// );
/// assert!(primitive_float_digamma(-1.0f32).is_nan());
/// assert_eq!(
///     NiceFloat(primitive_float_digamma(-0.5f32)),
///     NiceFloat(0.036489975)
/// );
/// ```
#[inline]
#[allow(clippy::type_repetition_in_bounds)]
pub fn primitive_float_digamma<T: PrimitiveFloat>(x: T) -> T
where
    Float: From<T> + PartialOrd<T>,
    for<'a> T: ExactFrom<&'a Float> + RoundingFrom<&'a Float>,
{
    emulate_float_to_float_fn(Float::digamma_prec, x)
}

/// Computes $\psi(x)$, the digamma function, of a [`Rational`], returning the result as a primitive
/// float.
///
/// $\psi(x) = \Gamma'(x)/\Gamma(x)$ is the derivative of $\ln |\Gamma(x)|$. It has poles at $0, -1,
/// -2, \ldots$, and $\psi(x+1) = \psi(x)+1/x$. It has one positive zero, close to 1.46, and one
/// zero between any two consecutive poles.
///
/// $$
/// f(x) = \psi(x)+\varepsilon.
/// $$
/// - If $\psi(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
/// - If $\psi(x)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
///   |\psi(x)|\rfloor-p}$, where $p$ is the precision of the output (typically 24 if `T` is a
///   [`f32`] and 53 if `T` is a [`f64`], but less if the output is subnormal).
///
/// Special cases:
/// - $f(0)=-\infty$
/// - $f(x)=\text{NaN}$ if $x$ is a negative integer
///
/// The result is $\pm\infty$ if $x$ is so close to zero that $1/x$ is too large for `T`.
///
/// See the [`Float::digamma_rational_prec_round`] documentation for information on termination.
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
/// use malachite_base::num::basic::traits::{NegativeInfinity, NegativeOne, Zero};
/// use malachite_base::num::float::NiceFloat;
/// use malachite_float::float::gamma::digamma::primitive_float_digamma_rational;
/// use malachite_q::Rational;
///
/// assert_eq!(
///     NiceFloat(primitive_float_digamma_rational::<f64>(&Rational::ZERO)),
///     NiceFloat(f64::NEGATIVE_INFINITY)
/// );
/// assert_eq!(
///     NiceFloat(primitive_float_digamma_rational::<f64>(
///         &Rational::from_unsigneds(1u8, 3)
///     )),
///     NiceFloat(-3.1320337800208065)
/// );
/// assert!(primitive_float_digamma_rational::<f64>(&Rational::NEGATIVE_ONE).is_nan());
/// assert_eq!(
///     NiceFloat(primitive_float_digamma_rational::<f64>(&Rational::from(5))),
///     NiceFloat(1.5061176684318005)
/// );
/// ```
#[inline]
#[allow(clippy::type_repetition_in_bounds)]
pub fn primitive_float_digamma_rational<T: PrimitiveFloat>(x: &Rational) -> T
where
    Float: PartialOrd<T>,
    for<'a> T: ExactFrom<&'a Float> + RoundingFrom<&'a Float>,
{
    emulate_rational_to_float_fn(Float::digamma_rational_prec_ref, x)
}
