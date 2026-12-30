// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::gamma::beta_parts::unrounded_beta;
use crate::complex_big_exponent_float::rounding::round_with_signed_zeros;
use crate::complex_float::arithmetic::pow_integer::signed_zero;
use crate::complex_float::arithmetic::square::square_prec_of;
use crate::{ComplexFloat, Float};
use core::cmp::{Ordering, max};
use malachite_base::num::basic::traits::Zero;
use malachite_base::num::gamma::traits::{Beta, BetaAssign};
use malachite_base::rounding_modes::RoundingMode::{self, *};

// This is equivalent to `betaPrecRound` from `AzComplexFloat/Beta.lean`, Azurite, except that it
// has no fuel.
fn beta_helper(
    x: &ComplexFloat,
    y: &ComplexFloat,
    (prec_re, prec_im): (u64, u64),
    rms: (RoundingMode, RoundingMode),
) -> (ComplexFloat, Ordering, Ordering) {
    assert_ne!(prec_re, 0);
    assert_ne!(prec_im, 0);
    let [real, imaginary] = unrounded_beta(
        ComplexBigExponentFloat::from(x),
        ComplexBigExponentFloat::from(y),
        [prec_re, prec_im],
        true,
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
    /// Computes the beta function $\mathrm{B}(x,y)$ of two [`ComplexFloat`]s, rounding each part of
    /// the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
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
    /// - $f(x,y)=\text{NaN}+\text{NaN}i$ if a part of $x$ or $y$ is NaN or infinite, or if $x$ or
    ///   $y$ is zero or a negative integer
    /// - $f(x,y)=0$ if $x+y$ is zero or a negative integer and neither $x$ nor $y$ is an integer
    ///
    /// If $x$ and $y$ are real, the real part of the result is that of
    /// [`Float::beta_prec_round`](crate::Float::beta_prec_round), and the imaginary part is zero.
    /// But if one of them is infinite, both parts are NaN.
    ///
    /// If the real part of the result is an exact zero, it is $0.0$. If the imaginary part is an
    /// exact zero, it is $-0.0$ if the imaginary parts of $x$ and $y$ are both negative or $-0.0$,
    /// and $0.0$ otherwise.
    ///
    /// Each part may overflow or underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// Warning: if the imaginary part of $x$, $y$, or $x+y$ is large, the working precision has at
    /// least as many bits as its exponent, unless the least of $|x|$, $|y|$, and $|x+y|$ is small.
    ///
    /// Computing a part of the result requires that, if $x$ and $y$ are not both real, the exact
    /// part is not a rounding boundary, that is, a number with at most one more bit than the
    /// precision. The parts that are zero or rational because $x$, $y$, $x+y$, or $x-\overline{y}$
    /// is an integer are recognized. Nothing suggests that there are any other such parts, but this
    /// has not been proven, and this function would not terminate if it encountered one.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::beta_prec`] instead. If you want both parts to have the precision of the
    /// most precise part of the inputs, consider using [`ComplexFloat::beta_round`] instead. If
    /// both of these things are true, consider using [`beta`](Beta::beta) instead.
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
    /// let (z, o_re, o_im) = x.clone().beta_prec_round(y.clone(), 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.000671+0.099051356i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.beta_prec_round(y, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.00067920890+0.0977i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn beta_prec_round(
        self,
        other: Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        beta_helper(&self, &other, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes the beta function $\mathrm{B}(x,y)$ of two [`ComplexFloat`]s, rounding each part of
    /// the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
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
    /// - $f(x,y)=\text{NaN}+\text{NaN}i$ if a part of $x$ or $y$ is NaN or infinite, or if $x$ or
    ///   $y$ is zero or a negative integer
    /// - $f(x,y)=0$ if $x+y$ is zero or a negative integer and neither $x$ nor $y$ is an integer
    ///
    /// If $x$ and $y$ are real, the real part of the result is that of
    /// [`Float::beta_prec_round`](crate::Float::beta_prec_round), and the imaginary part is zero.
    /// But if one of them is infinite, both parts are NaN.
    ///
    /// If the real part of the result is an exact zero, it is $0.0$. If the imaginary part is an
    /// exact zero, it is $-0.0$ if the imaginary parts of $x$ and $y$ are both negative or $-0.0$,
    /// and $0.0$ otherwise.
    ///
    /// Each part may overflow or underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// Warning: if the imaginary part of $x$, $y$, or $x+y$ is large, the working precision has at
    /// least as many bits as its exponent, unless the least of $|x|$, $|y|$, and $|x+y|$ is small.
    ///
    /// Computing a part of the result requires that, if $x$ and $y$ are not both real, the exact
    /// part is not a rounding boundary, that is, a number with at most one more bit than the
    /// precision. The parts that are zero or rational because $x$, $y$, $x+y$, or $x-\overline{y}$
    /// is an integer are recognized. Nothing suggests that there are any other such parts, but this
    /// has not been proven, and this function would not terminate if it encountered one.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::beta_prec_val_ref`] instead. If you want both parts to have the precision of
    /// the most precise part of the inputs, consider using [`ComplexFloat::beta_round_val_ref`]
    /// instead. If both of these things are true, consider using [`beta`](Beta::beta) instead.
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
    /// let (z, o_re, o_im) = x.clone().beta_prec_round_val_ref(&y, 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.000671+0.099051356i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.beta_prec_round_val_ref(&y, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.00067920890+0.0977i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn beta_prec_round_val_ref(
        self,
        other: &Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        beta_helper(&self, other, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes the beta function $\mathrm{B}(x,y)$ of two [`ComplexFloat`]s, rounding each part of
    /// the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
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
    /// - $f(x,y)=\text{NaN}+\text{NaN}i$ if a part of $x$ or $y$ is NaN or infinite, or if $x$ or
    ///   $y$ is zero or a negative integer
    /// - $f(x,y)=0$ if $x+y$ is zero or a negative integer and neither $x$ nor $y$ is an integer
    ///
    /// If $x$ and $y$ are real, the real part of the result is that of
    /// [`Float::beta_prec_round`](crate::Float::beta_prec_round), and the imaginary part is zero.
    /// But if one of them is infinite, both parts are NaN.
    ///
    /// If the real part of the result is an exact zero, it is $0.0$. If the imaginary part is an
    /// exact zero, it is $-0.0$ if the imaginary parts of $x$ and $y$ are both negative or $-0.0$,
    /// and $0.0$ otherwise.
    ///
    /// Each part may overflow or underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// Warning: if the imaginary part of $x$, $y$, or $x+y$ is large, the working precision has at
    /// least as many bits as its exponent, unless the least of $|x|$, $|y|$, and $|x+y|$ is small.
    ///
    /// Computing a part of the result requires that, if $x$ and $y$ are not both real, the exact
    /// part is not a rounding boundary, that is, a number with at most one more bit than the
    /// precision. The parts that are zero or rational because $x$, $y$, $x+y$, or $x-\overline{y}$
    /// is an integer are recognized. Nothing suggests that there are any other such parts, but this
    /// has not been proven, and this function would not terminate if it encountered one.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::beta_prec_ref_val`] instead. If you want both parts to have the precision of
    /// the most precise part of the inputs, consider using [`ComplexFloat::beta_round_ref_val`]
    /// instead. If both of these things are true, consider using [`beta`](Beta::beta) instead.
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
    /// let (z, o_re, o_im) = x.beta_prec_round_ref_val(y.clone(), 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.000671+0.099051356i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.beta_prec_round_ref_val(y, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.00067920890+0.0977i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn beta_prec_round_ref_val(
        &self,
        other: Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        beta_helper(self, &other, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes the beta function $\mathrm{B}(x,y)$ of two [`ComplexFloat`]s, rounding each part of
    /// the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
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
    /// - $f(x,y)=\text{NaN}+\text{NaN}i$ if a part of $x$ or $y$ is NaN or infinite, or if $x$ or
    ///   $y$ is zero or a negative integer
    /// - $f(x,y)=0$ if $x+y$ is zero or a negative integer and neither $x$ nor $y$ is an integer
    ///
    /// If $x$ and $y$ are real, the real part of the result is that of
    /// [`Float::beta_prec_round`](crate::Float::beta_prec_round), and the imaginary part is zero.
    /// But if one of them is infinite, both parts are NaN.
    ///
    /// If the real part of the result is an exact zero, it is $0.0$. If the imaginary part is an
    /// exact zero, it is $-0.0$ if the imaginary parts of $x$ and $y$ are both negative or $-0.0$,
    /// and $0.0$ otherwise.
    ///
    /// Each part may overflow or underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// Warning: if the imaginary part of $x$, $y$, or $x+y$ is large, the working precision has at
    /// least as many bits as its exponent, unless the least of $|x|$, $|y|$, and $|x+y|$ is small.
    ///
    /// Computing a part of the result requires that, if $x$ and $y$ are not both real, the exact
    /// part is not a rounding boundary, that is, a number with at most one more bit than the
    /// precision. The parts that are zero or rational because $x$, $y$, $x+y$, or $x-\overline{y}$
    /// is an integer are recognized. Nothing suggests that there are any other such parts, but this
    /// has not been proven, and this function would not terminate if it encountered one.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::beta_prec_ref_ref`] instead. If you want both parts to have the precision of
    /// the most precise part of the inputs, consider using [`ComplexFloat::beta_round_ref_ref`]
    /// instead. If both of these things are true, consider using [`beta`](Beta::beta) instead.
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
    /// let (z, o_re, o_im) = x.beta_prec_round_ref_ref(&y, 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.000671+0.099051356i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.beta_prec_round_ref_ref(&y, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.00067920890+0.0977i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn beta_prec_round_ref_ref(
        &self,
        other: &Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        beta_helper(self, other, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Replaces a [`ComplexFloat`] with the beta function $\mathrm{B}(x,y)$ of it and another
    /// [`ComplexFloat`], rounding each part of the result: the real part to `prec_re` bits with
    /// `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. The second number is taken
    /// by value. Two [`Ordering`]s are returned, indicating whether the real and imaginary parts of
    /// the rounded value are less than, equal to, or greater than those of the exact value.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// See [`ComplexFloat::beta_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::beta_prec_assign`] instead. If you want both parts to have the precision of
    /// the most precise part of the inputs, consider using [`ComplexFloat::beta_round_assign`]
    /// instead. If both of these things are true, consider using
    /// [`beta_assign`](BetaAssign::beta_assign) instead.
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
    /// let (o_re, o_im) = x.beta_prec_round_assign(y.clone(), 5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "0.000671+0.099051356i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.beta_prec_round_assign(y, 20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "0.00067920890+0.0977i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn beta_prec_round_assign(
        &mut self,
        other: Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let (z, o_re, o_im) = beta_helper(self, &other, (prec_re, prec_im), (rm_re, rm_im));
        *self = z;
        (o_re, o_im)
    }

    /// Replaces a [`ComplexFloat`] with the beta function $\mathrm{B}(x,y)$ of it and another
    /// [`ComplexFloat`], rounding each part of the result: the real part to `prec_re` bits with
    /// `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. The second number is taken
    /// by reference. Two [`Ordering`]s are returned, indicating whether the real and imaginary
    /// parts of the rounded value are less than, equal to, or greater than those of the exact
    /// value. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// See [`ComplexFloat::beta_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::beta_prec_assign_ref`] instead. If you want both parts to have the precision
    /// of the most precise part of the inputs, consider using
    /// [`ComplexFloat::beta_round_assign_ref`] instead. If both of these things are true, consider
    /// using [`beta_assign`](BetaAssign::beta_assign) instead.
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
    /// let (o_re, o_im) = x.beta_prec_round_assign_ref(&y, 5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "0.000671+0.099051356i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.beta_prec_round_assign_ref(&y, 20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "0.00067920890+0.0977i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn beta_prec_round_assign_ref(
        &mut self,
        other: &Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let (z, o_re, o_im) = beta_helper(self, other, (prec_re, prec_im), (rm_re, rm_im));
        *self = z;
        (o_re, o_im)
    }

    /// Computes the beta function $\mathrm{B}(x,y)$ of two [`ComplexFloat`]s, rounding the real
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
    /// See [`ComplexFloat::beta_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::beta_prec_round`] instead. If you want both parts to have the precision of
    /// the most precise part of the inputs, consider using [`beta`](Beta::beta) instead.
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
    /// let (z, o_re, o_im) = x.clone().beta_prec(y.clone(), 5, 20);
    /// assert_eq!(z.to_string(), "0.000671+0.099051237i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = x.beta_prec(y, 20, 5);
    /// assert_eq!(z.to_string(), "0.00067920890+0.0977i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn beta_prec(self, other: Self, prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        beta_helper(&self, &other, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes the beta function $\mathrm{B}(x,y)$ of two [`ComplexFloat`]s, rounding the real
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
    /// See [`ComplexFloat::beta_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::beta_prec_round_val_ref`] instead. If you want both parts to have the
    /// precision of the most precise part of the inputs, consider using [`beta`](Beta::beta)
    /// instead.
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
    /// let (z, o_re, o_im) = x.clone().beta_prec_val_ref(&y, 5, 20);
    /// assert_eq!(z.to_string(), "0.000671+0.099051237i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = x.beta_prec_val_ref(&y, 20, 5);
    /// assert_eq!(z.to_string(), "0.00067920890+0.0977i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn beta_prec_val_ref(
        self,
        other: &Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        beta_helper(&self, other, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes the beta function $\mathrm{B}(x,y)$ of two [`ComplexFloat`]s, rounding the real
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
    /// See [`ComplexFloat::beta_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::beta_prec_round_ref_val`] instead. If you want both parts to have the
    /// precision of the most precise part of the inputs, consider using [`beta`](Beta::beta)
    /// instead.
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
    /// let (z, o_re, o_im) = x.beta_prec_ref_val(y.clone(), 5, 20);
    /// assert_eq!(z.to_string(), "0.000671+0.099051237i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = x.beta_prec_ref_val(y, 20, 5);
    /// assert_eq!(z.to_string(), "0.00067920890+0.0977i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn beta_prec_ref_val(
        &self,
        other: Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        beta_helper(self, &other, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes the beta function $\mathrm{B}(x,y)$ of two [`ComplexFloat`]s, rounding the real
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
    /// See [`ComplexFloat::beta_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::beta_prec_round_ref_ref`] instead. If you want both parts to have the
    /// precision of the most precise part of the inputs, consider using [`beta`](Beta::beta)
    /// instead.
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
    /// let (z, o_re, o_im) = x.beta_prec_ref_ref(&y, 5, 20);
    /// assert_eq!(z.to_string(), "0.000671+0.099051237i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = x.beta_prec_ref_ref(&y, 20, 5);
    /// assert_eq!(z.to_string(), "0.00067920890+0.0977i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn beta_prec_ref_ref(
        &self,
        other: &Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        beta_helper(self, other, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Replaces a [`ComplexFloat`] with the beta function $\mathrm{B}(x,y)$ of it and another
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
    /// x \gets \mathrm{B}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\mathrm{B}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\mathrm{B}(x,y))$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\mathrm{B}(x,y))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\mathrm{B}(x,y))$ and $p_i$ in place of
    ///   $\Re(\mathrm{B}(x,y))$ and $p_r$.
    ///
    /// See [`ComplexFloat::beta_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::beta_prec_round_assign`] instead. If you want both parts to have the
    /// precision of the most precise part of the inputs, consider using
    /// [`beta_assign`](BetaAssign::beta_assign) instead.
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
    /// let (o_re, o_im) = x.beta_prec_assign(y.clone(), 5, 20);
    /// assert_eq!(x.to_string(), "0.000671+0.099051237i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.beta_prec_assign(y, 20, 5);
    /// assert_eq!(x.to_string(), "0.00067920890+0.0977i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn beta_prec_assign(
        &mut self,
        other: Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        let (z, o_re, o_im) = beta_helper(self, &other, (prec_re, prec_im), (Nearest, Nearest));
        *self = z;
        (o_re, o_im)
    }

    /// Replaces a [`ComplexFloat`] with the beta function $\mathrm{B}(x,y)$ of it and another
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
    /// x \gets \mathrm{B}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\mathrm{B}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\mathrm{B}(x,y))$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\mathrm{B}(x,y))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\mathrm{B}(x,y))$ and $p_i$ in place of
    ///   $\Re(\mathrm{B}(x,y))$ and $p_r$.
    ///
    /// See [`ComplexFloat::beta_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::beta_prec_round_assign_ref`] instead. If you want both parts to have the
    /// precision of the most precise part of the inputs, consider using
    /// [`beta_assign`](BetaAssign::beta_assign) instead.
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
    /// let (o_re, o_im) = x.beta_prec_assign_ref(&y, 5, 20);
    /// assert_eq!(x.to_string(), "0.000671+0.099051237i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.beta_prec_assign_ref(&y, 20, 5);
    /// assert_eq!(x.to_string(), "0.00067920890+0.0977i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn beta_prec_assign_ref(
        &mut self,
        other: &Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        let (z, o_re, o_im) = beta_helper(self, other, (prec_re, prec_im), (Nearest, Nearest));
        *self = z;
        (o_re, o_im)
    }

    /// Computes the beta function $\mathrm{B}(x,y)$ of two [`ComplexFloat`]s, rounding the real
    /// part of the result with `rm_re` and the imaginary part with `rm_im`. Both numbers are taken
    /// by value. Two [`Ordering`]s are also returned, indicating whether the real and imaginary
    /// parts of the rounded value are less than, equal to, or greater than those of the exact
    /// value. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the inputs. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m_r,m_i) = \mathrm{B}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\mathrm{B}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\mathrm{B}(x,y))$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\mathrm{B}(x,y))|\rfloor-p+1}$.
    /// - If $\Re(\mathrm{B}(x,y))$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\mathrm{B}(x,y))|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\mathrm{B}(x,y))$ and $m_i$ in place of
    ///   $\Re(\mathrm{B}(x,y))$ and $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::beta_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::beta_prec_round`] instead. If you know you'll be using `Nearest` for both
    /// parts, consider using [`beta`](Beta::beta) instead.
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
    /// let (z, o_re, o_im) = x.clone().beta_round(y.clone(), Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.0006792089989+0.09905127902i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.beta_round(y, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.0006792090062+0.09905127902i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn beta_round(
        self,
        other: Self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = max(square_prec_of(&self), square_prec_of(&other));
        beta_helper(&self, &other, (prec, prec), (rm_re, rm_im))
    }

    /// Computes the beta function $\mathrm{B}(x,y)$ of two [`ComplexFloat`]s, rounding the real
    /// part of the result with `rm_re` and the imaginary part with `rm_im`. The first number is
    /// taken by value and the second by reference. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded value are less than, equal to, or
    /// greater than those of the exact value. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the inputs. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m_r,m_i) = \mathrm{B}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\mathrm{B}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\mathrm{B}(x,y))$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\mathrm{B}(x,y))|\rfloor-p+1}$.
    /// - If $\Re(\mathrm{B}(x,y))$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\mathrm{B}(x,y))|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\mathrm{B}(x,y))$ and $m_i$ in place of
    ///   $\Re(\mathrm{B}(x,y))$ and $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::beta_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::beta_prec_round_val_ref`] instead. If you know you'll be using `Nearest` for
    /// both parts, consider using [`beta`](Beta::beta) instead.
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
    /// let (z, o_re, o_im) = x.clone().beta_round_val_ref(&y, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.0006792089989+0.09905127902i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.beta_round_val_ref(&y, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.0006792090062+0.09905127902i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn beta_round_val_ref(
        self,
        other: &Self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = max(square_prec_of(&self), square_prec_of(other));
        beta_helper(&self, other, (prec, prec), (rm_re, rm_im))
    }

    /// Computes the beta function $\mathrm{B}(x,y)$ of two [`ComplexFloat`]s, rounding the real
    /// part of the result with `rm_re` and the imaginary part with `rm_im`. The first number is
    /// taken by reference and the second by value. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded value are less than, equal to, or
    /// greater than those of the exact value. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the inputs. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m_r,m_i) = \mathrm{B}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\mathrm{B}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\mathrm{B}(x,y))$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\mathrm{B}(x,y))|\rfloor-p+1}$.
    /// - If $\Re(\mathrm{B}(x,y))$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\mathrm{B}(x,y))|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\mathrm{B}(x,y))$ and $m_i$ in place of
    ///   $\Re(\mathrm{B}(x,y))$ and $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::beta_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::beta_prec_round_ref_val`] instead. If you know you'll be using `Nearest` for
    /// both parts, consider using [`beta`](Beta::beta) instead.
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
    /// let (z, o_re, o_im) = x.beta_round_ref_val(y.clone(), Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.0006792089989+0.09905127902i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.beta_round_ref_val(y, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.0006792090062+0.09905127902i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn beta_round_ref_val(
        &self,
        other: Self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = max(square_prec_of(self), square_prec_of(&other));
        beta_helper(self, &other, (prec, prec), (rm_re, rm_im))
    }

    /// Computes the beta function $\mathrm{B}(x,y)$ of two [`ComplexFloat`]s, rounding the real
    /// part of the result with `rm_re` and the imaginary part with `rm_im`. Both numbers are taken
    /// by reference. Two [`Ordering`]s are also returned, indicating whether the real and imaginary
    /// parts of the rounded value are less than, equal to, or greater than those of the exact
    /// value. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the inputs. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m_r,m_i) = \mathrm{B}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\mathrm{B}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\mathrm{B}(x,y))$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\mathrm{B}(x,y))|\rfloor-p+1}$.
    /// - If $\Re(\mathrm{B}(x,y))$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\mathrm{B}(x,y))|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\mathrm{B}(x,y))$ and $m_i$ in place of
    ///   $\Re(\mathrm{B}(x,y))$ and $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::beta_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::beta_prec_round_ref_ref`] instead. If you know you'll be using `Nearest` for
    /// both parts, consider using [`beta`](Beta::beta) instead.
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
    /// let (z, o_re, o_im) = x.beta_round_ref_ref(&y, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.0006792089989+0.09905127902i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.beta_round_ref_ref(&y, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.0006792090062+0.09905127902i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn beta_round_ref_ref(
        &self,
        other: &Self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = max(square_prec_of(self), square_prec_of(other));
        beta_helper(self, other, (prec, prec), (rm_re, rm_im))
    }

    /// Replaces a [`ComplexFloat`] with the beta function $\mathrm{B}(x,y)$ of it and another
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
    /// x \gets \mathrm{B}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\mathrm{B}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\mathrm{B}(x,y))$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\mathrm{B}(x,y))|\rfloor-p+1}$.
    /// - If $\Re(\mathrm{B}(x,y))$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\mathrm{B}(x,y))|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\mathrm{B}(x,y))$ and $m_i$ in place of
    ///   $\Re(\mathrm{B}(x,y))$ and $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::beta_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::beta_prec_round_assign`] instead. If you know you'll be using `Nearest` for
    /// both parts, consider using [`beta_assign`](BetaAssign::beta_assign) instead.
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
    /// let (o_re, o_im) = x.beta_round_assign(y.clone(), Floor, Ceiling);
    /// assert_eq!(x.to_string(), "0.0006792089989+0.09905127902i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.beta_round_assign(y, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "0.0006792090062+0.09905127902i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn beta_round_assign(
        &mut self,
        other: Self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let prec = max(square_prec_of(self), square_prec_of(&other));
        let (z, o_re, o_im) = beta_helper(self, &other, (prec, prec), (rm_re, rm_im));
        *self = z;
        (o_re, o_im)
    }

    /// Replaces a [`ComplexFloat`] with the beta function $\mathrm{B}(x,y)$ of it and another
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
    /// x \gets \mathrm{B}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\mathrm{B}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\mathrm{B}(x,y))$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\mathrm{B}(x,y))|\rfloor-p+1}$.
    /// - If $\Re(\mathrm{B}(x,y))$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\mathrm{B}(x,y))|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\mathrm{B}(x,y))$ and $m_i$ in place of
    ///   $\Re(\mathrm{B}(x,y))$ and $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::beta_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::beta_prec_round_assign_ref`] instead. If you know you'll be using `Nearest`
    /// for both parts, consider using [`beta_assign`](BetaAssign::beta_assign) instead.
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
    /// let (o_re, o_im) = x.beta_round_assign_ref(&y, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "0.0006792089989+0.09905127902i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.beta_round_assign_ref(&y, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "0.0006792090062+0.09905127902i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn beta_round_assign_ref(
        &mut self,
        other: &Self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let prec = max(square_prec_of(self), square_prec_of(other));
        let (z, o_re, o_im) = beta_helper(self, other, (prec, prec), (rm_re, rm_im));
        *self = z;
        (o_re, o_im)
    }
}

impl Beta<Self> for ComplexFloat {
    type Output = Self;

    /// Computes the beta function $\mathrm{B}(x,y)$ of two [`ComplexFloat`]s, rounding both parts
    /// of the result to the nearest value. Both numbers are taken by value.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the inputs. If a part of $\mathrm{B}(x,y)$ is equidistant from two
    /// [`Float`](crate::Float)s with that precision, the one with fewer 1s in its binary expansion
    /// is chosen. See [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y) = \mathrm{B}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\mathrm{B}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\mathrm{B}(x,y))$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\mathrm{B}(x,y))|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\mathrm{B}(x,y))$ in place of
    ///   $\Re(\mathrm{B}(x,y))$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::beta_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::beta_round`]
    /// instead. If you want to specify the output precisions, consider using
    /// [`ComplexFloat::beta_prec`]. If you want both of these things, consider using
    /// [`ComplexFloat::beta_prec_round`].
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
    /// use malachite_base::num::gamma::traits::Beta;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     ComplexFloat::from_str("0.33333333-2.7182818i")
    ///         .unwrap()
    ///         .beta(ComplexFloat::from_str("1.5+0.5i").unwrap())
    ///         .to_string(),
    ///     "0.0006792090062+0.09905127902i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("3.1415927")
    ///         .unwrap()
    ///         .beta(ComplexFloat::from_str("-2.7182818").unwrap())
    ///         .to_string(),
    ///     "-1.041163847"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("3.1415927-0.0i")
    ///         .unwrap()
    ///         .beta(ComplexFloat::from_str("-2.7182818-0.0i").unwrap())
    ///         .to_string(),
    ///     "-1.041163847-0.0i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("-1.000")
    ///         .unwrap()
    ///         .beta(ComplexFloat::from_str("-Infinity").unwrap())
    ///         .to_string(),
    ///     "NaN+NaN*i"
    /// );
    /// ```
    #[inline]
    fn beta(self, other: Self) -> Self {
        self.beta_round(other, Nearest, Nearest).0
    }
}

impl Beta<&Self> for ComplexFloat {
    type Output = Self;

    /// Computes the beta function $\mathrm{B}(x,y)$ of two [`ComplexFloat`]s, rounding both parts
    /// of the result to the nearest value. The first number is taken by value and the second by
    /// reference.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the inputs. If a part of $\mathrm{B}(x,y)$ is equidistant from two
    /// [`Float`](crate::Float)s with that precision, the one with fewer 1s in its binary expansion
    /// is chosen. See [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y) = \mathrm{B}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\mathrm{B}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\mathrm{B}(x,y))$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\mathrm{B}(x,y))|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\mathrm{B}(x,y))$ in place of
    ///   $\Re(\mathrm{B}(x,y))$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::beta_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::beta_round`]
    /// instead. If you want to specify the output precisions, consider using
    /// [`ComplexFloat::beta_prec`]. If you want both of these things, consider using
    /// [`ComplexFloat::beta_prec_round`].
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
    /// use malachite_base::num::gamma::traits::Beta;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     ComplexFloat::from_str("0.33333333-2.7182818i")
    ///         .unwrap()
    ///         .beta(&ComplexFloat::from_str("1.5+0.5i").unwrap())
    ///         .to_string(),
    ///     "0.0006792090062+0.09905127902i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("3.1415927")
    ///         .unwrap()
    ///         .beta(&ComplexFloat::from_str("-2.7182818").unwrap())
    ///         .to_string(),
    ///     "-1.041163847"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("3.1415927-0.0i")
    ///         .unwrap()
    ///         .beta(&ComplexFloat::from_str("-2.7182818-0.0i").unwrap())
    ///         .to_string(),
    ///     "-1.041163847-0.0i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("-1.000")
    ///         .unwrap()
    ///         .beta(&ComplexFloat::from_str("-Infinity").unwrap())
    ///         .to_string(),
    ///     "NaN+NaN*i"
    /// );
    /// ```
    #[inline]
    fn beta(self, other: &Self) -> Self {
        self.beta_round_val_ref(other, Nearest, Nearest).0
    }
}

impl Beta<ComplexFloat> for &ComplexFloat {
    type Output = ComplexFloat;

    /// Computes the beta function $\mathrm{B}(x,y)$ of two [`ComplexFloat`]s, rounding both parts
    /// of the result to the nearest value. The first number is taken by reference and the second by
    /// value.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the inputs. If a part of $\mathrm{B}(x,y)$ is equidistant from two
    /// [`Float`](crate::Float)s with that precision, the one with fewer 1s in its binary expansion
    /// is chosen. See [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y) = \mathrm{B}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\mathrm{B}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\mathrm{B}(x,y))$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\mathrm{B}(x,y))|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\mathrm{B}(x,y))$ in place of
    ///   $\Re(\mathrm{B}(x,y))$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::beta_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::beta_round`]
    /// instead. If you want to specify the output precisions, consider using
    /// [`ComplexFloat::beta_prec`]. If you want both of these things, consider using
    /// [`ComplexFloat::beta_prec_round`].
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
    /// use malachite_base::num::gamma::traits::Beta;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("0.33333333-2.7182818i").unwrap())
    ///         .beta(ComplexFloat::from_str("1.5+0.5i").unwrap())
    ///         .to_string(),
    ///     "0.0006792090062+0.09905127902i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("3.1415927").unwrap())
    ///         .beta(ComplexFloat::from_str("-2.7182818").unwrap())
    ///         .to_string(),
    ///     "-1.041163847"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("3.1415927-0.0i").unwrap())
    ///         .beta(ComplexFloat::from_str("-2.7182818-0.0i").unwrap())
    ///         .to_string(),
    ///     "-1.041163847-0.0i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("-1.000").unwrap())
    ///         .beta(ComplexFloat::from_str("-Infinity").unwrap())
    ///         .to_string(),
    ///     "NaN+NaN*i"
    /// );
    /// ```
    #[inline]
    fn beta(self, other: ComplexFloat) -> ComplexFloat {
        self.beta_round_ref_val(other, Nearest, Nearest).0
    }
}

impl Beta<&ComplexFloat> for &ComplexFloat {
    type Output = ComplexFloat;

    /// Computes the beta function $\mathrm{B}(x,y)$ of two [`ComplexFloat`]s, rounding both parts
    /// of the result to the nearest value. Both numbers are taken by reference.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the inputs. If a part of $\mathrm{B}(x,y)$ is equidistant from two
    /// [`Float`](crate::Float)s with that precision, the one with fewer 1s in its binary expansion
    /// is chosen. See [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y) = \mathrm{B}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\mathrm{B}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\mathrm{B}(x,y))$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\mathrm{B}(x,y))|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\mathrm{B}(x,y))$ in place of
    ///   $\Re(\mathrm{B}(x,y))$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::beta_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::beta_round`]
    /// instead. If you want to specify the output precisions, consider using
    /// [`ComplexFloat::beta_prec`]. If you want both of these things, consider using
    /// [`ComplexFloat::beta_prec_round`].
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
    /// use malachite_base::num::gamma::traits::Beta;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("0.33333333-2.7182818i").unwrap())
    ///         .beta(&ComplexFloat::from_str("1.5+0.5i").unwrap())
    ///         .to_string(),
    ///     "0.0006792090062+0.09905127902i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("3.1415927").unwrap())
    ///         .beta(&ComplexFloat::from_str("-2.7182818").unwrap())
    ///         .to_string(),
    ///     "-1.041163847"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("3.1415927-0.0i").unwrap())
    ///         .beta(&ComplexFloat::from_str("-2.7182818-0.0i").unwrap())
    ///         .to_string(),
    ///     "-1.041163847-0.0i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("-1.000").unwrap())
    ///         .beta(&ComplexFloat::from_str("-Infinity").unwrap())
    ///         .to_string(),
    ///     "NaN+NaN*i"
    /// );
    /// ```
    #[inline]
    fn beta(self, other: &ComplexFloat) -> ComplexFloat {
        self.beta_round_ref_ref(other, Nearest, Nearest).0
    }
}

impl BetaAssign<Self> for ComplexFloat {
    /// Replaces a [`ComplexFloat`] with the beta function $\mathrm{B}(x,y)$ of it and another
    /// [`ComplexFloat`], rounding both parts of the result to the nearest value. The second number
    /// is taken by value.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the inputs. If a part of $\mathrm{B}(x,y)$ is equidistant from two
    /// [`Float`](crate::Float)s with that precision, the one with fewer 1s in its binary expansion
    /// is chosen. See [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets \mathrm{B}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\mathrm{B}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\mathrm{B}(x,y))$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\mathrm{B}(x,y))|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\mathrm{B}(x,y))$ in place of
    ///   $\Re(\mathrm{B}(x,y))$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::beta_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::beta_round_assign`]
    /// instead. If you want to specify the output precisions, consider using
    /// [`ComplexFloat::beta_prec_assign`]. If you want both of these things, consider using
    /// [`ComplexFloat::beta_prec_round_assign`].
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
    /// use malachite_base::num::gamma::traits::BetaAssign;
    /// use malachite_float::ComplexFloat;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// x.beta_assign(ComplexFloat::from_str("1.5+0.5i").unwrap());
    /// assert_eq!(x.to_string(), "0.0006792090062+0.09905127902i");
    /// ```
    #[inline]
    fn beta_assign(&mut self, other: Self) {
        self.beta_round_assign(other, Nearest, Nearest);
    }
}

impl BetaAssign<&Self> for ComplexFloat {
    /// Replaces a [`ComplexFloat`] with the beta function $\mathrm{B}(x,y)$ of it and another
    /// [`ComplexFloat`], rounding both parts of the result to the nearest value. The second number
    /// is taken by reference.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the inputs. If a part of $\mathrm{B}(x,y)$ is equidistant from two
    /// [`Float`](crate::Float)s with that precision, the one with fewer 1s in its binary expansion
    /// is chosen. See [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets \mathrm{B}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\mathrm{B}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\mathrm{B}(x,y))$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\mathrm{B}(x,y))|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\mathrm{B}(x,y))$ in place of
    ///   $\Re(\mathrm{B}(x,y))$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::beta_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::beta_round_assign`]
    /// instead. If you want to specify the output precisions, consider using
    /// [`ComplexFloat::beta_prec_assign`]. If you want both of these things, consider using
    /// [`ComplexFloat::beta_prec_round_assign`].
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
    /// use malachite_base::num::gamma::traits::BetaAssign;
    /// use malachite_float::ComplexFloat;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// x.beta_assign(&ComplexFloat::from_str("1.5+0.5i").unwrap());
    /// assert_eq!(x.to_string(), "0.0006792090062+0.09905127902i");
    /// ```
    #[inline]
    fn beta_assign(&mut self, other: &Self) {
        self.beta_round_assign_ref(other, Nearest, Nearest);
    }
}
