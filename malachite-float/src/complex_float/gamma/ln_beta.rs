// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::gamma::ln_beta_parts::unrounded_ln_beta;
use crate::complex_big_exponent_float::rounding::round_with_signed_zeros;
use crate::complex_float::arithmetic::pow_integer::signed_zero;
use crate::complex_float::arithmetic::square::square_prec_of;
use crate::{ComplexFloat, Float};
use core::cmp::{Ordering, max};
use malachite_base::num::basic::traits::Zero;
use malachite_base::num::gamma::traits::{LnBeta, LnBetaAssign};
use malachite_base::rounding_modes::RoundingMode::{self, *};

// This is equivalent to `lnBetaPrecRound` from `AzComplexFloat/LnBeta.lean`, Azurite, except that
// it has no fuel.
fn ln_beta_helper(
    x: &ComplexFloat,
    y: &ComplexFloat,
    (prec_re, prec_im): (u64, u64),
    rms: (RoundingMode, RoundingMode),
) -> (ComplexFloat, Ordering, Ordering) {
    assert_ne!(prec_re, 0);
    assert_ne!(prec_im, 0);
    let [real, imaginary] = unrounded_ln_beta(
        ComplexBigExponentFloat::from(x),
        ComplexBigExponentFloat::from(y),
        [prec_re, prec_im],
        false,
    );
    let zeros = ComplexFloat {
        real: Float::ZERO,
        imaginary: signed_zero(x.imaginary.is_sign_negative() && y.imaginary.is_sign_negative()),
    };
    round_with_signed_zeros(
        ComplexBigExponentFloat { real, imaginary },
        zeros,
        (prec_re, prec_im),
        rms,
    )
}

impl ComplexFloat {
    /// Computes $\ln\mathrm{B}(x,y)$, the logarithm of the beta function of two [`ComplexFloat`]s,
    /// rounding each part of the result: the real part to `prec_re` bits with `rm_re`, and the
    /// imaginary part to `prec_im` bits with `rm_im`. Both numbers are taken by value. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded value are less than, equal to, or greater than those of the exact value. Whenever a
    /// part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// [`ComplexFloat::ln_gamma_prec_round`]. So this isn't always the principal logarithm of
    /// $\mathrm{B}(x,y)$: the imaginary part may be any real number. The real part is
    /// $\ln|\mathrm{B}(x,y)|$, which [`ComplexFloat::ln_abs_beta_prec_round`] computes. The
    /// function is symmetric. Each part is rounded only once.
    ///
    /// Special cases:
    /// - $f(x,y)=\text{NaN}+\text{NaN}i$ if a part of $x$ or $y$ is NaN or infinite, or if $x$ or
    ///   $y$ is zero or a negative integer
    /// - $f(x,y)=-\infty+\text{NaN}i$ if $x+y$ is zero or a negative integer and neither $x$ nor
    ///   $y$ is an integer
    ///
    /// If $x$ and $y$ are real, the real part of the result is that of
    /// [`Float::ln_abs_beta_prec_round`](crate::Float::ln_abs_beta_prec_round), and the imaginary
    /// part is a multiple of $\pi$. The logarithms of the gamma function are limits from above, so
    /// that a negative number $t$ contributes $\pi\lfloor t\rfloor$ if it is $x$ or $y$, and
    /// $-\pi\lfloor t\rfloor$ if it is $x+y$. But if one of them is infinite, both parts are NaN.
    ///
    /// If the real part of the result is an exact zero, it is $0.0$. If the imaginary part is an
    /// exact zero, it is $-0.0$ if the imaginary parts of $x$ and $y$ are both negative or $-0.0$,
    /// and $0.0$ otherwise.
    ///
    /// Each part may overflow or underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// Computing a part of the result requires that, if $x$ and $y$ are not both real, the exact
    /// part is not a rounding boundary, that is, a number with at most one more bit than the
    /// precision. The parts that are zero because $x$, $y$, or $x-\overline{y}$ is an integer are
    /// recognized. Nothing suggests that there are any other such parts, but this has not been
    /// proven, and this function would not terminate if it encountered one.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::ln_beta_prec`] instead. If you want both parts to have the precision of the
    /// most precise part of the inputs, consider using [`ComplexFloat::ln_beta_round`] instead. If
    /// both of these things are true, consider using [`ln_beta`](LnBeta::ln_beta) instead.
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x
    ///     .clone()
    ///     .ln_beta_prec_round(y.clone(), 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-2.38+1.5639400i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.ln_beta_prec_round(y, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-2.3120956+1.56i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_beta_prec_round(
        self,
        other: Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        ln_beta_helper(&self, &other, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes $\ln\mathrm{B}(x,y)$, the logarithm of the beta function of two [`ComplexFloat`]s,
    /// rounding each part of the result: the real part to `prec_re` bits with `rm_re`, and the
    /// imaginary part to `prec_im` bits with `rm_im`. The first number is taken by value and the
    /// second by reference. Two [`Ordering`]s are also returned, indicating whether the real and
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
    /// [`ComplexFloat::ln_gamma_prec_round`]. So this isn't always the principal logarithm of
    /// $\mathrm{B}(x,y)$: the imaginary part may be any real number. The real part is
    /// $\ln|\mathrm{B}(x,y)|$, which [`ComplexFloat::ln_abs_beta_prec_round`] computes. The
    /// function is symmetric. Each part is rounded only once.
    ///
    /// Special cases:
    /// - $f(x,y)=\text{NaN}+\text{NaN}i$ if a part of $x$ or $y$ is NaN or infinite, or if $x$ or
    ///   $y$ is zero or a negative integer
    /// - $f(x,y)=-\infty+\text{NaN}i$ if $x+y$ is zero or a negative integer and neither $x$ nor
    ///   $y$ is an integer
    ///
    /// If $x$ and $y$ are real, the real part of the result is that of
    /// [`Float::ln_abs_beta_prec_round`](crate::Float::ln_abs_beta_prec_round), and the imaginary
    /// part is a multiple of $\pi$. The logarithms of the gamma function are limits from above, so
    /// that a negative number $t$ contributes $\pi\lfloor t\rfloor$ if it is $x$ or $y$, and
    /// $-\pi\lfloor t\rfloor$ if it is $x+y$. But if one of them is infinite, both parts are NaN.
    ///
    /// If the real part of the result is an exact zero, it is $0.0$. If the imaginary part is an
    /// exact zero, it is $-0.0$ if the imaginary parts of $x$ and $y$ are both negative or $-0.0$,
    /// and $0.0$ otherwise.
    ///
    /// Each part may overflow or underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// Computing a part of the result requires that, if $x$ and $y$ are not both real, the exact
    /// part is not a rounding boundary, that is, a number with at most one more bit than the
    /// precision. The parts that are zero because $x$, $y$, or $x-\overline{y}$ is an integer are
    /// recognized. Nothing suggests that there are any other such parts, but this has not been
    /// proven, and this function would not terminate if it encountered one.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::ln_beta_prec_val_ref`] instead. If you want both parts to have the precision
    /// of the most precise part of the inputs, consider using
    /// [`ComplexFloat::ln_beta_round_val_ref`] instead. If both of these things are true, consider
    /// using [`ln_beta`](LnBeta::ln_beta) instead.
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x
    ///     .clone()
    ///     .ln_beta_prec_round_val_ref(&y, 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-2.38+1.5639400i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.ln_beta_prec_round_val_ref(&y, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-2.3120956+1.56i");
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
        ln_beta_helper(&self, other, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes $\ln\mathrm{B}(x,y)$, the logarithm of the beta function of two [`ComplexFloat`]s,
    /// rounding each part of the result: the real part to `prec_re` bits with `rm_re`, and the
    /// imaginary part to `prec_im` bits with `rm_im`. The first number is taken by reference and
    /// the second by value. Two [`Ordering`]s are also returned, indicating whether the real and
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
    /// [`ComplexFloat::ln_gamma_prec_round`]. So this isn't always the principal logarithm of
    /// $\mathrm{B}(x,y)$: the imaginary part may be any real number. The real part is
    /// $\ln|\mathrm{B}(x,y)|$, which [`ComplexFloat::ln_abs_beta_prec_round`] computes. The
    /// function is symmetric. Each part is rounded only once.
    ///
    /// Special cases:
    /// - $f(x,y)=\text{NaN}+\text{NaN}i$ if a part of $x$ or $y$ is NaN or infinite, or if $x$ or
    ///   $y$ is zero or a negative integer
    /// - $f(x,y)=-\infty+\text{NaN}i$ if $x+y$ is zero or a negative integer and neither $x$ nor
    ///   $y$ is an integer
    ///
    /// If $x$ and $y$ are real, the real part of the result is that of
    /// [`Float::ln_abs_beta_prec_round`](crate::Float::ln_abs_beta_prec_round), and the imaginary
    /// part is a multiple of $\pi$. The logarithms of the gamma function are limits from above, so
    /// that a negative number $t$ contributes $\pi\lfloor t\rfloor$ if it is $x$ or $y$, and
    /// $-\pi\lfloor t\rfloor$ if it is $x+y$. But if one of them is infinite, both parts are NaN.
    ///
    /// If the real part of the result is an exact zero, it is $0.0$. If the imaginary part is an
    /// exact zero, it is $-0.0$ if the imaginary parts of $x$ and $y$ are both negative or $-0.0$,
    /// and $0.0$ otherwise.
    ///
    /// Each part may overflow or underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// Computing a part of the result requires that, if $x$ and $y$ are not both real, the exact
    /// part is not a rounding boundary, that is, a number with at most one more bit than the
    /// precision. The parts that are zero because $x$, $y$, or $x-\overline{y}$ is an integer are
    /// recognized. Nothing suggests that there are any other such parts, but this has not been
    /// proven, and this function would not terminate if it encountered one.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::ln_beta_prec_ref_val`] instead. If you want both parts to have the precision
    /// of the most precise part of the inputs, consider using
    /// [`ComplexFloat::ln_beta_round_ref_val`] instead. If both of these things are true, consider
    /// using [`ln_beta`](LnBeta::ln_beta) instead.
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.ln_beta_prec_round_ref_val(y.clone(), 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-2.38+1.5639400i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.ln_beta_prec_round_ref_val(y, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-2.3120956+1.56i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_beta_prec_round_ref_val(
        &self,
        other: Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        ln_beta_helper(self, &other, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes $\ln\mathrm{B}(x,y)$, the logarithm of the beta function of two [`ComplexFloat`]s,
    /// rounding each part of the result: the real part to `prec_re` bits with `rm_re`, and the
    /// imaginary part to `prec_im` bits with `rm_im`. Both numbers are taken by reference. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded value are less than, equal to, or greater than those of the exact value. Whenever a
    /// part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// [`ComplexFloat::ln_gamma_prec_round`]. So this isn't always the principal logarithm of
    /// $\mathrm{B}(x,y)$: the imaginary part may be any real number. The real part is
    /// $\ln|\mathrm{B}(x,y)|$, which [`ComplexFloat::ln_abs_beta_prec_round`] computes. The
    /// function is symmetric. Each part is rounded only once.
    ///
    /// Special cases:
    /// - $f(x,y)=\text{NaN}+\text{NaN}i$ if a part of $x$ or $y$ is NaN or infinite, or if $x$ or
    ///   $y$ is zero or a negative integer
    /// - $f(x,y)=-\infty+\text{NaN}i$ if $x+y$ is zero or a negative integer and neither $x$ nor
    ///   $y$ is an integer
    ///
    /// If $x$ and $y$ are real, the real part of the result is that of
    /// [`Float::ln_abs_beta_prec_round`](crate::Float::ln_abs_beta_prec_round), and the imaginary
    /// part is a multiple of $\pi$. The logarithms of the gamma function are limits from above, so
    /// that a negative number $t$ contributes $\pi\lfloor t\rfloor$ if it is $x$ or $y$, and
    /// $-\pi\lfloor t\rfloor$ if it is $x+y$. But if one of them is infinite, both parts are NaN.
    ///
    /// If the real part of the result is an exact zero, it is $0.0$. If the imaginary part is an
    /// exact zero, it is $-0.0$ if the imaginary parts of $x$ and $y$ are both negative or $-0.0$,
    /// and $0.0$ otherwise.
    ///
    /// Each part may overflow or underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// Computing a part of the result requires that, if $x$ and $y$ are not both real, the exact
    /// part is not a rounding boundary, that is, a number with at most one more bit than the
    /// precision. The parts that are zero because $x$, $y$, or $x-\overline{y}$ is an integer are
    /// recognized. Nothing suggests that there are any other such parts, but this has not been
    /// proven, and this function would not terminate if it encountered one.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::ln_beta_prec_ref_ref`] instead. If you want both parts to have the precision
    /// of the most precise part of the inputs, consider using
    /// [`ComplexFloat::ln_beta_round_ref_ref`] instead. If both of these things are true, consider
    /// using [`ln_beta`](LnBeta::ln_beta) instead.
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.ln_beta_prec_round_ref_ref(&y, 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-2.38+1.5639400i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.ln_beta_prec_round_ref_ref(&y, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-2.3120956+1.56i");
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
        ln_beta_helper(self, other, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Replaces a [`ComplexFloat`] with the beta function $\ln\mathrm{B}(x,y)$ of it and another
    /// [`ComplexFloat`], rounding each part of the result: the real part to `prec_re` bits with
    /// `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. The second number is taken
    /// by value. Two [`Ordering`]s are returned, indicating whether the real and imaginary parts of
    /// the rounded value are less than, equal to, or greater than those of the exact value.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// See [`ComplexFloat::ln_beta_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::ln_beta_prec_assign`] instead. If you want both parts to have the precision
    /// of the most precise part of the inputs, consider using
    /// [`ComplexFloat::ln_beta_round_assign`] instead. If both of these things are true, consider
    /// using [`ln_beta_assign`](LnBetaAssign::ln_beta_assign) instead.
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.ln_beta_prec_round_assign(y.clone(), 5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "-2.38+1.5639400i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.ln_beta_prec_round_assign(y, 20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "-2.3120956+1.56i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_beta_prec_round_assign(
        &mut self,
        other: Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let (z, o_re, o_im) = ln_beta_helper(self, &other, (prec_re, prec_im), (rm_re, rm_im));
        *self = z;
        (o_re, o_im)
    }

    /// Replaces a [`ComplexFloat`] with the beta function $\ln\mathrm{B}(x,y)$ of it and another
    /// [`ComplexFloat`], rounding each part of the result: the real part to `prec_re` bits with
    /// `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. The second number is taken
    /// by reference. Two [`Ordering`]s are returned, indicating whether the real and imaginary
    /// parts of the rounded value are less than, equal to, or greater than those of the exact
    /// value. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// See [`ComplexFloat::ln_beta_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::ln_beta_prec_assign_ref`] instead. If you want both parts to have the
    /// precision of the most precise part of the inputs, consider using
    /// [`ComplexFloat::ln_beta_round_assign_ref`] instead. If both of these things are true,
    /// consider using [`ln_beta_assign`](LnBetaAssign::ln_beta_assign) instead.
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.ln_beta_prec_round_assign_ref(&y, 5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "-2.38+1.5639400i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.ln_beta_prec_round_assign_ref(&y, 20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "-2.3120956+1.56i");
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
        let (z, o_re, o_im) = ln_beta_helper(self, other, (prec_re, prec_im), (rm_re, rm_im));
        *self = z;
        (o_re, o_im)
    }

    /// Computes $\ln\mathrm{B}(x,y)$, the logarithm of the beta function of two [`ComplexFloat`]s,
    /// rounding the real part of the result to the nearest value with `prec_re` bits, and the
    /// imaginary part to the nearest value with `prec_im` bits. Both numbers are taken by value.
    /// Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded value are less than, equal to, or greater than those of the exact value. Whenever a
    /// part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// See [`ComplexFloat::ln_beta_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::ln_beta_prec_round`] instead. If you want both parts to have the precision
    /// of the most precise part of the inputs, consider using [`ln_beta`](LnBeta::ln_beta) instead.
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().ln_beta_prec(y.clone(), 5, 20);
    /// assert_eq!(z.to_string(), "-2.25+1.5639400i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.ln_beta_prec(y, 20, 5);
    /// assert_eq!(z.to_string(), "-2.3120956+1.56i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_beta_prec(
        self,
        other: Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        ln_beta_helper(&self, &other, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes $\ln\mathrm{B}(x,y)$, the logarithm of the beta function of two [`ComplexFloat`]s,
    /// rounding the real part of the result to the nearest value with `prec_re` bits, and the
    /// imaginary part to the nearest value with `prec_im` bits. The first number is taken by value
    /// and the second by reference. Two [`Ordering`]s are also returned, indicating whether the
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
    /// See [`ComplexFloat::ln_beta_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::ln_beta_prec_round_val_ref`] instead. If you want both parts to have the
    /// precision of the most precise part of the inputs, consider using
    /// [`ln_beta`](LnBeta::ln_beta) instead.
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().ln_beta_prec_val_ref(&y, 5, 20);
    /// assert_eq!(z.to_string(), "-2.25+1.5639400i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.ln_beta_prec_val_ref(&y, 20, 5);
    /// assert_eq!(z.to_string(), "-2.3120956+1.56i");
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
        ln_beta_helper(&self, other, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes $\ln\mathrm{B}(x,y)$, the logarithm of the beta function of two [`ComplexFloat`]s,
    /// rounding the real part of the result to the nearest value with `prec_re` bits, and the
    /// imaginary part to the nearest value with `prec_im` bits. The first number is taken by
    /// reference and the second by value. Two [`Ordering`]s are also returned, indicating whether
    /// the real and imaginary parts of the rounded value are less than, equal to, or greater than
    /// those of the exact value. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// See [`ComplexFloat::ln_beta_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::ln_beta_prec_round_ref_val`] instead. If you want both parts to have the
    /// precision of the most precise part of the inputs, consider using
    /// [`ln_beta`](LnBeta::ln_beta) instead.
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.ln_beta_prec_ref_val(y.clone(), 5, 20);
    /// assert_eq!(z.to_string(), "-2.25+1.5639400i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.ln_beta_prec_ref_val(y, 20, 5);
    /// assert_eq!(z.to_string(), "-2.3120956+1.56i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_beta_prec_ref_val(
        &self,
        other: Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        ln_beta_helper(self, &other, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes $\ln\mathrm{B}(x,y)$, the logarithm of the beta function of two [`ComplexFloat`]s,
    /// rounding the real part of the result to the nearest value with `prec_re` bits, and the
    /// imaginary part to the nearest value with `prec_im` bits. Both numbers are taken by
    /// reference. Two [`Ordering`]s are also returned, indicating whether the real and imaginary
    /// parts of the rounded value are less than, equal to, or greater than those of the exact
    /// value. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// See [`ComplexFloat::ln_beta_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::ln_beta_prec_round_ref_ref`] instead. If you want both parts to have the
    /// precision of the most precise part of the inputs, consider using
    /// [`ln_beta`](LnBeta::ln_beta) instead.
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.ln_beta_prec_ref_ref(&y, 5, 20);
    /// assert_eq!(z.to_string(), "-2.25+1.5639400i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.ln_beta_prec_ref_ref(&y, 20, 5);
    /// assert_eq!(z.to_string(), "-2.3120956+1.56i");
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
        ln_beta_helper(self, other, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Replaces a [`ComplexFloat`] with the beta function $\ln\mathrm{B}(x,y)$ of it and another
    /// [`ComplexFloat`], rounding the real part of the result to the nearest value with `prec_re`
    /// bits, and the imaginary part to the nearest value with `prec_im` bits. The second number is
    /// taken by value. Two [`Ordering`]s are returned, indicating whether the real and imaginary
    /// parts of the rounded value are less than, equal to, or greater than those of the exact
    /// value. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// See [`ComplexFloat::ln_beta_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::ln_beta_prec_round_assign`] instead. If you want both parts to have the
    /// precision of the most precise part of the inputs, consider using
    /// [`ln_beta_assign`](LnBetaAssign::ln_beta_assign) instead.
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.ln_beta_prec_assign(y.clone(), 5, 20);
    /// assert_eq!(x.to_string(), "-2.25+1.5639400i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.ln_beta_prec_assign(y, 20, 5);
    /// assert_eq!(x.to_string(), "-2.3120956+1.56i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_beta_prec_assign(
        &mut self,
        other: Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        let (z, o_re, o_im) = ln_beta_helper(self, &other, (prec_re, prec_im), (Nearest, Nearest));
        *self = z;
        (o_re, o_im)
    }

    /// Replaces a [`ComplexFloat`] with the beta function $\ln\mathrm{B}(x,y)$ of it and another
    /// [`ComplexFloat`], rounding the real part of the result to the nearest value with `prec_re`
    /// bits, and the imaginary part to the nearest value with `prec_im` bits. The second number is
    /// taken by reference. Two [`Ordering`]s are returned, indicating whether the real and
    /// imaginary parts of the rounded value are less than, equal to, or greater than those of the
    /// exact value. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// See [`ComplexFloat::ln_beta_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::ln_beta_prec_round_assign_ref`] instead. If you want both parts to have the
    /// precision of the most precise part of the inputs, consider using
    /// [`ln_beta_assign`](LnBetaAssign::ln_beta_assign) instead.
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.ln_beta_prec_assign_ref(&y, 5, 20);
    /// assert_eq!(x.to_string(), "-2.25+1.5639400i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.ln_beta_prec_assign_ref(&y, 20, 5);
    /// assert_eq!(x.to_string(), "-2.3120956+1.56i");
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
        let (z, o_re, o_im) = ln_beta_helper(self, other, (prec_re, prec_im), (Nearest, Nearest));
        *self = z;
        (o_re, o_im)
    }

    /// Computes $\ln\mathrm{B}(x,y)$, the logarithm of the beta function of two [`ComplexFloat`]s,
    /// rounding the real part of the result with `rm_re` and the imaginary part with `rm_im`. Both
    /// numbers are taken by value. Two [`Ordering`]s are also returned, indicating whether the real
    /// and imaginary parts of the rounded value are less than, equal to, or greater than those of
    /// the exact value. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the inputs. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m_r,m_i) = \ln\mathrm{B}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\ln\mathrm{B}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\ln\mathrm{B}(x,y))$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\ln\mathrm{B}(x,y))|\rfloor-p+1}$.
    /// - If $\Re(\ln\mathrm{B}(x,y))$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\ln\mathrm{B}(x,y))|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\ln\mathrm{B}(x,y))$ and $m_i$ in place of
    ///   $\Re(\ln\mathrm{B}(x,y))$ and $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::ln_beta_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::ln_beta_prec_round`] instead. If you know you'll be using `Nearest` for both
    /// parts, consider using [`ln_beta`](LnBeta::ln_beta) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the parts of `self` and `other`.
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the result cannot be
    /// represented exactly with the precision of the result.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().ln_beta_round(y.clone(), Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-2.312094092+1.563939303i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.ln_beta_round(y, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-2.312094092+1.563939288i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_beta_round(
        self,
        other: Self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = max(square_prec_of(&self), square_prec_of(&other));
        ln_beta_helper(&self, &other, (prec, prec), (rm_re, rm_im))
    }

    /// Computes $\ln\mathrm{B}(x,y)$, the logarithm of the beta function of two [`ComplexFloat`]s,
    /// rounding the real part of the result with `rm_re` and the imaginary part with `rm_im`. The
    /// first number is taken by value and the second by reference. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded value are less
    /// than, equal to, or greater than those of the exact value. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the inputs. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m_r,m_i) = \ln\mathrm{B}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\ln\mathrm{B}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\ln\mathrm{B}(x,y))$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\ln\mathrm{B}(x,y))|\rfloor-p+1}$.
    /// - If $\Re(\ln\mathrm{B}(x,y))$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\ln\mathrm{B}(x,y))|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\ln\mathrm{B}(x,y))$ and $m_i$ in place of
    ///   $\Re(\ln\mathrm{B}(x,y))$ and $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::ln_beta_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::ln_beta_prec_round_val_ref`] instead. If you know you'll be using `Nearest`
    /// for both parts, consider using [`ln_beta`](LnBeta::ln_beta) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the parts of `self` and `other`.
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the result cannot be
    /// represented exactly with the precision of the result.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().ln_beta_round_val_ref(&y, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-2.312094092+1.563939303i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.ln_beta_round_val_ref(&y, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-2.312094092+1.563939288i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn ln_beta_round_val_ref(
        self,
        other: &Self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = max(square_prec_of(&self), square_prec_of(other));
        ln_beta_helper(&self, other, (prec, prec), (rm_re, rm_im))
    }

    /// Computes $\ln\mathrm{B}(x,y)$, the logarithm of the beta function of two [`ComplexFloat`]s,
    /// rounding the real part of the result with `rm_re` and the imaginary part with `rm_im`. The
    /// first number is taken by reference and the second by value. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded value are less
    /// than, equal to, or greater than those of the exact value. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the inputs. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m_r,m_i) = \ln\mathrm{B}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\ln\mathrm{B}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\ln\mathrm{B}(x,y))$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\ln\mathrm{B}(x,y))|\rfloor-p+1}$.
    /// - If $\Re(\ln\mathrm{B}(x,y))$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\ln\mathrm{B}(x,y))|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\ln\mathrm{B}(x,y))$ and $m_i$ in place of
    ///   $\Re(\ln\mathrm{B}(x,y))$ and $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::ln_beta_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::ln_beta_prec_round_ref_val`] instead. If you know you'll be using `Nearest`
    /// for both parts, consider using [`ln_beta`](LnBeta::ln_beta) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the parts of `self` and `other`.
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the result cannot be
    /// represented exactly with the precision of the result.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.ln_beta_round_ref_val(y.clone(), Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-2.312094092+1.563939303i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.ln_beta_round_ref_val(y, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-2.312094092+1.563939288i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_beta_round_ref_val(
        &self,
        other: Self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = max(square_prec_of(self), square_prec_of(&other));
        ln_beta_helper(self, &other, (prec, prec), (rm_re, rm_im))
    }

    /// Computes $\ln\mathrm{B}(x,y)$, the logarithm of the beta function of two [`ComplexFloat`]s,
    /// rounding the real part of the result with `rm_re` and the imaginary part with `rm_im`. Both
    /// numbers are taken by reference. Two [`Ordering`]s are also returned, indicating whether the
    /// real and imaginary parts of the rounded value are less than, equal to, or greater than those
    /// of the exact value. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the inputs. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m_r,m_i) = \ln\mathrm{B}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\ln\mathrm{B}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\ln\mathrm{B}(x,y))$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\ln\mathrm{B}(x,y))|\rfloor-p+1}$.
    /// - If $\Re(\ln\mathrm{B}(x,y))$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\ln\mathrm{B}(x,y))|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\ln\mathrm{B}(x,y))$ and $m_i$ in place of
    ///   $\Re(\ln\mathrm{B}(x,y))$ and $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::ln_beta_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::ln_beta_prec_round_ref_ref`] instead. If you know you'll be using `Nearest`
    /// for both parts, consider using [`ln_beta`](LnBeta::ln_beta) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the parts of `self` and `other`.
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the result cannot be
    /// represented exactly with the precision of the result.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.ln_beta_round_ref_ref(&y, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-2.312094092+1.563939303i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.ln_beta_round_ref_ref(&y, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-2.312094092+1.563939288i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn ln_beta_round_ref_ref(
        &self,
        other: &Self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = max(square_prec_of(self), square_prec_of(other));
        ln_beta_helper(self, other, (prec, prec), (rm_re, rm_im))
    }

    /// Replaces a [`ComplexFloat`] with the beta function $\ln\mathrm{B}(x,y)$ of it and another
    /// [`ComplexFloat`], rounding the real part of the result with `rm_re` and the imaginary part
    /// with `rm_im`. The second number is taken by value. Two [`Ordering`]s are returned,
    /// indicating whether the real and imaginary parts of the rounded value are less than, equal
    /// to, or greater than those of the exact value. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the inputs. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \ln\mathrm{B}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\ln\mathrm{B}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\ln\mathrm{B}(x,y))$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\ln\mathrm{B}(x,y))|\rfloor-p+1}$.
    /// - If $\Re(\ln\mathrm{B}(x,y))$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\ln\mathrm{B}(x,y))|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\ln\mathrm{B}(x,y))$ and $m_i$ in place of
    ///   $\Re(\ln\mathrm{B}(x,y))$ and $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::ln_beta_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::ln_beta_prec_round_assign`] instead. If you know you'll be using `Nearest`
    /// for both parts, consider using [`ln_beta_assign`](LnBetaAssign::ln_beta_assign) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the parts of `self` and `other`.
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the result cannot be
    /// represented exactly with the precision of the result.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.ln_beta_round_assign(y.clone(), Floor, Ceiling);
    /// assert_eq!(x.to_string(), "-2.312094092+1.563939303i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.ln_beta_round_assign(y, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "-2.312094092+1.563939288i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn ln_beta_round_assign(
        &mut self,
        other: Self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let prec = max(square_prec_of(self), square_prec_of(&other));
        let (z, o_re, o_im) = ln_beta_helper(self, &other, (prec, prec), (rm_re, rm_im));
        *self = z;
        (o_re, o_im)
    }

    /// Replaces a [`ComplexFloat`] with the beta function $\ln\mathrm{B}(x,y)$ of it and another
    /// [`ComplexFloat`], rounding the real part of the result with `rm_re` and the imaginary part
    /// with `rm_im`. The second number is taken by reference. Two [`Ordering`]s are returned,
    /// indicating whether the real and imaginary parts of the rounded value are less than, equal
    /// to, or greater than those of the exact value. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the inputs. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \ln\mathrm{B}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\ln\mathrm{B}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\ln\mathrm{B}(x,y))$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\ln\mathrm{B}(x,y))|\rfloor-p+1}$.
    /// - If $\Re(\ln\mathrm{B}(x,y))$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\ln\mathrm{B}(x,y))|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\ln\mathrm{B}(x,y))$ and $m_i$ in place of
    ///   $\Re(\ln\mathrm{B}(x,y))$ and $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::ln_beta_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::ln_beta_prec_round_assign_ref`] instead. If you know you'll be using
    /// `Nearest` for both parts, consider using [`ln_beta_assign`](LnBetaAssign::ln_beta_assign)
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the parts of `self` and `other`.
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the result cannot be
    /// represented exactly with the precision of the result.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.ln_beta_round_assign_ref(&y, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "-2.312094092+1.563939303i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.ln_beta_round_assign_ref(&y, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "-2.312094092+1.563939288i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn ln_beta_round_assign_ref(
        &mut self,
        other: &Self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let prec = max(square_prec_of(self), square_prec_of(other));
        let (z, o_re, o_im) = ln_beta_helper(self, other, (prec, prec), (rm_re, rm_im));
        *self = z;
        (o_re, o_im)
    }
}

impl LnBeta<Self> for ComplexFloat {
    type Output = Self;

    /// Computes $\ln\mathrm{B}(x,y)$, the logarithm of the beta function of two [`ComplexFloat`]s,
    /// rounding both parts of the result to the nearest value. Both numbers are taken by value.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the inputs. If a part of $\mathrm{B}(x,y)$ is equidistant from two
    /// [`Float`](crate::Float)s with that precision, the one with fewer 1s in its binary expansion
    /// is chosen. See [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y) = \ln\mathrm{B}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\ln\mathrm{B}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\ln\mathrm{B}(x,y))$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\ln\mathrm{B}(x,y))|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\ln\mathrm{B}(x,y))$ in place of
    ///   $\Re(\ln\mathrm{B}(x,y))$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::ln_beta_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::ln_beta_round`]
    /// instead. If you want to specify the output precisions, consider using
    /// [`ComplexFloat::ln_beta_prec`]. If you want both of these things, consider using
    /// [`ComplexFloat::ln_beta_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the parts of `self` and `other`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::gamma::traits::LnBeta;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     ComplexFloat::from_str("0.33333333-2.7182818i")
    ///         .unwrap()
    ///         .ln_beta(ComplexFloat::from_str("1.5+0.5i").unwrap())
    ///         .to_string(),
    ///     "-2.312094092+1.563939288i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("3.1415927")
    ///         .unwrap()
    ///         .ln_beta(ComplexFloat::from_str("-2.7182818").unwrap())
    ///         .to_string(),
    ///     "0.04033917142-9.424777985i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("3.1415927-0.0i")
    ///         .unwrap()
    ///         .ln_beta(ComplexFloat::from_str("-2.7182818-0.0i").unwrap())
    ///         .to_string(),
    ///     "0.04033917142-9.424777985i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("-1.000")
    ///         .unwrap()
    ///         .ln_beta(ComplexFloat::from_str("-Infinity").unwrap())
    ///         .to_string(),
    ///     "NaN+NaN*i"
    /// );
    /// ```
    #[inline]
    fn ln_beta(self, other: Self) -> Self {
        self.ln_beta_round(other, Nearest, Nearest).0
    }
}

impl LnBeta<&Self> for ComplexFloat {
    type Output = Self;

    /// Computes $\ln\mathrm{B}(x,y)$, the logarithm of the beta function of two [`ComplexFloat`]s,
    /// rounding both parts of the result to the nearest value. The first number is taken by value
    /// and the second by reference.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the inputs. If a part of $\mathrm{B}(x,y)$ is equidistant from two
    /// [`Float`](crate::Float)s with that precision, the one with fewer 1s in its binary expansion
    /// is chosen. See [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y) = \ln\mathrm{B}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\ln\mathrm{B}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\ln\mathrm{B}(x,y))$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\ln\mathrm{B}(x,y))|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\ln\mathrm{B}(x,y))$ in place of
    ///   $\Re(\ln\mathrm{B}(x,y))$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::ln_beta_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::ln_beta_round`]
    /// instead. If you want to specify the output precisions, consider using
    /// [`ComplexFloat::ln_beta_prec`]. If you want both of these things, consider using
    /// [`ComplexFloat::ln_beta_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the parts of `self` and `other`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::gamma::traits::LnBeta;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     ComplexFloat::from_str("0.33333333-2.7182818i")
    ///         .unwrap()
    ///         .ln_beta(&ComplexFloat::from_str("1.5+0.5i").unwrap())
    ///         .to_string(),
    ///     "-2.312094092+1.563939288i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("3.1415927")
    ///         .unwrap()
    ///         .ln_beta(&ComplexFloat::from_str("-2.7182818").unwrap())
    ///         .to_string(),
    ///     "0.04033917142-9.424777985i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("3.1415927-0.0i")
    ///         .unwrap()
    ///         .ln_beta(&ComplexFloat::from_str("-2.7182818-0.0i").unwrap())
    ///         .to_string(),
    ///     "0.04033917142-9.424777985i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("-1.000")
    ///         .unwrap()
    ///         .ln_beta(&ComplexFloat::from_str("-Infinity").unwrap())
    ///         .to_string(),
    ///     "NaN+NaN*i"
    /// );
    /// ```
    #[inline]
    fn ln_beta(self, other: &Self) -> Self {
        self.ln_beta_round_val_ref(other, Nearest, Nearest).0
    }
}

impl LnBeta<ComplexFloat> for &ComplexFloat {
    type Output = ComplexFloat;

    /// Computes $\ln\mathrm{B}(x,y)$, the logarithm of the beta function of two [`ComplexFloat`]s,
    /// rounding both parts of the result to the nearest value. The first number is taken by
    /// reference and the second by value.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the inputs. If a part of $\mathrm{B}(x,y)$ is equidistant from two
    /// [`Float`](crate::Float)s with that precision, the one with fewer 1s in its binary expansion
    /// is chosen. See [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y) = \ln\mathrm{B}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\ln\mathrm{B}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\ln\mathrm{B}(x,y))$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\ln\mathrm{B}(x,y))|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\ln\mathrm{B}(x,y))$ in place of
    ///   $\Re(\ln\mathrm{B}(x,y))$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::ln_beta_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::ln_beta_round`]
    /// instead. If you want to specify the output precisions, consider using
    /// [`ComplexFloat::ln_beta_prec`]. If you want both of these things, consider using
    /// [`ComplexFloat::ln_beta_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the parts of `self` and `other`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::gamma::traits::LnBeta;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("0.33333333-2.7182818i").unwrap())
    ///         .ln_beta(ComplexFloat::from_str("1.5+0.5i").unwrap())
    ///         .to_string(),
    ///     "-2.312094092+1.563939288i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("3.1415927").unwrap())
    ///         .ln_beta(ComplexFloat::from_str("-2.7182818").unwrap())
    ///         .to_string(),
    ///     "0.04033917142-9.424777985i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("3.1415927-0.0i").unwrap())
    ///         .ln_beta(ComplexFloat::from_str("-2.7182818-0.0i").unwrap())
    ///         .to_string(),
    ///     "0.04033917142-9.424777985i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("-1.000").unwrap())
    ///         .ln_beta(ComplexFloat::from_str("-Infinity").unwrap())
    ///         .to_string(),
    ///     "NaN+NaN*i"
    /// );
    /// ```
    #[inline]
    fn ln_beta(self, other: ComplexFloat) -> ComplexFloat {
        self.ln_beta_round_ref_val(other, Nearest, Nearest).0
    }
}

impl LnBeta<&ComplexFloat> for &ComplexFloat {
    type Output = ComplexFloat;

    /// Computes $\ln\mathrm{B}(x,y)$, the logarithm of the beta function of two [`ComplexFloat`]s,
    /// rounding both parts of the result to the nearest value. Both numbers are taken by reference.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the inputs. If a part of $\mathrm{B}(x,y)$ is equidistant from two
    /// [`Float`](crate::Float)s with that precision, the one with fewer 1s in its binary expansion
    /// is chosen. See [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y) = \ln\mathrm{B}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\ln\mathrm{B}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\ln\mathrm{B}(x,y))$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\ln\mathrm{B}(x,y))|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\ln\mathrm{B}(x,y))$ in place of
    ///   $\Re(\ln\mathrm{B}(x,y))$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::ln_beta_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::ln_beta_round`]
    /// instead. If you want to specify the output precisions, consider using
    /// [`ComplexFloat::ln_beta_prec`]. If you want both of these things, consider using
    /// [`ComplexFloat::ln_beta_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the parts of `self` and `other`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::gamma::traits::LnBeta;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("0.33333333-2.7182818i").unwrap())
    ///         .ln_beta(&ComplexFloat::from_str("1.5+0.5i").unwrap())
    ///         .to_string(),
    ///     "-2.312094092+1.563939288i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("3.1415927").unwrap())
    ///         .ln_beta(&ComplexFloat::from_str("-2.7182818").unwrap())
    ///         .to_string(),
    ///     "0.04033917142-9.424777985i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("3.1415927-0.0i").unwrap())
    ///         .ln_beta(&ComplexFloat::from_str("-2.7182818-0.0i").unwrap())
    ///         .to_string(),
    ///     "0.04033917142-9.424777985i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("-1.000").unwrap())
    ///         .ln_beta(&ComplexFloat::from_str("-Infinity").unwrap())
    ///         .to_string(),
    ///     "NaN+NaN*i"
    /// );
    /// ```
    #[inline]
    fn ln_beta(self, other: &ComplexFloat) -> ComplexFloat {
        self.ln_beta_round_ref_ref(other, Nearest, Nearest).0
    }
}

impl LnBetaAssign<Self> for ComplexFloat {
    /// Replaces a [`ComplexFloat`] with the beta function $\ln\mathrm{B}(x,y)$ of it and another
    /// [`ComplexFloat`], rounding both parts of the result to the nearest value. The second number
    /// is taken by value.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the inputs. If a part of $\mathrm{B}(x,y)$ is equidistant from two
    /// [`Float`](crate::Float)s with that precision, the one with fewer 1s in its binary expansion
    /// is chosen. See [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets \ln\mathrm{B}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\ln\mathrm{B}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\ln\mathrm{B}(x,y))$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\ln\mathrm{B}(x,y))|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\ln\mathrm{B}(x,y))$ in place of
    ///   $\Re(\ln\mathrm{B}(x,y))$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::ln_beta_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::ln_beta_round_assign`] instead. If you want to specify the output
    /// precisions, consider using [`ComplexFloat::ln_beta_prec_assign`]. If you want both of these
    /// things, consider using [`ComplexFloat::ln_beta_prec_round_assign`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the parts of `self` and `other`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::gamma::traits::LnBetaAssign;
    /// use malachite_float::ComplexFloat;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// x.ln_beta_assign(ComplexFloat::from_str("1.5+0.5i").unwrap());
    /// assert_eq!(x.to_string(), "-2.312094092+1.563939288i");
    /// ```
    #[inline]
    fn ln_beta_assign(&mut self, other: Self) {
        self.ln_beta_round_assign(other, Nearest, Nearest);
    }
}

impl LnBetaAssign<&Self> for ComplexFloat {
    /// Replaces a [`ComplexFloat`] with the beta function $\ln\mathrm{B}(x,y)$ of it and another
    /// [`ComplexFloat`], rounding both parts of the result to the nearest value. The second number
    /// is taken by reference.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the inputs. If a part of $\mathrm{B}(x,y)$ is equidistant from two
    /// [`Float`](crate::Float)s with that precision, the one with fewer 1s in its binary expansion
    /// is chosen. See [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets \ln\mathrm{B}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\ln\mathrm{B}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\ln\mathrm{B}(x,y))$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\ln\mathrm{B}(x,y))|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\ln\mathrm{B}(x,y))$ in place of
    ///   $\Re(\ln\mathrm{B}(x,y))$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::ln_beta_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::ln_beta_round_assign`] instead. If you want to specify the output
    /// precisions, consider using [`ComplexFloat::ln_beta_prec_assign`]. If you want both of these
    /// things, consider using [`ComplexFloat::ln_beta_prec_round_assign`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the parts of `self` and `other`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::gamma::traits::LnBetaAssign;
    /// use malachite_float::ComplexFloat;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// x.ln_beta_assign(&ComplexFloat::from_str("1.5+0.5i").unwrap());
    /// assert_eq!(x.to_string(), "-2.312094092+1.563939288i");
    /// ```
    #[inline]
    fn ln_beta_assign(&mut self, other: &Self) {
        self.ln_beta_round_assign_ref(other, Nearest, Nearest);
    }
}
