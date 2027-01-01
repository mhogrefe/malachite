// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::gamma::ln_beta_parts::unrounded_ln_beta;
use core::cmp::Ordering;
use malachite_base::rounding_modes::RoundingMode::{self, *};

// This is equivalent to `lnBetaPrecRound` from `AzComplexBigExpFloat/LnBeta.lean`, Azurite, except
// that it has no fuel.
fn ln_beta_helper(
    x: ComplexBigExponentFloat,
    y: ComplexBigExponentFloat,
    (prec_re, prec_im): (u64, u64),
    (rm_re, rm_im): (RoundingMode, RoundingMode),
) -> (ComplexBigExponentFloat, Ordering, Ordering) {
    assert_ne!(prec_re, 0);
    assert_ne!(prec_im, 0);
    let [real, imaginary] = unrounded_ln_beta(x, y, [prec_re, prec_im], false);
    ComplexBigExponentFloat { real, imaginary }.round_to_prec_round(prec_re, prec_im, rm_re, rm_im)
}

impl ComplexBigExponentFloat {
    /// Computes $\ln\mathrm{B}(x,y)$, the logarithm of the beta function of two
    /// [`ComplexBigExponentFloat`]s, rounding each part of the result: the real part to `prec_re`
    /// bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. Both numbers are
    /// taken by value. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded value are less than, equal to, or greater than those of the
    /// exact value. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p_r,p_i,m_r,m_i) = \ln\mathrm{B}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\ln\mathrm{B}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\ln\mathrm{B}(x,y))$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\ln\mathrm{B}(x,y))|\rfloor-p_r+1}$.
    /// - If $\Re(\ln\mathrm{B}(x,y))$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\ln\mathrm{B}(x,y))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\ln\mathrm{B}(x,y))$, $p_i$, and $m_i$ in
    ///   place of $\Re(\ln\mathrm{B}(x,y))$, $p_r$, and $m_r$.
    ///
    /// The logarithm is
    /// $$
    /// \ln\mathrm{B}(x,y) = \ln\Gamma(x)+\ln\Gamma(y)-\ln\Gamma(x+y),
    /// $$
    /// where $\Gamma$ is the gamma function and $\ln\Gamma$ is the branch of its logarithm from
    /// [`ComplexBigExponentFloat::ln_gamma_prec_round`]. So this isn't always the principal
    /// logarithm of $\mathrm{B}(x,y)$: the imaginary part may be any real number. The real part is
    /// $\ln|\mathrm{B}(x,y)|$, which [`ComplexBigExponentFloat::ln_abs_beta_prec_round`] computes.
    /// The function is symmetric. Each part is rounded only once.
    ///
    /// Special cases:
    /// - $f(x,y)=\text{NaN}+\text{NaN}i$ if a part of $x$ or $y$ is NaN or infinite, or if $x$ or
    ///   $y$ is zero or a negative integer
    /// - $f(x,y)=-\infty+\text{NaN}i$ if $x+y$ is zero or a negative integer and neither $x$ nor
    ///   $y$ is an integer
    ///
    /// If $x$ and $y$ are real, the real part of the result is that of
    /// [`BigExponentFloat::ln_abs_beta_prec_round`](crate::BigExponentFloat::ln_abs_beta_prec_round),
    /// and the imaginary part is a multiple of $\pi$. The logarithms of the gamma function are
    /// limits from above, so that a negative number $t$ contributes $\pi\lfloor t\rfloor$ if it is
    /// $x$ or $y$, and $-\pi\lfloor t\rfloor$ if it is $x+y$. But if one of them is infinite, both
    /// parts are NaN.
    ///
    /// Computing a part of the result requires that, if $x$ and $y$ are not both real, the exact
    /// part is not a rounding boundary, that is, a number with at most one more bit than the
    /// precision. The parts that are zero because $x$, $y$, or $x-\overline{y}$ is an integer are
    /// recognized. Nothing suggests that there are any other such parts, but this has not been
    /// proven, and this function would not terminate if it encountered one.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::ln_beta_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self` and `other`.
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
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x
    ///     .clone()
    ///     .ln_beta_prec_round(y.clone(), 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-2.38+1.5639400i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.ln_beta_prec_round(y, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-2.312096+1.56i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn ln_beta_prec_round(
        self,
        other: Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        ln_beta_helper(self, other, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes $\ln\mathrm{B}(x,y)$, the logarithm of the beta function of two
    /// [`ComplexBigExponentFloat`]s, rounding each part of the result: the real part to `prec_re`
    /// bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. The first number
    /// is taken by value and the second by reference. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the rounded value are less than, equal
    /// to, or greater than those of the exact value. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p_r,p_i,m_r,m_i) = \ln\mathrm{B}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\ln\mathrm{B}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\ln\mathrm{B}(x,y))$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\ln\mathrm{B}(x,y))|\rfloor-p_r+1}$.
    /// - If $\Re(\ln\mathrm{B}(x,y))$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\ln\mathrm{B}(x,y))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\ln\mathrm{B}(x,y))$, $p_i$, and $m_i$ in
    ///   place of $\Re(\ln\mathrm{B}(x,y))$, $p_r$, and $m_r$.
    ///
    /// The logarithm is
    /// $$
    /// \ln\mathrm{B}(x,y) = \ln\Gamma(x)+\ln\Gamma(y)-\ln\Gamma(x+y),
    /// $$
    /// where $\Gamma$ is the gamma function and $\ln\Gamma$ is the branch of its logarithm from
    /// [`ComplexBigExponentFloat::ln_gamma_prec_round`]. So this isn't always the principal
    /// logarithm of $\mathrm{B}(x,y)$: the imaginary part may be any real number. The real part is
    /// $\ln|\mathrm{B}(x,y)|$, which [`ComplexBigExponentFloat::ln_abs_beta_prec_round`] computes.
    /// The function is symmetric. Each part is rounded only once.
    ///
    /// Special cases:
    /// - $f(x,y)=\text{NaN}+\text{NaN}i$ if a part of $x$ or $y$ is NaN or infinite, or if $x$ or
    ///   $y$ is zero or a negative integer
    /// - $f(x,y)=-\infty+\text{NaN}i$ if $x+y$ is zero or a negative integer and neither $x$ nor
    ///   $y$ is an integer
    ///
    /// If $x$ and $y$ are real, the real part of the result is that of
    /// [`BigExponentFloat::ln_abs_beta_prec_round`](crate::BigExponentFloat::ln_abs_beta_prec_round),
    /// and the imaginary part is a multiple of $\pi$. The logarithms of the gamma function are
    /// limits from above, so that a negative number $t$ contributes $\pi\lfloor t\rfloor$ if it is
    /// $x$ or $y$, and $-\pi\lfloor t\rfloor$ if it is $x+y$. But if one of them is infinite, both
    /// parts are NaN.
    ///
    /// Computing a part of the result requires that, if $x$ and $y$ are not both real, the exact
    /// part is not a rounding boundary, that is, a number with at most one more bit than the
    /// precision. The parts that are zero because $x$, $y$, or $x-\overline{y}$ is an integer are
    /// recognized. Nothing suggests that there are any other such parts, but this has not been
    /// proven, and this function would not terminate if it encountered one.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::ln_beta_prec_val_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self` and `other`.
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
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x
    ///     .clone()
    ///     .ln_beta_prec_round_val_ref(&y, 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-2.38+1.5639400i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.ln_beta_prec_round_val_ref(&y, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-2.312096+1.56i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn ln_beta_prec_round_val_ref(
        self,
        other: &Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        ln_beta_helper(self, other.clone(), (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes $\ln\mathrm{B}(x,y)$, the logarithm of the beta function of two
    /// [`ComplexBigExponentFloat`]s, rounding each part of the result: the real part to `prec_re`
    /// bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. The first number
    /// is taken by reference and the second by value. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the rounded value are less than, equal
    /// to, or greater than those of the exact value. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p_r,p_i,m_r,m_i) = \ln\mathrm{B}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\ln\mathrm{B}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\ln\mathrm{B}(x,y))$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\ln\mathrm{B}(x,y))|\rfloor-p_r+1}$.
    /// - If $\Re(\ln\mathrm{B}(x,y))$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\ln\mathrm{B}(x,y))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\ln\mathrm{B}(x,y))$, $p_i$, and $m_i$ in
    ///   place of $\Re(\ln\mathrm{B}(x,y))$, $p_r$, and $m_r$.
    ///
    /// The logarithm is
    /// $$
    /// \ln\mathrm{B}(x,y) = \ln\Gamma(x)+\ln\Gamma(y)-\ln\Gamma(x+y),
    /// $$
    /// where $\Gamma$ is the gamma function and $\ln\Gamma$ is the branch of its logarithm from
    /// [`ComplexBigExponentFloat::ln_gamma_prec_round`]. So this isn't always the principal
    /// logarithm of $\mathrm{B}(x,y)$: the imaginary part may be any real number. The real part is
    /// $\ln|\mathrm{B}(x,y)|$, which [`ComplexBigExponentFloat::ln_abs_beta_prec_round`] computes.
    /// The function is symmetric. Each part is rounded only once.
    ///
    /// Special cases:
    /// - $f(x,y)=\text{NaN}+\text{NaN}i$ if a part of $x$ or $y$ is NaN or infinite, or if $x$ or
    ///   $y$ is zero or a negative integer
    /// - $f(x,y)=-\infty+\text{NaN}i$ if $x+y$ is zero or a negative integer and neither $x$ nor
    ///   $y$ is an integer
    ///
    /// If $x$ and $y$ are real, the real part of the result is that of
    /// [`BigExponentFloat::ln_abs_beta_prec_round`](crate::BigExponentFloat::ln_abs_beta_prec_round),
    /// and the imaginary part is a multiple of $\pi$. The logarithms of the gamma function are
    /// limits from above, so that a negative number $t$ contributes $\pi\lfloor t\rfloor$ if it is
    /// $x$ or $y$, and $-\pi\lfloor t\rfloor$ if it is $x+y$. But if one of them is infinite, both
    /// parts are NaN.
    ///
    /// Computing a part of the result requires that, if $x$ and $y$ are not both real, the exact
    /// part is not a rounding boundary, that is, a number with at most one more bit than the
    /// precision. The parts that are zero because $x$, $y$, or $x-\overline{y}$ is an integer are
    /// recognized. Nothing suggests that there are any other such parts, but this has not been
    /// proven, and this function would not terminate if it encountered one.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::ln_beta_prec_ref_val`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self` and `other`.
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
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.ln_beta_prec_round_ref_val(y.clone(), 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-2.38+1.5639400i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.ln_beta_prec_round_ref_val(y, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-2.312096+1.56i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn ln_beta_prec_round_ref_val(
        &self,
        other: Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        ln_beta_helper(self.clone(), other, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes $\ln\mathrm{B}(x,y)$, the logarithm of the beta function of two
    /// [`ComplexBigExponentFloat`]s, rounding each part of the result: the real part to `prec_re`
    /// bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. Both numbers are
    /// taken by reference. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded value are less than, equal to, or greater than those of the
    /// exact value. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p_r,p_i,m_r,m_i) = \ln\mathrm{B}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\ln\mathrm{B}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\ln\mathrm{B}(x,y))$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\ln\mathrm{B}(x,y))|\rfloor-p_r+1}$.
    /// - If $\Re(\ln\mathrm{B}(x,y))$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\ln\mathrm{B}(x,y))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\ln\mathrm{B}(x,y))$, $p_i$, and $m_i$ in
    ///   place of $\Re(\ln\mathrm{B}(x,y))$, $p_r$, and $m_r$.
    ///
    /// The logarithm is
    /// $$
    /// \ln\mathrm{B}(x,y) = \ln\Gamma(x)+\ln\Gamma(y)-\ln\Gamma(x+y),
    /// $$
    /// where $\Gamma$ is the gamma function and $\ln\Gamma$ is the branch of its logarithm from
    /// [`ComplexBigExponentFloat::ln_gamma_prec_round`]. So this isn't always the principal
    /// logarithm of $\mathrm{B}(x,y)$: the imaginary part may be any real number. The real part is
    /// $\ln|\mathrm{B}(x,y)|$, which [`ComplexBigExponentFloat::ln_abs_beta_prec_round`] computes.
    /// The function is symmetric. Each part is rounded only once.
    ///
    /// Special cases:
    /// - $f(x,y)=\text{NaN}+\text{NaN}i$ if a part of $x$ or $y$ is NaN or infinite, or if $x$ or
    ///   $y$ is zero or a negative integer
    /// - $f(x,y)=-\infty+\text{NaN}i$ if $x+y$ is zero or a negative integer and neither $x$ nor
    ///   $y$ is an integer
    ///
    /// If $x$ and $y$ are real, the real part of the result is that of
    /// [`BigExponentFloat::ln_abs_beta_prec_round`](crate::BigExponentFloat::ln_abs_beta_prec_round),
    /// and the imaginary part is a multiple of $\pi$. The logarithms of the gamma function are
    /// limits from above, so that a negative number $t$ contributes $\pi\lfloor t\rfloor$ if it is
    /// $x$ or $y$, and $-\pi\lfloor t\rfloor$ if it is $x+y$. But if one of them is infinite, both
    /// parts are NaN.
    ///
    /// Computing a part of the result requires that, if $x$ and $y$ are not both real, the exact
    /// part is not a rounding boundary, that is, a number with at most one more bit than the
    /// precision. The parts that are zero because $x$, $y$, or $x-\overline{y}$ is an integer are
    /// recognized. Nothing suggests that there are any other such parts, but this has not been
    /// proven, and this function would not terminate if it encountered one.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::ln_beta_prec_ref_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self` and `other`.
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
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.ln_beta_prec_round_ref_ref(&y, 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-2.38+1.5639400i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.ln_beta_prec_round_ref_ref(&y, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-2.312096+1.56i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn ln_beta_prec_round_ref_ref(
        &self,
        other: &Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        ln_beta_helper(
            self.clone(),
            other.clone(),
            (prec_re, prec_im),
            (rm_re, rm_im),
        )
    }

    /// Replaces a [`ComplexBigExponentFloat`] with the beta function $\ln\mathrm{B}(x,y)$ of it and
    /// another [`ComplexBigExponentFloat`], rounding each part of the result: the real part to
    /// `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. The
    /// second number is taken by value. Two [`Ordering`]s are returned, indicating whether the real
    /// and imaginary parts of the rounded value are less than, equal to, or greater than those of
    /// the exact value. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \ln\mathrm{B}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\ln\mathrm{B}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\ln\mathrm{B}(x,y))$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\ln\mathrm{B}(x,y))|\rfloor-p_r+1}$.
    /// - If $\Re(\ln\mathrm{B}(x,y))$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\ln\mathrm{B}(x,y))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\ln\mathrm{B}(x,y))$, $p_i$, and $m_i$ in
    ///   place of $\Re(\ln\mathrm{B}(x,y))$, $p_r$, and $m_r$.
    ///
    /// See [`ComplexBigExponentFloat::ln_beta_prec_round`] for the special cases.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::ln_beta_prec_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self` and `other`.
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
    /// use std::cmp::Ordering::*;
    ///
    /// let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.ln_beta_prec_round_assign(y.clone(), 5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "-2.38+1.5639400i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.ln_beta_prec_round_assign(y, 20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "-2.312096+1.56i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn ln_beta_prec_round_assign(
        &mut self,
        other: Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let (z, o_re, o_im) =
            ln_beta_helper(self.clone(), other, (prec_re, prec_im), (rm_re, rm_im));
        *self = z;
        (o_re, o_im)
    }

    /// Replaces a [`ComplexBigExponentFloat`] with the beta function $\ln\mathrm{B}(x,y)$ of it and
    /// another [`ComplexBigExponentFloat`], rounding each part of the result: the real part to
    /// `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. The
    /// second number is taken by reference. Two [`Ordering`]s are returned, indicating whether the
    /// real and imaginary parts of the rounded value are less than, equal to, or greater than those
    /// of the exact value. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \ln\mathrm{B}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\ln\mathrm{B}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\ln\mathrm{B}(x,y))$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\ln\mathrm{B}(x,y))|\rfloor-p_r+1}$.
    /// - If $\Re(\ln\mathrm{B}(x,y))$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\ln\mathrm{B}(x,y))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\ln\mathrm{B}(x,y))$, $p_i$, and $m_i$ in
    ///   place of $\Re(\ln\mathrm{B}(x,y))$, $p_r$, and $m_r$.
    ///
    /// See [`ComplexBigExponentFloat::ln_beta_prec_round`] for the special cases.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::ln_beta_prec_assign_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self` and `other`.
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
    /// use std::cmp::Ordering::*;
    ///
    /// let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.ln_beta_prec_round_assign_ref(&y, 5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "-2.38+1.5639400i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.ln_beta_prec_round_assign_ref(&y, 20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "-2.312096+1.56i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn ln_beta_prec_round_assign_ref(
        &mut self,
        other: &Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let (z, o_re, o_im) = ln_beta_helper(
            self.clone(),
            other.clone(),
            (prec_re, prec_im),
            (rm_re, rm_im),
        );
        *self = z;
        (o_re, o_im)
    }

    /// Computes $\ln\mathrm{B}(x,y)$, the logarithm of the beta function of two
    /// [`ComplexBigExponentFloat`]s, rounding the real part of the result to the nearest value with
    /// `prec_re` bits, and the imaginary part to the nearest value with `prec_im` bits. Both
    /// numbers are taken by value. Two [`Ordering`]s are also returned, indicating whether the real
    /// and imaginary parts of the rounded value are less than, equal to, or greater than those of
    /// the exact value. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part of $\mathrm{B}(x,y)$ is equidistant from two values with the specified precision,
    /// the one with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a
    /// description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p_r,p_i) = \ln\mathrm{B}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\ln\mathrm{B}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\ln\mathrm{B}(x,y))$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\ln\mathrm{B}(x,y))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\ln\mathrm{B}(x,y))$ and $p_i$ in place of
    ///   $\Re(\ln\mathrm{B}(x,y))$ and $p_r$.
    ///
    /// See [`ComplexBigExponentFloat::ln_beta_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::ln_beta_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self` and `other`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().ln_beta_prec(y.clone(), 5, 20);
    /// assert_eq!(z.to_string(), "-2.25+1.5639400i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.ln_beta_prec(y, 20, 5);
    /// assert_eq!(z.to_string(), "-2.312096+1.56i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn ln_beta_prec(
        self,
        other: Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        ln_beta_helper(self, other, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes $\ln\mathrm{B}(x,y)$, the logarithm of the beta function of two
    /// [`ComplexBigExponentFloat`]s, rounding the real part of the result to the nearest value with
    /// `prec_re` bits, and the imaginary part to the nearest value with `prec_im` bits. The first
    /// number is taken by value and the second by reference. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the rounded value are less than, equal
    /// to, or greater than those of the exact value. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// If a part of $\mathrm{B}(x,y)$ is equidistant from two values with the specified precision,
    /// the one with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a
    /// description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p_r,p_i) = \ln\mathrm{B}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\ln\mathrm{B}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\ln\mathrm{B}(x,y))$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\ln\mathrm{B}(x,y))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\ln\mathrm{B}(x,y))$ and $p_i$ in place of
    ///   $\Re(\ln\mathrm{B}(x,y))$ and $p_r$.
    ///
    /// See [`ComplexBigExponentFloat::ln_beta_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::ln_beta_prec_round_val_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self` and `other`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().ln_beta_prec_val_ref(&y, 5, 20);
    /// assert_eq!(z.to_string(), "-2.25+1.5639400i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.ln_beta_prec_val_ref(&y, 20, 5);
    /// assert_eq!(z.to_string(), "-2.312096+1.56i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn ln_beta_prec_val_ref(
        self,
        other: &Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        ln_beta_helper(self, other.clone(), (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes $\ln\mathrm{B}(x,y)$, the logarithm of the beta function of two
    /// [`ComplexBigExponentFloat`]s, rounding the real part of the result to the nearest value with
    /// `prec_re` bits, and the imaginary part to the nearest value with `prec_im` bits. The first
    /// number is taken by reference and the second by value. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the rounded value are less than, equal
    /// to, or greater than those of the exact value. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// If a part of $\mathrm{B}(x,y)$ is equidistant from two values with the specified precision,
    /// the one with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a
    /// description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p_r,p_i) = \ln\mathrm{B}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\ln\mathrm{B}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\ln\mathrm{B}(x,y))$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\ln\mathrm{B}(x,y))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\ln\mathrm{B}(x,y))$ and $p_i$ in place of
    ///   $\Re(\ln\mathrm{B}(x,y))$ and $p_r$.
    ///
    /// See [`ComplexBigExponentFloat::ln_beta_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::ln_beta_prec_round_ref_val`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self` and `other`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.ln_beta_prec_ref_val(y.clone(), 5, 20);
    /// assert_eq!(z.to_string(), "-2.25+1.5639400i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.ln_beta_prec_ref_val(y, 20, 5);
    /// assert_eq!(z.to_string(), "-2.312096+1.56i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn ln_beta_prec_ref_val(
        &self,
        other: Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        ln_beta_helper(self.clone(), other, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes $\ln\mathrm{B}(x,y)$, the logarithm of the beta function of two
    /// [`ComplexBigExponentFloat`]s, rounding the real part of the result to the nearest value with
    /// `prec_re` bits, and the imaginary part to the nearest value with `prec_im` bits. Both
    /// numbers are taken by reference. Two [`Ordering`]s are also returned, indicating whether the
    /// real and imaginary parts of the rounded value are less than, equal to, or greater than those
    /// of the exact value. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part of $\mathrm{B}(x,y)$ is equidistant from two values with the specified precision,
    /// the one with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a
    /// description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p_r,p_i) = \ln\mathrm{B}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\ln\mathrm{B}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\ln\mathrm{B}(x,y))$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\ln\mathrm{B}(x,y))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\ln\mathrm{B}(x,y))$ and $p_i$ in place of
    ///   $\Re(\ln\mathrm{B}(x,y))$ and $p_r$.
    ///
    /// See [`ComplexBigExponentFloat::ln_beta_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::ln_beta_prec_round_ref_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self` and `other`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.ln_beta_prec_ref_ref(&y, 5, 20);
    /// assert_eq!(z.to_string(), "-2.25+1.5639400i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.ln_beta_prec_ref_ref(&y, 20, 5);
    /// assert_eq!(z.to_string(), "-2.312096+1.56i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn ln_beta_prec_ref_ref(
        &self,
        other: &Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        ln_beta_helper(
            self.clone(),
            other.clone(),
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }

    /// Replaces a [`ComplexBigExponentFloat`] with the beta function $\ln\mathrm{B}(x,y)$ of it and
    /// another [`ComplexBigExponentFloat`], rounding the real part of the result to the nearest
    /// value with `prec_re` bits, and the imaginary part to the nearest value with `prec_im` bits.
    /// The second number is taken by value. Two [`Ordering`]s are returned, indicating whether the
    /// real and imaginary parts of the rounded value are less than, equal to, or greater than those
    /// of the exact value. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part of $\mathrm{B}(x,y)$ is equidistant from two values with the specified precision,
    /// the one with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a
    /// description of the `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets \ln\mathrm{B}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\ln\mathrm{B}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\ln\mathrm{B}(x,y))$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\ln\mathrm{B}(x,y))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\ln\mathrm{B}(x,y))$ and $p_i$ in place of
    ///   $\Re(\ln\mathrm{B}(x,y))$ and $p_r$.
    ///
    /// See [`ComplexBigExponentFloat::ln_beta_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::ln_beta_prec_round_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self` and `other`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.ln_beta_prec_assign(y.clone(), 5, 20);
    /// assert_eq!(x.to_string(), "-2.25+1.5639400i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.ln_beta_prec_assign(y, 20, 5);
    /// assert_eq!(x.to_string(), "-2.312096+1.56i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn ln_beta_prec_assign(
        &mut self,
        other: Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        let (z, o_re, o_im) =
            ln_beta_helper(self.clone(), other, (prec_re, prec_im), (Nearest, Nearest));
        *self = z;
        (o_re, o_im)
    }

    /// Replaces a [`ComplexBigExponentFloat`] with the beta function $\ln\mathrm{B}(x,y)$ of it and
    /// another [`ComplexBigExponentFloat`], rounding the real part of the result to the nearest
    /// value with `prec_re` bits, and the imaginary part to the nearest value with `prec_im` bits.
    /// The second number is taken by reference. Two [`Ordering`]s are returned, indicating whether
    /// the real and imaginary parts of the rounded value are less than, equal to, or greater than
    /// those of the exact value. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part of $\mathrm{B}(x,y)$ is equidistant from two values with the specified precision,
    /// the one with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a
    /// description of the `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets \ln\mathrm{B}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\ln\mathrm{B}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\ln\mathrm{B}(x,y))$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\ln\mathrm{B}(x,y))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\ln\mathrm{B}(x,y))$ and $p_i$ in place of
    ///   $\Re(\ln\mathrm{B}(x,y))$ and $p_r$.
    ///
    /// See [`ComplexBigExponentFloat::ln_beta_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::ln_beta_prec_round_assign_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self` and `other`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.ln_beta_prec_assign_ref(&y, 5, 20);
    /// assert_eq!(x.to_string(), "-2.25+1.5639400i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.ln_beta_prec_assign_ref(&y, 20, 5);
    /// assert_eq!(x.to_string(), "-2.312096+1.56i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn ln_beta_prec_assign_ref(
        &mut self,
        other: &Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        let (z, o_re, o_im) = ln_beta_helper(
            self.clone(),
            other.clone(),
            (prec_re, prec_im),
            (Nearest, Nearest),
        );
        *self = z;
        (o_re, o_im)
    }
}
