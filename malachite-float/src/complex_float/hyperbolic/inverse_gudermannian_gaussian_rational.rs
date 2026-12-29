// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::ComplexFloat;
use crate::complex_float::hyperbolic::gudermannian_gaussian_rational::gudermannian_rational_parts;
use core::cmp::Ordering;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_q::gaussian_rational::GaussianRational;

fn inverse_gudermannian_gaussian_rational_helper(
    x: &GaussianRational,
    (prec_re, prec_im): (u64, u64),
    (rm_re, rm_im): (RoundingMode, RoundingMode),
) -> (ComplexFloat, Ordering, Ordering) {
    let [(imaginary, o_im), (real, o_re)] =
        gudermannian_rational_parts(x.imaginary(), &x.real(), [prec_im, prec_re], [rm_im, rm_re]);
    (ComplexFloat { real, imaginary }, o_re, o_im)
}

impl ComplexFloat {
    /// Computes $\operatorname{gd}^{-1}(x)$, the value of the inverse Gudermannian function at a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational) $x$, rounding each
    /// part of the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`, and returning the result as a [`ComplexFloat`]. The
    /// [`GaussianRational`] is taken by value. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded value are less than, equal to, or
    /// greater than those of the exact value. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = \operatorname{gd}^{-1}(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\operatorname{gd}^{-1}(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be
    ///   ignored or assumed to be 0.
    /// - If $\Re(\operatorname{gd}^{-1}(x))$ is finite and nonzero, and $m_r$ is not `Nearest`,
    ///   then $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\operatorname{gd}^{-1}(x))|\rfloor-p_r+1}$.
    /// - If $\Re(\operatorname{gd}^{-1}(x))$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\operatorname{gd}^{-1}(x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\operatorname{gd}^{-1}(x))$, $p_i$, and
    ///   $m_i$ in place of $\Re(\operatorname{gd}^{-1}(x))$, $p_r$, and $m_r$.
    ///
    /// $\operatorname{gd}^{-1}(x)=2\operatorname{artanh}(\tan(x/2))$, with the principal values of
    /// the inverse hyperbolic tangent. If $x=a+bi$, the real part is $\operatorname{artanh}(\sin
    /// a/\cosh b)$, and the imaginary part is the argument of $\cos a+i\sinh b$. The
    /// [`GaussianRational`] is not rounded first, so each part of the result is rounded only once.
    ///
    /// The branch cuts consist of the real numbers $a$ with $\cos a<0$. If $x$ is on one of them,
    /// the result is the limit from above: for example,
    /// $\operatorname{gd}^{-1}(2)=\operatorname{artanh}(\sin2)+\pi i$. If $x$ is real and
    /// $|x|<\pi/2$, the result is that of the [real
    /// function](crate::Float::inverse_gudermannian_rational_prec_round), which is NaN for other
    /// numbers.
    ///
    /// Special case:
    /// - $f(0)=0$
    ///
    /// A part of the result that is exactly zero is positive.
    ///
    /// Each part may underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::inverse_gudermannian_gaussian_rational_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the numerators and the denominator of `x`.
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
    /// let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexFloat::inverse_gudermannian_gaussian_rational_prec_round(
    ///     x.clone(),
    ///     5,
    ///     20,
    ///     Floor,
    ///     Ceiling,
    /// );
    /// assert_eq!(z.to_string(), "0.0430-1.4456882i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::inverse_gudermannian_gaussian_rational_prec_round(
    ///     x, 20, 5, Nearest, Nearest,
    /// );
    /// assert_eq!(z.to_string(), "0.043192148-1.44i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn inverse_gudermannian_gaussian_rational_prec_round(
        x: GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        inverse_gudermannian_gaussian_rational_helper(&x, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes $\operatorname{gd}^{-1}(x)$, the value of the inverse Gudermannian function at a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational) $x$, rounding each
    /// part of the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`, and returning the result as a [`ComplexFloat`]. The
    /// [`GaussianRational`] is taken by reference. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded value are less than, equal to, or
    /// greater than those of the exact value. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = \operatorname{gd}^{-1}(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\operatorname{gd}^{-1}(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be
    ///   ignored or assumed to be 0.
    /// - If $\Re(\operatorname{gd}^{-1}(x))$ is finite and nonzero, and $m_r$ is not `Nearest`,
    ///   then $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\operatorname{gd}^{-1}(x))|\rfloor-p_r+1}$.
    /// - If $\Re(\operatorname{gd}^{-1}(x))$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\operatorname{gd}^{-1}(x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\operatorname{gd}^{-1}(x))$, $p_i$, and
    ///   $m_i$ in place of $\Re(\operatorname{gd}^{-1}(x))$, $p_r$, and $m_r$.
    ///
    /// $\operatorname{gd}^{-1}(x)=2\operatorname{artanh}(\tan(x/2))$, with the principal values of
    /// the inverse hyperbolic tangent. If $x=a+bi$, the real part is $\operatorname{artanh}(\sin
    /// a/\cosh b)$, and the imaginary part is the argument of $\cos a+i\sinh b$. The
    /// [`GaussianRational`] is not rounded first, so each part of the result is rounded only once.
    ///
    /// The branch cuts consist of the real numbers $a$ with $\cos a<0$. If $x$ is on one of them,
    /// the result is the limit from above: for example,
    /// $\operatorname{gd}^{-1}(2)=\operatorname{artanh}(\sin2)+\pi i$. If $x$ is real and
    /// $|x|<\pi/2$, the result is that of the [real
    /// function](crate::Float::inverse_gudermannian_rational_prec_round), which is NaN for other
    /// numbers.
    ///
    /// Special case:
    /// - $f(0)=0$
    ///
    /// A part of the result that is exactly zero is positive.
    ///
    /// Each part may underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::inverse_gudermannian_gaussian_rational_prec_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the numerators and the denominator of `x`.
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
    /// let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexFloat::inverse_gudermannian_gaussian_rational_prec_round_ref(
    ///     &x, 5, 20, Floor, Ceiling,
    /// );
    /// assert_eq!(z.to_string(), "0.0430-1.4456882i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::inverse_gudermannian_gaussian_rational_prec_round_ref(
    ///     &x, 20, 5, Nearest, Nearest,
    /// );
    /// assert_eq!(z.to_string(), "0.043192148-1.44i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn inverse_gudermannian_gaussian_rational_prec_round_ref(
        x: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        inverse_gudermannian_gaussian_rational_helper(x, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes $\operatorname{gd}^{-1}(x)$, the value of the inverse Gudermannian function at a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational) $x$, rounding the
    /// real part of the result to the nearest value with `prec_re` bits, and the imaginary part to
    /// the nearest value with `prec_im` bits, and returning the result as a [`ComplexFloat`]. The
    /// [`GaussianRational`] is taken by value. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded value are less than, equal to, or
    /// greater than those of the exact value. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// If a part of the value is equidistant from two values with the specified precision, the one
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,p_r,p_i) = \operatorname{gd}^{-1}(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\operatorname{gd}^{-1}(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be
    ///   ignored or assumed to be 0.
    /// - If $\Re(\operatorname{gd}^{-1}(x))$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\operatorname{gd}^{-1}(x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\operatorname{gd}^{-1}(x))$ and $p_i$ in
    ///   place of $\Re(\operatorname{gd}^{-1}(x))$ and $p_r$.
    ///
    /// See [`ComplexFloat::inverse_gudermannian_gaussian_rational_prec_round`] for the special
    /// cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::inverse_gudermannian_gaussian_rational_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the numerators and the denominator of `x`.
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
    /// let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::inverse_gudermannian_gaussian_rational_prec(x.clone(), 5, 20);
    /// assert_eq!(z.to_string(), "0.0430-1.4456902i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::inverse_gudermannian_gaussian_rational_prec(x, 20, 5);
    /// assert_eq!(z.to_string(), "0.043192148-1.44i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn inverse_gudermannian_gaussian_rational_prec(
        x: GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        inverse_gudermannian_gaussian_rational_helper(&x, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes $\operatorname{gd}^{-1}(x)$, the value of the inverse Gudermannian function at a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational) $x$, rounding the
    /// real part of the result to the nearest value with `prec_re` bits, and the imaginary part to
    /// the nearest value with `prec_im` bits, and returning the result as a [`ComplexFloat`]. The
    /// [`GaussianRational`] is taken by reference. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded value are less than, equal to, or
    /// greater than those of the exact value. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// If a part of the value is equidistant from two values with the specified precision, the one
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,p_r,p_i) = \operatorname{gd}^{-1}(x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\operatorname{gd}^{-1}(x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be
    ///   ignored or assumed to be 0.
    /// - If $\Re(\operatorname{gd}^{-1}(x))$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\operatorname{gd}^{-1}(x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\operatorname{gd}^{-1}(x))$ and $p_i$ in
    ///   place of $\Re(\operatorname{gd}^{-1}(x))$ and $p_r$.
    ///
    /// See [`ComplexFloat::inverse_gudermannian_gaussian_rational_prec_round`] for the special
    /// cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::inverse_gudermannian_gaussian_rational_prec_round_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the numerators and the denominator of `x`.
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
    /// let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::inverse_gudermannian_gaussian_rational_prec_ref(&x, 5, 20);
    /// assert_eq!(z.to_string(), "0.0430-1.4456902i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::inverse_gudermannian_gaussian_rational_prec_ref(&x, 20, 5);
    /// assert_eq!(z.to_string(), "0.043192148-1.44i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn inverse_gudermannian_gaussian_rational_prec_ref(
        x: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        inverse_gudermannian_gaussian_rational_helper(x, (prec_re, prec_im), (Nearest, Nearest))
    }
}
