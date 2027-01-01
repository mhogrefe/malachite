// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::big_exponent_float::gamma::pochhammer::{
    pochhammer_prec_round_helper, pochhammer_rational_prec_round_helper,
};
use core::cmp::Ordering;
use malachite_base::num::arithmetic::traits::Parity;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::natural::Natural;
use malachite_q::Rational;

// The falling factorial x(x - 1)...(x - n + 1) is (-1)^n * (-x)_n, where (-x)_n is Pochhammer's
// symbol.
//
// This is equivalent to `fallingFactorialPrecRound` from `AzBigExpFloat/FallingFactorial.lean`,
// Azurite, except that it has no fuel.
fn falling_factorial_prec_round_helper(
    x: &BigExponentFloat,
    n: &Natural,
    prec: u64,
    rm: RoundingMode,
) -> (BigExponentFloat, Ordering) {
    let minus_x = -x;
    if n.even() {
        pochhammer_prec_round_helper(&minus_x, n, prec, rm)
    } else {
        let (y, o) = pochhammer_prec_round_helper(&minus_x, n, prec, -rm);
        (-y, o.reverse())
    }
}

// This is equivalent to `fallingFactorialRatPrecRound` from `AzBigExpFloat/FallingFactorial.lean`,
// Azurite, except that it has no fuel.
fn falling_factorial_rational_prec_round_helper(
    x: &Rational,
    n: &Natural,
    prec: u64,
    rm: RoundingMode,
) -> (BigExponentFloat, Ordering) {
    let minus_x = -x;
    if n.even() {
        pochhammer_rational_prec_round_helper(&minus_x, n, prec, rm)
    } else {
        let (y, o) = pochhammer_rational_prec_round_helper(&minus_x, n, prec, -rm);
        (-y, o.reverse())
    }
}

impl BigExponentFloat {
    /// Computes the falling factorial $x^{\underline{n}}$ of a [`BigExponentFloat`] $x$ and a
    /// [`Natural`] $n$, rounding the result to the specified precision and with the specified
    /// rounding mode. The [`BigExponentFloat`] and the [`Natural`] are both taken by value. An
    /// [`Ordering`] is also returned, indicating whether the rounded value is less than, equal to,
    /// or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`BigExponentFloat`], whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,n,p,m) = x^{\underline{n}}+\varepsilon.
    /// $$
    /// - If $x^{\underline{n}}$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $x^{\underline{n}}$ is finite and nonzero, and $m$ is not `Nearest`, then
    ///   $|\varepsilon| < 2^{\lfloor\log_2 |x^{\underline{n}}|\rfloor-p+1}$.
    /// - If $x^{\underline{n}}$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon|
    ///   \leq 2^{\lfloor\log_2 |x^{\underline{n}}|\rfloor-p}$.
    ///
    /// The falling factorial is
    /// $$
    /// x^{\underline{n}} = \prod_{j=0}^{n-1}(x-j) = x(x-1)\cdots(x-n+1),
    /// $$
    /// which is $(-1)^n(-x)_n$, where $(y)_n$ is Pochhammer's symbol; see
    /// [`BigExponentFloat::pochhammer_prec_round`]. The result is rounded only once.
    ///
    /// Special cases:
    /// - $f(\text{NaN},n,p,m)=\text{NaN}$
    /// - $f(x,0,p,m)=1$ if $x$ is not `NaN`
    /// - $f(\infty,n,p,m)=\infty$ if $n>0$
    /// - $f(-\infty,n,p,m)=\infty$ if $n$ is even and $n>0$, and $-\infty$ if $n$ is odd
    /// - $f(x,n,p,m)=0$ if $x$ is an integer and $0\leq x<n$
    ///
    /// The time that this function takes depends on the number of bits of $n$, but not otherwise on
    /// how large $n$ is. The result is correctly rounded, and this function always terminates: the
    /// cases where the result has few bits are found exactly.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::falling_factorial_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(m) = O(m^3 \log m)$
    ///
    /// $M(m) = O(m^2 \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $m$ is `max(prec, self.significant_bits(),
    /// n.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with the specified precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::BigExponentFloat;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = BigExponentFloat::from_str("3.3").unwrap();
    /// let n = Natural::from(10u32);
    ///
    /// let (y, o) = x.clone().falling_factorial_prec_round(n.clone(), 5, Floor);
    /// assert_eq!(y.to_string(), "960.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x
    ///     .clone()
    ///     .falling_factorial_prec_round(n.clone(), 20, Ceiling);
    /// assert_eq!(y.to_string(), "963.04590");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.falling_factorial_prec_round(n, 20, Nearest);
    /// assert_eq!(y.to_string(), "963.0449");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn falling_factorial_prec_round(
        self,
        n: Natural,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        falling_factorial_prec_round_helper(&self, &n, prec, rm)
    }

    /// Computes the falling factorial $x^{\underline{n}}$ of a [`BigExponentFloat`] $x$ and a
    /// [`Natural`] $n$, rounding the result to the specified precision and with the specified
    /// rounding mode. The [`BigExponentFloat`] is taken by value and the [`Natural`] by reference.
    /// An [`Ordering`] is also returned, indicating whether the rounded value is less than, equal
    /// to, or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`BigExponentFloat`], whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,n,p,m) = x^{\underline{n}}+\varepsilon.
    /// $$
    /// - If $x^{\underline{n}}$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $x^{\underline{n}}$ is finite and nonzero, and $m$ is not `Nearest`, then
    ///   $|\varepsilon| < 2^{\lfloor\log_2 |x^{\underline{n}}|\rfloor-p+1}$.
    /// - If $x^{\underline{n}}$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon|
    ///   \leq 2^{\lfloor\log_2 |x^{\underline{n}}|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::falling_factorial_prec_round`] for the definition of the falling
    /// factorial and the special cases.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::falling_factorial_prec_val_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(m) = O(m^3 \log m)$
    ///
    /// $M(m) = O(m^2 \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $m$ is `max(prec, self.significant_bits(),
    /// n.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with the specified precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::BigExponentFloat;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = BigExponentFloat::from_str("3.3").unwrap();
    /// let n = Natural::from(10u32);
    ///
    /// let (y, o) = x.clone().falling_factorial_prec_round_val_ref(&n, 5, Floor);
    /// assert_eq!(y.to_string(), "960.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x
    ///     .clone()
    ///     .falling_factorial_prec_round_val_ref(&n, 20, Ceiling);
    /// assert_eq!(y.to_string(), "963.04590");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.falling_factorial_prec_round_val_ref(&n, 20, Nearest);
    /// assert_eq!(y.to_string(), "963.0449");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn falling_factorial_prec_round_val_ref(
        self,
        n: &Natural,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        falling_factorial_prec_round_helper(&self, n, prec, rm)
    }

    /// Computes the falling factorial $x^{\underline{n}}$ of a [`BigExponentFloat`] $x$ and a
    /// [`Natural`] $n$, rounding the result to the specified precision and with the specified
    /// rounding mode. The [`BigExponentFloat`] is taken by reference and the [`Natural`] by value.
    /// An [`Ordering`] is also returned, indicating whether the rounded value is less than, equal
    /// to, or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`BigExponentFloat`], whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,n,p,m) = x^{\underline{n}}+\varepsilon.
    /// $$
    /// - If $x^{\underline{n}}$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $x^{\underline{n}}$ is finite and nonzero, and $m$ is not `Nearest`, then
    ///   $|\varepsilon| < 2^{\lfloor\log_2 |x^{\underline{n}}|\rfloor-p+1}$.
    /// - If $x^{\underline{n}}$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon|
    ///   \leq 2^{\lfloor\log_2 |x^{\underline{n}}|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::falling_factorial_prec_round`] for the definition of the falling
    /// factorial and the special cases.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::falling_factorial_prec_ref_val`] instead.
    ///
    /// # Worst-case complexity
    /// $T(m) = O(m^3 \log m)$
    ///
    /// $M(m) = O(m^2 \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $m$ is `max(prec, self.significant_bits(),
    /// n.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with the specified precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::BigExponentFloat;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = BigExponentFloat::from_str("3.3").unwrap();
    /// let n = Natural::from(10u32);
    ///
    /// let (y, o) = x.falling_factorial_prec_round_ref_val(n.clone(), 5, Floor);
    /// assert_eq!(y.to_string(), "960.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.falling_factorial_prec_round_ref_val(n.clone(), 20, Ceiling);
    /// assert_eq!(y.to_string(), "963.04590");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.falling_factorial_prec_round_ref_val(n, 20, Nearest);
    /// assert_eq!(y.to_string(), "963.0449");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn falling_factorial_prec_round_ref_val(
        &self,
        n: Natural,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        falling_factorial_prec_round_helper(self, &n, prec, rm)
    }

    /// Computes the falling factorial $x^{\underline{n}}$ of a [`BigExponentFloat`] $x$ and a
    /// [`Natural`] $n$, rounding the result to the specified precision and with the specified
    /// rounding mode. The [`BigExponentFloat`] and the [`Natural`] are both taken by reference. An
    /// [`Ordering`] is also returned, indicating whether the rounded value is less than, equal to,
    /// or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`BigExponentFloat`], whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,n,p,m) = x^{\underline{n}}+\varepsilon.
    /// $$
    /// - If $x^{\underline{n}}$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $x^{\underline{n}}$ is finite and nonzero, and $m$ is not `Nearest`, then
    ///   $|\varepsilon| < 2^{\lfloor\log_2 |x^{\underline{n}}|\rfloor-p+1}$.
    /// - If $x^{\underline{n}}$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon|
    ///   \leq 2^{\lfloor\log_2 |x^{\underline{n}}|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::falling_factorial_prec_round`] for the definition of the falling
    /// factorial and the special cases.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::falling_factorial_prec_ref_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(m) = O(m^3 \log m)$
    ///
    /// $M(m) = O(m^2 \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $m$ is `max(prec, self.significant_bits(),
    /// n.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with the specified precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::BigExponentFloat;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = BigExponentFloat::from_str("3.3").unwrap();
    /// let n = Natural::from(10u32);
    ///
    /// let (y, o) = x.falling_factorial_prec_round_ref_ref(&n, 5, Floor);
    /// assert_eq!(y.to_string(), "960.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.falling_factorial_prec_round_ref_ref(&n, 20, Ceiling);
    /// assert_eq!(y.to_string(), "963.04590");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.falling_factorial_prec_round_ref_ref(&n, 20, Nearest);
    /// assert_eq!(y.to_string(), "963.0449");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn falling_factorial_prec_round_ref_ref(
        &self,
        n: &Natural,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        falling_factorial_prec_round_helper(self, n, prec, rm)
    }

    /// Replaces a [`BigExponentFloat`] $x$ with the falling factorial $x^{\underline{n}}$, where
    /// $n$ is a [`Natural`], rounding the result to the specified precision and with the specified
    /// rounding mode. The [`Natural`] is taken by value. An [`Ordering`] is returned, indicating
    /// whether the rounded value is less than, equal to, or greater than the exact value. Although
    /// `NaN`s are not comparable to any [`BigExponentFloat`], whenever this function sets the
    /// [`BigExponentFloat`] to `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets x^{\underline{n}}+\varepsilon.
    /// $$
    /// - If $x^{\underline{n}}$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $x^{\underline{n}}$ is finite and nonzero, and $m$ is not `Nearest`, then
    ///   $|\varepsilon| < 2^{\lfloor\log_2 |x^{\underline{n}}|\rfloor-p+1}$.
    /// - If $x^{\underline{n}}$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon|
    ///   \leq 2^{\lfloor\log_2 |x^{\underline{n}}|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::falling_factorial_prec_round`] for the definition of the falling
    /// factorial and the special cases.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::falling_factorial_prec_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(m) = O(m^3 \log m)$
    ///
    /// $M(m) = O(m^2 \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $m$ is `max(prec, self.significant_bits(),
    /// n.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with the specified precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::BigExponentFloat;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let n = Natural::from(10u32);
    ///
    /// let mut x = BigExponentFloat::from_str("3.3").unwrap();
    /// assert_eq!(
    ///     x.falling_factorial_prec_round_assign(n.clone(), 5, Floor),
    ///     Less
    /// );
    /// assert_eq!(x.to_string(), "960.0");
    ///
    /// let mut x = BigExponentFloat::from_str("3.3").unwrap();
    /// assert_eq!(
    ///     x.falling_factorial_prec_round_assign(n.clone(), 20, Ceiling),
    ///     Greater
    /// );
    /// assert_eq!(x.to_string(), "963.04590");
    ///
    /// let mut x = BigExponentFloat::from_str("3.3").unwrap();
    /// assert_eq!(x.falling_factorial_prec_round_assign(n, 20, Nearest), Less);
    /// assert_eq!(x.to_string(), "963.0449");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn falling_factorial_prec_round_assign(
        &mut self,
        n: Natural,
        prec: u64,
        rm: RoundingMode,
    ) -> Ordering {
        let (y, o) = falling_factorial_prec_round_helper(self, &n, prec, rm);
        *self = y;
        o
    }

    /// Replaces a [`BigExponentFloat`] $x$ with the falling factorial $x^{\underline{n}}$, where
    /// $n$ is a [`Natural`], rounding the result to the specified precision and with the specified
    /// rounding mode. The [`Natural`] is taken by reference. An [`Ordering`] is returned,
    /// indicating whether the rounded value is less than, equal to, or greater than the exact
    /// value. Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever this
    /// function sets the [`BigExponentFloat`] to `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets x^{\underline{n}}+\varepsilon.
    /// $$
    /// - If $x^{\underline{n}}$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $x^{\underline{n}}$ is finite and nonzero, and $m$ is not `Nearest`, then
    ///   $|\varepsilon| < 2^{\lfloor\log_2 |x^{\underline{n}}|\rfloor-p+1}$.
    /// - If $x^{\underline{n}}$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon|
    ///   \leq 2^{\lfloor\log_2 |x^{\underline{n}}|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::falling_factorial_prec_round`] for the definition of the falling
    /// factorial and the special cases.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::falling_factorial_prec_assign_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(m) = O(m^3 \log m)$
    ///
    /// $M(m) = O(m^2 \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $m$ is `max(prec, self.significant_bits(),
    /// n.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with the specified precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::BigExponentFloat;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let n = Natural::from(10u32);
    ///
    /// let mut x = BigExponentFloat::from_str("3.3").unwrap();
    /// assert_eq!(
    ///     x.falling_factorial_prec_round_assign_ref(&n, 5, Floor),
    ///     Less
    /// );
    /// assert_eq!(x.to_string(), "960.0");
    ///
    /// let mut x = BigExponentFloat::from_str("3.3").unwrap();
    /// assert_eq!(
    ///     x.falling_factorial_prec_round_assign_ref(&n, 20, Ceiling),
    ///     Greater
    /// );
    /// assert_eq!(x.to_string(), "963.04590");
    ///
    /// let mut x = BigExponentFloat::from_str("3.3").unwrap();
    /// assert_eq!(
    ///     x.falling_factorial_prec_round_assign_ref(&n, 20, Nearest),
    ///     Less
    /// );
    /// assert_eq!(x.to_string(), "963.0449");
    /// ```
    #[inline]
    pub fn falling_factorial_prec_round_assign_ref(
        &mut self,
        n: &Natural,
        prec: u64,
        rm: RoundingMode,
    ) -> Ordering {
        let (y, o) = falling_factorial_prec_round_helper(self, n, prec, rm);
        *self = y;
        o
    }

    /// Computes the falling factorial $x^{\underline{n}}$ of a [`BigExponentFloat`] $x$ and a
    /// [`Natural`] $n$, rounding the result to the nearest value of the specified precision. The
    /// [`BigExponentFloat`] and the [`Natural`] are both taken by value. An [`Ordering`] is also
    /// returned, indicating whether the rounded value is less than, equal to, or greater than the
    /// exact value. Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever this
    /// function returns a `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,n,p) = x^{\underline{n}}+\varepsilon.
    /// $$
    /// - If $x^{\underline{n}}$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $x^{\underline{n}}$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |x^{\underline{n}}|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::falling_factorial_prec_round`] for the definition of the falling
    /// factorial and the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::falling_factorial_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(m) = O(m^3 \log m)$
    ///
    /// $M(m) = O(m^2 \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $m$ is `max(prec, self.significant_bits(),
    /// n.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::BigExponentFloat;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = BigExponentFloat::from_str("3.3").unwrap();
    /// let n = Natural::from(10u32);
    ///
    /// let (y, o) = x.clone().falling_factorial_prec(n.clone(), 5);
    /// assert_eq!(y.to_string(), "960.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.falling_factorial_prec(n, 20);
    /// assert_eq!(y.to_string(), "963.0449");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn falling_factorial_prec(self, n: Natural, prec: u64) -> (Self, Ordering) {
        falling_factorial_prec_round_helper(&self, &n, prec, Nearest)
    }

    /// Computes the falling factorial $x^{\underline{n}}$ of a [`BigExponentFloat`] $x$ and a
    /// [`Natural`] $n$, rounding the result to the nearest value of the specified precision. The
    /// [`BigExponentFloat`] is taken by value and the [`Natural`] by reference. An [`Ordering`] is
    /// also returned, indicating whether the rounded value is less than, equal to, or greater than
    /// the exact value. Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever
    /// this function returns a `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,n,p) = x^{\underline{n}}+\varepsilon.
    /// $$
    /// - If $x^{\underline{n}}$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $x^{\underline{n}}$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |x^{\underline{n}}|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::falling_factorial_prec_round`] for the definition of the falling
    /// factorial and the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::falling_factorial_prec_round_val_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(m) = O(m^3 \log m)$
    ///
    /// $M(m) = O(m^2 \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $m$ is `max(prec, self.significant_bits(),
    /// n.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::BigExponentFloat;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = BigExponentFloat::from_str("3.3").unwrap();
    /// let n = Natural::from(10u32);
    ///
    /// let (y, o) = x.clone().falling_factorial_prec_val_ref(&n, 5);
    /// assert_eq!(y.to_string(), "960.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.falling_factorial_prec_val_ref(&n, 20);
    /// assert_eq!(y.to_string(), "963.0449");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn falling_factorial_prec_val_ref(self, n: &Natural, prec: u64) -> (Self, Ordering) {
        falling_factorial_prec_round_helper(&self, n, prec, Nearest)
    }

    /// Computes the falling factorial $x^{\underline{n}}$ of a [`BigExponentFloat`] $x$ and a
    /// [`Natural`] $n$, rounding the result to the nearest value of the specified precision. The
    /// [`BigExponentFloat`] is taken by reference and the [`Natural`] by value. An [`Ordering`] is
    /// also returned, indicating whether the rounded value is less than, equal to, or greater than
    /// the exact value. Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever
    /// this function returns a `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,n,p) = x^{\underline{n}}+\varepsilon.
    /// $$
    /// - If $x^{\underline{n}}$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $x^{\underline{n}}$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |x^{\underline{n}}|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::falling_factorial_prec_round`] for the definition of the falling
    /// factorial and the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::falling_factorial_prec_round_ref_val`] instead.
    ///
    /// # Worst-case complexity
    /// $T(m) = O(m^3 \log m)$
    ///
    /// $M(m) = O(m^2 \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $m$ is `max(prec, self.significant_bits(),
    /// n.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::BigExponentFloat;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = BigExponentFloat::from_str("3.3").unwrap();
    /// let n = Natural::from(10u32);
    ///
    /// let (y, o) = x.falling_factorial_prec_ref_val(n.clone(), 5);
    /// assert_eq!(y.to_string(), "960.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.falling_factorial_prec_ref_val(n, 20);
    /// assert_eq!(y.to_string(), "963.0449");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn falling_factorial_prec_ref_val(&self, n: Natural, prec: u64) -> (Self, Ordering) {
        falling_factorial_prec_round_helper(self, &n, prec, Nearest)
    }

    /// Computes the falling factorial $x^{\underline{n}}$ of a [`BigExponentFloat`] $x$ and a
    /// [`Natural`] $n$, rounding the result to the nearest value of the specified precision. The
    /// [`BigExponentFloat`] and the [`Natural`] are both taken by reference. An [`Ordering`] is
    /// also returned, indicating whether the rounded value is less than, equal to, or greater than
    /// the exact value. Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever
    /// this function returns a `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,n,p) = x^{\underline{n}}+\varepsilon.
    /// $$
    /// - If $x^{\underline{n}}$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $x^{\underline{n}}$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |x^{\underline{n}}|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::falling_factorial_prec_round`] for the definition of the falling
    /// factorial and the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::falling_factorial_prec_round_ref_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(m) = O(m^3 \log m)$
    ///
    /// $M(m) = O(m^2 \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $m$ is `max(prec, self.significant_bits(),
    /// n.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::BigExponentFloat;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = BigExponentFloat::from_str("3.3").unwrap();
    /// let n = Natural::from(10u32);
    ///
    /// let (y, o) = x.falling_factorial_prec_ref_ref(&n, 5);
    /// assert_eq!(y.to_string(), "960.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.falling_factorial_prec_ref_ref(&n, 20);
    /// assert_eq!(y.to_string(), "963.0449");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn falling_factorial_prec_ref_ref(&self, n: &Natural, prec: u64) -> (Self, Ordering) {
        falling_factorial_prec_round_helper(self, n, prec, Nearest)
    }

    /// Replaces a [`BigExponentFloat`] $x$ with the falling factorial $x^{\underline{n}}$, where
    /// $n$ is a [`Natural`], rounding the result to the nearest value of the specified precision.
    /// The [`Natural`] is taken by value. An [`Ordering`] is returned, indicating whether the
    /// rounded value is less than, equal to, or greater than the exact value. Although `NaN`s are
    /// not comparable to any [`BigExponentFloat`], whenever this function sets the
    /// [`BigExponentFloat`] to `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets x^{\underline{n}}+\varepsilon.
    /// $$
    /// - If $x^{\underline{n}}$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $x^{\underline{n}}$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |x^{\underline{n}}|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::falling_factorial_prec_round`] for the definition of the falling
    /// factorial and the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::falling_factorial_prec_round_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(m) = O(m^3 \log m)$
    ///
    /// $M(m) = O(m^2 \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $m$ is `max(prec, self.significant_bits(),
    /// n.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::BigExponentFloat;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let n = Natural::from(10u32);
    ///
    /// let mut x = BigExponentFloat::from_str("3.3").unwrap();
    /// assert_eq!(x.falling_factorial_prec_assign(n.clone(), 5), Less);
    /// assert_eq!(x.to_string(), "960.0");
    ///
    /// let mut x = BigExponentFloat::from_str("3.3").unwrap();
    /// assert_eq!(x.falling_factorial_prec_assign(n, 20), Less);
    /// assert_eq!(x.to_string(), "963.0449");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn falling_factorial_prec_assign(&mut self, n: Natural, prec: u64) -> Ordering {
        let (y, o) = falling_factorial_prec_round_helper(self, &n, prec, Nearest);
        *self = y;
        o
    }

    /// Replaces a [`BigExponentFloat`] $x$ with the falling factorial $x^{\underline{n}}$, where
    /// $n$ is a [`Natural`], rounding the result to the nearest value of the specified precision.
    /// The [`Natural`] is taken by reference. An [`Ordering`] is returned, indicating whether the
    /// rounded value is less than, equal to, or greater than the exact value. Although `NaN`s are
    /// not comparable to any [`BigExponentFloat`], whenever this function sets the
    /// [`BigExponentFloat`] to `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets x^{\underline{n}}+\varepsilon.
    /// $$
    /// - If $x^{\underline{n}}$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $x^{\underline{n}}$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |x^{\underline{n}}|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::falling_factorial_prec_round`] for the definition of the falling
    /// factorial and the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::falling_factorial_prec_round_assign_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(m) = O(m^3 \log m)$
    ///
    /// $M(m) = O(m^2 \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $m$ is `max(prec, self.significant_bits(),
    /// n.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::BigExponentFloat;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let n = Natural::from(10u32);
    ///
    /// let mut x = BigExponentFloat::from_str("3.3").unwrap();
    /// assert_eq!(x.falling_factorial_prec_assign_ref(&n, 5), Less);
    /// assert_eq!(x.to_string(), "960.0");
    ///
    /// let mut x = BigExponentFloat::from_str("3.3").unwrap();
    /// assert_eq!(x.falling_factorial_prec_assign_ref(&n, 20), Less);
    /// assert_eq!(x.to_string(), "963.0449");
    /// ```
    #[inline]
    pub fn falling_factorial_prec_assign_ref(&mut self, n: &Natural, prec: u64) -> Ordering {
        let (y, o) = falling_factorial_prec_round_helper(self, n, prec, Nearest);
        *self = y;
        o
    }

    /// Computes the falling factorial $x^{\underline{n}}$ of a [`Rational`] $x$ and a [`Natural`]
    /// $n$, rounding the result to the specified precision and with the specified rounding mode,
    /// and returning the result as a [`BigExponentFloat`]. The [`Rational`] and the [`Natural`] are
    /// both taken by value. An [`Ordering`] is also returned, indicating whether the rounded value
    /// is less than, equal to, or greater than the exact value.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,n,p,m) = x^{\underline{n}}+\varepsilon.
    /// $$
    /// - If $x^{\underline{n}}$ is zero, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $x^{\underline{n}}$ is nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |x^{\underline{n}}|\rfloor-p+1}$.
    /// - If $x^{\underline{n}}$ is nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |x^{\underline{n}}|\rfloor-p}$.
    ///
    /// The falling factorial is
    /// $$
    /// x^{\underline{n}} = \prod_{j=0}^{n-1}(x-j) = x(x-1)\cdots(x-n+1),
    /// $$
    /// which is $(-1)^n(-x)_n$, where $(y)_n$ is Pochhammer's symbol; see
    /// [`BigExponentFloat::pochhammer_prec_round`]. The result is rounded only once.
    ///
    /// Special cases:
    /// - $f(x,0,p,m)=1$
    /// - $f(x,n,p,m)=0$ if $x$ is an integer and $0\leq x<n$
    ///
    /// The time that this function takes depends on the number of bits of $n$, but not otherwise on
    /// how large $n$ is. The result is correctly rounded, and this function always terminates: the
    /// cases where the result has few bits are found exactly.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::falling_factorial_rational_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(m) = O(m^3 \log m)$
    ///
    /// $M(m) = O(m^2 \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $m$ is `max(prec, x.significant_bits(),
    /// n.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with the specified precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::BigExponentFloat;
    /// use malachite_nz::natural::Natural;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("10/3").unwrap();
    /// let n = Natural::from(10u32);
    ///
    /// let (y, o) =
    ///     BigExponentFloat::falling_factorial_rational_prec_round(x.clone(), n.clone(), 5, Floor);
    /// assert_eq!(y.to_string(), "992.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = BigExponentFloat::falling_factorial_rational_prec_round(
    ///     x.clone(),
    ///     n.clone(),
    ///     20,
    ///     Ceiling,
    /// );
    /// assert_eq!(y.to_string(), "993.12793");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = BigExponentFloat::falling_factorial_rational_prec_round(x, n, 20, Nearest);
    /// assert_eq!(y.to_string(), "993.12793");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn falling_factorial_rational_prec_round(
        x: Rational,
        n: Natural,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        falling_factorial_rational_prec_round_helper(&x, &n, prec, rm)
    }

    /// Computes the falling factorial $x^{\underline{n}}$ of a [`Rational`] $x$ and a [`Natural`]
    /// $n$, rounding the result to the specified precision and with the specified rounding mode,
    /// and returning the result as a [`BigExponentFloat`]. The [`Rational`] is taken by value and
    /// the [`Natural`] by reference. An [`Ordering`] is also returned, indicating whether the
    /// rounded value is less than, equal to, or greater than the exact value.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,n,p,m) = x^{\underline{n}}+\varepsilon.
    /// $$
    /// - If $x^{\underline{n}}$ is zero, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $x^{\underline{n}}$ is nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |x^{\underline{n}}|\rfloor-p+1}$.
    /// - If $x^{\underline{n}}$ is nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |x^{\underline{n}}|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::falling_factorial_rational_prec_round`] for the definition of the
    /// falling factorial and the special cases.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::falling_factorial_rational_prec_val_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(m) = O(m^3 \log m)$
    ///
    /// $M(m) = O(m^2 \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $m$ is `max(prec, x.significant_bits(),
    /// n.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with the specified precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::BigExponentFloat;
    /// use malachite_nz::natural::Natural;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("10/3").unwrap();
    /// let n = Natural::from(10u32);
    ///
    /// let (y, o) = BigExponentFloat::falling_factorial_rational_prec_round_val_ref(
    ///     x.clone(),
    ///     &n,
    ///     5,
    ///     Floor,
    /// );
    /// assert_eq!(y.to_string(), "992.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = BigExponentFloat::falling_factorial_rational_prec_round_val_ref(
    ///     x.clone(),
    ///     &n,
    ///     20,
    ///     Ceiling,
    /// );
    /// assert_eq!(y.to_string(), "993.12793");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) =
    ///     BigExponentFloat::falling_factorial_rational_prec_round_val_ref(x, &n, 20, Nearest);
    /// assert_eq!(y.to_string(), "993.12793");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn falling_factorial_rational_prec_round_val_ref(
        x: Rational,
        n: &Natural,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        falling_factorial_rational_prec_round_helper(&x, n, prec, rm)
    }

    /// Computes the falling factorial $x^{\underline{n}}$ of a [`Rational`] $x$ and a [`Natural`]
    /// $n$, rounding the result to the specified precision and with the specified rounding mode,
    /// and returning the result as a [`BigExponentFloat`]. The [`Rational`] is taken by reference
    /// and the [`Natural`] by value. An [`Ordering`] is also returned, indicating whether the
    /// rounded value is less than, equal to, or greater than the exact value.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,n,p,m) = x^{\underline{n}}+\varepsilon.
    /// $$
    /// - If $x^{\underline{n}}$ is zero, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $x^{\underline{n}}$ is nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |x^{\underline{n}}|\rfloor-p+1}$.
    /// - If $x^{\underline{n}}$ is nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |x^{\underline{n}}|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::falling_factorial_rational_prec_round`] for the definition of the
    /// falling factorial and the special cases.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::falling_factorial_rational_prec_ref_val`] instead.
    ///
    /// # Worst-case complexity
    /// $T(m) = O(m^3 \log m)$
    ///
    /// $M(m) = O(m^2 \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $m$ is `max(prec, x.significant_bits(),
    /// n.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with the specified precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::BigExponentFloat;
    /// use malachite_nz::natural::Natural;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("10/3").unwrap();
    /// let n = Natural::from(10u32);
    ///
    /// let (y, o) = BigExponentFloat::falling_factorial_rational_prec_round_ref_val(
    ///     &x,
    ///     n.clone(),
    ///     5,
    ///     Floor,
    /// );
    /// assert_eq!(y.to_string(), "992.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = BigExponentFloat::falling_factorial_rational_prec_round_ref_val(
    ///     &x,
    ///     n.clone(),
    ///     20,
    ///     Ceiling,
    /// );
    /// assert_eq!(y.to_string(), "993.12793");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) =
    ///     BigExponentFloat::falling_factorial_rational_prec_round_ref_val(&x, n, 20, Nearest);
    /// assert_eq!(y.to_string(), "993.12793");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn falling_factorial_rational_prec_round_ref_val(
        x: &Rational,
        n: Natural,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        falling_factorial_rational_prec_round_helper(x, &n, prec, rm)
    }

    /// Computes the falling factorial $x^{\underline{n}}$ of a [`Rational`] $x$ and a [`Natural`]
    /// $n$, rounding the result to the specified precision and with the specified rounding mode,
    /// and returning the result as a [`BigExponentFloat`]. The [`Rational`] and the [`Natural`] are
    /// both taken by reference. An [`Ordering`] is also returned, indicating whether the rounded
    /// value is less than, equal to, or greater than the exact value.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,n,p,m) = x^{\underline{n}}+\varepsilon.
    /// $$
    /// - If $x^{\underline{n}}$ is zero, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $x^{\underline{n}}$ is nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |x^{\underline{n}}|\rfloor-p+1}$.
    /// - If $x^{\underline{n}}$ is nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |x^{\underline{n}}|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::falling_factorial_rational_prec_round`] for the definition of the
    /// falling factorial and the special cases.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::falling_factorial_rational_prec_ref_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(m) = O(m^3 \log m)$
    ///
    /// $M(m) = O(m^2 \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $m$ is `max(prec, x.significant_bits(),
    /// n.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with the specified precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::BigExponentFloat;
    /// use malachite_nz::natural::Natural;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("10/3").unwrap();
    /// let n = Natural::from(10u32);
    ///
    /// let (y, o) =
    ///     BigExponentFloat::falling_factorial_rational_prec_round_ref_ref(&x, &n, 5, Floor);
    /// assert_eq!(y.to_string(), "992.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) =
    ///     BigExponentFloat::falling_factorial_rational_prec_round_ref_ref(&x, &n, 20, Ceiling);
    /// assert_eq!(y.to_string(), "993.12793");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) =
    ///     BigExponentFloat::falling_factorial_rational_prec_round_ref_ref(&x, &n, 20, Nearest);
    /// assert_eq!(y.to_string(), "993.12793");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn falling_factorial_rational_prec_round_ref_ref(
        x: &Rational,
        n: &Natural,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        falling_factorial_rational_prec_round_helper(x, n, prec, rm)
    }

    /// Computes the falling factorial $x^{\underline{n}}$ of a [`Rational`] $x$ and a [`Natural`]
    /// $n$, rounding the result to the nearest value of the specified precision, and returning the
    /// result as a [`BigExponentFloat`]. The [`Rational`] and the [`Natural`] are both taken by
    /// value. An [`Ordering`] is also returned, indicating whether the rounded value is less than,
    /// equal to, or greater than the exact value.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,n,p) = x^{\underline{n}}+\varepsilon.
    /// $$
    /// - If $x^{\underline{n}}$ is zero, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $x^{\underline{n}}$ is nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |x^{\underline{n}}|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::falling_factorial_rational_prec_round`] for the definition of the
    /// falling factorial and the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::falling_factorial_rational_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(m) = O(m^3 \log m)$
    ///
    /// $M(m) = O(m^2 \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $m$ is `max(prec, x.significant_bits(),
    /// n.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::BigExponentFloat;
    /// use malachite_nz::natural::Natural;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("10/3").unwrap();
    /// let n = Natural::from(10u32);
    ///
    /// let (y, o) = BigExponentFloat::falling_factorial_rational_prec(x.clone(), n.clone(), 5);
    /// assert_eq!(y.to_string(), "992.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = BigExponentFloat::falling_factorial_rational_prec(x, n, 20);
    /// assert_eq!(y.to_string(), "993.12793");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn falling_factorial_rational_prec(x: Rational, n: Natural, prec: u64) -> (Self, Ordering) {
        falling_factorial_rational_prec_round_helper(&x, &n, prec, Nearest)
    }

    /// Computes the falling factorial $x^{\underline{n}}$ of a [`Rational`] $x$ and a [`Natural`]
    /// $n$, rounding the result to the nearest value of the specified precision, and returning the
    /// result as a [`BigExponentFloat`]. The [`Rational`] is taken by value and the [`Natural`] by
    /// reference. An [`Ordering`] is also returned, indicating whether the rounded value is less
    /// than, equal to, or greater than the exact value.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,n,p) = x^{\underline{n}}+\varepsilon.
    /// $$
    /// - If $x^{\underline{n}}$ is zero, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $x^{\underline{n}}$ is nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |x^{\underline{n}}|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::falling_factorial_rational_prec_round`] for the definition of the
    /// falling factorial and the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::falling_factorial_rational_prec_round_val_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(m) = O(m^3 \log m)$
    ///
    /// $M(m) = O(m^2 \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $m$ is `max(prec, x.significant_bits(),
    /// n.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::BigExponentFloat;
    /// use malachite_nz::natural::Natural;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("10/3").unwrap();
    /// let n = Natural::from(10u32);
    ///
    /// let (y, o) = BigExponentFloat::falling_factorial_rational_prec_val_ref(x.clone(), &n, 5);
    /// assert_eq!(y.to_string(), "992.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = BigExponentFloat::falling_factorial_rational_prec_val_ref(x, &n, 20);
    /// assert_eq!(y.to_string(), "993.12793");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn falling_factorial_rational_prec_val_ref(
        x: Rational,
        n: &Natural,
        prec: u64,
    ) -> (Self, Ordering) {
        falling_factorial_rational_prec_round_helper(&x, n, prec, Nearest)
    }

    /// Computes the falling factorial $x^{\underline{n}}$ of a [`Rational`] $x$ and a [`Natural`]
    /// $n$, rounding the result to the nearest value of the specified precision, and returning the
    /// result as a [`BigExponentFloat`]. The [`Rational`] is taken by reference and the [`Natural`]
    /// by value. An [`Ordering`] is also returned, indicating whether the rounded value is less
    /// than, equal to, or greater than the exact value.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,n,p) = x^{\underline{n}}+\varepsilon.
    /// $$
    /// - If $x^{\underline{n}}$ is zero, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $x^{\underline{n}}$ is nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |x^{\underline{n}}|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::falling_factorial_rational_prec_round`] for the definition of the
    /// falling factorial and the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::falling_factorial_rational_prec_round_ref_val`] instead.
    ///
    /// # Worst-case complexity
    /// $T(m) = O(m^3 \log m)$
    ///
    /// $M(m) = O(m^2 \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $m$ is `max(prec, x.significant_bits(),
    /// n.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::BigExponentFloat;
    /// use malachite_nz::natural::Natural;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("10/3").unwrap();
    /// let n = Natural::from(10u32);
    ///
    /// let (y, o) = BigExponentFloat::falling_factorial_rational_prec_ref_val(&x, n.clone(), 5);
    /// assert_eq!(y.to_string(), "992.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = BigExponentFloat::falling_factorial_rational_prec_ref_val(&x, n, 20);
    /// assert_eq!(y.to_string(), "993.12793");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn falling_factorial_rational_prec_ref_val(
        x: &Rational,
        n: Natural,
        prec: u64,
    ) -> (Self, Ordering) {
        falling_factorial_rational_prec_round_helper(x, &n, prec, Nearest)
    }

    /// Computes the falling factorial $x^{\underline{n}}$ of a [`Rational`] $x$ and a [`Natural`]
    /// $n$, rounding the result to the nearest value of the specified precision, and returning the
    /// result as a [`BigExponentFloat`]. The [`Rational`] and the [`Natural`] are both taken by
    /// reference. An [`Ordering`] is also returned, indicating whether the rounded value is less
    /// than, equal to, or greater than the exact value.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,n,p) = x^{\underline{n}}+\varepsilon.
    /// $$
    /// - If $x^{\underline{n}}$ is zero, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $x^{\underline{n}}$ is nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |x^{\underline{n}}|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::falling_factorial_rational_prec_round`] for the definition of the
    /// falling factorial and the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::falling_factorial_rational_prec_round_ref_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(m) = O(m^3 \log m)$
    ///
    /// $M(m) = O(m^2 \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $m$ is `max(prec, x.significant_bits(),
    /// n.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::BigExponentFloat;
    /// use malachite_nz::natural::Natural;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("10/3").unwrap();
    /// let n = Natural::from(10u32);
    ///
    /// let (y, o) = BigExponentFloat::falling_factorial_rational_prec_ref_ref(&x, &n, 5);
    /// assert_eq!(y.to_string(), "992.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = BigExponentFloat::falling_factorial_rational_prec_ref_ref(&x, &n, 20);
    /// assert_eq!(y.to_string(), "993.12793");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn falling_factorial_rational_prec_ref_ref(
        x: &Rational,
        n: &Natural,
        prec: u64,
    ) -> (Self, Ordering) {
        falling_factorial_rational_prec_round_helper(x, n, prec, Nearest)
    }
}
