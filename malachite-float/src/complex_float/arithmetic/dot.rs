// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::float::arithmetic::dot::dot_prec_round_helper;
use crate::float::arithmetic::sum::max_prec;
use crate::{ComplexFloat, Float};
use alloc::vec::Vec;
use core::cmp::Ordering;
use malachite_base::rounding_modes::RoundingMode::{self, *};

fn dot_helper(
    xs: &[ComplexFloat],
    ys: &[ComplexFloat],
    (prec_re, prec_im): (u64, u64),
    (rm_re, rm_im): (RoundingMode, RoundingMode),
) -> (ComplexFloat, Ordering, Ordering) {
    assert_eq!(
        xs.len(),
        ys.len(),
        "dot product requires slices of equal length"
    );
    // (a + bi)(c + di) = (ac + b(-d)) + (ad + bc)i
    let minus_ds: Vec<Float> = ys.iter().map(|y| -&y.imaginary).collect();
    let mut real_terms = Vec::with_capacity(xs.len() << 1);
    let mut imaginary_terms = Vec::with_capacity(xs.len() << 1);
    for ((x, y), minus_d) in xs.iter().zip(ys).zip(&minus_ds) {
        real_terms.push((&x.real, &y.real));
        real_terms.push((&x.imaginary, minus_d));
        imaginary_terms.push((&x.real, &y.imaginary));
        imaginary_terms.push((&x.imaginary, &y.real));
    }
    let (real, o_re) = dot_prec_round_helper(&real_terms, prec_re, rm_re);
    let (imaginary, o_im) = dot_prec_round_helper(&imaginary_terms, prec_im, rm_im);
    (ComplexFloat { real, imaginary }, o_re, o_im)
}

impl ComplexFloat {
    /// Computes the dot product of two slices of [`ComplexFloat`]s, without conjugating either,
    /// rounding each part of the result: the real part to `prec_re` bits with `rm_re`, and the
    /// imaginary part to `prec_im` bits with `rm_im`. Two [`Ordering`]s are also returned,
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
    /// $(a_0,b_0,a_1,b_1,\ldots)$ and $(d_0,c_0,d_1,c_1,\ldots)$. For each part, special cases,
    /// overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round). Since infinite products are not
    /// given special treatment, unlike in multiplication, both parts may be NaN even if a factor is
    /// infinite. The dot product of empty slices is 0.
    ///
    /// For a Hermitian inner product, conjugate the elements of one of the slices first.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::dot_prec`] instead. If you want the precision of each part to be the maximum
    /// of the precisions of all the parts of the inputs, consider using [`ComplexFloat::dot_round`]
    /// instead. If both of these things are true, consider using [`ComplexFloat::dot`] instead.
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let xs: Vec<ComplexFloat> =
    ///     ["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"]
    ///         .iter()
    ///         .map(|s| ComplexFloat::from_str(s).unwrap())
    ///         .collect();
    /// let ys: Vec<ComplexFloat> = ["1.0+2.0i", "-0.5-1.5i", "3.0i"]
    ///     .iter()
    ///     .map(|s| ComplexFloat::from_str(s).unwrap())
    ///     .collect();
    ///
    /// let (z, o_re, o_im) = ComplexFloat::dot_prec_round(&xs, &ys, 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "8.00-10.597824i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::dot_prec_round(&xs, &ys, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "8.2751770-10.5i");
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

    /// Computes the dot product of two slices of [`ComplexFloat`]s, without conjugating either,
    /// rounding the real part of the result to the nearest value with `prec_re` bits, and the
    /// imaginary part to the nearest value with `prec_im` bits. Two [`Ordering`]s are also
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
    /// $(a_0,b_0,a_1,b_1,\ldots)$ and $(d_0,c_0,d_1,c_1,\ldots)$. For each part, special cases,
    /// overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round). Since infinite products are not
    /// given special treatment, unlike in multiplication, both parts may be NaN even if a factor is
    /// infinite. The dot product of empty slices is 0.
    ///
    /// For a Hermitian inner product, conjugate the elements of one of the slices first.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::dot_prec_round`] instead. If you want the precision of each part to be the
    /// maximum of the precisions of all the parts of the inputs, consider using
    /// [`ComplexFloat::dot`] instead.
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let xs: Vec<ComplexFloat> =
    ///     ["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"]
    ///         .iter()
    ///         .map(|s| ComplexFloat::from_str(s).unwrap())
    ///         .collect();
    /// let ys: Vec<ComplexFloat> = ["1.0+2.0i", "-0.5-1.5i", "3.0i"]
    ///     .iter()
    ///     .map(|s| ComplexFloat::from_str(s).unwrap())
    ///     .collect();
    ///
    /// let (z, o_re, o_im) = ComplexFloat::dot_prec(&xs, &ys, 5, 20);
    /// assert_eq!(z.to_string(), "8.50-10.597839i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::dot_prec(&xs, &ys, 20, 5);
    /// assert_eq!(z.to_string(), "8.2751770-10.5i");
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

    /// Computes the dot product of two slices of [`ComplexFloat`]s, without conjugating either,
    /// rounding the real part of the result with `rm_re` and the imaginary part with `rm_im`. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded dot product are less than, equal to, or greater than those of the exact dot product.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of all the parts
    /// of the inputs, or 1 if there are no inputs. See [`RoundingMode`] for a description of the
    /// possible rounding modes.
    ///
    /// $$
    /// f((x_k)_{k=0}^{n-1},(y_k)_{k=0}^{n-1},m_r,m_i) =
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
    /// Here $p_r$ and $p_i$ are the precisions of the parts of the result.
    ///
    /// Each part is rounded only once, no matter how many inputs there are. If $x_k=a_k+b_ki$ and
    /// $y_k=c_k+d_ki$, the real part is the dot product of $(a_0,b_0,a_1,b_1,\ldots)$ and
    /// $(c_0,-d_0,c_1,-d_1,\ldots)$, and the imaginary part is the dot product of
    /// $(a_0,b_0,a_1,b_1,\ldots)$ and $(d_0,c_0,d_1,c_1,\ldots)$. For each part, special cases,
    /// overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round). Since infinite products are not
    /// given special treatment, unlike in multiplication, both parts may be NaN even if a factor is
    /// infinite. The dot product of empty slices is 0.
    ///
    /// For a Hermitian inner product, conjugate the elements of one of the slices first.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::dot_prec_round`] instead. If you know you'll be using `Nearest` for both
    /// parts, consider using [`ComplexFloat::dot`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n(m \log m \log\log m + nm))$
    ///
    /// $M(n, m) = O(nm \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `xs.len()`, and $m$ is the maximum of
    /// the numbers of significant bits of the parts of `xs` and `ys`.
    ///
    /// # Panics
    /// Panics if `xs` and `ys` have different lengths, or if a rounding mode is `Exact` but the
    /// corresponding part of the dot product cannot be represented exactly with the precision of
    /// the result.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let xs: Vec<ComplexFloat> =
    ///     ["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"]
    ///         .iter()
    ///         .map(|s| ComplexFloat::from_str(s).unwrap())
    ///         .collect();
    /// let ys: Vec<ComplexFloat> = ["1.0+2.0i", "-0.5-1.5i", "3.0i"]
    ///     .iter()
    ///     .map(|s| ComplexFloat::from_str(s).unwrap())
    ///     .collect();
    ///
    /// let (z, o_re, o_im) = ComplexFloat::dot_round(&xs, &ys, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "8.275179148-10.59783387i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::dot_round(&xs, &ys, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "8.275179148-10.59783387i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    pub fn dot_round(
        xs: &[Self],
        ys: &[Self],
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = max_prec(xs.iter().chain(ys).flat_map(|z| [&z.real, &z.imaginary]));
        dot_helper(xs, ys, (prec, prec), (rm_re, rm_im))
    }

    /// Computes the dot product of two slices of [`ComplexFloat`]s, without conjugating either.
    /// Both parts of the result have the maximum of the precisions of all the parts of the inputs,
    /// or 1 if there are no inputs, and are rounded to the nearest values of that precision.
    ///
    /// $$
    /// f((x_k)_{k=0}^{n-1},(y_k)_{k=0}^{n-1}) =
    /// \sum_{k=0}^{n-1} x_ky_k+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\sum_{k=0}^{n-1} x_ky_k)$ is infinite, zero, or NaN, $\varepsilon_r$ may be
    ///   ignored or assumed to be 0.
    /// - If $\Re(\sum_{k=0}^{n-1} x_ky_k)$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\sum_{k=0}^{n-1} x_ky_k)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\sum_{k=0}^{n-1} x_ky_k)$ and $p_i$ in place
    ///   of $\Re(\sum_{k=0}^{n-1} x_ky_k)$ and $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are the precisions of the parts of the result.
    ///
    /// See [`ComplexFloat::dot_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::dot_round`] instead. If you want to specify the output precisions, consider
    /// using [`ComplexFloat::dot_prec`]. If you want both of these things, consider using
    /// [`ComplexFloat::dot_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n(m \log m \log\log m + nm))$
    ///
    /// $M(n, m) = O(nm \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `xs.len()`, and $m$ is the maximum of
    /// the numbers of significant bits of the parts of `xs` and `ys`.
    ///
    /// # Panics
    /// Panics if `xs` and `ys` have different lengths.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    ///
    /// let xs: Vec<ComplexFloat> =
    ///     ["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"]
    ///         .iter()
    ///         .map(|s| ComplexFloat::from_str(s).unwrap())
    ///         .collect();
    /// let ys: Vec<ComplexFloat> = ["1.0+2.0i", "-0.5-1.5i", "3.0i"]
    ///     .iter()
    ///     .map(|s| ComplexFloat::from_str(s).unwrap())
    ///     .collect();
    /// assert_eq!(
    ///     ComplexFloat::dot(&xs, &ys).to_string(),
    ///     "8.275179148-10.59783387i"
    /// );
    /// ```
    #[inline]
    pub fn dot(xs: &[Self], ys: &[Self]) -> Self {
        Self::dot_round(xs, ys, Nearest, Nearest).0
    }
}
