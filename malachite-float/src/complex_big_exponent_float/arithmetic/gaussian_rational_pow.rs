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
    /// Raises a [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational) to the power
    /// of a [`ComplexBigExponentFloat`], rounding each part of the result: the real part to
    /// `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`, and
    /// returning the result as a [`ComplexBigExponentFloat`]. Both numbers are taken by value. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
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
    /// If $x=re^{it}$ with $t\in(-\pi,\pi]$, the power is the principal value, $x^y=e^{y(\ln
    /// r+it)}$.
    ///
    /// The special cases are those of [`ComplexBigExponentFloat::pow_prec_round`].
    ///
    /// Warning: if a part of $y\ln x$ has an exponent $e > 0$, it is reduced modulo $\ln 2$ or
    /// $\pi/2$, which takes about $e$ bits of $\ln 2$ or $\pi$. The time and memory needed
    /// therefore grow with the exponent, without any limit.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::gaussian_rational_pow_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m, e) = O((n+m+e)^{3/2} \log (n+m+e) \log\log (n+m+e))$
    ///
    /// $M(n, m, e) = O((n+m+e) \log (n+m+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `y`, $m$ is the maximum number of
    /// significant bits of the numerators and denominators of the parts of `x`, and $e$ is the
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
    /// let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::gaussian_rational_pow_prec_round(
    ///     x.clone(),
    ///     y.clone(),
    ///     5,
    ///     20,
    ///     Floor,
    ///     Ceiling,
    /// );
    /// assert_eq!(z.to_string(), "-0.0820-0.11378801i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::gaussian_rational_pow_prec_round(
    ///     x, y, 20, 5, Nearest, Nearest,
    /// );
    /// assert_eq!(z.to_string(), "-0.08095527-0.113i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn gaussian_rational_pow_prec_round(
        x: GaussianRational,
        y: Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        pow_helper(
            &PowOperand::of_gaussian_rational(&x),
            &PowOperand::of_float(&y),
            (prec_re, prec_im),
            (rm_re, rm_im),
        )
    }

    /// Raises a [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational) to the power
    /// of a [`ComplexBigExponentFloat`], rounding each part of the result: the real part to
    /// `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`, and
    /// returning the result as a [`ComplexBigExponentFloat`]. The first number is taken by value
    /// and the second by reference. Two [`Ordering`]s are also returned, indicating whether the
    /// real and imaginary parts of the rounded power are less than, equal to, or greater than those
    /// of the exact power. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// If $x=re^{it}$ with $t\in(-\pi,\pi]$, the power is the principal value, $x^y=e^{y(\ln
    /// r+it)}$.
    ///
    /// The special cases are those of [`ComplexBigExponentFloat::pow_prec_round`].
    ///
    /// Warning: if a part of $y\ln x$ has an exponent $e > 0$, it is reduced modulo $\ln 2$ or
    /// $\pi/2$, which takes about $e$ bits of $\ln 2$ or $\pi$. The time and memory needed
    /// therefore grow with the exponent, without any limit.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::gaussian_rational_pow_prec_val_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m, e) = O((n+m+e)^{3/2} \log (n+m+e) \log\log (n+m+e))$
    ///
    /// $M(n, m, e) = O((n+m+e) \log (n+m+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `y`, $m$ is the maximum number of
    /// significant bits of the numerators and denominators of the parts of `x`, and $e$ is the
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
    /// let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::gaussian_rational_pow_prec_round_val_ref(
    ///     x.clone(),
    ///     &y,
    ///     5,
    ///     20,
    ///     Floor,
    ///     Ceiling,
    /// );
    /// assert_eq!(z.to_string(), "-0.0820-0.11378801i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::gaussian_rational_pow_prec_round_val_ref(
    ///     x, &y, 20, 5, Nearest, Nearest,
    /// );
    /// assert_eq!(z.to_string(), "-0.08095527-0.113i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn gaussian_rational_pow_prec_round_val_ref(
        x: GaussianRational,
        y: &Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        pow_helper(
            &PowOperand::of_gaussian_rational(&x),
            &PowOperand::of_float(y),
            (prec_re, prec_im),
            (rm_re, rm_im),
        )
    }

    /// Raises a [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational) to the power
    /// of a [`ComplexBigExponentFloat`], rounding each part of the result: the real part to
    /// `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`, and
    /// returning the result as a [`ComplexBigExponentFloat`]. The first number is taken by
    /// reference and the second by value. Two [`Ordering`]s are also returned, indicating whether
    /// the real and imaginary parts of the rounded power are less than, equal to, or greater than
    /// those of the exact power. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// If $x=re^{it}$ with $t\in(-\pi,\pi]$, the power is the principal value, $x^y=e^{y(\ln
    /// r+it)}$.
    ///
    /// The special cases are those of [`ComplexBigExponentFloat::pow_prec_round`].
    ///
    /// Warning: if a part of $y\ln x$ has an exponent $e > 0$, it is reduced modulo $\ln 2$ or
    /// $\pi/2$, which takes about $e$ bits of $\ln 2$ or $\pi$. The time and memory needed
    /// therefore grow with the exponent, without any limit.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::gaussian_rational_pow_prec_ref_val`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m, e) = O((n+m+e)^{3/2} \log (n+m+e) \log\log (n+m+e))$
    ///
    /// $M(n, m, e) = O((n+m+e) \log (n+m+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `y`, $m$ is the maximum number of
    /// significant bits of the numerators and denominators of the parts of `x`, and $e$ is the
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
    /// let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::gaussian_rational_pow_prec_round_ref_val(
    ///     &x,
    ///     y.clone(),
    ///     5,
    ///     20,
    ///     Floor,
    ///     Ceiling,
    /// );
    /// assert_eq!(z.to_string(), "-0.0820-0.11378801i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::gaussian_rational_pow_prec_round_ref_val(
    ///     &x, y, 20, 5, Nearest, Nearest,
    /// );
    /// assert_eq!(z.to_string(), "-0.08095527-0.113i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn gaussian_rational_pow_prec_round_ref_val(
        x: &GaussianRational,
        y: Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        pow_helper(
            &PowOperand::of_gaussian_rational(x),
            &PowOperand::of_float(&y),
            (prec_re, prec_im),
            (rm_re, rm_im),
        )
    }

    /// Raises a [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational) to the power
    /// of a [`ComplexBigExponentFloat`], rounding each part of the result: the real part to
    /// `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`, and
    /// returning the result as a [`ComplexBigExponentFloat`]. Both numbers are taken by reference.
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
    /// If $x=re^{it}$ with $t\in(-\pi,\pi]$, the power is the principal value, $x^y=e^{y(\ln
    /// r+it)}$.
    ///
    /// The special cases are those of [`ComplexBigExponentFloat::pow_prec_round`].
    ///
    /// Warning: if a part of $y\ln x$ has an exponent $e > 0$, it is reduced modulo $\ln 2$ or
    /// $\pi/2$, which takes about $e$ bits of $\ln 2$ or $\pi$. The time and memory needed
    /// therefore grow with the exponent, without any limit.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::gaussian_rational_pow_prec_ref_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m, e) = O((n+m+e)^{3/2} \log (n+m+e) \log\log (n+m+e))$
    ///
    /// $M(n, m, e) = O((n+m+e) \log (n+m+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `y`, $m$ is the maximum number of
    /// significant bits of the numerators and denominators of the parts of `x`, and $e$ is the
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
    /// let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::gaussian_rational_pow_prec_round_ref_ref(
    ///     &x, &y, 5, 20, Floor, Ceiling,
    /// );
    /// assert_eq!(z.to_string(), "-0.0820-0.11378801i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::gaussian_rational_pow_prec_round_ref_ref(
    ///     &x, &y, 20, 5, Nearest, Nearest,
    /// );
    /// assert_eq!(z.to_string(), "-0.08095527-0.113i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn gaussian_rational_pow_prec_round_ref_ref(
        x: &GaussianRational,
        y: &Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        pow_helper(
            &PowOperand::of_gaussian_rational(x),
            &PowOperand::of_float(y),
            (prec_re, prec_im),
            (rm_re, rm_im),
        )
    }

    /// Raises a [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational) to the power
    /// of a [`ComplexBigExponentFloat`], rounding the real part of the result to the nearest value
    /// with `prec_re` bits, and the imaginary part to the nearest value with `prec_im` bits, and
    /// returning the result as a [`ComplexBigExponentFloat`]. Both numbers are taken by value. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded power are less than, equal to, or greater than those of the exact power. Whenever a
    /// part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// See [`ComplexBigExponentFloat::gaussian_rational_pow_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::gaussian_rational_pow_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m, e) = O((n+m+e)^{3/2} \log (n+m+e) \log\log (n+m+e))$
    ///
    /// $M(n, m, e) = O((n+m+e) \log (n+m+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `y`, $m$ is the maximum number of
    /// significant bits of the numerators and denominators of the parts of `x`, and $e$ is the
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
    /// let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::gaussian_rational_pow_prec(x.clone(), y.clone(), 5, 20);
    /// assert_eq!(z.to_string(), "-0.0820-0.1137881i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::gaussian_rational_pow_prec(x, y, 20, 5);
    /// assert_eq!(z.to_string(), "-0.08095527-0.113i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn gaussian_rational_pow_prec(
        x: GaussianRational,
        y: Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        pow_helper(
            &PowOperand::of_gaussian_rational(&x),
            &PowOperand::of_float(&y),
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }

    /// Raises a [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational) to the power
    /// of a [`ComplexBigExponentFloat`], rounding the real part of the result to the nearest value
    /// with `prec_re` bits, and the imaginary part to the nearest value with `prec_im` bits, and
    /// returning the result as a [`ComplexBigExponentFloat`]. The first number is taken by value
    /// and the second by reference. Two [`Ordering`]s are also returned, indicating whether the
    /// real and imaginary parts of the rounded power are less than, equal to, or greater than those
    /// of the exact power. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// See [`ComplexBigExponentFloat::gaussian_rational_pow_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::gaussian_rational_pow_prec_round_val_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m, e) = O((n+m+e)^{3/2} \log (n+m+e) \log\log (n+m+e))$
    ///
    /// $M(n, m, e) = O((n+m+e) \log (n+m+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `y`, $m$ is the maximum number of
    /// significant bits of the numerators and denominators of the parts of `x`, and $e$ is the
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
    /// let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::gaussian_rational_pow_prec_val_ref(x.clone(), &y, 5, 20);
    /// assert_eq!(z.to_string(), "-0.0820-0.1137881i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::gaussian_rational_pow_prec_val_ref(x, &y, 20, 5);
    /// assert_eq!(z.to_string(), "-0.08095527-0.113i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn gaussian_rational_pow_prec_val_ref(
        x: GaussianRational,
        y: &Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        pow_helper(
            &PowOperand::of_gaussian_rational(&x),
            &PowOperand::of_float(y),
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }

    /// Raises a [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational) to the power
    /// of a [`ComplexBigExponentFloat`], rounding the real part of the result to the nearest value
    /// with `prec_re` bits, and the imaginary part to the nearest value with `prec_im` bits, and
    /// returning the result as a [`ComplexBigExponentFloat`]. The first number is taken by
    /// reference and the second by value. Two [`Ordering`]s are also returned, indicating whether
    /// the real and imaginary parts of the rounded power are less than, equal to, or greater than
    /// those of the exact power. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// See [`ComplexBigExponentFloat::gaussian_rational_pow_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::gaussian_rational_pow_prec_round_ref_val`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m, e) = O((n+m+e)^{3/2} \log (n+m+e) \log\log (n+m+e))$
    ///
    /// $M(n, m, e) = O((n+m+e) \log (n+m+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `y`, $m$ is the maximum number of
    /// significant bits of the numerators and denominators of the parts of `x`, and $e$ is the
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
    /// let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::gaussian_rational_pow_prec_ref_val(&x, y.clone(), 5, 20);
    /// assert_eq!(z.to_string(), "-0.0820-0.1137881i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::gaussian_rational_pow_prec_ref_val(&x, y, 20, 5);
    /// assert_eq!(z.to_string(), "-0.08095527-0.113i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn gaussian_rational_pow_prec_ref_val(
        x: &GaussianRational,
        y: Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        pow_helper(
            &PowOperand::of_gaussian_rational(x),
            &PowOperand::of_float(&y),
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }

    /// Raises a [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational) to the power
    /// of a [`ComplexBigExponentFloat`], rounding the real part of the result to the nearest value
    /// with `prec_re` bits, and the imaginary part to the nearest value with `prec_im` bits, and
    /// returning the result as a [`ComplexBigExponentFloat`]. Both numbers are taken by reference.
    /// Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded power are less than, equal to, or greater than those of the exact power. Whenever a
    /// part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// See [`ComplexBigExponentFloat::gaussian_rational_pow_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::gaussian_rational_pow_prec_round_ref_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m, e) = O((n+m+e)^{3/2} \log (n+m+e) \log\log (n+m+e))$
    ///
    /// $M(n, m, e) = O((n+m+e) \log (n+m+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `y`, $m$ is the maximum number of
    /// significant bits of the numerators and denominators of the parts of `x`, and $e$ is the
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
    /// let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::gaussian_rational_pow_prec_ref_ref(&x, &y, 5, 20);
    /// assert_eq!(z.to_string(), "-0.0820-0.1137881i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::gaussian_rational_pow_prec_ref_ref(&x, &y, 20, 5);
    /// assert_eq!(z.to_string(), "-0.08095527-0.113i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn gaussian_rational_pow_prec_ref_ref(
        x: &GaussianRational,
        y: &Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        pow_helper(
            &PowOperand::of_gaussian_rational(x),
            &PowOperand::of_float(y),
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }
}
