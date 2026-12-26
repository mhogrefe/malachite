// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::exponential::exp_gaussian_rational::*;
use crate::complex_big_exponent_float::exponential::exp_x_minus_1::*;
use crate::complex_big_exponent_float::rounding::{beside, refine, refine_absolute, working_prec};
use crate::complex_big_exponent_float::trigonometric::from_polar_form_rational::*;
use core::cmp::Ordering::{self, *};
use core::cmp::max;
use malachite_base::num::basic::traits::{NegativeOne, One, Two};
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::gaussian_integer::GaussianInteger;
use malachite_nz::integer::Integer;
use malachite_nz::natural::Natural;
use malachite_q::Rational;
use malachite_q::gaussian_rational::GaussianRational;

// The real part of the sum of x^k / k! for 1 <= k <= n, as a numerator and a denominator.
fn sum_series(x: &GaussianRational, n: u64) -> (BigExponentFloat, BigExponentFloat) {
    let (x_numerator, x_denominator) = (x.numerator_ref(), x.denominator_ref());
    // The sum is x(1 + x/2(1 + x/3(... (1 + x/n)))).
    let mut numerator = GaussianInteger::ONE;
    let mut denominator = Natural::ONE;
    for k in (2..=n).rev() {
        numerator *= x_numerator;
        denominator *= x_denominator;
        denominator *= Natural::from(k);
        numerator.real += Integer::from(&denominator);
    }
    numerator *= x_numerator;
    denominator *= x_denominator;
    (
        BigExponentFloat::from(numerator.real),
        BigExponentFloat::from(denominator),
    )
}

// This is `unrounded_exp_x_minus_1` for `Rational`s. b is nonzero.
pub(crate) fn unrounded_exp_x_minus_1_rational(
    a: &Rational,
    b: &Rational,
    (prec_re, prec_im): (u64, u64),
) -> ComplexBigExponentFloat {
    let b_log = b.floor_log_base_2_abs();
    let log = if *a == 0u32 {
        b_log
    } else {
        max(a.floor_log_base_2_abs(), b_log)
    };
    // |a + bi| < 2^g
    let g = Integer::from(log) + Integer::TWO;
    let real = if series_is_fast(&g, prec_re) {
        let x = GaussianRational::from_real_and_imaginary(a.clone(), b.clone());
        Some(real_part_from_series(
            &g,
            prec_re,
            |n| sum_series(&x, n),
            |(numerator, denominator), t, w| {
                (numerator - t * denominator)
                    .div_prec_val_ref(denominator, w)
                    .0
            },
        ))
    } else {
        None
    };
    let g = exp_error_exponent_rational(a, b);
    let imaginary = nudged_imaginary_part_rational(a, b, &g, prec_im);
    let (real, imaginary) = match (real, imaginary) {
        (Some(real), Some(imaginary)) => return ComplexBigExponentFloat { real, imaginary },
        parts => parts,
    };
    let w = working_prec(max(prec_re, prec_im));
    let r = BigExponentFloat::exp_rational_prec_ref(a, w).0;
    let [(cos, _), (sin, _)] = cos_and_sin_rational(b, None, w);
    // Three roundings give a relative error of slightly over 3 * 2^-w at most.
    ComplexBigExponentFloat {
        real: real.unwrap_or_else(|| {
            if *a <= -Integer::from(prec_re + 2) {
                return beside(BigExponentFloat::NEGATIVE_ONE, cos > 0u32, prec_re);
            }
            let q = subtract_1(cos.mul_prec_val_ref(&r, w).0, w);
            refine_absolute(q, prec_re, w, |w| {
                let x = BigExponentFloat::cos_rational_prec_ref(b, w)
                    .0
                    .mul_prec(BigExponentFloat::exp_rational_prec_ref(a, w).0, w)
                    .0;
                subtract_1(x, w)
            })
        }),
        imaginary: imaginary.unwrap_or_else(|| {
            refine(sin.mul_prec_val_ref(&r, w).0, prec_im, w, |w| {
                BigExponentFloat::sin_rational_prec_ref(b, w)
                    .0
                    .mul_prec(BigExponentFloat::exp_rational_prec_ref(a, w).0, w)
                    .0
            })
        }),
    }
}

fn exp_x_minus_1_gaussian_rational_helper(
    x: &GaussianRational,
    (prec_re, prec_im): (u64, u64),
    (rm_re, rm_im): (RoundingMode, RoundingMode),
) -> (ComplexBigExponentFloat, Ordering, Ordering) {
    assert_ne!(prec_re, 0);
    assert_ne!(prec_im, 0);
    let (a, b) = (x.real(), x.imaginary());
    if b == 0u32 {
        let (real, o_re) = BigExponentFloat::exp_x_minus_1_rational_prec_round(a, prec_re, rm_re);
        return (ComplexBigExponentFloat::from(real), o_re, Equal);
    }
    unrounded_exp_x_minus_1_rational(&a, &b, (prec_re, prec_im))
        .round_to_prec_round(prec_re, prec_im, rm_re, rm_im)
}

impl ComplexBigExponentFloat {
    /// Computes $e^x-1$, where $x$ is a [`GaussianRational`], rounding each part of the result: the
    /// real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with
    /// `rm_im`, and returning the result as a [`ComplexBigExponentFloat`]. The [`GaussianRational`]
    /// is taken by value. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded result are less than, equal to, or greater than those of the
    /// exact result.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = e^x-1+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(e^x-1)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(e^x-1)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(e^x-1)|\rfloor-p_r+1}$.
    /// - If $\Re(e^x-1)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(e^x-1)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(e^x-1)$, $p_i$, and $m_i$ in place of
    ///   $\Re(e^x-1)$, $p_r$, and $m_r$.
    ///
    /// The [`GaussianRational`] is not rounded first, so each part of the result is rounded only
    /// once. If $x=a+bi$, the result is $(e^a\cos b-1)+e^a\sin(b)i$. The real part is accurate even
    /// if $e^a\cos b$ is close to 1, in which case computing the exponential and then subtracting 1
    /// would lose precision.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::exp_x_minus_1_gaussian_rational_prec`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = GaussianRational::from_str("3/5-4i/7").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::exp_x_minus_1_gaussian_rational_prec_round(
    ///     x.clone(),
    ///     5,
    ///     20,
    ///     Floor,
    ///     Ceiling,
    /// );
    /// assert_eq!(z.to_string(), "0.531-0.9854641i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::exp_x_minus_1_gaussian_rational_prec_round(
    ///     x, 20, 5, Nearest, Nearest,
    /// );
    /// assert_eq!(z.to_string(), "0.53263760-1.0i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn exp_x_minus_1_gaussian_rational_prec_round(
        x: GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        exp_x_minus_1_gaussian_rational_helper(&x, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes $e^x-1$, where $x$ is a [`GaussianRational`], rounding each part of the result: the
    /// real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with
    /// `rm_im`, and returning the result as a [`ComplexBigExponentFloat`]. The [`GaussianRational`]
    /// is taken by reference. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded result are less than, equal to, or greater than those of the
    /// exact result.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = e^x-1+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(e^x-1)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(e^x-1)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(e^x-1)|\rfloor-p_r+1}$.
    /// - If $\Re(e^x-1)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(e^x-1)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(e^x-1)$, $p_i$, and $m_i$ in place of
    ///   $\Re(e^x-1)$, $p_r$, and $m_r$.
    ///
    /// The [`GaussianRational`] is not rounded first, so each part of the result is rounded only
    /// once. If $x=a+bi$, the result is $(e^a\cos b-1)+e^a\sin(b)i$. The real part is accurate even
    /// if $e^a\cos b$ is close to 1, in which case computing the exponential and then subtracting 1
    /// would lose precision.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::exp_x_minus_1_gaussian_rational_prec`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = GaussianRational::from_str("3/5-4i/7").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::exp_x_minus_1_gaussian_rational_prec_round_ref(
    ///         &x, 5, 20, Floor, Ceiling,
    ///     );
    /// assert_eq!(z.to_string(), "0.531-0.9854641i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::exp_x_minus_1_gaussian_rational_prec_round_ref(
    ///         &x, 20, 5, Nearest, Nearest,
    ///     );
    /// assert_eq!(z.to_string(), "0.53263760-1.0i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn exp_x_minus_1_gaussian_rational_prec_round_ref(
        x: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        exp_x_minus_1_gaussian_rational_helper(x, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes $e^x-1$, where $x$ is a [`GaussianRational`], rounding the real part of the result
    /// to the nearest value with `prec_re` bits, and the imaginary part to the nearest value with
    /// `prec_im` bits, and returning the result as a [`ComplexBigExponentFloat`]. The
    /// [`GaussianRational`] is taken by value. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded result are less than, equal to, or
    /// greater than those of the exact result.
    ///
    /// $$
    /// f(x,p_r,p_i) = e^x-1+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(e^x-1)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(e^x-1)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(e^x-1)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(e^x-1)$ and $p_i$ in place of $\Re(e^x-1)$
    ///   and $p_r$.
    ///
    /// The [`GaussianRational`] is not rounded first, so each part of the result is rounded only
    /// once. If $x=a+bi$, the result is $(e^a\cos b-1)+e^a\sin(b)i$. The real part is accurate even
    /// if $e^a\cos b$ is close to 1, in which case computing the exponential and then subtracting 1
    /// would lose precision.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::exp_x_minus_1_gaussian_rational_prec_round`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = GaussianRational::from_str("3/5-4i/7").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::exp_x_minus_1_gaussian_rational_prec(x.clone(), 5, 20);
    /// assert_eq!(z.to_string(), "0.531-0.9854641i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::exp_x_minus_1_gaussian_rational_prec(x, 20, 5);
    /// assert_eq!(z.to_string(), "0.53263760-1.0i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn exp_x_minus_1_gaussian_rational_prec(
        x: GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        exp_x_minus_1_gaussian_rational_helper(&x, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes $e^x-1$, where $x$ is a [`GaussianRational`], rounding the real part of the result
    /// to the nearest value with `prec_re` bits, and the imaginary part to the nearest value with
    /// `prec_im` bits, and returning the result as a [`ComplexBigExponentFloat`]. The
    /// [`GaussianRational`] is taken by reference. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded result are less than, equal to, or
    /// greater than those of the exact result.
    ///
    /// $$
    /// f(x,p_r,p_i) = e^x-1+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(e^x-1)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(e^x-1)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(e^x-1)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(e^x-1)$ and $p_i$ in place of $\Re(e^x-1)$
    ///   and $p_r$.
    ///
    /// The [`GaussianRational`] is not rounded first, so each part of the result is rounded only
    /// once. If $x=a+bi$, the result is $(e^a\cos b-1)+e^a\sin(b)i$. The real part is accurate even
    /// if $e^a\cos b$ is close to 1, in which case computing the exponential and then subtracting 1
    /// would lose precision.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::exp_x_minus_1_gaussian_rational_prec_round`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = GaussianRational::from_str("3/5-4i/7").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::exp_x_minus_1_gaussian_rational_prec_ref(&x, 5, 20);
    /// assert_eq!(z.to_string(), "0.531-0.9854641i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::exp_x_minus_1_gaussian_rational_prec_ref(&x, 20, 5);
    /// assert_eq!(z.to_string(), "0.53263760-1.0i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn exp_x_minus_1_gaussian_rational_prec_ref(
        x: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        exp_x_minus_1_gaussian_rational_helper(x, (prec_re, prec_im), (Nearest, Nearest))
    }
}
