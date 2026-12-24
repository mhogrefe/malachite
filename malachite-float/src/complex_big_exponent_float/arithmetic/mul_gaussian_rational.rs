// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::big_exponent_float::arithmetic::add::add_helper;
use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_float::arithmetic::mul::recover_infinite_product;
use crate::complex_float::comparison::cmp_abs::abs_is_infinite;
use alloc::borrow::Cow;
use core::cmp::Ordering::{self, *};
use malachite_base::num::basic::traits::One;
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::integer::Integer;
use malachite_nz::natural::Natural;
use malachite_q::gaussian_rational::GaussianRational;

// (x + y) / w, or (x - y) / w if `neg` is true, rounded once.
pub(crate) fn add_div(
    x: BigExponentFloat,
    y: BigExponentFloat,
    w: &Natural,
    neg: bool,
    prec: u64,
    rm: RoundingMode,
) -> (BigExponentFloat, Ordering) {
    assert_ne!(prec, 0);
    // The exact sum could be huge, if the exponents of x and y are far apart. A multiple of w by a
    // value with prec + 1 bits, which is what decides the rounding of the quotient, has at most
    // `sum_prec` bits. So, if the sum has more bits than that, it lies strictly between two
    // adjacent values with `sum_prec` bits, and any other value between them, such as their mean,
    // gives the same result.
    let sum_prec = prec + w.significant_bits() + 1;
    let (mut sum, o) = add_helper(Cow::Owned(x), Cow::Owned(y), neg, Some((sum_prec, Down)));
    if o != Equal {
        let half_ulp = BigExponentFloat::from_parts(
            true,
            sum.get_exponent().unwrap() - Integer::from(sum_prec),
            Natural::ONE,
        );
        if sum > 0u32 {
            sum += half_ulp;
        } else {
            sum -= half_ulp;
        }
    }
    sum.div_prec_round(BigExponentFloat::from(w), prec, rm)
}

fn mul_gaussian_rational_helper(
    x: &ComplexBigExponentFloat,
    y: &GaussianRational,
    (prec_re, prec_im): (u64, u64),
    (rm_re, rm_im): (RoundingMode, RoundingMode),
) -> (ComplexBigExponentFloat, Ordering, Ordering) {
    let (a, b) = (&x.real, &x.imaginary);
    let ComplexBigExponentFloat {
        real: c,
        imaginary: d,
    } = &ComplexBigExponentFloat::from(y.numerator_ref());
    let w = y.denominator_ref();
    let (real, o_re) = add_div(a * c, b * d, w, true, prec_re, rm_re);
    let (imaginary, o_im) = add_div(a * d, b * c, w, false, prec_im, rm_im);
    if real.is_nan() && imaginary.is_nan() && abs_is_infinite(a, b) {
        let (real, imaginary) = recover_infinite_product((a, b), (c, d));
        return (ComplexBigExponentFloat { real, imaginary }, Equal, Equal);
    }
    (ComplexBigExponentFloat { real, imaginary }, o_re, o_im)
}

impl ComplexBigExponentFloat {
    /// Multiplies a [`ComplexBigExponentFloat`] by a [`GaussianRational`], rounding each part of
    /// the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`. Both are taken by value. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the rounded product are less than, equal
    /// to, or greater than those of the exact product. Whenever a part of the result is NaN, its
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
    /// If the [`ComplexBigExponentFloat`] is $a+bi$ and the [`GaussianRational`] is $c+di$, the
    /// real part of the product is $ac-bd$ and the imaginary part is $ad+bc$. Each part is computed
    /// exactly and rounded once. Infinities are handled as in Annex G of the C99 standard: a value
    /// with an infinite part is an infinity, even if its other part is NaN, and its product with a
    /// nonzero [`GaussianRational`] always has an infinite part. A zero part of the
    /// [`GaussianRational`] is treated as a positive zero.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::mul_gaussian_rational_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of the [`ComplexBigExponentFloat`] and of
    /// the [`GaussianRational`].
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the product cannot be represented exactly with the given precision.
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
    /// let y = GaussianRational::from_str("1/3+22i/7").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     x.clone()
    ///         .mul_gaussian_rational_prec_round(y.clone(), 5, 10, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "8.50+0.1416i");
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

    /// Multiplies a [`ComplexBigExponentFloat`] by a [`GaussianRational`], rounding each part of
    /// the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`. The [`ComplexBigExponentFloat`] is taken by value and the
    /// [`GaussianRational`] by reference. Two [`Ordering`]s are also returned, indicating whether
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
    /// If the [`ComplexBigExponentFloat`] is $a+bi$ and the [`GaussianRational`] is $c+di$, the
    /// real part of the product is $ac-bd$ and the imaginary part is $ad+bc$. Each part is computed
    /// exactly and rounded once. Infinities are handled as in Annex G of the C99 standard: a value
    /// with an infinite part is an infinity, even if its other part is NaN, and its product with a
    /// nonzero [`GaussianRational`] always has an infinite part. A zero part of the
    /// [`GaussianRational`] is treated as a positive zero.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::mul_gaussian_rational_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of the [`ComplexBigExponentFloat`] and of
    /// the [`GaussianRational`].
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the product cannot be represented exactly with the given precision.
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
    /// let y = GaussianRational::from_str("1/3+22i/7").unwrap();
    ///
    /// let (z, o_re, o_im) = x
    ///     .clone()
    ///     .mul_gaussian_rational_prec_round_val_ref(&y, 5, 10, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "8.50+0.1416i");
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

    /// Multiplies a [`ComplexBigExponentFloat`] by a [`GaussianRational`], rounding each part of
    /// the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`. The [`ComplexBigExponentFloat`] is taken by reference and the
    /// [`GaussianRational`] by value. Two [`Ordering`]s are also returned, indicating whether the
    /// real and imaginary parts of the rounded product are less than, equal to, or greater than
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
    /// If the [`ComplexBigExponentFloat`] is $a+bi$ and the [`GaussianRational`] is $c+di$, the
    /// real part of the product is $ac-bd$ and the imaginary part is $ad+bc$. Each part is computed
    /// exactly and rounded once. Infinities are handled as in Annex G of the C99 standard: a value
    /// with an infinite part is an infinity, even if its other part is NaN, and its product with a
    /// nonzero [`GaussianRational`] always has an infinite part. A zero part of the
    /// [`GaussianRational`] is treated as a positive zero.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::mul_gaussian_rational_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of the [`ComplexBigExponentFloat`] and of
    /// the [`GaussianRational`].
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the product cannot be represented exactly with the given precision.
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
    /// let y = GaussianRational::from_str("1/3+22i/7").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     x.mul_gaussian_rational_prec_round_ref_val(y.clone(), 5, 10, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "8.50+0.1416i");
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

    /// Multiplies a [`ComplexBigExponentFloat`] by a [`GaussianRational`], rounding each part of
    /// the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`. Both are taken by reference. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded product are less
    /// than, equal to, or greater than those of the exact product. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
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
    /// If the [`ComplexBigExponentFloat`] is $a+bi$ and the [`GaussianRational`] is $c+di$, the
    /// real part of the product is $ac-bd$ and the imaginary part is $ad+bc$. Each part is computed
    /// exactly and rounded once. Infinities are handled as in Annex G of the C99 standard: a value
    /// with an infinite part is an infinity, even if its other part is NaN, and its product with a
    /// nonzero [`GaussianRational`] always has an infinite part. A zero part of the
    /// [`GaussianRational`] is treated as a positive zero.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::mul_gaussian_rational_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of the [`ComplexBigExponentFloat`] and of
    /// the [`GaussianRational`].
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the product cannot be represented exactly with the given precision.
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
    /// let y = GaussianRational::from_str("1/3+22i/7").unwrap();
    ///
    /// let (z, o_re, o_im) = x.mul_gaussian_rational_prec_round_ref_ref(&y, 5, 10, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "8.50+0.1416i");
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

    /// Multiplies a [`ComplexBigExponentFloat`] by a [`GaussianRational`] in place, rounding each
    /// part of the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`. The [`GaussianRational`] on the right-hand side is taken by
    /// value. Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts
    /// of the rounded product are less than, equal to, or greater than those of the exact product.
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
    /// If the [`ComplexBigExponentFloat`] is $a+bi$ and the [`GaussianRational`] is $c+di$, the
    /// real part of the product is $ac-bd$ and the imaginary part is $ad+bc$. Each part is computed
    /// exactly and rounded once. Infinities are handled as in Annex G of the C99 standard: a value
    /// with an infinite part is an infinity, even if its other part is NaN, and its product with a
    /// nonzero [`GaussianRational`] always has an infinite part. A zero part of the
    /// [`GaussianRational`] is treated as a positive zero.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::mul_gaussian_rational_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of the [`ComplexBigExponentFloat`] and of
    /// the [`GaussianRational`].
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the product cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = GaussianRational::from_str("1/3+22i/7").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(
    ///     x.mul_gaussian_rational_prec_round_assign(y.clone(), 5, 10, Floor, Ceiling),
    ///     (Less, Greater)
    /// );
    /// assert_eq!(x.to_string(), "8.50+0.1416i");
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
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

    /// Multiplies a [`ComplexBigExponentFloat`] by a [`GaussianRational`] in place, rounding each
    /// part of the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`. The [`GaussianRational`] on the right-hand side is taken by
    /// reference. Two [`Ordering`]s are also returned, indicating whether the real and imaginary
    /// parts of the rounded product are less than, equal to, or greater than those of the exact
    /// product. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// If the [`ComplexBigExponentFloat`] is $a+bi$ and the [`GaussianRational`] is $c+di$, the
    /// real part of the product is $ac-bd$ and the imaginary part is $ad+bc$. Each part is computed
    /// exactly and rounded once. Infinities are handled as in Annex G of the C99 standard: a value
    /// with an infinite part is an infinity, even if its other part is NaN, and its product with a
    /// nonzero [`GaussianRational`] always has an infinite part. A zero part of the
    /// [`GaussianRational`] is treated as a positive zero.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::mul_gaussian_rational_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of the [`ComplexBigExponentFloat`] and of
    /// the [`GaussianRational`].
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the product cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = GaussianRational::from_str("1/3+22i/7").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(
    ///     x.mul_gaussian_rational_prec_round_assign_ref(&y, 5, 10, Floor, Ceiling),
    ///     (Less, Greater)
    /// );
    /// assert_eq!(x.to_string(), "8.50+0.1416i");
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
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

    /// Multiplies a [`ComplexBigExponentFloat`] by a [`GaussianRational`], rounding each part of
    /// the result to the nearest value of the specified precision: `prec_re` for the real part and
    /// `prec_im` for the imaginary part. Both are taken by value. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded product are less
    /// than, equal to, or greater than those of the exact product. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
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
    /// If the [`ComplexBigExponentFloat`] is $a+bi$ and the [`GaussianRational`] is $c+di$, the
    /// real part of the product is $ac-bd$ and the imaginary part is $ad+bc$. Each part is computed
    /// exactly and rounded once. Infinities are handled as in Annex G of the C99 standard: a value
    /// with an infinite part is an infinity, even if its other part is NaN, and its product with a
    /// nonzero [`GaussianRational`] always has an infinite part. A zero part of the
    /// [`GaussianRational`] is treated as a positive zero.
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexBigExponentFloat::mul_gaussian_rational_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of the [`ComplexBigExponentFloat`] and of
    /// the [`GaussianRational`].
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
    /// let y = GaussianRational::from_str("1/3+22i/7").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().mul_gaussian_rational_prec(y.clone(), 5, 10);
    /// assert_eq!(z.to_string(), "8.50+0.1416i");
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

    /// Multiplies a [`ComplexBigExponentFloat`] by a [`GaussianRational`], rounding each part of
    /// the result to the nearest value of the specified precision: `prec_re` for the real part and
    /// `prec_im` for the imaginary part. The [`ComplexBigExponentFloat`] is taken by value and the
    /// [`GaussianRational`] by reference. Two [`Ordering`]s are also returned, indicating whether
    /// the real and imaginary parts of the rounded product are less than, equal to, or greater than
    /// those of the exact product. Whenever a part of the result is NaN, its [`Ordering`] is
    /// `Equal`.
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
    /// If the [`ComplexBigExponentFloat`] is $a+bi$ and the [`GaussianRational`] is $c+di$, the
    /// real part of the product is $ac-bd$ and the imaginary part is $ad+bc$. Each part is computed
    /// exactly and rounded once. Infinities are handled as in Annex G of the C99 standard: a value
    /// with an infinite part is an infinity, even if its other part is NaN, and its product with a
    /// nonzero [`GaussianRational`] always has an infinite part. A zero part of the
    /// [`GaussianRational`] is treated as a positive zero.
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexBigExponentFloat::mul_gaussian_rational_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of the [`ComplexBigExponentFloat`] and of
    /// the [`GaussianRational`].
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
    /// let y = GaussianRational::from_str("1/3+22i/7").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().mul_gaussian_rational_prec_val_ref(&y, 5, 10);
    /// assert_eq!(z.to_string(), "8.50+0.1416i");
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

    /// Multiplies a [`ComplexBigExponentFloat`] by a [`GaussianRational`], rounding each part of
    /// the result to the nearest value of the specified precision: `prec_re` for the real part and
    /// `prec_im` for the imaginary part. The [`ComplexBigExponentFloat`] is taken by reference and
    /// the [`GaussianRational`] by value. Two [`Ordering`]s are also returned, indicating whether
    /// the real and imaginary parts of the rounded product are less than, equal to, or greater than
    /// those of the exact product. Whenever a part of the result is NaN, its [`Ordering`] is
    /// `Equal`.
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
    /// If the [`ComplexBigExponentFloat`] is $a+bi$ and the [`GaussianRational`] is $c+di$, the
    /// real part of the product is $ac-bd$ and the imaginary part is $ad+bc$. Each part is computed
    /// exactly and rounded once. Infinities are handled as in Annex G of the C99 standard: a value
    /// with an infinite part is an infinity, even if its other part is NaN, and its product with a
    /// nonzero [`GaussianRational`] always has an infinite part. A zero part of the
    /// [`GaussianRational`] is treated as a positive zero.
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexBigExponentFloat::mul_gaussian_rational_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of the [`ComplexBigExponentFloat`] and of
    /// the [`GaussianRational`].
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
    /// let y = GaussianRational::from_str("1/3+22i/7").unwrap();
    ///
    /// let (z, o_re, o_im) = x.mul_gaussian_rational_prec_ref_val(y.clone(), 5, 10);
    /// assert_eq!(z.to_string(), "8.50+0.1416i");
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

    /// Multiplies a [`ComplexBigExponentFloat`] by a [`GaussianRational`], rounding each part of
    /// the result to the nearest value of the specified precision: `prec_re` for the real part and
    /// `prec_im` for the imaginary part. Both are taken by reference. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded product are less
    /// than, equal to, or greater than those of the exact product. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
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
    /// If the [`ComplexBigExponentFloat`] is $a+bi$ and the [`GaussianRational`] is $c+di$, the
    /// real part of the product is $ac-bd$ and the imaginary part is $ad+bc$. Each part is computed
    /// exactly and rounded once. Infinities are handled as in Annex G of the C99 standard: a value
    /// with an infinite part is an infinity, even if its other part is NaN, and its product with a
    /// nonzero [`GaussianRational`] always has an infinite part. A zero part of the
    /// [`GaussianRational`] is treated as a positive zero.
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexBigExponentFloat::mul_gaussian_rational_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of the [`ComplexBigExponentFloat`] and of
    /// the [`GaussianRational`].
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
    /// let y = GaussianRational::from_str("1/3+22i/7").unwrap();
    ///
    /// let (z, o_re, o_im) = x.mul_gaussian_rational_prec_ref_ref(&y, 5, 10);
    /// assert_eq!(z.to_string(), "8.50+0.1416i");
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

    /// Multiplies a [`ComplexBigExponentFloat`] by a [`GaussianRational`] in place, rounding each
    /// part of the result to the nearest value of the specified precision: `prec_re` for the real
    /// part and `prec_im` for the imaginary part. The [`GaussianRational`] on the right-hand side
    /// is taken by value. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded product are less than, equal to, or greater than those of the
    /// exact product. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// If the [`ComplexBigExponentFloat`] is $a+bi$ and the [`GaussianRational`] is $c+di$, the
    /// real part of the product is $ac-bd$ and the imaginary part is $ad+bc$. Each part is computed
    /// exactly and rounded once. Infinities are handled as in Annex G of the C99 standard: a value
    /// with an infinite part is an infinity, even if its other part is NaN, and its product with a
    /// nonzero [`GaussianRational`] always has an infinite part. A zero part of the
    /// [`GaussianRational`] is treated as a positive zero.
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexBigExponentFloat::mul_gaussian_rational_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of the [`ComplexBigExponentFloat`] and of
    /// the [`GaussianRational`].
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
    /// let y = GaussianRational::from_str("1/3+22i/7").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(
    ///     x.mul_gaussian_rational_prec_assign(y.clone(), 5, 10),
    ///     (Less, Greater)
    /// );
    /// assert_eq!(x.to_string(), "8.50+0.1416i");
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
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

    /// Multiplies a [`ComplexBigExponentFloat`] by a [`GaussianRational`] in place, rounding each
    /// part of the result to the nearest value of the specified precision: `prec_re` for the real
    /// part and `prec_im` for the imaginary part. The [`GaussianRational`] on the right-hand side
    /// is taken by reference. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded product are less than, equal to, or greater than those of the
    /// exact product. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// If the [`ComplexBigExponentFloat`] is $a+bi$ and the [`GaussianRational`] is $c+di$, the
    /// real part of the product is $ac-bd$ and the imaginary part is $ad+bc$. Each part is computed
    /// exactly and rounded once. Infinities are handled as in Annex G of the C99 standard: a value
    /// with an infinite part is an infinity, even if its other part is NaN, and its product with a
    /// nonzero [`GaussianRational`] always has an infinite part. A zero part of the
    /// [`GaussianRational`] is treated as a positive zero.
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexBigExponentFloat::mul_gaussian_rational_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of the [`ComplexBigExponentFloat`] and of
    /// the [`GaussianRational`].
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
    /// let y = GaussianRational::from_str("1/3+22i/7").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(
    ///     x.mul_gaussian_rational_prec_assign_ref(&y, 5, 10),
    ///     (Less, Greater)
    /// );
    /// assert_eq!(x.to_string(), "8.50+0.1416i");
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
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
}
