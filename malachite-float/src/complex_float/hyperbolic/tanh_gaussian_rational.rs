// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::complex_big_exponent_float::hyperbolic::tanh::TanhParts;
use crate::complex_big_exponent_float::hyperbolic::tanh_gaussian_rational::unrounded_tanh_rational;
use crate::complex_float::exponential::exp_gaussian_rational::clamped_real_part_rational;
use crate::{ComplexFloat, Float};
use core::cmp::Ordering;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_q::Rational;
use malachite_q::gaussian_rational::GaussianRational;

// This is `tanh_parts` from `tanh.rs` for `Rational`s.
pub(crate) fn tanh_rational_parts(
    a: Rational,
    b: &Rational,
    precs: TanhParts<u64>,
    rms: TanhParts<RoundingMode>,
) -> TanhParts<(Float, Ordering)> {
    assert!(!precs.contains(&0));
    let [real, imaginary] = unrounded_tanh_rational(&clamped_real_part_rational(a), b, precs);
    [
        Float::from_big_exponent_float_prec_round(real, precs[0], rms[0]),
        Float::from_big_exponent_float_prec_round(imaginary, precs[1], rms[1]),
    ]
}

fn tanh_gaussian_rational_helper(
    x: &GaussianRational,
    (prec_re, prec_im): (u64, u64),
    (rm_re, rm_im): (RoundingMode, RoundingMode),
) -> (ComplexFloat, Ordering, Ordering) {
    let [(real, o_re), (imaginary, o_im)] =
        tanh_rational_parts(x.real(), &x.imaginary(), [prec_re, prec_im], [rm_re, rm_im]);
    (ComplexFloat { real, imaginary }, o_re, o_im)
}

impl ComplexFloat {
    /// Computes the hyperbolic tangent of a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), rounding each part
    /// of the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`. The [`GaussianRational`] is taken by value. Two [`Ordering`]s
    /// are also returned, indicating whether the real and imaginary parts of the rounded hyperbolic
    /// tangent are less than, equal to, or greater than those of the exact hyperbolic tangent.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = \tanh x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\tanh x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\tanh x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re(\tanh x)|\rfloor-p_r+1}$.
    /// - If $\Re(\tanh x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re(\tanh x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\tanh x)$, $p_i$, and $m_i$ in place of
    ///   $\Re(\tanh x)$, $p_r$, and $m_r$.
    ///
    /// If $x=a+bi$, the hyperbolic tangent is $(\sinh(a)\cosh a+\sin(b)\cos(b)i)/(\sinh^2 a+\cos^2
    /// b)$. Each part is rounded only once.
    ///
    /// Each part may overflow or underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::tanh_gaussian_rational_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n^{3/2} \log n \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is the
    /// maximum of the numbers of significant bits of the numerators and the denominator of `x`.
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
    /// let x = GaussianRational::from_str("3/5-4i/7").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::tanh_gaussian_rational_prec_round(x.clone(), 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.656-0.40878916i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::tanh_gaussian_rational_prec_round(x, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.67821121-0.406i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn tanh_gaussian_rational_prec_round(
        x: GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        tanh_gaussian_rational_helper(&x, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes the hyperbolic tangent of a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), rounding each part
    /// of the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`. The [`GaussianRational`] is taken by reference. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded hyperbolic tangent are less than, equal to, or greater than those of the exact
    /// hyperbolic tangent. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = \tanh x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\tanh x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\tanh x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re(\tanh x)|\rfloor-p_r+1}$.
    /// - If $\Re(\tanh x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re(\tanh x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\tanh x)$, $p_i$, and $m_i$ in place of
    ///   $\Re(\tanh x)$, $p_r$, and $m_r$.
    ///
    /// If $x=a+bi$, the hyperbolic tangent is $(\sinh(a)\cosh a+\sin(b)\cos(b)i)/(\sinh^2 a+\cos^2
    /// b)$. Each part is rounded only once.
    ///
    /// Each part may overflow or underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::tanh_gaussian_rational_prec_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n^{3/2} \log n \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is the
    /// maximum of the numbers of significant bits of the numerators and the denominator of `x`.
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
    /// let x = GaussianRational::from_str("3/5-4i/7").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::tanh_gaussian_rational_prec_round_ref(&x, 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.656-0.40878916i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::tanh_gaussian_rational_prec_round_ref(&x, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.67821121-0.406i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn tanh_gaussian_rational_prec_round_ref(
        x: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        tanh_gaussian_rational_helper(x, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes the hyperbolic tangent of a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), rounding each part
    /// of the result: the real part to the nearest value with `prec_re` bits, and the imaginary
    /// part to the nearest value with `prec_im` bits. The [`GaussianRational`] is taken by value.
    /// Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded hyperbolic tangent are less than, equal to, or greater than those of the exact
    /// hyperbolic tangent. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part is equidistant from two values with the specified precision, the one with fewer 1s
    /// in its binary expansion is chosen. See [`RoundingMode`] for a description of the `Nearest`
    /// rounding mode.
    ///
    /// $$
    /// f(x,p_r,p_i) = \tanh x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\tanh x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\tanh x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\tanh x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\tanh x)$ and $p_i$ in place of $\Re(\tanh
    ///   x)$ and $p_r$.
    ///
    /// See [`ComplexFloat::tanh_gaussian_rational_prec_round`] for overflow and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::tanh_gaussian_rational_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n^{3/2} \log n \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is the
    /// maximum of the numbers of significant bits of the numerators and the denominator of `x`.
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
    /// let x = GaussianRational::from_str("3/5-4i/7").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexFloat::tanh_gaussian_rational_prec(x.clone(), 5, 20);
    /// assert_eq!(z.to_string(), "0.688-0.40878916i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::tanh_gaussian_rational_prec(x, 20, 5);
    /// assert_eq!(z.to_string(), "0.67821121-0.406i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn tanh_gaussian_rational_prec(
        x: GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        tanh_gaussian_rational_helper(&x, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes the hyperbolic tangent of a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), rounding each part
    /// of the result: the real part to the nearest value with `prec_re` bits, and the imaginary
    /// part to the nearest value with `prec_im` bits. The [`GaussianRational`] is taken by
    /// reference. Two [`Ordering`]s are also returned, indicating whether the real and imaginary
    /// parts of the rounded hyperbolic tangent are less than, equal to, or greater than those of
    /// the exact hyperbolic tangent. Whenever a part of the result is NaN, its [`Ordering`] is
    /// `Equal`.
    ///
    /// If a part is equidistant from two values with the specified precision, the one with fewer 1s
    /// in its binary expansion is chosen. See [`RoundingMode`] for a description of the `Nearest`
    /// rounding mode.
    ///
    /// $$
    /// f(x,p_r,p_i) = \tanh x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\tanh x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\tanh x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\tanh x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\tanh x)$ and $p_i$ in place of $\Re(\tanh
    ///   x)$ and $p_r$.
    ///
    /// See [`ComplexFloat::tanh_gaussian_rational_prec_round`] for overflow and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::tanh_gaussian_rational_prec_round_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n^{3/2} \log n \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is the
    /// maximum of the numbers of significant bits of the numerators and the denominator of `x`.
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
    /// let x = GaussianRational::from_str("3/5-4i/7").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexFloat::tanh_gaussian_rational_prec_ref(&x, 5, 20);
    /// assert_eq!(z.to_string(), "0.688-0.40878916i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::tanh_gaussian_rational_prec_ref(&x, 20, 5);
    /// assert_eq!(z.to_string(), "0.67821121-0.406i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn tanh_gaussian_rational_prec_ref(
        x: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        tanh_gaussian_rational_helper(x, (prec_re, prec_im), (Nearest, Nearest))
    }
}
