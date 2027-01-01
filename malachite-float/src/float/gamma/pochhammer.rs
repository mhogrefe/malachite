// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::InnerFloat::{Infinity, NaN, Zero};
use crate::big_exponent_float::BigExponentFloat;
use crate::big_exponent_float::conversion::float_from_big_exponent_float::*;
use crate::big_exponent_float::gamma::pochhammer::PochhammerArguments;
use crate::{Float, emulate_float_to_float_fn, emulate_rational_to_float_fn};
use core::cmp::Ordering::{self, *};
use malachite_base::num::arithmetic::traits::Parity;
use malachite_base::num::basic::floats::PrimitiveFloat;
use malachite_base::num::conversion::traits::{ExactFrom, RoundingFrom};
use malachite_base::num::gamma::traits::{Pochhammer, PochhammerAssign};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::natural::Natural;
use malachite_q::Rational;

fn pochhammer_of_arguments(
    x: &PochhammerArguments,
    prec: u64,
    rm: RoundingMode,
) -> (Float, Ordering) {
    let (y, o) = x.pochhammer(prec, rm, true);
    float_from_rounded_big_exponent_float(y, o, prec, rm)
}

// This is equivalent to `pochhammerPrecRound` from `AzFloat/Special.lean`, Azurite, except that it
// has no fuel.
pub(crate) fn pochhammer_prec_round_helper(
    x: &Float,
    n: &Natural,
    prec: u64,
    rm: RoundingMode,
) -> (Float, Ordering) {
    assert_ne!(prec, 0);
    match x {
        Float(NaN) => (float_nan!(), Equal),
        _ if *n == 0u32 => (Float::one_prec(prec), Equal),
        Float(Infinity { sign }) => (
            if *sign || n.even() {
                float_infinity!()
            } else {
                float_negative_infinity!()
            },
            Equal,
        ),
        // All the factors but the first are positive.
        Float(Zero { .. }) => (x.clone(), Equal),
        _ => {
            let x = BigExponentFloat::from(x);
            pochhammer_of_arguments(&PochhammerArguments::from_float(x, n), prec, rm)
        }
    }
}

// This is equivalent to `pochhammerRatPrecRound` from `AzFloat/Special.lean`, Azurite, except that
// it has no fuel.
pub(crate) fn pochhammer_rational_prec_round_helper(
    x: &Rational,
    n: &Natural,
    prec: u64,
    rm: RoundingMode,
) -> (Float, Ordering) {
    assert_ne!(prec, 0);
    if *n == 0u32 {
        (Float::one_prec(prec), Equal)
    } else if *x == 0u32 {
        (float_zero!(), Equal)
    } else {
        pochhammer_of_arguments(&PochhammerArguments::from_rational(x, n), prec, rm)
    }
}

impl Float {
    /// Computes Pochhammer's symbol $(x)_n$ of a [`Float`] $x$ and a [`Natural`] $n$, rounding the
    /// result to the specified precision and with the specified rounding mode. The [`Float`] and
    /// the [`Natural`] are both taken by value. An [`Ordering`] is also returned, indicating
    /// whether the rounded value is less than, equal to, or greater than the exact value. Although
    /// `NaN`s are not comparable to any [`Float`], whenever this function returns a `NaN` it also
    /// returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,n,p,m) = (x)_n+\varepsilon.
    /// $$
    /// - If $(x)_n$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_n$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |(x)_n|\rfloor-p+1}$.
    /// - If $(x)_n$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |(x)_n|\rfloor-p}$.
    ///
    /// If the output has a precision, it is `prec`.
    ///
    /// Pochhammer's symbol, also called the rising factorial, is
    /// $$
    /// (x)_n = \prod_{j=0}^{n-1}(x+j) = x(x+1)\cdots(x+n-1),
    /// $$
    /// which is $\Gamma(x+n)/\Gamma(x)$ if $x$ is not a nonpositive integer. The result is rounded
    /// only once.
    ///
    /// Special cases:
    /// - $f(\text{NaN},n,p,m)=\text{NaN}$
    /// - $f(x,0,p,m)=1.0$ if $x$ is not `NaN`
    /// - $f(\infty,n,p,m)=\infty$ if $n>0$
    /// - $f(-\infty,n,p,m)=\infty$ if $n$ is even and $n>0$, and $-\infty$ if $n$ is odd
    /// - $f(\pm0.0,n,p,m)=\pm0.0$ if $n>0$
    /// - $f(x,n,p,m)=0.0$ if $x$ is a negative integer and $x>-n$
    ///
    /// This function may overflow or underflow; this is handled as in [`Float::mul_prec_round`].
    ///
    /// The time that this function takes depends on the number of bits of $n$, but not otherwise on
    /// how large $n$ is. The result is correctly rounded, and this function always terminates: the
    /// cases where the result has few bits are found exactly.
    ///
    /// If you know you'll be using `Nearest`, consider using [`Float::pochhammer_prec`] instead. If
    /// you know that your target precision is the precision of the input, consider using
    /// [`Float::pochhammer_round`] instead.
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
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Float::from_str("-3.3").unwrap();
    /// let n = Natural::from(10u32);
    ///
    /// let (y, o) = x.clone().pochhammer_prec_round(n.clone(), 5, Floor);
    /// assert_eq!(y.to_string(), "960.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.clone().pochhammer_prec_round(n.clone(), 20, Ceiling);
    /// assert_eq!(y.to_string(), "963.04590");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.pochhammer_prec_round(n, 20, Nearest);
    /// assert_eq!(y.to_string(), "963.04492");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn pochhammer_prec_round(
        self,
        n: Natural,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        pochhammer_prec_round_helper(&self, &n, prec, rm)
    }

    /// Computes Pochhammer's symbol $(x)_n$ of a [`Float`] $x$ and a [`Natural`] $n$, rounding the
    /// result to the specified precision and with the specified rounding mode. The [`Float`] is
    /// taken by value and the [`Natural`] by reference. An [`Ordering`] is also returned,
    /// indicating whether the rounded value is less than, equal to, or greater than the exact
    /// value. Although `NaN`s are not comparable to any [`Float`], whenever this function returns a
    /// `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,n,p,m) = (x)_n+\varepsilon.
    /// $$
    /// - If $(x)_n$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_n$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |(x)_n|\rfloor-p+1}$.
    /// - If $(x)_n$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |(x)_n|\rfloor-p}$.
    ///
    /// See [`Float::pochhammer_prec_round`] for the definition of Pochhammer's symbol, the special
    /// cases, and overflow and underflow.
    ///
    /// If you know you'll be using `Nearest`, consider using [`Float::pochhammer_prec_val_ref`]
    /// instead. If you know that your target precision is the precision of the input, consider
    /// using [`Float::pochhammer_round_val_ref`] instead.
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
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Float::from_str("-3.3").unwrap();
    /// let n = Natural::from(10u32);
    ///
    /// let (y, o) = x.clone().pochhammer_prec_round_val_ref(&n, 5, Floor);
    /// assert_eq!(y.to_string(), "960.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.clone().pochhammer_prec_round_val_ref(&n, 20, Ceiling);
    /// assert_eq!(y.to_string(), "963.04590");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.pochhammer_prec_round_val_ref(&n, 20, Nearest);
    /// assert_eq!(y.to_string(), "963.04492");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn pochhammer_prec_round_val_ref(
        self,
        n: &Natural,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        pochhammer_prec_round_helper(&self, n, prec, rm)
    }

    /// Computes Pochhammer's symbol $(x)_n$ of a [`Float`] $x$ and a [`Natural`] $n$, rounding the
    /// result to the specified precision and with the specified rounding mode. The [`Float`] is
    /// taken by reference and the [`Natural`] by value. An [`Ordering`] is also returned,
    /// indicating whether the rounded value is less than, equal to, or greater than the exact
    /// value. Although `NaN`s are not comparable to any [`Float`], whenever this function returns a
    /// `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,n,p,m) = (x)_n+\varepsilon.
    /// $$
    /// - If $(x)_n$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_n$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |(x)_n|\rfloor-p+1}$.
    /// - If $(x)_n$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |(x)_n|\rfloor-p}$.
    ///
    /// See [`Float::pochhammer_prec_round`] for the definition of Pochhammer's symbol, the special
    /// cases, and overflow and underflow.
    ///
    /// If you know you'll be using `Nearest`, consider using [`Float::pochhammer_prec_ref_val`]
    /// instead. If you know that your target precision is the precision of the input, consider
    /// using [`Float::pochhammer_round_ref_val`] instead.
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
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Float::from_str("-3.3").unwrap();
    /// let n = Natural::from(10u32);
    ///
    /// let (y, o) = x.pochhammer_prec_round_ref_val(n.clone(), 5, Floor);
    /// assert_eq!(y.to_string(), "960.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.pochhammer_prec_round_ref_val(n.clone(), 20, Ceiling);
    /// assert_eq!(y.to_string(), "963.04590");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.pochhammer_prec_round_ref_val(n, 20, Nearest);
    /// assert_eq!(y.to_string(), "963.04492");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn pochhammer_prec_round_ref_val(
        &self,
        n: Natural,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        pochhammer_prec_round_helper(self, &n, prec, rm)
    }

    /// Computes Pochhammer's symbol $(x)_n$ of a [`Float`] $x$ and a [`Natural`] $n$, rounding the
    /// result to the specified precision and with the specified rounding mode. The [`Float`] and
    /// the [`Natural`] are both taken by reference. An [`Ordering`] is also returned, indicating
    /// whether the rounded value is less than, equal to, or greater than the exact value. Although
    /// `NaN`s are not comparable to any [`Float`], whenever this function returns a `NaN` it also
    /// returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,n,p,m) = (x)_n+\varepsilon.
    /// $$
    /// - If $(x)_n$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_n$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |(x)_n|\rfloor-p+1}$.
    /// - If $(x)_n$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |(x)_n|\rfloor-p}$.
    ///
    /// See [`Float::pochhammer_prec_round`] for the definition of Pochhammer's symbol, the special
    /// cases, and overflow and underflow.
    ///
    /// If you know you'll be using `Nearest`, consider using [`Float::pochhammer_prec_ref_ref`]
    /// instead. If you know that your target precision is the precision of the input, consider
    /// using [`Float::pochhammer_round_ref_ref`] instead.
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
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Float::from_str("-3.3").unwrap();
    /// let n = Natural::from(10u32);
    ///
    /// let (y, o) = x.pochhammer_prec_round_ref_ref(&n, 5, Floor);
    /// assert_eq!(y.to_string(), "960.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.pochhammer_prec_round_ref_ref(&n, 20, Ceiling);
    /// assert_eq!(y.to_string(), "963.04590");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.pochhammer_prec_round_ref_ref(&n, 20, Nearest);
    /// assert_eq!(y.to_string(), "963.04492");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn pochhammer_prec_round_ref_ref(
        &self,
        n: &Natural,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        pochhammer_prec_round_helper(self, n, prec, rm)
    }

    /// Replaces a [`Float`] $x$ with Pochhammer's symbol $(x)_n$, where $n$ is a [`Natural`],
    /// rounding the result to the specified precision and with the specified rounding mode. The
    /// [`Natural`] is taken by value. An [`Ordering`] is returned, indicating whether the rounded
    /// value is less than, equal to, or greater than the exact value. Although `NaN`s are not
    /// comparable to any [`Float`], whenever this function sets the [`Float`] to `NaN` it also
    /// returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets (x)_n+\varepsilon.
    /// $$
    /// - If $(x)_n$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_n$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |(x)_n|\rfloor-p+1}$.
    /// - If $(x)_n$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |(x)_n|\rfloor-p}$.
    ///
    /// See [`Float::pochhammer_prec_round`] for the definition of Pochhammer's symbol, the special
    /// cases, and overflow and underflow.
    ///
    /// If you know you'll be using `Nearest`, consider using [`Float::pochhammer_prec_assign`]
    /// instead. If you know that your target precision is the precision of the input, consider
    /// using [`Float::pochhammer_round_assign`] instead.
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
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let n = Natural::from(10u32);
    ///
    /// let mut x = Float::from_str("-3.3").unwrap();
    /// assert_eq!(x.pochhammer_prec_round_assign(n.clone(), 5, Floor), Less);
    /// assert_eq!(x.to_string(), "960.0");
    ///
    /// let mut x = Float::from_str("-3.3").unwrap();
    /// assert_eq!(
    ///     x.pochhammer_prec_round_assign(n.clone(), 20, Ceiling),
    ///     Greater
    /// );
    /// assert_eq!(x.to_string(), "963.04590");
    ///
    /// let mut x = Float::from_str("-3.3").unwrap();
    /// assert_eq!(x.pochhammer_prec_round_assign(n, 20, Nearest), Less);
    /// assert_eq!(x.to_string(), "963.04492");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn pochhammer_prec_round_assign(
        &mut self,
        n: Natural,
        prec: u64,
        rm: RoundingMode,
    ) -> Ordering {
        let (y, o) = pochhammer_prec_round_helper(self, &n, prec, rm);
        *self = y;
        o
    }

    /// Replaces a [`Float`] $x$ with Pochhammer's symbol $(x)_n$, where $n$ is a [`Natural`],
    /// rounding the result to the specified precision and with the specified rounding mode. The
    /// [`Natural`] is taken by reference. An [`Ordering`] is returned, indicating whether the
    /// rounded value is less than, equal to, or greater than the exact value. Although `NaN`s are
    /// not comparable to any [`Float`], whenever this function sets the [`Float`] to `NaN` it also
    /// returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets (x)_n+\varepsilon.
    /// $$
    /// - If $(x)_n$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_n$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |(x)_n|\rfloor-p+1}$.
    /// - If $(x)_n$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |(x)_n|\rfloor-p}$.
    ///
    /// See [`Float::pochhammer_prec_round`] for the definition of Pochhammer's symbol, the special
    /// cases, and overflow and underflow.
    ///
    /// If you know you'll be using `Nearest`, consider using [`Float::pochhammer_prec_assign_ref`]
    /// instead. If you know that your target precision is the precision of the input, consider
    /// using [`Float::pochhammer_round_assign_ref`] instead.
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
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let n = Natural::from(10u32);
    ///
    /// let mut x = Float::from_str("-3.3").unwrap();
    /// assert_eq!(x.pochhammer_prec_round_assign_ref(&n, 5, Floor), Less);
    /// assert_eq!(x.to_string(), "960.0");
    ///
    /// let mut x = Float::from_str("-3.3").unwrap();
    /// assert_eq!(x.pochhammer_prec_round_assign_ref(&n, 20, Ceiling), Greater);
    /// assert_eq!(x.to_string(), "963.04590");
    ///
    /// let mut x = Float::from_str("-3.3").unwrap();
    /// assert_eq!(x.pochhammer_prec_round_assign_ref(&n, 20, Nearest), Less);
    /// assert_eq!(x.to_string(), "963.04492");
    /// ```
    #[inline]
    pub fn pochhammer_prec_round_assign_ref(
        &mut self,
        n: &Natural,
        prec: u64,
        rm: RoundingMode,
    ) -> Ordering {
        let (y, o) = pochhammer_prec_round_helper(self, n, prec, rm);
        *self = y;
        o
    }

    /// Computes Pochhammer's symbol $(x)_n$ of a [`Float`] $x$ and a [`Natural`] $n$, rounding the
    /// result to the nearest value of the specified precision. The [`Float`] and the [`Natural`]
    /// are both taken by value. An [`Ordering`] is also returned, indicating whether the rounded
    /// value is less than, equal to, or greater than the exact value. Although `NaN`s are not
    /// comparable to any [`Float`], whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,n,p) = (x)_n+\varepsilon.
    /// $$
    /// - If $(x)_n$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_n$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |(x)_n|\rfloor-p}$.
    ///
    /// See [`Float::pochhammer_prec_round`] for the definition of Pochhammer's symbol, the special
    /// cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::pochhammer_prec_round`] instead.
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
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Float::from_str("-3.3").unwrap();
    /// let n = Natural::from(10u32);
    ///
    /// let (y, o) = x.clone().pochhammer_prec(n.clone(), 5);
    /// assert_eq!(y.to_string(), "960.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.pochhammer_prec(n, 20);
    /// assert_eq!(y.to_string(), "963.04492");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn pochhammer_prec(self, n: Natural, prec: u64) -> (Self, Ordering) {
        pochhammer_prec_round_helper(&self, &n, prec, Nearest)
    }

    /// Computes Pochhammer's symbol $(x)_n$ of a [`Float`] $x$ and a [`Natural`] $n$, rounding the
    /// result to the nearest value of the specified precision. The [`Float`] is taken by value and
    /// the [`Natural`] by reference. An [`Ordering`] is also returned, indicating whether the
    /// rounded value is less than, equal to, or greater than the exact value. Although `NaN`s are
    /// not comparable to any [`Float`], whenever this function returns a `NaN` it also returns
    /// `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,n,p) = (x)_n+\varepsilon.
    /// $$
    /// - If $(x)_n$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_n$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |(x)_n|\rfloor-p}$.
    ///
    /// See [`Float::pochhammer_prec_round`] for the definition of Pochhammer's symbol, the special
    /// cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::pochhammer_prec_round_val_ref`] instead.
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
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Float::from_str("-3.3").unwrap();
    /// let n = Natural::from(10u32);
    ///
    /// let (y, o) = x.clone().pochhammer_prec_val_ref(&n, 5);
    /// assert_eq!(y.to_string(), "960.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.pochhammer_prec_val_ref(&n, 20);
    /// assert_eq!(y.to_string(), "963.04492");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn pochhammer_prec_val_ref(self, n: &Natural, prec: u64) -> (Self, Ordering) {
        pochhammer_prec_round_helper(&self, n, prec, Nearest)
    }

    /// Computes Pochhammer's symbol $(x)_n$ of a [`Float`] $x$ and a [`Natural`] $n$, rounding the
    /// result to the nearest value of the specified precision. The [`Float`] is taken by reference
    /// and the [`Natural`] by value. An [`Ordering`] is also returned, indicating whether the
    /// rounded value is less than, equal to, or greater than the exact value. Although `NaN`s are
    /// not comparable to any [`Float`], whenever this function returns a `NaN` it also returns
    /// `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,n,p) = (x)_n+\varepsilon.
    /// $$
    /// - If $(x)_n$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_n$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |(x)_n|\rfloor-p}$.
    ///
    /// See [`Float::pochhammer_prec_round`] for the definition of Pochhammer's symbol, the special
    /// cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::pochhammer_prec_round_ref_val`] instead.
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
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Float::from_str("-3.3").unwrap();
    /// let n = Natural::from(10u32);
    ///
    /// let (y, o) = x.pochhammer_prec_ref_val(n.clone(), 5);
    /// assert_eq!(y.to_string(), "960.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.pochhammer_prec_ref_val(n, 20);
    /// assert_eq!(y.to_string(), "963.04492");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn pochhammer_prec_ref_val(&self, n: Natural, prec: u64) -> (Self, Ordering) {
        pochhammer_prec_round_helper(self, &n, prec, Nearest)
    }

    /// Computes Pochhammer's symbol $(x)_n$ of a [`Float`] $x$ and a [`Natural`] $n$, rounding the
    /// result to the nearest value of the specified precision. The [`Float`] and the [`Natural`]
    /// are both taken by reference. An [`Ordering`] is also returned, indicating whether the
    /// rounded value is less than, equal to, or greater than the exact value. Although `NaN`s are
    /// not comparable to any [`Float`], whenever this function returns a `NaN` it also returns
    /// `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,n,p) = (x)_n+\varepsilon.
    /// $$
    /// - If $(x)_n$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_n$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |(x)_n|\rfloor-p}$.
    ///
    /// See [`Float::pochhammer_prec_round`] for the definition of Pochhammer's symbol, the special
    /// cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::pochhammer_prec_round_ref_ref`] instead.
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
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Float::from_str("-3.3").unwrap();
    /// let n = Natural::from(10u32);
    ///
    /// let (y, o) = x.pochhammer_prec_ref_ref(&n, 5);
    /// assert_eq!(y.to_string(), "960.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.pochhammer_prec_ref_ref(&n, 20);
    /// assert_eq!(y.to_string(), "963.04492");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn pochhammer_prec_ref_ref(&self, n: &Natural, prec: u64) -> (Self, Ordering) {
        pochhammer_prec_round_helper(self, n, prec, Nearest)
    }

    /// Replaces a [`Float`] $x$ with Pochhammer's symbol $(x)_n$, where $n$ is a [`Natural`],
    /// rounding the result to the nearest value of the specified precision. The [`Natural`] is
    /// taken by value. An [`Ordering`] is returned, indicating whether the rounded value is less
    /// than, equal to, or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`Float`], whenever this function sets the [`Float`] to `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets (x)_n+\varepsilon.
    /// $$
    /// - If $(x)_n$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_n$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |(x)_n|\rfloor-p}$.
    ///
    /// See [`Float::pochhammer_prec_round`] for the definition of Pochhammer's symbol, the special
    /// cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::pochhammer_prec_round_assign`] instead.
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
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let n = Natural::from(10u32);
    ///
    /// let mut x = Float::from_str("-3.3").unwrap();
    /// assert_eq!(x.pochhammer_prec_assign(n.clone(), 5), Less);
    /// assert_eq!(x.to_string(), "960.0");
    ///
    /// let mut x = Float::from_str("-3.3").unwrap();
    /// assert_eq!(x.pochhammer_prec_assign(n, 20), Less);
    /// assert_eq!(x.to_string(), "963.04492");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn pochhammer_prec_assign(&mut self, n: Natural, prec: u64) -> Ordering {
        let (y, o) = pochhammer_prec_round_helper(self, &n, prec, Nearest);
        *self = y;
        o
    }

    /// Replaces a [`Float`] $x$ with Pochhammer's symbol $(x)_n$, where $n$ is a [`Natural`],
    /// rounding the result to the nearest value of the specified precision. The [`Natural`] is
    /// taken by reference. An [`Ordering`] is returned, indicating whether the rounded value is
    /// less than, equal to, or greater than the exact value. Although `NaN`s are not comparable to
    /// any [`Float`], whenever this function sets the [`Float`] to `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets (x)_n+\varepsilon.
    /// $$
    /// - If $(x)_n$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_n$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |(x)_n|\rfloor-p}$.
    ///
    /// See [`Float::pochhammer_prec_round`] for the definition of Pochhammer's symbol, the special
    /// cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::pochhammer_prec_round_assign_ref`] instead.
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
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let n = Natural::from(10u32);
    ///
    /// let mut x = Float::from_str("-3.3").unwrap();
    /// assert_eq!(x.pochhammer_prec_assign_ref(&n, 5), Less);
    /// assert_eq!(x.to_string(), "960.0");
    ///
    /// let mut x = Float::from_str("-3.3").unwrap();
    /// assert_eq!(x.pochhammer_prec_assign_ref(&n, 20), Less);
    /// assert_eq!(x.to_string(), "963.04492");
    /// ```
    #[inline]
    pub fn pochhammer_prec_assign_ref(&mut self, n: &Natural, prec: u64) -> Ordering {
        let (y, o) = pochhammer_prec_round_helper(self, n, prec, Nearest);
        *self = y;
        o
    }

    /// Computes Pochhammer's symbol $(x)_n$ of a [`Float`] $x$ and a [`Natural`] $n$, rounding the
    /// result with the specified rounding mode. The [`Float`] and the [`Natural`] are both taken by
    /// value. An [`Ordering`] is also returned, indicating whether the rounded value is less than,
    /// equal to, or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`Float`], whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,n,m) = (x)_n+\varepsilon.
    /// $$
    /// - If $(x)_n$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_n$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |(x)_n|\rfloor-p+1}$.
    /// - If $(x)_n$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |(x)_n|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the precision of the [`Float`].
    ///
    /// See [`Float::pochhammer_prec_round`] for the definition of Pochhammer's symbol, the special
    /// cases, and overflow and underflow.
    ///
    /// If you want to specify an output precision, consider using [`Float::pochhammer_prec_round`]
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(m) = O(m^3 \log m)$
    ///
    /// $M(m) = O(m^2 \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $m$ is `max(self.significant_bits(),
    /// n.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `rm` is `Exact` but the result cannot be represented exactly with the output
    /// precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Float::from_str("-3.3").unwrap();
    /// let n = Natural::from(10u32);
    ///
    /// let (y, o) = x.clone().pochhammer_round(n.clone(), Floor);
    /// assert_eq!(y.to_string(), "960.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.pochhammer_round(n, Ceiling);
    /// assert_eq!(y.to_string(), "968.0");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn pochhammer_round(self, n: Natural, rm: RoundingMode) -> (Self, Ordering) {
        let prec = self.significant_bits();
        pochhammer_prec_round_helper(&self, &n, prec, rm)
    }

    /// Computes Pochhammer's symbol $(x)_n$ of a [`Float`] $x$ and a [`Natural`] $n$, rounding the
    /// result with the specified rounding mode. The [`Float`] is taken by value and the [`Natural`]
    /// by reference. An [`Ordering`] is also returned, indicating whether the rounded value is less
    /// than, equal to, or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`Float`], whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,n,m) = (x)_n+\varepsilon.
    /// $$
    /// - If $(x)_n$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_n$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |(x)_n|\rfloor-p+1}$.
    /// - If $(x)_n$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |(x)_n|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the precision of the [`Float`].
    ///
    /// See [`Float::pochhammer_prec_round`] for the definition of Pochhammer's symbol, the special
    /// cases, and overflow and underflow.
    ///
    /// If you want to specify an output precision, consider using
    /// [`Float::pochhammer_prec_round_val_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(m) = O(m^3 \log m)$
    ///
    /// $M(m) = O(m^2 \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $m$ is `max(self.significant_bits(),
    /// n.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `rm` is `Exact` but the result cannot be represented exactly with the output
    /// precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Float::from_str("-3.3").unwrap();
    /// let n = Natural::from(10u32);
    ///
    /// let (y, o) = x.clone().pochhammer_round_val_ref(&n, Floor);
    /// assert_eq!(y.to_string(), "960.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.pochhammer_round_val_ref(&n, Ceiling);
    /// assert_eq!(y.to_string(), "968.0");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn pochhammer_round_val_ref(self, n: &Natural, rm: RoundingMode) -> (Self, Ordering) {
        let prec = self.significant_bits();
        pochhammer_prec_round_helper(&self, n, prec, rm)
    }

    /// Computes Pochhammer's symbol $(x)_n$ of a [`Float`] $x$ and a [`Natural`] $n$, rounding the
    /// result with the specified rounding mode. The [`Float`] is taken by reference and the
    /// [`Natural`] by value. An [`Ordering`] is also returned, indicating whether the rounded value
    /// is less than, equal to, or greater than the exact value. Although `NaN`s are not comparable
    /// to any [`Float`], whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,n,m) = (x)_n+\varepsilon.
    /// $$
    /// - If $(x)_n$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_n$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |(x)_n|\rfloor-p+1}$.
    /// - If $(x)_n$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |(x)_n|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the precision of the [`Float`].
    ///
    /// See [`Float::pochhammer_prec_round`] for the definition of Pochhammer's symbol, the special
    /// cases, and overflow and underflow.
    ///
    /// If you want to specify an output precision, consider using
    /// [`Float::pochhammer_prec_round_ref_val`] instead.
    ///
    /// # Worst-case complexity
    /// $T(m) = O(m^3 \log m)$
    ///
    /// $M(m) = O(m^2 \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $m$ is `max(self.significant_bits(),
    /// n.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `rm` is `Exact` but the result cannot be represented exactly with the output
    /// precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Float::from_str("-3.3").unwrap();
    /// let n = Natural::from(10u32);
    ///
    /// let (y, o) = x.pochhammer_round_ref_val(n.clone(), Floor);
    /// assert_eq!(y.to_string(), "960.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.pochhammer_round_ref_val(n, Ceiling);
    /// assert_eq!(y.to_string(), "968.0");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn pochhammer_round_ref_val(&self, n: Natural, rm: RoundingMode) -> (Self, Ordering) {
        let prec = self.significant_bits();
        pochhammer_prec_round_helper(self, &n, prec, rm)
    }

    /// Computes Pochhammer's symbol $(x)_n$ of a [`Float`] $x$ and a [`Natural`] $n$, rounding the
    /// result with the specified rounding mode. The [`Float`] and the [`Natural`] are both taken by
    /// reference. An [`Ordering`] is also returned, indicating whether the rounded value is less
    /// than, equal to, or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`Float`], whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,n,m) = (x)_n+\varepsilon.
    /// $$
    /// - If $(x)_n$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_n$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |(x)_n|\rfloor-p+1}$.
    /// - If $(x)_n$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |(x)_n|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the precision of the [`Float`].
    ///
    /// See [`Float::pochhammer_prec_round`] for the definition of Pochhammer's symbol, the special
    /// cases, and overflow and underflow.
    ///
    /// If you want to specify an output precision, consider using
    /// [`Float::pochhammer_prec_round_ref_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(m) = O(m^3 \log m)$
    ///
    /// $M(m) = O(m^2 \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $m$ is `max(self.significant_bits(),
    /// n.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `rm` is `Exact` but the result cannot be represented exactly with the output
    /// precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Float::from_str("-3.3").unwrap();
    /// let n = Natural::from(10u32);
    ///
    /// let (y, o) = x.pochhammer_round_ref_ref(&n, Floor);
    /// assert_eq!(y.to_string(), "960.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.pochhammer_round_ref_ref(&n, Ceiling);
    /// assert_eq!(y.to_string(), "968.0");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn pochhammer_round_ref_ref(&self, n: &Natural, rm: RoundingMode) -> (Self, Ordering) {
        let prec = self.significant_bits();
        pochhammer_prec_round_helper(self, n, prec, rm)
    }

    /// Replaces a [`Float`] $x$ with Pochhammer's symbol $(x)_n$, where $n$ is a [`Natural`],
    /// rounding the result with the specified rounding mode. The [`Natural`] is taken by value. An
    /// [`Ordering`] is returned, indicating whether the rounded value is less than, equal to, or
    /// greater than the exact value. Although `NaN`s are not comparable to any [`Float`], whenever
    /// this function sets the [`Float`] to `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets (x)_n+\varepsilon.
    /// $$
    /// - If $(x)_n$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_n$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |(x)_n|\rfloor-p+1}$.
    /// - If $(x)_n$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |(x)_n|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the precision of the [`Float`].
    ///
    /// See [`Float::pochhammer_prec_round`] for the definition of Pochhammer's symbol, the special
    /// cases, and overflow and underflow.
    ///
    /// If you want to specify an output precision, consider using
    /// [`Float::pochhammer_prec_round_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(m) = O(m^3 \log m)$
    ///
    /// $M(m) = O(m^2 \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $m$ is `max(self.significant_bits(),
    /// n.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `rm` is `Exact` but the result cannot be represented exactly with the output
    /// precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let n = Natural::from(10u32);
    ///
    /// let mut x = Float::from_str("-3.3").unwrap();
    /// assert_eq!(x.pochhammer_round_assign(n.clone(), Floor), Less);
    /// assert_eq!(x.to_string(), "960.0");
    ///
    /// let mut x = Float::from_str("-3.3").unwrap();
    /// assert_eq!(x.pochhammer_round_assign(n, Ceiling), Greater);
    /// assert_eq!(x.to_string(), "968.0");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn pochhammer_round_assign(&mut self, n: Natural, rm: RoundingMode) -> Ordering {
        let prec = self.significant_bits();
        let (y, o) = pochhammer_prec_round_helper(self, &n, prec, rm);
        *self = y;
        o
    }

    /// Replaces a [`Float`] $x$ with Pochhammer's symbol $(x)_n$, where $n$ is a [`Natural`],
    /// rounding the result with the specified rounding mode. The [`Natural`] is taken by reference.
    /// An [`Ordering`] is returned, indicating whether the rounded value is less than, equal to, or
    /// greater than the exact value. Although `NaN`s are not comparable to any [`Float`], whenever
    /// this function sets the [`Float`] to `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets (x)_n+\varepsilon.
    /// $$
    /// - If $(x)_n$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_n$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |(x)_n|\rfloor-p+1}$.
    /// - If $(x)_n$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |(x)_n|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the precision of the [`Float`].
    ///
    /// See [`Float::pochhammer_prec_round`] for the definition of Pochhammer's symbol, the special
    /// cases, and overflow and underflow.
    ///
    /// If you want to specify an output precision, consider using
    /// [`Float::pochhammer_prec_round_assign_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(m) = O(m^3 \log m)$
    ///
    /// $M(m) = O(m^2 \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $m$ is `max(self.significant_bits(),
    /// n.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `rm` is `Exact` but the result cannot be represented exactly with the output
    /// precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let n = Natural::from(10u32);
    ///
    /// let mut x = Float::from_str("-3.3").unwrap();
    /// assert_eq!(x.pochhammer_round_assign_ref(&n, Floor), Less);
    /// assert_eq!(x.to_string(), "960.0");
    ///
    /// let mut x = Float::from_str("-3.3").unwrap();
    /// assert_eq!(x.pochhammer_round_assign_ref(&n, Ceiling), Greater);
    /// assert_eq!(x.to_string(), "968.0");
    /// ```
    #[inline]
    pub fn pochhammer_round_assign_ref(&mut self, n: &Natural, rm: RoundingMode) -> Ordering {
        let prec = self.significant_bits();
        let (y, o) = pochhammer_prec_round_helper(self, n, prec, rm);
        *self = y;
        o
    }

    /// Computes Pochhammer's symbol $(x)_n$ of a [`Rational`] $x$ and a [`Natural`] $n$, rounding
    /// the result to the specified precision and with the specified rounding mode, and returning
    /// the result as a [`Float`]. The [`Rational`] and the [`Natural`] are both taken by value. An
    /// [`Ordering`] is also returned, indicating whether the rounded value is less than, equal to,
    /// or greater than the exact value.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,n,p,m) = (x)_n+\varepsilon.
    /// $$
    /// - If $(x)_n$ is zero, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_n$ is nonzero, and $m$ is not `Nearest`, then $|\varepsilon| < 2^{\lfloor\log_2
    ///   |(x)_n|\rfloor-p+1}$.
    /// - If $(x)_n$ is nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |(x)_n|\rfloor-p}$.
    ///
    /// If the output has a precision, it is `prec`.
    ///
    /// Pochhammer's symbol, also called the rising factorial, is
    /// $$
    /// (x)_n = \prod_{j=0}^{n-1}(x+j) = x(x+1)\cdots(x+n-1),
    /// $$
    /// which is $\Gamma(x+n)/\Gamma(x)$ if $x$ is not a nonpositive integer. The result is rounded
    /// only once.
    ///
    /// Special cases:
    /// - $f(x,0,p,m)=1.0$
    /// - $f(x,n,p,m)=0.0$ if $x$ is an integer and $-n<x\leq 0$
    ///
    /// This function may overflow or underflow; this is handled as in [`Float::mul_prec_round`].
    ///
    /// The time that this function takes depends on the number of bits of $n$, but not otherwise on
    /// how large $n$ is. The result is correctly rounded, and this function always terminates: the
    /// cases where the result has few bits are found exactly.
    ///
    /// If you know you'll be using `Nearest`, consider using [`Float::pochhammer_rational_prec`]
    /// instead.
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
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("-10/3").unwrap();
    /// let n = Natural::from(10u32);
    ///
    /// let (y, o) = Float::pochhammer_rational_prec_round(x.clone(), n.clone(), 5, Floor);
    /// assert_eq!(y.to_string(), "992.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = Float::pochhammer_rational_prec_round(x.clone(), n.clone(), 20, Ceiling);
    /// assert_eq!(y.to_string(), "993.12793");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = Float::pochhammer_rational_prec_round(x, n, 20, Nearest);
    /// assert_eq!(y.to_string(), "993.12793");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn pochhammer_rational_prec_round(
        x: Rational,
        n: Natural,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        pochhammer_rational_prec_round_helper(&x, &n, prec, rm)
    }

    /// Computes Pochhammer's symbol $(x)_n$ of a [`Rational`] $x$ and a [`Natural`] $n$, rounding
    /// the result to the specified precision and with the specified rounding mode, and returning
    /// the result as a [`Float`]. The [`Rational`] is taken by value and the [`Natural`] by
    /// reference. An [`Ordering`] is also returned, indicating whether the rounded value is less
    /// than, equal to, or greater than the exact value.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,n,p,m) = (x)_n+\varepsilon.
    /// $$
    /// - If $(x)_n$ is zero, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_n$ is nonzero, and $m$ is not `Nearest`, then $|\varepsilon| < 2^{\lfloor\log_2
    ///   |(x)_n|\rfloor-p+1}$.
    /// - If $(x)_n$ is nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |(x)_n|\rfloor-p}$.
    ///
    /// See [`Float::pochhammer_rational_prec_round`] for the definition of Pochhammer's symbol, the
    /// special cases, and overflow and underflow.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`Float::pochhammer_rational_prec_val_ref`] instead.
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
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("-10/3").unwrap();
    /// let n = Natural::from(10u32);
    ///
    /// let (y, o) = Float::pochhammer_rational_prec_round_val_ref(x.clone(), &n, 5, Floor);
    /// assert_eq!(y.to_string(), "992.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = Float::pochhammer_rational_prec_round_val_ref(x.clone(), &n, 20, Ceiling);
    /// assert_eq!(y.to_string(), "993.12793");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = Float::pochhammer_rational_prec_round_val_ref(x, &n, 20, Nearest);
    /// assert_eq!(y.to_string(), "993.12793");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn pochhammer_rational_prec_round_val_ref(
        x: Rational,
        n: &Natural,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        pochhammer_rational_prec_round_helper(&x, n, prec, rm)
    }

    /// Computes Pochhammer's symbol $(x)_n$ of a [`Rational`] $x$ and a [`Natural`] $n$, rounding
    /// the result to the specified precision and with the specified rounding mode, and returning
    /// the result as a [`Float`]. The [`Rational`] is taken by reference and the [`Natural`] by
    /// value. An [`Ordering`] is also returned, indicating whether the rounded value is less than,
    /// equal to, or greater than the exact value.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,n,p,m) = (x)_n+\varepsilon.
    /// $$
    /// - If $(x)_n$ is zero, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_n$ is nonzero, and $m$ is not `Nearest`, then $|\varepsilon| < 2^{\lfloor\log_2
    ///   |(x)_n|\rfloor-p+1}$.
    /// - If $(x)_n$ is nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |(x)_n|\rfloor-p}$.
    ///
    /// See [`Float::pochhammer_rational_prec_round`] for the definition of Pochhammer's symbol, the
    /// special cases, and overflow and underflow.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`Float::pochhammer_rational_prec_ref_val`] instead.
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
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("-10/3").unwrap();
    /// let n = Natural::from(10u32);
    ///
    /// let (y, o) = Float::pochhammer_rational_prec_round_ref_val(&x, n.clone(), 5, Floor);
    /// assert_eq!(y.to_string(), "992.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = Float::pochhammer_rational_prec_round_ref_val(&x, n.clone(), 20, Ceiling);
    /// assert_eq!(y.to_string(), "993.12793");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = Float::pochhammer_rational_prec_round_ref_val(&x, n, 20, Nearest);
    /// assert_eq!(y.to_string(), "993.12793");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn pochhammer_rational_prec_round_ref_val(
        x: &Rational,
        n: Natural,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        pochhammer_rational_prec_round_helper(x, &n, prec, rm)
    }

    /// Computes Pochhammer's symbol $(x)_n$ of a [`Rational`] $x$ and a [`Natural`] $n$, rounding
    /// the result to the specified precision and with the specified rounding mode, and returning
    /// the result as a [`Float`]. The [`Rational`] and the [`Natural`] are both taken by reference.
    /// An [`Ordering`] is also returned, indicating whether the rounded value is less than, equal
    /// to, or greater than the exact value.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,n,p,m) = (x)_n+\varepsilon.
    /// $$
    /// - If $(x)_n$ is zero, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_n$ is nonzero, and $m$ is not `Nearest`, then $|\varepsilon| < 2^{\lfloor\log_2
    ///   |(x)_n|\rfloor-p+1}$.
    /// - If $(x)_n$ is nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |(x)_n|\rfloor-p}$.
    ///
    /// See [`Float::pochhammer_rational_prec_round`] for the definition of Pochhammer's symbol, the
    /// special cases, and overflow and underflow.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`Float::pochhammer_rational_prec_ref_ref`] instead.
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
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("-10/3").unwrap();
    /// let n = Natural::from(10u32);
    ///
    /// let (y, o) = Float::pochhammer_rational_prec_round_ref_ref(&x, &n, 5, Floor);
    /// assert_eq!(y.to_string(), "992.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = Float::pochhammer_rational_prec_round_ref_ref(&x, &n, 20, Ceiling);
    /// assert_eq!(y.to_string(), "993.12793");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = Float::pochhammer_rational_prec_round_ref_ref(&x, &n, 20, Nearest);
    /// assert_eq!(y.to_string(), "993.12793");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn pochhammer_rational_prec_round_ref_ref(
        x: &Rational,
        n: &Natural,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        pochhammer_rational_prec_round_helper(x, n, prec, rm)
    }

    /// Computes Pochhammer's symbol $(x)_n$ of a [`Rational`] $x$ and a [`Natural`] $n$, rounding
    /// the result to the nearest value of the specified precision, and returning the result as a
    /// [`Float`]. The [`Rational`] and the [`Natural`] are both taken by value. An [`Ordering`] is
    /// also returned, indicating whether the rounded value is less than, equal to, or greater than
    /// the exact value.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,n,p) = (x)_n+\varepsilon.
    /// $$
    /// - If $(x)_n$ is zero, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_n$ is nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2 |(x)_n|\rfloor-p}$.
    ///
    /// See [`Float::pochhammer_rational_prec_round`] for the definition of Pochhammer's symbol, the
    /// special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::pochhammer_rational_prec_round`] instead.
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
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("-10/3").unwrap();
    /// let n = Natural::from(10u32);
    ///
    /// let (y, o) = Float::pochhammer_rational_prec(x.clone(), n.clone(), 5);
    /// assert_eq!(y.to_string(), "992.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = Float::pochhammer_rational_prec(x, n, 20);
    /// assert_eq!(y.to_string(), "993.12793");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn pochhammer_rational_prec(x: Rational, n: Natural, prec: u64) -> (Self, Ordering) {
        pochhammer_rational_prec_round_helper(&x, &n, prec, Nearest)
    }

    /// Computes Pochhammer's symbol $(x)_n$ of a [`Rational`] $x$ and a [`Natural`] $n$, rounding
    /// the result to the nearest value of the specified precision, and returning the result as a
    /// [`Float`]. The [`Rational`] is taken by value and the [`Natural`] by reference. An
    /// [`Ordering`] is also returned, indicating whether the rounded value is less than, equal to,
    /// or greater than the exact value.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,n,p) = (x)_n+\varepsilon.
    /// $$
    /// - If $(x)_n$ is zero, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_n$ is nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2 |(x)_n|\rfloor-p}$.
    ///
    /// See [`Float::pochhammer_rational_prec_round`] for the definition of Pochhammer's symbol, the
    /// special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::pochhammer_rational_prec_round_val_ref`] instead.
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
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("-10/3").unwrap();
    /// let n = Natural::from(10u32);
    ///
    /// let (y, o) = Float::pochhammer_rational_prec_val_ref(x.clone(), &n, 5);
    /// assert_eq!(y.to_string(), "992.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = Float::pochhammer_rational_prec_val_ref(x, &n, 20);
    /// assert_eq!(y.to_string(), "993.12793");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn pochhammer_rational_prec_val_ref(
        x: Rational,
        n: &Natural,
        prec: u64,
    ) -> (Self, Ordering) {
        pochhammer_rational_prec_round_helper(&x, n, prec, Nearest)
    }

    /// Computes Pochhammer's symbol $(x)_n$ of a [`Rational`] $x$ and a [`Natural`] $n$, rounding
    /// the result to the nearest value of the specified precision, and returning the result as a
    /// [`Float`]. The [`Rational`] is taken by reference and the [`Natural`] by value. An
    /// [`Ordering`] is also returned, indicating whether the rounded value is less than, equal to,
    /// or greater than the exact value.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,n,p) = (x)_n+\varepsilon.
    /// $$
    /// - If $(x)_n$ is zero, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_n$ is nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2 |(x)_n|\rfloor-p}$.
    ///
    /// See [`Float::pochhammer_rational_prec_round`] for the definition of Pochhammer's symbol, the
    /// special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::pochhammer_rational_prec_round_ref_val`] instead.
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
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("-10/3").unwrap();
    /// let n = Natural::from(10u32);
    ///
    /// let (y, o) = Float::pochhammer_rational_prec_ref_val(&x, n.clone(), 5);
    /// assert_eq!(y.to_string(), "992.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = Float::pochhammer_rational_prec_ref_val(&x, n, 20);
    /// assert_eq!(y.to_string(), "993.12793");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn pochhammer_rational_prec_ref_val(
        x: &Rational,
        n: Natural,
        prec: u64,
    ) -> (Self, Ordering) {
        pochhammer_rational_prec_round_helper(x, &n, prec, Nearest)
    }

    /// Computes Pochhammer's symbol $(x)_n$ of a [`Rational`] $x$ and a [`Natural`] $n$, rounding
    /// the result to the nearest value of the specified precision, and returning the result as a
    /// [`Float`]. The [`Rational`] and the [`Natural`] are both taken by reference. An [`Ordering`]
    /// is also returned, indicating whether the rounded value is less than, equal to, or greater
    /// than the exact value.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,n,p) = (x)_n+\varepsilon.
    /// $$
    /// - If $(x)_n$ is zero, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_n$ is nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2 |(x)_n|\rfloor-p}$.
    ///
    /// See [`Float::pochhammer_rational_prec_round`] for the definition of Pochhammer's symbol, the
    /// special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::pochhammer_rational_prec_round_ref_ref`] instead.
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
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("-10/3").unwrap();
    /// let n = Natural::from(10u32);
    ///
    /// let (y, o) = Float::pochhammer_rational_prec_ref_ref(&x, &n, 5);
    /// assert_eq!(y.to_string(), "992.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = Float::pochhammer_rational_prec_ref_ref(&x, &n, 20);
    /// assert_eq!(y.to_string(), "993.12793");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn pochhammer_rational_prec_ref_ref(
        x: &Rational,
        n: &Natural,
        prec: u64,
    ) -> (Self, Ordering) {
        pochhammer_rational_prec_round_helper(x, n, prec, Nearest)
    }
}

impl Pochhammer<Natural> for Float {
    type Output = Self;

    /// Computes Pochhammer's symbol $(x)_n$ of a [`Float`] $x$ and a [`Natural`] $n$. The [`Float`]
    /// and the [`Natural`] are both taken by value.
    ///
    /// If the exact value is equidistant from two values with the output precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,n) = (x)_n+\varepsilon.
    /// $$
    /// - If $(x)_n$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_n$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |(x)_n|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the precision of the [`Float`].
    ///
    /// See [`Float::pochhammer_prec_round`] for the definition of Pochhammer's symbol, the special
    /// cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::pochhammer_round`] instead. If you want to specify the output precision, consider
    /// using [`Float::pochhammer_prec`]. If you want both of these things, consider using
    /// [`Float::pochhammer_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(m) = O(m^3 \log m)$
    ///
    /// $M(m) = O(m^2 \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $m$ is `max(self.significant_bits(),
    /// n.significant_bits())`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::gamma::traits::Pochhammer;
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    ///
    /// let x = Float::from_str("-3.3").unwrap();
    /// let n = Natural::from(10u32);
    /// assert_eq!(x.pochhammer(n).to_string(), "960.0");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    fn pochhammer(self, n: Natural) -> Self {
        let prec = self.significant_bits();
        pochhammer_prec_round_helper(&self, &n, prec, Nearest).0
    }
}

impl Pochhammer<&Natural> for Float {
    type Output = Self;

    /// Computes Pochhammer's symbol $(x)_n$ of a [`Float`] $x$ and a [`Natural`] $n$. The [`Float`]
    /// is taken by value and the [`Natural`] by reference.
    ///
    /// If the exact value is equidistant from two values with the output precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,n) = (x)_n+\varepsilon.
    /// $$
    /// - If $(x)_n$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_n$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |(x)_n|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the precision of the [`Float`].
    ///
    /// See [`Float::pochhammer_prec_round`] for the definition of Pochhammer's symbol, the special
    /// cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::pochhammer_round_val_ref`] instead. If you want to specify the output precision,
    /// consider using [`Float::pochhammer_prec_val_ref`]. If you want both of these things,
    /// consider using [`Float::pochhammer_prec_round_val_ref`].
    ///
    /// # Worst-case complexity
    /// $T(m) = O(m^3 \log m)$
    ///
    /// $M(m) = O(m^2 \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $m$ is `max(self.significant_bits(),
    /// n.significant_bits())`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::gamma::traits::Pochhammer;
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    ///
    /// let x = Float::from_str("-3.3").unwrap();
    /// let n = Natural::from(10u32);
    /// assert_eq!(x.pochhammer(&n).to_string(), "960.0");
    /// ```
    #[inline]
    fn pochhammer(self, n: &Natural) -> Self {
        let prec = self.significant_bits();
        pochhammer_prec_round_helper(&self, n, prec, Nearest).0
    }
}

impl Pochhammer<Natural> for &Float {
    type Output = Float;

    /// Computes Pochhammer's symbol $(x)_n$ of a [`Float`] $x$ and a [`Natural`] $n$. The [`Float`]
    /// is taken by reference and the [`Natural`] by value.
    ///
    /// If the exact value is equidistant from two values with the output precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,n) = (x)_n+\varepsilon.
    /// $$
    /// - If $(x)_n$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_n$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |(x)_n|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the precision of the [`Float`].
    ///
    /// See [`Float::pochhammer_prec_round`] for the definition of Pochhammer's symbol, the special
    /// cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::pochhammer_round_ref_val`] instead. If you want to specify the output precision,
    /// consider using [`Float::pochhammer_prec_ref_val`]. If you want both of these things,
    /// consider using [`Float::pochhammer_prec_round_ref_val`].
    ///
    /// # Worst-case complexity
    /// $T(m) = O(m^3 \log m)$
    ///
    /// $M(m) = O(m^2 \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $m$ is `max(self.significant_bits(),
    /// n.significant_bits())`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::gamma::traits::Pochhammer;
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    ///
    /// let x = Float::from_str("-3.3").unwrap();
    /// let n = Natural::from(10u32);
    /// assert_eq!((&x).pochhammer(n).to_string(), "960.0");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    fn pochhammer(self, n: Natural) -> Float {
        let prec = self.significant_bits();
        pochhammer_prec_round_helper(self, &n, prec, Nearest).0
    }
}

impl Pochhammer<&Natural> for &Float {
    type Output = Float;

    /// Computes Pochhammer's symbol $(x)_n$ of a [`Float`] $x$ and a [`Natural`] $n$. The [`Float`]
    /// and the [`Natural`] are both taken by reference.
    ///
    /// If the exact value is equidistant from two values with the output precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,n) = (x)_n+\varepsilon.
    /// $$
    /// - If $(x)_n$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_n$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |(x)_n|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the precision of the [`Float`].
    ///
    /// See [`Float::pochhammer_prec_round`] for the definition of Pochhammer's symbol, the special
    /// cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::pochhammer_round_ref_ref`] instead. If you want to specify the output precision,
    /// consider using [`Float::pochhammer_prec_ref_ref`]. If you want both of these things,
    /// consider using [`Float::pochhammer_prec_round_ref_ref`].
    ///
    /// # Worst-case complexity
    /// $T(m) = O(m^3 \log m)$
    ///
    /// $M(m) = O(m^2 \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $m$ is `max(self.significant_bits(),
    /// n.significant_bits())`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::gamma::traits::Pochhammer;
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    ///
    /// let x = Float::from_str("-3.3").unwrap();
    /// let n = Natural::from(10u32);
    /// assert_eq!((&x).pochhammer(&n).to_string(), "960.0");
    /// ```
    #[inline]
    fn pochhammer(self, n: &Natural) -> Float {
        let prec = self.significant_bits();
        pochhammer_prec_round_helper(self, n, prec, Nearest).0
    }
}

impl PochhammerAssign<Natural> for Float {
    /// Replaces a [`Float`] $x$ with Pochhammer's symbol $(x)_n$, where $n$ is a [`Natural`]. The
    /// [`Natural`] is taken by value.
    ///
    /// If the exact value is equidistant from two values with the output precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets (x)_n+\varepsilon.
    /// $$
    /// - If $(x)_n$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_n$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |(x)_n|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the precision of the [`Float`].
    ///
    /// See [`Float::pochhammer_prec_round`] for the definition of Pochhammer's symbol, the special
    /// cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::pochhammer_round_assign`] instead. If you want to specify the output precision,
    /// consider using [`Float::pochhammer_prec_assign`]. If you want both of these things, consider
    /// using [`Float::pochhammer_prec_round_assign`].
    ///
    /// # Worst-case complexity
    /// $T(m) = O(m^3 \log m)$
    ///
    /// $M(m) = O(m^2 \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $m$ is `max(self.significant_bits(),
    /// n.significant_bits())`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::gamma::traits::PochhammerAssign;
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    ///
    /// let n = Natural::from(10u32);
    /// let mut x = Float::from_str("-3.3").unwrap();
    /// x.pochhammer_assign(n);
    /// assert_eq!(x.to_string(), "960.0");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    fn pochhammer_assign(&mut self, n: Natural) {
        let prec = self.significant_bits();
        *self = pochhammer_prec_round_helper(self, &n, prec, Nearest).0;
    }
}

impl PochhammerAssign<&Natural> for Float {
    /// Replaces a [`Float`] $x$ with Pochhammer's symbol $(x)_n$, where $n$ is a [`Natural`]. The
    /// [`Natural`] is taken by reference.
    ///
    /// If the exact value is equidistant from two values with the output precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets (x)_n+\varepsilon.
    /// $$
    /// - If $(x)_n$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_n$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |(x)_n|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the precision of the [`Float`].
    ///
    /// See [`Float::pochhammer_prec_round`] for the definition of Pochhammer's symbol, the special
    /// cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::pochhammer_round_assign_ref`] instead. If you want to specify the output precision,
    /// consider using [`Float::pochhammer_prec_assign_ref`]. If you want both of these things,
    /// consider using [`Float::pochhammer_prec_round_assign_ref`].
    ///
    /// # Worst-case complexity
    /// $T(m) = O(m^3 \log m)$
    ///
    /// $M(m) = O(m^2 \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $m$ is `max(self.significant_bits(),
    /// n.significant_bits())`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::gamma::traits::PochhammerAssign;
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    ///
    /// let n = Natural::from(10u32);
    /// let mut x = Float::from_str("-3.3").unwrap();
    /// x.pochhammer_assign(&n);
    /// assert_eq!(x.to_string(), "960.0");
    /// ```
    #[inline]
    fn pochhammer_assign(&mut self, n: &Natural) {
        let prec = self.significant_bits();
        *self = pochhammer_prec_round_helper(self, n, prec, Nearest).0;
    }
}

/// Computes Pochhammer's symbol $(x)_n$ of a primitive float $x$ and a [`Natural`] $n$.
///
/// $$
/// f(x,n) = (x)_n+\varepsilon.
/// $$
/// - If $(x)_n$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
/// - If $(x)_n$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
///   |(x)_n|\rfloor-p}$.
///
/// Here $p$ is the precision of the output (typically 24 if `T` is a [`f32`] and 53 if `T` is a
/// [`f64`], but less if the output is subnormal).
///
/// See [`Float::pochhammer_prec_round`] for the definition of Pochhammer's symbol.
///
/// Special cases:
/// - $f(\text{NaN},n)=\text{NaN}$
/// - $f(x,0)=1.0$ if $x$ is not `NaN`
/// - $f(\infty,n)=\infty$ if $n>0$
/// - $f(-\infty,n)=\infty$ if $n$ is even and $n>0$, and $-\infty$ if $n$ is odd
/// - $f(\pm0.0,n)=\pm0.0$ if $n>0$
/// - $f(x,n)=0.0$ if $x$ is a negative integer and $x>-n$
///
/// This function may overflow or underflow.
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
/// use malachite_base::num::float::NiceFloat;
/// use malachite_float::float::gamma::pochhammer::primitive_float_pochhammer;
/// use malachite_nz::natural::Natural;
///
/// let n = Natural::from(10u32);
/// assert_eq!(
///     NiceFloat(primitive_float_pochhammer(-3.3f32, &n)),
///     NiceFloat(942.7391)
/// );
/// assert_eq!(
///     NiceFloat(primitive_float_pochhammer(-3.3f64, &n)),
///     NiceFloat(942.7391572598997)
/// );
/// ```
#[allow(clippy::type_repetition_in_bounds)]
#[inline]
pub fn primitive_float_pochhammer<T: PrimitiveFloat>(x: T, n: &Natural) -> T
where
    Float: From<T> + PartialOrd<T>,
    for<'a> T: ExactFrom<&'a Float> + RoundingFrom<&'a Float>,
{
    emulate_float_to_float_fn(|x, prec| x.pochhammer_prec_val_ref(n, prec), x)
}

/// Computes Pochhammer's symbol $(x)_n$ of a [`Rational`] $x$ and a [`Natural`] $n$, returning the
/// result as a primitive float.
///
/// $$
/// f(x,n) = (x)_n+\varepsilon.
/// $$
/// - If $(x)_n$ is zero, $\varepsilon$ may be ignored or assumed to be 0.
/// - If $(x)_n$ is nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2 |(x)_n|\rfloor-p}$.
///
/// Here $p$ is the precision of the output (typically 24 if `T` is a [`f32`] and 53 if `T` is a
/// [`f64`], but less if the output is subnormal).
///
/// See [`Float::pochhammer_prec_round`] for the definition of Pochhammer's symbol.
///
/// Special cases:
/// - $f(x,0)=1.0$
/// - $f(x,n)=0.0$ if $x$ is an integer and $-n<x\leq 0$
///
/// This function may overflow or underflow.
///
/// # Worst-case complexity
/// $T(m) = O(m^3 \log m)$
///
/// $M(m) = O(m^2 \log m)$
///
/// where $T$ is time, $M$ is additional memory, and $m$ is `max(x.significant_bits(),
/// n.significant_bits())`.
///
/// # Examples
/// ```
/// use malachite_base::num::float::NiceFloat;
/// use malachite_float::float::gamma::pochhammer::primitive_float_pochhammer_rational;
/// use malachite_nz::natural::Natural;
/// use malachite_q::Rational;
///
/// let n = Natural::from(10u32);
/// let x = Rational::from_signeds(-10, 3);
/// assert_eq!(
///     NiceFloat(primitive_float_pochhammer_rational::<f32>(&x, &n)),
///     NiceFloat(993.12775)
/// );
/// assert_eq!(
///     NiceFloat(primitive_float_pochhammer_rational::<f64>(&x, &n)),
///     NiceFloat(993.127741367339)
/// );
/// ```
#[allow(clippy::type_repetition_in_bounds)]
#[inline]
pub fn primitive_float_pochhammer_rational<T: PrimitiveFloat>(x: &Rational, n: &Natural) -> T
where
    Float: PartialOrd<T>,
    for<'a> T: ExactFrom<&'a Float> + RoundingFrom<&'a Float>,
{
    emulate_rational_to_float_fn(
        |x, prec| Float::pochhammer_rational_prec_ref_ref(x, n, prec),
        x,
    )
}
