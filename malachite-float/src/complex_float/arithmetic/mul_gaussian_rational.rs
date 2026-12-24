// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::InnerFloat::Finite;
use crate::complex_float::arithmetic::mul::recover_infinite_product;
use crate::complex_float::arithmetic::square::square_prec_of;
use crate::complex_float::comparison::cmp_abs::abs_is_infinite;
use crate::float::arithmetic::add_mul::add_scaled_round;
use crate::float::arithmetic::mul_add_mul::mul_add_mul_helper;
use crate::{ComplexFloat, Float};
use core::cmp::Ordering::{self, *};
use core::ops::{Mul, MulAssign};
use malachite_base::num::arithmetic::traits::Sign;
use malachite_base::num::basic::traits::{NegativeOne, One, Zero};
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::gaussian_integer::GaussianInteger;
use malachite_nz::integer::Integer;
use malachite_nz::natural::Natural;
use malachite_q::Rational;
use malachite_q::gaussian_rational::GaussianRational;

// A stand-in for an `Integer` in the rules for signs of zeros, infinities, and NaNs. A zero counts
// as positive.
pub(crate) fn sign_float(x: &Integer) -> Float {
    match x.sign() {
        Less => Float::NEGATIVE_ONE,
        Equal => Float::ZERO,
        Greater => Float::ONE,
    }
}

// (au + bv) / w, or (au - bv) / w if `neg` is true. All but the last step are exact.
pub(crate) fn mul_add_mul_div(
    (a, u): (&Float, &Integer),
    (b, v): (&Float, &Integer),
    w: &Natural,
    neg: bool,
    prec: u64,
    rm: RoundingMode,
) -> (Float, Ordering) {
    let term_is_zero = |x: &Float, y: &Integer| *x == 0u32 || *y == 0u32;
    if let (
        Float(Finite {
            sign: a_sign,
            exponent: a_exponent,
            significand: a_significand,
            ..
        }),
        Float(Finite {
            sign: b_sign,
            exponent: b_exponent,
            significand: b_significand,
            ..
        }),
    ) = (a, b)
        && *u != 0u32
        && *v != 0u32
    {
        assert_ne!(prec, 0);
        let low = |exponent: i32, significand: &Natural| {
            i64::from(exponent) - i64::exact_from(significand.significant_bits())
        };
        add_scaled_round(
            *a_sign == (*u > 0u32),
            &(a_significand * u.unsigned_abs_ref()),
            low(*a_exponent, a_significand),
            (*b_sign == (*v > 0u32)) != neg,
            &(b_significand * v.unsigned_abs_ref()),
            low(*b_exponent, b_significand),
            w,
            prec,
            rm,
        )
    } else if !a.is_finite() || !b.is_finite() || term_is_zero(a, u) && term_is_zero(b, v) {
        mul_add_mul_helper(a, &sign_float(u), b, &sign_float(v), neg, prec, rm)
    } else {
        let quotient =
            |n: &Integer| Rational::from_sign_and_naturals_ref(*n >= 0u32, n.unsigned_abs_ref(), w);
        if term_is_zero(b, v) {
            a.mul_rational_prec_round_ref_val(quotient(u), prec, rm)
        } else {
            let v = quotient(v);
            b.mul_rational_prec_round_ref_val(if neg { -v } else { v }, prec, rm)
        }
    }
}

fn mul_gaussian_rational_helper(
    x: &ComplexFloat,
    y: &GaussianRational,
    precs: (u64, u64),
    rms: (RoundingMode, RoundingMode),
) -> (ComplexFloat, Ordering, Ordering) {
    let (a, b) = (&x.real, &x.imaginary);
    let (
        GaussianInteger {
            real: c,
            imaginary: d,
        },
        w,
    ) = (y.numerator_ref(), y.denominator_ref());
    let (real, o_re) = mul_add_mul_div((a, c), (b, d), w, true, precs.0, rms.0);
    let (imaginary, o_im) = mul_add_mul_div((a, d), (b, c), w, false, precs.1, rms.1);
    if real.is_nan() && imaginary.is_nan() && abs_is_infinite(a, b) {
        let (real, imaginary) = recover_infinite_product((a, b), (&sign_float(c), &sign_float(d)));
        return (ComplexFloat { real, imaginary }, Equal, Equal);
    }
    (ComplexFloat { real, imaginary }, o_re, o_im)
}

impl ComplexFloat {
    /// Multiplies a [`ComplexFloat`] by a [`GaussianRational`], rounding each part of the result:
    /// the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with
    /// `rm_im`. Both are taken by value. Two [`Ordering`]s are also returned, indicating whether
    /// the real and imaginary parts of the rounded product are less than, equal to, or greater than
    /// those of the exact product. Whenever a part of the result is NaN, its [`Ordering`] is
    /// `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p_r,p_i,m_r,m_i) = xy+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be 0.
    /// - If $\Re(xy)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy)|\rfloor-p_r+1}$.
    /// - If $\Re(xy)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy)$, $p_r$, and $m_r$.
    ///
    /// If the [`ComplexFloat`] is $a+bi$ and the [`GaussianRational`] is $c+di$, the real part of
    /// the product is $ac-bd$ and the imaginary part is $ad+bc$. Each part is computed exactly and
    /// rounded once. Infinities are handled as in Annex G of the C99 standard: a value with an
    /// infinite part is an infinity, even if its other part is NaN, and its product with a nonzero
    /// [`GaussianRational`] always has an infinite part. A zero part of the [`GaussianRational`] is
    /// treated as a positive zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::mul_gaussian_rational_prec`] instead. If you want both parts to have the
    /// precision of the most precise part of the input, consider using
    /// [`ComplexFloat::mul_gaussian_rational_round`] instead. If both of these things are true,
    /// consider using `*` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of the [`ComplexFloat`] and of the
    /// [`GaussianRational`].
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the product cannot be represented exactly with the given precision.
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
    /// let y = GaussianRational::from_str("1/3+22i/7").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     x.clone()
    ///         .mul_gaussian_rational_prec_round(y.clone(), 5, 10, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "8.50+0.14160i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.mul_gaussian_rational_prec_round(y, 20, 5, Nearest, Up);
    /// assert_eq!(z.to_string(), "8.6542816+0.148i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn mul_gaussian_rational_prec_round(
        self,
        other: GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        mul_gaussian_rational_helper(&self, &other, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Multiplies a [`ComplexFloat`] by a [`GaussianRational`], rounding each part of the result:
    /// the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with
    /// `rm_im`. The [`ComplexFloat`] is taken by value and the [`GaussianRational`] by reference.
    /// Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded product are less than, equal to, or greater than those of the exact product.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p_r,p_i,m_r,m_i) = xy+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be 0.
    /// - If $\Re(xy)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy)|\rfloor-p_r+1}$.
    /// - If $\Re(xy)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy)$, $p_r$, and $m_r$.
    ///
    /// If the [`ComplexFloat`] is $a+bi$ and the [`GaussianRational`] is $c+di$, the real part of
    /// the product is $ac-bd$ and the imaginary part is $ad+bc$. Each part is computed exactly and
    /// rounded once. Infinities are handled as in Annex G of the C99 standard: a value with an
    /// infinite part is an infinity, even if its other part is NaN, and its product with a nonzero
    /// [`GaussianRational`] always has an infinite part. A zero part of the [`GaussianRational`] is
    /// treated as a positive zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::mul_gaussian_rational_prec`] instead. If you want both parts to have the
    /// precision of the most precise part of the input, consider using
    /// [`ComplexFloat::mul_gaussian_rational_round`] instead. If both of these things are true,
    /// consider using `*` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of the [`ComplexFloat`] and of the
    /// [`GaussianRational`].
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the product cannot be represented exactly with the given precision.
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
    /// let y = GaussianRational::from_str("1/3+22i/7").unwrap();
    ///
    /// let (z, o_re, o_im) = x
    ///     .clone()
    ///     .mul_gaussian_rational_prec_round_val_ref(&y, 5, 10, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "8.50+0.14160i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.mul_gaussian_rational_prec_round_val_ref(&y, 20, 5, Nearest, Up);
    /// assert_eq!(z.to_string(), "8.6542816+0.148i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    /// ```
    #[inline]
    pub fn mul_gaussian_rational_prec_round_val_ref(
        self,
        other: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        mul_gaussian_rational_helper(&self, other, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Multiplies a [`ComplexFloat`] by a [`GaussianRational`], rounding each part of the result:
    /// the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with
    /// `rm_im`. The [`ComplexFloat`] is taken by reference and the [`GaussianRational`] by value.
    /// Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded product are less than, equal to, or greater than those of the exact product.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p_r,p_i,m_r,m_i) = xy+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be 0.
    /// - If $\Re(xy)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy)|\rfloor-p_r+1}$.
    /// - If $\Re(xy)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy)$, $p_r$, and $m_r$.
    ///
    /// If the [`ComplexFloat`] is $a+bi$ and the [`GaussianRational`] is $c+di$, the real part of
    /// the product is $ac-bd$ and the imaginary part is $ad+bc$. Each part is computed exactly and
    /// rounded once. Infinities are handled as in Annex G of the C99 standard: a value with an
    /// infinite part is an infinity, even if its other part is NaN, and its product with a nonzero
    /// [`GaussianRational`] always has an infinite part. A zero part of the [`GaussianRational`] is
    /// treated as a positive zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::mul_gaussian_rational_prec`] instead. If you want both parts to have the
    /// precision of the most precise part of the input, consider using
    /// [`ComplexFloat::mul_gaussian_rational_round`] instead. If both of these things are true,
    /// consider using `*` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of the [`ComplexFloat`] and of the
    /// [`GaussianRational`].
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the product cannot be represented exactly with the given precision.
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
    /// let y = GaussianRational::from_str("1/3+22i/7").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     x.mul_gaussian_rational_prec_round_ref_val(y.clone(), 5, 10, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "8.50+0.14160i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.mul_gaussian_rational_prec_round_ref_val(y, 20, 5, Nearest, Up);
    /// assert_eq!(z.to_string(), "8.6542816+0.148i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn mul_gaussian_rational_prec_round_ref_val(
        &self,
        other: GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        mul_gaussian_rational_helper(self, &other, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Multiplies a [`ComplexFloat`] by a [`GaussianRational`], rounding each part of the result:
    /// the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with
    /// `rm_im`. Both are taken by reference. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded product are less than, equal to, or
    /// greater than those of the exact product. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p_r,p_i,m_r,m_i) = xy+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be 0.
    /// - If $\Re(xy)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy)|\rfloor-p_r+1}$.
    /// - If $\Re(xy)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy)$, $p_r$, and $m_r$.
    ///
    /// If the [`ComplexFloat`] is $a+bi$ and the [`GaussianRational`] is $c+di$, the real part of
    /// the product is $ac-bd$ and the imaginary part is $ad+bc$. Each part is computed exactly and
    /// rounded once. Infinities are handled as in Annex G of the C99 standard: a value with an
    /// infinite part is an infinity, even if its other part is NaN, and its product with a nonzero
    /// [`GaussianRational`] always has an infinite part. A zero part of the [`GaussianRational`] is
    /// treated as a positive zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::mul_gaussian_rational_prec`] instead. If you want both parts to have the
    /// precision of the most precise part of the input, consider using
    /// [`ComplexFloat::mul_gaussian_rational_round`] instead. If both of these things are true,
    /// consider using `*` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of the [`ComplexFloat`] and of the
    /// [`GaussianRational`].
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the product cannot be represented exactly with the given precision.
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
    /// let y = GaussianRational::from_str("1/3+22i/7").unwrap();
    ///
    /// let (z, o_re, o_im) = x.mul_gaussian_rational_prec_round_ref_ref(&y, 5, 10, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "8.50+0.14160i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.mul_gaussian_rational_prec_round_ref_ref(&y, 20, 5, Nearest, Up);
    /// assert_eq!(z.to_string(), "8.6542816+0.148i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    /// ```
    #[inline]
    pub fn mul_gaussian_rational_prec_round_ref_ref(
        &self,
        other: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        mul_gaussian_rational_helper(self, other, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Multiplies a [`ComplexFloat`] by a [`GaussianRational`] in place, rounding each part of the
    /// result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im`
    /// bits with `rm_im`. The [`GaussianRational`] on the right-hand side is taken by value. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded product are less than, equal to, or greater than those of the exact product.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets xy+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be 0.
    /// - If $\Re(xy)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy)|\rfloor-p_r+1}$.
    /// - If $\Re(xy)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy)$, $p_r$, and $m_r$.
    ///
    /// If the [`ComplexFloat`] is $a+bi$ and the [`GaussianRational`] is $c+di$, the real part of
    /// the product is $ac-bd$ and the imaginary part is $ad+bc$. Each part is computed exactly and
    /// rounded once. Infinities are handled as in Annex G of the C99 standard: a value with an
    /// infinite part is an infinity, even if its other part is NaN, and its product with a nonzero
    /// [`GaussianRational`] always has an infinite part. A zero part of the [`GaussianRational`] is
    /// treated as a positive zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::mul_gaussian_rational_prec`] instead. If you want both parts to have the
    /// precision of the most precise part of the input, consider using
    /// [`ComplexFloat::mul_gaussian_rational_round`] instead. If both of these things are true,
    /// consider using `*` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of the [`ComplexFloat`] and of the
    /// [`GaussianRational`].
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the product cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = GaussianRational::from_str("1/3+22i/7").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(
    ///     x.mul_gaussian_rational_prec_round_assign(y.clone(), 5, 10, Floor, Ceiling),
    ///     (Less, Greater)
    /// );
    /// assert_eq!(x.to_string(), "8.50+0.14160i");
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(
    ///     x.mul_gaussian_rational_prec_round_assign(y, 20, 5, Nearest, Up),
    ///     (Less, Greater)
    /// );
    /// assert_eq!(x.to_string(), "8.6542816+0.148i");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn mul_gaussian_rational_prec_round_assign(
        &mut self,
        other: GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let (result, o_re, o_im) =
            mul_gaussian_rational_helper(self, &other, (prec_re, prec_im), (rm_re, rm_im));
        *self = result;
        (o_re, o_im)
    }

    /// Multiplies a [`ComplexFloat`] by a [`GaussianRational`] in place, rounding each part of the
    /// result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im`
    /// bits with `rm_im`. The [`GaussianRational`] on the right-hand side is taken by reference.
    /// Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded product are less than, equal to, or greater than those of the exact product.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets xy+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be 0.
    /// - If $\Re(xy)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy)|\rfloor-p_r+1}$.
    /// - If $\Re(xy)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy)$, $p_r$, and $m_r$.
    ///
    /// If the [`ComplexFloat`] is $a+bi$ and the [`GaussianRational`] is $c+di$, the real part of
    /// the product is $ac-bd$ and the imaginary part is $ad+bc$. Each part is computed exactly and
    /// rounded once. Infinities are handled as in Annex G of the C99 standard: a value with an
    /// infinite part is an infinity, even if its other part is NaN, and its product with a nonzero
    /// [`GaussianRational`] always has an infinite part. A zero part of the [`GaussianRational`] is
    /// treated as a positive zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::mul_gaussian_rational_prec`] instead. If you want both parts to have the
    /// precision of the most precise part of the input, consider using
    /// [`ComplexFloat::mul_gaussian_rational_round`] instead. If both of these things are true,
    /// consider using `*` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of the [`ComplexFloat`] and of the
    /// [`GaussianRational`].
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the product cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = GaussianRational::from_str("1/3+22i/7").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(
    ///     x.mul_gaussian_rational_prec_round_assign_ref(&y, 5, 10, Floor, Ceiling),
    ///     (Less, Greater)
    /// );
    /// assert_eq!(x.to_string(), "8.50+0.14160i");
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(
    ///     x.mul_gaussian_rational_prec_round_assign_ref(&y, 20, 5, Nearest, Up),
    ///     (Less, Greater)
    /// );
    /// assert_eq!(x.to_string(), "8.6542816+0.148i");
    /// ```
    pub fn mul_gaussian_rational_prec_round_assign_ref(
        &mut self,
        other: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let (result, o_re, o_im) =
            mul_gaussian_rational_helper(self, other, (prec_re, prec_im), (rm_re, rm_im));
        *self = result;
        (o_re, o_im)
    }

    /// Multiplies a [`ComplexFloat`] by a [`GaussianRational`], rounding each part of the result to
    /// the nearest value of the specified precision: `prec_re` for the real part and `prec_im` for
    /// the imaginary part. Both are taken by value. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded product are less than, equal to, or
    /// greater than those of the exact product. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,y,p_r,p_i) = xy+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be 0.
    /// - If $\Re(xy)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy)$ and $p_i$ in place of $\Re(xy)$ and
    ///   $p_r$.
    ///
    /// If the [`ComplexFloat`] is $a+bi$ and the [`GaussianRational`] is $c+di$, the real part of
    /// the product is $ac-bd$ and the imaginary part is $ad+bc$. Each part is computed exactly and
    /// rounded once. Infinities are handled as in Annex G of the C99 standard: a value with an
    /// infinite part is an infinity, even if its other part is NaN, and its product with a nonzero
    /// [`GaussianRational`] always has an infinite part. A zero part of the [`GaussianRational`] is
    /// treated as a positive zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::mul_gaussian_rational_prec_round`] instead. If you want both parts to have
    /// the precision of the most precise part of the input, consider using `*` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of the [`ComplexFloat`] and of the
    /// [`GaussianRational`].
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
    /// let y = GaussianRational::from_str("1/3+22i/7").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().mul_gaussian_rational_prec(y.clone(), 5, 10);
    /// assert_eq!(z.to_string(), "8.50+0.14160i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.mul_gaussian_rational_prec(y, 20, 5);
    /// assert_eq!(z.to_string(), "8.6542816+0.141i");
    /// assert_eq!((o_re, o_im), (Less, Less));
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn mul_gaussian_rational_prec(
        self,
        other: GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        mul_gaussian_rational_helper(&self, &other, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Multiplies a [`ComplexFloat`] by a [`GaussianRational`], rounding each part of the result to
    /// the nearest value of the specified precision: `prec_re` for the real part and `prec_im` for
    /// the imaginary part. The [`ComplexFloat`] is taken by value and the [`GaussianRational`] by
    /// reference. Two [`Ordering`]s are also returned, indicating whether the real and imaginary
    /// parts of the rounded product are less than, equal to, or greater than those of the exact
    /// product. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,y,p_r,p_i) = xy+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be 0.
    /// - If $\Re(xy)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy)$ and $p_i$ in place of $\Re(xy)$ and
    ///   $p_r$.
    ///
    /// If the [`ComplexFloat`] is $a+bi$ and the [`GaussianRational`] is $c+di$, the real part of
    /// the product is $ac-bd$ and the imaginary part is $ad+bc$. Each part is computed exactly and
    /// rounded once. Infinities are handled as in Annex G of the C99 standard: a value with an
    /// infinite part is an infinity, even if its other part is NaN, and its product with a nonzero
    /// [`GaussianRational`] always has an infinite part. A zero part of the [`GaussianRational`] is
    /// treated as a positive zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::mul_gaussian_rational_prec_round`] instead. If you want both parts to have
    /// the precision of the most precise part of the input, consider using `*` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of the [`ComplexFloat`] and of the
    /// [`GaussianRational`].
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
    /// let y = GaussianRational::from_str("1/3+22i/7").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().mul_gaussian_rational_prec_val_ref(&y, 5, 10);
    /// assert_eq!(z.to_string(), "8.50+0.14160i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.mul_gaussian_rational_prec_val_ref(&y, 20, 5);
    /// assert_eq!(z.to_string(), "8.6542816+0.141i");
    /// assert_eq!((o_re, o_im), (Less, Less));
    /// ```
    #[inline]
    pub fn mul_gaussian_rational_prec_val_ref(
        self,
        other: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        mul_gaussian_rational_helper(&self, other, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Multiplies a [`ComplexFloat`] by a [`GaussianRational`], rounding each part of the result to
    /// the nearest value of the specified precision: `prec_re` for the real part and `prec_im` for
    /// the imaginary part. The [`ComplexFloat`] is taken by reference and the [`GaussianRational`]
    /// by value. Two [`Ordering`]s are also returned, indicating whether the real and imaginary
    /// parts of the rounded product are less than, equal to, or greater than those of the exact
    /// product. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,y,p_r,p_i) = xy+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be 0.
    /// - If $\Re(xy)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy)$ and $p_i$ in place of $\Re(xy)$ and
    ///   $p_r$.
    ///
    /// If the [`ComplexFloat`] is $a+bi$ and the [`GaussianRational`] is $c+di$, the real part of
    /// the product is $ac-bd$ and the imaginary part is $ad+bc$. Each part is computed exactly and
    /// rounded once. Infinities are handled as in Annex G of the C99 standard: a value with an
    /// infinite part is an infinity, even if its other part is NaN, and its product with a nonzero
    /// [`GaussianRational`] always has an infinite part. A zero part of the [`GaussianRational`] is
    /// treated as a positive zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::mul_gaussian_rational_prec_round`] instead. If you want both parts to have
    /// the precision of the most precise part of the input, consider using `*` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of the [`ComplexFloat`] and of the
    /// [`GaussianRational`].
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
    /// let y = GaussianRational::from_str("1/3+22i/7").unwrap();
    ///
    /// let (z, o_re, o_im) = x.mul_gaussian_rational_prec_ref_val(y.clone(), 5, 10);
    /// assert_eq!(z.to_string(), "8.50+0.14160i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.mul_gaussian_rational_prec_ref_val(y, 20, 5);
    /// assert_eq!(z.to_string(), "8.6542816+0.141i");
    /// assert_eq!((o_re, o_im), (Less, Less));
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn mul_gaussian_rational_prec_ref_val(
        &self,
        other: GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        mul_gaussian_rational_helper(self, &other, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Multiplies a [`ComplexFloat`] by a [`GaussianRational`], rounding each part of the result to
    /// the nearest value of the specified precision: `prec_re` for the real part and `prec_im` for
    /// the imaginary part. Both are taken by reference. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the rounded product are less than, equal
    /// to, or greater than those of the exact product. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,y,p_r,p_i) = xy+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be 0.
    /// - If $\Re(xy)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy)$ and $p_i$ in place of $\Re(xy)$ and
    ///   $p_r$.
    ///
    /// If the [`ComplexFloat`] is $a+bi$ and the [`GaussianRational`] is $c+di$, the real part of
    /// the product is $ac-bd$ and the imaginary part is $ad+bc$. Each part is computed exactly and
    /// rounded once. Infinities are handled as in Annex G of the C99 standard: a value with an
    /// infinite part is an infinity, even if its other part is NaN, and its product with a nonzero
    /// [`GaussianRational`] always has an infinite part. A zero part of the [`GaussianRational`] is
    /// treated as a positive zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::mul_gaussian_rational_prec_round`] instead. If you want both parts to have
    /// the precision of the most precise part of the input, consider using `*` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of the [`ComplexFloat`] and of the
    /// [`GaussianRational`].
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
    /// let y = GaussianRational::from_str("1/3+22i/7").unwrap();
    ///
    /// let (z, o_re, o_im) = x.mul_gaussian_rational_prec_ref_ref(&y, 5, 10);
    /// assert_eq!(z.to_string(), "8.50+0.14160i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.mul_gaussian_rational_prec_ref_ref(&y, 20, 5);
    /// assert_eq!(z.to_string(), "8.6542816+0.141i");
    /// assert_eq!((o_re, o_im), (Less, Less));
    /// ```
    #[inline]
    pub fn mul_gaussian_rational_prec_ref_ref(
        &self,
        other: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        mul_gaussian_rational_helper(self, other, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Multiplies a [`ComplexFloat`] by a [`GaussianRational`] in place, rounding each part of the
    /// result to the nearest value of the specified precision: `prec_re` for the real part and
    /// `prec_im` for the imaginary part. The [`GaussianRational`] on the right-hand side is taken
    /// by value. Two [`Ordering`]s are also returned, indicating whether the real and imaginary
    /// parts of the rounded product are less than, equal to, or greater than those of the exact
    /// product. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// x \gets xy+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be 0.
    /// - If $\Re(xy)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy)$ and $p_i$ in place of $\Re(xy)$ and
    ///   $p_r$.
    ///
    /// If the [`ComplexFloat`] is $a+bi$ and the [`GaussianRational`] is $c+di$, the real part of
    /// the product is $ac-bd$ and the imaginary part is $ad+bc$. Each part is computed exactly and
    /// rounded once. Infinities are handled as in Annex G of the C99 standard: a value with an
    /// infinite part is an infinity, even if its other part is NaN, and its product with a nonzero
    /// [`GaussianRational`] always has an infinite part. A zero part of the [`GaussianRational`] is
    /// treated as a positive zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::mul_gaussian_rational_prec_round`] instead. If you want both parts to have
    /// the precision of the most precise part of the input, consider using `*` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of the [`ComplexFloat`] and of the
    /// [`GaussianRational`].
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
    /// let y = GaussianRational::from_str("1/3+22i/7").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(
    ///     x.mul_gaussian_rational_prec_assign(y.clone(), 5, 10),
    ///     (Less, Greater)
    /// );
    /// assert_eq!(x.to_string(), "8.50+0.14160i");
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(x.mul_gaussian_rational_prec_assign(y, 20, 5), (Less, Less));
    /// assert_eq!(x.to_string(), "8.6542816+0.141i");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn mul_gaussian_rational_prec_assign(
        &mut self,
        other: GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        let (result, o_re, o_im) =
            mul_gaussian_rational_helper(self, &other, (prec_re, prec_im), (Nearest, Nearest));
        *self = result;
        (o_re, o_im)
    }

    /// Multiplies a [`ComplexFloat`] by a [`GaussianRational`] in place, rounding each part of the
    /// result to the nearest value of the specified precision: `prec_re` for the real part and
    /// `prec_im` for the imaginary part. The [`GaussianRational`] on the right-hand side is taken
    /// by reference. Two [`Ordering`]s are also returned, indicating whether the real and imaginary
    /// parts of the rounded product are less than, equal to, or greater than those of the exact
    /// product. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// x \gets xy+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be 0.
    /// - If $\Re(xy)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy)$ and $p_i$ in place of $\Re(xy)$ and
    ///   $p_r$.
    ///
    /// If the [`ComplexFloat`] is $a+bi$ and the [`GaussianRational`] is $c+di$, the real part of
    /// the product is $ac-bd$ and the imaginary part is $ad+bc$. Each part is computed exactly and
    /// rounded once. Infinities are handled as in Annex G of the C99 standard: a value with an
    /// infinite part is an infinity, even if its other part is NaN, and its product with a nonzero
    /// [`GaussianRational`] always has an infinite part. A zero part of the [`GaussianRational`] is
    /// treated as a positive zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::mul_gaussian_rational_prec_round`] instead. If you want both parts to have
    /// the precision of the most precise part of the input, consider using `*` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of the [`ComplexFloat`] and of the
    /// [`GaussianRational`].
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
    /// let y = GaussianRational::from_str("1/3+22i/7").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(
    ///     x.mul_gaussian_rational_prec_assign_ref(&y, 5, 10),
    ///     (Less, Greater)
    /// );
    /// assert_eq!(x.to_string(), "8.50+0.14160i");
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(
    ///     x.mul_gaussian_rational_prec_assign_ref(&y, 20, 5),
    ///     (Less, Less)
    /// );
    /// assert_eq!(x.to_string(), "8.6542816+0.141i");
    /// ```
    pub fn mul_gaussian_rational_prec_assign_ref(
        &mut self,
        other: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        let (result, o_re, o_im) =
            mul_gaussian_rational_helper(self, other, (prec_re, prec_im), (Nearest, Nearest));
        *self = result;
        (o_re, o_im)
    }

    /// Multiplies a [`ComplexFloat`] by a [`GaussianRational`], rounding the real part of the
    /// result with `rm_re` and the imaginary part with `rm_im`. The precision of both parts of the
    /// result is the maximum of the precisions of the two parts of the [`ComplexFloat`]. Both are
    /// taken by value. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded product are less than, equal to, or greater than those of the
    /// exact product. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m_r,m_i) = xy+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be 0.
    /// - If $\Re(xy)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy)|\rfloor-p_r+1}$.
    /// - If $\Re(xy)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy)$, $p_r$, and $m_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the two parts of the
    /// [`ComplexFloat`].
    ///
    /// If the [`ComplexFloat`] is $a+bi$ and the [`GaussianRational`] is $c+di$, the real part of
    /// the product is $ac-bd$ and the imaginary part is $ad+bc$. Each part is computed exactly and
    /// rounded once. Infinities are handled as in Annex G of the C99 standard: a value with an
    /// infinite part is an infinity, even if its other part is NaN, and its product with a nonzero
    /// [`GaussianRational`] always has an infinite part. A zero part of the [`GaussianRational`] is
    /// treated as a positive zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you want to specify the precisions of the result, consider using
    /// [`ComplexFloat::mul_gaussian_rational_prec_round`] instead. If you know you'll be using
    /// `Nearest` for both parts, consider using `*` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of the [`ComplexFloat`] and of the [`GaussianRational`].
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the product cannot be
    /// represented exactly with the precision described above.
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
    /// let y = GaussianRational::from_str("1/3+22i/7").unwrap();
    ///
    /// let (z, o_re, o_im) = x
    ///     .clone()
    ///     .mul_gaussian_rational_round(y.clone(), Floor, Ceiling);
    /// assert_eq!(z.to_string(), "8.654282451+0.1415250972i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.mul_gaussian_rational_round(y, Up, Down);
    /// assert_eq!(z.to_string(), "8.654282570+0.1415250953i");
    /// assert_eq!((o_re, o_im), (Greater, Less));
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn mul_gaussian_rational_round(
        self,
        other: GaussianRational,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = square_prec_of(&self);
        mul_gaussian_rational_helper(&self, &other, (prec, prec), (rm_re, rm_im))
    }

    /// Multiplies a [`ComplexFloat`] by a [`GaussianRational`], rounding the real part of the
    /// result with `rm_re` and the imaginary part with `rm_im`. The precision of both parts of the
    /// result is the maximum of the precisions of the two parts of the [`ComplexFloat`]. The
    /// [`ComplexFloat`] is taken by value and the [`GaussianRational`] by reference. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded product are less than, equal to, or greater than those of the exact product.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m_r,m_i) = xy+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be 0.
    /// - If $\Re(xy)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy)|\rfloor-p_r+1}$.
    /// - If $\Re(xy)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy)$, $p_r$, and $m_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the two parts of the
    /// [`ComplexFloat`].
    ///
    /// If the [`ComplexFloat`] is $a+bi$ and the [`GaussianRational`] is $c+di$, the real part of
    /// the product is $ac-bd$ and the imaginary part is $ad+bc$. Each part is computed exactly and
    /// rounded once. Infinities are handled as in Annex G of the C99 standard: a value with an
    /// infinite part is an infinity, even if its other part is NaN, and its product with a nonzero
    /// [`GaussianRational`] always has an infinite part. A zero part of the [`GaussianRational`] is
    /// treated as a positive zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you want to specify the precisions of the result, consider using
    /// [`ComplexFloat::mul_gaussian_rational_prec_round`] instead. If you know you'll be using
    /// `Nearest` for both parts, consider using `*` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of the [`ComplexFloat`] and of the [`GaussianRational`].
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the product cannot be
    /// represented exactly with the precision described above.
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
    /// let y = GaussianRational::from_str("1/3+22i/7").unwrap();
    ///
    /// let (z, o_re, o_im) = x
    ///     .clone()
    ///     .mul_gaussian_rational_round_val_ref(&y, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "8.654282451+0.1415250972i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.mul_gaussian_rational_round_val_ref(&y, Up, Down);
    /// assert_eq!(z.to_string(), "8.654282570+0.1415250953i");
    /// assert_eq!((o_re, o_im), (Greater, Less));
    /// ```
    pub fn mul_gaussian_rational_round_val_ref(
        self,
        other: &GaussianRational,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = square_prec_of(&self);
        mul_gaussian_rational_helper(&self, other, (prec, prec), (rm_re, rm_im))
    }

    /// Multiplies a [`ComplexFloat`] by a [`GaussianRational`], rounding the real part of the
    /// result with `rm_re` and the imaginary part with `rm_im`. The precision of both parts of the
    /// result is the maximum of the precisions of the two parts of the [`ComplexFloat`]. The
    /// [`ComplexFloat`] is taken by reference and the [`GaussianRational`] by value. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded product are less than, equal to, or greater than those of the exact product.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m_r,m_i) = xy+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be 0.
    /// - If $\Re(xy)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy)|\rfloor-p_r+1}$.
    /// - If $\Re(xy)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy)$, $p_r$, and $m_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the two parts of the
    /// [`ComplexFloat`].
    ///
    /// If the [`ComplexFloat`] is $a+bi$ and the [`GaussianRational`] is $c+di$, the real part of
    /// the product is $ac-bd$ and the imaginary part is $ad+bc$. Each part is computed exactly and
    /// rounded once. Infinities are handled as in Annex G of the C99 standard: a value with an
    /// infinite part is an infinity, even if its other part is NaN, and its product with a nonzero
    /// [`GaussianRational`] always has an infinite part. A zero part of the [`GaussianRational`] is
    /// treated as a positive zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you want to specify the precisions of the result, consider using
    /// [`ComplexFloat::mul_gaussian_rational_prec_round`] instead. If you know you'll be using
    /// `Nearest` for both parts, consider using `*` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of the [`ComplexFloat`] and of the [`GaussianRational`].
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the product cannot be
    /// represented exactly with the precision described above.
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
    /// let y = GaussianRational::from_str("1/3+22i/7").unwrap();
    ///
    /// let (z, o_re, o_im) = x.mul_gaussian_rational_round_ref_val(y.clone(), Floor, Ceiling);
    /// assert_eq!(z.to_string(), "8.654282451+0.1415250972i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.mul_gaussian_rational_round_ref_val(y, Up, Down);
    /// assert_eq!(z.to_string(), "8.654282570+0.1415250953i");
    /// assert_eq!((o_re, o_im), (Greater, Less));
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn mul_gaussian_rational_round_ref_val(
        &self,
        other: GaussianRational,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = square_prec_of(self);
        mul_gaussian_rational_helper(self, &other, (prec, prec), (rm_re, rm_im))
    }

    /// Multiplies a [`ComplexFloat`] by a [`GaussianRational`], rounding the real part of the
    /// result with `rm_re` and the imaginary part with `rm_im`. The precision of both parts of the
    /// result is the maximum of the precisions of the two parts of the [`ComplexFloat`]. Both are
    /// taken by reference. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded product are less than, equal to, or greater than those of the
    /// exact product. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m_r,m_i) = xy+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be 0.
    /// - If $\Re(xy)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy)|\rfloor-p_r+1}$.
    /// - If $\Re(xy)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy)$, $p_r$, and $m_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the two parts of the
    /// [`ComplexFloat`].
    ///
    /// If the [`ComplexFloat`] is $a+bi$ and the [`GaussianRational`] is $c+di$, the real part of
    /// the product is $ac-bd$ and the imaginary part is $ad+bc$. Each part is computed exactly and
    /// rounded once. Infinities are handled as in Annex G of the C99 standard: a value with an
    /// infinite part is an infinity, even if its other part is NaN, and its product with a nonzero
    /// [`GaussianRational`] always has an infinite part. A zero part of the [`GaussianRational`] is
    /// treated as a positive zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you want to specify the precisions of the result, consider using
    /// [`ComplexFloat::mul_gaussian_rational_prec_round`] instead. If you know you'll be using
    /// `Nearest` for both parts, consider using `*` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of the [`ComplexFloat`] and of the [`GaussianRational`].
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the product cannot be
    /// represented exactly with the precision described above.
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
    /// let y = GaussianRational::from_str("1/3+22i/7").unwrap();
    ///
    /// let (z, o_re, o_im) = x.mul_gaussian_rational_round_ref_ref(&y, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "8.654282451+0.1415250972i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.mul_gaussian_rational_round_ref_ref(&y, Up, Down);
    /// assert_eq!(z.to_string(), "8.654282570+0.1415250953i");
    /// assert_eq!((o_re, o_im), (Greater, Less));
    /// ```
    pub fn mul_gaussian_rational_round_ref_ref(
        &self,
        other: &GaussianRational,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = square_prec_of(self);
        mul_gaussian_rational_helper(self, other, (prec, prec), (rm_re, rm_im))
    }

    /// Multiplies a [`ComplexFloat`] by a [`GaussianRational`] in place, rounding the real part of
    /// the result with `rm_re` and the imaginary part with `rm_im`. The precision of both parts of
    /// the result is the maximum of the precisions of the two parts of the [`ComplexFloat`]. The
    /// [`GaussianRational`] on the right-hand side is taken by value. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded product are less
    /// than, equal to, or greater than those of the exact product. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets xy+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be 0.
    /// - If $\Re(xy)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy)|\rfloor-p_r+1}$.
    /// - If $\Re(xy)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy)$, $p_r$, and $m_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the two parts of the
    /// [`ComplexFloat`].
    ///
    /// If the [`ComplexFloat`] is $a+bi$ and the [`GaussianRational`] is $c+di$, the real part of
    /// the product is $ac-bd$ and the imaginary part is $ad+bc$. Each part is computed exactly and
    /// rounded once. Infinities are handled as in Annex G of the C99 standard: a value with an
    /// infinite part is an infinity, even if its other part is NaN, and its product with a nonzero
    /// [`GaussianRational`] always has an infinite part. A zero part of the [`GaussianRational`] is
    /// treated as a positive zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you want to specify the precisions of the result, consider using
    /// [`ComplexFloat::mul_gaussian_rational_prec_round`] instead. If you know you'll be using
    /// `Nearest` for both parts, consider using `*` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of the [`ComplexFloat`] and of the [`GaussianRational`].
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the product cannot be
    /// represented exactly with the precision described above.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = GaussianRational::from_str("1/3+22i/7").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(
    ///     x.mul_gaussian_rational_round_assign(y.clone(), Floor, Ceiling),
    ///     (Less, Greater)
    /// );
    /// assert_eq!(x.to_string(), "8.654282451+0.1415250972i");
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(
    ///     x.mul_gaussian_rational_round_assign(y, Up, Down),
    ///     (Greater, Less)
    /// );
    /// assert_eq!(x.to_string(), "8.654282570+0.1415250953i");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn mul_gaussian_rational_round_assign(
        &mut self,
        other: GaussianRational,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let prec = square_prec_of(self);
        let (result, o_re, o_im) =
            mul_gaussian_rational_helper(self, &other, (prec, prec), (rm_re, rm_im));
        *self = result;
        (o_re, o_im)
    }

    /// Multiplies a [`ComplexFloat`] by a [`GaussianRational`] in place, rounding the real part of
    /// the result with `rm_re` and the imaginary part with `rm_im`. The precision of both parts of
    /// the result is the maximum of the precisions of the two parts of the [`ComplexFloat`]. The
    /// [`GaussianRational`] on the right-hand side is taken by reference. Two [`Ordering`]s are
    /// also returned, indicating whether the real and imaginary parts of the rounded product are
    /// less than, equal to, or greater than those of the exact product. Whenever a part of the
    /// result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets xy+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be 0.
    /// - If $\Re(xy)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy)|\rfloor-p_r+1}$.
    /// - If $\Re(xy)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy)$, $p_r$, and $m_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the two parts of the
    /// [`ComplexFloat`].
    ///
    /// If the [`ComplexFloat`] is $a+bi$ and the [`GaussianRational`] is $c+di$, the real part of
    /// the product is $ac-bd$ and the imaginary part is $ad+bc$. Each part is computed exactly and
    /// rounded once. Infinities are handled as in Annex G of the C99 standard: a value with an
    /// infinite part is an infinity, even if its other part is NaN, and its product with a nonzero
    /// [`GaussianRational`] always has an infinite part. A zero part of the [`GaussianRational`] is
    /// treated as a positive zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you want to specify the precisions of the result, consider using
    /// [`ComplexFloat::mul_gaussian_rational_prec_round`] instead. If you know you'll be using
    /// `Nearest` for both parts, consider using `*` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of the [`ComplexFloat`] and of the [`GaussianRational`].
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the product cannot be
    /// represented exactly with the precision described above.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = GaussianRational::from_str("1/3+22i/7").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(
    ///     x.mul_gaussian_rational_round_assign_ref(&y, Floor, Ceiling),
    ///     (Less, Greater)
    /// );
    /// assert_eq!(x.to_string(), "8.654282451+0.1415250972i");
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(
    ///     x.mul_gaussian_rational_round_assign_ref(&y, Up, Down),
    ///     (Greater, Less)
    /// );
    /// assert_eq!(x.to_string(), "8.654282570+0.1415250953i");
    /// ```
    pub fn mul_gaussian_rational_round_assign_ref(
        &mut self,
        other: &GaussianRational,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let prec = square_prec_of(self);
        let (result, o_re, o_im) =
            mul_gaussian_rational_helper(self, other, (prec, prec), (rm_re, rm_im));
        *self = result;
        (o_re, o_im)
    }
}

impl Mul<GaussianRational> for ComplexFloat {
    type Output = Self;

    /// Multiplies a [`ComplexFloat`] by a [`GaussianRational`], taking both by value. The precision
    /// of both parts of the result is the maximum of the precisions of the two parts of the
    /// [`ComplexFloat`]. The parts are rounded to nearest.
    ///
    /// $$
    /// f(x,y) = xy+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be 0.
    /// - If $\Re(xy)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy)$ and $p_i$ in place of $\Re(xy)$ and
    ///   $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the two parts of the
    /// [`ComplexFloat`].
    ///
    /// If the [`ComplexFloat`] is $a+bi$ and the [`GaussianRational`] is $c+di$, the real part of
    /// the product is $ac-bd$ and the imaginary part is $ad+bc$. Each part is computed exactly and
    /// rounded once. Infinities are handled as in Annex G of the C99 standard: a value with an
    /// infinite part is an infinity, even if its other part is NaN, and its product with a nonzero
    /// [`GaussianRational`] always has an infinite part. A zero part of the [`GaussianRational`] is
    /// treated as a positive zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::mul_gaussian_rational_round`] instead. If you want to specify the precisions
    /// of the result, consider using [`ComplexFloat::mul_gaussian_rational_prec`] instead. If you
    /// want both of these things, consider using [`ComplexFloat::mul_gaussian_rational_prec_round`]
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of the [`ComplexFloat`] and of the [`GaussianRational`].
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    ///
    /// assert_eq!(
    ///     (ComplexFloat::from_str("1.5-2.0i").unwrap()
    ///         * GaussianRational::from_str("1/2+3i").unwrap())
    ///     .to_string(),
    ///     "6.0+4.0i"
    /// );
    /// assert_eq!(
    ///     (ComplexFloat::from_str("0.33333333").unwrap()
    ///         * GaussianRational::from_str("1/3+i/7").unwrap())
    ///     .to_string(),
    ///     "0.1111111091+0.04761904711i"
    /// );
    /// assert_eq!(
    ///     (ComplexFloat::from_str("Infinity+NaN*i").unwrap()
    ///         * GaussianRational::from_str("1/3").unwrap())
    ///     .to_string(),
    ///     "Infinity+NaN*i"
    /// );
    /// ```
    #[inline]
    fn mul(self, other: GaussianRational) -> Self {
        self.mul_gaussian_rational_round(other, Nearest, Nearest).0
    }
}

impl Mul<&GaussianRational> for ComplexFloat {
    type Output = Self;

    /// Multiplies a [`ComplexFloat`] by a [`GaussianRational`], taking the first by value and the
    /// second by reference. The precision of both parts of the result is the maximum of the
    /// precisions of the two parts of the [`ComplexFloat`]. The parts are rounded to nearest.
    ///
    /// $$
    /// f(x,y) = xy+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be 0.
    /// - If $\Re(xy)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy)$ and $p_i$ in place of $\Re(xy)$ and
    ///   $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the two parts of the
    /// [`ComplexFloat`].
    ///
    /// If the [`ComplexFloat`] is $a+bi$ and the [`GaussianRational`] is $c+di$, the real part of
    /// the product is $ac-bd$ and the imaginary part is $ad+bc$. Each part is computed exactly and
    /// rounded once. Infinities are handled as in Annex G of the C99 standard: a value with an
    /// infinite part is an infinity, even if its other part is NaN, and its product with a nonzero
    /// [`GaussianRational`] always has an infinite part. A zero part of the [`GaussianRational`] is
    /// treated as a positive zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::mul_gaussian_rational_round`] instead. If you want to specify the precisions
    /// of the result, consider using [`ComplexFloat::mul_gaussian_rational_prec`] instead. If you
    /// want both of these things, consider using [`ComplexFloat::mul_gaussian_rational_prec_round`]
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of the [`ComplexFloat`] and of the [`GaussianRational`].
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    ///
    /// assert_eq!(
    ///     (ComplexFloat::from_str("1.5-2.0i").unwrap()
    ///         * &GaussianRational::from_str("1/2+3i").unwrap())
    ///         .to_string(),
    ///     "6.0+4.0i"
    /// );
    /// assert_eq!(
    ///     (ComplexFloat::from_str("0.33333333").unwrap()
    ///         * &GaussianRational::from_str("1/3+i/7").unwrap())
    ///         .to_string(),
    ///     "0.1111111091+0.04761904711i"
    /// );
    /// assert_eq!(
    ///     (ComplexFloat::from_str("Infinity+NaN*i").unwrap()
    ///         * &GaussianRational::from_str("1/3").unwrap())
    ///         .to_string(),
    ///     "Infinity+NaN*i"
    /// );
    /// ```
    #[inline]
    fn mul(self, other: &GaussianRational) -> Self {
        self.mul_gaussian_rational_round_val_ref(other, Nearest, Nearest)
            .0
    }
}

impl Mul<GaussianRational> for &ComplexFloat {
    type Output = ComplexFloat;

    /// Multiplies a [`ComplexFloat`] by a [`GaussianRational`], taking the first by reference and
    /// the second by value. The precision of both parts of the result is the maximum of the
    /// precisions of the two parts of the [`ComplexFloat`]. The parts are rounded to nearest.
    ///
    /// $$
    /// f(x,y) = xy+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be 0.
    /// - If $\Re(xy)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy)$ and $p_i$ in place of $\Re(xy)$ and
    ///   $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the two parts of the
    /// [`ComplexFloat`].
    ///
    /// If the [`ComplexFloat`] is $a+bi$ and the [`GaussianRational`] is $c+di$, the real part of
    /// the product is $ac-bd$ and the imaginary part is $ad+bc$. Each part is computed exactly and
    /// rounded once. Infinities are handled as in Annex G of the C99 standard: a value with an
    /// infinite part is an infinity, even if its other part is NaN, and its product with a nonzero
    /// [`GaussianRational`] always has an infinite part. A zero part of the [`GaussianRational`] is
    /// treated as a positive zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::mul_gaussian_rational_round`] instead. If you want to specify the precisions
    /// of the result, consider using [`ComplexFloat::mul_gaussian_rational_prec`] instead. If you
    /// want both of these things, consider using [`ComplexFloat::mul_gaussian_rational_prec_round`]
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of the [`ComplexFloat`] and of the [`GaussianRational`].
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    ///
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("1.5-2.0i").unwrap()
    ///         * GaussianRational::from_str("1/2+3i").unwrap())
    ///     .to_string(),
    ///     "6.0+4.0i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("0.33333333").unwrap()
    ///         * GaussianRational::from_str("1/3+i/7").unwrap())
    ///     .to_string(),
    ///     "0.1111111091+0.04761904711i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("Infinity+NaN*i").unwrap()
    ///         * GaussianRational::from_str("1/3").unwrap())
    ///     .to_string(),
    ///     "Infinity+NaN*i"
    /// );
    /// ```
    #[inline]
    fn mul(self, other: GaussianRational) -> ComplexFloat {
        self.mul_gaussian_rational_round_ref_val(other, Nearest, Nearest)
            .0
    }
}

impl Mul<&GaussianRational> for &ComplexFloat {
    type Output = ComplexFloat;

    /// Multiplies a [`ComplexFloat`] by a [`GaussianRational`], taking both by reference. The
    /// precision of both parts of the result is the maximum of the precisions of the two parts of
    /// the [`ComplexFloat`]. The parts are rounded to nearest.
    ///
    /// $$
    /// f(x,y) = xy+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be 0.
    /// - If $\Re(xy)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy)$ and $p_i$ in place of $\Re(xy)$ and
    ///   $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the two parts of the
    /// [`ComplexFloat`].
    ///
    /// If the [`ComplexFloat`] is $a+bi$ and the [`GaussianRational`] is $c+di$, the real part of
    /// the product is $ac-bd$ and the imaginary part is $ad+bc$. Each part is computed exactly and
    /// rounded once. Infinities are handled as in Annex G of the C99 standard: a value with an
    /// infinite part is an infinity, even if its other part is NaN, and its product with a nonzero
    /// [`GaussianRational`] always has an infinite part. A zero part of the [`GaussianRational`] is
    /// treated as a positive zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::mul_gaussian_rational_round`] instead. If you want to specify the precisions
    /// of the result, consider using [`ComplexFloat::mul_gaussian_rational_prec`] instead. If you
    /// want both of these things, consider using [`ComplexFloat::mul_gaussian_rational_prec_round`]
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of the [`ComplexFloat`] and of the [`GaussianRational`].
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    ///
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("1.5-2.0i").unwrap()
    ///         * &GaussianRational::from_str("1/2+3i").unwrap())
    ///         .to_string(),
    ///     "6.0+4.0i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("0.33333333").unwrap()
    ///         * &GaussianRational::from_str("1/3+i/7").unwrap())
    ///         .to_string(),
    ///     "0.1111111091+0.04761904711i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("Infinity+NaN*i").unwrap()
    ///         * &GaussianRational::from_str("1/3").unwrap())
    ///         .to_string(),
    ///     "Infinity+NaN*i"
    /// );
    /// ```
    #[inline]
    fn mul(self, other: &GaussianRational) -> ComplexFloat {
        self.mul_gaussian_rational_round_ref_ref(other, Nearest, Nearest)
            .0
    }
}

impl Mul<ComplexFloat> for GaussianRational {
    type Output = ComplexFloat;

    /// Multiplies a [`GaussianRational`] by a [`ComplexFloat`], taking both by value. The precision
    /// of both parts of the result is the maximum of the precisions of the two parts of the
    /// [`ComplexFloat`]. The parts are rounded to nearest.
    ///
    /// $$
    /// f(x,y) = xy+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be 0.
    /// - If $\Re(xy)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy)$ and $p_i$ in place of $\Re(xy)$ and
    ///   $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the two parts of the
    /// [`ComplexFloat`].
    ///
    /// If the [`ComplexFloat`] is $a+bi$ and the [`GaussianRational`] is $c+di$, the real part of
    /// the product is $ac-bd$ and the imaginary part is $ad+bc$. Each part is computed exactly and
    /// rounded once. Infinities are handled as in Annex G of the C99 standard: a value with an
    /// infinite part is an infinity, even if its other part is NaN, and its product with a nonzero
    /// [`GaussianRational`] always has an infinite part. A zero part of the [`GaussianRational`] is
    /// treated as a positive zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::mul_gaussian_rational_round`] instead. If you want to specify the precisions
    /// of the result, consider using [`ComplexFloat::mul_gaussian_rational_prec`] instead. If you
    /// want both of these things, consider using [`ComplexFloat::mul_gaussian_rational_prec_round`]
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of the [`ComplexFloat`] and of the [`GaussianRational`].
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    ///
    /// assert_eq!(
    ///     (GaussianRational::from_str("1/2+3i").unwrap()
    ///         * ComplexFloat::from_str("1.5-2.0i").unwrap())
    ///     .to_string(),
    ///     "6.0+4.0i"
    /// );
    /// assert_eq!(
    ///     (GaussianRational::from_str("1/3+i/7").unwrap()
    ///         * ComplexFloat::from_str("0.33333333").unwrap())
    ///     .to_string(),
    ///     "0.1111111091+0.04761904711i"
    /// );
    /// assert_eq!(
    ///     (GaussianRational::from_str("1/3").unwrap()
    ///         * ComplexFloat::from_str("Infinity+NaN*i").unwrap())
    ///     .to_string(),
    ///     "Infinity+NaN*i"
    /// );
    /// ```
    #[inline]
    fn mul(self, other: ComplexFloat) -> ComplexFloat {
        other * self
    }
}

impl Mul<&ComplexFloat> for GaussianRational {
    type Output = ComplexFloat;

    /// Multiplies a [`GaussianRational`] by a [`ComplexFloat`], taking the first by value and the
    /// second by reference. The precision of both parts of the result is the maximum of the
    /// precisions of the two parts of the [`ComplexFloat`]. The parts are rounded to nearest.
    ///
    /// $$
    /// f(x,y) = xy+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be 0.
    /// - If $\Re(xy)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy)$ and $p_i$ in place of $\Re(xy)$ and
    ///   $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the two parts of the
    /// [`ComplexFloat`].
    ///
    /// If the [`ComplexFloat`] is $a+bi$ and the [`GaussianRational`] is $c+di$, the real part of
    /// the product is $ac-bd$ and the imaginary part is $ad+bc$. Each part is computed exactly and
    /// rounded once. Infinities are handled as in Annex G of the C99 standard: a value with an
    /// infinite part is an infinity, even if its other part is NaN, and its product with a nonzero
    /// [`GaussianRational`] always has an infinite part. A zero part of the [`GaussianRational`] is
    /// treated as a positive zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::mul_gaussian_rational_round`] instead. If you want to specify the precisions
    /// of the result, consider using [`ComplexFloat::mul_gaussian_rational_prec`] instead. If you
    /// want both of these things, consider using [`ComplexFloat::mul_gaussian_rational_prec_round`]
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of the [`ComplexFloat`] and of the [`GaussianRational`].
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    ///
    /// assert_eq!(
    ///     (GaussianRational::from_str("1/2+3i").unwrap()
    ///         * &ComplexFloat::from_str("1.5-2.0i").unwrap())
    ///         .to_string(),
    ///     "6.0+4.0i"
    /// );
    /// assert_eq!(
    ///     (GaussianRational::from_str("1/3+i/7").unwrap()
    ///         * &ComplexFloat::from_str("0.33333333").unwrap())
    ///         .to_string(),
    ///     "0.1111111091+0.04761904711i"
    /// );
    /// assert_eq!(
    ///     (GaussianRational::from_str("1/3").unwrap()
    ///         * &ComplexFloat::from_str("Infinity+NaN*i").unwrap())
    ///         .to_string(),
    ///     "Infinity+NaN*i"
    /// );
    /// ```
    #[inline]
    fn mul(self, other: &ComplexFloat) -> ComplexFloat {
        other * self
    }
}

impl Mul<ComplexFloat> for &GaussianRational {
    type Output = ComplexFloat;

    /// Multiplies a [`GaussianRational`] by a [`ComplexFloat`], taking the first by reference and
    /// the second by value. The precision of both parts of the result is the maximum of the
    /// precisions of the two parts of the [`ComplexFloat`]. The parts are rounded to nearest.
    ///
    /// $$
    /// f(x,y) = xy+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be 0.
    /// - If $\Re(xy)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy)$ and $p_i$ in place of $\Re(xy)$ and
    ///   $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the two parts of the
    /// [`ComplexFloat`].
    ///
    /// If the [`ComplexFloat`] is $a+bi$ and the [`GaussianRational`] is $c+di$, the real part of
    /// the product is $ac-bd$ and the imaginary part is $ad+bc$. Each part is computed exactly and
    /// rounded once. Infinities are handled as in Annex G of the C99 standard: a value with an
    /// infinite part is an infinity, even if its other part is NaN, and its product with a nonzero
    /// [`GaussianRational`] always has an infinite part. A zero part of the [`GaussianRational`] is
    /// treated as a positive zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::mul_gaussian_rational_round`] instead. If you want to specify the precisions
    /// of the result, consider using [`ComplexFloat::mul_gaussian_rational_prec`] instead. If you
    /// want both of these things, consider using [`ComplexFloat::mul_gaussian_rational_prec_round`]
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of the [`ComplexFloat`] and of the [`GaussianRational`].
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    ///
    /// assert_eq!(
    ///     (&GaussianRational::from_str("1/2+3i").unwrap()
    ///         * ComplexFloat::from_str("1.5-2.0i").unwrap())
    ///     .to_string(),
    ///     "6.0+4.0i"
    /// );
    /// assert_eq!(
    ///     (&GaussianRational::from_str("1/3+i/7").unwrap()
    ///         * ComplexFloat::from_str("0.33333333").unwrap())
    ///     .to_string(),
    ///     "0.1111111091+0.04761904711i"
    /// );
    /// assert_eq!(
    ///     (&GaussianRational::from_str("1/3").unwrap()
    ///         * ComplexFloat::from_str("Infinity+NaN*i").unwrap())
    ///     .to_string(),
    ///     "Infinity+NaN*i"
    /// );
    /// ```
    #[inline]
    fn mul(self, other: ComplexFloat) -> ComplexFloat {
        other * self
    }
}

impl Mul<&ComplexFloat> for &GaussianRational {
    type Output = ComplexFloat;

    /// Multiplies a [`GaussianRational`] by a [`ComplexFloat`], taking both by reference. The
    /// precision of both parts of the result is the maximum of the precisions of the two parts of
    /// the [`ComplexFloat`]. The parts are rounded to nearest.
    ///
    /// $$
    /// f(x,y) = xy+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be 0.
    /// - If $\Re(xy)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy)$ and $p_i$ in place of $\Re(xy)$ and
    ///   $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the two parts of the
    /// [`ComplexFloat`].
    ///
    /// If the [`ComplexFloat`] is $a+bi$ and the [`GaussianRational`] is $c+di$, the real part of
    /// the product is $ac-bd$ and the imaginary part is $ad+bc$. Each part is computed exactly and
    /// rounded once. Infinities are handled as in Annex G of the C99 standard: a value with an
    /// infinite part is an infinity, even if its other part is NaN, and its product with a nonzero
    /// [`GaussianRational`] always has an infinite part. A zero part of the [`GaussianRational`] is
    /// treated as a positive zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::mul_gaussian_rational_round`] instead. If you want to specify the precisions
    /// of the result, consider using [`ComplexFloat::mul_gaussian_rational_prec`] instead. If you
    /// want both of these things, consider using [`ComplexFloat::mul_gaussian_rational_prec_round`]
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of the [`ComplexFloat`] and of the [`GaussianRational`].
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    ///
    /// assert_eq!(
    ///     (&GaussianRational::from_str("1/2+3i").unwrap()
    ///         * &ComplexFloat::from_str("1.5-2.0i").unwrap())
    ///         .to_string(),
    ///     "6.0+4.0i"
    /// );
    /// assert_eq!(
    ///     (&GaussianRational::from_str("1/3+i/7").unwrap()
    ///         * &ComplexFloat::from_str("0.33333333").unwrap())
    ///         .to_string(),
    ///     "0.1111111091+0.04761904711i"
    /// );
    /// assert_eq!(
    ///     (&GaussianRational::from_str("1/3").unwrap()
    ///         * &ComplexFloat::from_str("Infinity+NaN*i").unwrap())
    ///         .to_string(),
    ///     "Infinity+NaN*i"
    /// );
    /// ```
    #[inline]
    fn mul(self, other: &ComplexFloat) -> ComplexFloat {
        other * self
    }
}

impl MulAssign<GaussianRational> for ComplexFloat {
    /// Multiplies a [`ComplexFloat`] by a [`GaussianRational`] in place, taking the
    /// [`GaussianRational`] on the right-hand side by value. The precision of both parts of the
    /// result is the maximum of the precisions of the two parts of the [`ComplexFloat`]. The parts
    /// are rounded to nearest.
    ///
    /// $$
    /// x \gets xy+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be 0.
    /// - If $\Re(xy)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy)$ and $p_i$ in place of $\Re(xy)$ and
    ///   $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the two parts of the
    /// [`ComplexFloat`].
    ///
    /// If the [`ComplexFloat`] is $a+bi$ and the [`GaussianRational`] is $c+di$, the real part of
    /// the product is $ac-bd$ and the imaginary part is $ad+bc$. Each part is computed exactly and
    /// rounded once. Infinities are handled as in Annex G of the C99 standard: a value with an
    /// infinite part is an infinity, even if its other part is NaN, and its product with a nonzero
    /// [`GaussianRational`] always has an infinite part. A zero part of the [`GaussianRational`] is
    /// treated as a positive zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::mul_gaussian_rational_round`] instead. If you want to specify the precisions
    /// of the result, consider using [`ComplexFloat::mul_gaussian_rational_prec`] instead. If you
    /// want both of these things, consider using [`ComplexFloat::mul_gaussian_rational_prec_round`]
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of the [`ComplexFloat`] and of the [`GaussianRational`].
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    ///
    /// let mut x = ComplexFloat::from_str("1.5-2.0i").unwrap();
    /// x *= GaussianRational::from_str("1/2+3i").unwrap();
    /// assert_eq!(x.to_string(), "6.0+4.0i");
    /// ```
    #[inline]
    fn mul_assign(&mut self, other: GaussianRational) {
        self.mul_gaussian_rational_round_assign(other, Nearest, Nearest);
    }
}

impl MulAssign<&GaussianRational> for ComplexFloat {
    /// Multiplies a [`ComplexFloat`] by a [`GaussianRational`] in place, taking the
    /// [`GaussianRational`] on the right-hand side by reference. The precision of both parts of the
    /// result is the maximum of the precisions of the two parts of the [`ComplexFloat`]. The parts
    /// are rounded to nearest.
    ///
    /// $$
    /// x \gets xy+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be 0.
    /// - If $\Re(xy)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy)$ and $p_i$ in place of $\Re(xy)$ and
    ///   $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the two parts of the
    /// [`ComplexFloat`].
    ///
    /// If the [`ComplexFloat`] is $a+bi$ and the [`GaussianRational`] is $c+di$, the real part of
    /// the product is $ac-bd$ and the imaginary part is $ad+bc$. Each part is computed exactly and
    /// rounded once. Infinities are handled as in Annex G of the C99 standard: a value with an
    /// infinite part is an infinity, even if its other part is NaN, and its product with a nonzero
    /// [`GaussianRational`] always has an infinite part. A zero part of the [`GaussianRational`] is
    /// treated as a positive zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::mul_gaussian_rational_round`] instead. If you want to specify the precisions
    /// of the result, consider using [`ComplexFloat::mul_gaussian_rational_prec`] instead. If you
    /// want both of these things, consider using [`ComplexFloat::mul_gaussian_rational_prec_round`]
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of the [`ComplexFloat`] and of the [`GaussianRational`].
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    ///
    /// let mut x = ComplexFloat::from_str("1.5-2.0i").unwrap();
    /// x *= &GaussianRational::from_str("1/2+3i").unwrap();
    /// assert_eq!(x.to_string(), "6.0+4.0i");
    /// ```
    #[inline]
    fn mul_assign(&mut self, other: &GaussianRational) {
        self.mul_gaussian_rational_round_assign_ref(other, Nearest, Nearest);
    }
}
