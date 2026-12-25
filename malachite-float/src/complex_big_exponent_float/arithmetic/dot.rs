// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::big_exponent_float::arithmetic::sum::sum_helper;
use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use alloc::vec::Vec;
use core::cmp::Ordering;
use malachite_base::num::basic::traits::Zero;
use malachite_base::rounding_modes::RoundingMode::{self, *};

fn dot_helper(
    xs: &[ComplexBigExponentFloat],
    ys: &[ComplexBigExponentFloat],
    (prec_re, prec_im): (u64, u64),
    (rm_re, rm_im): (RoundingMode, RoundingMode),
) -> (ComplexBigExponentFloat, Ordering, Ordering) {
    assert_eq!(
        xs.len(),
        ys.len(),
        "dot product requires slices of equal length"
    );
    let mut real_terms: Vec<BigExponentFloat> = Vec::with_capacity(xs.len() << 1);
    let mut imaginary_terms: Vec<BigExponentFloat> = Vec::with_capacity(xs.len() << 1);
    for (x, y) in xs.iter().zip(ys) {
        real_terms.push(&x.real * &y.real);
        real_terms.push(-(&x.imaginary * &y.imaginary));
        imaginary_terms.push(&x.real * &y.imaginary);
        imaginary_terms.push(&x.imaginary * &y.real);
    }
    let (real, o_re) = sum_helper(real_terms.iter(), prec_re, rm_re);
    let (imaginary, o_im) = sum_helper(imaginary_terms.iter(), prec_im, rm_im);
    (ComplexBigExponentFloat { real, imaginary }, o_re, o_im)
}

impl ComplexBigExponentFloat {
    /// Computes the dot product of two slices of [`ComplexBigExponentFloat`]s, without conjugating
    /// either, rounding each part of the result: the real part to `prec_re` bits with `rm_re`, and
    /// the imaginary part to `prec_im` bits with `rm_im`. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the rounded dot product are less than,
    /// equal to, or greater than those of the exact dot product. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f((x_k)_{k=0}^{n-1},(y_k)_{k=0}^{n-1},p_r,p_i,m_r,m_i) =
    /// \sum_{k=0}^{n-1} x_ky_k+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\sum_{k=0}^{n-1} x_ky_k)$ is infinite, zero, or NaN, $\varepsilon_r$ may be
    ///   ignored or assumed to be 0.
    /// - If $\Re(\sum_{k=0}^{n-1} x_ky_k)$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\sum_{k=0}^{n-1} x_ky_k)|\rfloor-p_r+1}$.
    /// - If $\Re(\sum_{k=0}^{n-1} x_ky_k)$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\sum_{k=0}^{n-1} x_ky_k)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\sum_{k=0}^{n-1} x_ky_k)$, $p_i$, and $m_i$
    ///   in place of $\Re(\sum_{k=0}^{n-1} x_ky_k)$, $p_r$, and $m_r$.
    ///
    /// Each part is rounded only once, no matter how many inputs there are. If $x_k=a_k+b_ki$ and
    /// $y_k=c_k+d_ki$, the real part is the dot product of $(a_0,b_0,a_1,b_1,\ldots)$ and
    /// $(c_0,-d_0,c_1,-d_1,\ldots)$, and the imaginary part is the dot product of
    /// $(a_0,b_0,a_1,b_1,\ldots)$ and $(d_0,c_0,d_1,c_1,\ldots)$. For each part, special cases are
    /// handled as in [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round).
    /// Since infinite products are not given special treatment, unlike in multiplication, both
    /// parts may be NaN even if a factor is infinite. The dot product of empty slices is 0.
    ///
    /// For a Hermitian inner product, conjugate the elements of one of the slices first.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::dot_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n(m \log m \log\log m + nm))$
    ///
    /// $M(n, m) = O(nm \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `xs.len()`, and $m$ is the maximum of
    /// the numbers of significant bits of the parts of `xs` and `ys`, and of `prec_re` and
    /// `prec_im`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, if `xs` and `ys` have different lengths, or if a
    /// rounding mode is `Exact` but the corresponding part of the dot product cannot be represented
    /// exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let xs: Vec<ComplexBigExponentFloat> =
    ///     ["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"]
    ///         .iter()
    ///         .map(|s| ComplexBigExponentFloat::from_str(s).unwrap())
    ///         .collect();
    /// let ys: Vec<ComplexBigExponentFloat> = ["1.0+2.0i", "-0.5-1.5i", "3.0i"]
    ///     .iter()
    ///     .map(|s| ComplexBigExponentFloat::from_str(s).unwrap())
    ///     .collect();
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::dot_prec_round(&xs, &ys, 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "8.0-10.597824i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::dot_prec_round(&xs, &ys, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "8.275177-10.5i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn dot_prec_round(
        xs: &[Self],
        ys: &[Self],
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        dot_helper(xs, ys, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes the dot product of two slices of [`ComplexBigExponentFloat`]s, without conjugating
    /// either, rounding the real part of the result to the nearest value with `prec_re` bits, and
    /// the imaginary part to the nearest value with `prec_im` bits. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded dot product are
    /// less than, equal to, or greater than those of the exact dot product. Whenever a part of the
    /// result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f((x_k)_{k=0}^{n-1},(y_k)_{k=0}^{n-1},p_r,p_i) =
    /// \sum_{k=0}^{n-1} x_ky_k+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\sum_{k=0}^{n-1} x_ky_k)$ is infinite, zero, or NaN, $\varepsilon_r$ may be
    ///   ignored or assumed to be 0.
    /// - If $\Re(\sum_{k=0}^{n-1} x_ky_k)$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\sum_{k=0}^{n-1} x_ky_k)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\sum_{k=0}^{n-1} x_ky_k)$ and $p_i$ in place
    ///   of $\Re(\sum_{k=0}^{n-1} x_ky_k)$ and $p_r$.
    ///
    /// Each part is rounded only once, no matter how many inputs there are. If $x_k=a_k+b_ki$ and
    /// $y_k=c_k+d_ki$, the real part is the dot product of $(a_0,b_0,a_1,b_1,\ldots)$ and
    /// $(c_0,-d_0,c_1,-d_1,\ldots)$, and the imaginary part is the dot product of
    /// $(a_0,b_0,a_1,b_1,\ldots)$ and $(d_0,c_0,d_1,c_1,\ldots)$. For each part, special cases are
    /// handled as in [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round).
    /// Since infinite products are not given special treatment, unlike in multiplication, both
    /// parts may be NaN even if a factor is infinite. The dot product of empty slices is 0.
    ///
    /// For a Hermitian inner product, conjugate the elements of one of the slices first.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::dot_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n(m \log m \log\log m + nm))$
    ///
    /// $M(n, m) = O(nm \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `xs.len()`, and $m$ is the maximum of
    /// the numbers of significant bits of the parts of `xs` and `ys`, and of `prec_re` and
    /// `prec_im`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if `xs` and `ys` have different lengths.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let xs: Vec<ComplexBigExponentFloat> =
    ///     ["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"]
    ///         .iter()
    ///         .map(|s| ComplexBigExponentFloat::from_str(s).unwrap())
    ///         .collect();
    /// let ys: Vec<ComplexBigExponentFloat> = ["1.0+2.0i", "-0.5-1.5i", "3.0i"]
    ///     .iter()
    ///     .map(|s| ComplexBigExponentFloat::from_str(s).unwrap())
    ///     .collect();
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::dot_prec(&xs, &ys, 5, 20);
    /// assert_eq!(z.to_string(), "8.50-10.59784i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::dot_prec(&xs, &ys, 20, 5);
    /// assert_eq!(z.to_string(), "8.275177-10.5i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn dot_prec(
        xs: &[Self],
        ys: &[Self],
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        dot_helper(xs, ys, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes the dot product of two slices of [`ComplexBigExponentFloat`]s, without conjugating
    /// either. The result is exact.
    ///
    /// $$
    /// f((x_k)_{k=0}^{n-1},(y_k)_{k=0}^{n-1}) =
    /// \sum_{k=0}^{n-1} x_ky_k.
    /// $$
    ///
    /// See [`ComplexBigExponentFloat::dot_prec_round`] for the special cases.
    ///
    /// Warning: the exact result may need a number of bits proportional to the difference between
    /// the exponents of the products.
    ///
    /// # Worst-case complexity
    /// $T(n, m, d) = O(n(m \log m \log\log m + d))$
    ///
    /// $M(n, m, d) = O(m \log m + d)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `xs.len()`, $m$ is the maximum of the
    /// numbers of significant bits of the parts of `xs` and `ys`, and $d$ is the greatest
    /// difference between the exponents of nonzero products of parts.
    ///
    /// # Panics
    /// Panics if `xs` and `ys` have different lengths.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// let xs: Vec<ComplexBigExponentFloat> =
    ///     ["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"]
    ///         .iter()
    ///         .map(|s| ComplexBigExponentFloat::from_str(s).unwrap())
    ///         .collect();
    /// let ys: Vec<ComplexBigExponentFloat> = ["1.0+2.0i", "-0.5-1.5i", "3.0i"]
    ///     .iter()
    ///     .map(|s| ComplexBigExponentFloat::from_str(s).unwrap())
    ///     .collect();
    /// assert_eq!(
    ///     ComplexBigExponentFloat::dot(&xs, &ys).to_string(),
    ///     "8.275179207-10.597833917i"
    /// );
    /// ```
    pub fn dot(xs: &[Self], ys: &[Self]) -> Self {
        assert_eq!(
            xs.len(),
            ys.len(),
            "dot product requires slices of equal length"
        );
        let mut real = BigExponentFloat::ZERO;
        let mut imaginary = BigExponentFloat::ZERO;
        for (x, y) in xs.iter().zip(ys) {
            real += &x.real * &y.real;
            real -= &x.imaginary * &y.imaginary;
            imaginary += &x.real * &y.imaginary;
            imaginary += &x.imaginary * &y.real;
        }
        Self { real, imaginary }
    }
}
