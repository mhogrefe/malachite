// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::gamma::ln_beta_parts::unrounded_ln_beta_float_rational;
use crate::complex_float::arithmetic::square::square_prec_of;
use crate::{ComplexFloat, Float};
use core::cmp::Ordering;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_q::gaussian_rational::GaussianRational;

// This is equivalent to `lnAbsBetaFloatGaussianRatPrecRound` from `AzComplexFloat/LnBeta.lean`,
// Azurite, except that it has no fuel.
fn ln_abs_beta_complex_float_gaussian_rational_helper(
    x: &ComplexFloat,
    y: &GaussianRational,
    prec: u64,
    rm: RoundingMode,
) -> (Float, Ordering) {
    assert_ne!(prec, 0);
    let [z, _] =
        unrounded_ln_beta_float_rational(ComplexBigExponentFloat::from(x), y, [prec, prec], true);
    Float::from_big_exponent_float_prec_round(z, prec, rm)
}

impl ComplexFloat {
    /// Computes $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the beta function of
    /// a [`ComplexFloat`] and a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), rounding the result
    /// to the specified precision and with the specified rounding mode. Both numbers are taken by
    /// value. An [`Ordering`] is also returned, indicating whether the rounded value is less than,
    /// equal to, or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`Float`](crate::Float), whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = \ln|\mathrm{B}(x,y)|+\varepsilon.
    /// $$
    /// - If $\ln|\mathrm{B}(x,y)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, and $m$ is not `Nearest`, then
    ///   $|\varepsilon| < 2^{\lfloor\log_2 |\ln|\mathrm{B}(x,y)||\rfloor-p+1}$.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon|
    ///   \leq 2^{\lfloor\log_2 |\ln|\mathrm{B}(x,y)||\rfloor-p}$.
    ///
    /// This is the real part of
    /// [`ComplexFloat::ln_beta_complex_float_gaussian_rational_prec_round`]. If $x$ and $y$ are
    /// real, it is the [real function](crate::Float::ln_abs_beta_float_rational_prec_round),
    /// without the sign of $\mathrm{B}(x,y)$, except that it is `NaN` if one of them is infinite.
    /// The result is rounded only once.
    ///
    /// Special cases:
    /// - $f(x,y)=\text{NaN}$ if a part of $x$ is NaN or infinite, or if $x$ or $y$ is zero or a
    ///   negative integer
    /// - $f(x,y)=-\infty$ if $x+y$ is zero or a negative integer and neither $x$ nor $y$ is an
    ///   integer
    /// - $f(x,y)=0$ if $|\mathrm{B}(x,y)|=1$, for example if $x=1$ and $|y|=1$
    ///
    /// The result may overflow or underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// Computing the result requires that, if $x$ and $y$ are not both real, the exact value is not
    /// a rounding boundary, that is, a number with at most one more bit than the precision. The
    /// zeros that occur because $x$ or $y$ is an integer are recognized. Nothing suggests that
    /// there are any other such values, but this has not been proven, and this function would not
    /// terminate if it encountered one.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`ComplexFloat::ln_abs_beta_complex_float_gaussian_rational_prec`] instead. If you know that
    /// your target precision is the maximum precision of the parts of `self`, consider using
    /// [`ComplexFloat::ln_abs_beta_complex_float_gaussian_rational_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec` and the
    /// numbers of significant bits of the parts of `self` and of `other`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = GaussianRational::from_str("3/2+i/3").unwrap();
    ///
    /// let (z, o) = x
    ///     .clone()
    ///     .ln_abs_beta_complex_float_gaussian_rational_prec_round(y.clone(), 5, Floor);
    /// assert_eq!(z.to_string(), "-2.12");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x
    ///     .clone()
    ///     .ln_abs_beta_complex_float_gaussian_rational_prec_round(y.clone(), 5, Ceiling);
    /// assert_eq!(z.to_string(), "-2.00");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = x.ln_abs_beta_complex_float_gaussian_rational_prec_round(y, 20, Nearest);
    /// assert_eq!(z.to_string(), "-2.0765266");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_abs_beta_complex_float_gaussian_rational_prec_round(
        self,
        other: GaussianRational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Float, Ordering) {
        ln_abs_beta_complex_float_gaussian_rational_helper(&self, &other, prec, rm)
    }

    /// Computes $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the beta function of
    /// a [`ComplexFloat`] and a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), rounding the result
    /// to the specified precision and with the specified rounding mode. The first number is taken
    /// by value and the second by reference. An [`Ordering`] is also returned, indicating whether
    /// the rounded value is less than, equal to, or greater than the exact value. Although `NaN`s
    /// are not comparable to any [`Float`](crate::Float), whenever this function returns a `NaN` it
    /// also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = \ln|\mathrm{B}(x,y)|+\varepsilon.
    /// $$
    /// - If $\ln|\mathrm{B}(x,y)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, and $m$ is not `Nearest`, then
    ///   $|\varepsilon| < 2^{\lfloor\log_2 |\ln|\mathrm{B}(x,y)||\rfloor-p+1}$.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon|
    ///   \leq 2^{\lfloor\log_2 |\ln|\mathrm{B}(x,y)||\rfloor-p}$.
    ///
    /// This is the real part of
    /// [`ComplexFloat::ln_beta_complex_float_gaussian_rational_prec_round`]. If $x$ and $y$ are
    /// real, it is the [real function](crate::Float::ln_abs_beta_float_rational_prec_round),
    /// without the sign of $\mathrm{B}(x,y)$, except that it is `NaN` if one of them is infinite.
    /// The result is rounded only once.
    ///
    /// Special cases:
    /// - $f(x,y)=\text{NaN}$ if a part of $x$ is NaN or infinite, or if $x$ or $y$ is zero or a
    ///   negative integer
    /// - $f(x,y)=-\infty$ if $x+y$ is zero or a negative integer and neither $x$ nor $y$ is an
    ///   integer
    /// - $f(x,y)=0$ if $|\mathrm{B}(x,y)|=1$, for example if $x=1$ and $|y|=1$
    ///
    /// The result may overflow or underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// Computing the result requires that, if $x$ and $y$ are not both real, the exact value is not
    /// a rounding boundary, that is, a number with at most one more bit than the precision. The
    /// zeros that occur because $x$ or $y$ is an integer are recognized. Nothing suggests that
    /// there are any other such values, but this has not been proven, and this function would not
    /// terminate if it encountered one.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`ComplexFloat::ln_abs_beta_complex_float_gaussian_rational_prec_val_ref`] instead. If you
    /// know that your target precision is the maximum precision of the parts of `self`, consider
    /// using [`ComplexFloat::ln_abs_beta_complex_float_gaussian_rational_round_val_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec` and the
    /// numbers of significant bits of the parts of `self` and of `other`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = GaussianRational::from_str("3/2+i/3").unwrap();
    ///
    /// let (z, o) = x
    ///     .clone()
    ///     .ln_abs_beta_complex_float_gaussian_rational_prec_round_val_ref(&y, 5, Floor);
    /// assert_eq!(z.to_string(), "-2.12");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x
    ///     .clone()
    ///     .ln_abs_beta_complex_float_gaussian_rational_prec_round_val_ref(&y, 5, Ceiling);
    /// assert_eq!(z.to_string(), "-2.00");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) =
    ///     x.ln_abs_beta_complex_float_gaussian_rational_prec_round_val_ref(&y, 20, Nearest);
    /// assert_eq!(z.to_string(), "-2.0765266");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_abs_beta_complex_float_gaussian_rational_prec_round_val_ref(
        self,
        other: &GaussianRational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Float, Ordering) {
        ln_abs_beta_complex_float_gaussian_rational_helper(&self, other, prec, rm)
    }

    /// Computes $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the beta function of
    /// a [`ComplexFloat`] and a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), rounding the result
    /// to the specified precision and with the specified rounding mode. The first number is taken
    /// by reference and the second by value. An [`Ordering`] is also returned, indicating whether
    /// the rounded value is less than, equal to, or greater than the exact value. Although `NaN`s
    /// are not comparable to any [`Float`](crate::Float), whenever this function returns a `NaN` it
    /// also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = \ln|\mathrm{B}(x,y)|+\varepsilon.
    /// $$
    /// - If $\ln|\mathrm{B}(x,y)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, and $m$ is not `Nearest`, then
    ///   $|\varepsilon| < 2^{\lfloor\log_2 |\ln|\mathrm{B}(x,y)||\rfloor-p+1}$.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon|
    ///   \leq 2^{\lfloor\log_2 |\ln|\mathrm{B}(x,y)||\rfloor-p}$.
    ///
    /// This is the real part of
    /// [`ComplexFloat::ln_beta_complex_float_gaussian_rational_prec_round`]. If $x$ and $y$ are
    /// real, it is the [real function](crate::Float::ln_abs_beta_float_rational_prec_round),
    /// without the sign of $\mathrm{B}(x,y)$, except that it is `NaN` if one of them is infinite.
    /// The result is rounded only once.
    ///
    /// Special cases:
    /// - $f(x,y)=\text{NaN}$ if a part of $x$ is NaN or infinite, or if $x$ or $y$ is zero or a
    ///   negative integer
    /// - $f(x,y)=-\infty$ if $x+y$ is zero or a negative integer and neither $x$ nor $y$ is an
    ///   integer
    /// - $f(x,y)=0$ if $|\mathrm{B}(x,y)|=1$, for example if $x=1$ and $|y|=1$
    ///
    /// The result may overflow or underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// Computing the result requires that, if $x$ and $y$ are not both real, the exact value is not
    /// a rounding boundary, that is, a number with at most one more bit than the precision. The
    /// zeros that occur because $x$ or $y$ is an integer are recognized. Nothing suggests that
    /// there are any other such values, but this has not been proven, and this function would not
    /// terminate if it encountered one.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`ComplexFloat::ln_abs_beta_complex_float_gaussian_rational_prec_ref_val`] instead. If you
    /// know that your target precision is the maximum precision of the parts of `self`, consider
    /// using [`ComplexFloat::ln_abs_beta_complex_float_gaussian_rational_round_ref_val`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec` and the
    /// numbers of significant bits of the parts of `self` and of `other`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = GaussianRational::from_str("3/2+i/3").unwrap();
    ///
    /// let (z, o) =
    ///     x.ln_abs_beta_complex_float_gaussian_rational_prec_round_ref_val(y.clone(), 5, Floor);
    /// assert_eq!(z.to_string(), "-2.12");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) =
    ///     x.ln_abs_beta_complex_float_gaussian_rational_prec_round_ref_val(y.clone(), 5, Ceiling);
    /// assert_eq!(z.to_string(), "-2.00");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) =
    ///     x.ln_abs_beta_complex_float_gaussian_rational_prec_round_ref_val(y, 20, Nearest);
    /// assert_eq!(z.to_string(), "-2.0765266");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_abs_beta_complex_float_gaussian_rational_prec_round_ref_val(
        &self,
        other: GaussianRational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Float, Ordering) {
        ln_abs_beta_complex_float_gaussian_rational_helper(self, &other, prec, rm)
    }

    /// Computes $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the beta function of
    /// a [`ComplexFloat`] and a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), rounding the result
    /// to the specified precision and with the specified rounding mode. Both numbers are taken by
    /// reference. An [`Ordering`] is also returned, indicating whether the rounded value is less
    /// than, equal to, or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`Float`](crate::Float), whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = \ln|\mathrm{B}(x,y)|+\varepsilon.
    /// $$
    /// - If $\ln|\mathrm{B}(x,y)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, and $m$ is not `Nearest`, then
    ///   $|\varepsilon| < 2^{\lfloor\log_2 |\ln|\mathrm{B}(x,y)||\rfloor-p+1}$.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon|
    ///   \leq 2^{\lfloor\log_2 |\ln|\mathrm{B}(x,y)||\rfloor-p}$.
    ///
    /// This is the real part of
    /// [`ComplexFloat::ln_beta_complex_float_gaussian_rational_prec_round`]. If $x$ and $y$ are
    /// real, it is the [real function](crate::Float::ln_abs_beta_float_rational_prec_round),
    /// without the sign of $\mathrm{B}(x,y)$, except that it is `NaN` if one of them is infinite.
    /// The result is rounded only once.
    ///
    /// Special cases:
    /// - $f(x,y)=\text{NaN}$ if a part of $x$ is NaN or infinite, or if $x$ or $y$ is zero or a
    ///   negative integer
    /// - $f(x,y)=-\infty$ if $x+y$ is zero or a negative integer and neither $x$ nor $y$ is an
    ///   integer
    /// - $f(x,y)=0$ if $|\mathrm{B}(x,y)|=1$, for example if $x=1$ and $|y|=1$
    ///
    /// The result may overflow or underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// Computing the result requires that, if $x$ and $y$ are not both real, the exact value is not
    /// a rounding boundary, that is, a number with at most one more bit than the precision. The
    /// zeros that occur because $x$ or $y$ is an integer are recognized. Nothing suggests that
    /// there are any other such values, but this has not been proven, and this function would not
    /// terminate if it encountered one.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`ComplexFloat::ln_abs_beta_complex_float_gaussian_rational_prec_ref_ref`] instead. If you
    /// know that your target precision is the maximum precision of the parts of `self`, consider
    /// using [`ComplexFloat::ln_abs_beta_complex_float_gaussian_rational_round_ref_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec` and the
    /// numbers of significant bits of the parts of `self` and of `other`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = GaussianRational::from_str("3/2+i/3").unwrap();
    ///
    /// let (z, o) = x.ln_abs_beta_complex_float_gaussian_rational_prec_round_ref_ref(&y, 5, Floor);
    /// assert_eq!(z.to_string(), "-2.12");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) =
    ///     x.ln_abs_beta_complex_float_gaussian_rational_prec_round_ref_ref(&y, 5, Ceiling);
    /// assert_eq!(z.to_string(), "-2.00");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) =
    ///     x.ln_abs_beta_complex_float_gaussian_rational_prec_round_ref_ref(&y, 20, Nearest);
    /// assert_eq!(z.to_string(), "-2.0765266");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn ln_abs_beta_complex_float_gaussian_rational_prec_round_ref_ref(
        &self,
        other: &GaussianRational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Float, Ordering) {
        ln_abs_beta_complex_float_gaussian_rational_helper(self, other, prec, rm)
    }

    /// Computes $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the beta function of
    /// a [`ComplexFloat`] and a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), rounding the result
    /// to the nearest value of the specified precision. Both numbers are taken by value. An
    /// [`Ordering`] is also returned, indicating whether the rounded value is less than, equal to,
    /// or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`Float`](crate::Float), whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// If the result is equidistant from two values with the specified precision, the value with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p) = \ln|\mathrm{B}(x,y)|+\varepsilon.
    /// $$
    /// - If $\ln|\mathrm{B}(x,y)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\ln|\mathrm{B}(x,y)||\rfloor-p}$.
    ///
    /// This is the real part of
    /// [`ComplexFloat::ln_beta_complex_float_gaussian_rational_prec_round`]. If $x$ and $y$ are
    /// real, it is the [real function](crate::Float::ln_abs_beta_float_rational_prec_round),
    /// without the sign of $\mathrm{B}(x,y)$, except that it is `NaN` if one of them is infinite.
    /// The result is rounded only once.
    ///
    /// Special cases:
    /// - $f(x,y)=\text{NaN}$ if a part of $x$ is NaN or infinite, or if $x$ or $y$ is zero or a
    ///   negative integer
    /// - $f(x,y)=-\infty$ if $x+y$ is zero or a negative integer and neither $x$ nor $y$ is an
    ///   integer
    /// - $f(x,y)=0$ if $|\mathrm{B}(x,y)|=1$, for example if $x=1$ and $|y|=1$
    ///
    /// The result may overflow or underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// Computing the result requires that, if $x$ and $y$ are not both real, the exact value is not
    /// a rounding boundary, that is, a number with at most one more bit than the precision. The
    /// zeros that occur because $x$ or $y$ is an integer are recognized. Nothing suggests that
    /// there are any other such values, but this has not been proven, and this function would not
    /// terminate if it encountered one.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`ComplexFloat::ln_abs_beta_complex_float_gaussian_rational_prec_round`] instead. If you
    /// know that your target precision is the maximum precision of the parts of `self`, consider
    /// using [`ComplexFloat::ln_abs_beta_complex_float_gaussian_rational_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec` and the
    /// numbers of significant bits of the parts of `self` and of `other`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = GaussianRational::from_str("3/2+i/3").unwrap();
    ///
    /// let (z, o) = x
    ///     .clone()
    ///     .ln_abs_beta_complex_float_gaussian_rational_prec(y.clone(), 5);
    /// assert_eq!(z.to_string(), "-2.12");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x.ln_abs_beta_complex_float_gaussian_rational_prec(y, 20);
    /// assert_eq!(z.to_string(), "-2.0765266");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_abs_beta_complex_float_gaussian_rational_prec(
        self,
        other: GaussianRational,
        prec: u64,
    ) -> (Float, Ordering) {
        ln_abs_beta_complex_float_gaussian_rational_helper(&self, &other, prec, Nearest)
    }

    /// Computes $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the beta function of
    /// a [`ComplexFloat`] and a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), rounding the result
    /// to the nearest value of the specified precision. The first number is taken by value and the
    /// second by reference. An [`Ordering`] is also returned, indicating whether the rounded value
    /// is less than, equal to, or greater than the exact value. Although `NaN`s are not comparable
    /// to any [`Float`](crate::Float), whenever this function returns a `NaN` it also returns
    /// `Equal`.
    ///
    /// If the result is equidistant from two values with the specified precision, the value with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p) = \ln|\mathrm{B}(x,y)|+\varepsilon.
    /// $$
    /// - If $\ln|\mathrm{B}(x,y)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\ln|\mathrm{B}(x,y)||\rfloor-p}$.
    ///
    /// This is the real part of
    /// [`ComplexFloat::ln_beta_complex_float_gaussian_rational_prec_round`]. If $x$ and $y$ are
    /// real, it is the [real function](crate::Float::ln_abs_beta_float_rational_prec_round),
    /// without the sign of $\mathrm{B}(x,y)$, except that it is `NaN` if one of them is infinite.
    /// The result is rounded only once.
    ///
    /// Special cases:
    /// - $f(x,y)=\text{NaN}$ if a part of $x$ is NaN or infinite, or if $x$ or $y$ is zero or a
    ///   negative integer
    /// - $f(x,y)=-\infty$ if $x+y$ is zero or a negative integer and neither $x$ nor $y$ is an
    ///   integer
    /// - $f(x,y)=0$ if $|\mathrm{B}(x,y)|=1$, for example if $x=1$ and $|y|=1$
    ///
    /// The result may overflow or underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// Computing the result requires that, if $x$ and $y$ are not both real, the exact value is not
    /// a rounding boundary, that is, a number with at most one more bit than the precision. The
    /// zeros that occur because $x$ or $y$ is an integer are recognized. Nothing suggests that
    /// there are any other such values, but this has not been proven, and this function would not
    /// terminate if it encountered one.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`ComplexFloat::ln_abs_beta_complex_float_gaussian_rational_prec_round_val_ref`] instead. If
    /// you know that your target precision is the maximum precision of the parts of `self`,
    /// consider using [`ComplexFloat::ln_abs_beta_complex_float_gaussian_rational_round_val_ref`]
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec` and the
    /// numbers of significant bits of the parts of `self` and of `other`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = GaussianRational::from_str("3/2+i/3").unwrap();
    ///
    /// let (z, o) = x
    ///     .clone()
    ///     .ln_abs_beta_complex_float_gaussian_rational_prec_val_ref(&y, 5);
    /// assert_eq!(z.to_string(), "-2.12");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x.ln_abs_beta_complex_float_gaussian_rational_prec_val_ref(&y, 20);
    /// assert_eq!(z.to_string(), "-2.0765266");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_abs_beta_complex_float_gaussian_rational_prec_val_ref(
        self,
        other: &GaussianRational,
        prec: u64,
    ) -> (Float, Ordering) {
        ln_abs_beta_complex_float_gaussian_rational_helper(&self, other, prec, Nearest)
    }

    /// Computes $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the beta function of
    /// a [`ComplexFloat`] and a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), rounding the result
    /// to the nearest value of the specified precision. The first number is taken by reference and
    /// the second by value. An [`Ordering`] is also returned, indicating whether the rounded value
    /// is less than, equal to, or greater than the exact value. Although `NaN`s are not comparable
    /// to any [`Float`](crate::Float), whenever this function returns a `NaN` it also returns
    /// `Equal`.
    ///
    /// If the result is equidistant from two values with the specified precision, the value with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p) = \ln|\mathrm{B}(x,y)|+\varepsilon.
    /// $$
    /// - If $\ln|\mathrm{B}(x,y)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\ln|\mathrm{B}(x,y)||\rfloor-p}$.
    ///
    /// This is the real part of
    /// [`ComplexFloat::ln_beta_complex_float_gaussian_rational_prec_round`]. If $x$ and $y$ are
    /// real, it is the [real function](crate::Float::ln_abs_beta_float_rational_prec_round),
    /// without the sign of $\mathrm{B}(x,y)$, except that it is `NaN` if one of them is infinite.
    /// The result is rounded only once.
    ///
    /// Special cases:
    /// - $f(x,y)=\text{NaN}$ if a part of $x$ is NaN or infinite, or if $x$ or $y$ is zero or a
    ///   negative integer
    /// - $f(x,y)=-\infty$ if $x+y$ is zero or a negative integer and neither $x$ nor $y$ is an
    ///   integer
    /// - $f(x,y)=0$ if $|\mathrm{B}(x,y)|=1$, for example if $x=1$ and $|y|=1$
    ///
    /// The result may overflow or underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// Computing the result requires that, if $x$ and $y$ are not both real, the exact value is not
    /// a rounding boundary, that is, a number with at most one more bit than the precision. The
    /// zeros that occur because $x$ or $y$ is an integer are recognized. Nothing suggests that
    /// there are any other such values, but this has not been proven, and this function would not
    /// terminate if it encountered one.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`ComplexFloat::ln_abs_beta_complex_float_gaussian_rational_prec_round_ref_val`] instead. If
    /// you know that your target precision is the maximum precision of the parts of `self`,
    /// consider using [`ComplexFloat::ln_abs_beta_complex_float_gaussian_rational_round_ref_val`]
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec` and the
    /// numbers of significant bits of the parts of `self` and of `other`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = GaussianRational::from_str("3/2+i/3").unwrap();
    ///
    /// let (z, o) = x.ln_abs_beta_complex_float_gaussian_rational_prec_ref_val(y.clone(), 5);
    /// assert_eq!(z.to_string(), "-2.12");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x.ln_abs_beta_complex_float_gaussian_rational_prec_ref_val(y, 20);
    /// assert_eq!(z.to_string(), "-2.0765266");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_abs_beta_complex_float_gaussian_rational_prec_ref_val(
        &self,
        other: GaussianRational,
        prec: u64,
    ) -> (Float, Ordering) {
        ln_abs_beta_complex_float_gaussian_rational_helper(self, &other, prec, Nearest)
    }

    /// Computes $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the beta function of
    /// a [`ComplexFloat`] and a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), rounding the result
    /// to the nearest value of the specified precision. Both numbers are taken by reference. An
    /// [`Ordering`] is also returned, indicating whether the rounded value is less than, equal to,
    /// or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`Float`](crate::Float), whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// If the result is equidistant from two values with the specified precision, the value with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p) = \ln|\mathrm{B}(x,y)|+\varepsilon.
    /// $$
    /// - If $\ln|\mathrm{B}(x,y)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\ln|\mathrm{B}(x,y)||\rfloor-p}$.
    ///
    /// This is the real part of
    /// [`ComplexFloat::ln_beta_complex_float_gaussian_rational_prec_round`]. If $x$ and $y$ are
    /// real, it is the [real function](crate::Float::ln_abs_beta_float_rational_prec_round),
    /// without the sign of $\mathrm{B}(x,y)$, except that it is `NaN` if one of them is infinite.
    /// The result is rounded only once.
    ///
    /// Special cases:
    /// - $f(x,y)=\text{NaN}$ if a part of $x$ is NaN or infinite, or if $x$ or $y$ is zero or a
    ///   negative integer
    /// - $f(x,y)=-\infty$ if $x+y$ is zero or a negative integer and neither $x$ nor $y$ is an
    ///   integer
    /// - $f(x,y)=0$ if $|\mathrm{B}(x,y)|=1$, for example if $x=1$ and $|y|=1$
    ///
    /// The result may overflow or underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// Computing the result requires that, if $x$ and $y$ are not both real, the exact value is not
    /// a rounding boundary, that is, a number with at most one more bit than the precision. The
    /// zeros that occur because $x$ or $y$ is an integer are recognized. Nothing suggests that
    /// there are any other such values, but this has not been proven, and this function would not
    /// terminate if it encountered one.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`ComplexFloat::ln_abs_beta_complex_float_gaussian_rational_prec_round_ref_ref`] instead. If
    /// you know that your target precision is the maximum precision of the parts of `self`,
    /// consider using [`ComplexFloat::ln_abs_beta_complex_float_gaussian_rational_round_ref_ref`]
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec` and the
    /// numbers of significant bits of the parts of `self` and of `other`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = GaussianRational::from_str("3/2+i/3").unwrap();
    ///
    /// let (z, o) = x.ln_abs_beta_complex_float_gaussian_rational_prec_ref_ref(&y, 5);
    /// assert_eq!(z.to_string(), "-2.12");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x.ln_abs_beta_complex_float_gaussian_rational_prec_ref_ref(&y, 20);
    /// assert_eq!(z.to_string(), "-2.0765266");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn ln_abs_beta_complex_float_gaussian_rational_prec_ref_ref(
        &self,
        other: &GaussianRational,
        prec: u64,
    ) -> (Float, Ordering) {
        ln_abs_beta_complex_float_gaussian_rational_helper(self, other, prec, Nearest)
    }

    /// Computes $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the beta function of
    /// a [`ComplexFloat`] and a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), rounding the result
    /// with the specified rounding mode. Both numbers are taken by value. An [`Ordering`] is also
    /// returned, indicating whether the rounded value is less than, equal to, or greater than the
    /// exact value. Although `NaN`s are not comparable to any [`Float`](crate::Float), whenever
    /// this function returns a `NaN` it also returns `Equal`.
    ///
    /// The precision of the output is the maximum precision of the parts of `self`. See
    /// [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m) = \ln|\mathrm{B}(x,y)|+\varepsilon.
    /// $$
    /// - If $\ln|\mathrm{B}(x,y)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, and $m$ is not `Nearest`, then
    ///   $|\varepsilon| < 2^{\lfloor\log_2 |\ln|\mathrm{B}(x,y)||\rfloor-p+1}$.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon|
    ///   \leq 2^{\lfloor\log_2 |\ln|\mathrm{B}(x,y)||\rfloor-p}$.
    ///
    /// Here $p$ is the maximum precision of the parts of `self`.
    ///
    /// This is the real part of
    /// [`ComplexFloat::ln_beta_complex_float_gaussian_rational_prec_round`]. If $x$ and $y$ are
    /// real, it is the [real function](crate::Float::ln_abs_beta_float_rational_prec_round),
    /// without the sign of $\mathrm{B}(x,y)$, except that it is `NaN` if one of them is infinite.
    /// The result is rounded only once.
    ///
    /// Special cases:
    /// - $f(x,y)=\text{NaN}$ if a part of $x$ is NaN or infinite, or if $x$ or $y$ is zero or a
    ///   negative integer
    /// - $f(x,y)=-\infty$ if $x+y$ is zero or a negative integer and neither $x$ nor $y$ is an
    ///   integer
    /// - $f(x,y)=0$ if $|\mathrm{B}(x,y)|=1$, for example if $x=1$ and $|y|=1$
    ///
    /// The result may overflow or underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// Computing the result requires that, if $x$ and $y$ are not both real, the exact value is not
    /// a rounding boundary, that is, a number with at most one more bit than the precision. The
    /// zeros that occur because $x$ or $y$ is an integer are recognized. Nothing suggests that
    /// there are any other such values, but this has not been proven, and this function would not
    /// terminate if it encountered one.
    ///
    /// If you want to specify an output precision, consider using
    /// [`ComplexFloat::ln_abs_beta_complex_float_gaussian_rational_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self` and of `other`.
    ///
    /// # Panics
    /// Panics if `rm` is `Exact` but the result cannot be represented exactly with that precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = GaussianRational::from_str("3/2+i/3").unwrap();
    ///
    /// let (z, o) = x
    ///     .clone()
    ///     .ln_abs_beta_complex_float_gaussian_rational_round(y.clone(), Floor);
    /// assert_eq!(z.to_string(), "-2.076526642");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x
    ///     .clone()
    ///     .ln_abs_beta_complex_float_gaussian_rational_round(y.clone(), Ceiling);
    /// assert_eq!(z.to_string(), "-2.076526612");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = x.ln_abs_beta_complex_float_gaussian_rational_round(y, Nearest);
    /// assert_eq!(z.to_string(), "-2.076526612");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_abs_beta_complex_float_gaussian_rational_round(
        self,
        other: GaussianRational,
        rm: RoundingMode,
    ) -> (Float, Ordering) {
        let prec = square_prec_of(&self);
        ln_abs_beta_complex_float_gaussian_rational_helper(&self, &other, prec, rm)
    }

    /// Computes $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the beta function of
    /// a [`ComplexFloat`] and a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), rounding the result
    /// with the specified rounding mode. The first number is taken by value and the second by
    /// reference. An [`Ordering`] is also returned, indicating whether the rounded value is less
    /// than, equal to, or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`Float`](crate::Float), whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// The precision of the output is the maximum precision of the parts of `self`. See
    /// [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m) = \ln|\mathrm{B}(x,y)|+\varepsilon.
    /// $$
    /// - If $\ln|\mathrm{B}(x,y)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, and $m$ is not `Nearest`, then
    ///   $|\varepsilon| < 2^{\lfloor\log_2 |\ln|\mathrm{B}(x,y)||\rfloor-p+1}$.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon|
    ///   \leq 2^{\lfloor\log_2 |\ln|\mathrm{B}(x,y)||\rfloor-p}$.
    ///
    /// Here $p$ is the maximum precision of the parts of `self`.
    ///
    /// This is the real part of
    /// [`ComplexFloat::ln_beta_complex_float_gaussian_rational_prec_round`]. If $x$ and $y$ are
    /// real, it is the [real function](crate::Float::ln_abs_beta_float_rational_prec_round),
    /// without the sign of $\mathrm{B}(x,y)$, except that it is `NaN` if one of them is infinite.
    /// The result is rounded only once.
    ///
    /// Special cases:
    /// - $f(x,y)=\text{NaN}$ if a part of $x$ is NaN or infinite, or if $x$ or $y$ is zero or a
    ///   negative integer
    /// - $f(x,y)=-\infty$ if $x+y$ is zero or a negative integer and neither $x$ nor $y$ is an
    ///   integer
    /// - $f(x,y)=0$ if $|\mathrm{B}(x,y)|=1$, for example if $x=1$ and $|y|=1$
    ///
    /// The result may overflow or underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// Computing the result requires that, if $x$ and $y$ are not both real, the exact value is not
    /// a rounding boundary, that is, a number with at most one more bit than the precision. The
    /// zeros that occur because $x$ or $y$ is an integer are recognized. Nothing suggests that
    /// there are any other such values, but this has not been proven, and this function would not
    /// terminate if it encountered one.
    ///
    /// If you want to specify an output precision, consider using
    /// [`ComplexFloat::ln_abs_beta_complex_float_gaussian_rational_prec_round_val_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self` and of `other`.
    ///
    /// # Panics
    /// Panics if `rm` is `Exact` but the result cannot be represented exactly with that precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = GaussianRational::from_str("3/2+i/3").unwrap();
    ///
    /// let (z, o) = x
    ///     .clone()
    ///     .ln_abs_beta_complex_float_gaussian_rational_round_val_ref(&y, Floor);
    /// assert_eq!(z.to_string(), "-2.076526642");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x
    ///     .clone()
    ///     .ln_abs_beta_complex_float_gaussian_rational_round_val_ref(&y, Ceiling);
    /// assert_eq!(z.to_string(), "-2.076526612");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = x.ln_abs_beta_complex_float_gaussian_rational_round_val_ref(&y, Nearest);
    /// assert_eq!(z.to_string(), "-2.076526612");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_abs_beta_complex_float_gaussian_rational_round_val_ref(
        self,
        other: &GaussianRational,
        rm: RoundingMode,
    ) -> (Float, Ordering) {
        let prec = square_prec_of(&self);
        ln_abs_beta_complex_float_gaussian_rational_helper(&self, other, prec, rm)
    }

    /// Computes $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the beta function of
    /// a [`ComplexFloat`] and a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), rounding the result
    /// with the specified rounding mode. The first number is taken by reference and the second by
    /// value. An [`Ordering`] is also returned, indicating whether the rounded value is less than,
    /// equal to, or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`Float`](crate::Float), whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// The precision of the output is the maximum precision of the parts of `self`. See
    /// [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m) = \ln|\mathrm{B}(x,y)|+\varepsilon.
    /// $$
    /// - If $\ln|\mathrm{B}(x,y)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, and $m$ is not `Nearest`, then
    ///   $|\varepsilon| < 2^{\lfloor\log_2 |\ln|\mathrm{B}(x,y)||\rfloor-p+1}$.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon|
    ///   \leq 2^{\lfloor\log_2 |\ln|\mathrm{B}(x,y)||\rfloor-p}$.
    ///
    /// Here $p$ is the maximum precision of the parts of `self`.
    ///
    /// This is the real part of
    /// [`ComplexFloat::ln_beta_complex_float_gaussian_rational_prec_round`]. If $x$ and $y$ are
    /// real, it is the [real function](crate::Float::ln_abs_beta_float_rational_prec_round),
    /// without the sign of $\mathrm{B}(x,y)$, except that it is `NaN` if one of them is infinite.
    /// The result is rounded only once.
    ///
    /// Special cases:
    /// - $f(x,y)=\text{NaN}$ if a part of $x$ is NaN or infinite, or if $x$ or $y$ is zero or a
    ///   negative integer
    /// - $f(x,y)=-\infty$ if $x+y$ is zero or a negative integer and neither $x$ nor $y$ is an
    ///   integer
    /// - $f(x,y)=0$ if $|\mathrm{B}(x,y)|=1$, for example if $x=1$ and $|y|=1$
    ///
    /// The result may overflow or underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// Computing the result requires that, if $x$ and $y$ are not both real, the exact value is not
    /// a rounding boundary, that is, a number with at most one more bit than the precision. The
    /// zeros that occur because $x$ or $y$ is an integer are recognized. Nothing suggests that
    /// there are any other such values, but this has not been proven, and this function would not
    /// terminate if it encountered one.
    ///
    /// If you want to specify an output precision, consider using
    /// [`ComplexFloat::ln_abs_beta_complex_float_gaussian_rational_prec_round_ref_val`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self` and of `other`.
    ///
    /// # Panics
    /// Panics if `rm` is `Exact` but the result cannot be represented exactly with that precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = GaussianRational::from_str("3/2+i/3").unwrap();
    ///
    /// let (z, o) = x.ln_abs_beta_complex_float_gaussian_rational_round_ref_val(y.clone(), Floor);
    /// assert_eq!(z.to_string(), "-2.076526642");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) =
    ///     x.ln_abs_beta_complex_float_gaussian_rational_round_ref_val(y.clone(), Ceiling);
    /// assert_eq!(z.to_string(), "-2.076526612");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = x.ln_abs_beta_complex_float_gaussian_rational_round_ref_val(y, Nearest);
    /// assert_eq!(z.to_string(), "-2.076526612");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_abs_beta_complex_float_gaussian_rational_round_ref_val(
        &self,
        other: GaussianRational,
        rm: RoundingMode,
    ) -> (Float, Ordering) {
        let prec = square_prec_of(self);
        ln_abs_beta_complex_float_gaussian_rational_helper(self, &other, prec, rm)
    }

    /// Computes $\ln|\mathrm{B}(x,y)|$, the logarithm of the absolute value of the beta function of
    /// a [`ComplexFloat`] and a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), rounding the result
    /// with the specified rounding mode. Both numbers are taken by reference. An [`Ordering`] is
    /// also returned, indicating whether the rounded value is less than, equal to, or greater than
    /// the exact value. Although `NaN`s are not comparable to any [`Float`](crate::Float), whenever
    /// this function returns a `NaN` it also returns `Equal`.
    ///
    /// The precision of the output is the maximum precision of the parts of `self`. See
    /// [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m) = \ln|\mathrm{B}(x,y)|+\varepsilon.
    /// $$
    /// - If $\ln|\mathrm{B}(x,y)|$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or
    ///   assumed to be 0.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, and $m$ is not `Nearest`, then
    ///   $|\varepsilon| < 2^{\lfloor\log_2 |\ln|\mathrm{B}(x,y)||\rfloor-p+1}$.
    /// - If $\ln|\mathrm{B}(x,y)|$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon|
    ///   \leq 2^{\lfloor\log_2 |\ln|\mathrm{B}(x,y)||\rfloor-p}$.
    ///
    /// Here $p$ is the maximum precision of the parts of `self`.
    ///
    /// This is the real part of
    /// [`ComplexFloat::ln_beta_complex_float_gaussian_rational_prec_round`]. If $x$ and $y$ are
    /// real, it is the [real function](crate::Float::ln_abs_beta_float_rational_prec_round),
    /// without the sign of $\mathrm{B}(x,y)$, except that it is `NaN` if one of them is infinite.
    /// The result is rounded only once.
    ///
    /// Special cases:
    /// - $f(x,y)=\text{NaN}$ if a part of $x$ is NaN or infinite, or if $x$ or $y$ is zero or a
    ///   negative integer
    /// - $f(x,y)=-\infty$ if $x+y$ is zero or a negative integer and neither $x$ nor $y$ is an
    ///   integer
    /// - $f(x,y)=0$ if $|\mathrm{B}(x,y)|=1$, for example if $x=1$ and $|y|=1$
    ///
    /// The result may overflow or underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// Computing the result requires that, if $x$ and $y$ are not both real, the exact value is not
    /// a rounding boundary, that is, a number with at most one more bit than the precision. The
    /// zeros that occur because $x$ or $y$ is an integer are recognized. Nothing suggests that
    /// there are any other such values, but this has not been proven, and this function would not
    /// terminate if it encountered one.
    ///
    /// If you want to specify an output precision, consider using
    /// [`ComplexFloat::ln_abs_beta_complex_float_gaussian_rational_prec_round_ref_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self` and of `other`.
    ///
    /// # Panics
    /// Panics if `rm` is `Exact` but the result cannot be represented exactly with that precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = GaussianRational::from_str("3/2+i/3").unwrap();
    ///
    /// let (z, o) = x.ln_abs_beta_complex_float_gaussian_rational_round_ref_ref(&y, Floor);
    /// assert_eq!(z.to_string(), "-2.076526642");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x.ln_abs_beta_complex_float_gaussian_rational_round_ref_ref(&y, Ceiling);
    /// assert_eq!(z.to_string(), "-2.076526612");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = x.ln_abs_beta_complex_float_gaussian_rational_round_ref_ref(&y, Nearest);
    /// assert_eq!(z.to_string(), "-2.076526612");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn ln_abs_beta_complex_float_gaussian_rational_round_ref_ref(
        &self,
        other: &GaussianRational,
        rm: RoundingMode,
    ) -> (Float, Ordering) {
        let prec = square_prec_of(self);
        ln_abs_beta_complex_float_gaussian_rational_helper(self, other, prec, rm)
    }
}
