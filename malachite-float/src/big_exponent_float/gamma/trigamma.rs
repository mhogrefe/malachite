// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::big_exponent_float::gamma::polygamma::{polygamma_helper, polygamma_rational_helper};
use core::cmp::Ordering;
use core::mem::swap;
use malachite_base::num::basic::traits::One;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::natural::Natural;
use malachite_q::Rational;

// The trigamma function is the polygamma function psi_1.
//
// This is equivalent to `trigammaPrecRound` from `AzBigExpFloat/Polygamma.lean`, Azurite, except
// that it has no fuel.
#[inline]
fn trigamma_helper(
    x: &BigExponentFloat,
    prec: u64,
    rm: RoundingMode,
) -> (BigExponentFloat, Ordering) {
    polygamma_helper(x, &Natural::ONE, prec, rm)
}

// This is equivalent to `trigammaRatPrecRound` from `AzBigExpFloat/PolygammaRat.lean`, Azurite,
// except that it has no fuel.
#[inline]
fn trigamma_rational_helper(
    q: &Rational,
    prec: u64,
    rm: RoundingMode,
) -> (BigExponentFloat, Ordering) {
    polygamma_rational_helper(q, &Natural::ONE, prec, rm)
}

impl BigExponentFloat {
    /// Computes $\psi'(x)$, the trigamma function, of a [`BigExponentFloat`], rounding the result
    /// to the specified precision and with the specified rounding mode. The [`BigExponentFloat`] is
    /// taken by value. An [`Ordering`] is also returned, indicating whether the rounded value is
    /// less than, equal to, or greater than the exact value. Although `NaN`s are not comparable to
    /// any [`BigExponentFloat`], whenever this function returns a `NaN` it also returns `Equal`.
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
    /// Special cases:
    /// - $f(\text{NaN},p,m)=\text{NaN}$
    /// - $f(\infty,p,m)=0$
    /// - $f(-\infty,p,m)=\text{NaN}$
    /// - $f(x,p,m)=\infty$ if $x$ is 0 or a negative integer
    ///
    /// Unlike [its `Float` counterpart](crate::Float::trigamma_prec_round), this function never
    /// overflows or underflows.
    ///
    /// The result is correctly rounded. Finding it takes $\psi'(x)$ not to be a rounding boundary,
    /// which is a number with at most `prec + 1` significant bits. Nothing suggests that this ever
    /// fails, but it has only been proven for some $x$, such as the positive integers and the
    /// half-integers, where $\psi'(x)$ is a rational number plus a rational multiple of $\pi^2$.
    /// This function would not terminate if it did fail.
    ///
    /// If you know you'll be using `Nearest`, consider using [`BigExponentFloat::trigamma_prec`]
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is  `max(prec,
    /// self.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` and the result is finite.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::OneHalf;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::BigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let (y, o) = BigExponentFloat::ONE_HALF.trigamma_prec_round(5, Floor);
    /// assert_eq!(y.to_string(), "4.75");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = BigExponentFloat::ONE_HALF.trigamma_prec_round(5, Ceiling);
    /// assert_eq!(y.to_string(), "5.0");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = BigExponentFloat::ONE_HALF.trigamma_prec_round(5, Nearest);
    /// assert_eq!(y.to_string(), "5.0");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = BigExponentFloat::ONE_HALF.trigamma_prec_round(20, Floor);
    /// assert_eq!(y.to_string(), "4.934799");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = BigExponentFloat::ONE_HALF.trigamma_prec_round(20, Ceiling);
    /// assert_eq!(y.to_string(), "4.9348068");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = BigExponentFloat::ONE_HALF.trigamma_prec_round(20, Nearest);
    /// assert_eq!(y.to_string(), "4.934799");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn trigamma_prec_round(self, prec: u64, rm: RoundingMode) -> (Self, Ordering) {
        trigamma_helper(&self, prec, rm)
    }

    /// Computes $\psi'(x)$, the trigamma function, of a [`BigExponentFloat`], rounding the result
    /// to the specified precision and with the specified rounding mode. The [`BigExponentFloat`] is
    /// taken by reference. An [`Ordering`] is also returned, indicating whether the rounded value
    /// is less than, equal to, or greater than the exact value. Although `NaN`s are not comparable
    /// to any [`BigExponentFloat`], whenever this function returns a `NaN` it also returns `Equal`.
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
    /// Special cases:
    /// - $f(\text{NaN},p,m)=\text{NaN}$
    /// - $f(\infty,p,m)=0$
    /// - $f(-\infty,p,m)=\text{NaN}$
    /// - $f(x,p,m)=\infty$ if $x$ is 0 or a negative integer
    ///
    /// Unlike [its `Float` counterpart](crate::Float::trigamma_prec_round), this function never
    /// overflows or underflows.
    ///
    /// The result is correctly rounded. Finding it takes $\psi'(x)$ not to be a rounding boundary,
    /// which is a number with at most `prec + 1` significant bits. Nothing suggests that this ever
    /// fails, but it has only been proven for some $x$, such as the positive integers and the
    /// half-integers, where $\psi'(x)$ is a rational number plus a rational multiple of $\pi^2$.
    /// This function would not terminate if it did fail.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::trigamma_prec_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is  `max(prec,
    /// self.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` and the result is finite.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::OneHalf;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::BigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let (y, o) = BigExponentFloat::ONE_HALF.trigamma_prec_round_ref(5, Floor);
    /// assert_eq!(y.to_string(), "4.75");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = BigExponentFloat::ONE_HALF.trigamma_prec_round_ref(5, Ceiling);
    /// assert_eq!(y.to_string(), "5.0");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = BigExponentFloat::ONE_HALF.trigamma_prec_round_ref(5, Nearest);
    /// assert_eq!(y.to_string(), "5.0");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = BigExponentFloat::ONE_HALF.trigamma_prec_round_ref(20, Floor);
    /// assert_eq!(y.to_string(), "4.934799");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = BigExponentFloat::ONE_HALF.trigamma_prec_round_ref(20, Ceiling);
    /// assert_eq!(y.to_string(), "4.9348068");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = BigExponentFloat::ONE_HALF.trigamma_prec_round_ref(20, Nearest);
    /// assert_eq!(y.to_string(), "4.934799");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn trigamma_prec_round_ref(&self, prec: u64, rm: RoundingMode) -> (Self, Ordering) {
        trigamma_helper(self, prec, rm)
    }

    /// Computes $\psi'(x)$, the trigamma function, of a [`BigExponentFloat`] in place, rounding the
    /// result to the specified precision and with the specified rounding mode. An [`Ordering`] is
    /// returned, indicating whether the rounded value is less than, equal to, or greater than the
    /// exact value. Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever this
    /// function sets the [`BigExponentFloat`] to `NaN` it also returns `Equal`.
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
    /// See the [`BigExponentFloat::trigamma_prec_round`] documentation for information on special
    /// cases, running time, and termination.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::trigamma_prec_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is  `max(prec,
    /// self.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` and the result is finite.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::OneHalf;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::BigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let mut x = BigExponentFloat::ONE_HALF;
    /// assert_eq!(x.trigamma_prec_round_assign(5, Floor), Less);
    /// assert_eq!(x.to_string(), "4.75");
    ///
    /// let mut x = BigExponentFloat::ONE_HALF;
    /// assert_eq!(x.trigamma_prec_round_assign(5, Ceiling), Greater);
    /// assert_eq!(x.to_string(), "5.0");
    ///
    /// let mut x = BigExponentFloat::ONE_HALF;
    /// assert_eq!(x.trigamma_prec_round_assign(5, Nearest), Greater);
    /// assert_eq!(x.to_string(), "5.0");
    ///
    /// let mut x = BigExponentFloat::ONE_HALF;
    /// assert_eq!(x.trigamma_prec_round_assign(20, Floor), Less);
    /// assert_eq!(x.to_string(), "4.934799");
    ///
    /// let mut x = BigExponentFloat::ONE_HALF;
    /// assert_eq!(x.trigamma_prec_round_assign(20, Ceiling), Greater);
    /// assert_eq!(x.to_string(), "4.9348068");
    ///
    /// let mut x = BigExponentFloat::ONE_HALF;
    /// assert_eq!(x.trigamma_prec_round_assign(20, Nearest), Less);
    /// assert_eq!(x.to_string(), "4.934799");
    /// ```
    #[inline]
    pub fn trigamma_prec_round_assign(&mut self, prec: u64, rm: RoundingMode) -> Ordering {
        let (mut g, o) = trigamma_helper(self, prec, rm);
        swap(self, &mut g);
        o
    }

    /// Computes $\psi'(x)$, the trigamma function, of a [`BigExponentFloat`], rounding the result
    /// to the nearest value of the specified precision. The [`BigExponentFloat`] is taken by value.
    /// An [`Ordering`] is also returned, indicating whether the rounded value is less than, equal
    /// to, or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`BigExponentFloat`], whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// $\psi'(x)$ is the derivative of the digamma function $\psi(x) = \Gamma'(x)/\Gamma(x)$, and
    /// the second derivative of $\ln |\Gamma(x)|$. It is the sum of $1/(x+j)^2$ for all nonnegative
    /// integers $j$, so it is positive. It has poles at $0, -1, -2, \ldots$, and it goes to
    /// $\infty$ on both sides of them. $\psi'(x+1) = \psi'(x)-1/x^2$.
    ///
    /// If the value is equidistant from two [`BigExponentFloat`]s with the specified precision, the
    /// [`BigExponentFloat`] with fewer 1s in its binary expansion is chosen. See [`RoundingMode`]
    /// for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,p) = \psi'(x)+\varepsilon.
    /// $$
    /// - If $\psi'(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be
    ///   0.
    /// - If $\psi'(x)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\psi'(x)|\rfloor-p}$.
    ///
    /// Special cases:
    /// - $f(\text{NaN},p)=\text{NaN}$
    /// - $f(\infty,p)=0$
    /// - $f(-\infty,p)=\text{NaN}$
    /// - $f(x,p)=\infty$ if $x$ is 0 or a negative integer
    ///
    /// Unlike [its `Float` counterpart](crate::Float::trigamma_prec_round), this function never
    /// overflows or underflows.
    ///
    /// The result is correctly rounded. Finding it takes $\psi'(x)$ not to be a rounding boundary,
    /// which is a number with at most `prec + 1` significant bits. Nothing suggests that this ever
    /// fails, but it has only been proven for some $x$, such as the positive integers and the
    /// half-integers, where $\psi'(x)$ is a rational number plus a rational multiple of $\pi^2$.
    /// This function would not terminate if it did fail.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::trigamma_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is  `max(prec,
    /// self.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::OneHalf;
    /// use malachite_float::BigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let (y, o) = BigExponentFloat::ONE_HALF.trigamma_prec(5);
    /// assert_eq!(y.to_string(), "5.0");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = BigExponentFloat::ONE_HALF.trigamma_prec(20);
    /// assert_eq!(y.to_string(), "4.934799");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = BigExponentFloat::from(1.0e9).trigamma_prec(20);
    /// assert_eq!(y.to_string(), "1.000000e-9");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn trigamma_prec(self, prec: u64) -> (Self, Ordering) {
        self.trigamma_prec_round(prec, Nearest)
    }

    /// Computes $\psi'(x)$, the trigamma function, of a [`BigExponentFloat`], rounding the result
    /// to the nearest value of the specified precision. The [`BigExponentFloat`] is taken by
    /// reference. An [`Ordering`] is also returned, indicating whether the rounded value is less
    /// than, equal to, or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`BigExponentFloat`], whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// $\psi'(x)$ is the derivative of the digamma function $\psi(x) = \Gamma'(x)/\Gamma(x)$, and
    /// the second derivative of $\ln |\Gamma(x)|$. It is the sum of $1/(x+j)^2$ for all nonnegative
    /// integers $j$, so it is positive. It has poles at $0, -1, -2, \ldots$, and it goes to
    /// $\infty$ on both sides of them. $\psi'(x+1) = \psi'(x)-1/x^2$.
    ///
    /// If the value is equidistant from two [`BigExponentFloat`]s with the specified precision, the
    /// [`BigExponentFloat`] with fewer 1s in its binary expansion is chosen. See [`RoundingMode`]
    /// for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,p) = \psi'(x)+\varepsilon.
    /// $$
    /// - If $\psi'(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be
    ///   0.
    /// - If $\psi'(x)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\psi'(x)|\rfloor-p}$.
    ///
    /// Special cases:
    /// - $f(\text{NaN},p)=\text{NaN}$
    /// - $f(\infty,p)=0$
    /// - $f(-\infty,p)=\text{NaN}$
    /// - $f(x,p)=\infty$ if $x$ is 0 or a negative integer
    ///
    /// Unlike [its `Float` counterpart](crate::Float::trigamma_prec_round), this function never
    /// overflows or underflows.
    ///
    /// The result is correctly rounded. Finding it takes $\psi'(x)$ not to be a rounding boundary,
    /// which is a number with at most `prec + 1` significant bits. Nothing suggests that this ever
    /// fails, but it has only been proven for some $x$, such as the positive integers and the
    /// half-integers, where $\psi'(x)$ is a rational number plus a rational multiple of $\pi^2$.
    /// This function would not terminate if it did fail.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::trigamma_prec_round_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is  `max(prec,
    /// self.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::OneHalf;
    /// use malachite_float::BigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let (y, o) = BigExponentFloat::ONE_HALF.trigamma_prec_ref(5);
    /// assert_eq!(y.to_string(), "5.0");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = BigExponentFloat::ONE_HALF.trigamma_prec_ref(20);
    /// assert_eq!(y.to_string(), "4.934799");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = BigExponentFloat::from(1.0e9).trigamma_prec_ref(20);
    /// assert_eq!(y.to_string(), "1.000000e-9");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn trigamma_prec_ref(&self, prec: u64) -> (Self, Ordering) {
        self.trigamma_prec_round_ref(prec, Nearest)
    }

    /// Computes $\psi'(x)$, the trigamma function, of a [`BigExponentFloat`] in place, rounding the
    /// result to the nearest value of the specified precision. An [`Ordering`] is returned,
    /// indicating whether the rounded value is less than, equal to, or greater than the exact
    /// value. Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever this
    /// function sets the [`BigExponentFloat`] to `NaN` it also returns `Equal`.
    ///
    /// $\psi'(x)$ is the derivative of the digamma function $\psi(x) = \Gamma'(x)/\Gamma(x)$, and
    /// the second derivative of $\ln |\Gamma(x)|$. It is the sum of $1/(x+j)^2$ for all nonnegative
    /// integers $j$, so it is positive. It has poles at $0, -1, -2, \ldots$, and it goes to
    /// $\infty$ on both sides of them. $\psi'(x+1) = \psi'(x)-1/x^2$.
    ///
    /// If the value is equidistant from two [`BigExponentFloat`]s with the specified precision, the
    /// [`BigExponentFloat`] with fewer 1s in its binary expansion is chosen. See [`RoundingMode`]
    /// for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets \psi'(x)+\varepsilon.
    /// $$
    /// - If $\psi'(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be
    ///   0.
    /// - If $\psi'(x)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\psi'(x)|\rfloor-p}$.
    ///
    /// See the [`BigExponentFloat::trigamma_prec_round`] documentation for information on special
    /// cases, running time, and termination.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::trigamma_prec_round_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is  `max(prec,
    /// self.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::OneHalf;
    /// use malachite_float::BigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let mut x = BigExponentFloat::ONE_HALF;
    /// assert_eq!(x.trigamma_prec_assign(5), Greater);
    /// assert_eq!(x.to_string(), "5.0");
    ///
    /// let mut x = BigExponentFloat::ONE_HALF;
    /// assert_eq!(x.trigamma_prec_assign(20), Less);
    /// assert_eq!(x.to_string(), "4.934799");
    ///
    /// let mut x = BigExponentFloat::from(1.0e9);
    /// assert_eq!(x.trigamma_prec_assign(20), Greater);
    /// assert_eq!(x.to_string(), "1.000000e-9");
    /// ```
    #[inline]
    pub fn trigamma_prec_assign(&mut self, prec: u64) -> Ordering {
        self.trigamma_prec_round_assign(prec, Nearest)
    }

    /// Computes $\psi'(x)$, the trigamma function, of a [`Rational`], rounding the result to the
    /// specified precision and with the specified rounding mode and returning the result as a
    /// [`BigExponentFloat`]. The [`Rational`] is taken by value. An [`Ordering`] is also returned,
    /// indicating whether the rounded value is less than, equal to, or greater than the exact
    /// value. Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever this
    /// function returns a `NaN` it also returns `Equal`.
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
    /// Special cases:
    /// - $f(x,p,m)=\infty$ if $x$ is 0 or a negative integer
    ///
    /// Unlike [its `Float` counterpart](crate::Float::trigamma_rational_prec_round), this function
    /// never overflows or underflows.
    ///
    /// The result is correctly rounded. Finding it takes $\psi'(x)$ not to be a rounding boundary,
    /// which is a number with at most `prec + 1` significant bits. Nothing suggests that this ever
    /// fails, but it has only been proven for some $x$, such as the positive integers and the
    /// half-integers, where $\psi'(x)$ is a rational number plus a rational multiple of $\pi^2$.
    /// This function would not terminate if it did fail.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::trigamma_rational_prec`] instead.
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
    /// use malachite_float::BigExponentFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let (y, o) = BigExponentFloat::trigamma_rational_prec_round(
    ///     Rational::from_unsigneds(1u8, 3),
    ///     5,
    ///     Floor,
    /// );
    /// assert_eq!(y.to_string(), "10.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = BigExponentFloat::trigamma_rational_prec_round(
    ///     Rational::from_unsigneds(1u8, 3),
    ///     5,
    ///     Ceiling,
    /// );
    /// assert_eq!(y.to_string(), "10.5");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = BigExponentFloat::trigamma_rational_prec_round(
    ///     Rational::from_unsigneds(1u8, 3),
    ///     5,
    ///     Nearest,
    /// );
    /// assert_eq!(y.to_string(), "10.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = BigExponentFloat::trigamma_rational_prec_round(
    ///     Rational::from_unsigneds(1u8, 3),
    ///     20,
    ///     Floor,
    /// );
    /// assert_eq!(y.to_string(), "10.095596");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = BigExponentFloat::trigamma_rational_prec_round(
    ///     Rational::from_unsigneds(1u8, 3),
    ///     20,
    ///     Ceiling,
    /// );
    /// assert_eq!(y.to_string(), "10.09561");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = BigExponentFloat::trigamma_rational_prec_round(
    ///     Rational::from_unsigneds(1u8, 3),
    ///     20,
    ///     Nearest,
    /// );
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
        trigamma_rational_helper(&x, prec, rm)
    }

    /// Computes $\psi'(x)$, the trigamma function, of a [`Rational`], rounding the result to the
    /// specified precision and with the specified rounding mode and returning the result as a
    /// [`BigExponentFloat`]. The [`Rational`] is taken by reference. An [`Ordering`] is also
    /// returned, indicating whether the rounded value is less than, equal to, or greater than the
    /// exact value. Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever this
    /// function returns a `NaN` it also returns `Equal`.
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
    /// Special cases:
    /// - $f(x,p,m)=\infty$ if $x$ is 0 or a negative integer
    ///
    /// Unlike [its `Float` counterpart](crate::Float::trigamma_rational_prec_round), this function
    /// never overflows or underflows.
    ///
    /// The result is correctly rounded. Finding it takes $\psi'(x)$ not to be a rounding boundary,
    /// which is a number with at most `prec + 1` significant bits. Nothing suggests that this ever
    /// fails, but it has only been proven for some $x$, such as the positive integers and the
    /// half-integers, where $\psi'(x)$ is a rational number plus a rational multiple of $\pi^2$.
    /// This function would not terminate if it did fail.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::trigamma_rational_prec_ref`] instead.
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
    /// use malachite_float::BigExponentFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let (y, o) = BigExponentFloat::trigamma_rational_prec_round_ref(
    ///     &Rational::from_unsigneds(1u8, 3),
    ///     5,
    ///     Floor,
    /// );
    /// assert_eq!(y.to_string(), "10.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = BigExponentFloat::trigamma_rational_prec_round_ref(
    ///     &Rational::from_unsigneds(1u8, 3),
    ///     5,
    ///     Ceiling,
    /// );
    /// assert_eq!(y.to_string(), "10.5");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = BigExponentFloat::trigamma_rational_prec_round_ref(
    ///     &Rational::from_unsigneds(1u8, 3),
    ///     5,
    ///     Nearest,
    /// );
    /// assert_eq!(y.to_string(), "10.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = BigExponentFloat::trigamma_rational_prec_round_ref(
    ///     &Rational::from_unsigneds(1u8, 3),
    ///     20,
    ///     Floor,
    /// );
    /// assert_eq!(y.to_string(), "10.095596");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = BigExponentFloat::trigamma_rational_prec_round_ref(
    ///     &Rational::from_unsigneds(1u8, 3),
    ///     20,
    ///     Ceiling,
    /// );
    /// assert_eq!(y.to_string(), "10.09561");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = BigExponentFloat::trigamma_rational_prec_round_ref(
    ///     &Rational::from_unsigneds(1u8, 3),
    ///     20,
    ///     Nearest,
    /// );
    /// assert_eq!(y.to_string(), "10.095596");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn trigamma_rational_prec_round_ref(
        x: &Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        trigamma_rational_helper(x, prec, rm)
    }

    /// Computes $\psi'(x)$, the trigamma function, of a [`Rational`], rounding the result to the
    /// nearest value of the specified precision and returning the result as a [`BigExponentFloat`].
    /// The [`Rational`] is taken by value. An [`Ordering`] is also returned, indicating whether the
    /// rounded value is less than, equal to, or greater than the exact value. Although `NaN`s are
    /// not comparable to any [`BigExponentFloat`], whenever this function returns a `NaN` it also
    /// returns `Equal`.
    ///
    /// $\psi'(x)$ is the derivative of the digamma function $\psi(x) = \Gamma'(x)/\Gamma(x)$, and
    /// the second derivative of $\ln |\Gamma(x)|$. It is the sum of $1/(x+j)^2$ for all nonnegative
    /// integers $j$, so it is positive. It has poles at $0, -1, -2, \ldots$, and it goes to
    /// $\infty$ on both sides of them. $\psi'(x+1) = \psi'(x)-1/x^2$.
    ///
    /// If the value is equidistant from two [`BigExponentFloat`]s with the specified precision, the
    /// [`BigExponentFloat`] with fewer 1s in its binary expansion is chosen. See [`RoundingMode`]
    /// for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,p) = \psi'(x)+\varepsilon.
    /// $$
    /// - If $\psi'(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be
    ///   0.
    /// - If $\psi'(x)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\psi'(x)|\rfloor-p}$.
    ///
    /// Special cases:
    /// - $f(x,p)=\infty$ if $x$ is 0 or a negative integer
    ///
    /// Unlike [its `Float` counterpart](crate::Float::trigamma_rational_prec_round), this function
    /// never overflows or underflows.
    ///
    /// The result is correctly rounded. Finding it takes $\psi'(x)$ not to be a rounding boundary,
    /// which is a number with at most `prec + 1` significant bits. Nothing suggests that this ever
    /// fails, but it has only been proven for some $x$, such as the positive integers and the
    /// half-integers, where $\psi'(x)$ is a rational number plus a rational multiple of $\pi^2$.
    /// This function would not terminate if it did fail.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::trigamma_rational_prec_round`] instead.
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
    /// use malachite_float::BigExponentFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let (y, o) = BigExponentFloat::trigamma_rational_prec(Rational::from_unsigneds(1u8, 3), 5);
    /// assert_eq!(y.to_string(), "10.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = BigExponentFloat::trigamma_rational_prec(Rational::from_unsigneds(1u8, 3), 20);
    /// assert_eq!(y.to_string(), "10.095596");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn trigamma_rational_prec(x: Rational, prec: u64) -> (Self, Ordering) {
        Self::trigamma_rational_prec_round(x, prec, Nearest)
    }

    /// Computes $\psi'(x)$, the trigamma function, of a [`Rational`], rounding the result to the
    /// nearest value of the specified precision and returning the result as a [`BigExponentFloat`].
    /// The [`Rational`] is taken by reference. An [`Ordering`] is also returned, indicating whether
    /// the rounded value is less than, equal to, or greater than the exact value. Although `NaN`s
    /// are not comparable to any [`BigExponentFloat`], whenever this function returns a `NaN` it
    /// also returns `Equal`.
    ///
    /// $\psi'(x)$ is the derivative of the digamma function $\psi(x) = \Gamma'(x)/\Gamma(x)$, and
    /// the second derivative of $\ln |\Gamma(x)|$. It is the sum of $1/(x+j)^2$ for all nonnegative
    /// integers $j$, so it is positive. It has poles at $0, -1, -2, \ldots$, and it goes to
    /// $\infty$ on both sides of them. $\psi'(x+1) = \psi'(x)-1/x^2$.
    ///
    /// If the value is equidistant from two [`BigExponentFloat`]s with the specified precision, the
    /// [`BigExponentFloat`] with fewer 1s in its binary expansion is chosen. See [`RoundingMode`]
    /// for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,p) = \psi'(x)+\varepsilon.
    /// $$
    /// - If $\psi'(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be
    ///   0.
    /// - If $\psi'(x)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\psi'(x)|\rfloor-p}$.
    ///
    /// Special cases:
    /// - $f(x,p)=\infty$ if $x$ is 0 or a negative integer
    ///
    /// Unlike [its `Float` counterpart](crate::Float::trigamma_rational_prec_round), this function
    /// never overflows or underflows.
    ///
    /// The result is correctly rounded. Finding it takes $\psi'(x)$ not to be a rounding boundary,
    /// which is a number with at most `prec + 1` significant bits. Nothing suggests that this ever
    /// fails, but it has only been proven for some $x$, such as the positive integers and the
    /// half-integers, where $\psi'(x)$ is a rational number plus a rational multiple of $\pi^2$.
    /// This function would not terminate if it did fail.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::trigamma_rational_prec_round_ref`] instead.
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
    /// use malachite_float::BigExponentFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let (y, o) =
    ///     BigExponentFloat::trigamma_rational_prec_ref(&Rational::from_unsigneds(1u8, 3), 5);
    /// assert_eq!(y.to_string(), "10.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) =
    ///     BigExponentFloat::trigamma_rational_prec_ref(&Rational::from_unsigneds(1u8, 3), 20);
    /// assert_eq!(y.to_string(), "10.095596");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn trigamma_rational_prec_ref(x: &Rational, prec: u64) -> (Self, Ordering) {
        Self::trigamma_rational_prec_round_ref(x, prec, Nearest)
    }
}
