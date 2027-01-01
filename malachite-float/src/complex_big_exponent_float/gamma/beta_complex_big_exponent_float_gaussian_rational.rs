// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::gamma::beta_parts::unrounded_beta_float_rational;
use core::cmp::Ordering;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_q::gaussian_rational::GaussianRational;

// This is equivalent to `betaFloatGaussianRatPrecRound` from
// `AzComplexBigExpFloat/BetaGaussianRat.lean`, Azurite, except that it has no fuel.
fn beta_complex_big_exponent_float_gaussian_rational_helper(
    x: ComplexBigExponentFloat,
    y: &GaussianRational,
    (prec_re, prec_im): (u64, u64),
    (rm_re, rm_im): (RoundingMode, RoundingMode),
) -> (ComplexBigExponentFloat, Ordering, Ordering) {
    assert_ne!(prec_re, 0);
    assert_ne!(prec_im, 0);
    let [real, imaginary] = unrounded_beta_float_rational(x, y, [prec_re, prec_im], false);
    ComplexBigExponentFloat { real, imaginary }.round_to_prec_round(prec_re, prec_im, rm_re, rm_im)
}

impl ComplexBigExponentFloat {
    /// Computes the beta function $\mathrm{B}(x,y)$ of a [`ComplexBigExponentFloat`] and a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), rounding each part
    /// of the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`. Both numbers are taken by value. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded value are less
    /// than, equal to, or greater than those of the exact value. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p_r,p_i,m_r,m_i) = \mathrm{B}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\mathrm{B}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\mathrm{B}(x,y))$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\mathrm{B}(x,y))|\rfloor-p_r+1}$.
    /// - If $\Re(\mathrm{B}(x,y))$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\mathrm{B}(x,y))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\mathrm{B}(x,y))$, $p_i$, and $m_i$ in place
    ///   of $\Re(\mathrm{B}(x,y))$, $p_r$, and $m_r$.
    ///
    /// The beta function is
    /// $$
    /// \mathrm{B}(x,y) = \frac{\Gamma(x)\Gamma(y)}{\Gamma(x+y)},
    /// $$
    /// where $\Gamma$ is the gamma function. It is symmetric,
    /// $\mathrm{B}(\overline{x},\overline{y})=\overline{\mathrm{B}(x,y)}$, and if the real parts of
    /// $x$ and $y$ are positive, it is $\int_0^1 t^{x-1}(1-t)^{y-1}\,\mathrm{d}t$. Each part is
    /// rounded only once.
    ///
    /// Special cases:
    /// - $f(x,y)=\text{NaN}+\text{NaN}i$ if a part of $x$ is NaN or infinite, or if $x$ or $y$ is
    ///   zero or a negative integer
    /// - $f(x,y)=0$ if $x+y$ is zero or a negative integer and neither $x$ nor $y$ is an integer
    ///
    /// If $x$ and $y$ are real, the real part of the result is that of
    /// [`BigExponentFloat::beta_big_exponent_float_rational_prec_round`](crate::BigExponentFloat::beta_big_exponent_float_rational_prec_round),
    /// and the imaginary part is zero. But if one of them is infinite, both parts are NaN.
    ///
    /// Warning: if at least two of $|x|$, $|y|$, and $|x+y|$ are large, and the third one is not
    /// small, $\ln\mathrm{B}(x,y)$ is at least about as large as the least of them. So the working
    /// precision and the exponent of the result have at least as many bits as its exponent. This is
    /// also the case if $x+y$ is small but $x$ and $y$ have large imaginary parts.
    ///
    /// Computing a part of the result requires that, if $x$ and $y$ are not both real, the exact
    /// part is not a rounding boundary, that is, a number with at most one more bit than the
    /// precision. The parts that are zero or rational because $x$, $y$, $x+y$, or $x-\overline{y}$
    /// is an integer are recognized. Nothing suggests that there are any other such parts, but this
    /// has not been proven, and this function would not terminate if it encountered one.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::beta_complex_big_exponent_float_gaussian_rational_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of `self` and `other`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the result cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = GaussianRational::from_str("3/2+i/3").unwrap();
    ///
    /// let (z, o_re, o_im) = x
    ///     .clone()
    ///     .beta_complex_big_exponent_float_gaussian_rational_prec_round(
    ///         y.clone(),
    ///         5,
    ///         20,
    ///         Floor,
    ///         Ceiling,
    ///     );
    /// assert_eq!(z.to_string(), "-0.0176+0.12416971i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.beta_complex_big_exponent_float_gaussian_rational_prec_round(
    ///     y, 20, 5, Nearest, Nearest,
    /// );
    /// assert_eq!(z.to_string(), "-0.017270416+0.12i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn beta_complex_big_exponent_float_gaussian_rational_prec_round(
        self,
        other: GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        beta_complex_big_exponent_float_gaussian_rational_helper(
            self,
            &other,
            (prec_re, prec_im),
            (rm_re, rm_im),
        )
    }

    /// Computes the beta function $\mathrm{B}(x,y)$ of a [`ComplexBigExponentFloat`] and a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), rounding each part
    /// of the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`. The first number is taken by value and the second by reference.
    /// Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded value are less than, equal to, or greater than those of the exact value. Whenever a
    /// part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p_r,p_i,m_r,m_i) = \mathrm{B}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\mathrm{B}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\mathrm{B}(x,y))$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\mathrm{B}(x,y))|\rfloor-p_r+1}$.
    /// - If $\Re(\mathrm{B}(x,y))$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\mathrm{B}(x,y))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\mathrm{B}(x,y))$, $p_i$, and $m_i$ in place
    ///   of $\Re(\mathrm{B}(x,y))$, $p_r$, and $m_r$.
    ///
    /// The beta function is
    /// $$
    /// \mathrm{B}(x,y) = \frac{\Gamma(x)\Gamma(y)}{\Gamma(x+y)},
    /// $$
    /// where $\Gamma$ is the gamma function. It is symmetric,
    /// $\mathrm{B}(\overline{x},\overline{y})=\overline{\mathrm{B}(x,y)}$, and if the real parts of
    /// $x$ and $y$ are positive, it is $\int_0^1 t^{x-1}(1-t)^{y-1}\,\mathrm{d}t$. Each part is
    /// rounded only once.
    ///
    /// Special cases:
    /// - $f(x,y)=\text{NaN}+\text{NaN}i$ if a part of $x$ is NaN or infinite, or if $x$ or $y$ is
    ///   zero or a negative integer
    /// - $f(x,y)=0$ if $x+y$ is zero or a negative integer and neither $x$ nor $y$ is an integer
    ///
    /// If $x$ and $y$ are real, the real part of the result is that of
    /// [`BigExponentFloat::beta_big_exponent_float_rational_prec_round`](crate::BigExponentFloat::beta_big_exponent_float_rational_prec_round),
    /// and the imaginary part is zero. But if one of them is infinite, both parts are NaN.
    ///
    /// Warning: if at least two of $|x|$, $|y|$, and $|x+y|$ are large, and the third one is not
    /// small, $\ln\mathrm{B}(x,y)$ is at least about as large as the least of them. So the working
    /// precision and the exponent of the result have at least as many bits as its exponent. This is
    /// also the case if $x+y$ is small but $x$ and $y$ have large imaginary parts.
    ///
    /// Computing a part of the result requires that, if $x$ and $y$ are not both real, the exact
    /// part is not a rounding boundary, that is, a number with at most one more bit than the
    /// precision. The parts that are zero or rational because $x$, $y$, $x+y$, or $x-\overline{y}$
    /// is an integer are recognized. Nothing suggests that there are any other such parts, but this
    /// has not been proven, and this function would not terminate if it encountered one.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::beta_complex_big_exponent_float_gaussian_rational_prec_val_ref`]
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of `self` and `other`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the result cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = GaussianRational::from_str("3/2+i/3").unwrap();
    ///
    /// let (z, o_re, o_im) = x
    ///     .clone()
    ///     .beta_complex_big_exponent_float_gaussian_rational_prec_round_val_ref(
    ///         &y, 5, 20, Floor, Ceiling,
    ///     );
    /// assert_eq!(z.to_string(), "-0.0176+0.12416971i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x
    ///     .beta_complex_big_exponent_float_gaussian_rational_prec_round_val_ref(
    ///         &y, 20, 5, Nearest, Nearest,
    ///     );
    /// assert_eq!(z.to_string(), "-0.017270416+0.12i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn beta_complex_big_exponent_float_gaussian_rational_prec_round_val_ref(
        self,
        other: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        beta_complex_big_exponent_float_gaussian_rational_helper(
            self,
            other,
            (prec_re, prec_im),
            (rm_re, rm_im),
        )
    }

    /// Computes the beta function $\mathrm{B}(x,y)$ of a [`ComplexBigExponentFloat`] and a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), rounding each part
    /// of the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`. The first number is taken by reference and the second by value.
    /// Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded value are less than, equal to, or greater than those of the exact value. Whenever a
    /// part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p_r,p_i,m_r,m_i) = \mathrm{B}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\mathrm{B}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\mathrm{B}(x,y))$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\mathrm{B}(x,y))|\rfloor-p_r+1}$.
    /// - If $\Re(\mathrm{B}(x,y))$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\mathrm{B}(x,y))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\mathrm{B}(x,y))$, $p_i$, and $m_i$ in place
    ///   of $\Re(\mathrm{B}(x,y))$, $p_r$, and $m_r$.
    ///
    /// The beta function is
    /// $$
    /// \mathrm{B}(x,y) = \frac{\Gamma(x)\Gamma(y)}{\Gamma(x+y)},
    /// $$
    /// where $\Gamma$ is the gamma function. It is symmetric,
    /// $\mathrm{B}(\overline{x},\overline{y})=\overline{\mathrm{B}(x,y)}$, and if the real parts of
    /// $x$ and $y$ are positive, it is $\int_0^1 t^{x-1}(1-t)^{y-1}\,\mathrm{d}t$. Each part is
    /// rounded only once.
    ///
    /// Special cases:
    /// - $f(x,y)=\text{NaN}+\text{NaN}i$ if a part of $x$ is NaN or infinite, or if $x$ or $y$ is
    ///   zero or a negative integer
    /// - $f(x,y)=0$ if $x+y$ is zero or a negative integer and neither $x$ nor $y$ is an integer
    ///
    /// If $x$ and $y$ are real, the real part of the result is that of
    /// [`BigExponentFloat::beta_big_exponent_float_rational_prec_round`](crate::BigExponentFloat::beta_big_exponent_float_rational_prec_round),
    /// and the imaginary part is zero. But if one of them is infinite, both parts are NaN.
    ///
    /// Warning: if at least two of $|x|$, $|y|$, and $|x+y|$ are large, and the third one is not
    /// small, $\ln\mathrm{B}(x,y)$ is at least about as large as the least of them. So the working
    /// precision and the exponent of the result have at least as many bits as its exponent. This is
    /// also the case if $x+y$ is small but $x$ and $y$ have large imaginary parts.
    ///
    /// Computing a part of the result requires that, if $x$ and $y$ are not both real, the exact
    /// part is not a rounding boundary, that is, a number with at most one more bit than the
    /// precision. The parts that are zero or rational because $x$, $y$, $x+y$, or $x-\overline{y}$
    /// is an integer are recognized. Nothing suggests that there are any other such parts, but this
    /// has not been proven, and this function would not terminate if it encountered one.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::beta_complex_big_exponent_float_gaussian_rational_prec_ref_val`]
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of `self` and `other`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the result cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = GaussianRational::from_str("3/2+i/3").unwrap();
    ///
    /// let (z, o_re, o_im) = x
    ///     .beta_complex_big_exponent_float_gaussian_rational_prec_round_ref_val(
    ///         y.clone(),
    ///         5,
    ///         20,
    ///         Floor,
    ///         Ceiling,
    ///     );
    /// assert_eq!(z.to_string(), "-0.0176+0.12416971i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x
    ///     .beta_complex_big_exponent_float_gaussian_rational_prec_round_ref_val(
    ///         y, 20, 5, Nearest, Nearest,
    ///     );
    /// assert_eq!(z.to_string(), "-0.017270416+0.12i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn beta_complex_big_exponent_float_gaussian_rational_prec_round_ref_val(
        &self,
        other: GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        beta_complex_big_exponent_float_gaussian_rational_helper(
            self.clone(),
            &other,
            (prec_re, prec_im),
            (rm_re, rm_im),
        )
    }

    /// Computes the beta function $\mathrm{B}(x,y)$ of a [`ComplexBigExponentFloat`] and a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), rounding each part
    /// of the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`. Both numbers are taken by reference. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded value are less
    /// than, equal to, or greater than those of the exact value. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p_r,p_i,m_r,m_i) = \mathrm{B}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\mathrm{B}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\mathrm{B}(x,y))$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\mathrm{B}(x,y))|\rfloor-p_r+1}$.
    /// - If $\Re(\mathrm{B}(x,y))$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\mathrm{B}(x,y))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\mathrm{B}(x,y))$, $p_i$, and $m_i$ in place
    ///   of $\Re(\mathrm{B}(x,y))$, $p_r$, and $m_r$.
    ///
    /// The beta function is
    /// $$
    /// \mathrm{B}(x,y) = \frac{\Gamma(x)\Gamma(y)}{\Gamma(x+y)},
    /// $$
    /// where $\Gamma$ is the gamma function. It is symmetric,
    /// $\mathrm{B}(\overline{x},\overline{y})=\overline{\mathrm{B}(x,y)}$, and if the real parts of
    /// $x$ and $y$ are positive, it is $\int_0^1 t^{x-1}(1-t)^{y-1}\,\mathrm{d}t$. Each part is
    /// rounded only once.
    ///
    /// Special cases:
    /// - $f(x,y)=\text{NaN}+\text{NaN}i$ if a part of $x$ is NaN or infinite, or if $x$ or $y$ is
    ///   zero or a negative integer
    /// - $f(x,y)=0$ if $x+y$ is zero or a negative integer and neither $x$ nor $y$ is an integer
    ///
    /// If $x$ and $y$ are real, the real part of the result is that of
    /// [`BigExponentFloat::beta_big_exponent_float_rational_prec_round`](crate::BigExponentFloat::beta_big_exponent_float_rational_prec_round),
    /// and the imaginary part is zero. But if one of them is infinite, both parts are NaN.
    ///
    /// Warning: if at least two of $|x|$, $|y|$, and $|x+y|$ are large, and the third one is not
    /// small, $\ln\mathrm{B}(x,y)$ is at least about as large as the least of them. So the working
    /// precision and the exponent of the result have at least as many bits as its exponent. This is
    /// also the case if $x+y$ is small but $x$ and $y$ have large imaginary parts.
    ///
    /// Computing a part of the result requires that, if $x$ and $y$ are not both real, the exact
    /// part is not a rounding boundary, that is, a number with at most one more bit than the
    /// precision. The parts that are zero or rational because $x$, $y$, $x+y$, or $x-\overline{y}$
    /// is an integer are recognized. Nothing suggests that there are any other such parts, but this
    /// has not been proven, and this function would not terminate if it encountered one.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::beta_complex_big_exponent_float_gaussian_rational_prec_ref_ref`]
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of `self` and `other`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the result cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = GaussianRational::from_str("3/2+i/3").unwrap();
    ///
    /// let (z, o_re, o_im) = x
    ///     .beta_complex_big_exponent_float_gaussian_rational_prec_round_ref_ref(
    ///         &y, 5, 20, Floor, Ceiling,
    ///     );
    /// assert_eq!(z.to_string(), "-0.0176+0.12416971i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x
    ///     .beta_complex_big_exponent_float_gaussian_rational_prec_round_ref_ref(
    ///         &y, 20, 5, Nearest, Nearest,
    ///     );
    /// assert_eq!(z.to_string(), "-0.017270416+0.12i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn beta_complex_big_exponent_float_gaussian_rational_prec_round_ref_ref(
        &self,
        other: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        beta_complex_big_exponent_float_gaussian_rational_helper(
            self.clone(),
            other,
            (prec_re, prec_im),
            (rm_re, rm_im),
        )
    }

    /// Replaces a [`ComplexBigExponentFloat`] with the beta function $\mathrm{B}(x,y)$ of it and a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), rounding each part
    /// of the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`. The second number is taken by value. Two [`Ordering`]s are
    /// returned, indicating whether the real and imaginary parts of the rounded value are less
    /// than, equal to, or greater than those of the exact value. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \mathrm{B}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\mathrm{B}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\mathrm{B}(x,y))$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\mathrm{B}(x,y))|\rfloor-p_r+1}$.
    /// - If $\Re(\mathrm{B}(x,y))$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\mathrm{B}(x,y))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\mathrm{B}(x,y))$, $p_i$, and $m_i$ in place
    ///   of $\Re(\mathrm{B}(x,y))$, $p_r$, and $m_r$.
    ///
    /// See
    /// [`ComplexBigExponentFloat::beta_complex_big_exponent_float_gaussian_rational_prec_round`]
    /// for the special cases.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::beta_complex_big_exponent_float_gaussian_rational_prec_assign`]
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of `self` and `other`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the result cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = GaussianRational::from_str("3/2+i/3").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.beta_complex_big_exponent_float_gaussian_rational_prec_round_assign(
    ///     y.clone(),
    ///     5,
    ///     20,
    ///     Floor,
    ///     Ceiling,
    /// );
    /// assert_eq!(x.to_string(), "-0.0176+0.12416971i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.beta_complex_big_exponent_float_gaussian_rational_prec_round_assign(
    ///     y, 20, 5, Nearest, Nearest,
    /// );
    /// assert_eq!(x.to_string(), "-0.017270416+0.12i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn beta_complex_big_exponent_float_gaussian_rational_prec_round_assign(
        &mut self,
        other: GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let (z, o_re, o_im) = beta_complex_big_exponent_float_gaussian_rational_helper(
            self.clone(),
            &other,
            (prec_re, prec_im),
            (rm_re, rm_im),
        );
        *self = z;
        (o_re, o_im)
    }

    /// Replaces a [`ComplexBigExponentFloat`] with the beta function $\mathrm{B}(x,y)$ of it and a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), rounding each part
    /// of the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`. The second number is taken by reference. Two [`Ordering`]s are
    /// returned, indicating whether the real and imaginary parts of the rounded value are less
    /// than, equal to, or greater than those of the exact value. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \mathrm{B}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\mathrm{B}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\mathrm{B}(x,y))$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\mathrm{B}(x,y))|\rfloor-p_r+1}$.
    /// - If $\Re(\mathrm{B}(x,y))$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\mathrm{B}(x,y))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\mathrm{B}(x,y))$, $p_i$, and $m_i$ in place
    ///   of $\Re(\mathrm{B}(x,y))$, $p_r$, and $m_r$.
    ///
    /// See
    /// [`ComplexBigExponentFloat::beta_complex_big_exponent_float_gaussian_rational_prec_round`]
    /// for the special cases.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::beta_complex_big_exponent_float_gaussian_rational_prec_assign_ref`]
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of `self` and `other`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the result cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = GaussianRational::from_str("3/2+i/3").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x
    ///     .beta_complex_big_exponent_float_gaussian_rational_prec_round_assign_ref(
    ///         &y, 5, 20, Floor, Ceiling,
    ///     );
    /// assert_eq!(x.to_string(), "-0.0176+0.12416971i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x
    ///     .beta_complex_big_exponent_float_gaussian_rational_prec_round_assign_ref(
    ///         &y, 20, 5, Nearest, Nearest,
    ///     );
    /// assert_eq!(x.to_string(), "-0.017270416+0.12i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn beta_complex_big_exponent_float_gaussian_rational_prec_round_assign_ref(
        &mut self,
        other: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let (z, o_re, o_im) = beta_complex_big_exponent_float_gaussian_rational_helper(
            self.clone(),
            other,
            (prec_re, prec_im),
            (rm_re, rm_im),
        );
        *self = z;
        (o_re, o_im)
    }

    /// Computes the beta function $\mathrm{B}(x,y)$ of a [`ComplexBigExponentFloat`] and a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), rounding the real
    /// part of the result to the nearest value with `prec_re` bits, and the imaginary part to the
    /// nearest value with `prec_im` bits. Both numbers are taken by value. Two [`Ordering`]s are
    /// also returned, indicating whether the real and imaginary parts of the rounded value are less
    /// than, equal to, or greater than those of the exact value. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part of $\mathrm{B}(x,y)$ is equidistant from two values with the specified precision,
    /// the one with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a
    /// description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p_r,p_i) = \mathrm{B}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\mathrm{B}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\mathrm{B}(x,y))$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\mathrm{B}(x,y))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\mathrm{B}(x,y))$ and $p_i$ in place of
    ///   $\Re(\mathrm{B}(x,y))$ and $p_r$.
    ///
    /// See
    /// [`ComplexBigExponentFloat::beta_complex_big_exponent_float_gaussian_rational_prec_round`]
    /// for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::beta_complex_big_exponent_float_gaussian_rational_prec_round`]
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of `self` and `other`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = GaussianRational::from_str("3/2+i/3").unwrap();
    ///
    /// let (z, o_re, o_im) = x
    ///     .clone()
    ///     .beta_complex_big_exponent_float_gaussian_rational_prec(y.clone(), 5, 20);
    /// assert_eq!(z.to_string(), "-0.0176+0.1241696i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = x.beta_complex_big_exponent_float_gaussian_rational_prec(y, 20, 5);
    /// assert_eq!(z.to_string(), "-0.017270416+0.12i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn beta_complex_big_exponent_float_gaussian_rational_prec(
        self,
        other: GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        beta_complex_big_exponent_float_gaussian_rational_helper(
            self,
            &other,
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }

    /// Computes the beta function $\mathrm{B}(x,y)$ of a [`ComplexBigExponentFloat`] and a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), rounding the real
    /// part of the result to the nearest value with `prec_re` bits, and the imaginary part to the
    /// nearest value with `prec_im` bits. The first number is taken by value and the second by
    /// reference. Two [`Ordering`]s are also returned, indicating whether the real and imaginary
    /// parts of the rounded value are less than, equal to, or greater than those of the exact
    /// value. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part of $\mathrm{B}(x,y)$ is equidistant from two values with the specified precision,
    /// the one with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a
    /// description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p_r,p_i) = \mathrm{B}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\mathrm{B}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\mathrm{B}(x,y))$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\mathrm{B}(x,y))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\mathrm{B}(x,y))$ and $p_i$ in place of
    ///   $\Re(\mathrm{B}(x,y))$ and $p_r$.
    ///
    /// See
    /// [`ComplexBigExponentFloat::beta_complex_big_exponent_float_gaussian_rational_prec_round`]
    /// for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::beta_complex_big_exponent_float_gaussian_rational_prec_round_val_ref`]
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of `self` and `other`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = GaussianRational::from_str("3/2+i/3").unwrap();
    ///
    /// let (z, o_re, o_im) = x
    ///     .clone()
    ///     .beta_complex_big_exponent_float_gaussian_rational_prec_val_ref(&y, 5, 20);
    /// assert_eq!(z.to_string(), "-0.0176+0.1241696i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) =
    ///     x.beta_complex_big_exponent_float_gaussian_rational_prec_val_ref(&y, 20, 5);
    /// assert_eq!(z.to_string(), "-0.017270416+0.12i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn beta_complex_big_exponent_float_gaussian_rational_prec_val_ref(
        self,
        other: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        beta_complex_big_exponent_float_gaussian_rational_helper(
            self,
            other,
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }

    /// Computes the beta function $\mathrm{B}(x,y)$ of a [`ComplexBigExponentFloat`] and a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), rounding the real
    /// part of the result to the nearest value with `prec_re` bits, and the imaginary part to the
    /// nearest value with `prec_im` bits. The first number is taken by reference and the second by
    /// value. Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts
    /// of the rounded value are less than, equal to, or greater than those of the exact value.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part of $\mathrm{B}(x,y)$ is equidistant from two values with the specified precision,
    /// the one with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a
    /// description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p_r,p_i) = \mathrm{B}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\mathrm{B}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\mathrm{B}(x,y))$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\mathrm{B}(x,y))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\mathrm{B}(x,y))$ and $p_i$ in place of
    ///   $\Re(\mathrm{B}(x,y))$ and $p_r$.
    ///
    /// See
    /// [`ComplexBigExponentFloat::beta_complex_big_exponent_float_gaussian_rational_prec_round`]
    /// for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::beta_complex_big_exponent_float_gaussian_rational_prec_round_ref_val`]
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of `self` and `other`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = GaussianRational::from_str("3/2+i/3").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     x.beta_complex_big_exponent_float_gaussian_rational_prec_ref_val(y.clone(), 5, 20);
    /// assert_eq!(z.to_string(), "-0.0176+0.1241696i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) =
    ///     x.beta_complex_big_exponent_float_gaussian_rational_prec_ref_val(y, 20, 5);
    /// assert_eq!(z.to_string(), "-0.017270416+0.12i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn beta_complex_big_exponent_float_gaussian_rational_prec_ref_val(
        &self,
        other: GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        beta_complex_big_exponent_float_gaussian_rational_helper(
            self.clone(),
            &other,
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }

    /// Computes the beta function $\mathrm{B}(x,y)$ of a [`ComplexBigExponentFloat`] and a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), rounding the real
    /// part of the result to the nearest value with `prec_re` bits, and the imaginary part to the
    /// nearest value with `prec_im` bits. Both numbers are taken by reference. Two [`Ordering`]s
    /// are also returned, indicating whether the real and imaginary parts of the rounded value are
    /// less than, equal to, or greater than those of the exact value. Whenever a part of the result
    /// is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part of $\mathrm{B}(x,y)$ is equidistant from two values with the specified precision,
    /// the one with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a
    /// description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p_r,p_i) = \mathrm{B}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\mathrm{B}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\mathrm{B}(x,y))$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\mathrm{B}(x,y))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\mathrm{B}(x,y))$ and $p_i$ in place of
    ///   $\Re(\mathrm{B}(x,y))$ and $p_r$.
    ///
    /// See
    /// [`ComplexBigExponentFloat::beta_complex_big_exponent_float_gaussian_rational_prec_round`]
    /// for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::beta_complex_big_exponent_float_gaussian_rational_prec_round_ref_ref`]
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of `self` and `other`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = GaussianRational::from_str("3/2+i/3").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     x.beta_complex_big_exponent_float_gaussian_rational_prec_ref_ref(&y, 5, 20);
    /// assert_eq!(z.to_string(), "-0.0176+0.1241696i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) =
    ///     x.beta_complex_big_exponent_float_gaussian_rational_prec_ref_ref(&y, 20, 5);
    /// assert_eq!(z.to_string(), "-0.017270416+0.12i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn beta_complex_big_exponent_float_gaussian_rational_prec_ref_ref(
        &self,
        other: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        beta_complex_big_exponent_float_gaussian_rational_helper(
            self.clone(),
            other,
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }

    /// Replaces a [`ComplexBigExponentFloat`] with the beta function $\mathrm{B}(x,y)$ of it and a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), rounding the real
    /// part of the result to the nearest value with `prec_re` bits, and the imaginary part to the
    /// nearest value with `prec_im` bits. The second number is taken by value. Two [`Ordering`]s
    /// are returned, indicating whether the real and imaginary parts of the rounded value are less
    /// than, equal to, or greater than those of the exact value. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part of $\mathrm{B}(x,y)$ is equidistant from two values with the specified precision,
    /// the one with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a
    /// description of the `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets \mathrm{B}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\mathrm{B}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\mathrm{B}(x,y))$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\mathrm{B}(x,y))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\mathrm{B}(x,y))$ and $p_i$ in place of
    ///   $\Re(\mathrm{B}(x,y))$ and $p_r$.
    ///
    /// See
    /// [`ComplexBigExponentFloat::beta_complex_big_exponent_float_gaussian_rational_prec_round`]
    /// for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::beta_complex_big_exponent_float_gaussian_rational_prec_round_assign`]
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of `self` and `other`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = GaussianRational::from_str("3/2+i/3").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) =
    ///     x.beta_complex_big_exponent_float_gaussian_rational_prec_assign(y.clone(), 5, 20);
    /// assert_eq!(x.to_string(), "-0.0176+0.1241696i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) =
    ///     x.beta_complex_big_exponent_float_gaussian_rational_prec_assign(y, 20, 5);
    /// assert_eq!(x.to_string(), "-0.017270416+0.12i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn beta_complex_big_exponent_float_gaussian_rational_prec_assign(
        &mut self,
        other: GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        let (z, o_re, o_im) = beta_complex_big_exponent_float_gaussian_rational_helper(
            self.clone(),
            &other,
            (prec_re, prec_im),
            (Nearest, Nearest),
        );
        *self = z;
        (o_re, o_im)
    }

    /// Replaces a [`ComplexBigExponentFloat`] with the beta function $\mathrm{B}(x,y)$ of it and a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), rounding the real
    /// part of the result to the nearest value with `prec_re` bits, and the imaginary part to the
    /// nearest value with `prec_im` bits. The second number is taken by reference. Two
    /// [`Ordering`]s are returned, indicating whether the real and imaginary parts of the rounded
    /// value are less than, equal to, or greater than those of the exact value. Whenever a part of
    /// the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part of $\mathrm{B}(x,y)$ is equidistant from two values with the specified precision,
    /// the one with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a
    /// description of the `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets \mathrm{B}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\mathrm{B}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\mathrm{B}(x,y))$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\mathrm{B}(x,y))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\mathrm{B}(x,y))$ and $p_i$ in place of
    ///   $\Re(\mathrm{B}(x,y))$ and $p_r$.
    ///
    /// See
    /// [`ComplexBigExponentFloat::beta_complex_big_exponent_float_gaussian_rational_prec_round`]
    /// for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::beta_complex_big_exponent_float_gaussian_rational_prec_round_assign_ref`]
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of `self` and `other`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = GaussianRational::from_str("3/2+i/3").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) =
    ///     x.beta_complex_big_exponent_float_gaussian_rational_prec_assign_ref(&y, 5, 20);
    /// assert_eq!(x.to_string(), "-0.0176+0.1241696i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) =
    ///     x.beta_complex_big_exponent_float_gaussian_rational_prec_assign_ref(&y, 20, 5);
    /// assert_eq!(x.to_string(), "-0.017270416+0.12i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn beta_complex_big_exponent_float_gaussian_rational_prec_assign_ref(
        &mut self,
        other: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        let (z, o_re, o_im) = beta_complex_big_exponent_float_gaussian_rational_helper(
            self.clone(),
            other,
            (prec_re, prec_im),
            (Nearest, Nearest),
        );
        *self = z;
        (o_re, o_im)
    }
}
