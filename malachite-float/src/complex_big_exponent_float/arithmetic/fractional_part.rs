// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::ComplexBigExponentFloat;
use core::cmp::Ordering;
use malachite_base::rounding_modes::RoundingMode;

impl ComplexBigExponentFloat {
    /// Returns the fractional parts of the real and imaginary parts of a
    /// [`ComplexBigExponentFloat`], rounding each: the first to `prec_re` bits with `rm_re`, and
    /// the second to `prec_im` bits with `rm_im`. The [`ComplexBigExponentFloat`] is taken by
    /// value. Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts
    /// of the result are less than, equal to, or greater than those of the exact result. Whenever a
    /// part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(a+bi) = (a-\operatorname{trunc}(a))+(b-\operatorname{trunc}(b))i
    /// +\varepsilon_r+\varepsilon_i i.
    /// $$
    ///
    /// Each part of the result has the same sign as that part of the input. For each part,
    /// integers, infinities, and NaNs are handled as in
    /// [`BigExponentFloat::fractional_part_prec_round`](
    /// crate::BigExponentFloat::fractional_part_prec_round).
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`.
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
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("3.25-3.375i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().fractional_part_prec_round(10, 1, Floor, Floor);
    /// assert_eq!(z.to_string(), "0.25-0.50i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = x.fractional_part_prec_round(1, 2, Nearest, Ceiling);
    /// assert_eq!(z.to_string(), "0.25-0.38i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Equal);
    /// ```
    pub fn fractional_part_prec_round(
        self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let (real, o_re) = self.real.fractional_part_prec_round(prec_re, rm_re);
        let (imaginary, o_im) = self.imaginary.fractional_part_prec_round(prec_im, rm_im);
        (Self { real, imaginary }, o_re, o_im)
    }

    /// Returns the fractional parts of the real and imaginary parts of a
    /// [`ComplexBigExponentFloat`], rounding each: the first to `prec_re` bits with `rm_re`, and
    /// the second to `prec_im` bits with `rm_im`. The [`ComplexBigExponentFloat`] is taken by
    /// reference. Two [`Ordering`]s are also returned, indicating whether the real and imaginary
    /// parts of the result are less than, equal to, or greater than those of the exact result.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(a+bi) = (a-\operatorname{trunc}(a))+(b-\operatorname{trunc}(b))i
    /// +\varepsilon_r+\varepsilon_i i.
    /// $$
    ///
    /// Each part of the result has the same sign as that part of the input. For each part,
    /// integers, infinities, and NaNs are handled as in
    /// [`BigExponentFloat::fractional_part_prec_round`](
    /// crate::BigExponentFloat::fractional_part_prec_round).
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`.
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
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("3.25-3.375i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.fractional_part_prec_round_ref(10, 1, Floor, Floor);
    /// assert_eq!(z.to_string(), "0.25-0.50i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = x.fractional_part_prec_round_ref(1, 2, Nearest, Ceiling);
    /// assert_eq!(z.to_string(), "0.25-0.38i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Equal);
    /// ```
    pub fn fractional_part_prec_round_ref(
        &self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let (real, o_re) = self.real.fractional_part_prec_round_ref(prec_re, rm_re);
        let (imaginary, o_im) = self
            .imaginary
            .fractional_part_prec_round_ref(prec_im, rm_im);
        (Self { real, imaginary }, o_re, o_im)
    }

    /// Returns the fractional parts of the real and imaginary parts of a
    /// [`ComplexBigExponentFloat`], rounding the first to the nearest value with `prec_re` bits,
    /// and the second to the nearest value with `prec_im` bits. The [`ComplexBigExponentFloat`] is
    /// taken by value. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the result are less than, equal to, or greater than those of the exact
    /// result. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(a+bi) = (a-\operatorname{trunc}(a))+(b-\operatorname{trunc}(b))i
    /// +\varepsilon_r+\varepsilon_i i.
    /// $$
    ///
    /// Each part of the result has the same sign as that part of the input. For each part,
    /// integers, infinities, and NaNs are handled as in
    /// [`BigExponentFloat::fractional_part_prec`](crate::BigExponentFloat::fractional_part_prec).
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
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
    /// let x = ComplexBigExponentFloat::from_str("3.25-3.375i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().fractional_part_prec(10, 1);
    /// assert_eq!(z.to_string(), "0.25-0.50i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = x.fractional_part_prec(1, 10);
    /// assert_eq!(z.to_string(), "0.25-0.38i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Equal);
    /// ```
    pub fn fractional_part_prec(self, prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        let (real, o_re) = self.real.fractional_part_prec(prec_re);
        let (imaginary, o_im) = self.imaginary.fractional_part_prec(prec_im);
        (Self { real, imaginary }, o_re, o_im)
    }

    /// Returns the fractional parts of the real and imaginary parts of a
    /// [`ComplexBigExponentFloat`], rounding the first to the nearest value with `prec_re` bits,
    /// and the second to the nearest value with `prec_im` bits. The [`ComplexBigExponentFloat`] is
    /// taken by reference. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the result are less than, equal to, or greater than those of the exact
    /// result. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(a+bi) = (a-\operatorname{trunc}(a))+(b-\operatorname{trunc}(b))i
    /// +\varepsilon_r+\varepsilon_i i.
    /// $$
    ///
    /// Each part of the result has the same sign as that part of the input. For each part,
    /// integers, infinities, and NaNs are handled as in
    /// [`BigExponentFloat::fractional_part_prec`](crate::BigExponentFloat::fractional_part_prec).
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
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
    /// let x = ComplexBigExponentFloat::from_str("3.25-3.375i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.fractional_part_prec_ref(10, 1);
    /// assert_eq!(z.to_string(), "0.25-0.50i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = x.fractional_part_prec_ref(1, 10);
    /// assert_eq!(z.to_string(), "0.25-0.38i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Equal);
    /// ```
    pub fn fractional_part_prec_ref(
        &self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        let (real, o_re) = self.real.fractional_part_prec_ref(prec_re);
        let (imaginary, o_im) = self.imaginary.fractional_part_prec_ref(prec_im);
        (Self { real, imaginary }, o_re, o_im)
    }

    /// Returns the fractional parts of the real and imaginary parts of a
    /// [`ComplexBigExponentFloat`]. The result is exact. The [`ComplexBigExponentFloat`] is taken
    /// by value.
    ///
    /// $$
    /// f(a+bi) = (a-\operatorname{trunc}(a))+(b-\operatorname{trunc}(b))i.
    /// $$
    ///
    /// Each part of the result has the same sign as that part of the input. For each part,
    /// integers, infinities, and NaNs are handled as in
    /// [`BigExponentFloat::fractional_part`](crate::BigExponentFloat::fractional_part).
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// let x = ComplexBigExponentFloat::from_str("3.25-3.375i").unwrap();
    ///
    /// assert_eq!(x.fractional_part().to_string(), "0.25-0.38i");
    /// ```
    pub fn fractional_part(self) -> Self {
        Self {
            real: self.real.fractional_part(),
            imaginary: self.imaginary.fractional_part(),
        }
    }

    /// Returns the fractional parts of the real and imaginary parts of a
    /// [`ComplexBigExponentFloat`]. The result is exact. The [`ComplexBigExponentFloat`] is taken
    /// by reference.
    ///
    /// $$
    /// f(a+bi) = (a-\operatorname{trunc}(a))+(b-\operatorname{trunc}(b))i.
    /// $$
    ///
    /// Each part of the result has the same sign as that part of the input. For each part,
    /// integers, infinities, and NaNs are handled as in
    /// [`BigExponentFloat::fractional_part`](crate::BigExponentFloat::fractional_part).
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// let x = ComplexBigExponentFloat::from_str("3.25-3.375i").unwrap();
    ///
    /// assert_eq!(x.fractional_part_ref().to_string(), "0.25-0.38i");
    /// ```
    pub fn fractional_part_ref(&self) -> Self {
        Self {
            real: self.real.fractional_part_ref(),
            imaginary: self.imaginary.fractional_part_ref(),
        }
    }

    /// Splits a [`ComplexBigExponentFloat`] into a Gaussian integer and a remainder, by truncating
    /// each part toward zero. The parts of the integer are rounded to `iprec_re` and `iprec_im`
    /// bits, and those of the remainder to `fprec_re` and `fprec_im` bits; `rm_re` is used for both
    /// real parts, and `rm_im` for both imaginary parts. The [`ComplexBigExponentFloat`] is taken
    /// by value. Each result comes with two [`Ordering`]s, indicating whether its real and
    /// imaginary parts are less than, equal to, or greater than those of the exact result. Whenever
    /// a part of a result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// For each part, integers, infinities, and NaNs are handled as in
    /// [`BigExponentFloat::integer_and_fractional_parts_prec_round`](
    /// crate::BigExponentFloat::integer_and_fractional_parts_prec_round).
    /// If a part is infinite, so is that part of the first result, and that part of the second
    /// result is zero.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `iprec_re`,
    /// `iprec_im`, `fprec_re`, `fprec_im`, and the numbers of significant bits of the parts of
    /// `self`.
    ///
    /// # Panics
    /// Panics if any of the precisions is zero, or if a rounding mode is `Exact` but a part that it
    /// applies to cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("-3.25+10.375i").unwrap();
    ///
    /// let ((i, io_re, io_im), (f, fo_re, fo_im)) = x
    ///     .clone()
    ///     .integer_and_fractional_parts_prec_round(10, 10, 10, 10, Nearest, Nearest);
    /// assert_eq!(i.to_string(), "-3.0+10.0i");
    /// assert_eq!((io_re, io_im), (Equal, Equal));
    /// assert_eq!(f.to_string(), "-0.25+0.38i");
    /// assert_eq!((fo_re, fo_im), (Equal, Equal));
    ///
    /// let ((i, io_re, io_im), (f, fo_re, fo_im)) =
    ///     x.integer_and_fractional_parts_prec_round(10, 2, 10, 1, Floor, Ceiling);
    /// assert_eq!(i.to_string(), "-3.0+12.0i");
    /// assert_eq!((io_re, io_im), (Equal, Greater));
    /// assert_eq!(f.to_string(), "-0.25+0.50i");
    /// assert_eq!((fo_re, fo_im), (Equal, Greater));
    /// ```
    pub fn integer_and_fractional_parts_prec_round(
        self,
        iprec_re: u64,
        iprec_im: u64,
        fprec_re: u64,
        fprec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> ((Self, Ordering, Ordering), (Self, Ordering, Ordering)) {
        let ((i_real, io_re), (f_real, fo_re)) = self
            .real
            .integer_and_fractional_parts_prec_round(iprec_re, fprec_re, rm_re);
        let ((i_imaginary, io_im), (f_imaginary, fo_im)) = self
            .imaginary
            .integer_and_fractional_parts_prec_round(iprec_im, fprec_im, rm_im);
        (
            (
                Self {
                    real: i_real,
                    imaginary: i_imaginary,
                },
                io_re,
                io_im,
            ),
            (
                Self {
                    real: f_real,
                    imaginary: f_imaginary,
                },
                fo_re,
                fo_im,
            ),
        )
    }

    /// Splits a [`ComplexBigExponentFloat`] into a Gaussian integer and a remainder, by truncating
    /// each part toward zero. The parts of the integer are rounded to `iprec_re` and `iprec_im`
    /// bits, and those of the remainder to `fprec_re` and `fprec_im` bits; `rm_re` is used for both
    /// real parts, and `rm_im` for both imaginary parts. The [`ComplexBigExponentFloat`] is taken
    /// by reference. Each result comes with two [`Ordering`]s, indicating whether its real and
    /// imaginary parts are less than, equal to, or greater than those of the exact result. Whenever
    /// a part of a result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// For each part, integers, infinities, and NaNs are handled as in
    /// [`BigExponentFloat::integer_and_fractional_parts_prec_round`](
    /// crate::BigExponentFloat::integer_and_fractional_parts_prec_round).
    /// If a part is infinite, so is that part of the first result, and that part of the second
    /// result is zero.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `iprec_re`,
    /// `iprec_im`, `fprec_re`, `fprec_im`, and the numbers of significant bits of the parts of
    /// `self`.
    ///
    /// # Panics
    /// Panics if any of the precisions is zero, or if a rounding mode is `Exact` but a part that it
    /// applies to cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("-3.25+10.375i").unwrap();
    ///
    /// let ((i, io_re, io_im), (f, fo_re, fo_im)) =
    ///     x.integer_and_fractional_parts_prec_round_ref(10, 10, 10, 10, Nearest, Nearest);
    /// assert_eq!(i.to_string(), "-3.0+10.0i");
    /// assert_eq!((io_re, io_im), (Equal, Equal));
    /// assert_eq!(f.to_string(), "-0.25+0.38i");
    /// assert_eq!((fo_re, fo_im), (Equal, Equal));
    ///
    /// let ((i, io_re, io_im), (f, fo_re, fo_im)) =
    ///     x.integer_and_fractional_parts_prec_round_ref(10, 2, 10, 1, Floor, Ceiling);
    /// assert_eq!(i.to_string(), "-3.0+12.0i");
    /// assert_eq!((io_re, io_im), (Equal, Greater));
    /// assert_eq!(f.to_string(), "-0.25+0.50i");
    /// assert_eq!((fo_re, fo_im), (Equal, Greater));
    /// ```
    pub fn integer_and_fractional_parts_prec_round_ref(
        &self,
        iprec_re: u64,
        iprec_im: u64,
        fprec_re: u64,
        fprec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> ((Self, Ordering, Ordering), (Self, Ordering, Ordering)) {
        let ((i_real, io_re), (f_real, fo_re)) = self
            .real
            .integer_and_fractional_parts_prec_round_ref(iprec_re, fprec_re, rm_re);
        let ((i_imaginary, io_im), (f_imaginary, fo_im)) = self
            .imaginary
            .integer_and_fractional_parts_prec_round_ref(iprec_im, fprec_im, rm_im);
        (
            (
                Self {
                    real: i_real,
                    imaginary: i_imaginary,
                },
                io_re,
                io_im,
            ),
            (
                Self {
                    real: f_real,
                    imaginary: f_imaginary,
                },
                fo_re,
                fo_im,
            ),
        )
    }

    /// Splits a [`ComplexBigExponentFloat`] into a Gaussian integer and a remainder, by truncating
    /// each part toward zero. The parts of the integer are rounded to the nearest values with
    /// `iprec_re` and `iprec_im` bits, and those of the remainder to the nearest values with
    /// `fprec_re` and `fprec_im` bits. The [`ComplexBigExponentFloat`] is taken by value. Each
    /// result comes with two [`Ordering`]s, indicating whether its real and imaginary parts are
    /// less than, equal to, or greater than those of the exact result. Whenever a part of a result
    /// is NaN, its [`Ordering`] is `Equal`.
    ///
    /// For each part, integers, infinities, and NaNs are handled as in
    /// [`BigExponentFloat::integer_and_fractional_parts_prec`](
    /// crate::BigExponentFloat::integer_and_fractional_parts_prec).
    /// If a part is infinite, so is that part of the first result, and that part of the second
    /// result is zero.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `iprec_re`,
    /// `iprec_im`, `fprec_re`, `fprec_im`, and the numbers of significant bits of the parts of
    /// `self`.
    ///
    /// # Panics
    /// Panics if any of the precisions is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("-3.25+10.375i").unwrap();
    ///
    /// let ((i, io_re, io_im), (f, fo_re, fo_im)) =
    ///     x.clone().integer_and_fractional_parts_prec(10, 10, 10, 10);
    /// assert_eq!(i.to_string(), "-3.0+10.0i");
    /// assert_eq!((io_re, io_im), (Equal, Equal));
    /// assert_eq!(f.to_string(), "-0.25+0.38i");
    /// assert_eq!((fo_re, fo_im), (Equal, Equal));
    ///
    /// let ((i, io_re, io_im), (f, fo_re, fo_im)) =
    ///     x.integer_and_fractional_parts_prec(1, 2, 10, 1);
    /// assert_eq!(i.to_string(), "-4.0+8.0i");
    /// assert_eq!((io_re, io_im), (Less, Less));
    /// assert_eq!(f.to_string(), "-0.25+0.50i");
    /// assert_eq!((fo_re, fo_im), (Equal, Greater));
    /// ```
    pub fn integer_and_fractional_parts_prec(
        self,
        iprec_re: u64,
        iprec_im: u64,
        fprec_re: u64,
        fprec_im: u64,
    ) -> ((Self, Ordering, Ordering), (Self, Ordering, Ordering)) {
        let ((i_real, io_re), (f_real, fo_re)) = self
            .real
            .integer_and_fractional_parts_prec(iprec_re, fprec_re);
        let ((i_imaginary, io_im), (f_imaginary, fo_im)) = self
            .imaginary
            .integer_and_fractional_parts_prec(iprec_im, fprec_im);
        (
            (
                Self {
                    real: i_real,
                    imaginary: i_imaginary,
                },
                io_re,
                io_im,
            ),
            (
                Self {
                    real: f_real,
                    imaginary: f_imaginary,
                },
                fo_re,
                fo_im,
            ),
        )
    }

    /// Splits a [`ComplexBigExponentFloat`] into a Gaussian integer and a remainder, by truncating
    /// each part toward zero. The parts of the integer are rounded to the nearest values with
    /// `iprec_re` and `iprec_im` bits, and those of the remainder to the nearest values with
    /// `fprec_re` and `fprec_im` bits. The [`ComplexBigExponentFloat`] is taken by reference. Each
    /// result comes with two [`Ordering`]s, indicating whether its real and imaginary parts are
    /// less than, equal to, or greater than those of the exact result. Whenever a part of a result
    /// is NaN, its [`Ordering`] is `Equal`.
    ///
    /// For each part, integers, infinities, and NaNs are handled as in
    /// [`BigExponentFloat::integer_and_fractional_parts_prec`](
    /// crate::BigExponentFloat::integer_and_fractional_parts_prec).
    /// If a part is infinite, so is that part of the first result, and that part of the second
    /// result is zero.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `iprec_re`,
    /// `iprec_im`, `fprec_re`, `fprec_im`, and the numbers of significant bits of the parts of
    /// `self`.
    ///
    /// # Panics
    /// Panics if any of the precisions is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("-3.25+10.375i").unwrap();
    ///
    /// let ((i, io_re, io_im), (f, fo_re, fo_im)) =
    ///     x.integer_and_fractional_parts_prec_ref(10, 10, 10, 10);
    /// assert_eq!(i.to_string(), "-3.0+10.0i");
    /// assert_eq!((io_re, io_im), (Equal, Equal));
    /// assert_eq!(f.to_string(), "-0.25+0.38i");
    /// assert_eq!((fo_re, fo_im), (Equal, Equal));
    ///
    /// let ((i, io_re, io_im), (f, fo_re, fo_im)) =
    ///     x.integer_and_fractional_parts_prec_ref(1, 2, 10, 1);
    /// assert_eq!(i.to_string(), "-4.0+8.0i");
    /// assert_eq!((io_re, io_im), (Less, Less));
    /// assert_eq!(f.to_string(), "-0.25+0.50i");
    /// assert_eq!((fo_re, fo_im), (Equal, Greater));
    /// ```
    pub fn integer_and_fractional_parts_prec_ref(
        &self,
        iprec_re: u64,
        iprec_im: u64,
        fprec_re: u64,
        fprec_im: u64,
    ) -> ((Self, Ordering, Ordering), (Self, Ordering, Ordering)) {
        let ((i_real, io_re), (f_real, fo_re)) = self
            .real
            .integer_and_fractional_parts_prec_ref(iprec_re, fprec_re);
        let ((i_imaginary, io_im), (f_imaginary, fo_im)) = self
            .imaginary
            .integer_and_fractional_parts_prec_ref(iprec_im, fprec_im);
        (
            (
                Self {
                    real: i_real,
                    imaginary: i_imaginary,
                },
                io_re,
                io_im,
            ),
            (
                Self {
                    real: f_real,
                    imaginary: f_imaginary,
                },
                fo_re,
                fo_im,
            ),
        )
    }

    /// Splits a [`ComplexBigExponentFloat`] into a Gaussian integer and a remainder, by truncating
    /// each part toward zero. Both results are exact. The [`ComplexBigExponentFloat`] is taken by
    /// value.
    ///
    /// For each part, integers, infinities, and NaNs are handled as in
    /// [`BigExponentFloat::integer_and_fractional_parts`](
    /// crate::BigExponentFloat::integer_and_fractional_parts).
    /// If a part is infinite, so is that part of the first result, and that part of the second
    /// result is zero.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// let x = ComplexBigExponentFloat::from_str("-3.25+10.375i").unwrap();
    ///
    /// let (i, f) = x.integer_and_fractional_parts();
    /// assert_eq!(i.to_string(), "-3.0+10.0i");
    /// assert_eq!(f.to_string(), "-0.25+0.38i");
    /// ```
    pub fn integer_and_fractional_parts(self) -> (Self, Self) {
        let (i_real, f_real) = self.real.integer_and_fractional_parts();
        let (i_imaginary, f_imaginary) = self.imaginary.integer_and_fractional_parts();
        (
            Self {
                real: i_real,
                imaginary: i_imaginary,
            },
            Self {
                real: f_real,
                imaginary: f_imaginary,
            },
        )
    }

    /// Splits a [`ComplexBigExponentFloat`] into a Gaussian integer and a remainder, by truncating
    /// each part toward zero. Both results are exact. The [`ComplexBigExponentFloat`] is taken by
    /// reference.
    ///
    /// For each part, integers, infinities, and NaNs are handled as in
    /// [`BigExponentFloat::integer_and_fractional_parts`](
    /// crate::BigExponentFloat::integer_and_fractional_parts).
    /// If a part is infinite, so is that part of the first result, and that part of the second
    /// result is zero.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// let x = ComplexBigExponentFloat::from_str("-3.25+10.375i").unwrap();
    ///
    /// let (i, f) = x.integer_and_fractional_parts_ref();
    /// assert_eq!(i.to_string(), "-3.0+10.0i");
    /// assert_eq!(f.to_string(), "-0.25+0.38i");
    /// ```
    pub fn integer_and_fractional_parts_ref(&self) -> (Self, Self) {
        let (i_real, f_real) = self.real.integer_and_fractional_parts_ref();
        let (i_imaginary, f_imaginary) = self.imaginary.integer_and_fractional_parts_ref();
        (
            Self {
                real: i_real,
                imaginary: i_imaginary,
            },
            Self {
                real: f_real,
                imaginary: f_imaginary,
            },
        )
    }
}
