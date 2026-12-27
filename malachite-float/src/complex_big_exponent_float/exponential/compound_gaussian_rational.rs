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
use malachite_base::num::basic::traits::One;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_q::gaussian_rational::GaussianRational;

fn compound_gaussian_rational_helper(
    x: &GaussianRational,
    n: i64,
    precs: (u64, u64),
    rms: (RoundingMode, RoundingMode),
) -> (ComplexBigExponentFloat, Ordering, Ordering) {
    pow_helper(
        &PowOperand::of_gaussian_rational(&(x + GaussianRational::ONE)),
        &PowOperand::of_gaussian_rational(&GaussianRational::from(n)),
        precs,
        rms,
    )
}

impl ComplexBigExponentFloat {
    /// Computes $(1+x)^n$, where $x$ is a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational) and $n$ is an
    /// [`i64`], rounding each part of the result: the real part to `prec_re` bits with `rm_re`, and
    /// the imaginary part to `prec_im` bits with `rm_im`, and returning the result as a
    /// [`ComplexBigExponentFloat`]. The [`GaussianRational`] is taken by value. Two [`Ordering`]s
    /// are also returned, indicating whether the real and imaginary parts of the rounded power are
    /// less than, equal to, or greater than those of the exact power. Whenever a part of the result
    /// is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,n,p_r,p_i,m_r,m_i) = (1+x)^n+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re((1+x)^n)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re((1+x)^n)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re((1+x)^n)|\rfloor-p_r+1}$.
    /// - If $\Re((1+x)^n)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re((1+x)^n)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im((1+x)^n)$, $p_i$, and $m_i$ in place of
    ///   $\Re((1+x)^n)$, $p_r$, and $m_r$.
    ///
    /// The [`GaussianRational`] is not rounded first, so each part of the result is rounded only
    /// once.
    ///
    /// Special cases:
    /// - $f(x,0)=1$
    /// - $f(-1,n)=0$ if $n>0$
    /// - $f(-1,n)=\text{NaN}+\text{NaN}i$ if $n<0$, since the sign of the zero is unknown
    ///
    /// The result never overflows or underflows, but the exponent of its parts may be very large.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::compound_gaussian_rational_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O((n + m)^{3/2} \log (n + m) \log\log (n + m))$
    ///
    /// $M(n, m) = O((n + m) \log (n + m))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the numerators and the denominator of `x`, and $m$ is the
    /// number of significant bits of the exponent. If a part of the result can be represented
    /// exactly, it may have to be computed exactly, which takes more time if the exponent is large.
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
    /// let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::compound_gaussian_rational_prec_round(
    ///     x.clone(),
    ///     -3,
    ///     5,
    ///     20,
    ///     Floor,
    ///     Ceiling,
    /// );
    /// assert_eq!(z.to_string(), "-0.0371-0.007218391i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::compound_gaussian_rational_prec_round(
    ///     x, -3, 20, 5, Nearest, Nearest,
    /// );
    /// assert_eq!(z.to_string(), "-0.035431087-0.00732i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn compound_gaussian_rational_prec_round(
        x: GaussianRational,
        n: i64,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        compound_gaussian_rational_helper(&x, n, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes $(1+x)^n$, where $x$ is a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational) and $n$ is an
    /// [`i64`], rounding each part of the result: the real part to `prec_re` bits with `rm_re`, and
    /// the imaginary part to `prec_im` bits with `rm_im`, and returning the result as a
    /// [`ComplexBigExponentFloat`]. The [`GaussianRational`] is taken by reference. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded power are less than, equal to, or greater than those of the exact power. Whenever a
    /// part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,n,p_r,p_i,m_r,m_i) = (1+x)^n+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re((1+x)^n)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re((1+x)^n)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re((1+x)^n)|\rfloor-p_r+1}$.
    /// - If $\Re((1+x)^n)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re((1+x)^n)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im((1+x)^n)$, $p_i$, and $m_i$ in place of
    ///   $\Re((1+x)^n)$, $p_r$, and $m_r$.
    ///
    /// The [`GaussianRational`] is not rounded first, so each part of the result is rounded only
    /// once.
    ///
    /// Special cases:
    /// - $f(x,0)=1$
    /// - $f(-1,n)=0$ if $n>0$
    /// - $f(-1,n)=\text{NaN}+\text{NaN}i$ if $n<0$, since the sign of the zero is unknown
    ///
    /// The result never overflows or underflows, but the exponent of its parts may be very large.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::compound_gaussian_rational_prec_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O((n + m)^{3/2} \log (n + m) \log\log (n + m))$
    ///
    /// $M(n, m) = O((n + m) \log (n + m))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the numerators and the denominator of `x`, and $m$ is the
    /// number of significant bits of the exponent. If a part of the result can be represented
    /// exactly, it may have to be computed exactly, which takes more time if the exponent is large.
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
    /// let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::compound_gaussian_rational_prec_round_ref(
    ///     &x, -3, 5, 20, Floor, Ceiling,
    /// );
    /// assert_eq!(z.to_string(), "-0.0371-0.007218391i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::compound_gaussian_rational_prec_round_ref(
    ///     &x, -3, 20, 5, Nearest, Nearest,
    /// );
    /// assert_eq!(z.to_string(), "-0.035431087-0.00732i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn compound_gaussian_rational_prec_round_ref(
        x: &GaussianRational,
        n: i64,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        compound_gaussian_rational_helper(x, n, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes $(1+x)^n$, where $x$ is a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational) and $n$ is an
    /// [`i64`], rounding the real part of the result to the nearest value with `prec_re` bits, and
    /// the imaginary part to the nearest value with `prec_im` bits, and returning the result as a
    /// [`ComplexBigExponentFloat`]. The [`GaussianRational`] is taken by value. Two [`Ordering`]s
    /// are also returned, indicating whether the real and imaginary parts of the rounded power are
    /// less than, equal to, or greater than those of the exact power. Whenever a part of the result
    /// is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part of the power is equidistant from two values with the specified precision, the one
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,n,p_r,p_i) = (1+x)^n+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re((1+x)^n)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re((1+x)^n)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re((1+x)^n)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im((1+x)^n)$ and $p_i$ in place of
    ///   $\Re((1+x)^n)$ and $p_r$.
    ///
    /// See [`ComplexBigExponentFloat::compound_gaussian_rational_prec_round`] for the special
    /// cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::compound_gaussian_rational_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O((n + m)^{3/2} \log (n + m) \log\log (n + m))$
    ///
    /// $M(n, m) = O((n + m) \log (n + m))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the numerators and the denominator of `x`, and $m$ is the
    /// number of significant bits of the exponent. If a part of the result can be represented
    /// exactly, it may have to be computed exactly, which takes more time if the exponent is large.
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
    /// let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::compound_gaussian_rational_prec(x.clone(), -3, 5, 20);
    /// assert_eq!(z.to_string(), "-0.0352-0.007218391i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::compound_gaussian_rational_prec(x, -3, 20, 5);
    /// assert_eq!(z.to_string(), "-0.035431087-0.00732i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn compound_gaussian_rational_prec(
        x: GaussianRational,
        n: i64,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        compound_gaussian_rational_helper(&x, n, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes $(1+x)^n$, where $x$ is a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational) and $n$ is an
    /// [`i64`], rounding the real part of the result to the nearest value with `prec_re` bits, and
    /// the imaginary part to the nearest value with `prec_im` bits, and returning the result as a
    /// [`ComplexBigExponentFloat`]. The [`GaussianRational`] is taken by reference. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded power are less than, equal to, or greater than those of the exact power. Whenever a
    /// part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part of the power is equidistant from two values with the specified precision, the one
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,n,p_r,p_i) = (1+x)^n+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re((1+x)^n)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re((1+x)^n)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re((1+x)^n)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im((1+x)^n)$ and $p_i$ in place of
    ///   $\Re((1+x)^n)$ and $p_r$.
    ///
    /// See [`ComplexBigExponentFloat::compound_gaussian_rational_prec_round`] for the special
    /// cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::compound_gaussian_rational_prec_round_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O((n + m)^{3/2} \log (n + m) \log\log (n + m))$
    ///
    /// $M(n, m) = O((n + m) \log (n + m))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the numerators and the denominator of `x`, and $m$ is the
    /// number of significant bits of the exponent. If a part of the result can be represented
    /// exactly, it may have to be computed exactly, which takes more time if the exponent is large.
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
    /// let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::compound_gaussian_rational_prec_ref(&x, -3, 5, 20);
    /// assert_eq!(z.to_string(), "-0.0352-0.007218391i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::compound_gaussian_rational_prec_ref(&x, -3, 20, 5);
    /// assert_eq!(z.to_string(), "-0.035431087-0.00732i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn compound_gaussian_rational_prec_ref(
        x: &GaussianRational,
        n: i64,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        compound_gaussian_rational_helper(x, n, (prec_re, prec_im), (Nearest, Nearest))
    }
}
