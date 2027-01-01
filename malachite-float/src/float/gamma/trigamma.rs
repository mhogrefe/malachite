// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::float::gamma::polygamma::{
    polygamma_prec_round_helper, polygamma_rational_prec_round_helper,
};
use crate::{Float, emulate_float_to_float_fn, emulate_rational_to_float_fn};
use core::cmp::Ordering;
use malachite_base::num::basic::floats::PrimitiveFloat;
use malachite_base::num::basic::traits::One;
use malachite_base::num::conversion::traits::{ExactFrom, RoundingFrom};
use malachite_base::num::gamma::traits::{Trigamma, TrigammaAssign};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::natural::Natural;
use malachite_q::Rational;

// The trigamma function is the polygamma function psi_1.
//
// This is equivalent to `trigammaPrecRound` from `AzFloat/Special.lean`, Azurite, except that it
// has no fuel.
#[inline]
fn trigamma_prec_round_helper(x: &Float, prec: u64, rm: RoundingMode) -> (Float, Ordering) {
    polygamma_prec_round_helper(x, &Natural::ONE, prec, rm)
}

// This is equivalent to `trigammaRatPrecRound` from `AzFloat/Special.lean`, Azurite, except that it
// has no fuel.
#[inline]
fn trigamma_rational_prec_round_helper(
    q: &Rational,
    prec: u64,
    rm: RoundingMode,
) -> (Float, Ordering) {
    polygamma_rational_prec_round_helper(q, &Natural::ONE, prec, rm)
}

impl Float {
    /// Computes $\psi'(x)$, the trigamma function, of a [`Float`], rounding the result to the
    /// specified precision and with the specified rounding mode. The [`Float`] is taken by value.
    /// An [`Ordering`] is also returned, indicating whether the rounded value is less than, equal
    /// to, or greater than the exact value. Although `NaN`s are not comparable to any [`Float`],
    /// whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// $\psi'(x)$ is the derivative of the digamma function $\psi(x) = \Gamma'(x)/\Gamma(x)$, and
    /// the second derivative of $\ln |\Gamma(x)|$. It is the sum of $1/(x+j)^2$ for all nonnegative
    /// integers $j$, so it is positive. It has poles at $0, -1, -2, \ldots$, and it goes to
    /// $\infty$ on both sides of them. $\psi'(x+1) = \psi'(x)-1/x^2$.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p,m) = \psi'(x)+\varepsilon.
    /// $$
    /// - If $\psi'(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be
    ///   0.
    /// - If $\psi'(x)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |\psi'(x)|\rfloor-p+1}$.
    /// - If $\psi'(x)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\psi'(x)|\rfloor-p}$.
    ///
    /// If the output has a precision, it is `prec`.
    ///
    /// Special cases:
    /// - $f(\text{NaN},p,m)=\text{NaN}$
    /// - $f(\infty,p,m)=0.0$
    /// - $f(-\infty,p,m)=\text{NaN}$
    /// - $f(\pm0.0,p,m)=\infty$
    /// - $f(x,p,m)=\infty$ if $x$ is a negative integer
    ///
    /// Overflow:
    /// - If $f(x,p,m)\geq 2^{2^{30}-1}$ and $m$ is `Ceiling`, `Up`, or `Nearest`, $\infty$ is
    ///   returned instead.
    /// - If $f(x,p,m)\geq 2^{2^{30}-1}$ and $m$ is `Floor` or `Down`, $(1-(1/2)^p)2^{2^{30}-1}$ is
    ///   returned instead.
    ///
    /// Overflow only happens if $|x|$ is at most about $2^{-2^{29}}$, or if $x$ is so close to a
    /// negative integer that it has more than about $2^{29}$ bits. This function never underflows.
    ///
    /// The result is correctly rounded. Finding it takes $\psi'(x)$ not to be a rounding boundary,
    /// which is a number with at most `prec + 1` significant bits. Nothing suggests that this ever
    /// fails, but it has only been proven for some $x$, such as the positive integers and the
    /// half-integers, where $\psi'(x)$ is a rational number plus a rational multiple of $\pi^2$.
    /// This function would not terminate if it did fail.
    ///
    /// If you know you'll be using `Nearest`, consider using [`Float::trigamma_prec`] instead. If
    /// you know that your target precision is the precision of the input, consider using
    /// [`Float::trigamma_round`] instead. If both of these things are true, consider using
    /// [`Float::trigamma`] instead.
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
    /// let (y, o) = Float::one_half_prec(100).trigamma_prec_round(5, Floor);
    /// assert_eq!(y.to_string(), "4.75");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = Float::one_half_prec(100).trigamma_prec_round(5, Ceiling);
    /// assert_eq!(y.to_string(), "5.00");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = Float::one_half_prec(100).trigamma_prec_round(5, Nearest);
    /// assert_eq!(y.to_string(), "5.00");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = Float::one_half_prec(100).trigamma_prec_round(20, Floor);
    /// assert_eq!(y.to_string(), "4.9347992");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = Float::one_half_prec(100).trigamma_prec_round(20, Ceiling);
    /// assert_eq!(y.to_string(), "4.9348068");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = Float::one_half_prec(100).trigamma_prec_round(20, Nearest);
    /// assert_eq!(y.to_string(), "4.9347992");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn trigamma_prec_round(self, prec: u64, rm: RoundingMode) -> (Self, Ordering) {
        trigamma_prec_round_helper(&self, prec, rm)
    }

    /// Computes $\psi'(x)$, the trigamma function, of a [`Float`], rounding the result to the
    /// specified precision and with the specified rounding mode. The [`Float`] is taken by
    /// reference. An [`Ordering`] is also returned, indicating whether the rounded value is less
    /// than, equal to, or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`Float`], whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// $\psi'(x)$ is the derivative of the digamma function $\psi(x) = \Gamma'(x)/\Gamma(x)$, and
    /// the second derivative of $\ln |\Gamma(x)|$. It is the sum of $1/(x+j)^2$ for all nonnegative
    /// integers $j$, so it is positive. It has poles at $0, -1, -2, \ldots$, and it goes to
    /// $\infty$ on both sides of them. $\psi'(x+1) = \psi'(x)-1/x^2$.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p,m) = \psi'(x)+\varepsilon.
    /// $$
    /// - If $\psi'(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be
    ///   0.
    /// - If $\psi'(x)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |\psi'(x)|\rfloor-p+1}$.
    /// - If $\psi'(x)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\psi'(x)|\rfloor-p}$.
    ///
    /// If the output has a precision, it is `prec`.
    ///
    /// Special cases:
    /// - $f(\text{NaN},p,m)=\text{NaN}$
    /// - $f(\infty,p,m)=0.0$
    /// - $f(-\infty,p,m)=\text{NaN}$
    /// - $f(\pm0.0,p,m)=\infty$
    /// - $f(x,p,m)=\infty$ if $x$ is a negative integer
    ///
    /// Overflow:
    /// - If $f(x,p,m)\geq 2^{2^{30}-1}$ and $m$ is `Ceiling`, `Up`, or `Nearest`, $\infty$ is
    ///   returned instead.
    /// - If $f(x,p,m)\geq 2^{2^{30}-1}$ and $m$ is `Floor` or `Down`, $(1-(1/2)^p)2^{2^{30}-1}$ is
    ///   returned instead.
    ///
    /// Overflow only happens if $|x|$ is at most about $2^{-2^{29}}$, or if $x$ is so close to a
    /// negative integer that it has more than about $2^{29}$ bits. This function never underflows.
    ///
    /// The result is correctly rounded. Finding it takes $\psi'(x)$ not to be a rounding boundary,
    /// which is a number with at most `prec + 1` significant bits. Nothing suggests that this ever
    /// fails, but it has only been proven for some $x$, such as the positive integers and the
    /// half-integers, where $\psi'(x)$ is a rational number plus a rational multiple of $\pi^2$.
    /// This function would not terminate if it did fail.
    ///
    /// If you know you'll be using `Nearest`, consider using [`Float::trigamma_prec_ref`] instead.
    /// If you know that your target precision is the precision of the input, consider using
    /// [`Float::trigamma_round_ref`] instead. If both of these things are true, consider using
    /// `(&Float).trigamma()` instead.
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
    /// let (y, o) = Float::one_half_prec(100).trigamma_prec_round_ref(5, Floor);
    /// assert_eq!(y.to_string(), "4.75");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = Float::one_half_prec(100).trigamma_prec_round_ref(5, Ceiling);
    /// assert_eq!(y.to_string(), "5.00");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = Float::one_half_prec(100).trigamma_prec_round_ref(5, Nearest);
    /// assert_eq!(y.to_string(), "5.00");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = Float::one_half_prec(100).trigamma_prec_round_ref(20, Floor);
    /// assert_eq!(y.to_string(), "4.9347992");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = Float::one_half_prec(100).trigamma_prec_round_ref(20, Ceiling);
    /// assert_eq!(y.to_string(), "4.9348068");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = Float::one_half_prec(100).trigamma_prec_round_ref(20, Nearest);
    /// assert_eq!(y.to_string(), "4.9347992");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn trigamma_prec_round_ref(&self, prec: u64, rm: RoundingMode) -> (Self, Ordering) {
        trigamma_prec_round_helper(self, prec, rm)
    }

    /// Computes $\psi'(x)$, the trigamma function, of a [`Float`], rounding the result to the
    /// nearest value of the specified precision. The [`Float`] is taken by value. An [`Ordering`]
    /// is also returned, indicating whether the rounded value is less than, equal to, or greater
    /// than the exact value. Although `NaN`s are not comparable to any [`Float`], whenever this
    /// function returns a `NaN` it also returns `Equal`.
    ///
    /// $\psi'(x)$ is the derivative of the digamma function $\psi(x) = \Gamma'(x)/\Gamma(x)$, and
    /// the second derivative of $\ln |\Gamma(x)|$. It is the sum of $1/(x+j)^2$ for all nonnegative
    /// integers $j$, so it is positive. It has poles at $0, -1, -2, \ldots$, and it goes to
    /// $\infty$ on both sides of them. $\psi'(x+1) = \psi'(x)-1/x^2$.
    ///
    /// If the value is equidistant from two [`Float`]s with the specified precision, the [`Float`]
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,p) = \psi'(x)+\varepsilon.
    /// $$
    /// - If $\psi'(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be
    ///   0.
    /// - If $\psi'(x)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\psi'(x)|\rfloor-p}$.
    ///
    /// If the output has a precision, it is `prec`.
    ///
    /// Special cases:
    /// - $f(\text{NaN},p)=\text{NaN}$
    /// - $f(\infty,p)=0.0$
    /// - $f(-\infty,p)=\text{NaN}$
    /// - $f(\pm0.0,p)=\infty$
    /// - $f(x,p)=\infty$ if $x$ is a negative integer
    ///
    /// Overflow:
    /// - If $f(x,p)\geq 2^{2^{30}-1}$, $\infty$ is returned instead.
    ///
    /// Overflow only happens if $|x|$ is at most about $2^{-2^{29}}$, or if $x$ is so close to a
    /// negative integer that it has more than about $2^{29}$ bits. This function never underflows.
    ///
    /// The result is correctly rounded. Finding it takes $\psi'(x)$ not to be a rounding boundary,
    /// which is a number with at most `prec + 1` significant bits. Nothing suggests that this ever
    /// fails, but it has only been proven for some $x$, such as the positive integers and the
    /// half-integers, where $\psi'(x)$ is a rational number plus a rational multiple of $\pi^2$.
    /// This function would not terminate if it did fail.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::trigamma_prec_round`] instead. If you know that your target precision is the
    /// precision of the input, consider using [`Float::trigamma`] instead.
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
    /// let (y, o) = Float::one_half_prec(100).trigamma_prec(5);
    /// assert_eq!(y.to_string(), "5.00");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = Float::one_half_prec(100).trigamma_prec(20);
    /// assert_eq!(y.to_string(), "4.9347992");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn trigamma_prec(self, prec: u64) -> (Self, Ordering) {
        self.trigamma_prec_round(prec, Nearest)
    }

    /// Computes $\psi'(x)$, the trigamma function, of a [`Float`], rounding the result to the
    /// nearest value of the specified precision. The [`Float`] is taken by reference. An
    /// [`Ordering`] is also returned, indicating whether the rounded value is less than, equal to,
    /// or greater than the exact value. Although `NaN`s are not comparable to any [`Float`],
    /// whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// $\psi'(x)$ is the derivative of the digamma function $\psi(x) = \Gamma'(x)/\Gamma(x)$, and
    /// the second derivative of $\ln |\Gamma(x)|$. It is the sum of $1/(x+j)^2$ for all nonnegative
    /// integers $j$, so it is positive. It has poles at $0, -1, -2, \ldots$, and it goes to
    /// $\infty$ on both sides of them. $\psi'(x+1) = \psi'(x)-1/x^2$.
    ///
    /// If the value is equidistant from two [`Float`]s with the specified precision, the [`Float`]
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,p) = \psi'(x)+\varepsilon.
    /// $$
    /// - If $\psi'(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be
    ///   0.
    /// - If $\psi'(x)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\psi'(x)|\rfloor-p}$.
    ///
    /// If the output has a precision, it is `prec`.
    ///
    /// Special cases:
    /// - $f(\text{NaN},p)=\text{NaN}$
    /// - $f(\infty,p)=0.0$
    /// - $f(-\infty,p)=\text{NaN}$
    /// - $f(\pm0.0,p)=\infty$
    /// - $f(x,p)=\infty$ if $x$ is a negative integer
    ///
    /// Overflow:
    /// - If $f(x,p)\geq 2^{2^{30}-1}$, $\infty$ is returned instead.
    ///
    /// Overflow only happens if $|x|$ is at most about $2^{-2^{29}}$, or if $x$ is so close to a
    /// negative integer that it has more than about $2^{29}$ bits. This function never underflows.
    ///
    /// The result is correctly rounded. Finding it takes $\psi'(x)$ not to be a rounding boundary,
    /// which is a number with at most `prec + 1` significant bits. Nothing suggests that this ever
    /// fails, but it has only been proven for some $x$, such as the positive integers and the
    /// half-integers, where $\psi'(x)$ is a rational number plus a rational multiple of $\pi^2$.
    /// This function would not terminate if it did fail.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::trigamma_prec_round_ref`] instead. If you know that your target precision is the
    /// precision of the input, consider using `(&Float).trigamma()` instead.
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
    /// let (y, o) = Float::one_half_prec(100).trigamma_prec_ref(5);
    /// assert_eq!(y.to_string(), "5.00");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = Float::one_half_prec(100).trigamma_prec_ref(20);
    /// assert_eq!(y.to_string(), "4.9347992");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn trigamma_prec_ref(&self, prec: u64) -> (Self, Ordering) {
        self.trigamma_prec_round_ref(prec, Nearest)
    }

    /// Computes $\psi'(x)$, the trigamma function, of a [`Float`], rounding the result with the
    /// specified rounding mode. The [`Float`] is taken by value. An [`Ordering`] is also returned,
    /// indicating whether the rounded value is less than, equal to, or greater than the exact
    /// value. Although `NaN`s are not comparable to any [`Float`], whenever this function returns a
    /// `NaN` it also returns `Equal`.
    ///
    /// $\psi'(x)$ is the derivative of the digamma function $\psi(x) = \Gamma'(x)/\Gamma(x)$, and
    /// the second derivative of $\ln |\Gamma(x)|$. It is the sum of $1/(x+j)^2$ for all nonnegative
    /// integers $j$, so it is positive. It has poles at $0, -1, -2, \ldots$, and it goes to
    /// $\infty$ on both sides of them. $\psi'(x+1) = \psi'(x)-1/x^2$.
    ///
    /// The precision of the output is the precision of the input. See [`RoundingMode`] for a
    /// description of the possible rounding modes.
    ///
    /// $$
    /// f(x,m) = \psi'(x)+\varepsilon.
    /// $$
    /// - If $\psi'(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be
    ///   0.
    /// - If $\psi'(x)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |\psi'(x)|\rfloor-p+1}$, where $p$ is the precision of the input.
    /// - If $\psi'(x)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\psi'(x)|\rfloor-p}$, where $p$ is the precision of the input.
    ///
    /// If the output has a precision, it is the precision of the input.
    ///
    /// Special cases:
    /// - $f(\text{NaN},m)=\text{NaN}$
    /// - $f(\infty,m)=0.0$
    /// - $f(-\infty,m)=\text{NaN}$
    /// - $f(\pm0.0,m)=\infty$
    /// - $f(x,m)=\infty$ if $x$ is a negative integer
    ///
    /// See the [`Float::trigamma_prec_round`] documentation for information on overflow and
    /// underflow, and on termination.
    ///
    /// If you want to specify an output precision, consider using [`Float::trigamma_prec_round`]
    /// instead. If you know you'll be using the `Nearest` rounding mode, consider using
    /// [`Float::trigamma`] instead.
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
    /// let (y, o) = Float::one_half_prec(100).trigamma_round(Floor);
    /// assert_eq!(y.to_string(), "4.9348022005446793094172454999379");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = Float::one_half_prec(100).trigamma_round(Ceiling);
    /// assert_eq!(y.to_string(), "4.9348022005446793094172454999442");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = Float::one_half_prec(100).trigamma_round(Nearest);
    /// assert_eq!(y.to_string(), "4.9348022005446793094172454999379");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn trigamma_round(self, rm: RoundingMode) -> (Self, Ordering) {
        let prec = self.significant_bits();
        self.trigamma_prec_round(prec, rm)
    }

    /// Computes $\psi'(x)$, the trigamma function, of a [`Float`], rounding the result with the
    /// specified rounding mode. The [`Float`] is taken by reference. An [`Ordering`] is also
    /// returned, indicating whether the rounded value is less than, equal to, or greater than the
    /// exact value. Although `NaN`s are not comparable to any [`Float`], whenever this function
    /// returns a `NaN` it also returns `Equal`.
    ///
    /// $\psi'(x)$ is the derivative of the digamma function $\psi(x) = \Gamma'(x)/\Gamma(x)$, and
    /// the second derivative of $\ln |\Gamma(x)|$. It is the sum of $1/(x+j)^2$ for all nonnegative
    /// integers $j$, so it is positive. It has poles at $0, -1, -2, \ldots$, and it goes to
    /// $\infty$ on both sides of them. $\psi'(x+1) = \psi'(x)-1/x^2$.
    ///
    /// The precision of the output is the precision of the input. See [`RoundingMode`] for a
    /// description of the possible rounding modes.
    ///
    /// $$
    /// f(x,m) = \psi'(x)+\varepsilon.
    /// $$
    /// - If $\psi'(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be
    ///   0.
    /// - If $\psi'(x)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |\psi'(x)|\rfloor-p+1}$, where $p$ is the precision of the input.
    /// - If $\psi'(x)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\psi'(x)|\rfloor-p}$, where $p$ is the precision of the input.
    ///
    /// If the output has a precision, it is the precision of the input.
    ///
    /// Special cases:
    /// - $f(\text{NaN},m)=\text{NaN}$
    /// - $f(\infty,m)=0.0$
    /// - $f(-\infty,m)=\text{NaN}$
    /// - $f(\pm0.0,m)=\infty$
    /// - $f(x,m)=\infty$ if $x$ is a negative integer
    ///
    /// See the [`Float::trigamma_prec_round`] documentation for information on overflow and
    /// underflow, and on termination.
    ///
    /// If you want to specify an output precision, consider using
    /// [`Float::trigamma_prec_round_ref`] instead. If you know you'll be using the `Nearest`
    /// rounding mode, consider using `(&Float).trigamma()` instead.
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
    /// let (y, o) = Float::one_half_prec(100).trigamma_round_ref(Floor);
    /// assert_eq!(y.to_string(), "4.9348022005446793094172454999379");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = Float::one_half_prec(100).trigamma_round_ref(Ceiling);
    /// assert_eq!(y.to_string(), "4.9348022005446793094172454999442");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = Float::one_half_prec(100).trigamma_round_ref(Nearest);
    /// assert_eq!(y.to_string(), "4.9348022005446793094172454999379");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn trigamma_round_ref(&self, rm: RoundingMode) -> (Self, Ordering) {
        self.trigamma_prec_round_ref(self.significant_bits(), rm)
    }

    /// Computes $\psi'(x)$, the trigamma function, of a [`Float`] in place, rounding the result to
    /// the specified precision and with the specified rounding mode. An [`Ordering`] is returned,
    /// indicating whether the rounded value is less than, equal to, or greater than the exact
    /// value. Although `NaN`s are not comparable to any [`Float`], whenever this function sets the
    /// [`Float`] to `NaN` it also returns `Equal`.
    ///
    /// $\psi'(x)$ is the derivative of the digamma function $\psi(x) = \Gamma'(x)/\Gamma(x)$, and
    /// the second derivative of $\ln |\Gamma(x)|$. It is the sum of $1/(x+j)^2$ for all nonnegative
    /// integers $j$, so it is positive. It has poles at $0, -1, -2, \ldots$, and it goes to
    /// $\infty$ on both sides of them. $\psi'(x+1) = \psi'(x)-1/x^2$.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \psi'(x)+\varepsilon.
    /// $$
    /// - If $\psi'(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be
    ///   0.
    /// - If $\psi'(x)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |\psi'(x)|\rfloor-p+1}$.
    /// - If $\psi'(x)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\psi'(x)|\rfloor-p}$.
    ///
    /// If the output has a precision, it is `prec`.
    ///
    /// See the [`Float::trigamma_prec_round`] documentation for information on special cases,
    /// overflow and underflow, and termination.
    ///
    /// If you know you'll be using `Nearest`, consider using [`Float::trigamma_prec_assign`]
    /// instead. If you know that your target precision is the precision of the input, consider
    /// using [`Float::trigamma_round_assign`] instead. If both of these things are true, consider
    /// using [`Float::trigamma_assign`] instead.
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
    /// assert_eq!(x.trigamma_prec_round_assign(5, Floor), Less);
    /// assert_eq!(x.to_string(), "4.75");
    ///
    /// let mut x = Float::one_half_prec(100);
    /// assert_eq!(x.trigamma_prec_round_assign(5, Ceiling), Greater);
    /// assert_eq!(x.to_string(), "5.00");
    ///
    /// let mut x = Float::one_half_prec(100);
    /// assert_eq!(x.trigamma_prec_round_assign(5, Nearest), Greater);
    /// assert_eq!(x.to_string(), "5.00");
    ///
    /// let mut x = Float::one_half_prec(100);
    /// assert_eq!(x.trigamma_prec_round_assign(20, Floor), Less);
    /// assert_eq!(x.to_string(), "4.9347992");
    ///
    /// let mut x = Float::one_half_prec(100);
    /// assert_eq!(x.trigamma_prec_round_assign(20, Ceiling), Greater);
    /// assert_eq!(x.to_string(), "4.9348068");
    ///
    /// let mut x = Float::one_half_prec(100);
    /// assert_eq!(x.trigamma_prec_round_assign(20, Nearest), Less);
    /// assert_eq!(x.to_string(), "4.9347992");
    /// ```
    #[inline]
    pub fn trigamma_prec_round_assign(&mut self, prec: u64, rm: RoundingMode) -> Ordering {
        let (result, o) = core::mem::take(self).trigamma_prec_round(prec, rm);
        *self = result;
        o
    }

    /// Computes $\psi'(x)$, the trigamma function, of a [`Float`] in place, rounding the result to
    /// the nearest value of the specified precision. An [`Ordering`] is returned, indicating
    /// whether the rounded value is less than, equal to, or greater than the exact value. Although
    /// `NaN`s are not comparable to any [`Float`], whenever this function sets the [`Float`] to
    /// `NaN` it also returns `Equal`.
    ///
    /// $\psi'(x)$ is the derivative of the digamma function $\psi(x) = \Gamma'(x)/\Gamma(x)$, and
    /// the second derivative of $\ln |\Gamma(x)|$. It is the sum of $1/(x+j)^2$ for all nonnegative
    /// integers $j$, so it is positive. It has poles at $0, -1, -2, \ldots$, and it goes to
    /// $\infty$ on both sides of them. $\psi'(x+1) = \psi'(x)-1/x^2$.
    ///
    /// If the value is equidistant from two [`Float`]s with the specified precision, the [`Float`]
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets \psi'(x)+\varepsilon.
    /// $$
    /// - If $\psi'(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be
    ///   0.
    /// - If $\psi'(x)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\psi'(x)|\rfloor-p}$.
    ///
    /// If the output has a precision, it is `prec`.
    ///
    /// See the [`Float::trigamma_prec_round`] documentation for information on special cases,
    /// overflow and underflow, and termination.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::trigamma_prec_round_assign`] instead. If you know that your target precision is the
    /// precision of the input, consider using [`Float::trigamma_assign`] instead.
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
    /// assert_eq!(x.trigamma_prec_assign(5), Greater);
    /// assert_eq!(x.to_string(), "5.00");
    ///
    /// let mut x = Float::one_half_prec(100);
    /// assert_eq!(x.trigamma_prec_assign(20), Less);
    /// assert_eq!(x.to_string(), "4.9347992");
    /// ```
    #[inline]
    pub fn trigamma_prec_assign(&mut self, prec: u64) -> Ordering {
        self.trigamma_prec_round_assign(prec, Nearest)
    }

    /// Computes $\psi'(x)$, the trigamma function, of a [`Float`] in place, rounding the result
    /// with the specified rounding mode. An [`Ordering`] is returned, indicating whether the
    /// rounded value is less than, equal to, or greater than the exact value. Although `NaN`s are
    /// not comparable to any [`Float`], whenever this function sets the [`Float`] to `NaN` it also
    /// returns `Equal`.
    ///
    /// $\psi'(x)$ is the derivative of the digamma function $\psi(x) = \Gamma'(x)/\Gamma(x)$, and
    /// the second derivative of $\ln |\Gamma(x)|$. It is the sum of $1/(x+j)^2$ for all nonnegative
    /// integers $j$, so it is positive. It has poles at $0, -1, -2, \ldots$, and it goes to
    /// $\infty$ on both sides of them. $\psi'(x+1) = \psi'(x)-1/x^2$.
    ///
    /// The precision of the output is the precision of the input. See [`RoundingMode`] for a
    /// description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \psi'(x)+\varepsilon.
    /// $$
    /// - If $\psi'(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be
    ///   0.
    /// - If $\psi'(x)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |\psi'(x)|\rfloor-p+1}$, where $p$ is the precision of the input.
    /// - If $\psi'(x)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\psi'(x)|\rfloor-p}$, where $p$ is the precision of the input.
    ///
    /// If the output has a precision, it is the precision of the input.
    ///
    /// See the [`Float::trigamma_prec_round`] documentation for information on special cases,
    /// overflow and underflow, and termination.
    ///
    /// If you want to specify an output precision, consider using
    /// [`Float::trigamma_prec_round_assign`] instead. If you know you'll be using the `Nearest`
    /// rounding mode, consider using [`Float::trigamma_assign`] instead.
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
    /// assert_eq!(x.trigamma_round_assign(Floor), Less);
    /// assert_eq!(x.to_string(), "4.9348022005446793094172454999379");
    ///
    /// let mut x = Float::one_half_prec(100);
    /// assert_eq!(x.trigamma_round_assign(Ceiling), Greater);
    /// assert_eq!(x.to_string(), "4.9348022005446793094172454999442");
    ///
    /// let mut x = Float::one_half_prec(100);
    /// assert_eq!(x.trigamma_round_assign(Nearest), Less);
    /// assert_eq!(x.to_string(), "4.9348022005446793094172454999379");
    /// ```
    #[inline]
    pub fn trigamma_round_assign(&mut self, rm: RoundingMode) -> Ordering {
        let prec = self.significant_bits();
        self.trigamma_prec_round_assign(prec, rm)
    }

    /// Computes $\psi'(x)$, the trigamma function, of a [`Rational`], rounding the result to the
    /// specified precision and with the specified rounding mode and returning the result as a
    /// [`Float`]. The [`Rational`] is taken by value. An [`Ordering`] is also returned, indicating
    /// whether the rounded value is less than, equal to, or greater than the exact value. Although
    /// `NaN`s are not comparable to any [`Float`], whenever this function returns a `NaN` it also
    /// returns `Equal`.
    ///
    /// $\psi'(x)$ is the derivative of the digamma function $\psi(x) = \Gamma'(x)/\Gamma(x)$, and
    /// the second derivative of $\ln |\Gamma(x)|$. It is the sum of $1/(x+j)^2$ for all nonnegative
    /// integers $j$, so it is positive. It has poles at $0, -1, -2, \ldots$, and it goes to
    /// $\infty$ on both sides of them. $\psi'(x+1) = \psi'(x)-1/x^2$.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p,m) = \psi'(x)+\varepsilon.
    /// $$
    /// - If $\psi'(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be
    ///   0.
    /// - If $\psi'(x)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |\psi'(x)|\rfloor-p+1}$.
    /// - If $\psi'(x)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\psi'(x)|\rfloor-p}$.
    ///
    /// If the output has a precision, it is `prec`.
    ///
    /// Special cases:
    /// - $f(0,p,m)=\infty$
    /// - $f(x,p,m)=\infty$ if $x$ is a negative integer
    ///
    /// Overflow:
    /// - If $f(x,p,m)\geq 2^{2^{30}-1}$ and $m$ is `Ceiling`, `Up`, or `Nearest`, $\infty$ is
    ///   returned instead.
    /// - If $f(x,p,m)\geq 2^{2^{30}-1}$ and $m$ is `Floor` or `Down`, $(1-(1/2)^p)2^{2^{30}-1}$ is
    ///   returned instead.
    ///
    /// Overflow only happens if $|x|$ is at most about $2^{-2^{29}}$, or if $x$ is so close to a
    /// negative integer that it has more than about $2^{29}$ bits. This function never underflows.
    ///
    /// The result is correctly rounded. Finding it takes $\psi'(x)$ not to be a rounding boundary,
    /// which is a number with at most `prec + 1` significant bits. Nothing suggests that this ever
    /// fails, but it has only been proven for some $x$, such as the positive integers and the
    /// half-integers, where $\psi'(x)$ is a rational number plus a rational multiple of $\pi^2$.
    /// This function would not terminate if it did fail.
    ///
    /// If you know you'll be using `Nearest`, consider using [`Float::trigamma_rational_prec`]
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
    ///     Float::trigamma_rational_prec_round(Rational::from_unsigneds(1u8, 3), 5, Floor);
    /// assert_eq!(y.to_string(), "10.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) =
    ///     Float::trigamma_rational_prec_round(Rational::from_unsigneds(1u8, 3), 5, Ceiling);
    /// assert_eq!(y.to_string(), "10.5");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) =
    ///     Float::trigamma_rational_prec_round(Rational::from_unsigneds(1u8, 3), 5, Nearest);
    /// assert_eq!(y.to_string(), "10.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) =
    ///     Float::trigamma_rational_prec_round(Rational::from_unsigneds(1u8, 3), 20, Floor);
    /// assert_eq!(y.to_string(), "10.095596");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) =
    ///     Float::trigamma_rational_prec_round(Rational::from_unsigneds(1u8, 3), 20, Ceiling);
    /// assert_eq!(y.to_string(), "10.095612");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) =
    ///     Float::trigamma_rational_prec_round(Rational::from_unsigneds(1u8, 3), 20, Nearest);
    /// assert_eq!(y.to_string(), "10.095596");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn trigamma_rational_prec_round(
        x: Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        trigamma_rational_prec_round_helper(&x, prec, rm)
    }

    /// Computes $\psi'(x)$, the trigamma function, of a [`Rational`], rounding the result to the
    /// specified precision and with the specified rounding mode and returning the result as a
    /// [`Float`]. The [`Rational`] is taken by reference. An [`Ordering`] is also returned,
    /// indicating whether the rounded value is less than, equal to, or greater than the exact
    /// value. Although `NaN`s are not comparable to any [`Float`], whenever this function returns a
    /// `NaN` it also returns `Equal`.
    ///
    /// $\psi'(x)$ is the derivative of the digamma function $\psi(x) = \Gamma'(x)/\Gamma(x)$, and
    /// the second derivative of $\ln |\Gamma(x)|$. It is the sum of $1/(x+j)^2$ for all nonnegative
    /// integers $j$, so it is positive. It has poles at $0, -1, -2, \ldots$, and it goes to
    /// $\infty$ on both sides of them. $\psi'(x+1) = \psi'(x)-1/x^2$.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p,m) = \psi'(x)+\varepsilon.
    /// $$
    /// - If $\psi'(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be
    ///   0.
    /// - If $\psi'(x)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |\psi'(x)|\rfloor-p+1}$.
    /// - If $\psi'(x)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\psi'(x)|\rfloor-p}$.
    ///
    /// If the output has a precision, it is `prec`.
    ///
    /// Special cases:
    /// - $f(0,p,m)=\infty$
    /// - $f(x,p,m)=\infty$ if $x$ is a negative integer
    ///
    /// Overflow:
    /// - If $f(x,p,m)\geq 2^{2^{30}-1}$ and $m$ is `Ceiling`, `Up`, or `Nearest`, $\infty$ is
    ///   returned instead.
    /// - If $f(x,p,m)\geq 2^{2^{30}-1}$ and $m$ is `Floor` or `Down`, $(1-(1/2)^p)2^{2^{30}-1}$ is
    ///   returned instead.
    ///
    /// Overflow only happens if $|x|$ is at most about $2^{-2^{29}}$, or if $x$ is so close to a
    /// negative integer that it has more than about $2^{29}$ bits. This function never underflows.
    ///
    /// The result is correctly rounded. Finding it takes $\psi'(x)$ not to be a rounding boundary,
    /// which is a number with at most `prec + 1` significant bits. Nothing suggests that this ever
    /// fails, but it has only been proven for some $x$, such as the positive integers and the
    /// half-integers, where $\psi'(x)$ is a rational number plus a rational multiple of $\pi^2$.
    /// This function would not terminate if it did fail.
    ///
    /// If you know you'll be using `Nearest`, consider using [`Float::trigamma_rational_prec_ref`]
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
    ///     Float::trigamma_rational_prec_round_ref(&Rational::from_unsigneds(1u8, 3), 5, Floor);
    /// assert_eq!(y.to_string(), "10.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) =
    ///     Float::trigamma_rational_prec_round_ref(&Rational::from_unsigneds(1u8, 3), 5, Ceiling);
    /// assert_eq!(y.to_string(), "10.5");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) =
    ///     Float::trigamma_rational_prec_round_ref(&Rational::from_unsigneds(1u8, 3), 5, Nearest);
    /// assert_eq!(y.to_string(), "10.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) =
    ///     Float::trigamma_rational_prec_round_ref(&Rational::from_unsigneds(1u8, 3), 20, Floor);
    /// assert_eq!(y.to_string(), "10.095596");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) =
    ///     Float::trigamma_rational_prec_round_ref(&Rational::from_unsigneds(1u8, 3), 20, Ceiling);
    /// assert_eq!(y.to_string(), "10.095612");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) =
    ///     Float::trigamma_rational_prec_round_ref(&Rational::from_unsigneds(1u8, 3), 20, Nearest);
    /// assert_eq!(y.to_string(), "10.095596");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn trigamma_rational_prec_round_ref(
        x: &Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        trigamma_rational_prec_round_helper(x, prec, rm)
    }

    /// Computes $\psi'(x)$, the trigamma function, of a [`Rational`], rounding the result to the
    /// nearest value of the specified precision and returning the result as a [`Float`]. The
    /// [`Rational`] is taken by value. An [`Ordering`] is also returned, indicating whether the
    /// rounded value is less than, equal to, or greater than the exact value. Although `NaN`s are
    /// not comparable to any [`Float`], whenever this function returns a `NaN` it also returns
    /// `Equal`.
    ///
    /// $\psi'(x)$ is the derivative of the digamma function $\psi(x) = \Gamma'(x)/\Gamma(x)$, and
    /// the second derivative of $\ln |\Gamma(x)|$. It is the sum of $1/(x+j)^2$ for all nonnegative
    /// integers $j$, so it is positive. It has poles at $0, -1, -2, \ldots$, and it goes to
    /// $\infty$ on both sides of them. $\psi'(x+1) = \psi'(x)-1/x^2$.
    ///
    /// If the value is equidistant from two [`Float`]s with the specified precision, the [`Float`]
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,p) = \psi'(x)+\varepsilon.
    /// $$
    /// - If $\psi'(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be
    ///   0.
    /// - If $\psi'(x)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\psi'(x)|\rfloor-p}$.
    ///
    /// If the output has a precision, it is `prec`.
    ///
    /// Special cases:
    /// - $f(0,p)=\infty$
    /// - $f(x,p)=\infty$ if $x$ is a negative integer
    ///
    /// Overflow:
    /// - If $f(x,p)\geq 2^{2^{30}-1}$, $\infty$ is returned instead.
    ///
    /// Overflow only happens if $|x|$ is at most about $2^{-2^{29}}$, or if $x$ is so close to a
    /// negative integer that it has more than about $2^{29}$ bits. This function never underflows.
    ///
    /// The result is correctly rounded. Finding it takes $\psi'(x)$ not to be a rounding boundary,
    /// which is a number with at most `prec + 1` significant bits. Nothing suggests that this ever
    /// fails, but it has only been proven for some $x$, such as the positive integers and the
    /// half-integers, where $\psi'(x)$ is a rational number plus a rational multiple of $\pi^2$.
    /// This function would not terminate if it did fail.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::trigamma_rational_prec_round`] instead.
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
    /// let (y, o) = Float::trigamma_rational_prec(Rational::from_unsigneds(1u8, 3), 5);
    /// assert_eq!(y.to_string(), "10.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = Float::trigamma_rational_prec(Rational::from_unsigneds(1u8, 3), 20);
    /// assert_eq!(y.to_string(), "10.095596");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn trigamma_rational_prec(x: Rational, prec: u64) -> (Self, Ordering) {
        Self::trigamma_rational_prec_round(x, prec, Nearest)
    }

    /// Computes $\psi'(x)$, the trigamma function, of a [`Rational`], rounding the result to the
    /// nearest value of the specified precision and returning the result as a [`Float`]. The
    /// [`Rational`] is taken by reference. An [`Ordering`] is also returned, indicating whether the
    /// rounded value is less than, equal to, or greater than the exact value. Although `NaN`s are
    /// not comparable to any [`Float`], whenever this function returns a `NaN` it also returns
    /// `Equal`.
    ///
    /// $\psi'(x)$ is the derivative of the digamma function $\psi(x) = \Gamma'(x)/\Gamma(x)$, and
    /// the second derivative of $\ln |\Gamma(x)|$. It is the sum of $1/(x+j)^2$ for all nonnegative
    /// integers $j$, so it is positive. It has poles at $0, -1, -2, \ldots$, and it goes to
    /// $\infty$ on both sides of them. $\psi'(x+1) = \psi'(x)-1/x^2$.
    ///
    /// If the value is equidistant from two [`Float`]s with the specified precision, the [`Float`]
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,p) = \psi'(x)+\varepsilon.
    /// $$
    /// - If $\psi'(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be
    ///   0.
    /// - If $\psi'(x)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\psi'(x)|\rfloor-p}$.
    ///
    /// If the output has a precision, it is `prec`.
    ///
    /// Special cases:
    /// - $f(0,p)=\infty$
    /// - $f(x,p)=\infty$ if $x$ is a negative integer
    ///
    /// Overflow:
    /// - If $f(x,p)\geq 2^{2^{30}-1}$, $\infty$ is returned instead.
    ///
    /// Overflow only happens if $|x|$ is at most about $2^{-2^{29}}$, or if $x$ is so close to a
    /// negative integer that it has more than about $2^{29}$ bits. This function never underflows.
    ///
    /// The result is correctly rounded. Finding it takes $\psi'(x)$ not to be a rounding boundary,
    /// which is a number with at most `prec + 1` significant bits. Nothing suggests that this ever
    /// fails, but it has only been proven for some $x$, such as the positive integers and the
    /// half-integers, where $\psi'(x)$ is a rational number plus a rational multiple of $\pi^2$.
    /// This function would not terminate if it did fail.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::trigamma_rational_prec_round_ref`] instead.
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
    /// let (y, o) = Float::trigamma_rational_prec_ref(&Rational::from_unsigneds(1u8, 3), 5);
    /// assert_eq!(y.to_string(), "10.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = Float::trigamma_rational_prec_ref(&Rational::from_unsigneds(1u8, 3), 20);
    /// assert_eq!(y.to_string(), "10.095596");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn trigamma_rational_prec_ref(x: &Rational, prec: u64) -> (Self, Ordering) {
        Self::trigamma_rational_prec_round_ref(x, prec, Nearest)
    }
}

impl Trigamma for Float {
    type Output = Self;

    /// Computes $\psi'(x)$, the trigamma function, of a [`Float`], taking it by value.
    ///
    /// $\psi'(x)$ is the derivative of the digamma function $\psi(x) = \Gamma'(x)/\Gamma(x)$, and
    /// the second derivative of $\ln |\Gamma(x)|$. It is the sum of $1/(x+j)^2$ for all nonnegative
    /// integers $j$, so it is positive. It has poles at $0, -1, -2, \ldots$, and it goes to
    /// $\infty$ on both sides of them. $\psi'(x+1) = \psi'(x)-1/x^2$.
    ///
    /// If the output has a precision, it is the precision of the input. If the value is equidistant
    /// from two [`Float`]s with the specified precision, the [`Float`] with fewer 1s in its binary
    /// expansion is chosen. See [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x) = \psi'(x)+\varepsilon.
    /// $$
    /// - If $\psi'(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be
    ///   0.
    /// - If $\psi'(x)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\psi'(x)|\rfloor-p}$, where $p$ is the precision of the input.
    ///
    /// Special cases:
    /// - $f(\text{NaN})=\text{NaN}$
    /// - $f(\infty)=0.0$
    /// - $f(-\infty)=\text{NaN}$
    /// - $f(\pm0.0)=\infty$
    /// - $f(x)=\infty$ if $x$ is a negative integer
    ///
    /// See the [`Float::trigamma_prec_round`] documentation for information on overflow and
    /// underflow, and on termination.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::trigamma_round`] instead. If you want to specify the output precision, consider
    /// using [`Float::trigamma_prec`]. If you want both of these things, consider using
    /// [`Float::trigamma_prec_round`].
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
    /// use malachite_base::num::gamma::traits::Trigamma;
    /// use malachite_float::Float;
    ///
    /// assert!(Float::NAN.trigamma().is_nan());
    /// assert_eq!(Float::INFINITY.trigamma(), Float::ZERO);
    /// assert_eq!(Float::ZERO.trigamma(), Float::INFINITY);
    /// assert_eq!(Float::NEGATIVE_ONE.trigamma(), Float::INFINITY);
    /// assert_eq!(
    ///     Float::one_half_prec(100).trigamma().to_string(),
    ///     "4.9348022005446793094172454999379"
    /// );
    /// ```
    #[inline]
    fn trigamma(self) -> Self {
        let prec = self.significant_bits();
        self.trigamma_prec(prec).0
    }
}

impl Trigamma for &Float {
    type Output = Float;

    /// Computes $\psi'(x)$, the trigamma function, of a [`Float`], taking it by reference.
    ///
    /// $\psi'(x)$ is the derivative of the digamma function $\psi(x) = \Gamma'(x)/\Gamma(x)$, and
    /// the second derivative of $\ln |\Gamma(x)|$. It is the sum of $1/(x+j)^2$ for all nonnegative
    /// integers $j$, so it is positive. It has poles at $0, -1, -2, \ldots$, and it goes to
    /// $\infty$ on both sides of them. $\psi'(x+1) = \psi'(x)-1/x^2$.
    ///
    /// If the output has a precision, it is the precision of the input. If the value is equidistant
    /// from two [`Float`]s with the specified precision, the [`Float`] with fewer 1s in its binary
    /// expansion is chosen. See [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x) = \psi'(x)+\varepsilon.
    /// $$
    /// - If $\psi'(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be
    ///   0.
    /// - If $\psi'(x)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\psi'(x)|\rfloor-p}$, where $p$ is the precision of the input.
    ///
    /// Special cases:
    /// - $f(\text{NaN})=\text{NaN}$
    /// - $f(\infty)=0.0$
    /// - $f(-\infty)=\text{NaN}$
    /// - $f(\pm0.0)=\infty$
    /// - $f(x)=\infty$ if $x$ is a negative integer
    ///
    /// See the [`Float::trigamma_prec_round`] documentation for information on overflow and
    /// underflow, and on termination.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::trigamma_round_ref`] instead. If you want to specify the output precision, consider
    /// using [`Float::trigamma_prec_ref`]. If you want both of these things, consider using
    /// [`Float::trigamma_prec_round_ref`].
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
    /// use malachite_base::num::gamma::traits::Trigamma;
    /// use malachite_float::Float;
    ///
    /// assert!((&Float::NAN).trigamma().is_nan());
    /// assert_eq!((&Float::INFINITY).trigamma(), Float::ZERO);
    /// assert_eq!((&Float::ZERO).trigamma(), Float::INFINITY);
    /// assert_eq!((&Float::NEGATIVE_ONE).trigamma(), Float::INFINITY);
    /// assert_eq!(
    ///     (&Float::one_half_prec(100)).trigamma().to_string(),
    ///     "4.9348022005446793094172454999379"
    /// );
    /// ```
    #[inline]
    fn trigamma(self) -> Float {
        self.trigamma_prec_ref(self.significant_bits()).0
    }
}

impl TrigammaAssign for Float {
    /// Computes $\psi'(x)$, the trigamma function, of a [`Float`] in place.
    ///
    /// $\psi'(x)$ is the derivative of the digamma function $\psi(x) = \Gamma'(x)/\Gamma(x)$, and
    /// the second derivative of $\ln |\Gamma(x)|$. It is the sum of $1/(x+j)^2$ for all nonnegative
    /// integers $j$, so it is positive. It has poles at $0, -1, -2, \ldots$, and it goes to
    /// $\infty$ on both sides of them. $\psi'(x+1) = \psi'(x)-1/x^2$.
    ///
    /// If the output has a precision, it is the precision of the input. If the value is equidistant
    /// from two [`Float`]s with the specified precision, the [`Float`] with fewer 1s in its binary
    /// expansion is chosen. See [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets \psi'(x)+\varepsilon.
    /// $$
    /// - If $\psi'(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be
    ///   0.
    /// - If $\psi'(x)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\psi'(x)|\rfloor-p}$, where $p$ is the precision of the input.
    ///
    /// See the [`Float::trigamma_prec_round`] documentation for information on special cases,
    /// overflow and underflow, and termination.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::trigamma_round_assign`] instead. If you want to specify the output precision,
    /// consider using [`Float::trigamma_prec_assign`]. If you want both of these things, consider
    /// using [`Float::trigamma_prec_round_assign`].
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
    /// use malachite_base::num::gamma::traits::TrigammaAssign;
    /// use malachite_float::Float;
    ///
    /// let mut x = Float::NAN;
    /// x.trigamma_assign();
    /// assert!(x.is_nan());
    ///
    /// let mut x = Float::INFINITY;
    /// x.trigamma_assign();
    /// assert_eq!(x, Float::ZERO);
    ///
    /// let mut x = Float::ZERO;
    /// x.trigamma_assign();
    /// assert_eq!(x, Float::INFINITY);
    ///
    /// let mut x = Float::NEGATIVE_ONE;
    /// x.trigamma_assign();
    /// assert_eq!(x, Float::INFINITY);
    ///
    /// let mut x = Float::one_half_prec(100);
    /// x.trigamma_assign();
    /// assert_eq!(x.to_string(), "4.9348022005446793094172454999379");
    /// ```
    #[inline]
    fn trigamma_assign(&mut self) {
        let prec = self.significant_bits();
        self.trigamma_prec_assign(prec);
    }
}

/// Computes $\psi'(x)$, the trigamma function, of a primitive float.
///
/// $\psi'(x)$ is the derivative of the digamma function $\psi(x) = \Gamma'(x)/\Gamma(x)$, and the
/// second derivative of $\ln |\Gamma(x)|$. It is the sum of $1/(x+j)^2$ for all nonnegative
/// integers $j$, so it is positive. It has poles at $0, -1, -2, \ldots$, and it goes to $\infty$ on
/// both sides of them. $\psi'(x+1) = \psi'(x)-1/x^2$.
///
/// $$
/// f(x) = \psi'(x)+\varepsilon.
/// $$
/// - If $\psi'(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
/// - If $\psi'(x)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
///   |\psi'(x)|\rfloor-p}$, where $p$ is the precision of the output (typically 24 if `T` is a
///   [`f32`] and 53 if `T` is a [`f64`], but less if the output is subnormal).
///
/// Special cases:
/// - $f(\text{NaN})=\text{NaN}$
/// - $f(\infty)=0.0$
/// - $f(-\infty)=\text{NaN}$
/// - $f(\pm0.0)=\infty$
/// - $f(x)=\infty$ if $x$ is a negative integer
///
/// The result is $\infty$ if $x$ is so close to zero that $1/x^2$ is too large for `T`.
///
/// See the [`Float::trigamma_prec_round`] documentation for information on termination.
///
/// # Worst-case complexity
/// Constant time and additional memory.
///
/// # Examples
/// ```
/// use malachite_base::num::basic::traits::{Infinity, NaN};
/// use malachite_base::num::float::NiceFloat;
/// use malachite_float::float::gamma::trigamma::primitive_float_trigamma;
///
/// assert!(primitive_float_trigamma(f32::NAN).is_nan());
/// assert_eq!(
///     NiceFloat(primitive_float_trigamma(f32::INFINITY)),
///     NiceFloat(0.0)
/// );
/// assert_eq!(
///     NiceFloat(primitive_float_trigamma(0.0f32)),
///     NiceFloat(f32::INFINITY)
/// );
/// assert_eq!(
///     NiceFloat(primitive_float_trigamma(-0.0f32)),
///     NiceFloat(f32::INFINITY)
/// );
/// assert_eq!(
///     NiceFloat(primitive_float_trigamma(0.5f32)),
///     NiceFloat(4.934802)
/// );
/// assert_eq!(
///     NiceFloat(primitive_float_trigamma(5.0f32)),
///     NiceFloat(0.22132295)
/// );
/// assert_eq!(
///     NiceFloat(primitive_float_trigamma(-1.0f32)),
///     NiceFloat(f32::INFINITY)
/// );
/// assert_eq!(
///     NiceFloat(primitive_float_trigamma(-0.5f32)),
///     NiceFloat(8.934802)
/// );
/// ```
#[inline]
#[allow(clippy::type_repetition_in_bounds)]
pub fn primitive_float_trigamma<T: PrimitiveFloat>(x: T) -> T
where
    Float: From<T> + PartialOrd<T>,
    for<'a> T: ExactFrom<&'a Float> + RoundingFrom<&'a Float>,
{
    emulate_float_to_float_fn(Float::trigamma_prec, x)
}

/// Computes $\psi'(x)$, the trigamma function, of a [`Rational`], returning the result as a
/// primitive float.
///
/// $\psi'(x)$ is the derivative of the digamma function $\psi(x) = \Gamma'(x)/\Gamma(x)$, and the
/// second derivative of $\ln |\Gamma(x)|$. It is the sum of $1/(x+j)^2$ for all nonnegative
/// integers $j$, so it is positive. It has poles at $0, -1, -2, \ldots$, and it goes to $\infty$ on
/// both sides of them. $\psi'(x+1) = \psi'(x)-1/x^2$.
///
/// $$
/// f(x) = \psi'(x)+\varepsilon.
/// $$
/// - If $\psi'(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
/// - If $\psi'(x)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
///   |\psi'(x)|\rfloor-p}$, where $p$ is the precision of the output (typically 24 if `T` is a
///   [`f32`] and 53 if `T` is a [`f64`], but less if the output is subnormal).
///
/// Special cases:
/// - $f(0)=\infty$
/// - $f(x)=\infty$ if $x$ is a negative integer
///
/// The result is $\infty$ if $x$ is so close to zero that $1/x^2$ is too large for `T`.
///
/// See the [`Float::trigamma_rational_prec_round`] documentation for information on termination.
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
/// use malachite_base::num::basic::traits::{Infinity, NegativeOne, Zero};
/// use malachite_base::num::float::NiceFloat;
/// use malachite_float::float::gamma::trigamma::primitive_float_trigamma_rational;
/// use malachite_q::Rational;
///
/// assert_eq!(
///     NiceFloat(primitive_float_trigamma_rational::<f64>(&Rational::ZERO)),
///     NiceFloat(f64::INFINITY)
/// );
/// assert_eq!(
///     NiceFloat(primitive_float_trigamma_rational::<f64>(
///         &Rational::from_unsigneds(1u8, 3)
///     )),
///     NiceFloat(10.095597125427094)
/// );
/// assert_eq!(
///     NiceFloat(primitive_float_trigamma_rational::<f64>(
///         &Rational::NEGATIVE_ONE
///     )),
///     NiceFloat(f64::INFINITY)
/// );
/// assert_eq!(
///     NiceFloat(primitive_float_trigamma_rational::<f64>(&Rational::from(5))),
///     NiceFloat(0.22132295573711533)
/// );
/// ```
#[inline]
#[allow(clippy::type_repetition_in_bounds)]
pub fn primitive_float_trigamma_rational<T: PrimitiveFloat>(x: &Rational) -> T
where
    Float: PartialOrd<T>,
    for<'a> T: ExactFrom<&'a Float> + RoundingFrom<&'a Float>,
{
    emulate_rational_to_float_fn(Float::trigamma_rational_prec_ref, x)
}
