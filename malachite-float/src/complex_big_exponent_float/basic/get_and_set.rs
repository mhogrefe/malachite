// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use core::cmp::Ordering;
use malachite_base::rounding_modes::RoundingMode;

impl ComplexBigExponentFloat {
    /// Rounds the parts of a [`ComplexBigExponentFloat`] to the specified precisions, with the
    /// specified rounding modes, in place. Two [`Ordering`]s are returned, indicating whether the
    /// rounded real and imaginary parts are less than, equal to, or greater than the original ones.
    /// Whenever a part is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// A part with at most the specified number of significant bits is unchanged, as is one that is
    /// NaN, infinite, or zero. Rounding never overflows or underflows.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::round_to_prec_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n + m)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is the
    /// maximum of the numbers of significant bits of the parts of the input.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let mut z = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = z.round_to_prec_round_assign(5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.328-2.7182808i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut z = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = z.round_to_prec_round_assign(20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.33333349-2.75i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    pub fn round_to_prec_round_assign(
        &mut self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        (
            self.real.round_to_prec_round_assign(prec_re, rm_re),
            self.imaginary.round_to_prec_round_assign(prec_im, rm_im),
        )
    }

    /// Rounds the parts of a [`ComplexBigExponentFloat`] to the specified precisions, with the
    /// specified rounding modes. The [`ComplexBigExponentFloat`] is taken by value. Two
    /// [`Ordering`]s are also returned, indicating whether the rounded real and imaginary parts are
    /// less than, equal to, or greater than the original ones. Whenever a part is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// A part with at most the specified number of significant bits is unchanged, as is one that is
    /// NaN, infinite, or zero. Rounding never overflows or underflows.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::round_to_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n + m)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is the
    /// maximum of the numbers of significant bits of the parts of the input.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part cannot be represented exactly with the given precision.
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
    /// let (z, o_re, o_im) = x.clone().round_to_prec_round(5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.328-2.7182808i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.round_to_prec_round(20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.33333349-2.75i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn round_to_prec_round(
        self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let (real, o_re) = self.real.round_to_prec_round(prec_re, rm_re);
        let (imaginary, o_im) = self.imaginary.round_to_prec_round(prec_im, rm_im);
        (Self { real, imaginary }, o_re, o_im)
    }

    /// Rounds the parts of a [`ComplexBigExponentFloat`] to the specified precisions, with the
    /// specified rounding modes. The [`ComplexBigExponentFloat`] is taken by reference. Two
    /// [`Ordering`]s are also returned, indicating whether the rounded real and imaginary parts are
    /// less than, equal to, or greater than the original ones. Whenever a part is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// A part with at most the specified number of significant bits is unchanged, as is one that is
    /// NaN, infinite, or zero. Rounding never overflows or underflows.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::round_to_prec_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n + m)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is the
    /// maximum of the numbers of significant bits of the parts of the input.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part cannot be represented exactly with the given precision.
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
    /// let (z, o_re, o_im) = x.round_to_prec_round_ref(5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.328-2.7182808i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.round_to_prec_round_ref(20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.33333349-2.75i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn round_to_prec_round_ref(
        &self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let (real, o_re) = self.real.round_to_prec_round_ref(prec_re, rm_re);
        let (imaginary, o_im) = self.imaginary.round_to_prec_round_ref(prec_im, rm_im);
        (Self { real, imaginary }, o_re, o_im)
    }

    /// Rounds the parts of a [`ComplexBigExponentFloat`] to the specified precisions, to the
    /// nearest values, in place. Two [`Ordering`]s are returned, indicating whether the rounded
    /// real and imaginary parts are less than, equal to, or greater than the original ones.
    /// Whenever a part is NaN, its [`Ordering`] is `Equal`.
    ///
    /// A part with at most the specified number of significant bits is unchanged, as is one that is
    /// NaN, infinite, or zero. Rounding never overflows or underflows.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::round_to_prec_round_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n + m)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is the
    /// maximum of the numbers of significant bits of the parts of the input.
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
    /// let mut z = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = z.round_to_prec_assign(5, 20);
    /// assert_eq!(z.to_string(), "0.328-2.7182808i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut z = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = z.round_to_prec_assign(20, 5);
    /// assert_eq!(z.to_string(), "0.33333349-2.75i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn round_to_prec_assign(&mut self, prec_re: u64, prec_im: u64) -> (Ordering, Ordering) {
        (
            self.real.round_to_prec_assign(prec_re),
            self.imaginary.round_to_prec_assign(prec_im),
        )
    }

    /// Rounds the parts of a [`ComplexBigExponentFloat`] to the specified precisions, to the
    /// nearest values. The [`ComplexBigExponentFloat`] is taken by value. Two [`Ordering`]s are
    /// also returned, indicating whether the rounded real and imaginary parts are less than, equal
    /// to, or greater than the original ones. Whenever a part is NaN, its [`Ordering`] is `Equal`.
    ///
    /// A part with at most the specified number of significant bits is unchanged, as is one that is
    /// NaN, infinite, or zero. Rounding never overflows or underflows.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::round_to_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n + m)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is the
    /// maximum of the numbers of significant bits of the parts of the input.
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
    /// let (z, o_re, o_im) = x.clone().round_to_prec(5, 20);
    /// assert_eq!(z.to_string(), "0.328-2.7182808i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.round_to_prec(20, 5);
    /// assert_eq!(z.to_string(), "0.33333349-2.75i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn round_to_prec(self, prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        let (real, o_re) = self.real.round_to_prec(prec_re);
        let (imaginary, o_im) = self.imaginary.round_to_prec(prec_im);
        (Self { real, imaginary }, o_re, o_im)
    }

    /// Rounds the parts of a [`ComplexBigExponentFloat`] to the specified precisions, to the
    /// nearest values. The [`ComplexBigExponentFloat`] is taken by reference. Two [`Ordering`]s are
    /// also returned, indicating whether the rounded real and imaginary parts are less than, equal
    /// to, or greater than the original ones. Whenever a part is NaN, its [`Ordering`] is `Equal`.
    ///
    /// A part with at most the specified number of significant bits is unchanged, as is one that is
    /// NaN, infinite, or zero. Rounding never overflows or underflows.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::round_to_prec_round_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n + m)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is the
    /// maximum of the numbers of significant bits of the parts of the input.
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
    /// let (z, o_re, o_im) = x.round_to_prec_ref(5, 20);
    /// assert_eq!(z.to_string(), "0.328-2.7182808i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.round_to_prec_ref(20, 5);
    /// assert_eq!(z.to_string(), "0.33333349-2.75i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn round_to_prec_ref(&self, prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        let (real, o_re) = self.real.round_to_prec_ref(prec_re);
        let (imaginary, o_im) = self.imaginary.round_to_prec_ref(prec_im);
        (Self { real, imaginary }, o_re, o_im)
    }
}
