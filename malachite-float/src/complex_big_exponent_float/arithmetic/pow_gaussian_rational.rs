// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::arithmetic::pow::{PowOperand, pow_helper};
use core::cmp::Ordering;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_q::gaussian_rational::GaussianRational;

impl ComplexBigExponentFloat {
    /// Raises a [`ComplexBigExponentFloat`] to the power of a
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
    /// The special cases are those of [`ComplexBigExponentFloat::pow_prec_round`].
    ///
    /// Warning: if a part of $y\ln x$ has an exponent $e > 0$, it is reduced modulo $\ln 2$ or
    /// $\pi/2$, which takes about $e$ bits of $\ln 2$ or $\pi$. The time and memory needed
    /// therefore grow with the exponent, without any limit.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::pow_gaussian_rational_prec`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     x.clone()
    ///         .pow_gaussian_rational_prec_round(y.clone(), 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "1.56-0.5722466i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.pow_gaussian_rational_prec_round(y, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "1.62286-0.562i");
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
            &PowOperand::of_float(&self),
            &PowOperand::of_gaussian_rational(&other),
            (prec_re, prec_im),
            (rm_re, rm_im),
        )
    }

    /// Raises a [`ComplexBigExponentFloat`] to the power of a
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
    /// The special cases are those of [`ComplexBigExponentFloat::pow_prec_round`].
    ///
    /// Warning: if a part of $y\ln x$ has an exponent $e > 0$, it is reduced modulo $\ln 2$ or
    /// $\pi/2$, which takes about $e$ bits of $\ln 2$ or $\pi$. The time and memory needed
    /// therefore grow with the exponent, without any limit.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::pow_gaussian_rational_prec_val_ref`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ///
    /// let (z, o_re, o_im) = x
    ///     .clone()
    ///     .pow_gaussian_rational_prec_round_val_ref(&y, 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "1.56-0.5722466i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) =
    ///     x.pow_gaussian_rational_prec_round_val_ref(&y, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "1.62286-0.562i");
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
            &PowOperand::of_float(&self),
            &PowOperand::of_gaussian_rational(other),
            (prec_re, prec_im),
            (rm_re, rm_im),
        )
    }

    /// Raises a [`ComplexBigExponentFloat`] to the power of a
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
    /// The special cases are those of [`ComplexBigExponentFloat::pow_prec_round`].
    ///
    /// Warning: if a part of $y\ln x$ has an exponent $e > 0$, it is reduced modulo $\ln 2$ or
    /// $\pi/2$, which takes about $e$ bits of $\ln 2$ or $\pi$. The time and memory needed
    /// therefore grow with the exponent, without any limit.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::pow_gaussian_rational_prec_ref_val`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     x.pow_gaussian_rational_prec_round_ref_val(y.clone(), 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "1.56-0.5722466i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) =
    ///     x.pow_gaussian_rational_prec_round_ref_val(y, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "1.62286-0.562i");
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
            &PowOperand::of_float(self),
            &PowOperand::of_gaussian_rational(&other),
            (prec_re, prec_im),
            (rm_re, rm_im),
        )
    }

    /// Raises a [`ComplexBigExponentFloat`] to the power of a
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
    /// The special cases are those of [`ComplexBigExponentFloat::pow_prec_round`].
    ///
    /// Warning: if a part of $y\ln x$ has an exponent $e > 0$, it is reduced modulo $\ln 2$ or
    /// $\pi/2$, which takes about $e$ bits of $\ln 2$ or $\pi$. The time and memory needed
    /// therefore grow with the exponent, without any limit.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::pow_gaussian_rational_prec_ref_ref`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ///
    /// let (z, o_re, o_im) = x.pow_gaussian_rational_prec_round_ref_ref(&y, 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "1.56-0.5722466i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) =
    ///     x.pow_gaussian_rational_prec_round_ref_ref(&y, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "1.62286-0.562i");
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
            &PowOperand::of_float(self),
            &PowOperand::of_gaussian_rational(other),
            (prec_re, prec_im),
            (rm_re, rm_im),
        )
    }

    /// Raises a [`ComplexBigExponentFloat`] to the power of a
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
    /// See [`ComplexBigExponentFloat::pow_gaussian_rational_prec_round`] for the special cases.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::pow_gaussian_rational_prec_assign`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) =
    ///     x.pow_gaussian_rational_prec_round_assign(y.clone(), 5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "1.56-0.5722466i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.pow_gaussian_rational_prec_round_assign(y, 20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "1.62286-0.562i");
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
            &PowOperand::of_float(self),
            &PowOperand::of_gaussian_rational(&other),
            (prec_re, prec_im),
            (rm_re, rm_im),
        );
        *self = z;
        (o_re, o_im)
    }

    /// Raises a [`ComplexBigExponentFloat`] to the power of a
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
    /// See [`ComplexBigExponentFloat::pow_gaussian_rational_prec_round`] for the special cases.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::pow_gaussian_rational_prec_assign_ref`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.pow_gaussian_rational_prec_round_assign_ref(&y, 5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "1.56-0.5722466i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) =
    ///     x.pow_gaussian_rational_prec_round_assign_ref(&y, 20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "1.62286-0.562i");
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
            &PowOperand::of_float(self),
            &PowOperand::of_gaussian_rational(other),
            (prec_re, prec_im),
            (rm_re, rm_im),
        );
        *self = z;
        (o_re, o_im)
    }

    /// Raises a [`ComplexBigExponentFloat`] to the power of a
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
    /// See [`ComplexBigExponentFloat::pow_gaussian_rational_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::pow_gaussian_rational_prec_round`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().pow_gaussian_rational_prec(y.clone(), 5, 20);
    /// assert_eq!(z.to_string(), "1.62-0.57224751i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = x.pow_gaussian_rational_prec(y, 20, 5);
    /// assert_eq!(z.to_string(), "1.62286-0.562i");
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
            &PowOperand::of_float(&self),
            &PowOperand::of_gaussian_rational(&other),
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }

    /// Raises a [`ComplexBigExponentFloat`] to the power of a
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
    /// See [`ComplexBigExponentFloat::pow_gaussian_rational_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::pow_gaussian_rational_prec_round_val_ref`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().pow_gaussian_rational_prec_val_ref(&y, 5, 20);
    /// assert_eq!(z.to_string(), "1.62-0.57224751i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = x.pow_gaussian_rational_prec_val_ref(&y, 20, 5);
    /// assert_eq!(z.to_string(), "1.62286-0.562i");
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
            &PowOperand::of_float(&self),
            &PowOperand::of_gaussian_rational(other),
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }

    /// Raises a [`ComplexBigExponentFloat`] to the power of a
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
    /// See [`ComplexBigExponentFloat::pow_gaussian_rational_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::pow_gaussian_rational_prec_round_ref_val`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ///
    /// let (z, o_re, o_im) = x.pow_gaussian_rational_prec_ref_val(y.clone(), 5, 20);
    /// assert_eq!(z.to_string(), "1.62-0.57224751i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = x.pow_gaussian_rational_prec_ref_val(y, 20, 5);
    /// assert_eq!(z.to_string(), "1.62286-0.562i");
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
            &PowOperand::of_float(self),
            &PowOperand::of_gaussian_rational(&other),
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }

    /// Raises a [`ComplexBigExponentFloat`] to the power of a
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
    /// See [`ComplexBigExponentFloat::pow_gaussian_rational_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::pow_gaussian_rational_prec_round_ref_ref`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ///
    /// let (z, o_re, o_im) = x.pow_gaussian_rational_prec_ref_ref(&y, 5, 20);
    /// assert_eq!(z.to_string(), "1.62-0.57224751i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = x.pow_gaussian_rational_prec_ref_ref(&y, 20, 5);
    /// assert_eq!(z.to_string(), "1.62286-0.562i");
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
            &PowOperand::of_float(self),
            &PowOperand::of_gaussian_rational(other),
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }

    /// Raises a [`ComplexBigExponentFloat`] to the power of a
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
    /// See [`ComplexBigExponentFloat::pow_gaussian_rational_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::pow_gaussian_rational_prec_round_assign`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.pow_gaussian_rational_prec_assign(y.clone(), 5, 20);
    /// assert_eq!(x.to_string(), "1.62-0.57224751i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.pow_gaussian_rational_prec_assign(y, 20, 5);
    /// assert_eq!(x.to_string(), "1.62286-0.562i");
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
            &PowOperand::of_float(self),
            &PowOperand::of_gaussian_rational(&other),
            (prec_re, prec_im),
            (Nearest, Nearest),
        );
        *self = z;
        (o_re, o_im)
    }

    /// Raises a [`ComplexBigExponentFloat`] to the power of a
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
    /// See [`ComplexBigExponentFloat::pow_gaussian_rational_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::pow_gaussian_rational_prec_round_assign_ref`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.pow_gaussian_rational_prec_assign_ref(&y, 5, 20);
    /// assert_eq!(x.to_string(), "1.62-0.57224751i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.pow_gaussian_rational_prec_assign_ref(&y, 20, 5);
    /// assert_eq!(x.to_string(), "1.62286-0.562i");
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
            &PowOperand::of_float(self),
            &PowOperand::of_gaussian_rational(other),
            (prec_re, prec_im),
            (Nearest, Nearest),
        );
        *self = z;
        (o_re, o_im)
    }
}
