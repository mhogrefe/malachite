// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::ComplexFloat;
use crate::complex_float::trigonometric::from_polar_form_rational::from_polar_form_rational_helper;
use core::cmp::Ordering;
use malachite_base::num::basic::traits::One;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_q::Rational;

impl ComplexFloat {
    /// Computes $e^{ix}$, where $x$ is a [`Rational`](malachite_q::Rational), rounding each part of
    /// the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`, and returning the result as a [`ComplexFloat`]. The
    /// [`Rational`] is taken by value. Two [`Ordering`]s are also returned, indicating whether the
    /// real and imaginary parts of the rounded result are less than, equal to, or greater than
    /// those of the exact result.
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
    /// [`ComplexFloat::from_polar_form_rational_prec_round`] for other absolute values.
    ///
    /// Special case:
    /// - $f(0)=1$
    ///
    /// Each part may underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::cis_rational_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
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
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("3/5").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::cis_rational_prec_round(x.clone(), 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.812+0.56464291i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::cis_rational_prec_round(x, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.82533550+0.562i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn cis_rational_prec_round(
        x: Rational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        from_polar_form_rational_helper(
            &Rational::ONE,
            &x,
            None,
            (prec_re, prec_im),
            (rm_re, rm_im),
        )
    }

    /// Computes $e^{ix}$, where $x$ is a [`Rational`](malachite_q::Rational), rounding each part of
    /// the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`, and returning the result as a [`ComplexFloat`]. The
    /// [`Rational`] is taken by reference. Two [`Ordering`]s are also returned, indicating whether
    /// the real and imaginary parts of the rounded result are less than, equal to, or greater than
    /// those of the exact result.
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
    /// [`ComplexFloat::from_polar_form_rational_prec_round`] for other absolute values.
    ///
    /// Special case:
    /// - $f(0)=1$
    ///
    /// Each part may underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::cis_rational_prec_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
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
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("3/5").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::cis_rational_prec_round_ref(&x, 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.812+0.56464291i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::cis_rational_prec_round_ref(&x, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.82533550+0.562i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn cis_rational_prec_round_ref(
        x: &Rational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        from_polar_form_rational_helper(&Rational::ONE, x, None, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes $e^{ix}$, where $x$ is a [`Rational`](malachite_q::Rational), rounding the real
    /// part of the result to the nearest value with `prec_re` bits, and the imaginary part to the
    /// nearest value with `prec_im` bits, and returning the result as a [`ComplexFloat`]. The
    /// [`Rational`] is taken by value. Two [`Ordering`]s are also returned, indicating whether the
    /// real and imaginary parts of the rounded result are less than, equal to, or greater than
    /// those of the exact result.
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
    /// See [`ComplexFloat::cis_rational_prec_round`] for the special cases and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::cis_rational_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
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
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("3/5").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexFloat::cis_rational_prec(x.clone(), 5, 20);
    /// assert_eq!(z.to_string(), "0.812+0.56464291i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::cis_rational_prec(x, 20, 5);
    /// assert_eq!(z.to_string(), "0.82533550+0.562i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn cis_rational_prec(
        x: Rational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        from_polar_form_rational_helper(
            &Rational::ONE,
            &x,
            None,
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }

    /// Computes $e^{ix}$, where $x$ is a [`Rational`](malachite_q::Rational), rounding the real
    /// part of the result to the nearest value with `prec_re` bits, and the imaginary part to the
    /// nearest value with `prec_im` bits, and returning the result as a [`ComplexFloat`]. The
    /// [`Rational`] is taken by reference. Two [`Ordering`]s are also returned, indicating whether
    /// the real and imaginary parts of the rounded result are less than, equal to, or greater than
    /// those of the exact result.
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
    /// See [`ComplexFloat::cis_rational_prec_round`] for the special cases and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::cis_rational_prec_round_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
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
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("3/5").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexFloat::cis_rational_prec_ref(&x, 5, 20);
    /// assert_eq!(z.to_string(), "0.812+0.56464291i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::cis_rational_prec_ref(&x, 20, 5);
    /// assert_eq!(z.to_string(), "0.82533550+0.562i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn cis_rational_prec_ref(
        x: &Rational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        from_polar_form_rational_helper(
            &Rational::ONE,
            x,
            None,
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }

    /// Computes $e^{2\pi ix/u}$, where $x$ is a [`Rational`](malachite_q::Rational) and $u$ is a
    /// [`u64`], rounding each part of the result: the real part to `prec_re` bits with `rm_re`, and
    /// the imaginary part to `prec_im` bits with `rm_im`, and returning the result as a
    /// [`ComplexFloat`]. The [`Rational`] is taken by value. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the rounded result are less than, equal
    /// to, or greater than those of the exact result.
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
    /// whose argument is that angle; see
    /// [`ComplexFloat::from_polar_form_with_period_rational_prec_round`] for other absolute values.
    ///
    /// Special cases:
    /// - $f(x,0)=\text{NaN}+\text{NaN}i$
    /// - $f(0,u)=1$ if $u\neq 0$
    ///
    /// If the cosine is zero, the real part is $0.0$, and if the sine is zero, the imaginary part
    /// is a zero with the sign of $x$, where 0 counts as positive.
    ///
    /// Each part may underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::cis_with_period_rational_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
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
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// // a sixth of a turn: the real part is exactly 1/2
    /// let x = Rational::from_str("60").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::cis_with_period_rational_prec_round(x, 360, 1, 20, Exact, Nearest);
    /// assert_eq!(z.to_string(), "0.50+0.86602497i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Less);
    ///
    /// let x = Rational::from_str("100/3").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexFloat::cis_with_period_rational_prec_round(
    ///     x.clone(),
    ///     360,
    ///     5,
    ///     20,
    ///     Floor,
    ///     Ceiling,
    /// );
    /// assert_eq!(z.to_string(), "0.812+0.54950905i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::cis_with_period_rational_prec_round(x, 360, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.83548737+0.562i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn cis_with_period_rational_prec_round(
        x: Rational,
        u: u64,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        from_polar_form_rational_helper(
            &Rational::ONE,
            &x,
            Some(u),
            (prec_re, prec_im),
            (rm_re, rm_im),
        )
    }

    /// Computes $e^{2\pi ix/u}$, where $x$ is a [`Rational`](malachite_q::Rational) and $u$ is a
    /// [`u64`], rounding each part of the result: the real part to `prec_re` bits with `rm_re`, and
    /// the imaginary part to `prec_im` bits with `rm_im`, and returning the result as a
    /// [`ComplexFloat`]. The [`Rational`] is taken by reference. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded result are less
    /// than, equal to, or greater than those of the exact result.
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
    /// whose argument is that angle; see
    /// [`ComplexFloat::from_polar_form_with_period_rational_prec_round`] for other absolute values.
    ///
    /// Special cases:
    /// - $f(x,0)=\text{NaN}+\text{NaN}i$
    /// - $f(0,u)=1$ if $u\neq 0$
    ///
    /// If the cosine is zero, the real part is $0.0$, and if the sine is zero, the imaginary part
    /// is a zero with the sign of $x$, where 0 counts as positive.
    ///
    /// Each part may underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::cis_with_period_rational_prec_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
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
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// // a sixth of a turn: the real part is exactly 1/2
    /// let x = Rational::from_str("60").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexFloat::cis_with_period_rational_prec_round_ref(
    ///     &x, 360, 1, 20, Exact, Nearest,
    /// );
    /// assert_eq!(z.to_string(), "0.50+0.86602497i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Less);
    ///
    /// let x = Rational::from_str("100/3").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexFloat::cis_with_period_rational_prec_round_ref(
    ///     &x, 360, 5, 20, Floor, Ceiling,
    /// );
    /// assert_eq!(z.to_string(), "0.812+0.54950905i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::cis_with_period_rational_prec_round_ref(
    ///     &x, 360, 20, 5, Nearest, Nearest,
    /// );
    /// assert_eq!(z.to_string(), "0.83548737+0.562i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn cis_with_period_rational_prec_round_ref(
        x: &Rational,
        u: u64,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        from_polar_form_rational_helper(
            &Rational::ONE,
            x,
            Some(u),
            (prec_re, prec_im),
            (rm_re, rm_im),
        )
    }

    /// Computes $e^{2\pi ix/u}$, where $x$ is a [`Rational`](malachite_q::Rational) and $u$ is a
    /// [`u64`], rounding the real part of the result to the nearest value with `prec_re` bits, and
    /// the imaginary part to the nearest value with `prec_im` bits, and returning the result as a
    /// [`ComplexFloat`]. The [`Rational`] is taken by value. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the rounded result are less than, equal
    /// to, or greater than those of the exact result.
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
    /// See [`ComplexFloat::cis_with_period_rational_prec_round`] for the special cases and
    /// underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::cis_with_period_rational_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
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
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("100/3").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexFloat::cis_with_period_rational_prec(x.clone(), 360, 5, 20);
    /// assert_eq!(z.to_string(), "0.844+0.54950905i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::cis_with_period_rational_prec(x, 360, 20, 5);
    /// assert_eq!(z.to_string(), "0.83548737+0.562i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn cis_with_period_rational_prec(
        x: Rational,
        u: u64,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        from_polar_form_rational_helper(
            &Rational::ONE,
            &x,
            Some(u),
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }

    /// Computes $e^{2\pi ix/u}$, where $x$ is a [`Rational`](malachite_q::Rational) and $u$ is a
    /// [`u64`], rounding the real part of the result to the nearest value with `prec_re` bits, and
    /// the imaginary part to the nearest value with `prec_im` bits, and returning the result as a
    /// [`ComplexFloat`]. The [`Rational`] is taken by reference. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded result are less
    /// than, equal to, or greater than those of the exact result.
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
    /// See [`ComplexFloat::cis_with_period_rational_prec_round`] for the special cases and
    /// underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::cis_with_period_rational_prec_round_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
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
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("100/3").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexFloat::cis_with_period_rational_prec_ref(&x, 360, 5, 20);
    /// assert_eq!(z.to_string(), "0.844+0.54950905i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::cis_with_period_rational_prec_ref(&x, 360, 20, 5);
    /// assert_eq!(z.to_string(), "0.83548737+0.562i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn cis_with_period_rational_prec_ref(
        x: &Rational,
        u: u64,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        from_polar_form_rational_helper(
            &Rational::ONE,
            x,
            Some(u),
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }

    /// Computes $e^{\pi ix}$, where $x$ is a [`Rational`](malachite_q::Rational), rounding each
    /// part of the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`, and returning the result as a [`ComplexFloat`]. The
    /// [`Rational`] is taken by value. Two [`Ordering`]s are also returned, indicating whether the
    /// real and imaginary parts of the rounded result are less than, equal to, or greater than
    /// those of the exact result.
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
    /// argument is that angle; see [`ComplexFloat::from_polar_form_pi_rational_prec_round`] for
    /// other absolute values.
    ///
    /// Special case:
    /// - $f(0)=1$
    ///
    /// If the cosine is zero, the real part is $0.0$, and if the sine is zero, the imaginary part
    /// is a zero with the sign of $x$, where 0 counts as positive.
    ///
    /// Each part may underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::cis_pi_rational_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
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
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// // a sixth of a turn: the real part is exactly 1/2
    /// let x = Rational::from_str("1/3").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::cis_pi_rational_prec_round(x, 1, 20, Exact, Nearest);
    /// assert_eq!(z.to_string(), "0.50+0.86602497i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Less);
    ///
    /// let x = Rational::from_str("3/7").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::cis_pi_rational_prec_round(x.clone(), 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.219+0.97492886i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::cis_pi_rational_prec_round(x, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.22252083+0.969i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn cis_pi_rational_prec_round(
        x: Rational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        from_polar_form_rational_helper(
            &Rational::ONE,
            &x,
            Some(2),
            (prec_re, prec_im),
            (rm_re, rm_im),
        )
    }

    /// Computes $e^{\pi ix}$, where $x$ is a [`Rational`](malachite_q::Rational), rounding each
    /// part of the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`, and returning the result as a [`ComplexFloat`]. The
    /// [`Rational`] is taken by reference. Two [`Ordering`]s are also returned, indicating whether
    /// the real and imaginary parts of the rounded result are less than, equal to, or greater than
    /// those of the exact result.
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
    /// argument is that angle; see [`ComplexFloat::from_polar_form_pi_rational_prec_round`] for
    /// other absolute values.
    ///
    /// Special case:
    /// - $f(0)=1$
    ///
    /// If the cosine is zero, the real part is $0.0$, and if the sine is zero, the imaginary part
    /// is a zero with the sign of $x$, where 0 counts as positive.
    ///
    /// Each part may underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::cis_pi_rational_prec_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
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
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// // a sixth of a turn: the real part is exactly 1/2
    /// let x = Rational::from_str("1/3").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::cis_pi_rational_prec_round_ref(&x, 1, 20, Exact, Nearest);
    /// assert_eq!(z.to_string(), "0.50+0.86602497i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Less);
    ///
    /// let x = Rational::from_str("3/7").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::cis_pi_rational_prec_round_ref(&x, 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.219+0.97492886i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::cis_pi_rational_prec_round_ref(&x, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.22252083+0.969i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn cis_pi_rational_prec_round_ref(
        x: &Rational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        from_polar_form_rational_helper(
            &Rational::ONE,
            x,
            Some(2),
            (prec_re, prec_im),
            (rm_re, rm_im),
        )
    }

    /// Computes $e^{\pi ix}$, where $x$ is a [`Rational`](malachite_q::Rational), rounding the real
    /// part of the result to the nearest value with `prec_re` bits, and the imaginary part to the
    /// nearest value with `prec_im` bits, and returning the result as a [`ComplexFloat`]. The
    /// [`Rational`] is taken by value. Two [`Ordering`]s are also returned, indicating whether the
    /// real and imaginary parts of the rounded result are less than, equal to, or greater than
    /// those of the exact result.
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
    /// See [`ComplexFloat::cis_pi_rational_prec_round`] for the special cases and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::cis_pi_rational_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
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
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("3/7").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexFloat::cis_pi_rational_prec(x.clone(), 5, 20);
    /// assert_eq!(z.to_string(), "0.219+0.97492790i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::cis_pi_rational_prec(x, 20, 5);
    /// assert_eq!(z.to_string(), "0.22252083+0.969i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn cis_pi_rational_prec(
        x: Rational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        from_polar_form_rational_helper(
            &Rational::ONE,
            &x,
            Some(2),
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }

    /// Computes $e^{\pi ix}$, where $x$ is a [`Rational`](malachite_q::Rational), rounding the real
    /// part of the result to the nearest value with `prec_re` bits, and the imaginary part to the
    /// nearest value with `prec_im` bits, and returning the result as a [`ComplexFloat`]. The
    /// [`Rational`] is taken by reference. Two [`Ordering`]s are also returned, indicating whether
    /// the real and imaginary parts of the rounded result are less than, equal to, or greater than
    /// those of the exact result.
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
    /// See [`ComplexFloat::cis_pi_rational_prec_round`] for the special cases and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::cis_pi_rational_prec_round_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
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
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("3/7").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexFloat::cis_pi_rational_prec_ref(&x, 5, 20);
    /// assert_eq!(z.to_string(), "0.219+0.97492790i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::cis_pi_rational_prec_ref(&x, 20, 5);
    /// assert_eq!(z.to_string(), "0.22252083+0.969i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn cis_pi_rational_prec_ref(
        x: &Rational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        from_polar_form_rational_helper(
            &Rational::ONE,
            x,
            Some(2),
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }
}
