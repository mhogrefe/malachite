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
use crate::big_exponent_float::gamma::polygamma::{polygamma_helper, polygamma_rational_helper};
use crate::{Float, emulate_float_to_float_fn, emulate_rational_to_float_fn};
use core::cmp::Ordering::{self, *};
use malachite_base::num::arithmetic::traits::Parity;
use malachite_base::num::basic::floats::PrimitiveFloat;
use malachite_base::num::conversion::traits::{ExactFrom, IsInteger, RoundingFrom};
use malachite_base::num::gamma::traits::{Polygamma, PolygammaAssign};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::natural::Natural;
use malachite_q::Rational;

// The limit at 0 from the right, or from the left
const fn polygamma_at_zero(n_is_odd: bool, from_right: bool) -> (Float, Ordering) {
    (
        if n_is_odd || !from_right {
            float_infinity!()
        } else {
            float_negative_infinity!()
        },
        Equal,
    )
}

// psi_n(x), rounded to `prec` bits with `rm`. The infinite results at the zeros are the limits from
// the sides that their signs indicate.
//
// This is equivalent to `polygammaPrecRound` from `AzFloat/Special.lean`, Azurite, except that it
// has no fuel.
pub(crate) fn polygamma_prec_round_helper(
    x: &Float,
    n: &Natural,
    prec: u64,
    rm: RoundingMode,
) -> (Float, Ordering) {
    assert_ne!(prec, 0);
    match x {
        Float(NaN | Infinity { sign: false }) => (float_nan!(), Equal),
        Float(Infinity { sign: true }) => (
            if *n == 0u32 {
                float_infinity!()
            } else {
                float_zero!()
            },
            Equal,
        ),
        Float(Zero { sign }) => polygamma_at_zero(n.odd(), *sign),
        Float(Finite { sign: false, .. }) if x.is_integer() => (
            if n.odd() {
                float_infinity!()
            } else {
                float_nan!()
            },
            Equal,
        ),
        Float(Finite { .. }) => {
            let (y, o) = polygamma_helper(&BigExponentFloat::from(x), n, prec, rm);
            float_from_rounded_big_exponent_float(y, o, prec, rm)
        }
    }
}

// psi_n(q) for a `Rational` q, rounded to `prec` bits with `rm`. 0 is treated as a positive zero.
//
// This is equivalent to `polygammaRatPrecRound` from `AzFloat/Special.lean`, Azurite, except that
// it has no fuel.
pub(crate) fn polygamma_rational_prec_round_helper(
    q: &Rational,
    n: &Natural,
    prec: u64,
    rm: RoundingMode,
) -> (Float, Ordering) {
    assert_ne!(prec, 0);
    if *q == 0u32 {
        polygamma_at_zero(n.odd(), true)
    } else if *q < 0u32 && q.is_integer() {
        (
            if n.odd() {
                float_infinity!()
            } else {
                float_nan!()
            },
            Equal,
        )
    } else {
        let (y, o) = polygamma_rational_helper(q, n, prec, rm);
        float_from_rounded_big_exponent_float(y, o, prec, rm)
    }
}

impl Float {
    /// Computes the polygamma function $\psi^{(n)}(x)$ of a [`Float`] $x$, where $n$ is a
    /// [`Natural`], rounding the result to the specified precision and with the specified rounding
    /// mode. The [`Float`] and the [`Natural`] are both taken by value. An [`Ordering`] is also
    /// returned, indicating whether the rounded value is less than, equal to, or greater than the
    /// exact value. Although `NaN`s are not comparable to any [`Float`], whenever this function
    /// returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,n,p,m) = \psi^{(n)}(x)+\varepsilon.
    /// $$
    /// - If $\psi^{(n)}(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to
    ///   be 0.
    /// - If $\psi^{(n)}(x)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |\psi^{(n)}(x)|\rfloor-p+1}$.
    /// - If $\psi^{(n)}(x)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\psi^{(n)}(x)|\rfloor-p}$.
    ///
    /// If the output has a precision, it is `prec`.
    ///
    /// The polygamma function $\psi^{(n)}(x)$ is the $n$th derivative of the digamma function
    /// $\psi(x) = \Gamma'(x)/\Gamma(x)$. If $n>0$,
    /// $$
    /// \psi^{(n)}(x) = (-1)^{n+1}n!\sum_{j=0}^\infty\frac{1}{(x+j)^{n+1}}.
    /// $$
    /// It has poles at $0, -1, -2, \ldots$.
    ///
    /// Special cases:
    /// - $f(\text{NaN},n,p,m)=\text{NaN}$
    /// - $f(\infty,0,p,m)=\infty$, and $f(\infty,n,p,m)=0.0$ if $n>0$
    /// - $f(-\infty,n,p,m)=\text{NaN}$
    /// - $f(0.0,n,p,m)=\infty$ if $n$ is odd, and $-\infty$ if $n$ is even
    /// - $f(-0.0,n,p,m)=\infty$
    /// - $f(x,n,p,m)=\infty$ if $x$ is a negative integer and $n$ is odd, and $\text{NaN}$ if $x$
    ///   is a negative integer and $n$ is even
    ///
    /// This function may overflow or underflow; this is handled as in [`Float::mul_prec_round`].
    ///
    /// The time that this function takes depends on the number of bits of $n$, but not otherwise on
    /// how large $n$ is.
    ///
    /// The result is correctly rounded. Finding it takes $\psi^{(n)}(x)$ not to be a rounding
    /// boundary, which is a number with at most `prec + 1` significant bits. Nothing suggests that
    /// this ever fails, but it has only been proven for some $x$, such as the positive integers and
    /// the half-integers if $n>0$; and this function would not terminate if it did fail.
    ///
    /// If you know you'll be using `Nearest`, consider using [`Float::polygamma_prec`] instead. If
    /// you know that your target precision is the precision of the input, consider using
    /// [`Float::polygamma_round`] instead.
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
    /// use malachite_base::num::basic::traits::Two;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Float::from_str("3.3").unwrap();
    /// let n = Natural::TWO;
    ///
    /// let (y, o) = x.clone().polygamma_prec_round(n.clone(), 5, Floor);
    /// assert_eq!(y.to_string(), "-0.125");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.clone().polygamma_prec_round(n.clone(), 20, Ceiling);
    /// assert_eq!(y.to_string(), "-0.12268484");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.polygamma_prec_round(n, 20, Nearest);
    /// assert_eq!(y.to_string(), "-0.12268496");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn polygamma_prec_round(self, n: Natural, prec: u64, rm: RoundingMode) -> (Self, Ordering) {
        polygamma_prec_round_helper(&self, &n, prec, rm)
    }

    /// Computes the polygamma function $\psi^{(n)}(x)$ of a [`Float`] $x$, where $n$ is a
    /// [`Natural`], rounding the result to the specified precision and with the specified rounding
    /// mode. The [`Float`] is taken by value and the [`Natural`] by reference. An [`Ordering`] is
    /// also returned, indicating whether the rounded value is less than, equal to, or greater than
    /// the exact value. Although `NaN`s are not comparable to any [`Float`], whenever this function
    /// returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,n,p,m) = \psi^{(n)}(x)+\varepsilon.
    /// $$
    /// - If $\psi^{(n)}(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to
    ///   be 0.
    /// - If $\psi^{(n)}(x)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |\psi^{(n)}(x)|\rfloor-p+1}$.
    /// - If $\psi^{(n)}(x)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\psi^{(n)}(x)|\rfloor-p}$.
    ///
    /// See [`Float::polygamma_prec_round`] for the definition of the polygamma function, the
    /// special cases, and overflow and underflow.
    ///
    /// If you know you'll be using `Nearest`, consider using [`Float::polygamma_prec_val_ref`]
    /// instead. If you know that your target precision is the precision of the input, consider
    /// using [`Float::polygamma_round_val_ref`] instead.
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
    /// use malachite_base::num::basic::traits::Two;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Float::from_str("3.3").unwrap();
    /// let n = Natural::TWO;
    ///
    /// let (y, o) = x.clone().polygamma_prec_round_val_ref(&n, 5, Floor);
    /// assert_eq!(y.to_string(), "-0.125");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.clone().polygamma_prec_round_val_ref(&n, 20, Ceiling);
    /// assert_eq!(y.to_string(), "-0.12268484");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.polygamma_prec_round_val_ref(&n, 20, Nearest);
    /// assert_eq!(y.to_string(), "-0.12268496");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn polygamma_prec_round_val_ref(
        self,
        n: &Natural,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        polygamma_prec_round_helper(&self, n, prec, rm)
    }

    /// Computes the polygamma function $\psi^{(n)}(x)$ of a [`Float`] $x$, where $n$ is a
    /// [`Natural`], rounding the result to the specified precision and with the specified rounding
    /// mode. The [`Float`] is taken by reference and the [`Natural`] by value. An [`Ordering`] is
    /// also returned, indicating whether the rounded value is less than, equal to, or greater than
    /// the exact value. Although `NaN`s are not comparable to any [`Float`], whenever this function
    /// returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,n,p,m) = \psi^{(n)}(x)+\varepsilon.
    /// $$
    /// - If $\psi^{(n)}(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to
    ///   be 0.
    /// - If $\psi^{(n)}(x)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |\psi^{(n)}(x)|\rfloor-p+1}$.
    /// - If $\psi^{(n)}(x)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\psi^{(n)}(x)|\rfloor-p}$.
    ///
    /// See [`Float::polygamma_prec_round`] for the definition of the polygamma function, the
    /// special cases, and overflow and underflow.
    ///
    /// If you know you'll be using `Nearest`, consider using [`Float::polygamma_prec_ref_val`]
    /// instead. If you know that your target precision is the precision of the input, consider
    /// using [`Float::polygamma_round_ref_val`] instead.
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
    /// use malachite_base::num::basic::traits::Two;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Float::from_str("3.3").unwrap();
    /// let n = Natural::TWO;
    ///
    /// let (y, o) = x.polygamma_prec_round_ref_val(n.clone(), 5, Floor);
    /// assert_eq!(y.to_string(), "-0.125");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.polygamma_prec_round_ref_val(n.clone(), 20, Ceiling);
    /// assert_eq!(y.to_string(), "-0.12268484");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.polygamma_prec_round_ref_val(n, 20, Nearest);
    /// assert_eq!(y.to_string(), "-0.12268496");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn polygamma_prec_round_ref_val(
        &self,
        n: Natural,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        polygamma_prec_round_helper(self, &n, prec, rm)
    }

    /// Computes the polygamma function $\psi^{(n)}(x)$ of a [`Float`] $x$, where $n$ is a
    /// [`Natural`], rounding the result to the specified precision and with the specified rounding
    /// mode. The [`Float`] and the [`Natural`] are both taken by reference. An [`Ordering`] is also
    /// returned, indicating whether the rounded value is less than, equal to, or greater than the
    /// exact value. Although `NaN`s are not comparable to any [`Float`], whenever this function
    /// returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,n,p,m) = \psi^{(n)}(x)+\varepsilon.
    /// $$
    /// - If $\psi^{(n)}(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to
    ///   be 0.
    /// - If $\psi^{(n)}(x)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |\psi^{(n)}(x)|\rfloor-p+1}$.
    /// - If $\psi^{(n)}(x)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\psi^{(n)}(x)|\rfloor-p}$.
    ///
    /// See [`Float::polygamma_prec_round`] for the definition of the polygamma function, the
    /// special cases, and overflow and underflow.
    ///
    /// If you know you'll be using `Nearest`, consider using [`Float::polygamma_prec_ref_ref`]
    /// instead. If you know that your target precision is the precision of the input, consider
    /// using [`Float::polygamma_round_ref_ref`] instead.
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
    /// use malachite_base::num::basic::traits::Two;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Float::from_str("3.3").unwrap();
    /// let n = Natural::TWO;
    ///
    /// let (y, o) = x.polygamma_prec_round_ref_ref(&n, 5, Floor);
    /// assert_eq!(y.to_string(), "-0.125");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.polygamma_prec_round_ref_ref(&n, 20, Ceiling);
    /// assert_eq!(y.to_string(), "-0.12268484");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.polygamma_prec_round_ref_ref(&n, 20, Nearest);
    /// assert_eq!(y.to_string(), "-0.12268496");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn polygamma_prec_round_ref_ref(
        &self,
        n: &Natural,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        polygamma_prec_round_helper(self, n, prec, rm)
    }

    /// Replaces a [`Float`] $x$ with the polygamma function $\psi^{(n)}(x)$, where $n$ is a
    /// [`Natural`], rounding the result to the specified precision and with the specified rounding
    /// mode. The [`Natural`] is taken by value. An [`Ordering`] is returned, indicating whether the
    /// rounded value is less than, equal to, or greater than the exact value. Although `NaN`s are
    /// not comparable to any [`Float`], whenever this function sets the [`Float`] to `NaN` it also
    /// returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \psi^{(n)}(x)+\varepsilon.
    /// $$
    /// - If $\psi^{(n)}(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to
    ///   be 0.
    /// - If $\psi^{(n)}(x)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |\psi^{(n)}(x)|\rfloor-p+1}$.
    /// - If $\psi^{(n)}(x)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\psi^{(n)}(x)|\rfloor-p}$.
    ///
    /// See [`Float::polygamma_prec_round`] for the definition of the polygamma function, the
    /// special cases, and overflow and underflow.
    ///
    /// If you know you'll be using `Nearest`, consider using [`Float::polygamma_prec_assign`]
    /// instead. If you know that your target precision is the precision of the input, consider
    /// using [`Float::polygamma_round_assign`] instead.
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
    /// use malachite_base::num::basic::traits::Two;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let n = Natural::TWO;
    ///
    /// let mut x = Float::from_str("3.3").unwrap();
    /// assert_eq!(x.polygamma_prec_round_assign(n.clone(), 5, Floor), Less);
    /// assert_eq!(x.to_string(), "-0.125");
    ///
    /// let mut x = Float::from_str("3.3").unwrap();
    /// assert_eq!(
    ///     x.polygamma_prec_round_assign(n.clone(), 20, Ceiling),
    ///     Greater
    /// );
    /// assert_eq!(x.to_string(), "-0.12268484");
    ///
    /// let mut x = Float::from_str("3.3").unwrap();
    /// assert_eq!(x.polygamma_prec_round_assign(n, 20, Nearest), Less);
    /// assert_eq!(x.to_string(), "-0.12268496");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn polygamma_prec_round_assign(
        &mut self,
        n: Natural,
        prec: u64,
        rm: RoundingMode,
    ) -> Ordering {
        let (y, o) = polygamma_prec_round_helper(self, &n, prec, rm);
        *self = y;
        o
    }

    /// Replaces a [`Float`] $x$ with the polygamma function $\psi^{(n)}(x)$, where $n$ is a
    /// [`Natural`], rounding the result to the specified precision and with the specified rounding
    /// mode. The [`Natural`] is taken by reference. An [`Ordering`] is returned, indicating whether
    /// the rounded value is less than, equal to, or greater than the exact value. Although `NaN`s
    /// are not comparable to any [`Float`], whenever this function sets the [`Float`] to `NaN` it
    /// also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \psi^{(n)}(x)+\varepsilon.
    /// $$
    /// - If $\psi^{(n)}(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to
    ///   be 0.
    /// - If $\psi^{(n)}(x)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |\psi^{(n)}(x)|\rfloor-p+1}$.
    /// - If $\psi^{(n)}(x)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\psi^{(n)}(x)|\rfloor-p}$.
    ///
    /// See [`Float::polygamma_prec_round`] for the definition of the polygamma function, the
    /// special cases, and overflow and underflow.
    ///
    /// If you know you'll be using `Nearest`, consider using [`Float::polygamma_prec_assign_ref`]
    /// instead. If you know that your target precision is the precision of the input, consider
    /// using [`Float::polygamma_round_assign_ref`] instead.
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
    /// use malachite_base::num::basic::traits::Two;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let n = Natural::TWO;
    ///
    /// let mut x = Float::from_str("3.3").unwrap();
    /// assert_eq!(x.polygamma_prec_round_assign_ref(&n, 5, Floor), Less);
    /// assert_eq!(x.to_string(), "-0.125");
    ///
    /// let mut x = Float::from_str("3.3").unwrap();
    /// assert_eq!(x.polygamma_prec_round_assign_ref(&n, 20, Ceiling), Greater);
    /// assert_eq!(x.to_string(), "-0.12268484");
    ///
    /// let mut x = Float::from_str("3.3").unwrap();
    /// assert_eq!(x.polygamma_prec_round_assign_ref(&n, 20, Nearest), Less);
    /// assert_eq!(x.to_string(), "-0.12268496");
    /// ```
    #[inline]
    pub fn polygamma_prec_round_assign_ref(
        &mut self,
        n: &Natural,
        prec: u64,
        rm: RoundingMode,
    ) -> Ordering {
        let (y, o) = polygamma_prec_round_helper(self, n, prec, rm);
        *self = y;
        o
    }

    /// Computes the polygamma function $\psi^{(n)}(x)$ of a [`Float`] $x$, where $n$ is a
    /// [`Natural`], rounding the result to the nearest value of the specified precision. The
    /// [`Float`] and the [`Natural`] are both taken by value. An [`Ordering`] is also returned,
    /// indicating whether the rounded value is less than, equal to, or greater than the exact
    /// value. Although `NaN`s are not comparable to any [`Float`], whenever this function returns a
    /// `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,n,p) = \psi^{(n)}(x)+\varepsilon.
    /// $$
    /// - If $\psi^{(n)}(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to
    ///   be 0.
    /// - If $\psi^{(n)}(x)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\psi^{(n)}(x)|\rfloor-p}$.
    ///
    /// See [`Float::polygamma_prec_round`] for the definition of the polygamma function, the
    /// special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::polygamma_prec_round`] instead.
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
    /// use malachite_base::num::basic::traits::Two;
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Float::from_str("3.3").unwrap();
    /// let n = Natural::TWO;
    ///
    /// let (y, o) = x.clone().polygamma_prec(n.clone(), 5);
    /// assert_eq!(y.to_string(), "-0.121");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.polygamma_prec(n, 20);
    /// assert_eq!(y.to_string(), "-0.12268496");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn polygamma_prec(self, n: Natural, prec: u64) -> (Self, Ordering) {
        polygamma_prec_round_helper(&self, &n, prec, Nearest)
    }

    /// Computes the polygamma function $\psi^{(n)}(x)$ of a [`Float`] $x$, where $n$ is a
    /// [`Natural`], rounding the result to the nearest value of the specified precision. The
    /// [`Float`] is taken by value and the [`Natural`] by reference. An [`Ordering`] is also
    /// returned, indicating whether the rounded value is less than, equal to, or greater than the
    /// exact value. Although `NaN`s are not comparable to any [`Float`], whenever this function
    /// returns a `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,n,p) = \psi^{(n)}(x)+\varepsilon.
    /// $$
    /// - If $\psi^{(n)}(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to
    ///   be 0.
    /// - If $\psi^{(n)}(x)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\psi^{(n)}(x)|\rfloor-p}$.
    ///
    /// See [`Float::polygamma_prec_round`] for the definition of the polygamma function, the
    /// special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::polygamma_prec_round_val_ref`] instead.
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
    /// use malachite_base::num::basic::traits::Two;
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Float::from_str("3.3").unwrap();
    /// let n = Natural::TWO;
    ///
    /// let (y, o) = x.clone().polygamma_prec_val_ref(&n, 5);
    /// assert_eq!(y.to_string(), "-0.121");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.polygamma_prec_val_ref(&n, 20);
    /// assert_eq!(y.to_string(), "-0.12268496");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn polygamma_prec_val_ref(self, n: &Natural, prec: u64) -> (Self, Ordering) {
        polygamma_prec_round_helper(&self, n, prec, Nearest)
    }

    /// Computes the polygamma function $\psi^{(n)}(x)$ of a [`Float`] $x$, where $n$ is a
    /// [`Natural`], rounding the result to the nearest value of the specified precision. The
    /// [`Float`] is taken by reference and the [`Natural`] by value. An [`Ordering`] is also
    /// returned, indicating whether the rounded value is less than, equal to, or greater than the
    /// exact value. Although `NaN`s are not comparable to any [`Float`], whenever this function
    /// returns a `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,n,p) = \psi^{(n)}(x)+\varepsilon.
    /// $$
    /// - If $\psi^{(n)}(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to
    ///   be 0.
    /// - If $\psi^{(n)}(x)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\psi^{(n)}(x)|\rfloor-p}$.
    ///
    /// See [`Float::polygamma_prec_round`] for the definition of the polygamma function, the
    /// special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::polygamma_prec_round_ref_val`] instead.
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
    /// use malachite_base::num::basic::traits::Two;
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Float::from_str("3.3").unwrap();
    /// let n = Natural::TWO;
    ///
    /// let (y, o) = x.polygamma_prec_ref_val(n.clone(), 5);
    /// assert_eq!(y.to_string(), "-0.121");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.polygamma_prec_ref_val(n, 20);
    /// assert_eq!(y.to_string(), "-0.12268496");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn polygamma_prec_ref_val(&self, n: Natural, prec: u64) -> (Self, Ordering) {
        polygamma_prec_round_helper(self, &n, prec, Nearest)
    }

    /// Computes the polygamma function $\psi^{(n)}(x)$ of a [`Float`] $x$, where $n$ is a
    /// [`Natural`], rounding the result to the nearest value of the specified precision. The
    /// [`Float`] and the [`Natural`] are both taken by reference. An [`Ordering`] is also returned,
    /// indicating whether the rounded value is less than, equal to, or greater than the exact
    /// value. Although `NaN`s are not comparable to any [`Float`], whenever this function returns a
    /// `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,n,p) = \psi^{(n)}(x)+\varepsilon.
    /// $$
    /// - If $\psi^{(n)}(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to
    ///   be 0.
    /// - If $\psi^{(n)}(x)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\psi^{(n)}(x)|\rfloor-p}$.
    ///
    /// See [`Float::polygamma_prec_round`] for the definition of the polygamma function, the
    /// special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::polygamma_prec_round_ref_ref`] instead.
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
    /// use malachite_base::num::basic::traits::Two;
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Float::from_str("3.3").unwrap();
    /// let n = Natural::TWO;
    ///
    /// let (y, o) = x.polygamma_prec_ref_ref(&n, 5);
    /// assert_eq!(y.to_string(), "-0.121");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.polygamma_prec_ref_ref(&n, 20);
    /// assert_eq!(y.to_string(), "-0.12268496");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn polygamma_prec_ref_ref(&self, n: &Natural, prec: u64) -> (Self, Ordering) {
        polygamma_prec_round_helper(self, n, prec, Nearest)
    }

    /// Replaces a [`Float`] $x$ with the polygamma function $\psi^{(n)}(x)$, where $n$ is a
    /// [`Natural`], rounding the result to the nearest value of the specified precision. The
    /// [`Natural`] is taken by value. An [`Ordering`] is returned, indicating whether the rounded
    /// value is less than, equal to, or greater than the exact value. Although `NaN`s are not
    /// comparable to any [`Float`], whenever this function sets the [`Float`] to `NaN` it also
    /// returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets \psi^{(n)}(x)+\varepsilon.
    /// $$
    /// - If $\psi^{(n)}(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to
    ///   be 0.
    /// - If $\psi^{(n)}(x)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\psi^{(n)}(x)|\rfloor-p}$.
    ///
    /// See [`Float::polygamma_prec_round`] for the definition of the polygamma function, the
    /// special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::polygamma_prec_round_assign`] instead.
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
    /// use malachite_base::num::basic::traits::Two;
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let n = Natural::TWO;
    ///
    /// let mut x = Float::from_str("3.3").unwrap();
    /// assert_eq!(x.polygamma_prec_assign(n.clone(), 5), Greater);
    /// assert_eq!(x.to_string(), "-0.121");
    ///
    /// let mut x = Float::from_str("3.3").unwrap();
    /// assert_eq!(x.polygamma_prec_assign(n, 20), Less);
    /// assert_eq!(x.to_string(), "-0.12268496");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn polygamma_prec_assign(&mut self, n: Natural, prec: u64) -> Ordering {
        let (y, o) = polygamma_prec_round_helper(self, &n, prec, Nearest);
        *self = y;
        o
    }

    /// Replaces a [`Float`] $x$ with the polygamma function $\psi^{(n)}(x)$, where $n$ is a
    /// [`Natural`], rounding the result to the nearest value of the specified precision. The
    /// [`Natural`] is taken by reference. An [`Ordering`] is returned, indicating whether the
    /// rounded value is less than, equal to, or greater than the exact value. Although `NaN`s are
    /// not comparable to any [`Float`], whenever this function sets the [`Float`] to `NaN` it also
    /// returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets \psi^{(n)}(x)+\varepsilon.
    /// $$
    /// - If $\psi^{(n)}(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to
    ///   be 0.
    /// - If $\psi^{(n)}(x)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\psi^{(n)}(x)|\rfloor-p}$.
    ///
    /// See [`Float::polygamma_prec_round`] for the definition of the polygamma function, the
    /// special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::polygamma_prec_round_assign_ref`] instead.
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
    /// use malachite_base::num::basic::traits::Two;
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let n = Natural::TWO;
    ///
    /// let mut x = Float::from_str("3.3").unwrap();
    /// assert_eq!(x.polygamma_prec_assign_ref(&n, 5), Greater);
    /// assert_eq!(x.to_string(), "-0.121");
    ///
    /// let mut x = Float::from_str("3.3").unwrap();
    /// assert_eq!(x.polygamma_prec_assign_ref(&n, 20), Less);
    /// assert_eq!(x.to_string(), "-0.12268496");
    /// ```
    #[inline]
    pub fn polygamma_prec_assign_ref(&mut self, n: &Natural, prec: u64) -> Ordering {
        let (y, o) = polygamma_prec_round_helper(self, n, prec, Nearest);
        *self = y;
        o
    }

    /// Computes the polygamma function $\psi^{(n)}(x)$ of a [`Float`] $x$, where $n$ is a
    /// [`Natural`], rounding the result with the specified rounding mode. The [`Float`] and the
    /// [`Natural`] are both taken by value. An [`Ordering`] is also returned, indicating whether
    /// the rounded value is less than, equal to, or greater than the exact value. Although `NaN`s
    /// are not comparable to any [`Float`], whenever this function returns a `NaN` it also returns
    /// `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,n,m) = \psi^{(n)}(x)+\varepsilon.
    /// $$
    /// - If $\psi^{(n)}(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to
    ///   be 0.
    /// - If $\psi^{(n)}(x)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |\psi^{(n)}(x)|\rfloor-p+1}$.
    /// - If $\psi^{(n)}(x)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\psi^{(n)}(x)|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the precision of the [`Float`].
    ///
    /// See [`Float::polygamma_prec_round`] for the definition of the polygamma function, the
    /// special cases, and overflow and underflow.
    ///
    /// If you want to specify an output precision, consider using [`Float::polygamma_prec_round`]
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
    /// use malachite_base::num::basic::traits::Two;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Float::from_str("3.3").unwrap();
    /// let n = Natural::TWO;
    ///
    /// let (y, o) = x.clone().polygamma_round(n.clone(), Floor);
    /// assert_eq!(y.to_string(), "-0.1230");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.polygamma_round(n, Ceiling);
    /// assert_eq!(y.to_string(), "-0.1221");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn polygamma_round(self, n: Natural, rm: RoundingMode) -> (Self, Ordering) {
        let prec = self.significant_bits();
        polygamma_prec_round_helper(&self, &n, prec, rm)
    }

    /// Computes the polygamma function $\psi^{(n)}(x)$ of a [`Float`] $x$, where $n$ is a
    /// [`Natural`], rounding the result with the specified rounding mode. The [`Float`] is taken by
    /// value and the [`Natural`] by reference. An [`Ordering`] is also returned, indicating whether
    /// the rounded value is less than, equal to, or greater than the exact value. Although `NaN`s
    /// are not comparable to any [`Float`], whenever this function returns a `NaN` it also returns
    /// `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,n,m) = \psi^{(n)}(x)+\varepsilon.
    /// $$
    /// - If $\psi^{(n)}(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to
    ///   be 0.
    /// - If $\psi^{(n)}(x)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |\psi^{(n)}(x)|\rfloor-p+1}$.
    /// - If $\psi^{(n)}(x)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\psi^{(n)}(x)|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the precision of the [`Float`].
    ///
    /// See [`Float::polygamma_prec_round`] for the definition of the polygamma function, the
    /// special cases, and overflow and underflow.
    ///
    /// If you want to specify an output precision, consider using
    /// [`Float::polygamma_prec_round_val_ref`] instead.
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
    /// use malachite_base::num::basic::traits::Two;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Float::from_str("3.3").unwrap();
    /// let n = Natural::TWO;
    ///
    /// let (y, o) = x.clone().polygamma_round_val_ref(&n, Floor);
    /// assert_eq!(y.to_string(), "-0.1230");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.polygamma_round_val_ref(&n, Ceiling);
    /// assert_eq!(y.to_string(), "-0.1221");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn polygamma_round_val_ref(self, n: &Natural, rm: RoundingMode) -> (Self, Ordering) {
        let prec = self.significant_bits();
        polygamma_prec_round_helper(&self, n, prec, rm)
    }

    /// Computes the polygamma function $\psi^{(n)}(x)$ of a [`Float`] $x$, where $n$ is a
    /// [`Natural`], rounding the result with the specified rounding mode. The [`Float`] is taken by
    /// reference and the [`Natural`] by value. An [`Ordering`] is also returned, indicating whether
    /// the rounded value is less than, equal to, or greater than the exact value. Although `NaN`s
    /// are not comparable to any [`Float`], whenever this function returns a `NaN` it also returns
    /// `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,n,m) = \psi^{(n)}(x)+\varepsilon.
    /// $$
    /// - If $\psi^{(n)}(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to
    ///   be 0.
    /// - If $\psi^{(n)}(x)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |\psi^{(n)}(x)|\rfloor-p+1}$.
    /// - If $\psi^{(n)}(x)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\psi^{(n)}(x)|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the precision of the [`Float`].
    ///
    /// See [`Float::polygamma_prec_round`] for the definition of the polygamma function, the
    /// special cases, and overflow and underflow.
    ///
    /// If you want to specify an output precision, consider using
    /// [`Float::polygamma_prec_round_ref_val`] instead.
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
    /// use malachite_base::num::basic::traits::Two;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Float::from_str("3.3").unwrap();
    /// let n = Natural::TWO;
    ///
    /// let (y, o) = x.polygamma_round_ref_val(n.clone(), Floor);
    /// assert_eq!(y.to_string(), "-0.1230");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.polygamma_round_ref_val(n, Ceiling);
    /// assert_eq!(y.to_string(), "-0.1221");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn polygamma_round_ref_val(&self, n: Natural, rm: RoundingMode) -> (Self, Ordering) {
        let prec = self.significant_bits();
        polygamma_prec_round_helper(self, &n, prec, rm)
    }

    /// Computes the polygamma function $\psi^{(n)}(x)$ of a [`Float`] $x$, where $n$ is a
    /// [`Natural`], rounding the result with the specified rounding mode. The [`Float`] and the
    /// [`Natural`] are both taken by reference. An [`Ordering`] is also returned, indicating
    /// whether the rounded value is less than, equal to, or greater than the exact value. Although
    /// `NaN`s are not comparable to any [`Float`], whenever this function returns a `NaN` it also
    /// returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,n,m) = \psi^{(n)}(x)+\varepsilon.
    /// $$
    /// - If $\psi^{(n)}(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to
    ///   be 0.
    /// - If $\psi^{(n)}(x)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |\psi^{(n)}(x)|\rfloor-p+1}$.
    /// - If $\psi^{(n)}(x)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\psi^{(n)}(x)|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the precision of the [`Float`].
    ///
    /// See [`Float::polygamma_prec_round`] for the definition of the polygamma function, the
    /// special cases, and overflow and underflow.
    ///
    /// If you want to specify an output precision, consider using
    /// [`Float::polygamma_prec_round_ref_ref`] instead.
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
    /// use malachite_base::num::basic::traits::Two;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Float::from_str("3.3").unwrap();
    /// let n = Natural::TWO;
    ///
    /// let (y, o) = x.polygamma_round_ref_ref(&n, Floor);
    /// assert_eq!(y.to_string(), "-0.1230");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.polygamma_round_ref_ref(&n, Ceiling);
    /// assert_eq!(y.to_string(), "-0.1221");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn polygamma_round_ref_ref(&self, n: &Natural, rm: RoundingMode) -> (Self, Ordering) {
        let prec = self.significant_bits();
        polygamma_prec_round_helper(self, n, prec, rm)
    }

    /// Replaces a [`Float`] $x$ with the polygamma function $\psi^{(n)}(x)$, where $n$ is a
    /// [`Natural`], rounding the result with the specified rounding mode. The [`Natural`] is taken
    /// by value. An [`Ordering`] is returned, indicating whether the rounded value is less than,
    /// equal to, or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`Float`], whenever this function sets the [`Float`] to `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \psi^{(n)}(x)+\varepsilon.
    /// $$
    /// - If $\psi^{(n)}(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to
    ///   be 0.
    /// - If $\psi^{(n)}(x)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |\psi^{(n)}(x)|\rfloor-p+1}$.
    /// - If $\psi^{(n)}(x)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\psi^{(n)}(x)|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the precision of the [`Float`].
    ///
    /// See [`Float::polygamma_prec_round`] for the definition of the polygamma function, the
    /// special cases, and overflow and underflow.
    ///
    /// If you want to specify an output precision, consider using
    /// [`Float::polygamma_prec_round_assign`] instead.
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
    /// use malachite_base::num::basic::traits::Two;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let n = Natural::TWO;
    ///
    /// let mut x = Float::from_str("3.3").unwrap();
    /// assert_eq!(x.polygamma_round_assign(n.clone(), Floor), Less);
    /// assert_eq!(x.to_string(), "-0.1230");
    ///
    /// let mut x = Float::from_str("3.3").unwrap();
    /// assert_eq!(x.polygamma_round_assign(n, Ceiling), Greater);
    /// assert_eq!(x.to_string(), "-0.1221");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn polygamma_round_assign(&mut self, n: Natural, rm: RoundingMode) -> Ordering {
        let prec = self.significant_bits();
        let (y, o) = polygamma_prec_round_helper(self, &n, prec, rm);
        *self = y;
        o
    }

    /// Replaces a [`Float`] $x$ with the polygamma function $\psi^{(n)}(x)$, where $n$ is a
    /// [`Natural`], rounding the result with the specified rounding mode. The [`Natural`] is taken
    /// by reference. An [`Ordering`] is returned, indicating whether the rounded value is less
    /// than, equal to, or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`Float`], whenever this function sets the [`Float`] to `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \psi^{(n)}(x)+\varepsilon.
    /// $$
    /// - If $\psi^{(n)}(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to
    ///   be 0.
    /// - If $\psi^{(n)}(x)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |\psi^{(n)}(x)|\rfloor-p+1}$.
    /// - If $\psi^{(n)}(x)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\psi^{(n)}(x)|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the precision of the [`Float`].
    ///
    /// See [`Float::polygamma_prec_round`] for the definition of the polygamma function, the
    /// special cases, and overflow and underflow.
    ///
    /// If you want to specify an output precision, consider using
    /// [`Float::polygamma_prec_round_assign_ref`] instead.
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
    /// use malachite_base::num::basic::traits::Two;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let n = Natural::TWO;
    ///
    /// let mut x = Float::from_str("3.3").unwrap();
    /// assert_eq!(x.polygamma_round_assign_ref(&n, Floor), Less);
    /// assert_eq!(x.to_string(), "-0.1230");
    ///
    /// let mut x = Float::from_str("3.3").unwrap();
    /// assert_eq!(x.polygamma_round_assign_ref(&n, Ceiling), Greater);
    /// assert_eq!(x.to_string(), "-0.1221");
    /// ```
    #[inline]
    pub fn polygamma_round_assign_ref(&mut self, n: &Natural, rm: RoundingMode) -> Ordering {
        let prec = self.significant_bits();
        let (y, o) = polygamma_prec_round_helper(self, n, prec, rm);
        *self = y;
        o
    }

    /// Computes the polygamma function $\psi^{(n)}(x)$ of a [`Rational`] $x$, where $n$ is a
    /// [`Natural`], rounding the result to the specified precision and with the specified rounding
    /// mode, and returning the result as a [`Float`]. The [`Rational`] and the [`Natural`] are both
    /// taken by value. An [`Ordering`] is also returned, indicating whether the rounded value is
    /// less than, equal to, or greater than the exact value.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,n,p,m) = \psi^{(n)}(x)+\varepsilon.
    /// $$
    /// - If $\psi^{(n)}(x)$ is zero, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $\psi^{(n)}(x)$ is nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |\psi^{(n)}(x)|\rfloor-p+1}$.
    /// - If $\psi^{(n)}(x)$ is nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\psi^{(n)}(x)|\rfloor-p}$.
    ///
    /// If the output has a precision, it is `prec`.
    ///
    /// The polygamma function $\psi^{(n)}(x)$ is the $n$th derivative of the digamma function
    /// $\psi(x) = \Gamma'(x)/\Gamma(x)$. If $n>0$,
    /// $$
    /// \psi^{(n)}(x) = (-1)^{n+1}n!\sum_{j=0}^\infty\frac{1}{(x+j)^{n+1}}.
    /// $$
    /// It has poles at $0, -1, -2, \ldots$.
    ///
    /// Special cases:
    /// - $f(0,n,p,m)=\infty$ if $n$ is odd, and $-\infty$ if $n$ is even
    /// - $f(x,n,p,m)=\infty$ if $x$ is a negative integer and $n$ is odd, and $\text{NaN}$ if $x$
    ///   is a negative integer and $n$ is even
    ///
    /// This function may overflow or underflow; this is handled as in [`Float::mul_prec_round`].
    ///
    /// The time that this function takes depends on the number of bits of $n$, but not otherwise on
    /// how large $n$ is.
    ///
    /// The result is correctly rounded. Finding it takes $\psi^{(n)}(x)$ not to be a rounding
    /// boundary, which is a number with at most `prec + 1` significant bits. Nothing suggests that
    /// this ever fails, but it has only been proven for some $x$, such as the positive integers and
    /// the half-integers if $n>0$; and this function would not terminate if it did fail.
    ///
    /// If you know you'll be using `Nearest`, consider using [`Float::polygamma_rational_prec`]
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
    /// use malachite_base::num::basic::traits::Two;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("-10/3").unwrap();
    /// let n = Natural::TWO;
    ///
    /// let (y, o) = Float::polygamma_rational_prec_round(x.clone(), n.clone(), 5, Floor);
    /// assert_eq!(y.to_string(), "46.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = Float::polygamma_rational_prec_round(x.clone(), n.clone(), 20, Ceiling);
    /// assert_eq!(y.to_string(), "47.670349");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = Float::polygamma_rational_prec_round(x, n, 20, Nearest);
    /// assert_eq!(y.to_string(), "47.670349");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn polygamma_rational_prec_round(
        x: Rational,
        n: Natural,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        polygamma_rational_prec_round_helper(&x, &n, prec, rm)
    }

    /// Computes the polygamma function $\psi^{(n)}(x)$ of a [`Rational`] $x$, where $n$ is a
    /// [`Natural`], rounding the result to the specified precision and with the specified rounding
    /// mode, and returning the result as a [`Float`]. The [`Rational`] is taken by value and the
    /// [`Natural`] by reference. An [`Ordering`] is also returned, indicating whether the rounded
    /// value is less than, equal to, or greater than the exact value.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,n,p,m) = \psi^{(n)}(x)+\varepsilon.
    /// $$
    /// - If $\psi^{(n)}(x)$ is zero, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $\psi^{(n)}(x)$ is nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |\psi^{(n)}(x)|\rfloor-p+1}$.
    /// - If $\psi^{(n)}(x)$ is nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\psi^{(n)}(x)|\rfloor-p}$.
    ///
    /// See [`Float::polygamma_rational_prec_round`] for the definition of the polygamma function,
    /// the special cases, and overflow and underflow.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`Float::polygamma_rational_prec_val_ref`] instead.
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
    /// use malachite_base::num::basic::traits::Two;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("-10/3").unwrap();
    /// let n = Natural::TWO;
    ///
    /// let (y, o) = Float::polygamma_rational_prec_round_val_ref(x.clone(), &n, 5, Floor);
    /// assert_eq!(y.to_string(), "46.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = Float::polygamma_rational_prec_round_val_ref(x.clone(), &n, 20, Ceiling);
    /// assert_eq!(y.to_string(), "47.670349");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = Float::polygamma_rational_prec_round_val_ref(x, &n, 20, Nearest);
    /// assert_eq!(y.to_string(), "47.670349");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn polygamma_rational_prec_round_val_ref(
        x: Rational,
        n: &Natural,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        polygamma_rational_prec_round_helper(&x, n, prec, rm)
    }

    /// Computes the polygamma function $\psi^{(n)}(x)$ of a [`Rational`] $x$, where $n$ is a
    /// [`Natural`], rounding the result to the specified precision and with the specified rounding
    /// mode, and returning the result as a [`Float`]. The [`Rational`] is taken by reference and
    /// the [`Natural`] by value. An [`Ordering`] is also returned, indicating whether the rounded
    /// value is less than, equal to, or greater than the exact value.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,n,p,m) = \psi^{(n)}(x)+\varepsilon.
    /// $$
    /// - If $\psi^{(n)}(x)$ is zero, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $\psi^{(n)}(x)$ is nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |\psi^{(n)}(x)|\rfloor-p+1}$.
    /// - If $\psi^{(n)}(x)$ is nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\psi^{(n)}(x)|\rfloor-p}$.
    ///
    /// See [`Float::polygamma_rational_prec_round`] for the definition of the polygamma function,
    /// the special cases, and overflow and underflow.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`Float::polygamma_rational_prec_ref_val`] instead.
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
    /// use malachite_base::num::basic::traits::Two;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("-10/3").unwrap();
    /// let n = Natural::TWO;
    ///
    /// let (y, o) = Float::polygamma_rational_prec_round_ref_val(&x, n.clone(), 5, Floor);
    /// assert_eq!(y.to_string(), "46.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = Float::polygamma_rational_prec_round_ref_val(&x, n.clone(), 20, Ceiling);
    /// assert_eq!(y.to_string(), "47.670349");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = Float::polygamma_rational_prec_round_ref_val(&x, n, 20, Nearest);
    /// assert_eq!(y.to_string(), "47.670349");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn polygamma_rational_prec_round_ref_val(
        x: &Rational,
        n: Natural,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        polygamma_rational_prec_round_helper(x, &n, prec, rm)
    }

    /// Computes the polygamma function $\psi^{(n)}(x)$ of a [`Rational`] $x$, where $n$ is a
    /// [`Natural`], rounding the result to the specified precision and with the specified rounding
    /// mode, and returning the result as a [`Float`]. The [`Rational`] and the [`Natural`] are both
    /// taken by reference. An [`Ordering`] is also returned, indicating whether the rounded value
    /// is less than, equal to, or greater than the exact value.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,n,p,m) = \psi^{(n)}(x)+\varepsilon.
    /// $$
    /// - If $\psi^{(n)}(x)$ is zero, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $\psi^{(n)}(x)$ is nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |\psi^{(n)}(x)|\rfloor-p+1}$.
    /// - If $\psi^{(n)}(x)$ is nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\psi^{(n)}(x)|\rfloor-p}$.
    ///
    /// See [`Float::polygamma_rational_prec_round`] for the definition of the polygamma function,
    /// the special cases, and overflow and underflow.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`Float::polygamma_rational_prec_ref_ref`] instead.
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
    /// use malachite_base::num::basic::traits::Two;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("-10/3").unwrap();
    /// let n = Natural::TWO;
    ///
    /// let (y, o) = Float::polygamma_rational_prec_round_ref_ref(&x, &n, 5, Floor);
    /// assert_eq!(y.to_string(), "46.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = Float::polygamma_rational_prec_round_ref_ref(&x, &n, 20, Ceiling);
    /// assert_eq!(y.to_string(), "47.670349");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = Float::polygamma_rational_prec_round_ref_ref(&x, &n, 20, Nearest);
    /// assert_eq!(y.to_string(), "47.670349");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn polygamma_rational_prec_round_ref_ref(
        x: &Rational,
        n: &Natural,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        polygamma_rational_prec_round_helper(x, n, prec, rm)
    }

    /// Computes the polygamma function $\psi^{(n)}(x)$ of a [`Rational`] $x$, where $n$ is a
    /// [`Natural`], rounding the result to the nearest value of the specified precision, and
    /// returning the result as a [`Float`]. The [`Rational`] and the [`Natural`] are both taken by
    /// value. An [`Ordering`] is also returned, indicating whether the rounded value is less than,
    /// equal to, or greater than the exact value.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,n,p) = \psi^{(n)}(x)+\varepsilon.
    /// $$
    /// - If $\psi^{(n)}(x)$ is zero, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $\psi^{(n)}(x)$ is nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\psi^{(n)}(x)|\rfloor-p}$.
    ///
    /// See [`Float::polygamma_rational_prec_round`] for the definition of the polygamma function,
    /// the special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::polygamma_rational_prec_round`] instead.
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
    /// use malachite_base::num::basic::traits::Two;
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("-10/3").unwrap();
    /// let n = Natural::TWO;
    ///
    /// let (y, o) = Float::polygamma_rational_prec(x.clone(), n.clone(), 5);
    /// assert_eq!(y.to_string(), "48.0");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = Float::polygamma_rational_prec(x, n, 20);
    /// assert_eq!(y.to_string(), "47.670349");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn polygamma_rational_prec(x: Rational, n: Natural, prec: u64) -> (Self, Ordering) {
        polygamma_rational_prec_round_helper(&x, &n, prec, Nearest)
    }

    /// Computes the polygamma function $\psi^{(n)}(x)$ of a [`Rational`] $x$, where $n$ is a
    /// [`Natural`], rounding the result to the nearest value of the specified precision, and
    /// returning the result as a [`Float`]. The [`Rational`] is taken by value and the [`Natural`]
    /// by reference. An [`Ordering`] is also returned, indicating whether the rounded value is less
    /// than, equal to, or greater than the exact value.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,n,p) = \psi^{(n)}(x)+\varepsilon.
    /// $$
    /// - If $\psi^{(n)}(x)$ is zero, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $\psi^{(n)}(x)$ is nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\psi^{(n)}(x)|\rfloor-p}$.
    ///
    /// See [`Float::polygamma_rational_prec_round`] for the definition of the polygamma function,
    /// the special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::polygamma_rational_prec_round_val_ref`] instead.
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
    /// use malachite_base::num::basic::traits::Two;
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("-10/3").unwrap();
    /// let n = Natural::TWO;
    ///
    /// let (y, o) = Float::polygamma_rational_prec_val_ref(x.clone(), &n, 5);
    /// assert_eq!(y.to_string(), "48.0");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = Float::polygamma_rational_prec_val_ref(x, &n, 20);
    /// assert_eq!(y.to_string(), "47.670349");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn polygamma_rational_prec_val_ref(
        x: Rational,
        n: &Natural,
        prec: u64,
    ) -> (Self, Ordering) {
        polygamma_rational_prec_round_helper(&x, n, prec, Nearest)
    }

    /// Computes the polygamma function $\psi^{(n)}(x)$ of a [`Rational`] $x$, where $n$ is a
    /// [`Natural`], rounding the result to the nearest value of the specified precision, and
    /// returning the result as a [`Float`]. The [`Rational`] is taken by reference and the
    /// [`Natural`] by value. An [`Ordering`] is also returned, indicating whether the rounded value
    /// is less than, equal to, or greater than the exact value.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,n,p) = \psi^{(n)}(x)+\varepsilon.
    /// $$
    /// - If $\psi^{(n)}(x)$ is zero, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $\psi^{(n)}(x)$ is nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\psi^{(n)}(x)|\rfloor-p}$.
    ///
    /// See [`Float::polygamma_rational_prec_round`] for the definition of the polygamma function,
    /// the special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::polygamma_rational_prec_round_ref_val`] instead.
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
    /// use malachite_base::num::basic::traits::Two;
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("-10/3").unwrap();
    /// let n = Natural::TWO;
    ///
    /// let (y, o) = Float::polygamma_rational_prec_ref_val(&x, n.clone(), 5);
    /// assert_eq!(y.to_string(), "48.0");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = Float::polygamma_rational_prec_ref_val(&x, n, 20);
    /// assert_eq!(y.to_string(), "47.670349");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn polygamma_rational_prec_ref_val(
        x: &Rational,
        n: Natural,
        prec: u64,
    ) -> (Self, Ordering) {
        polygamma_rational_prec_round_helper(x, &n, prec, Nearest)
    }

    /// Computes the polygamma function $\psi^{(n)}(x)$ of a [`Rational`] $x$, where $n$ is a
    /// [`Natural`], rounding the result to the nearest value of the specified precision, and
    /// returning the result as a [`Float`]. The [`Rational`] and the [`Natural`] are both taken by
    /// reference. An [`Ordering`] is also returned, indicating whether the rounded value is less
    /// than, equal to, or greater than the exact value.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,n,p) = \psi^{(n)}(x)+\varepsilon.
    /// $$
    /// - If $\psi^{(n)}(x)$ is zero, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $\psi^{(n)}(x)$ is nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\psi^{(n)}(x)|\rfloor-p}$.
    ///
    /// See [`Float::polygamma_rational_prec_round`] for the definition of the polygamma function,
    /// the special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::polygamma_rational_prec_round_ref_ref`] instead.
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
    /// use malachite_base::num::basic::traits::Two;
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("-10/3").unwrap();
    /// let n = Natural::TWO;
    ///
    /// let (y, o) = Float::polygamma_rational_prec_ref_ref(&x, &n, 5);
    /// assert_eq!(y.to_string(), "48.0");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = Float::polygamma_rational_prec_ref_ref(&x, &n, 20);
    /// assert_eq!(y.to_string(), "47.670349");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn polygamma_rational_prec_ref_ref(
        x: &Rational,
        n: &Natural,
        prec: u64,
    ) -> (Self, Ordering) {
        polygamma_rational_prec_round_helper(x, n, prec, Nearest)
    }
}

impl Polygamma<Natural> for Float {
    type Output = Self;

    /// Computes the polygamma function $\psi^{(n)}(x)$ of a [`Float`] $x$, where $n$ is a
    /// [`Natural`]. The [`Float`] and the [`Natural`] are both taken by value.
    ///
    /// If the exact value is equidistant from two values with the output precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,n) = \psi^{(n)}(x)+\varepsilon.
    /// $$
    /// - If $\psi^{(n)}(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to
    ///   be 0.
    /// - If $\psi^{(n)}(x)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\psi^{(n)}(x)|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the precision of the [`Float`].
    ///
    /// See [`Float::polygamma_prec_round`] for the definition of the polygamma function, the
    /// special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::polygamma_round`] instead. If you want to specify the output precision, consider
    /// using [`Float::polygamma_prec`]. If you want both of these things, consider using
    /// [`Float::polygamma_prec_round`].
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
    /// use malachite_base::num::basic::traits::Two;
    /// use malachite_base::num::gamma::traits::Polygamma;
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    ///
    /// let x = Float::from_str("3.3").unwrap();
    /// let n = Natural::TWO;
    /// assert_eq!(x.polygamma(n).to_string(), "-0.1230");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    fn polygamma(self, n: Natural) -> Self {
        let prec = self.significant_bits();
        polygamma_prec_round_helper(&self, &n, prec, Nearest).0
    }
}

impl Polygamma<&Natural> for Float {
    type Output = Self;

    /// Computes the polygamma function $\psi^{(n)}(x)$ of a [`Float`] $x$, where $n$ is a
    /// [`Natural`]. The [`Float`] is taken by value and the [`Natural`] by reference.
    ///
    /// If the exact value is equidistant from two values with the output precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,n) = \psi^{(n)}(x)+\varepsilon.
    /// $$
    /// - If $\psi^{(n)}(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to
    ///   be 0.
    /// - If $\psi^{(n)}(x)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\psi^{(n)}(x)|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the precision of the [`Float`].
    ///
    /// See [`Float::polygamma_prec_round`] for the definition of the polygamma function, the
    /// special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::polygamma_round_val_ref`] instead. If you want to specify the output precision,
    /// consider using [`Float::polygamma_prec_val_ref`]. If you want both of these things, consider
    /// using [`Float::polygamma_prec_round_val_ref`].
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
    /// use malachite_base::num::basic::traits::Two;
    /// use malachite_base::num::gamma::traits::Polygamma;
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    ///
    /// let x = Float::from_str("3.3").unwrap();
    /// let n = Natural::TWO;
    /// assert_eq!(x.polygamma(&n).to_string(), "-0.1230");
    /// ```
    #[inline]
    fn polygamma(self, n: &Natural) -> Self {
        let prec = self.significant_bits();
        polygamma_prec_round_helper(&self, n, prec, Nearest).0
    }
}

impl Polygamma<Natural> for &Float {
    type Output = Float;

    /// Computes the polygamma function $\psi^{(n)}(x)$ of a [`Float`] $x$, where $n$ is a
    /// [`Natural`]. The [`Float`] is taken by reference and the [`Natural`] by value.
    ///
    /// If the exact value is equidistant from two values with the output precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,n) = \psi^{(n)}(x)+\varepsilon.
    /// $$
    /// - If $\psi^{(n)}(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to
    ///   be 0.
    /// - If $\psi^{(n)}(x)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\psi^{(n)}(x)|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the precision of the [`Float`].
    ///
    /// See [`Float::polygamma_prec_round`] for the definition of the polygamma function, the
    /// special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::polygamma_round_ref_val`] instead. If you want to specify the output precision,
    /// consider using [`Float::polygamma_prec_ref_val`]. If you want both of these things, consider
    /// using [`Float::polygamma_prec_round_ref_val`].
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
    /// use malachite_base::num::basic::traits::Two;
    /// use malachite_base::num::gamma::traits::Polygamma;
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    ///
    /// let x = Float::from_str("3.3").unwrap();
    /// let n = Natural::TWO;
    /// assert_eq!((&x).polygamma(n).to_string(), "-0.1230");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    fn polygamma(self, n: Natural) -> Float {
        let prec = self.significant_bits();
        polygamma_prec_round_helper(self, &n, prec, Nearest).0
    }
}

impl Polygamma<&Natural> for &Float {
    type Output = Float;

    /// Computes the polygamma function $\psi^{(n)}(x)$ of a [`Float`] $x$, where $n$ is a
    /// [`Natural`]. The [`Float`] and the [`Natural`] are both taken by reference.
    ///
    /// If the exact value is equidistant from two values with the output precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,n) = \psi^{(n)}(x)+\varepsilon.
    /// $$
    /// - If $\psi^{(n)}(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to
    ///   be 0.
    /// - If $\psi^{(n)}(x)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\psi^{(n)}(x)|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the precision of the [`Float`].
    ///
    /// See [`Float::polygamma_prec_round`] for the definition of the polygamma function, the
    /// special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::polygamma_round_ref_ref`] instead. If you want to specify the output precision,
    /// consider using [`Float::polygamma_prec_ref_ref`]. If you want both of these things, consider
    /// using [`Float::polygamma_prec_round_ref_ref`].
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
    /// use malachite_base::num::basic::traits::Two;
    /// use malachite_base::num::gamma::traits::Polygamma;
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    ///
    /// let x = Float::from_str("3.3").unwrap();
    /// let n = Natural::TWO;
    /// assert_eq!((&x).polygamma(&n).to_string(), "-0.1230");
    /// ```
    #[inline]
    fn polygamma(self, n: &Natural) -> Float {
        let prec = self.significant_bits();
        polygamma_prec_round_helper(self, n, prec, Nearest).0
    }
}

impl PolygammaAssign<Natural> for Float {
    /// Replaces a [`Float`] $x$ with the polygamma function $\psi^{(n)}(x)$, where $n$ is a
    /// [`Natural`]. The [`Natural`] is taken by value.
    ///
    /// If the exact value is equidistant from two values with the output precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets \psi^{(n)}(x)+\varepsilon.
    /// $$
    /// - If $\psi^{(n)}(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to
    ///   be 0.
    /// - If $\psi^{(n)}(x)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\psi^{(n)}(x)|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the precision of the [`Float`].
    ///
    /// See [`Float::polygamma_prec_round`] for the definition of the polygamma function, the
    /// special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::polygamma_round_assign`] instead. If you want to specify the output precision,
    /// consider using [`Float::polygamma_prec_assign`]. If you want both of these things, consider
    /// using [`Float::polygamma_prec_round_assign`].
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
    /// use malachite_base::num::basic::traits::Two;
    /// use malachite_base::num::gamma::traits::PolygammaAssign;
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    ///
    /// let n = Natural::TWO;
    /// let mut x = Float::from_str("3.3").unwrap();
    /// x.polygamma_assign(n);
    /// assert_eq!(x.to_string(), "-0.1230");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    fn polygamma_assign(&mut self, n: Natural) {
        let prec = self.significant_bits();
        *self = polygamma_prec_round_helper(self, &n, prec, Nearest).0;
    }
}

impl PolygammaAssign<&Natural> for Float {
    /// Replaces a [`Float`] $x$ with the polygamma function $\psi^{(n)}(x)$, where $n$ is a
    /// [`Natural`]. The [`Natural`] is taken by reference.
    ///
    /// If the exact value is equidistant from two values with the output precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets \psi^{(n)}(x)+\varepsilon.
    /// $$
    /// - If $\psi^{(n)}(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to
    ///   be 0.
    /// - If $\psi^{(n)}(x)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\psi^{(n)}(x)|\rfloor-p}$.
    ///
    /// Here $p$ is the precision of the output, which is the precision of the [`Float`].
    ///
    /// See [`Float::polygamma_prec_round`] for the definition of the polygamma function, the
    /// special cases, and overflow and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::polygamma_round_assign_ref`] instead. If you want to specify the output precision,
    /// consider using [`Float::polygamma_prec_assign_ref`]. If you want both of these things,
    /// consider using [`Float::polygamma_prec_round_assign_ref`].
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
    /// use malachite_base::num::basic::traits::Two;
    /// use malachite_base::num::gamma::traits::PolygammaAssign;
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    ///
    /// let n = Natural::TWO;
    /// let mut x = Float::from_str("3.3").unwrap();
    /// x.polygamma_assign(&n);
    /// assert_eq!(x.to_string(), "-0.1230");
    /// ```
    #[inline]
    fn polygamma_assign(&mut self, n: &Natural) {
        let prec = self.significant_bits();
        *self = polygamma_prec_round_helper(self, n, prec, Nearest).0;
    }
}

/// Computes the polygamma function $\psi^{(n)}(x)$ of a primitive float $x$ and a [`Natural`] $n$.
///
/// $$
/// f(x,n) = \psi^{(n)}(x)+\varepsilon.
/// $$
/// - If $\psi^{(n)}(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be
///   0.
/// - If $\psi^{(n)}(x)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
///   |\psi^{(n)}(x)|\rfloor-p}$.
///
/// Here $p$ is the precision of the output (typically 24 if `T` is a [`f32`] and 53 if `T` is a
/// [`f64`], but less if the output is subnormal).
///
/// See [`Float::polygamma_prec_round`] for the definition of the polygamma function.
///
/// Special cases:
/// - $f(\text{NaN},n)=\text{NaN}$
/// - $f(\infty,0)=\infty$, and $f(\infty,n)=0.0$ if $n>0$
/// - $f(-\infty,n)=\text{NaN}$
/// - $f(0.0,n)=\infty$ if $n$ is odd, and $-\infty$ if $n$ is even
/// - $f(-0.0,n)=\infty$
/// - $f(x,n)=\infty$ if $x$ is a negative integer and $n$ is odd, and $\text{NaN}$ if $x$ is a
///   negative integer and $n$ is even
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
/// use malachite_base::num::basic::traits::Two;
/// use malachite_base::num::float::NiceFloat;
/// use malachite_float::float::gamma::polygamma::primitive_float_polygamma;
/// use malachite_nz::natural::Natural;
///
/// let n = Natural::TWO;
/// assert_eq!(
///     NiceFloat(primitive_float_polygamma(3.3f32, &n)),
///     NiceFloat(-0.123751186)
/// );
/// assert_eq!(
///     NiceFloat(primitive_float_polygamma(3.3f64, &n)),
///     NiceFloat(-0.12375118526494272)
/// );
/// ```
#[allow(clippy::type_repetition_in_bounds)]
#[inline]
pub fn primitive_float_polygamma<T: PrimitiveFloat>(x: T, n: &Natural) -> T
where
    Float: From<T> + PartialOrd<T>,
    for<'a> T: ExactFrom<&'a Float> + RoundingFrom<&'a Float>,
{
    emulate_float_to_float_fn(|x, prec| x.polygamma_prec_val_ref(n, prec), x)
}

/// Computes the polygamma function $\psi^{(n)}(x)$ of a [`Rational`] $x$, where $n$ is a
/// [`Natural`], returning the result as a primitive float.
///
/// $$
/// f(x,n) = \psi^{(n)}(x)+\varepsilon.
/// $$
/// - If $\psi^{(n)}(x)$ is zero, $\varepsilon$ may be ignored or assumed to be 0.
/// - If $\psi^{(n)}(x)$ is nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
///   |\psi^{(n)}(x)|\rfloor-p}$.
///
/// Here $p$ is the precision of the output (typically 24 if `T` is a [`f32`] and 53 if `T` is a
/// [`f64`], but less if the output is subnormal).
///
/// See [`Float::polygamma_prec_round`] for the definition of the polygamma function.
///
/// Special cases:
/// - $f(0,n)=\infty$ if $n$ is odd, and $-\infty$ if $n$ is even
/// - $f(x,n)=\infty$ if $x$ is a negative integer and $n$ is odd, and $\text{NaN}$ if $x$ is a
///   negative integer and $n$ is even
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
/// use malachite_base::num::basic::traits::Two;
/// use malachite_base::num::float::NiceFloat;
/// use malachite_float::float::gamma::polygamma::primitive_float_polygamma_rational;
/// use malachite_nz::natural::Natural;
/// use malachite_q::Rational;
///
/// let n = Natural::TWO;
/// let x = Rational::from_signeds(-10, 3);
/// assert_eq!(
///     NiceFloat(primitive_float_polygamma_rational::<f32>(&x, &n)),
///     NiceFloat(47.67035)
/// );
/// assert_eq!(
///     NiceFloat(primitive_float_polygamma_rational::<f64>(&x, &n)),
///     NiceFloat(47.67034783743507)
/// );
/// ```
#[allow(clippy::type_repetition_in_bounds)]
#[inline]
pub fn primitive_float_polygamma_rational<T: PrimitiveFloat>(x: &Rational, n: &Natural) -> T
where
    Float: PartialOrd<T>,
    for<'a> T: ExactFrom<&'a Float> + RoundingFrom<&'a Float>,
{
    emulate_rational_to_float_fn(
        |x, prec| Float::polygamma_rational_prec_ref_ref(x, n, prec),
        x,
    )
}
