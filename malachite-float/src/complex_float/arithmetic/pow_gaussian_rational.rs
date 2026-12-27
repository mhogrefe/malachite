// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::ComplexFloat;
use crate::complex_float::arithmetic::pow::{ComplexOperand, pow_helper};
use crate::complex_float::arithmetic::square::square_prec_of;
use core::cmp::Ordering;
use malachite_base::num::arithmetic::traits::{Pow, PowAssign};
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_q::gaussian_rational::GaussianRational;

impl ComplexFloat {
    /// Raises a [`ComplexFloat`] to the power of a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), rounding each part
    /// of the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`. Both numbers are taken by value. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded power are less
    /// than, equal to, or greater than those of the exact power. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p_r,p_i,m_r,m_i) = x^y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x^y)|\rfloor-p_r+1}$.
    /// - If $\Re(x^y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x^y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^y)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x^y)$, $p_r$, and $m_r$.
    ///
    /// The rational number is not rounded first, so each part of the result is rounded only once.
    ///
    /// The power is the principal value, whose branch cut, as a function of $x$, is the negative
    /// real axis.
    ///
    /// The special cases are those of [`ComplexFloat::pow_prec_round`], but the signs of zeros
    /// differ: a zero part of a `GaussianRational` is exact, not a tiny number, so it doesn't
    /// affect the sign of a zero part of the power.
    ///
    /// Each part may overflow or underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::pow_gaussian_rational_prec`] instead. If you want both parts to have the
    /// precision of the most precise part of `self`, consider using
    /// [`ComplexFloat::pow_gaussian_rational_round`] instead. If both of these things are true,
    /// consider using [`pow`](Pow::pow) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m, e) = O((n+m+e)^{3/2} \log (n+m+e) \log\log (n+m+e))$
    ///
    /// $M(n, m, e) = O((n+m+e) \log (n+m+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self`, $m$ is the maximum number of
    /// significant bits of the numerators and denominators of the parts of `other`, and $e$ is the
    /// maximum of the exponents of the parts of $y\ln x$ (0 if they are negative). If the power, or
    /// a part of it, is rational and $y$ is large, it may have to be computed exactly, which takes
    /// more time.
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
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     x.clone()
    ///         .pow_gaussian_rational_prec_round(y.clone(), 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "1.56-0.57224655i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.pow_gaussian_rational_prec_round(y, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "1.6228638-0.562i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn pow_gaussian_rational_prec_round(
        self,
        other: GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        pow_helper(
            &ComplexOperand::Float(&self),
            &ComplexOperand::Rational(&other),
            (prec_re, prec_im),
            (rm_re, rm_im),
        )
    }

    /// Raises a [`ComplexFloat`] to the power of a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), rounding each part
    /// of the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`. The first number is taken by value and the second by reference.
    /// Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded power are less than, equal to, or greater than those of the exact power. Whenever a
    /// part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p_r,p_i,m_r,m_i) = x^y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x^y)|\rfloor-p_r+1}$.
    /// - If $\Re(x^y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x^y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^y)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x^y)$, $p_r$, and $m_r$.
    ///
    /// The rational number is not rounded first, so each part of the result is rounded only once.
    ///
    /// The power is the principal value, whose branch cut, as a function of $x$, is the negative
    /// real axis.
    ///
    /// The special cases are those of [`ComplexFloat::pow_prec_round`], but the signs of zeros
    /// differ: a zero part of a `GaussianRational` is exact, not a tiny number, so it doesn't
    /// affect the sign of a zero part of the power.
    ///
    /// Each part may overflow or underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::pow_gaussian_rational_prec_val_ref`] instead. If you want both parts to have
    /// the precision of the most precise part of `self`, consider using
    /// [`ComplexFloat::pow_gaussian_rational_round_val_ref`] instead. If both of these things are
    /// true, consider using [`pow`](Pow::pow) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m, e) = O((n+m+e)^{3/2} \log (n+m+e) \log\log (n+m+e))$
    ///
    /// $M(n, m, e) = O((n+m+e) \log (n+m+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self`, $m$ is the maximum number of
    /// significant bits of the numerators and denominators of the parts of `other`, and $e$ is the
    /// maximum of the exponents of the parts of $y\ln x$ (0 if they are negative). If the power, or
    /// a part of it, is rational and $y$ is large, it may have to be computed exactly, which takes
    /// more time.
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
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ///
    /// let (z, o_re, o_im) = x
    ///     .clone()
    ///     .pow_gaussian_rational_prec_round_val_ref(&y, 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "1.56-0.57224655i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) =
    ///     x.pow_gaussian_rational_prec_round_val_ref(&y, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "1.6228638-0.562i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn pow_gaussian_rational_prec_round_val_ref(
        self,
        other: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        pow_helper(
            &ComplexOperand::Float(&self),
            &ComplexOperand::Rational(other),
            (prec_re, prec_im),
            (rm_re, rm_im),
        )
    }

    /// Raises a [`ComplexFloat`] to the power of a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), rounding each part
    /// of the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`. The first number is taken by reference and the second by value.
    /// Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded power are less than, equal to, or greater than those of the exact power. Whenever a
    /// part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p_r,p_i,m_r,m_i) = x^y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x^y)|\rfloor-p_r+1}$.
    /// - If $\Re(x^y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x^y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^y)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x^y)$, $p_r$, and $m_r$.
    ///
    /// The rational number is not rounded first, so each part of the result is rounded only once.
    ///
    /// The power is the principal value, whose branch cut, as a function of $x$, is the negative
    /// real axis.
    ///
    /// The special cases are those of [`ComplexFloat::pow_prec_round`], but the signs of zeros
    /// differ: a zero part of a `GaussianRational` is exact, not a tiny number, so it doesn't
    /// affect the sign of a zero part of the power.
    ///
    /// Each part may overflow or underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::pow_gaussian_rational_prec_ref_val`] instead. If you want both parts to have
    /// the precision of the most precise part of `self`, consider using
    /// [`ComplexFloat::pow_gaussian_rational_round_ref_val`] instead. If both of these things are
    /// true, consider using [`pow`](Pow::pow) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m, e) = O((n+m+e)^{3/2} \log (n+m+e) \log\log (n+m+e))$
    ///
    /// $M(n, m, e) = O((n+m+e) \log (n+m+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self`, $m$ is the maximum number of
    /// significant bits of the numerators and denominators of the parts of `other`, and $e$ is the
    /// maximum of the exponents of the parts of $y\ln x$ (0 if they are negative). If the power, or
    /// a part of it, is rational and $y$ is large, it may have to be computed exactly, which takes
    /// more time.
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
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     x.pow_gaussian_rational_prec_round_ref_val(y.clone(), 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "1.56-0.57224655i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) =
    ///     x.pow_gaussian_rational_prec_round_ref_val(y, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "1.6228638-0.562i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn pow_gaussian_rational_prec_round_ref_val(
        &self,
        other: GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        pow_helper(
            &ComplexOperand::Float(self),
            &ComplexOperand::Rational(&other),
            (prec_re, prec_im),
            (rm_re, rm_im),
        )
    }

    /// Raises a [`ComplexFloat`] to the power of a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), rounding each part
    /// of the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`. Both numbers are taken by reference. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded power are less
    /// than, equal to, or greater than those of the exact power. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p_r,p_i,m_r,m_i) = x^y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x^y)|\rfloor-p_r+1}$.
    /// - If $\Re(x^y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x^y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^y)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x^y)$, $p_r$, and $m_r$.
    ///
    /// The rational number is not rounded first, so each part of the result is rounded only once.
    ///
    /// The power is the principal value, whose branch cut, as a function of $x$, is the negative
    /// real axis.
    ///
    /// The special cases are those of [`ComplexFloat::pow_prec_round`], but the signs of zeros
    /// differ: a zero part of a `GaussianRational` is exact, not a tiny number, so it doesn't
    /// affect the sign of a zero part of the power.
    ///
    /// Each part may overflow or underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::pow_gaussian_rational_prec_ref_ref`] instead. If you want both parts to have
    /// the precision of the most precise part of `self`, consider using
    /// [`ComplexFloat::pow_gaussian_rational_round_ref_ref`] instead. If both of these things are
    /// true, consider using [`pow`](Pow::pow) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m, e) = O((n+m+e)^{3/2} \log (n+m+e) \log\log (n+m+e))$
    ///
    /// $M(n, m, e) = O((n+m+e) \log (n+m+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self`, $m$ is the maximum number of
    /// significant bits of the numerators and denominators of the parts of `other`, and $e$ is the
    /// maximum of the exponents of the parts of $y\ln x$ (0 if they are negative). If the power, or
    /// a part of it, is rational and $y$ is large, it may have to be computed exactly, which takes
    /// more time.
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
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ///
    /// let (z, o_re, o_im) = x.pow_gaussian_rational_prec_round_ref_ref(&y, 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "1.56-0.57224655i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) =
    ///     x.pow_gaussian_rational_prec_round_ref_ref(&y, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "1.6228638-0.562i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn pow_gaussian_rational_prec_round_ref_ref(
        &self,
        other: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        pow_helper(
            &ComplexOperand::Float(self),
            &ComplexOperand::Rational(other),
            (prec_re, prec_im),
            (rm_re, rm_im),
        )
    }

    /// Raises a [`ComplexFloat`] to the power of a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational) in place, rounding
    /// each part of the result: the real part to `prec_re` bits with `rm_re`, and the imaginary
    /// part to `prec_im` bits with `rm_im`. The [`GaussianRational`] is taken by value. Two
    /// [`Ordering`]s are returned, indicating whether the real and imaginary parts of the rounded
    /// power are less than, equal to, or greater than those of the exact power. Whenever a part of
    /// the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets x^y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x^y)|\rfloor-p_r+1}$.
    /// - If $\Re(x^y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x^y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^y)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x^y)$, $p_r$, and $m_r$.
    ///
    /// See [`ComplexFloat::pow_gaussian_rational_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::pow_gaussian_rational_prec_assign`] instead. If you want both parts to have
    /// the precision of the most precise part of `self`, consider using
    /// [`ComplexFloat::pow_gaussian_rational_round_assign`] instead. If both of these things are
    /// true, consider using [`pow_assign`](PowAssign::pow_assign) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m, e) = O((n+m+e)^{3/2} \log (n+m+e) \log\log (n+m+e))$
    ///
    /// $M(n, m, e) = O((n+m+e) \log (n+m+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self`, $m$ is the maximum number of
    /// significant bits of the numerators and denominators of the parts of `other`, and $e$ is the
    /// maximum of the exponents of the parts of $y\ln x$ (0 if they are negative). If the power, or
    /// a part of it, is rational and $y$ is large, it may have to be computed exactly, which takes
    /// more time.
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
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) =
    ///     x.pow_gaussian_rational_prec_round_assign(y.clone(), 5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "1.56-0.57224655i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.pow_gaussian_rational_prec_round_assign(y, 20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "1.6228638-0.562i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn pow_gaussian_rational_prec_round_assign(
        &mut self,
        other: GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let (z, o_re, o_im) = pow_helper(
            &ComplexOperand::Float(self),
            &ComplexOperand::Rational(&other),
            (prec_re, prec_im),
            (rm_re, rm_im),
        );
        *self = z;
        (o_re, o_im)
    }

    /// Raises a [`ComplexFloat`] to the power of a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational) in place, rounding
    /// each part of the result: the real part to `prec_re` bits with `rm_re`, and the imaginary
    /// part to `prec_im` bits with `rm_im`. The [`GaussianRational`] is taken by reference. Two
    /// [`Ordering`]s are returned, indicating whether the real and imaginary parts of the rounded
    /// power are less than, equal to, or greater than those of the exact power. Whenever a part of
    /// the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets x^y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x^y)|\rfloor-p_r+1}$.
    /// - If $\Re(x^y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x^y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^y)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x^y)$, $p_r$, and $m_r$.
    ///
    /// See [`ComplexFloat::pow_gaussian_rational_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::pow_gaussian_rational_prec_assign_ref`] instead. If you want both parts to
    /// have the precision of the most precise part of `self`, consider using
    /// [`ComplexFloat::pow_gaussian_rational_round_assign_ref`] instead. If both of these things
    /// are true, consider using [`pow_assign`](PowAssign::pow_assign) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m, e) = O((n+m+e)^{3/2} \log (n+m+e) \log\log (n+m+e))$
    ///
    /// $M(n, m, e) = O((n+m+e) \log (n+m+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self`, $m$ is the maximum number of
    /// significant bits of the numerators and denominators of the parts of `other`, and $e$ is the
    /// maximum of the exponents of the parts of $y\ln x$ (0 if they are negative). If the power, or
    /// a part of it, is rational and $y$ is large, it may have to be computed exactly, which takes
    /// more time.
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
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.pow_gaussian_rational_prec_round_assign_ref(&y, 5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "1.56-0.57224655i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) =
    ///     x.pow_gaussian_rational_prec_round_assign_ref(&y, 20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "1.6228638-0.562i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn pow_gaussian_rational_prec_round_assign_ref(
        &mut self,
        other: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let (z, o_re, o_im) = pow_helper(
            &ComplexOperand::Float(self),
            &ComplexOperand::Rational(other),
            (prec_re, prec_im),
            (rm_re, rm_im),
        );
        *self = z;
        (o_re, o_im)
    }

    /// Raises a [`ComplexFloat`] to the power of a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), rounding the real
    /// part of the result to the nearest value with `prec_re` bits, and the imaginary part to the
    /// nearest value with `prec_im` bits. Both numbers are taken by value. Two [`Ordering`]s are
    /// also returned, indicating whether the real and imaginary parts of the rounded power are less
    /// than, equal to, or greater than those of the exact power. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part of the power is equidistant from two values with the specified precision, the one
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p_r,p_i) = x^y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x^y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^y)$ and $p_i$ in place of $\Re(x^y)$ and
    ///   $p_r$.
    ///
    /// See [`ComplexFloat::pow_gaussian_rational_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::pow_gaussian_rational_prec_round`] instead. If you want both parts to have
    /// the precision of the most precise part of `self`, consider using [`pow`](Pow::pow) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m, e) = O((n+m+e)^{3/2} \log (n+m+e) \log\log (n+m+e))$
    ///
    /// $M(n, m, e) = O((n+m+e) \log (n+m+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self`, $m$ is the maximum number of
    /// significant bits of the numerators and denominators of the parts of `other`, and $e$ is the
    /// maximum of the exponents of the parts of $y\ln x$ (0 if they are negative). If the power, or
    /// a part of it, is rational and $y$ is large, it may have to be computed exactly, which takes
    /// more time.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().pow_gaussian_rational_prec(y.clone(), 5, 20);
    /// assert_eq!(z.to_string(), "1.62-0.57224751i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = x.pow_gaussian_rational_prec(y, 20, 5);
    /// assert_eq!(z.to_string(), "1.6228638-0.562i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn pow_gaussian_rational_prec(
        self,
        other: GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        pow_helper(
            &ComplexOperand::Float(&self),
            &ComplexOperand::Rational(&other),
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }

    /// Raises a [`ComplexFloat`] to the power of a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), rounding the real
    /// part of the result to the nearest value with `prec_re` bits, and the imaginary part to the
    /// nearest value with `prec_im` bits. The first number is taken by value and the second by
    /// reference. Two [`Ordering`]s are also returned, indicating whether the real and imaginary
    /// parts of the rounded power are less than, equal to, or greater than those of the exact
    /// power. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part of the power is equidistant from two values with the specified precision, the one
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p_r,p_i) = x^y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x^y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^y)$ and $p_i$ in place of $\Re(x^y)$ and
    ///   $p_r$.
    ///
    /// See [`ComplexFloat::pow_gaussian_rational_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::pow_gaussian_rational_prec_round_val_ref`] instead. If you want both parts
    /// to have the precision of the most precise part of `self`, consider using [`pow`](Pow::pow)
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m, e) = O((n+m+e)^{3/2} \log (n+m+e) \log\log (n+m+e))$
    ///
    /// $M(n, m, e) = O((n+m+e) \log (n+m+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self`, $m$ is the maximum number of
    /// significant bits of the numerators and denominators of the parts of `other`, and $e$ is the
    /// maximum of the exponents of the parts of $y\ln x$ (0 if they are negative). If the power, or
    /// a part of it, is rational and $y$ is large, it may have to be computed exactly, which takes
    /// more time.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().pow_gaussian_rational_prec_val_ref(&y, 5, 20);
    /// assert_eq!(z.to_string(), "1.62-0.57224751i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = x.pow_gaussian_rational_prec_val_ref(&y, 20, 5);
    /// assert_eq!(z.to_string(), "1.6228638-0.562i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn pow_gaussian_rational_prec_val_ref(
        self,
        other: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        pow_helper(
            &ComplexOperand::Float(&self),
            &ComplexOperand::Rational(other),
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }

    /// Raises a [`ComplexFloat`] to the power of a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), rounding the real
    /// part of the result to the nearest value with `prec_re` bits, and the imaginary part to the
    /// nearest value with `prec_im` bits. The first number is taken by reference and the second by
    /// value. Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts
    /// of the rounded power are less than, equal to, or greater than those of the exact power.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part of the power is equidistant from two values with the specified precision, the one
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p_r,p_i) = x^y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x^y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^y)$ and $p_i$ in place of $\Re(x^y)$ and
    ///   $p_r$.
    ///
    /// See [`ComplexFloat::pow_gaussian_rational_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::pow_gaussian_rational_prec_round_ref_val`] instead. If you want both parts
    /// to have the precision of the most precise part of `self`, consider using [`pow`](Pow::pow)
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m, e) = O((n+m+e)^{3/2} \log (n+m+e) \log\log (n+m+e))$
    ///
    /// $M(n, m, e) = O((n+m+e) \log (n+m+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self`, $m$ is the maximum number of
    /// significant bits of the numerators and denominators of the parts of `other`, and $e$ is the
    /// maximum of the exponents of the parts of $y\ln x$ (0 if they are negative). If the power, or
    /// a part of it, is rational and $y$ is large, it may have to be computed exactly, which takes
    /// more time.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ///
    /// let (z, o_re, o_im) = x.pow_gaussian_rational_prec_ref_val(y.clone(), 5, 20);
    /// assert_eq!(z.to_string(), "1.62-0.57224751i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = x.pow_gaussian_rational_prec_ref_val(y, 20, 5);
    /// assert_eq!(z.to_string(), "1.6228638-0.562i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn pow_gaussian_rational_prec_ref_val(
        &self,
        other: GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        pow_helper(
            &ComplexOperand::Float(self),
            &ComplexOperand::Rational(&other),
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }

    /// Raises a [`ComplexFloat`] to the power of a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), rounding the real
    /// part of the result to the nearest value with `prec_re` bits, and the imaginary part to the
    /// nearest value with `prec_im` bits. Both numbers are taken by reference. Two [`Ordering`]s
    /// are also returned, indicating whether the real and imaginary parts of the rounded power are
    /// less than, equal to, or greater than those of the exact power. Whenever a part of the result
    /// is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part of the power is equidistant from two values with the specified precision, the one
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p_r,p_i) = x^y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x^y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^y)$ and $p_i$ in place of $\Re(x^y)$ and
    ///   $p_r$.
    ///
    /// See [`ComplexFloat::pow_gaussian_rational_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::pow_gaussian_rational_prec_round_ref_ref`] instead. If you want both parts
    /// to have the precision of the most precise part of `self`, consider using [`pow`](Pow::pow)
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m, e) = O((n+m+e)^{3/2} \log (n+m+e) \log\log (n+m+e))$
    ///
    /// $M(n, m, e) = O((n+m+e) \log (n+m+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self`, $m$ is the maximum number of
    /// significant bits of the numerators and denominators of the parts of `other`, and $e$ is the
    /// maximum of the exponents of the parts of $y\ln x$ (0 if they are negative). If the power, or
    /// a part of it, is rational and $y$ is large, it may have to be computed exactly, which takes
    /// more time.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ///
    /// let (z, o_re, o_im) = x.pow_gaussian_rational_prec_ref_ref(&y, 5, 20);
    /// assert_eq!(z.to_string(), "1.62-0.57224751i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = x.pow_gaussian_rational_prec_ref_ref(&y, 20, 5);
    /// assert_eq!(z.to_string(), "1.6228638-0.562i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn pow_gaussian_rational_prec_ref_ref(
        &self,
        other: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        pow_helper(
            &ComplexOperand::Float(self),
            &ComplexOperand::Rational(other),
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }

    /// Raises a [`ComplexFloat`] to the power of a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational) in place, rounding
    /// the real part of the result to the nearest value with `prec_re` bits, and the imaginary part
    /// to the nearest value with `prec_im` bits. The [`GaussianRational`] is taken by value. Two
    /// [`Ordering`]s are returned, indicating whether the real and imaginary parts of the rounded
    /// power are less than, equal to, or greater than those of the exact power. Whenever a part of
    /// the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part of the power is equidistant from two values with the specified precision, the one
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets x^y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x^y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^y)$ and $p_i$ in place of $\Re(x^y)$ and
    ///   $p_r$.
    ///
    /// See [`ComplexFloat::pow_gaussian_rational_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::pow_gaussian_rational_prec_round_assign`] instead. If you want both parts to
    /// have the precision of the most precise part of `self`, consider using
    /// [`pow_assign`](PowAssign::pow_assign) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m, e) = O((n+m+e)^{3/2} \log (n+m+e) \log\log (n+m+e))$
    ///
    /// $M(n, m, e) = O((n+m+e) \log (n+m+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self`, $m$ is the maximum number of
    /// significant bits of the numerators and denominators of the parts of `other`, and $e$ is the
    /// maximum of the exponents of the parts of $y\ln x$ (0 if they are negative). If the power, or
    /// a part of it, is rational and $y$ is large, it may have to be computed exactly, which takes
    /// more time.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.pow_gaussian_rational_prec_assign(y.clone(), 5, 20);
    /// assert_eq!(x.to_string(), "1.62-0.57224751i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.pow_gaussian_rational_prec_assign(y, 20, 5);
    /// assert_eq!(x.to_string(), "1.6228638-0.562i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn pow_gaussian_rational_prec_assign(
        &mut self,
        other: GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        let (z, o_re, o_im) = pow_helper(
            &ComplexOperand::Float(self),
            &ComplexOperand::Rational(&other),
            (prec_re, prec_im),
            (Nearest, Nearest),
        );
        *self = z;
        (o_re, o_im)
    }

    /// Raises a [`ComplexFloat`] to the power of a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational) in place, rounding
    /// the real part of the result to the nearest value with `prec_re` bits, and the imaginary part
    /// to the nearest value with `prec_im` bits. The [`GaussianRational`] is taken by reference.
    /// Two [`Ordering`]s are returned, indicating whether the real and imaginary parts of the
    /// rounded power are less than, equal to, or greater than those of the exact power. Whenever a
    /// part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part of the power is equidistant from two values with the specified precision, the one
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets x^y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x^y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^y)$ and $p_i$ in place of $\Re(x^y)$ and
    ///   $p_r$.
    ///
    /// See [`ComplexFloat::pow_gaussian_rational_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::pow_gaussian_rational_prec_round_assign_ref`] instead. If you want both
    /// parts to have the precision of the most precise part of `self`, consider using
    /// [`pow_assign`](PowAssign::pow_assign) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m, e) = O((n+m+e)^{3/2} \log (n+m+e) \log\log (n+m+e))$
    ///
    /// $M(n, m, e) = O((n+m+e) \log (n+m+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self`, $m$ is the maximum number of
    /// significant bits of the numerators and denominators of the parts of `other`, and $e$ is the
    /// maximum of the exponents of the parts of $y\ln x$ (0 if they are negative). If the power, or
    /// a part of it, is rational and $y$ is large, it may have to be computed exactly, which takes
    /// more time.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.pow_gaussian_rational_prec_assign_ref(&y, 5, 20);
    /// assert_eq!(x.to_string(), "1.62-0.57224751i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.pow_gaussian_rational_prec_assign_ref(&y, 20, 5);
    /// assert_eq!(x.to_string(), "1.6228638-0.562i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn pow_gaussian_rational_prec_assign_ref(
        &mut self,
        other: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        let (z, o_re, o_im) = pow_helper(
            &ComplexOperand::Float(self),
            &ComplexOperand::Rational(other),
            (prec_re, prec_im),
            (Nearest, Nearest),
        );
        *self = z;
        (o_re, o_im)
    }

    /// Raises a [`ComplexFloat`] to the power of a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), rounding the real
    /// part of the result with `rm_re` and the imaginary part with `rm_im`. Both numbers are taken
    /// by value. Two [`Ordering`]s are also returned, indicating whether the real and imaginary
    /// parts of the rounded power are less than, equal to, or greater than those of the exact
    /// power. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of `self`. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m_r,m_i) = x^y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x^y)|\rfloor-p+1}$.
    /// - If $\Re(x^y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x^y)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^y)$ and $m_i$ in place of $\Re(x^y)$ and
    ///   $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::pow_gaussian_rational_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::pow_gaussian_rational_prec_round`] instead. If you know you'll be using
    /// `Nearest` for both parts, consider using [`pow`](Pow::pow) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m, e) = O((n+m+e)^{3/2} \log (n+m+e) \log\log (n+m+e))$
    ///
    /// $M(n, m, e) = O((n+m+e) \log (n+m+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum number of significant bits
    /// of the parts of `self`, $m$ is the maximum number of significant bits of the numerators and
    /// denominators of the parts of `other`, and $e$ is the maximum of the exponents of the parts
    /// of $y\ln x$ (0 if they are negative). If the power, or a part of it, is rational and $y$ is
    /// large, it may have to be computed exactly, which takes more time.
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
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ///
    /// let (z, o_re, o_im) = x
    ///     .clone()
    ///     .pow_gaussian_rational_round(y.clone(), Floor, Ceiling);
    /// assert_eq!(z.to_string(), "1.622863516-0.5722470507i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.pow_gaussian_rational_round(y, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "1.622863531-0.5722470507i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn pow_gaussian_rational_round(
        self,
        other: GaussianRational,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = square_prec_of(&self);
        pow_helper(
            &ComplexOperand::Float(&self),
            &ComplexOperand::Rational(&other),
            (prec, prec),
            (rm_re, rm_im),
        )
    }

    /// Raises a [`ComplexFloat`] to the power of a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), rounding the real
    /// part of the result with `rm_re` and the imaginary part with `rm_im`. The first number is
    /// taken by value and the second by reference. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded power are less than, equal to, or
    /// greater than those of the exact power. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of `self`. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m_r,m_i) = x^y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x^y)|\rfloor-p+1}$.
    /// - If $\Re(x^y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x^y)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^y)$ and $m_i$ in place of $\Re(x^y)$ and
    ///   $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::pow_gaussian_rational_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::pow_gaussian_rational_prec_round_val_ref`] instead. If you know you'll be
    /// using `Nearest` for both parts, consider using [`pow`](Pow::pow) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m, e) = O((n+m+e)^{3/2} \log (n+m+e) \log\log (n+m+e))$
    ///
    /// $M(n, m, e) = O((n+m+e) \log (n+m+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum number of significant bits
    /// of the parts of `self`, $m$ is the maximum number of significant bits of the numerators and
    /// denominators of the parts of `other`, and $e$ is the maximum of the exponents of the parts
    /// of $y\ln x$ (0 if they are negative). If the power, or a part of it, is rational and $y$ is
    /// large, it may have to be computed exactly, which takes more time.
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
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ///
    /// let (z, o_re, o_im) = x
    ///     .clone()
    ///     .pow_gaussian_rational_round_val_ref(&y, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "1.622863516-0.5722470507i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.pow_gaussian_rational_round_val_ref(&y, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "1.622863531-0.5722470507i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn pow_gaussian_rational_round_val_ref(
        self,
        other: &GaussianRational,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = square_prec_of(&self);
        pow_helper(
            &ComplexOperand::Float(&self),
            &ComplexOperand::Rational(other),
            (prec, prec),
            (rm_re, rm_im),
        )
    }

    /// Raises a [`ComplexFloat`] to the power of a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), rounding the real
    /// part of the result with `rm_re` and the imaginary part with `rm_im`. The first number is
    /// taken by reference and the second by value. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded power are less than, equal to, or
    /// greater than those of the exact power. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of `self`. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m_r,m_i) = x^y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x^y)|\rfloor-p+1}$.
    /// - If $\Re(x^y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x^y)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^y)$ and $m_i$ in place of $\Re(x^y)$ and
    ///   $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::pow_gaussian_rational_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::pow_gaussian_rational_prec_round_ref_val`] instead. If you know you'll be
    /// using `Nearest` for both parts, consider using [`pow`](Pow::pow) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m, e) = O((n+m+e)^{3/2} \log (n+m+e) \log\log (n+m+e))$
    ///
    /// $M(n, m, e) = O((n+m+e) \log (n+m+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum number of significant bits
    /// of the parts of `self`, $m$ is the maximum number of significant bits of the numerators and
    /// denominators of the parts of `other`, and $e$ is the maximum of the exponents of the parts
    /// of $y\ln x$ (0 if they are negative). If the power, or a part of it, is rational and $y$ is
    /// large, it may have to be computed exactly, which takes more time.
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
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ///
    /// let (z, o_re, o_im) = x.pow_gaussian_rational_round_ref_val(y.clone(), Floor, Ceiling);
    /// assert_eq!(z.to_string(), "1.622863516-0.5722470507i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.pow_gaussian_rational_round_ref_val(y, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "1.622863531-0.5722470507i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn pow_gaussian_rational_round_ref_val(
        &self,
        other: GaussianRational,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = square_prec_of(self);
        pow_helper(
            &ComplexOperand::Float(self),
            &ComplexOperand::Rational(&other),
            (prec, prec),
            (rm_re, rm_im),
        )
    }

    /// Raises a [`ComplexFloat`] to the power of a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), rounding the real
    /// part of the result with `rm_re` and the imaginary part with `rm_im`. Both numbers are taken
    /// by reference. Two [`Ordering`]s are also returned, indicating whether the real and imaginary
    /// parts of the rounded power are less than, equal to, or greater than those of the exact
    /// power. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of `self`. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m_r,m_i) = x^y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x^y)|\rfloor-p+1}$.
    /// - If $\Re(x^y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x^y)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^y)$ and $m_i$ in place of $\Re(x^y)$ and
    ///   $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::pow_gaussian_rational_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::pow_gaussian_rational_prec_round_ref_ref`] instead. If you know you'll be
    /// using `Nearest` for both parts, consider using [`pow`](Pow::pow) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m, e) = O((n+m+e)^{3/2} \log (n+m+e) \log\log (n+m+e))$
    ///
    /// $M(n, m, e) = O((n+m+e) \log (n+m+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum number of significant bits
    /// of the parts of `self`, $m$ is the maximum number of significant bits of the numerators and
    /// denominators of the parts of `other`, and $e$ is the maximum of the exponents of the parts
    /// of $y\ln x$ (0 if they are negative). If the power, or a part of it, is rational and $y$ is
    /// large, it may have to be computed exactly, which takes more time.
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
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ///
    /// let (z, o_re, o_im) = x.pow_gaussian_rational_round_ref_ref(&y, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "1.622863516-0.5722470507i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.pow_gaussian_rational_round_ref_ref(&y, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "1.622863531-0.5722470507i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn pow_gaussian_rational_round_ref_ref(
        &self,
        other: &GaussianRational,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = square_prec_of(self);
        pow_helper(
            &ComplexOperand::Float(self),
            &ComplexOperand::Rational(other),
            (prec, prec),
            (rm_re, rm_im),
        )
    }

    /// Raises a [`ComplexFloat`] to the power of a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational) in place, rounding
    /// the real part of the result with `rm_re` and the imaginary part with `rm_im`. The
    /// [`GaussianRational`] is taken by value. Two [`Ordering`]s are returned, indicating whether
    /// the real and imaginary parts of the rounded power are less than, equal to, or greater than
    /// those of the exact power. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of `self`. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets x^y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x^y)|\rfloor-p+1}$.
    /// - If $\Re(x^y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x^y)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^y)$ and $m_i$ in place of $\Re(x^y)$ and
    ///   $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::pow_gaussian_rational_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::pow_gaussian_rational_prec_round_assign`] instead. If you know you'll be
    /// using `Nearest` for both parts, consider using [`pow_assign`](PowAssign::pow_assign)
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m, e) = O((n+m+e)^{3/2} \log (n+m+e) \log\log (n+m+e))$
    ///
    /// $M(n, m, e) = O((n+m+e) \log (n+m+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum number of significant bits
    /// of the parts of `self`, $m$ is the maximum number of significant bits of the numerators and
    /// denominators of the parts of `other`, and $e$ is the maximum of the exponents of the parts
    /// of $y\ln x$ (0 if they are negative). If the power, or a part of it, is rational and $y$ is
    /// large, it may have to be computed exactly, which takes more time.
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
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.pow_gaussian_rational_round_assign(y.clone(), Floor, Ceiling);
    /// assert_eq!(x.to_string(), "1.622863516-0.5722470507i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.pow_gaussian_rational_round_assign(y, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "1.622863531-0.5722470507i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn pow_gaussian_rational_round_assign(
        &mut self,
        other: GaussianRational,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let prec = square_prec_of(self);
        let (z, o_re, o_im) = pow_helper(
            &ComplexOperand::Float(self),
            &ComplexOperand::Rational(&other),
            (prec, prec),
            (rm_re, rm_im),
        );
        *self = z;
        (o_re, o_im)
    }

    /// Raises a [`ComplexFloat`] to the power of a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational) in place, rounding
    /// the real part of the result with `rm_re` and the imaginary part with `rm_im`. The
    /// [`GaussianRational`] is taken by reference. Two [`Ordering`]s are returned, indicating
    /// whether the real and imaginary parts of the rounded power are less than, equal to, or
    /// greater than those of the exact power. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of `self`. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets x^y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x^y)|\rfloor-p+1}$.
    /// - If $\Re(x^y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x^y)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^y)$ and $m_i$ in place of $\Re(x^y)$ and
    ///   $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::pow_gaussian_rational_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::pow_gaussian_rational_prec_round_assign_ref`] instead. If you know you'll be
    /// using `Nearest` for both parts, consider using [`pow_assign`](PowAssign::pow_assign)
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m, e) = O((n+m+e)^{3/2} \log (n+m+e) \log\log (n+m+e))$
    ///
    /// $M(n, m, e) = O((n+m+e) \log (n+m+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum number of significant bits
    /// of the parts of `self`, $m$ is the maximum number of significant bits of the numerators and
    /// denominators of the parts of `other`, and $e$ is the maximum of the exponents of the parts
    /// of $y\ln x$ (0 if they are negative). If the power, or a part of it, is rational and $y$ is
    /// large, it may have to be computed exactly, which takes more time.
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
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.pow_gaussian_rational_round_assign_ref(&y, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "1.622863516-0.5722470507i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.pow_gaussian_rational_round_assign_ref(&y, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "1.622863531-0.5722470507i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn pow_gaussian_rational_round_assign_ref(
        &mut self,
        other: &GaussianRational,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let prec = square_prec_of(self);
        let (z, o_re, o_im) = pow_helper(
            &ComplexOperand::Float(self),
            &ComplexOperand::Rational(other),
            (prec, prec),
            (rm_re, rm_im),
        );
        *self = z;
        (o_re, o_im)
    }
}

impl Pow<GaussianRational> for ComplexFloat {
    type Output = Self;

    /// Raises a [`ComplexFloat`] to the power of a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), rounding both parts
    /// of the result to the nearest value. Both numbers are taken by value.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the [`ComplexFloat`]. If a part of the power is equidistant from two
    /// [`Float`](crate::Float)s with that precision, the one with fewer 1s in its binary expansion
    /// is chosen. See [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y) = x^y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x^y)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^y)$ in place of $\Re(x^y)$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::pow_gaussian_rational_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::pow_gaussian_rational_round`] instead. If you want to specify the output
    /// precisions, consider using [`ComplexFloat::pow_gaussian_rational_prec`]. If you want both of
    /// these things, consider using [`ComplexFloat::pow_gaussian_rational_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n, m, e) = O((n+m+e)^{3/2} \log (n+m+e) \log\log (n+m+e))$
    ///
    /// $M(n, m, e) = O((n+m+e) \log (n+m+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum number of significant bits
    /// of the parts of `self`, $m$ is the maximum number of significant bits of the numerators and
    /// denominators of the parts of `other`, and $e$ is the maximum of the exponents of the parts
    /// of $y\ln x$ (0 if they are negative). If the power, or a part of it, is rational and $y$ is
    /// large, it may have to be computed exactly, which takes more time.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::Pow;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    ///
    /// assert_eq!(
    ///     ComplexFloat::from_str("0.33333333-2.7182818i")
    ///         .unwrap()
    ///         .pow(GaussianRational::from_str("1/3+i/7").unwrap())
    ///         .to_string(),
    ///     "1.622863531-0.5722470507i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("-2.000")
    ///         .unwrap()
    ///         .pow(GaussianRational::from_str("1/2").unwrap())
    ///         .to_string(),
    ///     "1.0i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("1.000i")
    ///         .unwrap()
    ///         .pow(GaussianRational::from_str("i").unwrap())
    ///         .to_string(),
    ///     "0.25"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("Infinity+1.0i")
    ///         .unwrap()
    ///         .pow(GaussianRational::from_str("2-i").unwrap())
    ///         .to_string(),
    ///     "Infinity+NaN*i"
    /// );
    /// ```
    #[inline]
    fn pow(self, other: GaussianRational) -> Self {
        self.pow_gaussian_rational_round(other, Nearest, Nearest).0
    }
}

impl Pow<&GaussianRational> for ComplexFloat {
    type Output = Self;

    /// Raises a [`ComplexFloat`] to the power of a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), rounding both parts
    /// of the result to the nearest value. The first number is taken by value and the second by
    /// reference.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the [`ComplexFloat`]. If a part of the power is equidistant from two
    /// [`Float`](crate::Float)s with that precision, the one with fewer 1s in its binary expansion
    /// is chosen. See [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y) = x^y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x^y)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^y)$ in place of $\Re(x^y)$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::pow_gaussian_rational_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::pow_gaussian_rational_round`] instead. If you want to specify the output
    /// precisions, consider using [`ComplexFloat::pow_gaussian_rational_prec`]. If you want both of
    /// these things, consider using [`ComplexFloat::pow_gaussian_rational_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n, m, e) = O((n+m+e)^{3/2} \log (n+m+e) \log\log (n+m+e))$
    ///
    /// $M(n, m, e) = O((n+m+e) \log (n+m+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum number of significant bits
    /// of the parts of `self`, $m$ is the maximum number of significant bits of the numerators and
    /// denominators of the parts of `other`, and $e$ is the maximum of the exponents of the parts
    /// of $y\ln x$ (0 if they are negative). If the power, or a part of it, is rational and $y$ is
    /// large, it may have to be computed exactly, which takes more time.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::Pow;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    ///
    /// assert_eq!(
    ///     ComplexFloat::from_str("0.33333333-2.7182818i")
    ///         .unwrap()
    ///         .pow(&GaussianRational::from_str("1/3+i/7").unwrap())
    ///         .to_string(),
    ///     "1.622863531-0.5722470507i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("-2.000")
    ///         .unwrap()
    ///         .pow(&GaussianRational::from_str("1/2").unwrap())
    ///         .to_string(),
    ///     "1.0i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("1.000i")
    ///         .unwrap()
    ///         .pow(&GaussianRational::from_str("i").unwrap())
    ///         .to_string(),
    ///     "0.25"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("Infinity+1.0i")
    ///         .unwrap()
    ///         .pow(&GaussianRational::from_str("2-i").unwrap())
    ///         .to_string(),
    ///     "Infinity+NaN*i"
    /// );
    /// ```
    #[inline]
    fn pow(self, other: &GaussianRational) -> Self {
        self.pow_gaussian_rational_round_val_ref(other, Nearest, Nearest)
            .0
    }
}

impl Pow<GaussianRational> for &ComplexFloat {
    type Output = ComplexFloat;

    /// Raises a [`ComplexFloat`] to the power of a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), rounding both parts
    /// of the result to the nearest value. The first number is taken by reference and the second by
    /// value.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the [`ComplexFloat`]. If a part of the power is equidistant from two
    /// [`Float`](crate::Float)s with that precision, the one with fewer 1s in its binary expansion
    /// is chosen. See [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y) = x^y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x^y)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^y)$ in place of $\Re(x^y)$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::pow_gaussian_rational_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::pow_gaussian_rational_round`] instead. If you want to specify the output
    /// precisions, consider using [`ComplexFloat::pow_gaussian_rational_prec`]. If you want both of
    /// these things, consider using [`ComplexFloat::pow_gaussian_rational_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n, m, e) = O((n+m+e)^{3/2} \log (n+m+e) \log\log (n+m+e))$
    ///
    /// $M(n, m, e) = O((n+m+e) \log (n+m+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum number of significant bits
    /// of the parts of `self`, $m$ is the maximum number of significant bits of the numerators and
    /// denominators of the parts of `other`, and $e$ is the maximum of the exponents of the parts
    /// of $y\ln x$ (0 if they are negative). If the power, or a part of it, is rational and $y$ is
    /// large, it may have to be computed exactly, which takes more time.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::Pow;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    ///
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("0.33333333-2.7182818i").unwrap())
    ///         .pow(GaussianRational::from_str("1/3+i/7").unwrap())
    ///         .to_string(),
    ///     "1.622863531-0.5722470507i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("-2.000").unwrap())
    ///         .pow(GaussianRational::from_str("1/2").unwrap())
    ///         .to_string(),
    ///     "1.0i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("1.000i").unwrap())
    ///         .pow(GaussianRational::from_str("i").unwrap())
    ///         .to_string(),
    ///     "0.25"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("Infinity+1.0i").unwrap())
    ///         .pow(GaussianRational::from_str("2-i").unwrap())
    ///         .to_string(),
    ///     "Infinity+NaN*i"
    /// );
    /// ```
    #[inline]
    fn pow(self, other: GaussianRational) -> ComplexFloat {
        self.pow_gaussian_rational_round_ref_val(other, Nearest, Nearest)
            .0
    }
}

impl Pow<&GaussianRational> for &ComplexFloat {
    type Output = ComplexFloat;

    /// Raises a [`ComplexFloat`] to the power of a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), rounding both parts
    /// of the result to the nearest value. Both numbers are taken by reference.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the [`ComplexFloat`]. If a part of the power is equidistant from two
    /// [`Float`](crate::Float)s with that precision, the one with fewer 1s in its binary expansion
    /// is chosen. See [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y) = x^y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x^y)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^y)$ in place of $\Re(x^y)$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::pow_gaussian_rational_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::pow_gaussian_rational_round`] instead. If you want to specify the output
    /// precisions, consider using [`ComplexFloat::pow_gaussian_rational_prec`]. If you want both of
    /// these things, consider using [`ComplexFloat::pow_gaussian_rational_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n, m, e) = O((n+m+e)^{3/2} \log (n+m+e) \log\log (n+m+e))$
    ///
    /// $M(n, m, e) = O((n+m+e) \log (n+m+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum number of significant bits
    /// of the parts of `self`, $m$ is the maximum number of significant bits of the numerators and
    /// denominators of the parts of `other`, and $e$ is the maximum of the exponents of the parts
    /// of $y\ln x$ (0 if they are negative). If the power, or a part of it, is rational and $y$ is
    /// large, it may have to be computed exactly, which takes more time.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::Pow;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    ///
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("0.33333333-2.7182818i").unwrap())
    ///         .pow(&GaussianRational::from_str("1/3+i/7").unwrap())
    ///         .to_string(),
    ///     "1.622863531-0.5722470507i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("-2.000").unwrap())
    ///         .pow(&GaussianRational::from_str("1/2").unwrap())
    ///         .to_string(),
    ///     "1.0i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("1.000i").unwrap())
    ///         .pow(&GaussianRational::from_str("i").unwrap())
    ///         .to_string(),
    ///     "0.25"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("Infinity+1.0i").unwrap())
    ///         .pow(&GaussianRational::from_str("2-i").unwrap())
    ///         .to_string(),
    ///     "Infinity+NaN*i"
    /// );
    /// ```
    #[inline]
    fn pow(self, other: &GaussianRational) -> ComplexFloat {
        self.pow_gaussian_rational_round_ref_ref(other, Nearest, Nearest)
            .0
    }
}

impl PowAssign<GaussianRational> for ComplexFloat {
    /// Raises a [`ComplexFloat`] to the power of a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational) in place, rounding
    /// both parts of the result to the nearest value. The [`GaussianRational`] is taken by value.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the [`ComplexFloat`]. If a part of the power is equidistant from two
    /// [`Float`](crate::Float)s with that precision, the one with fewer 1s in its binary expansion
    /// is chosen. See [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets x^y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x^y)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^y)$ in place of $\Re(x^y)$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::pow_gaussian_rational_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::pow_gaussian_rational_round_assign`] instead. If you want to specify the
    /// output precisions, consider using [`ComplexFloat::pow_gaussian_rational_prec_assign`]. If
    /// you want both of these things, consider using
    /// [`ComplexFloat::pow_gaussian_rational_prec_round_assign`].
    ///
    /// # Worst-case complexity
    /// $T(n, m, e) = O((n+m+e)^{3/2} \log (n+m+e) \log\log (n+m+e))$
    ///
    /// $M(n, m, e) = O((n+m+e) \log (n+m+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum number of significant bits
    /// of the parts of `self`, $m$ is the maximum number of significant bits of the numerators and
    /// denominators of the parts of `other`, and $e$ is the maximum of the exponents of the parts
    /// of $y\ln x$ (0 if they are negative). If the power, or a part of it, is rational and $y$ is
    /// large, it may have to be computed exactly, which takes more time.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::PowAssign;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// x.pow_assign(GaussianRational::from_str("1/3+i/7").unwrap());
    /// assert_eq!(x.to_string(), "1.622863531-0.5722470507i");
    /// ```
    #[inline]
    fn pow_assign(&mut self, other: GaussianRational) {
        self.pow_gaussian_rational_round_assign(other, Nearest, Nearest);
    }
}

impl PowAssign<&GaussianRational> for ComplexFloat {
    /// Raises a [`ComplexFloat`] to the power of a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational) in place, rounding
    /// both parts of the result to the nearest value. The [`GaussianRational`] is taken by
    /// reference.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the [`ComplexFloat`]. If a part of the power is equidistant from two
    /// [`Float`](crate::Float)s with that precision, the one with fewer 1s in its binary expansion
    /// is chosen. See [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets x^y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x^y)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^y)$ in place of $\Re(x^y)$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::pow_gaussian_rational_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::pow_gaussian_rational_round_assign`] instead. If you want to specify the
    /// output precisions, consider using [`ComplexFloat::pow_gaussian_rational_prec_assign`]. If
    /// you want both of these things, consider using
    /// [`ComplexFloat::pow_gaussian_rational_prec_round_assign`].
    ///
    /// # Worst-case complexity
    /// $T(n, m, e) = O((n+m+e)^{3/2} \log (n+m+e) \log\log (n+m+e))$
    ///
    /// $M(n, m, e) = O((n+m+e) \log (n+m+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum number of significant bits
    /// of the parts of `self`, $m$ is the maximum number of significant bits of the numerators and
    /// denominators of the parts of `other`, and $e$ is the maximum of the exponents of the parts
    /// of $y\ln x$ (0 if they are negative). If the power, or a part of it, is rational and $y$ is
    /// large, it may have to be computed exactly, which takes more time.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::PowAssign;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// x.pow_assign(&GaussianRational::from_str("1/3+i/7").unwrap());
    /// assert_eq!(x.to_string(), "1.622863531-0.5722470507i");
    /// ```
    #[inline]
    fn pow_assign(&mut self, other: &GaussianRational) {
        self.pow_gaussian_rational_round_assign_ref(other, Nearest, Nearest);
    }
}
