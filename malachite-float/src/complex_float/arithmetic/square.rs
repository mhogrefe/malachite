// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::complex_float::arithmetic::mul::{
    complex_float_mantissa, recover_infinite_product, round_scaled_gaussian_integer,
};
use crate::complex_float::comparison::cmp_abs::abs_is_infinite;
use crate::float::arithmetic::mul_add_mul::mul_add_mul_helper;
use crate::{ComplexFloat, Float};
use core::cmp::Ordering::{self, *};
use core::cmp::max;
use malachite_base::num::arithmetic::traits::{Square, SquareAssign};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::rounding_modes::RoundingMode::{self, *};

// The threshold, in bits, for computing the real part from the same squares as the imaginary part.
pub(crate) const THREE_SQUARES_THRESHOLD_BITS: u64 = 20 * 64;

// a^2 + b^2, or a^2 - b^2 if `subtract` is true
pub(crate) fn add_or_subtract_squares(
    a: &Float,
    b: &Float,
    subtract: bool,
    prec: u64,
    rm: RoundingMode,
) -> (Float, Ordering) {
    if let (Some(a_prec), Some(b_prec)) = (a.get_prec(), b.get_prec()) {
        // The squares are exact unless they overflow or underflow.
        let (a_squared, a_o) = a.square_prec_ref(a_prec << 1);
        let (b_squared, b_o) = b.square_prec_ref(b_prec << 1);
        if a_o == Equal && b_o == Equal {
            return if subtract {
                a_squared.sub_prec_round(b_squared, prec, rm)
            } else {
                a_squared.add_prec_round(b_squared, prec, rm)
            };
        }
    }
    mul_add_mul_helper(a, a, b, b, subtract, prec, rm)
}

// 2ab
fn twice_product(a: &Float, b: &Float, prec: u64, rm: RoundingMode) -> (Float, Ordering) {
    // Doubling a factor rather than the product avoids a second rounding when the product
    // underflows. If neither factor can be doubled, then the product overflows anyway.
    for (x, y) in [(a, b), (b, a)] {
        if x.get_exponent().is_some_and(|e| e < Float::MAX_EXPONENT) && y.get_exponent().is_some() {
            return (x << 1u32).mul_prec_round_val_ref(y, prec, rm);
        }
    }
    mul_add_mul_helper(a, b, a, b, false, prec, rm)
}

// This is equivalent to `mpc_sqr` from `sqr.c`, MPC 1.4.1, except that the square of a value with
// an infinite part and a NaN part is infinite, as it is when `mpc_mul` computes it.
pub(crate) fn square_helper(
    x: &ComplexFloat,
    precs: (u64, u64),
    rms: (RoundingMode, RoundingMode),
) -> (ComplexFloat, Ordering, Ordering) {
    if let Some((x, e)) = complex_float_mantissa(x, THREE_SQUARES_THRESHOLD_BITS) {
        return round_scaled_gaussian_integer(x.square(), e << 1, precs, rms);
    }
    let (a, b) = (&x.real, &x.imaginary);
    let (real, o_re) = add_or_subtract_squares(a, b, true, precs.0, rms.0);
    let (imaginary, o_im) = twice_product(a, b, precs.1, rms.1);
    if real.is_nan() && imaginary.is_nan() && abs_is_infinite(a, b) {
        let (real, imaginary) = recover_infinite_product((a, b), (a, b));
        return (ComplexFloat { real, imaginary }, Equal, Equal);
    }
    (ComplexFloat { real, imaginary }, o_re, o_im)
}

// The precision of both parts of the square when none is specified, and of the product with a
// `GaussianRational`.
pub(crate) fn square_prec_of(x: &ComplexFloat) -> u64 {
    max(x.real.significant_bits(), x.imaginary.significant_bits())
}

impl ComplexFloat {
    /// Squares a [`ComplexFloat`], rounding each part of the result: the real part to `prec_re`
    /// bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. The
    /// [`ComplexFloat`] is taken by value. Two [`Ordering`]s are also returned, indicating whether
    /// the real and imaginary parts of the rounded square are less than, equal to, or greater than
    /// those of the exact square. Whenever a part of the result is NaN, its [`Ordering`] is
    /// `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = x^2+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^2)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^2)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x^2)|\rfloor-p_r+1}$.
    /// - If $\Re(x^2)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x^2)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^2)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x^2)$, $p_r$, and $m_r$.
    ///
    /// If the input is $a+bi$, the real part of the square is $a^2-b^2$ and the imaginary part is
    /// $2ab$. Each part is computed exactly and rounded once. Infinities are handled as in Annex G
    /// of the C99 standard: a value with an infinite part is an infinity, even if its other part is
    /// NaN, and its square always has an infinite part.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::square_prec`] instead. If you want both parts to have the precision of the
    /// most precise part of the input, consider using [`ComplexFloat::square_round`] instead. If
    /// both of these things are true, consider using
    /// [`ComplexFloat::square`](malachite_base::num::arithmetic::traits::Square::square) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the square cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().square_prec_round(5, 10, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-7.50-1.8105i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.square_prec_round(20, 5, Nearest, Up);
    /// assert_eq!(z.to_string(), "-7.2779465-1.81i");
    /// assert_eq!((o_re, o_im), (Less, Less));
    /// ```
    #[inline]
    pub fn square_prec_round(
        self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        square_helper(&self, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Squares a [`ComplexFloat`], rounding each part of the result: the real part to `prec_re`
    /// bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. The
    /// [`ComplexFloat`] is taken by reference. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded square are less than, equal to, or
    /// greater than those of the exact square. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = x^2+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^2)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^2)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x^2)|\rfloor-p_r+1}$.
    /// - If $\Re(x^2)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x^2)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^2)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x^2)$, $p_r$, and $m_r$.
    ///
    /// If the input is $a+bi$, the real part of the square is $a^2-b^2$ and the imaginary part is
    /// $2ab$. Each part is computed exactly and rounded once. Infinities are handled as in Annex G
    /// of the C99 standard: a value with an infinite part is an infinity, even if its other part is
    /// NaN, and its square always has an infinite part.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::square_prec`] instead. If you want both parts to have the precision of the
    /// most precise part of the input, consider using [`ComplexFloat::square_round`] instead. If
    /// both of these things are true, consider using
    /// [`ComplexFloat::square`](malachite_base::num::arithmetic::traits::Square::square) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the square cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.square_prec_round_ref(5, 10, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-7.50-1.8105i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.square_prec_round_ref(20, 5, Nearest, Up);
    /// assert_eq!(z.to_string(), "-7.2779465-1.81i");
    /// assert_eq!((o_re, o_im), (Less, Less));
    /// ```
    #[inline]
    pub fn square_prec_round_ref(
        &self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        square_helper(self, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Squares a [`ComplexFloat`] in place, rounding each part of the result: the real part to
    /// `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded square are less than, equal to, or greater than those of the exact square. Whenever
    /// a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets x^2+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^2)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^2)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x^2)|\rfloor-p_r+1}$.
    /// - If $\Re(x^2)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x^2)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^2)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x^2)$, $p_r$, and $m_r$.
    ///
    /// If the input is $a+bi$, the real part of the square is $a^2-b^2$ and the imaginary part is
    /// $2ab$. Each part is computed exactly and rounded once. Infinities are handled as in Annex G
    /// of the C99 standard: a value with an infinite part is an infinity, even if its other part is
    /// NaN, and its square always has an infinite part.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::square_prec`] instead. If you want both parts to have the precision of the
    /// most precise part of the input, consider using [`ComplexFloat::square_round`] instead. If
    /// both of these things are true, consider using
    /// [`ComplexFloat::square`](malachite_base::num::arithmetic::traits::Square::square) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the square cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(
    ///     x.square_prec_round_assign(5, 10, Floor, Ceiling),
    ///     (Less, Greater)
    /// );
    /// assert_eq!(x.to_string(), "-7.50-1.8105i");
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(x.square_prec_round_assign(20, 5, Nearest, Up), (Less, Less));
    /// assert_eq!(x.to_string(), "-7.2779465-1.81i");
    /// ```
    pub fn square_prec_round_assign(
        &mut self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let (result, o_re, o_im) = square_helper(self, (prec_re, prec_im), (rm_re, rm_im));
        *self = result;
        (o_re, o_im)
    }

    /// Squares a [`ComplexFloat`], rounding each part of the result to the nearest value of the
    /// specified precision: `prec_re` for the real part and `prec_im` for the imaginary part. The
    /// [`ComplexFloat`] is taken by value. Two [`Ordering`]s are also returned, indicating whether
    /// the real and imaginary parts of the rounded square are less than, equal to, or greater than
    /// those of the exact square. Whenever a part of the result is NaN, its [`Ordering`] is
    /// `Equal`.
    ///
    /// $$
    /// f(x,p_r,p_i) = x^2+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^2)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^2)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x^2)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^2)$ and $p_i$ in place of $\Re(x^2)$ and
    ///   $p_r$.
    ///
    /// If the input is $a+bi$, the real part of the square is $a^2-b^2$ and the imaginary part is
    /// $2ab$. Each part is computed exactly and rounded once. Infinities are handled as in Annex G
    /// of the C99 standard: a value with an infinite part is an infinity, even if its other part is
    /// NaN, and its square always has an infinite part.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::square_prec_round`]
    /// instead. If you want both parts to have the precision of the most precise part of the input,
    /// consider using
    /// [`ComplexFloat::square`](malachite_base::num::arithmetic::traits::Square::square) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().square_prec(5, 10);
    /// assert_eq!(z.to_string(), "-7.25-1.8125i");
    /// assert_eq!((o_re, o_im), (Greater, Less));
    ///
    /// let (z, o_re, o_im) = x.square_prec(20, 5);
    /// assert_eq!(z.to_string(), "-7.2779465-1.81i");
    /// assert_eq!((o_re, o_im), (Less, Less));
    /// ```
    #[inline]
    pub fn square_prec(self, prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        square_helper(&self, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Squares a [`ComplexFloat`], rounding each part of the result to the nearest value of the
    /// specified precision: `prec_re` for the real part and `prec_im` for the imaginary part. The
    /// [`ComplexFloat`] is taken by reference. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded square are less than, equal to, or
    /// greater than those of the exact square. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,p_r,p_i) = x^2+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^2)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^2)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x^2)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^2)$ and $p_i$ in place of $\Re(x^2)$ and
    ///   $p_r$.
    ///
    /// If the input is $a+bi$, the real part of the square is $a^2-b^2$ and the imaginary part is
    /// $2ab$. Each part is computed exactly and rounded once. Infinities are handled as in Annex G
    /// of the C99 standard: a value with an infinite part is an infinity, even if its other part is
    /// NaN, and its square always has an infinite part.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::square_prec_round`]
    /// instead. If you want both parts to have the precision of the most precise part of the input,
    /// consider using
    /// [`ComplexFloat::square`](malachite_base::num::arithmetic::traits::Square::square) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.square_prec_ref(5, 10);
    /// assert_eq!(z.to_string(), "-7.25-1.8125i");
    /// assert_eq!((o_re, o_im), (Greater, Less));
    ///
    /// let (z, o_re, o_im) = x.square_prec_ref(20, 5);
    /// assert_eq!(z.to_string(), "-7.2779465-1.81i");
    /// assert_eq!((o_re, o_im), (Less, Less));
    /// ```
    #[inline]
    pub fn square_prec_ref(&self, prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        square_helper(self, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Squares a [`ComplexFloat`] in place, rounding each part of the result to the nearest value
    /// of the specified precision: `prec_re` for the real part and `prec_im` for the imaginary
    /// part. Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts
    /// of the rounded square are less than, equal to, or greater than those of the exact square.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// x \gets x^2+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^2)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^2)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x^2)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^2)$ and $p_i$ in place of $\Re(x^2)$ and
    ///   $p_r$.
    ///
    /// If the input is $a+bi$, the real part of the square is $a^2-b^2$ and the imaginary part is
    /// $2ab$. Each part is computed exactly and rounded once. Infinities are handled as in Annex G
    /// of the C99 standard: a value with an infinite part is an infinity, even if its other part is
    /// NaN, and its square always has an infinite part.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::square_prec_round`]
    /// instead. If you want both parts to have the precision of the most precise part of the input,
    /// consider using
    /// [`ComplexFloat::square`](malachite_base::num::arithmetic::traits::Square::square) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(x.square_prec_assign(5, 10), (Greater, Less));
    /// assert_eq!(x.to_string(), "-7.25-1.8125i");
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(x.square_prec_assign(20, 5), (Less, Less));
    /// assert_eq!(x.to_string(), "-7.2779465-1.81i");
    /// ```
    pub fn square_prec_assign(&mut self, prec_re: u64, prec_im: u64) -> (Ordering, Ordering) {
        let (result, o_re, o_im) = square_helper(self, (prec_re, prec_im), (Nearest, Nearest));
        *self = result;
        (o_re, o_im)
    }

    /// Squares a [`ComplexFloat`], rounding the real part of the result with `rm_re` and the
    /// imaginary part with `rm_im`. The precision of both parts of the result is the maximum of the
    /// precisions of the two parts of the input. The [`ComplexFloat`] is taken by value. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded square are less than, equal to, or greater than those of the exact square. Whenever
    /// a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,m_r,m_i) = x^2+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^2)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^2)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x^2)|\rfloor-p_r+1}$.
    /// - If $\Re(x^2)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x^2)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^2)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x^2)$, $p_r$, and $m_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the two parts of the input.
    ///
    /// If the input is $a+bi$, the real part of the square is $a^2-b^2$ and the imaginary part is
    /// $2ab$. Each part is computed exactly and rounded once. Infinities are handled as in Annex G
    /// of the C99 standard: a value with an infinite part is an infinity, even if its other part is
    /// NaN, and its square always has an infinite part.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you want to specify the precisions of the result, consider using
    /// [`ComplexFloat::square_prec_round`] instead. If you know you'll be using `Nearest` for both
    /// parts, consider using
    /// [`ComplexFloat::square`](malachite_base::num::arithmetic::traits::Square::square) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the square cannot be
    /// represented exactly with the precision described above.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().square_round(Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-7.277944922-1.812187836i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.square_round(Up, Down);
    /// assert_eq!(z.to_string(), "-7.277944922-1.812187836i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    /// ```
    pub fn square_round(
        self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = square_prec_of(&self);
        square_helper(&self, (prec, prec), (rm_re, rm_im))
    }

    /// Squares a [`ComplexFloat`], rounding the real part of the result with `rm_re` and the
    /// imaginary part with `rm_im`. The precision of both parts of the result is the maximum of the
    /// precisions of the two parts of the input. The [`ComplexFloat`] is taken by reference. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded square are less than, equal to, or greater than those of the exact square. Whenever
    /// a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,m_r,m_i) = x^2+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^2)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^2)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x^2)|\rfloor-p_r+1}$.
    /// - If $\Re(x^2)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x^2)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^2)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x^2)$, $p_r$, and $m_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the two parts of the input.
    ///
    /// If the input is $a+bi$, the real part of the square is $a^2-b^2$ and the imaginary part is
    /// $2ab$. Each part is computed exactly and rounded once. Infinities are handled as in Annex G
    /// of the C99 standard: a value with an infinite part is an infinity, even if its other part is
    /// NaN, and its square always has an infinite part.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you want to specify the precisions of the result, consider using
    /// [`ComplexFloat::square_prec_round`] instead. If you know you'll be using `Nearest` for both
    /// parts, consider using
    /// [`ComplexFloat::square`](malachite_base::num::arithmetic::traits::Square::square) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the square cannot be
    /// represented exactly with the precision described above.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.square_round_ref(Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-7.277944922-1.812187836i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.square_round_ref(Up, Down);
    /// assert_eq!(z.to_string(), "-7.277944922-1.812187836i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    /// ```
    pub fn square_round_ref(
        &self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = square_prec_of(self);
        square_helper(self, (prec, prec), (rm_re, rm_im))
    }

    /// Squares a [`ComplexFloat`] in place, rounding the real part of the result with `rm_re` and
    /// the imaginary part with `rm_im`. The precision of both parts of the result is the maximum of
    /// the precisions of the two parts of the input. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the rounded square are less than, equal
    /// to, or greater than those of the exact square. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets x^2+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^2)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^2)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x^2)|\rfloor-p_r+1}$.
    /// - If $\Re(x^2)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x^2)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^2)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x^2)$, $p_r$, and $m_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the two parts of the input.
    ///
    /// If the input is $a+bi$, the real part of the square is $a^2-b^2$ and the imaginary part is
    /// $2ab$. Each part is computed exactly and rounded once. Infinities are handled as in Annex G
    /// of the C99 standard: a value with an infinite part is an infinity, even if its other part is
    /// NaN, and its square always has an infinite part.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you want to specify the precisions of the result, consider using
    /// [`ComplexFloat::square_prec_round`] instead. If you know you'll be using `Nearest` for both
    /// parts, consider using
    /// [`ComplexFloat::square`](malachite_base::num::arithmetic::traits::Square::square) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the square cannot be
    /// represented exactly with the precision described above.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(x.square_round_assign(Floor, Ceiling), (Less, Greater));
    /// assert_eq!(x.to_string(), "-7.277944922-1.812187836i");
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(x.square_round_assign(Up, Down), (Less, Greater));
    /// assert_eq!(x.to_string(), "-7.277944922-1.812187836i");
    /// ```
    pub fn square_round_assign(
        &mut self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let prec = square_prec_of(self);
        let (result, o_re, o_im) = square_helper(self, (prec, prec), (rm_re, rm_im));
        *self = result;
        (o_re, o_im)
    }
}

impl Square for ComplexFloat {
    type Output = Self;

    /// Squares a [`ComplexFloat`], taking it by value. The precision of both parts of the result is
    /// the maximum of the precisions of the two parts of the input. The parts are rounded to
    /// nearest.
    ///
    /// $$
    /// f(x) = x^2+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^2)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^2)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x^2)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^2)$ and $p_i$ in place of $\Re(x^2)$ and
    ///   $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the two parts of the input.
    ///
    /// If the input is $a+bi$, the real part of the square is $a^2-b^2$ and the imaginary part is
    /// $2ab$. Each part is computed exactly and rounded once. Infinities are handled as in Annex G
    /// of the C99 standard: a value with an infinite part is an infinity, even if its other part is
    /// NaN, and its square always has an infinite part.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::square_round`]
    /// instead. If you want to specify the precisions of the result, consider using
    /// [`ComplexFloat::square_prec`] instead. If you want both of these things, consider using
    /// [`ComplexFloat::square_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::Square;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     ComplexFloat::from_str("1.5-2.0i")
    ///         .unwrap()
    ///         .square()
    ///         .to_string(),
    ///     "-2.0-6.0i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("Infinity+NaN*i")
    ///         .unwrap()
    ///         .square()
    ///         .to_string(),
    ///     "Infinity+NaN*i"
    /// );
    /// ```
    #[inline]
    fn square(self) -> Self {
        self.square_round(Nearest, Nearest).0
    }
}

impl Square for &ComplexFloat {
    type Output = ComplexFloat;

    /// Squares a [`ComplexFloat`], taking it by reference. The precision of both parts of the
    /// result is the maximum of the precisions of the two parts of the input. The parts are rounded
    /// to nearest.
    ///
    /// $$
    /// f(x) = x^2+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^2)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^2)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x^2)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^2)$ and $p_i$ in place of $\Re(x^2)$ and
    ///   $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the two parts of the input.
    ///
    /// If the input is $a+bi$, the real part of the square is $a^2-b^2$ and the imaginary part is
    /// $2ab$. Each part is computed exactly and rounded once. Infinities are handled as in Annex G
    /// of the C99 standard: a value with an infinite part is an infinity, even if its other part is
    /// NaN, and its square always has an infinite part.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::square_round`]
    /// instead. If you want to specify the precisions of the result, consider using
    /// [`ComplexFloat::square_prec`] instead. If you want both of these things, consider using
    /// [`ComplexFloat::square_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::Square;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("1.5-2.0i").unwrap())
    ///         .square()
    ///         .to_string(),
    ///     "-2.0-6.0i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("Infinity+NaN*i").unwrap())
    ///         .square()
    ///         .to_string(),
    ///     "Infinity+NaN*i"
    /// );
    /// ```
    #[inline]
    fn square(self) -> ComplexFloat {
        self.square_round_ref(Nearest, Nearest).0
    }
}

impl SquareAssign for ComplexFloat {
    /// Squares a [`ComplexFloat`] in place. The precision of both parts of the result is the
    /// maximum of the precisions of the two parts of the input. The parts are rounded to nearest.
    ///
    /// $$
    /// x \gets x^2+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^2)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^2)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x^2)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^2)$ and $p_i$ in place of $\Re(x^2)$ and
    ///   $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the two parts of the input.
    ///
    /// If the input is $a+bi$, the real part of the square is $a^2-b^2$ and the imaginary part is
    /// $2ab$. Each part is computed exactly and rounded once. Infinities are handled as in Annex G
    /// of the C99 standard: a value with an infinite part is an infinity, even if its other part is
    /// NaN, and its square always has an infinite part.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::square_round`]
    /// instead. If you want to specify the precisions of the result, consider using
    /// [`ComplexFloat::square_prec`] instead. If you want both of these things, consider using
    /// [`ComplexFloat::square_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::SquareAssign;
    /// use malachite_float::ComplexFloat;
    ///
    /// let mut x = ComplexFloat::from_str("1.5-2.0i").unwrap();
    /// x.square_assign();
    /// assert_eq!(x.to_string(), "-2.0-6.0i");
    /// ```
    #[inline]
    fn square_assign(&mut self) {
        self.square_round_assign(Nearest, Nearest);
    }
}
