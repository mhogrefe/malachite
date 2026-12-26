// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::exponential::exp::exp_error_exponent;
use crate::complex_big_exponent_float::rounding::{nudged, refine, working_prec};
use crate::complex_big_exponent_float::trigonometric::from_polar_form_rational::*;
use core::cmp::Ordering::{self, *};
use core::cmp::max;
use malachite_base::num::arithmetic::traits::Square;
use malachite_base::num::basic::traits::One;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::integer::Integer;
use malachite_q::Rational;
use malachite_q::gaussian_rational::GaussianRational;

// This is `exceeds_limit` from `exp.rs` for `Rational`s.
fn exceeds_limit_rational(a: &Rational, b: &Rational, n: u32) -> Option<bool> {
    let b_squared = b.square();
    let d = a * Rational::from(n) - &b_squared;
    if d <= 0u32 {
        Some(false)
    } else if d >= b_squared.square() >> 2u32 {
        Some(true)
    } else {
        None
    }
}

// This is `nudged_imaginary_part` from `exp.rs` for `Rational`s.
//
// If a and b are tiny, the loop for the imaginary part only takes too long if b is dyadic.
// Otherwise the part is close to b, whose distance from the numbers with one more bit than the
// precision is limited by its denominator.
pub(crate) fn nudged_imaginary_part_rational(
    a: &Rational,
    b: &Rational,
    g: &Integer,
    prec: u64,
) -> Option<BigExponentFloat> {
    if *g <= -Integer::from(prec) {
        BigExponentFloat::try_from(b)
            .ok()
            .and_then(|v| nudged(v, !exceeds_limit_rational(a, b, 6)?, g, prec))
    } else {
        None
    }
}

// This is `exp_error_exponent` from `exp.rs` for `Rational`s.
pub(crate) fn exp_error_exponent_rational(a: &Rational, b: &Rational) -> Integer {
    exp_error_exponent(
        (*a != 0u32).then(|| Integer::from(a.floor_log_base_2_abs() + 1)),
        Integer::from(b.floor_log_base_2_abs() + 1),
    )
}

// This is `unrounded_exp` for `Rational`s. b is nonzero.
pub(crate) fn unrounded_exp_rational(
    a: &Rational,
    b: &Rational,
    (prec_re, prec_im): (u64, u64),
) -> ComplexBigExponentFloat {
    let g = exp_error_exponent_rational(a, b);
    let real = if g <= -Integer::from(prec_re) {
        exceeds_limit_rational(a, b, 2).and_then(|e| nudged(BigExponentFloat::ONE, !e, &g, prec_re))
    } else {
        None
    };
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
            refine(cos.mul_prec_val_ref(&r, w).0, prec_re, w, |w| {
                BigExponentFloat::cos_rational_prec_ref(b, w)
                    .0
                    .mul_prec(BigExponentFloat::exp_rational_prec_ref(a, w).0, w)
                    .0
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

fn exp_gaussian_rational_helper(
    x: &GaussianRational,
    (prec_re, prec_im): (u64, u64),
    (rm_re, rm_im): (RoundingMode, RoundingMode),
) -> (ComplexBigExponentFloat, Ordering, Ordering) {
    assert_ne!(prec_re, 0);
    assert_ne!(prec_im, 0);
    let (a, b) = (x.real(), x.imaginary());
    if b == 0u32 {
        let (real, o_re) = BigExponentFloat::exp_rational_prec_round(a, prec_re, rm_re);
        return (ComplexBigExponentFloat::from(real), o_re, Equal);
    }
    unrounded_exp_rational(&a, &b, (prec_re, prec_im))
        .round_to_prec_round(prec_re, prec_im, rm_re, rm_im)
}

impl ComplexBigExponentFloat {
    /// Computes the exponential of a [`GaussianRational`], rounding each part of the result: the
    /// real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with
    /// `rm_im`, and returning the result as a [`ComplexBigExponentFloat`]. The [`GaussianRational`]
    /// is taken by value. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded result are less than, equal to, or greater than those of the
    /// exact result.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) =
    /// e^x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(e^x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(e^x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(e^x)|\rfloor-p_r+1}$.
    /// - If $\Re(e^x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(e^x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(e^x)$, $p_i$, and $m_i$ in place of
    ///   $\Re(e^x)$, $p_r$, and $m_r$.
    ///
    /// The [`GaussianRational`] is not rounded first, so each part of the result is rounded only
    /// once. If $x=a+bi$, the exponential is $e^a\cos b+e^a\sin(b)i$.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::exp_gaussian_rational_prec`] instead.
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
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::exp_gaussian_rational_prec_round(
    ///     x.clone(),
    ///     5,
    ///     20,
    ///     Floor,
    ///     Ceiling,
    /// );
    /// assert_eq!(z.to_string(), "1.5-0.9854641i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::exp_gaussian_rational_prec_round(x, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "1.5326366-1.0i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn exp_gaussian_rational_prec_round(
        x: GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        exp_gaussian_rational_helper(&x, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes the exponential of a [`GaussianRational`], rounding each part of the result: the
    /// real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with
    /// `rm_im`, and returning the result as a [`ComplexBigExponentFloat`]. The [`GaussianRational`]
    /// is taken by reference. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded result are less than, equal to, or greater than those of the
    /// exact result.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) =
    /// e^x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(e^x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(e^x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(e^x)|\rfloor-p_r+1}$.
    /// - If $\Re(e^x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(e^x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(e^x)$, $p_i$, and $m_i$ in place of
    ///   $\Re(e^x)$, $p_r$, and $m_r$.
    ///
    /// The [`GaussianRational`] is not rounded first, so each part of the result is rounded only
    /// once. If $x=a+bi$, the exponential is $e^a\cos b+e^a\sin(b)i$.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::exp_gaussian_rational_prec`] instead.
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
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::exp_gaussian_rational_prec_round_ref(
    ///     &x, 5, 20, Floor, Ceiling,
    /// );
    /// assert_eq!(z.to_string(), "1.5-0.9854641i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::exp_gaussian_rational_prec_round_ref(
    ///     &x, 20, 5, Nearest, Nearest,
    /// );
    /// assert_eq!(z.to_string(), "1.5326366-1.0i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn exp_gaussian_rational_prec_round_ref(
        x: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        exp_gaussian_rational_helper(x, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes the exponential of a [`GaussianRational`], rounding the real part of the result to
    /// the nearest value with `prec_re` bits, and the imaginary part to the nearest value with
    /// `prec_im` bits, and returning the result as a [`ComplexBigExponentFloat`]. The
    /// [`GaussianRational`] is taken by value. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded result are less than, equal to, or
    /// greater than those of the exact result.
    ///
    /// $$
    /// f(x,p_r,p_i) =
    /// e^x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(e^x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(e^x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(e^x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(e^x)$ and $p_i$ in place of $\Re(e^x)$ and
    ///   $p_r$.
    ///
    /// The [`GaussianRational`] is not rounded first, so each part of the result is rounded only
    /// once. If $x=a+bi$, the exponential is $e^a\cos b+e^a\sin(b)i$.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::exp_gaussian_rational_prec_round`] instead.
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
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::exp_gaussian_rational_prec(x.clone(), 5, 20);
    /// assert_eq!(z.to_string(), "1.56-0.9854641i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::exp_gaussian_rational_prec(x, 20, 5);
    /// assert_eq!(z.to_string(), "1.5326366-1.0i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn exp_gaussian_rational_prec(
        x: GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        exp_gaussian_rational_helper(&x, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes the exponential of a [`GaussianRational`], rounding the real part of the result to
    /// the nearest value with `prec_re` bits, and the imaginary part to the nearest value with
    /// `prec_im` bits, and returning the result as a [`ComplexBigExponentFloat`]. The
    /// [`GaussianRational`] is taken by reference. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded result are less than, equal to, or
    /// greater than those of the exact result.
    ///
    /// $$
    /// f(x,p_r,p_i) =
    /// e^x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(e^x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(e^x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(e^x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(e^x)$ and $p_i$ in place of $\Re(e^x)$ and
    ///   $p_r$.
    ///
    /// The [`GaussianRational`] is not rounded first, so each part of the result is rounded only
    /// once. If $x=a+bi$, the exponential is $e^a\cos b+e^a\sin(b)i$.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::exp_gaussian_rational_prec_round`] instead.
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
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::exp_gaussian_rational_prec_ref(&x, 5, 20);
    /// assert_eq!(z.to_string(), "1.56-0.9854641i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::exp_gaussian_rational_prec_ref(&x, 20, 5);
    /// assert_eq!(z.to_string(), "1.5326366-1.0i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn exp_gaussian_rational_prec_ref(
        x: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        exp_gaussian_rational_helper(x, (prec_re, prec_im), (Nearest, Nearest))
    }
}
