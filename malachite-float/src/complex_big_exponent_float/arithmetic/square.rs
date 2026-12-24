// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::arithmetic::add::add_helper;
use crate::big_exponent_float::arithmetic::mul::mul_helper;
use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::arithmetic::mul::{
    PartRounding, complex_big_exponent_float_mantissa, round_scaled_gaussian_integer,
};
use crate::complex_float::arithmetic::mul::recover_infinite_product;
use crate::complex_float::arithmetic::square::THREE_SQUARES_THRESHOLD_BITS;
use crate::complex_float::comparison::cmp_abs::abs_is_infinite;
use alloc::borrow::Cow;
use core::cmp::Ordering::{self, *};
use malachite_base::num::arithmetic::traits::{Square, SquareAssign};
use malachite_base::rounding_modes::RoundingMode::{self, *};

// See the function of the same name for `ComplexFloat`s.
pub(crate) fn square_helper(
    x: &ComplexBigExponentFloat,
    roundings: (PartRounding, PartRounding),
) -> (ComplexBigExponentFloat, Ordering, Ordering) {
    if let Some((x, e)) = complex_big_exponent_float_mantissa(x, THREE_SQUARES_THRESHOLD_BITS) {
        return round_scaled_gaussian_integer(x.square(), &(e << 1u32), roundings);
    }
    let (a, b) = (&x.real, &x.imaginary);
    let (real, o_re) = add_helper(
        Cow::Owned(a.square()),
        Cow::Owned(b.square()),
        true,
        roundings.0,
    );
    let (mut imaginary, o_im) = mul_helper(Cow::Borrowed(a), Cow::Borrowed(b), roundings.1);
    imaginary <<= 1u32;
    if real.is_nan() && imaginary.is_nan() && abs_is_infinite(a, b) {
        let (real, imaginary) = recover_infinite_product((a, b), (a, b));
        return (ComplexBigExponentFloat { real, imaginary }, Equal, Equal);
    }
    (ComplexBigExponentFloat { real, imaginary }, o_re, o_im)
}

impl ComplexBigExponentFloat {
    /// Squares a [`ComplexBigExponentFloat`], rounding each part of the result: the real part to
    /// `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. The
    /// [`ComplexBigExponentFloat`] is taken by value. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the rounded square are less than, equal
    /// to, or greater than those of the exact square. Whenever a part of the result is NaN, its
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
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::square_prec`] instead. If you want the exact square, consider
    /// using
    /// [`ComplexBigExponentFloat::square`](malachite_base::num::arithmetic::traits::Square::square)
    /// instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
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
        square_helper(&self, (Some((prec_re, rm_re)), Some((prec_im, rm_im))))
    }

    /// Squares a [`ComplexBigExponentFloat`], rounding each part of the result: the real part to
    /// `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. The
    /// [`ComplexBigExponentFloat`] is taken by reference. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the rounded square are less than, equal
    /// to, or greater than those of the exact square. Whenever a part of the result is NaN, its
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
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::square_prec`] instead. If you want the exact square, consider
    /// using
    /// [`ComplexBigExponentFloat::square`](malachite_base::num::arithmetic::traits::Square::square)
    /// instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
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
        square_helper(self, (Some((prec_re, rm_re)), Some((prec_im, rm_im))))
    }

    /// Squares a [`ComplexBigExponentFloat`] in place, rounding each part of the result: the real
    /// part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`.
    /// Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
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
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::square_prec`] instead. If you want the exact square, consider
    /// using
    /// [`ComplexBigExponentFloat::square`](malachite_base::num::arithmetic::traits::Square::square)
    /// instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(
    ///     x.square_prec_round_assign(5, 10, Floor, Ceiling),
    ///     (Less, Greater)
    /// );
    /// assert_eq!(x.to_string(), "-7.50-1.8105i");
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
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
        let (result, o_re, o_im) =
            square_helper(self, (Some((prec_re, rm_re)), Some((prec_im, rm_im))));
        *self = result;
        (o_re, o_im)
    }

    /// Squares a [`ComplexBigExponentFloat`], rounding each part of the result to the nearest value
    /// of the specified precision: `prec_re` for the real part and `prec_im` for the imaginary
    /// part. The [`ComplexBigExponentFloat`] is taken by value. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded square are less
    /// than, equal to, or greater than those of the exact square. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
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
    /// If you want to use other rounding modes, consider using
    /// [`ComplexBigExponentFloat::square_prec_round`] instead. If you want the exact square,
    /// consider using
    /// [`ComplexBigExponentFloat::square`](malachite_base::num::arithmetic::traits::Square::square)
    /// instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().square_prec(5, 10);
    /// assert_eq!(z.to_string(), "-7.25-1.81i");
    /// assert_eq!((o_re, o_im), (Greater, Less));
    ///
    /// let (z, o_re, o_im) = x.square_prec(20, 5);
    /// assert_eq!(z.to_string(), "-7.2779465-1.81i");
    /// assert_eq!((o_re, o_im), (Less, Less));
    /// ```
    #[inline]
    pub fn square_prec(self, prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        square_helper(&self, (Some((prec_re, Nearest)), Some((prec_im, Nearest))))
    }

    /// Squares a [`ComplexBigExponentFloat`], rounding each part of the result to the nearest value
    /// of the specified precision: `prec_re` for the real part and `prec_im` for the imaginary
    /// part. The [`ComplexBigExponentFloat`] is taken by reference. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded square are less
    /// than, equal to, or greater than those of the exact square. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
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
    /// If you want to use other rounding modes, consider using
    /// [`ComplexBigExponentFloat::square_prec_round`] instead. If you want the exact square,
    /// consider using
    /// [`ComplexBigExponentFloat::square`](malachite_base::num::arithmetic::traits::Square::square)
    /// instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.square_prec_ref(5, 10);
    /// assert_eq!(z.to_string(), "-7.25-1.81i");
    /// assert_eq!((o_re, o_im), (Greater, Less));
    ///
    /// let (z, o_re, o_im) = x.square_prec_ref(20, 5);
    /// assert_eq!(z.to_string(), "-7.2779465-1.81i");
    /// assert_eq!((o_re, o_im), (Less, Less));
    /// ```
    #[inline]
    pub fn square_prec_ref(&self, prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        square_helper(self, (Some((prec_re, Nearest)), Some((prec_im, Nearest))))
    }

    /// Squares a [`ComplexBigExponentFloat`] in place, rounding each part of the result to the
    /// nearest value of the specified precision: `prec_re` for the real part and `prec_im` for the
    /// imaginary part. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded square are less than, equal to, or greater than those of the
    /// exact square. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// If you want to use other rounding modes, consider using
    /// [`ComplexBigExponentFloat::square_prec_round`] instead. If you want the exact square,
    /// consider using
    /// [`ComplexBigExponentFloat::square`](malachite_base::num::arithmetic::traits::Square::square)
    /// instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(x.square_prec_assign(5, 10), (Greater, Less));
    /// assert_eq!(x.to_string(), "-7.25-1.81i");
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(x.square_prec_assign(20, 5), (Less, Less));
    /// assert_eq!(x.to_string(), "-7.2779465-1.81i");
    /// ```
    pub fn square_prec_assign(&mut self, prec_re: u64, prec_im: u64) -> (Ordering, Ordering) {
        let (result, o_re, o_im) =
            square_helper(self, (Some((prec_re, Nearest)), Some((prec_im, Nearest))));
        *self = result;
        (o_re, o_im)
    }
}

impl Square for ComplexBigExponentFloat {
    type Output = Self;

    /// Squares a [`ComplexBigExponentFloat`], taking it by value. The square is exact.
    ///
    /// $$
    /// f(x) = x^2.
    /// $$
    ///
    /// If the input is $a+bi$, the real part of the square is $a^2-b^2$ and the imaginary part is
    /// $2ab$. Infinities are handled as in Annex G of the C99 standard: a value with an infinite
    /// part is an infinity, even if its other part is NaN, and its square always has an infinite
    /// part.
    ///
    /// The significand of a part of the square can span the gap between the exponents of the two
    /// products that it is made of, so parts whose exponents are far apart may give a large square.
    /// To bound its size, use [`ComplexBigExponentFloat::square_prec_round`] or
    /// [`ComplexBigExponentFloat::square_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, plus the largest difference between the exponents
    /// of $a^2$ and $b^2$.
    ///
    /// # Panics
    /// Panics if the exponents of $a^2$ and $b^2$ differ by $2^{64}$ or more, unless one of the
    /// products is zero, infinite, or NaN.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::Square;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// assert_eq!(
    ///     ComplexBigExponentFloat::from_str("1.5-2.0i")
    ///         .unwrap()
    ///         .square()
    ///         .to_string(),
    ///     "-1.8-6.0i"
    /// );
    /// assert_eq!(
    ///     ComplexBigExponentFloat::from_str("Infinity+NaN*i")
    ///         .unwrap()
    ///         .square()
    ///         .to_string(),
    ///     "Infinity+NaN*i"
    /// );
    /// ```
    #[inline]
    fn square(self) -> Self {
        square_helper(&self, (None, None)).0
    }
}

impl Square for &ComplexBigExponentFloat {
    type Output = ComplexBigExponentFloat;

    /// Squares a [`ComplexBigExponentFloat`], taking it by reference. The square is exact.
    ///
    /// $$
    /// f(x) = x^2.
    /// $$
    ///
    /// If the input is $a+bi$, the real part of the square is $a^2-b^2$ and the imaginary part is
    /// $2ab$. Infinities are handled as in Annex G of the C99 standard: a value with an infinite
    /// part is an infinity, even if its other part is NaN, and its square always has an infinite
    /// part.
    ///
    /// The significand of a part of the square can span the gap between the exponents of the two
    /// products that it is made of, so parts whose exponents are far apart may give a large square.
    /// To bound its size, use [`ComplexBigExponentFloat::square_prec_round`] or
    /// [`ComplexBigExponentFloat::square_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, plus the largest difference between the exponents
    /// of $a^2$ and $b^2$.
    ///
    /// # Panics
    /// Panics if the exponents of $a^2$ and $b^2$ differ by $2^{64}$ or more, unless one of the
    /// products is zero, infinite, or NaN.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::Square;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// assert_eq!(
    ///     (&ComplexBigExponentFloat::from_str("1.5-2.0i").unwrap())
    ///         .square()
    ///         .to_string(),
    ///     "-1.8-6.0i"
    /// );
    /// assert_eq!(
    ///     (&ComplexBigExponentFloat::from_str("Infinity+NaN*i").unwrap())
    ///         .square()
    ///         .to_string(),
    ///     "Infinity+NaN*i"
    /// );
    /// ```
    #[inline]
    fn square(self) -> ComplexBigExponentFloat {
        square_helper(self, (None, None)).0
    }
}

impl SquareAssign for ComplexBigExponentFloat {
    /// Squares a [`ComplexBigExponentFloat`] in place. The square is exact.
    ///
    /// $$
    /// x \gets x^2.
    /// $$
    ///
    /// If the input is $a+bi$, the real part of the square is $a^2-b^2$ and the imaginary part is
    /// $2ab$. Infinities are handled as in Annex G of the C99 standard: a value with an infinite
    /// part is an infinity, even if its other part is NaN, and its square always has an infinite
    /// part.
    ///
    /// The significand of a part of the square can span the gap between the exponents of the two
    /// products that it is made of, so parts whose exponents are far apart may give a large square.
    /// To bound its size, use [`ComplexBigExponentFloat::square_prec_round`] or
    /// [`ComplexBigExponentFloat::square_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, plus the largest difference between the exponents
    /// of $a^2$ and $b^2$.
    ///
    /// # Panics
    /// Panics if the exponents of $a^2$ and $b^2$ differ by $2^{64}$ or more, unless one of the
    /// products is zero, infinite, or NaN.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::SquareAssign;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("1.5-2.0i").unwrap();
    /// x.square_assign();
    /// assert_eq!(x.to_string(), "-1.8-6.0i");
    /// ```
    #[inline]
    fn square_assign(&mut self) {
        *self = (&*self).square();
    }
}
