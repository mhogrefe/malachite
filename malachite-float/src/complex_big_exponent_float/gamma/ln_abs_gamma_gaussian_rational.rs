// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::gamma::ln_gamma_parts::unrounded_ln_abs_gamma_rational;
use core::cmp::Ordering;
use malachite_base::num::conversion::traits::IsReal;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_q::gaussian_rational::GaussianRational;

fn ln_abs_gamma_gaussian_rational_helper(
    x: &GaussianRational,
    prec: u64,
    rm: RoundingMode,
) -> (BigExponentFloat, Ordering) {
    assert_ne!(prec, 0);
    if x.is_real() {
        let (y, _, o) = BigExponentFloat::ln_abs_gamma_rational_prec_round(x.real(), prec, rm);
        (y, o)
    } else {
        let y = unrounded_ln_abs_gamma_rational(x, prec);
        y.round_to_prec_round(prec, rm)
    }
}

impl ComplexBigExponentFloat {
    /// Computes $\ln|\Gamma(x)|$, the logarithm of the absolute value of the gamma function at a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational) $x$, rounding the
    /// result to the specified precision and with the specified rounding mode, and returning the
    /// result as a [`BigExponentFloat`](crate::BigExponentFloat). The [`GaussianRational`] is taken
    /// by value. An [`Ordering`] is also returned, indicating whether the rounded value is less
    /// than, equal to, or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`BigExponentFloat`](crate::BigExponentFloat), whenever this function returns a `NaN` it
    /// also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p,m) = \ln|\Gamma(x)|+\varepsilon.
    /// $$
    /// - If $\ln|\Gamma(x)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\ln|\Gamma(x)|$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |\ln|\Gamma(x)||\rfloor-p+1}$.
    /// - If $\ln|\Gamma(x)|$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\ln|\Gamma(x)||\rfloor-p}$.
    ///
    /// This is the real part of [`ComplexBigExponentFloat::ln_gamma_gaussian_rational_prec_round`].
    /// If $x$ is real, it is the [real
    /// function](crate::BigExponentFloat::ln_abs_gamma_rational_prec_round), without the sign of
    /// $\Gamma(x)$. The [`GaussianRational`] is not rounded first, so the result is rounded only
    /// once.
    ///
    /// Special cases:
    /// - $f(x)=\infty$ if $x$ is 0 or a negative integer
    /// - $f(1)=f(2)=0$
    ///
    /// The result never overflows or underflows.
    ///
    /// Computing the result requires that, if $x$ is not real, the exact value is not zero and is
    /// not a rounding boundary, that is, a number with at most one more bit than the precision.
    /// Nothing suggests that this ever happens, but it has not been proven for every $x$, and this
    /// function would not terminate if it did.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`ComplexBigExponentFloat::ln_abs_gamma_gaussian_rational_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec` and the
    /// numbers of significant bits of the numerators and the denominator of `x`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ///
    /// let (y, o) =
    ///     ComplexBigExponentFloat::ln_abs_gamma_gaussian_rational_prec_round(x.clone(), 5, Floor);
    /// assert_eq!(y.to_string(), "-3.62");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = ComplexBigExponentFloat::ln_abs_gamma_gaussian_rational_prec_round(
    ///     x.clone(),
    ///     5,
    ///     Ceiling,
    /// );
    /// assert_eq!(y.to_string(), "-3.5");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) =
    ///     ComplexBigExponentFloat::ln_abs_gamma_gaussian_rational_prec_round(x, 20, Nearest);
    /// assert_eq!(y.to_string(), "-3.510216");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_abs_gamma_gaussian_rational_prec_round(
        x: GaussianRational,
        prec: u64,
        rm: RoundingMode,
    ) -> (BigExponentFloat, Ordering) {
        ln_abs_gamma_gaussian_rational_helper(&x, prec, rm)
    }

    /// Computes $\ln|\Gamma(x)|$, the logarithm of the absolute value of the gamma function at a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational) $x$, rounding the
    /// result to the specified precision and with the specified rounding mode, and returning the
    /// result as a [`BigExponentFloat`](crate::BigExponentFloat). The [`GaussianRational`] is taken
    /// by reference. An [`Ordering`] is also returned, indicating whether the rounded value is less
    /// than, equal to, or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`BigExponentFloat`](crate::BigExponentFloat), whenever this function returns a `NaN` it
    /// also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p,m) = \ln|\Gamma(x)|+\varepsilon.
    /// $$
    /// - If $\ln|\Gamma(x)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\ln|\Gamma(x)|$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |\ln|\Gamma(x)||\rfloor-p+1}$.
    /// - If $\ln|\Gamma(x)|$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\ln|\Gamma(x)||\rfloor-p}$.
    ///
    /// This is the real part of [`ComplexBigExponentFloat::ln_gamma_gaussian_rational_prec_round`].
    /// If $x$ is real, it is the [real
    /// function](crate::BigExponentFloat::ln_abs_gamma_rational_prec_round), without the sign of
    /// $\Gamma(x)$. The [`GaussianRational`] is not rounded first, so the result is rounded only
    /// once.
    ///
    /// Special cases:
    /// - $f(x)=\infty$ if $x$ is 0 or a negative integer
    /// - $f(1)=f(2)=0$
    ///
    /// The result never overflows or underflows.
    ///
    /// Computing the result requires that, if $x$ is not real, the exact value is not zero and is
    /// not a rounding boundary, that is, a number with at most one more bit than the precision.
    /// Nothing suggests that this ever happens, but it has not been proven for every $x$, and this
    /// function would not terminate if it did.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`ComplexBigExponentFloat::ln_abs_gamma_gaussian_rational_prec_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec` and the
    /// numbers of significant bits of the numerators and the denominator of `x`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ///
    /// let (y, o) =
    ///     ComplexBigExponentFloat::ln_abs_gamma_gaussian_rational_prec_round_ref(&x, 5, Floor);
    /// assert_eq!(y.to_string(), "-3.62");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) =
    ///     ComplexBigExponentFloat::ln_abs_gamma_gaussian_rational_prec_round_ref(&x, 5, Ceiling);
    /// assert_eq!(y.to_string(), "-3.5");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) =
    ///     ComplexBigExponentFloat::ln_abs_gamma_gaussian_rational_prec_round_ref(&x, 20, Nearest);
    /// assert_eq!(y.to_string(), "-3.510216");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn ln_abs_gamma_gaussian_rational_prec_round_ref(
        x: &GaussianRational,
        prec: u64,
        rm: RoundingMode,
    ) -> (BigExponentFloat, Ordering) {
        ln_abs_gamma_gaussian_rational_helper(x, prec, rm)
    }

    /// Computes $\ln|\Gamma(x)|$, the logarithm of the absolute value of the gamma function at a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational) $x$, rounding the
    /// result to the nearest value of the specified precision, and returning the result as a
    /// [`BigExponentFloat`](crate::BigExponentFloat). The [`GaussianRational`] is taken by value.
    /// An [`Ordering`] is also returned, indicating whether the rounded value is less than, equal
    /// to, or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`BigExponentFloat`](crate::BigExponentFloat), whenever this function returns a `NaN` it
    /// also returns `Equal`.
    ///
    /// If the value is equidistant from two values with the specified precision, the one with fewer
    /// 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,p) = \ln|\Gamma(x)|+\varepsilon.
    /// $$
    /// - If $\ln|\Gamma(x)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\ln|\Gamma(x)|$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\ln|\Gamma(x)||\rfloor-p}$.
    ///
    /// See [`ComplexBigExponentFloat::ln_abs_gamma_gaussian_rational_prec_round`] for the special
    /// cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::ln_abs_gamma_gaussian_rational_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec` and the
    /// numbers of significant bits of the numerators and the denominator of `x`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ///
    /// let (y, o) = ComplexBigExponentFloat::ln_abs_gamma_gaussian_rational_prec(x.clone(), 5);
    /// assert_eq!(y.to_string(), "-3.5");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = ComplexBigExponentFloat::ln_abs_gamma_gaussian_rational_prec(x, 20);
    /// assert_eq!(y.to_string(), "-3.510216");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_abs_gamma_gaussian_rational_prec(
        x: GaussianRational,
        prec: u64,
    ) -> (BigExponentFloat, Ordering) {
        ln_abs_gamma_gaussian_rational_helper(&x, prec, Nearest)
    }

    /// Computes $\ln|\Gamma(x)|$, the logarithm of the absolute value of the gamma function at a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational) $x$, rounding the
    /// result to the nearest value of the specified precision, and returning the result as a
    /// [`BigExponentFloat`](crate::BigExponentFloat). The [`GaussianRational`] is taken by
    /// reference. An [`Ordering`] is also returned, indicating whether the rounded value is less
    /// than, equal to, or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`BigExponentFloat`](crate::BigExponentFloat), whenever this function returns a `NaN` it
    /// also returns `Equal`.
    ///
    /// If the value is equidistant from two values with the specified precision, the one with fewer
    /// 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,p) = \ln|\Gamma(x)|+\varepsilon.
    /// $$
    /// - If $\ln|\Gamma(x)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\ln|\Gamma(x)|$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\ln|\Gamma(x)||\rfloor-p}$.
    ///
    /// See [`ComplexBigExponentFloat::ln_abs_gamma_gaussian_rational_prec_round`] for the special
    /// cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::ln_abs_gamma_gaussian_rational_prec_round_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec` and the
    /// numbers of significant bits of the numerators and the denominator of `x`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ///
    /// let (y, o) = ComplexBigExponentFloat::ln_abs_gamma_gaussian_rational_prec_ref(&x, 5);
    /// assert_eq!(y.to_string(), "-3.5");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = ComplexBigExponentFloat::ln_abs_gamma_gaussian_rational_prec_ref(&x, 20);
    /// assert_eq!(y.to_string(), "-3.510216");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn ln_abs_gamma_gaussian_rational_prec_ref(
        x: &GaussianRational,
        prec: u64,
    ) -> (BigExponentFloat, Ordering) {
        ln_abs_gamma_gaussian_rational_helper(x, prec, Nearest)
    }
}
