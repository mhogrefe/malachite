// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::complex_float::trigonometric::from_polar_form::from_polar_form_helper;
use crate::{ComplexFloat, Float};
use core::cmp::Ordering;
use malachite_base::num::basic::traits::One;
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::num::trigonometric::traits::Cis;
use malachite_base::rounding_modes::RoundingMode::{self, *};

impl ComplexFloat {
    /// Computes $e^{ix}$, where $x$ is a [`Float`], rounding each part of the result: the real part
    /// to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`, and
    /// returning the result as a [`ComplexFloat`]. The [`Float`] is taken by value. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded result are less than, equal to, or greater than those of the exact result. Whenever
    /// a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = e^{ix}+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(e^{ix})$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(e^{ix})$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re(e^{ix})|\rfloor-p_r+1}$.
    /// - If $\Re(e^{ix})$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(e^{ix})|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(e^{ix})$, $p_i$, and $m_i$ in place of
    ///   $\Re(e^{ix})$, $p_r$, and $m_r$.
    ///
    /// The real part is $\cos x$, and the imaginary part is $\sin x$. The angle $x$ is in radians.
    /// This is the complex number whose absolute value is 1 and whose argument is that angle; see
    /// [`ComplexFloat::from_polar_form_prec_round`] for other absolute values.
    ///
    /// Special cases:
    /// - $f(\text{NaN})=f(\pm\infty)=\text{NaN}+\text{NaN}i$
    /// - $f(\pm0.0)=1.0\pm0.0i$
    ///
    /// Each part may underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::cis_prec`] instead. If you want both parts to have the precision of the
    /// input, consider using [`ComplexFloat::cis_round`] instead. If both of these things are true,
    /// consider using [`Cis`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m, e) = O(n (\log n)^3 \log\log n + (n+m+e) (\log (n+m+e))^2 \log\log (n+m+e))$
    ///
    /// $M(n, m, e) = O((n+m+e) \log (n+m+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, $m$ is
    /// `x.significant_bits()`, and $e$ is the exponent of `x` (0 if it is negative).
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the result cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::{ComplexFloat, Float};
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Float::from_str("2.7182818").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexFloat::cis_prec_round(x.clone(), 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-0.938+0.41078138i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::cis_prec_round(x, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-0.91173363+0.406i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn cis_prec_round(
        x: Float,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        from_polar_form_helper(&Float::ONE, &x, None, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes $e^{ix}$, where $x$ is a [`Float`], rounding each part of the result: the real part
    /// to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`, and
    /// returning the result as a [`ComplexFloat`]. The [`Float`] is taken by reference. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded result are less than, equal to, or greater than those of the exact result. Whenever
    /// a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = e^{ix}+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(e^{ix})$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(e^{ix})$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re(e^{ix})|\rfloor-p_r+1}$.
    /// - If $\Re(e^{ix})$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(e^{ix})|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(e^{ix})$, $p_i$, and $m_i$ in place of
    ///   $\Re(e^{ix})$, $p_r$, and $m_r$.
    ///
    /// The real part is $\cos x$, and the imaginary part is $\sin x$. The angle $x$ is in radians.
    /// This is the complex number whose absolute value is 1 and whose argument is that angle; see
    /// [`ComplexFloat::from_polar_form_prec_round`] for other absolute values.
    ///
    /// Special cases:
    /// - $f(\text{NaN})=f(\pm\infty)=\text{NaN}+\text{NaN}i$
    /// - $f(\pm0.0)=1.0\pm0.0i$
    ///
    /// Each part may underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::cis_prec_ref`] instead. If you want both parts to have the precision of the
    /// input, consider using [`ComplexFloat::cis_round_ref`] instead. If both of these things are
    /// true, consider using [`Cis`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m, e) = O(n (\log n)^3 \log\log n + (n+m+e) (\log (n+m+e))^2 \log\log (n+m+e))$
    ///
    /// $M(n, m, e) = O((n+m+e) \log (n+m+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, $m$ is
    /// `x.significant_bits()`, and $e$ is the exponent of `x` (0 if it is negative).
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the result cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::{ComplexFloat, Float};
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Float::from_str("2.7182818").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexFloat::cis_prec_round_ref(&x, 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-0.938+0.41078138i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::cis_prec_round_ref(&x, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-0.91173363+0.406i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn cis_prec_round_ref(
        x: &Float,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        from_polar_form_helper(&Float::ONE, x, None, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes $e^{ix}$, where $x$ is a [`Float`], rounding the real part of the result to the
    /// nearest value with `prec_re` bits, and the imaginary part to the nearest value with
    /// `prec_im` bits, and returning the result as a [`ComplexFloat`]. The [`Float`] is taken by
    /// value. Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts
    /// of the rounded result are less than, equal to, or greater than those of the exact result.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part is equidistant from two values with the specified precision, the one with fewer 1s
    /// in its binary expansion is chosen. See [`RoundingMode`] for a description of the `Nearest`
    /// rounding mode.
    ///
    /// $$
    /// f(x,p_r,p_i) = e^{ix}+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(e^{ix})$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(e^{ix})$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(e^{ix})|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(e^{ix})$ and $p_i$ in place of $\Re(e^{ix})$
    ///   and $p_r$.
    ///
    /// See [`ComplexFloat::cis_prec_round`] for the special cases and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::cis_prec_round`] instead. If you want both parts to have the precision of
    /// the input, consider using [`Cis`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m, e) = O(n (\log n)^3 \log\log n + (n+m+e) (\log (n+m+e))^2 \log\log (n+m+e))$
    ///
    /// $M(n, m, e) = O((n+m+e) \log (n+m+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, $m$ is
    /// `x.significant_bits()`, and $e$ is the exponent of `x` (0 if it is negative).
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::{ComplexFloat, Float};
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Float::from_str("2.7182818").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexFloat::cis_prec(x.clone(), 5, 20);
    /// assert_eq!(z.to_string(), "-0.906+0.41078138i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::cis_prec(x, 20, 5);
    /// assert_eq!(z.to_string(), "-0.91173363+0.406i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn cis_prec(x: Float, prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        from_polar_form_helper(
            &Float::ONE,
            &x,
            None,
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }

    /// Computes $e^{ix}$, where $x$ is a [`Float`], rounding the real part of the result to the
    /// nearest value with `prec_re` bits, and the imaginary part to the nearest value with
    /// `prec_im` bits, and returning the result as a [`ComplexFloat`]. The [`Float`] is taken by
    /// reference. Two [`Ordering`]s are also returned, indicating whether the real and imaginary
    /// parts of the rounded result are less than, equal to, or greater than those of the exact
    /// result. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part is equidistant from two values with the specified precision, the one with fewer 1s
    /// in its binary expansion is chosen. See [`RoundingMode`] for a description of the `Nearest`
    /// rounding mode.
    ///
    /// $$
    /// f(x,p_r,p_i) = e^{ix}+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(e^{ix})$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(e^{ix})$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(e^{ix})|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(e^{ix})$ and $p_i$ in place of $\Re(e^{ix})$
    ///   and $p_r$.
    ///
    /// See [`ComplexFloat::cis_prec_round`] for the special cases and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::cis_prec_round_ref`] instead. If you want both parts to have the precision
    /// of the input, consider using [`Cis`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m, e) = O(n (\log n)^3 \log\log n + (n+m+e) (\log (n+m+e))^2 \log\log (n+m+e))$
    ///
    /// $M(n, m, e) = O((n+m+e) \log (n+m+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, $m$ is
    /// `x.significant_bits()`, and $e$ is the exponent of `x` (0 if it is negative).
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::{ComplexFloat, Float};
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Float::from_str("2.7182818").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexFloat::cis_prec_ref(&x, 5, 20);
    /// assert_eq!(z.to_string(), "-0.906+0.41078138i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::cis_prec_ref(&x, 20, 5);
    /// assert_eq!(z.to_string(), "-0.91173363+0.406i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn cis_prec_ref(x: &Float, prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        from_polar_form_helper(&Float::ONE, x, None, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes $e^{ix}$, where $x$ is a [`Float`], rounding the real part of the result with
    /// `rm_re` and the imaginary part with `rm_im`, and returning the result as a [`ComplexFloat`].
    /// The [`Float`] is taken by value. Two [`Ordering`]s are also returned, indicating whether the
    /// real and imaginary parts of the rounded result are less than, equal to, or greater than
    /// those of the exact result. Whenever a part of the result is NaN, its [`Ordering`] is
    /// `Equal`.
    ///
    /// Both parts of the output have the precision of the input. See [`RoundingMode`] for a
    /// description of the possible rounding modes.
    ///
    /// $$
    /// f(x,m_r,m_i) = e^{ix}+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(e^{ix})$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(e^{ix})$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re(e^{ix})|\rfloor-p+1}$.
    /// - If $\Re(e^{ix})$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(e^{ix})|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(e^{ix})$ and $m_i$ in place of $\Re(e^{ix})$
    ///   and $m_r$.
    ///
    /// Here $p$ is the precision of the input.
    ///
    /// See [`ComplexFloat::cis_prec_round`] for the special cases and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::cis_prec_round`] instead. If you know you'll be using `Nearest` for both
    /// parts, consider using [`Cis`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n (\log n)^3 \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `x.significant_bits()`, and $e$ is the
    /// exponent of `x` (0 if it is negative).
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the result cannot be
    /// represented exactly with the precision of the result.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::{ComplexFloat, Float};
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Float::from_str("2.7182818").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexFloat::cis_round(x.clone(), Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-0.9117339104+0.4107813127i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::cis_round(x, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-0.9117339030+0.4107813127i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn cis_round(
        x: Float,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = x.significant_bits();
        from_polar_form_helper(&Float::ONE, &x, None, (prec, prec), (rm_re, rm_im))
    }

    /// Computes $e^{ix}$, where $x$ is a [`Float`], rounding the real part of the result with
    /// `rm_re` and the imaginary part with `rm_im`, and returning the result as a [`ComplexFloat`].
    /// The [`Float`] is taken by reference. Two [`Ordering`]s are also returned, indicating whether
    /// the real and imaginary parts of the rounded result are less than, equal to, or greater than
    /// those of the exact result. Whenever a part of the result is NaN, its [`Ordering`] is
    /// `Equal`.
    ///
    /// Both parts of the output have the precision of the input. See [`RoundingMode`] for a
    /// description of the possible rounding modes.
    ///
    /// $$
    /// f(x,m_r,m_i) = e^{ix}+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(e^{ix})$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(e^{ix})$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re(e^{ix})|\rfloor-p+1}$.
    /// - If $\Re(e^{ix})$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(e^{ix})|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(e^{ix})$ and $m_i$ in place of $\Re(e^{ix})$
    ///   and $m_r$.
    ///
    /// Here $p$ is the precision of the input.
    ///
    /// See [`ComplexFloat::cis_prec_round`] for the special cases and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::cis_prec_round_ref`] instead. If you know you'll be using `Nearest` for both
    /// parts, consider using [`Cis`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n (\log n)^3 \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `x.significant_bits()`, and $e$ is the
    /// exponent of `x` (0 if it is negative).
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the result cannot be
    /// represented exactly with the precision of the result.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::{ComplexFloat, Float};
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Float::from_str("2.7182818").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexFloat::cis_round_ref(&x, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-0.9117339104+0.4107813127i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::cis_round_ref(&x, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-0.9117339030+0.4107813127i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn cis_round_ref(
        x: &Float,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = x.significant_bits();
        from_polar_form_helper(&Float::ONE, x, None, (prec, prec), (rm_re, rm_im))
    }

    /// Computes $e^{2\pi ix/u}$, where $x$ is a [`Float`] and $u$ is a [`u64`], rounding each part
    /// of the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`, and returning the result as a [`ComplexFloat`]. The [`Float`]
    /// is taken by value. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded result are less than, equal to, or greater than those of the
    /// exact result. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,u,p_r,p_i,m_r,m_i) = e^{2\pi ix/u}+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(e^{2\pi ix/u})$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(e^{2\pi ix/u})$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(e^{2\pi ix/u})|\rfloor-p_r+1}$.
    /// - If $\Re(e^{2\pi ix/u})$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(e^{2\pi ix/u})|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(e^{2\pi ix/u})$, $p_i$, and $m_i$ in place
    ///   of $\Re(e^{2\pi ix/u})$, $p_r$, and $m_r$.
    ///
    /// The real part is $\cos(2\pi x/u)$, and the imaginary part is $\sin(2\pi x/u)$. The angle $x$
    /// is measured in $u$ths of a turn. This is the complex number whose absolute value is 1 and
    /// whose argument is that angle; see [`ComplexFloat::from_polar_form_with_period_prec_round`]
    /// for other absolute values.
    ///
    /// Special cases:
    /// - $f(x,0)=\text{NaN}+\text{NaN}i$
    /// - $f(\text{NaN},u)=f(\pm\infty,u)=\text{NaN}+\text{NaN}i$
    /// - $f(\pm0.0,u)=1.0\pm0.0i$ if $u\neq 0$
    ///
    /// If the cosine is zero, the real part is $0.0$, and if the sine is zero, the imaginary part
    /// is a zero with the sign of $x$.
    ///
    /// Each part may underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::cis_with_period_prec`] instead. If you want both parts to have the precision
    /// of the input, consider using [`ComplexFloat::cis_with_period_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m \log m \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is
    /// `x.significant_bits()`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the result cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::{ComplexFloat, Float};
    /// use std::cmp::Ordering::*;
    ///
    /// // a sixth of a turn: the real part is exactly 1/2
    /// let x = Float::from_str("60.0").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::cis_with_period_prec_round(x, 360, 1, 20, Exact, Nearest);
    /// assert_eq!(z.to_string(), "0.50+0.86602497i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Less);
    ///
    /// let x = Float::from_str("100.0").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::cis_with_period_prec_round(x.clone(), 360, 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-0.180+0.98480797i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::cis_with_period_prec_round(x, 360, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-0.17364812+1.00i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn cis_with_period_prec_round(
        x: Float,
        u: u64,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        from_polar_form_helper(&Float::ONE, &x, Some(u), (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes $e^{2\pi ix/u}$, where $x$ is a [`Float`] and $u$ is a [`u64`], rounding each part
    /// of the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`, and returning the result as a [`ComplexFloat`]. The [`Float`]
    /// is taken by reference. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded result are less than, equal to, or greater than those of the
    /// exact result. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,u,p_r,p_i,m_r,m_i) = e^{2\pi ix/u}+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(e^{2\pi ix/u})$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(e^{2\pi ix/u})$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(e^{2\pi ix/u})|\rfloor-p_r+1}$.
    /// - If $\Re(e^{2\pi ix/u})$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(e^{2\pi ix/u})|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(e^{2\pi ix/u})$, $p_i$, and $m_i$ in place
    ///   of $\Re(e^{2\pi ix/u})$, $p_r$, and $m_r$.
    ///
    /// The real part is $\cos(2\pi x/u)$, and the imaginary part is $\sin(2\pi x/u)$. The angle $x$
    /// is measured in $u$ths of a turn. This is the complex number whose absolute value is 1 and
    /// whose argument is that angle; see [`ComplexFloat::from_polar_form_with_period_prec_round`]
    /// for other absolute values.
    ///
    /// Special cases:
    /// - $f(x,0)=\text{NaN}+\text{NaN}i$
    /// - $f(\text{NaN},u)=f(\pm\infty,u)=\text{NaN}+\text{NaN}i$
    /// - $f(\pm0.0,u)=1.0\pm0.0i$ if $u\neq 0$
    ///
    /// If the cosine is zero, the real part is $0.0$, and if the sine is zero, the imaginary part
    /// is a zero with the sign of $x$.
    ///
    /// Each part may underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::cis_with_period_prec_ref`] instead. If you want both parts to have the
    /// precision of the input, consider using [`ComplexFloat::cis_with_period_round_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m \log m \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is
    /// `x.significant_bits()`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the result cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::{ComplexFloat, Float};
    /// use std::cmp::Ordering::*;
    ///
    /// // a sixth of a turn: the real part is exactly 1/2
    /// let x = Float::from_str("60.0").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::cis_with_period_prec_round_ref(&x, 360, 1, 20, Exact, Nearest);
    /// assert_eq!(z.to_string(), "0.50+0.86602497i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Less);
    ///
    /// let x = Float::from_str("100.0").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::cis_with_period_prec_round_ref(&x, 360, 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-0.180+0.98480797i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::cis_with_period_prec_round_ref(&x, 360, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-0.17364812+1.00i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn cis_with_period_prec_round_ref(
        x: &Float,
        u: u64,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        from_polar_form_helper(&Float::ONE, x, Some(u), (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes $e^{2\pi ix/u}$, where $x$ is a [`Float`] and $u$ is a [`u64`], rounding the real
    /// part of the result to the nearest value with `prec_re` bits, and the imaginary part to the
    /// nearest value with `prec_im` bits, and returning the result as a [`ComplexFloat`]. The
    /// [`Float`] is taken by value. Two [`Ordering`]s are also returned, indicating whether the
    /// real and imaginary parts of the rounded result are less than, equal to, or greater than
    /// those of the exact result. Whenever a part of the result is NaN, its [`Ordering`] is
    /// `Equal`.
    ///
    /// If a part is equidistant from two values with the specified precision, the one with fewer 1s
    /// in its binary expansion is chosen. See [`RoundingMode`] for a description of the `Nearest`
    /// rounding mode.
    ///
    /// $$
    /// f(x,u,p_r,p_i) = e^{2\pi ix/u}+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(e^{2\pi ix/u})$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(e^{2\pi ix/u})$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(e^{2\pi ix/u})|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(e^{2\pi ix/u})$ and $p_i$ in place of
    ///   $\Re(e^{2\pi ix/u})$ and $p_r$.
    ///
    /// See [`ComplexFloat::cis_with_period_prec_round`] for the special cases and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::cis_with_period_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m \log m \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is
    /// `x.significant_bits()`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::{ComplexFloat, Float};
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Float::from_str("100.0").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexFloat::cis_with_period_prec(x.clone(), 360, 5, 20);
    /// assert_eq!(z.to_string(), "-0.172+0.98480797i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::cis_with_period_prec(x, 360, 20, 5);
    /// assert_eq!(z.to_string(), "-0.17364812+1.00i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn cis_with_period_prec(
        x: Float,
        u: u64,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        from_polar_form_helper(
            &Float::ONE,
            &x,
            Some(u),
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }

    /// Computes $e^{2\pi ix/u}$, where $x$ is a [`Float`] and $u$ is a [`u64`], rounding the real
    /// part of the result to the nearest value with `prec_re` bits, and the imaginary part to the
    /// nearest value with `prec_im` bits, and returning the result as a [`ComplexFloat`]. The
    /// [`Float`] is taken by reference. Two [`Ordering`]s are also returned, indicating whether the
    /// real and imaginary parts of the rounded result are less than, equal to, or greater than
    /// those of the exact result. Whenever a part of the result is NaN, its [`Ordering`] is
    /// `Equal`.
    ///
    /// If a part is equidistant from two values with the specified precision, the one with fewer 1s
    /// in its binary expansion is chosen. See [`RoundingMode`] for a description of the `Nearest`
    /// rounding mode.
    ///
    /// $$
    /// f(x,u,p_r,p_i) = e^{2\pi ix/u}+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(e^{2\pi ix/u})$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(e^{2\pi ix/u})$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(e^{2\pi ix/u})|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(e^{2\pi ix/u})$ and $p_i$ in place of
    ///   $\Re(e^{2\pi ix/u})$ and $p_r$.
    ///
    /// See [`ComplexFloat::cis_with_period_prec_round`] for the special cases and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::cis_with_period_prec_round_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m \log m \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is
    /// `x.significant_bits()`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::{ComplexFloat, Float};
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Float::from_str("100.0").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexFloat::cis_with_period_prec_ref(&x, 360, 5, 20);
    /// assert_eq!(z.to_string(), "-0.172+0.98480797i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::cis_with_period_prec_ref(&x, 360, 20, 5);
    /// assert_eq!(z.to_string(), "-0.17364812+1.00i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn cis_with_period_prec_ref(
        x: &Float,
        u: u64,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        from_polar_form_helper(
            &Float::ONE,
            x,
            Some(u),
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }

    /// Computes $e^{2\pi ix/u}$, where $x$ is a [`Float`] and $u$ is a [`u64`], rounding the real
    /// part of the result with `rm_re` and the imaginary part with `rm_im`, and returning the
    /// result as a [`ComplexFloat`]. The [`Float`] is taken by value. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded result are less
    /// than, equal to, or greater than those of the exact result. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// Both parts of the output have the precision of the input. See [`RoundingMode`] for a
    /// description of the possible rounding modes.
    ///
    /// $$
    /// f(x,u,m_r,m_i) = e^{2\pi ix/u}+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(e^{2\pi ix/u})$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(e^{2\pi ix/u})$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(e^{2\pi ix/u})|\rfloor-p+1}$.
    /// - If $\Re(e^{2\pi ix/u})$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(e^{2\pi ix/u})|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(e^{2\pi ix/u})$ and $m_i$ in place of
    ///   $\Re(e^{2\pi ix/u})$ and $m_r$.
    ///
    /// Here $p$ is the precision of the input.
    ///
    /// See [`ComplexFloat::cis_with_period_prec_round`] for the special cases and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::cis_with_period_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `x.significant_bits()`.
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the result cannot be
    /// represented exactly with the precision of the result.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::{ComplexFloat, Float};
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Float::from_str("100.0").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexFloat::cis_with_period_round(x.clone(), 360, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-0.180+1.00i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::cis_with_period_round(x, 360, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-0.172+1.00i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn cis_with_period_round(
        x: Float,
        u: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = x.significant_bits();
        from_polar_form_helper(&Float::ONE, &x, Some(u), (prec, prec), (rm_re, rm_im))
    }

    /// Computes $e^{2\pi ix/u}$, where $x$ is a [`Float`] and $u$ is a [`u64`], rounding the real
    /// part of the result with `rm_re` and the imaginary part with `rm_im`, and returning the
    /// result as a [`ComplexFloat`]. The [`Float`] is taken by reference. Two [`Ordering`]s are
    /// also returned, indicating whether the real and imaginary parts of the rounded result are
    /// less than, equal to, or greater than those of the exact result. Whenever a part of the
    /// result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// Both parts of the output have the precision of the input. See [`RoundingMode`] for a
    /// description of the possible rounding modes.
    ///
    /// $$
    /// f(x,u,m_r,m_i) = e^{2\pi ix/u}+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(e^{2\pi ix/u})$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(e^{2\pi ix/u})$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(e^{2\pi ix/u})|\rfloor-p+1}$.
    /// - If $\Re(e^{2\pi ix/u})$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(e^{2\pi ix/u})|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(e^{2\pi ix/u})$ and $m_i$ in place of
    ///   $\Re(e^{2\pi ix/u})$ and $m_r$.
    ///
    /// Here $p$ is the precision of the input.
    ///
    /// See [`ComplexFloat::cis_with_period_prec_round`] for the special cases and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::cis_with_period_prec_round_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `x.significant_bits()`.
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the result cannot be
    /// represented exactly with the precision of the result.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::{ComplexFloat, Float};
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Float::from_str("100.0").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexFloat::cis_with_period_round_ref(&x, 360, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-0.180+1.00i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::cis_with_period_round_ref(&x, 360, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-0.172+1.00i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn cis_with_period_round_ref(
        x: &Float,
        u: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = x.significant_bits();
        from_polar_form_helper(&Float::ONE, x, Some(u), (prec, prec), (rm_re, rm_im))
    }

    /// Computes $e^{\pi ix}$, where $x$ is a [`Float`], rounding each part of the result: the real
    /// part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`,
    /// and returning the result as a [`ComplexFloat`]. The [`Float`] is taken by value. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded result are less than, equal to, or greater than those of the exact result. Whenever
    /// a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = e^{\pi ix}+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(e^{\pi ix})$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed
    ///   to be 0.
    /// - If $\Re(e^{\pi ix})$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(e^{\pi ix})|\rfloor-p_r+1}$.
    /// - If $\Re(e^{\pi ix})$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re(e^{\pi ix})|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(e^{\pi ix})$, $p_i$, and $m_i$ in place of
    ///   $\Re(e^{\pi ix})$, $p_r$, and $m_r$.
    ///
    /// The real part is $\cos(\pi x)$, and the imaginary part is $\sin(\pi x)$. The angle is given
    /// as a multiple of half a turn. This is the complex number whose absolute value is 1 and whose
    /// argument is that angle; see [`ComplexFloat::from_polar_form_pi_prec_round`] for other
    /// absolute values.
    ///
    /// Special cases:
    /// - $f(\text{NaN})=f(\pm\infty)=\text{NaN}+\text{NaN}i$
    /// - $f(\pm0.0)=1.0\pm0.0i$
    ///
    /// If the cosine is zero, the real part is $0.0$, and if the sine is zero, the imaginary part
    /// is a zero with the sign of $x$.
    ///
    /// Each part may underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::cis_pi_prec`] instead. If you want both parts to have the precision of the
    /// input, consider using [`ComplexFloat::cis_pi_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m \log m \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is
    /// `x.significant_bits()`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the result cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::{ComplexFloat, Float};
    /// use std::cmp::Ordering::*;
    ///
    /// // a quarter of a turn: the result is i
    /// let x = Float::from_str("0.5").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexFloat::cis_pi_prec_round(x, 1, 1, Exact, Exact);
    /// assert_eq!(z.to_string(), "1.0i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Equal);
    ///
    /// let x = Float::from_str("0.7").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexFloat::cis_pi_prec_round(x.clone(), 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-0.562+0.83147049i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::cis_pi_prec_round(x, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-0.55557060+0.844i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn cis_pi_prec_round(
        x: Float,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        from_polar_form_helper(&Float::ONE, &x, Some(2), (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes $e^{\pi ix}$, where $x$ is a [`Float`], rounding each part of the result: the real
    /// part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`,
    /// and returning the result as a [`ComplexFloat`]. The [`Float`] is taken by reference. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded result are less than, equal to, or greater than those of the exact result. Whenever
    /// a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = e^{\pi ix}+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(e^{\pi ix})$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed
    ///   to be 0.
    /// - If $\Re(e^{\pi ix})$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(e^{\pi ix})|\rfloor-p_r+1}$.
    /// - If $\Re(e^{\pi ix})$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re(e^{\pi ix})|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(e^{\pi ix})$, $p_i$, and $m_i$ in place of
    ///   $\Re(e^{\pi ix})$, $p_r$, and $m_r$.
    ///
    /// The real part is $\cos(\pi x)$, and the imaginary part is $\sin(\pi x)$. The angle is given
    /// as a multiple of half a turn. This is the complex number whose absolute value is 1 and whose
    /// argument is that angle; see [`ComplexFloat::from_polar_form_pi_prec_round`] for other
    /// absolute values.
    ///
    /// Special cases:
    /// - $f(\text{NaN})=f(\pm\infty)=\text{NaN}+\text{NaN}i$
    /// - $f(\pm0.0)=1.0\pm0.0i$
    ///
    /// If the cosine is zero, the real part is $0.0$, and if the sine is zero, the imaginary part
    /// is a zero with the sign of $x$.
    ///
    /// Each part may underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::cis_pi_prec_ref`] instead. If you want both parts to have the precision of
    /// the input, consider using [`ComplexFloat::cis_pi_round_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m \log m \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is
    /// `x.significant_bits()`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the result cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::{ComplexFloat, Float};
    /// use std::cmp::Ordering::*;
    ///
    /// // a quarter of a turn: the result is i
    /// let x = Float::from_str("0.5").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexFloat::cis_pi_prec_round_ref(&x, 1, 1, Exact, Exact);
    /// assert_eq!(z.to_string(), "1.0i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Equal);
    ///
    /// let x = Float::from_str("0.7").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexFloat::cis_pi_prec_round_ref(&x, 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-0.562+0.83147049i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::cis_pi_prec_round_ref(&x, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-0.55557060+0.844i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn cis_pi_prec_round_ref(
        x: &Float,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        from_polar_form_helper(&Float::ONE, x, Some(2), (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes $e^{\pi ix}$, where $x$ is a [`Float`], rounding the real part of the result to the
    /// nearest value with `prec_re` bits, and the imaginary part to the nearest value with
    /// `prec_im` bits, and returning the result as a [`ComplexFloat`]. The [`Float`] is taken by
    /// value. Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts
    /// of the rounded result are less than, equal to, or greater than those of the exact result.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part is equidistant from two values with the specified precision, the one with fewer 1s
    /// in its binary expansion is chosen. See [`RoundingMode`] for a description of the `Nearest`
    /// rounding mode.
    ///
    /// $$
    /// f(x,p_r,p_i) = e^{\pi ix}+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(e^{\pi ix})$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed
    ///   to be 0.
    /// - If $\Re(e^{\pi ix})$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(e^{\pi ix})|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(e^{\pi ix})$ and $p_i$ in place of
    ///   $\Re(e^{\pi ix})$ and $p_r$.
    ///
    /// See [`ComplexFloat::cis_pi_prec_round`] for the special cases and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::cis_pi_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m \log m \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is
    /// `x.significant_bits()`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::{ComplexFloat, Float};
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Float::from_str("0.7").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexFloat::cis_pi_prec(x.clone(), 5, 20);
    /// assert_eq!(z.to_string(), "-0.562+0.83146954i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::cis_pi_prec(x, 20, 5);
    /// assert_eq!(z.to_string(), "-0.55557060+0.844i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn cis_pi_prec(x: Float, prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        from_polar_form_helper(
            &Float::ONE,
            &x,
            Some(2),
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }

    /// Computes $e^{\pi ix}$, where $x$ is a [`Float`], rounding the real part of the result to the
    /// nearest value with `prec_re` bits, and the imaginary part to the nearest value with
    /// `prec_im` bits, and returning the result as a [`ComplexFloat`]. The [`Float`] is taken by
    /// reference. Two [`Ordering`]s are also returned, indicating whether the real and imaginary
    /// parts of the rounded result are less than, equal to, or greater than those of the exact
    /// result. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part is equidistant from two values with the specified precision, the one with fewer 1s
    /// in its binary expansion is chosen. See [`RoundingMode`] for a description of the `Nearest`
    /// rounding mode.
    ///
    /// $$
    /// f(x,p_r,p_i) = e^{\pi ix}+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(e^{\pi ix})$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed
    ///   to be 0.
    /// - If $\Re(e^{\pi ix})$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(e^{\pi ix})|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(e^{\pi ix})$ and $p_i$ in place of
    ///   $\Re(e^{\pi ix})$ and $p_r$.
    ///
    /// See [`ComplexFloat::cis_pi_prec_round`] for the special cases and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::cis_pi_prec_round_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m \log m \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is
    /// `x.significant_bits()`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::{ComplexFloat, Float};
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Float::from_str("0.7").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexFloat::cis_pi_prec_ref(&x, 5, 20);
    /// assert_eq!(z.to_string(), "-0.562+0.83146954i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::cis_pi_prec_ref(&x, 20, 5);
    /// assert_eq!(z.to_string(), "-0.55557060+0.844i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn cis_pi_prec_ref(x: &Float, prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        from_polar_form_helper(
            &Float::ONE,
            x,
            Some(2),
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }

    /// Computes $e^{\pi ix}$, where $x$ is a [`Float`], rounding the real part of the result with
    /// `rm_re` and the imaginary part with `rm_im`, and returning the result as a [`ComplexFloat`].
    /// The [`Float`] is taken by value. Two [`Ordering`]s are also returned, indicating whether the
    /// real and imaginary parts of the rounded result are less than, equal to, or greater than
    /// those of the exact result. Whenever a part of the result is NaN, its [`Ordering`] is
    /// `Equal`.
    ///
    /// Both parts of the output have the precision of the input. See [`RoundingMode`] for a
    /// description of the possible rounding modes.
    ///
    /// $$
    /// f(x,m_r,m_i) = e^{\pi ix}+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(e^{\pi ix})$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed
    ///   to be 0.
    /// - If $\Re(e^{\pi ix})$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(e^{\pi ix})|\rfloor-p+1}$.
    /// - If $\Re(e^{\pi ix})$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re(e^{\pi ix})|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(e^{\pi ix})$ and $m_i$ in place of
    ///   $\Re(e^{\pi ix})$ and $m_r$.
    ///
    /// Here $p$ is the precision of the input.
    ///
    /// See [`ComplexFloat::cis_pi_prec_round`] for the special cases and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::cis_pi_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `x.significant_bits()`.
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the result cannot be
    /// represented exactly with the precision of the result.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::{ComplexFloat, Float};
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Float::from_str("0.7").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexFloat::cis_pi_round(x.clone(), Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-0.562+0.875i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::cis_pi_round(x, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-0.562+0.812i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn cis_pi_round(
        x: Float,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = x.significant_bits();
        from_polar_form_helper(&Float::ONE, &x, Some(2), (prec, prec), (rm_re, rm_im))
    }

    /// Computes $e^{\pi ix}$, where $x$ is a [`Float`], rounding the real part of the result with
    /// `rm_re` and the imaginary part with `rm_im`, and returning the result as a [`ComplexFloat`].
    /// The [`Float`] is taken by reference. Two [`Ordering`]s are also returned, indicating whether
    /// the real and imaginary parts of the rounded result are less than, equal to, or greater than
    /// those of the exact result. Whenever a part of the result is NaN, its [`Ordering`] is
    /// `Equal`.
    ///
    /// Both parts of the output have the precision of the input. See [`RoundingMode`] for a
    /// description of the possible rounding modes.
    ///
    /// $$
    /// f(x,m_r,m_i) = e^{\pi ix}+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(e^{\pi ix})$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed
    ///   to be 0.
    /// - If $\Re(e^{\pi ix})$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(e^{\pi ix})|\rfloor-p+1}$.
    /// - If $\Re(e^{\pi ix})$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re(e^{\pi ix})|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(e^{\pi ix})$ and $m_i$ in place of
    ///   $\Re(e^{\pi ix})$ and $m_r$.
    ///
    /// Here $p$ is the precision of the input.
    ///
    /// See [`ComplexFloat::cis_pi_prec_round`] for the special cases and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::cis_pi_prec_round_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `x.significant_bits()`.
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the result cannot be
    /// represented exactly with the precision of the result.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::{ComplexFloat, Float};
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Float::from_str("0.7").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexFloat::cis_pi_round_ref(&x, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-0.562+0.875i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::cis_pi_round_ref(&x, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-0.562+0.812i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn cis_pi_round_ref(
        x: &Float,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = x.significant_bits();
        from_polar_form_helper(&Float::ONE, x, Some(2), (prec, prec), (rm_re, rm_im))
    }
}

impl Cis<Float> for ComplexFloat {
    /// Computes $e^{ix}$, where $x$ is a [`Float`], rounding both parts of the result to the
    /// nearest value, and returning the result as a [`ComplexFloat`]. The [`Float`] is taken by
    /// value.
    ///
    /// Both parts of the output have the precision of the input. If a part is equidistant from two
    /// [`Float`]s with that precision, the one with fewer 1s in its binary expansion is chosen. See
    /// [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x) = e^{ix}+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(e^{ix})$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(e^{ix})$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(e^{ix})|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(e^{ix})$ in place of $\Re(e^{ix})$.
    ///
    /// Here $p$ is the precision of the input.
    ///
    /// See [`ComplexFloat::cis_prec_round`] for the special cases and underflow.
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::cis_round`] instead.
    /// If you want to specify the output precisions, consider using [`ComplexFloat::cis_prec`]. If
    /// you want both of these things, consider using [`ComplexFloat::cis_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n (\log n)^3 \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `x.significant_bits()`, and $e$ is the
    /// exponent of `x` (0 if it is negative).
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::trigonometric::traits::Cis;
    /// use malachite_float::{ComplexFloat, Float};
    ///
    /// let x = Float::from_str("2.7182818").unwrap();
    /// assert_eq!(
    ///     ComplexFloat::cis(x).to_string(),
    ///     "-0.9117339030+0.4107813127i"
    /// );
    ///
    /// let x = Float::from_str("-0.0").unwrap();
    /// assert_eq!(ComplexFloat::cis(x).to_string(), "1.0-0.0i");
    /// ```
    #[inline]
    fn cis(x: Float) -> Self {
        Self::cis_round(x, Nearest, Nearest).0
    }
}

impl Cis<&Float> for ComplexFloat {
    /// Computes $e^{ix}$, where $x$ is a [`Float`], rounding both parts of the result to the
    /// nearest value, and returning the result as a [`ComplexFloat`]. The [`Float`] is taken by
    /// reference.
    ///
    /// Both parts of the output have the precision of the input. If a part is equidistant from two
    /// [`Float`]s with that precision, the one with fewer 1s in its binary expansion is chosen. See
    /// [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x) = e^{ix}+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(e^{ix})$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(e^{ix})$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(e^{ix})|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(e^{ix})$ in place of $\Re(e^{ix})$.
    ///
    /// Here $p$ is the precision of the input.
    ///
    /// See [`ComplexFloat::cis_prec_round`] for the special cases and underflow.
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::cis_round`] instead.
    /// If you want to specify the output precisions, consider using [`ComplexFloat::cis_prec`]. If
    /// you want both of these things, consider using [`ComplexFloat::cis_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n (\log n)^3 \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `x.significant_bits()`, and $e$ is the
    /// exponent of `x` (0 if it is negative).
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::trigonometric::traits::Cis;
    /// use malachite_float::{ComplexFloat, Float};
    ///
    /// let x = Float::from_str("2.7182818").unwrap();
    /// assert_eq!(
    ///     ComplexFloat::cis(&x).to_string(),
    ///     "-0.9117339030+0.4107813127i"
    /// );
    ///
    /// let x = Float::from_str("-0.0").unwrap();
    /// assert_eq!(ComplexFloat::cis(&x).to_string(), "1.0-0.0i");
    /// ```
    #[inline]
    fn cis(x: &Float) -> Self {
        Self::cis_round_ref(x, Nearest, Nearest).0
    }
}
