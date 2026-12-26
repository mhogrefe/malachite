// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::ComplexFloat;
use core::cmp::Ordering;
use malachite_base::rounding_modes::RoundingMode;

impl ComplexFloat {
    /// Returns the fractional parts of the real and imaginary parts of a [`ComplexFloat`], rounding
    /// each: the first to `prec_re` bits with `rm_re`, and the second to `prec_im` bits with
    /// `rm_im`. The [`ComplexFloat`] is taken by value. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the result are less than, equal to, or
    /// greater than those of the exact result. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(a+bi) = (a-\operatorname{trunc}(a))+(b-\operatorname{trunc}(b))i
    /// +\varepsilon_r+\varepsilon_i i.
    /// $$
    ///
    /// Each part of the result has the same sign as that part of the input. For each part,
    /// integers, infinities, and NaNs are handled as in
    /// [`Float::fractional_part_prec_round`](crate::Float::fractional_part_prec_round).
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("3.25-3.375i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().fractional_part_prec_round(10, 1, Floor, Floor);
    /// assert_eq!(z.to_string(), "0.25000-0.50i");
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

    /// Returns the fractional parts of the real and imaginary parts of a [`ComplexFloat`], rounding
    /// each: the first to `prec_re` bits with `rm_re`, and the second to `prec_im` bits with
    /// `rm_im`. The [`ComplexFloat`] is taken by reference. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the result are less than, equal to, or
    /// greater than those of the exact result. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(a+bi) = (a-\operatorname{trunc}(a))+(b-\operatorname{trunc}(b))i
    /// +\varepsilon_r+\varepsilon_i i.
    /// $$
    ///
    /// Each part of the result has the same sign as that part of the input. For each part,
    /// integers, infinities, and NaNs are handled as in
    /// [`Float::fractional_part_prec_round`](crate::Float::fractional_part_prec_round).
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("3.25-3.375i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.fractional_part_prec_round_ref(10, 1, Floor, Floor);
    /// assert_eq!(z.to_string(), "0.25000-0.50i");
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

    /// Returns the fractional parts of the real and imaginary parts of a [`ComplexFloat`], rounding
    /// the first to the nearest value with `prec_re` bits, and the second to the nearest value with
    /// `prec_im` bits. The [`ComplexFloat`] is taken by value. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the result are less than, equal to, or
    /// greater than those of the exact result. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(a+bi) = (a-\operatorname{trunc}(a))+(b-\operatorname{trunc}(b))i
    /// +\varepsilon_r+\varepsilon_i i.
    /// $$
    ///
    /// Each part of the result has the same sign as that part of the input. For each part,
    /// integers, infinities, and NaNs are handled as in
    /// [`Float::fractional_part_prec`](crate::Float::fractional_part_prec).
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("3.25-3.375i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().fractional_part_prec(10, 1);
    /// assert_eq!(z.to_string(), "0.25000-0.50i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = x.fractional_part_prec(1, 10);
    /// assert_eq!(z.to_string(), "0.25-0.37500i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Equal);
    /// ```
    pub fn fractional_part_prec(self, prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        let (real, o_re) = self.real.fractional_part_prec(prec_re);
        let (imaginary, o_im) = self.imaginary.fractional_part_prec(prec_im);
        (Self { real, imaginary }, o_re, o_im)
    }

    /// Returns the fractional parts of the real and imaginary parts of a [`ComplexFloat`], rounding
    /// the first to the nearest value with `prec_re` bits, and the second to the nearest value with
    /// `prec_im` bits. The [`ComplexFloat`] is taken by reference. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the result are less than, equal
    /// to, or greater than those of the exact result. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(a+bi) = (a-\operatorname{trunc}(a))+(b-\operatorname{trunc}(b))i
    /// +\varepsilon_r+\varepsilon_i i.
    /// $$
    ///
    /// Each part of the result has the same sign as that part of the input. For each part,
    /// integers, infinities, and NaNs are handled as in
    /// [`Float::fractional_part_prec`](crate::Float::fractional_part_prec).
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("3.25-3.375i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.fractional_part_prec_ref(10, 1);
    /// assert_eq!(z.to_string(), "0.25000-0.50i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = x.fractional_part_prec_ref(1, 10);
    /// assert_eq!(z.to_string(), "0.25-0.37500i");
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

    /// Returns the fractional parts of the real and imaginary parts of a [`ComplexFloat`], rounding
    /// each to the precision of that part: the first with `rm_re`, and the second with `rm_im`. The
    /// [`ComplexFloat`] is taken by value. Two [`Ordering`]s are also returned, indicating whether
    /// the real and imaginary parts of the result are less than, equal to, or greater than those of
    /// the exact result. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(a+bi) = (a-\operatorname{trunc}(a))+(b-\operatorname{trunc}(b))i
    /// +\varepsilon_r+\varepsilon_i i.
    /// $$
    ///
    /// Each part of the result has the same sign as that part of the input. For each part,
    /// integers, infinities, and NaNs are handled as in
    /// [`Float::fractional_part_round`](crate::Float::fractional_part_round).
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the result cannot be
    /// represented exactly with the precision of that part of the input.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("3.25-3.375i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.fractional_part_round(Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.250-0.375i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Equal);
    /// ```
    pub fn fractional_part_round(
        self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let (real, o_re) = self.real.fractional_part_round(rm_re);
        let (imaginary, o_im) = self.imaginary.fractional_part_round(rm_im);
        (Self { real, imaginary }, o_re, o_im)
    }

    /// Returns the fractional parts of the real and imaginary parts of a [`ComplexFloat`], rounding
    /// each to the precision of that part: the first with `rm_re`, and the second with `rm_im`. The
    /// [`ComplexFloat`] is taken by reference. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the result are less than, equal to, or greater than
    /// those of the exact result. Whenever a part of the result is NaN, its [`Ordering`] is
    /// `Equal`.
    ///
    /// $$
    /// f(a+bi) = (a-\operatorname{trunc}(a))+(b-\operatorname{trunc}(b))i
    /// +\varepsilon_r+\varepsilon_i i.
    /// $$
    ///
    /// Each part of the result has the same sign as that part of the input. For each part,
    /// integers, infinities, and NaNs are handled as in
    /// [`Float::fractional_part_round`](crate::Float::fractional_part_round).
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the result cannot be
    /// represented exactly with the precision of that part of the input.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("3.25-3.375i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.fractional_part_round_ref(Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.250-0.375i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Equal);
    /// ```
    pub fn fractional_part_round_ref(
        &self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let (real, o_re) = self.real.fractional_part_round_ref(rm_re);
        let (imaginary, o_im) = self.imaginary.fractional_part_round_ref(rm_im);
        (Self { real, imaginary }, o_re, o_im)
    }

    /// Returns the fractional parts of the real and imaginary parts of a [`ComplexFloat`], rounding
    /// each to the nearest value with the precision of that part. The [`ComplexFloat`] is taken by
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
    /// [`Float::fractional_part`](crate::Float::fractional_part).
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("3.25-3.375i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.fractional_part();
    /// assert_eq!(z.to_string(), "0.250-0.375i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Equal);
    /// ```
    pub fn fractional_part(self) -> (Self, Ordering, Ordering) {
        let (real, o_re) = self.real.fractional_part();
        let (imaginary, o_im) = self.imaginary.fractional_part();
        (Self { real, imaginary }, o_re, o_im)
    }

    /// Returns the fractional parts of the real and imaginary parts of a [`ComplexFloat`], rounding
    /// each to the nearest value with the precision of that part. The [`ComplexFloat`] is taken by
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
    /// [`Float::fractional_part`](crate::Float::fractional_part).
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("3.25-3.375i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.fractional_part_ref();
    /// assert_eq!(z.to_string(), "0.250-0.375i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Equal);
    /// ```
    pub fn fractional_part_ref(&self) -> (Self, Ordering, Ordering) {
        let (real, o_re) = self.real.fractional_part_ref();
        let (imaginary, o_im) = self.imaginary.fractional_part_ref();
        (Self { real, imaginary }, o_re, o_im)
    }

    /// Splits a [`ComplexFloat`] into a Gaussian integer and a remainder, by truncating each part
    /// toward zero. The parts of the integer are rounded to `iprec_re` and `iprec_im` bits, and
    /// those of the remainder to `fprec_re` and `fprec_im` bits; `rm_re` is used for both real
    /// parts, and `rm_im` for both imaginary parts. The [`ComplexFloat`] is taken by value. Each
    /// result comes with two [`Ordering`]s, indicating whether its real and imaginary parts are
    /// less than, equal to, or greater than those of the exact result. Whenever a part of a result
    /// is NaN, its [`Ordering`] is `Equal`.
    ///
    /// For each part, integers, infinities, and NaNs are handled as in
    /// [`Float::integer_and_fractional_parts_prec_round`](
    /// crate::Float::integer_and_fractional_parts_prec_round).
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("-3.25+10.375i").unwrap();
    ///
    /// let ((i, io_re, io_im), (f, fo_re, fo_im)) = x
    ///     .clone()
    ///     .integer_and_fractional_parts_prec_round(10, 10, 10, 10, Nearest, Nearest);
    /// assert_eq!(i.to_string(), "-3.0000+10.000i");
    /// assert_eq!((io_re, io_im), (Equal, Equal));
    /// assert_eq!(f.to_string(), "-0.25000+0.37500i");
    /// assert_eq!((fo_re, fo_im), (Equal, Equal));
    ///
    /// let ((i, io_re, io_im), (f, fo_re, fo_im)) =
    ///     x.integer_and_fractional_parts_prec_round(10, 2, 10, 1, Floor, Ceiling);
    /// assert_eq!(i.to_string(), "-3.0000+12.0i");
    /// assert_eq!((io_re, io_im), (Equal, Greater));
    /// assert_eq!(f.to_string(), "-0.25000+0.50i");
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

    /// Splits a [`ComplexFloat`] into a Gaussian integer and a remainder, by truncating each part
    /// toward zero. The parts of the integer are rounded to `iprec_re` and `iprec_im` bits, and
    /// those of the remainder to `fprec_re` and `fprec_im` bits; `rm_re` is used for both real
    /// parts, and `rm_im` for both imaginary parts. The [`ComplexFloat`] is taken by reference.
    /// Each result comes with two [`Ordering`]s, indicating whether its real and imaginary parts
    /// are less than, equal to, or greater than those of the exact result. Whenever a part of a
    /// result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// For each part, integers, infinities, and NaNs are handled as in
    /// [`Float::integer_and_fractional_parts_prec_round`](
    /// crate::Float::integer_and_fractional_parts_prec_round).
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("-3.25+10.375i").unwrap();
    ///
    /// let ((i, io_re, io_im), (f, fo_re, fo_im)) =
    ///     x.integer_and_fractional_parts_prec_round_ref(10, 10, 10, 10, Nearest, Nearest);
    /// assert_eq!(i.to_string(), "-3.0000+10.000i");
    /// assert_eq!((io_re, io_im), (Equal, Equal));
    /// assert_eq!(f.to_string(), "-0.25000+0.37500i");
    /// assert_eq!((fo_re, fo_im), (Equal, Equal));
    ///
    /// let ((i, io_re, io_im), (f, fo_re, fo_im)) =
    ///     x.integer_and_fractional_parts_prec_round_ref(10, 2, 10, 1, Floor, Ceiling);
    /// assert_eq!(i.to_string(), "-3.0000+12.0i");
    /// assert_eq!((io_re, io_im), (Equal, Greater));
    /// assert_eq!(f.to_string(), "-0.25000+0.50i");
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

    /// Splits a [`ComplexFloat`] into a Gaussian integer and a remainder, by truncating each part
    /// toward zero. The parts of the integer are rounded to the nearest values with `iprec_re` and
    /// `iprec_im` bits, and those of the remainder to the nearest values with `fprec_re` and
    /// `fprec_im` bits. The [`ComplexFloat`] is taken by value. Each result comes with two
    /// [`Ordering`]s, indicating whether its real and imaginary parts are less than, equal to, or
    /// greater than those of the exact result. Whenever a part of a result is NaN, its [`Ordering`]
    /// is `Equal`.
    ///
    /// For each part, integers, infinities, and NaNs are handled as in
    /// [`Float::integer_and_fractional_parts_prec`](
    /// crate::Float::integer_and_fractional_parts_prec).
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("-3.25+10.375i").unwrap();
    ///
    /// let ((i, io_re, io_im), (f, fo_re, fo_im)) =
    ///     x.clone().integer_and_fractional_parts_prec(10, 10, 10, 10);
    /// assert_eq!(i.to_string(), "-3.0000+10.000i");
    /// assert_eq!((io_re, io_im), (Equal, Equal));
    /// assert_eq!(f.to_string(), "-0.25000+0.37500i");
    /// assert_eq!((fo_re, fo_im), (Equal, Equal));
    ///
    /// let ((i, io_re, io_im), (f, fo_re, fo_im)) =
    ///     x.integer_and_fractional_parts_prec(1, 2, 10, 1);
    /// assert_eq!(i.to_string(), "-4.0+8.0i");
    /// assert_eq!((io_re, io_im), (Less, Less));
    /// assert_eq!(f.to_string(), "-0.25000+0.50i");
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

    /// Splits a [`ComplexFloat`] into a Gaussian integer and a remainder, by truncating each part
    /// toward zero. The parts of the integer are rounded to the nearest values with `iprec_re` and
    /// `iprec_im` bits, and those of the remainder to the nearest values with `fprec_re` and
    /// `fprec_im` bits. The [`ComplexFloat`] is taken by reference. Each result comes with two
    /// [`Ordering`]s, indicating whether its real and imaginary parts are less than, equal to, or
    /// greater than those of the exact result. Whenever a part of a result is NaN, its [`Ordering`]
    /// is `Equal`.
    ///
    /// For each part, integers, infinities, and NaNs are handled as in
    /// [`Float::integer_and_fractional_parts_prec`](
    /// crate::Float::integer_and_fractional_parts_prec).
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("-3.25+10.375i").unwrap();
    ///
    /// let ((i, io_re, io_im), (f, fo_re, fo_im)) =
    ///     x.integer_and_fractional_parts_prec_ref(10, 10, 10, 10);
    /// assert_eq!(i.to_string(), "-3.0000+10.000i");
    /// assert_eq!((io_re, io_im), (Equal, Equal));
    /// assert_eq!(f.to_string(), "-0.25000+0.37500i");
    /// assert_eq!((fo_re, fo_im), (Equal, Equal));
    ///
    /// let ((i, io_re, io_im), (f, fo_re, fo_im)) =
    ///     x.integer_and_fractional_parts_prec_ref(1, 2, 10, 1);
    /// assert_eq!(i.to_string(), "-4.0+8.0i");
    /// assert_eq!((io_re, io_im), (Less, Less));
    /// assert_eq!(f.to_string(), "-0.25000+0.50i");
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

    /// Splits a [`ComplexFloat`] into a Gaussian integer and a remainder, by truncating each part
    /// toward zero. The parts of the integer and of the remainder are rounded to the precisions of
    /// the corresponding parts of the input, with `rm_re` for both real parts and `rm_im` for both
    /// imaginary parts. The [`ComplexFloat`] is taken by value. Each result comes with two
    /// [`Ordering`]s, indicating whether its real and imaginary parts are less than, equal to, or
    /// greater than those of the exact result. Whenever a part of a result is NaN, its [`Ordering`]
    /// is `Equal`.
    ///
    /// For each part, integers, infinities, and NaNs are handled as in
    /// [`Float::integer_and_fractional_parts_round`](
    /// crate::Float::integer_and_fractional_parts_round).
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
    /// # Panics
    /// Panics if a rounding mode is `Exact` but a part that it applies to cannot be represented
    /// exactly with the precision of that part of the input.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("-3.25+10.375i").unwrap();
    ///
    /// let ((i, io_re, io_im), (f, fo_re, fo_im)) =
    ///     x.integer_and_fractional_parts_round(Floor, Ceiling);
    /// assert_eq!(i.to_string(), "-3.00+10.00i");
    /// assert_eq!((io_re, io_im), (Equal, Equal));
    /// assert_eq!(f.to_string(), "-0.250+0.3750i");
    /// assert_eq!((fo_re, fo_im), (Equal, Equal));
    /// ```
    pub fn integer_and_fractional_parts_round(
        self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> ((Self, Ordering, Ordering), (Self, Ordering, Ordering)) {
        let ((i_real, io_re), (f_real, fo_re)) =
            self.real.integer_and_fractional_parts_round(rm_re);
        let ((i_imaginary, io_im), (f_imaginary, fo_im)) =
            self.imaginary.integer_and_fractional_parts_round(rm_im);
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

    /// Splits a [`ComplexFloat`] into a Gaussian integer and a remainder, by truncating each part
    /// toward zero. The parts of the integer and of the remainder are rounded to the precisions of
    /// the corresponding parts of the input, with `rm_re` for both real parts and `rm_im` for both
    /// imaginary parts. The [`ComplexFloat`] is taken by reference. Each result comes with two
    /// [`Ordering`]s, indicating whether its real and imaginary parts are less than, equal to, or
    /// greater than those of the exact result. Whenever a part of a result is NaN, its [`Ordering`]
    /// is `Equal`.
    ///
    /// For each part, integers, infinities, and NaNs are handled as in
    /// [`Float::integer_and_fractional_parts_round`](
    /// crate::Float::integer_and_fractional_parts_round).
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
    /// # Panics
    /// Panics if a rounding mode is `Exact` but a part that it applies to cannot be represented
    /// exactly with the precision of that part of the input.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("-3.25+10.375i").unwrap();
    ///
    /// let ((i, io_re, io_im), (f, fo_re, fo_im)) =
    ///     x.integer_and_fractional_parts_round_ref(Floor, Ceiling);
    /// assert_eq!(i.to_string(), "-3.00+10.00i");
    /// assert_eq!((io_re, io_im), (Equal, Equal));
    /// assert_eq!(f.to_string(), "-0.250+0.3750i");
    /// assert_eq!((fo_re, fo_im), (Equal, Equal));
    /// ```
    pub fn integer_and_fractional_parts_round_ref(
        &self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> ((Self, Ordering, Ordering), (Self, Ordering, Ordering)) {
        let ((i_real, io_re), (f_real, fo_re)) =
            self.real.integer_and_fractional_parts_round_ref(rm_re);
        let ((i_imaginary, io_im), (f_imaginary, fo_im)) =
            self.imaginary.integer_and_fractional_parts_round_ref(rm_im);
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

    /// Splits a [`ComplexFloat`] into a Gaussian integer and a remainder, by truncating each part
    /// toward zero. The parts of the integer and of the remainder are rounded to the nearest values
    /// with the precisions of the corresponding parts of the input. The [`ComplexFloat`] is taken
    /// by value. Each result comes with two [`Ordering`]s, indicating whether its real and
    /// imaginary parts are less than, equal to, or greater than those of the exact result. Whenever
    /// a part of a result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// For each part, integers, infinities, and NaNs are handled as in
    /// [`Float::integer_and_fractional_parts`](crate::Float::integer_and_fractional_parts). If a
    /// part is infinite, so is that part of the first result, and that part of the second result is
    /// zero.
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("-3.25+10.375i").unwrap();
    ///
    /// let ((i, io_re, io_im), (f, fo_re, fo_im)) = x.integer_and_fractional_parts();
    /// assert_eq!(i.to_string(), "-3.00+10.00i");
    /// assert_eq!((io_re, io_im), (Equal, Equal));
    /// assert_eq!(f.to_string(), "-0.250+0.3750i");
    /// assert_eq!((fo_re, fo_im), (Equal, Equal));
    /// ```
    pub fn integer_and_fractional_parts(
        self,
    ) -> ((Self, Ordering, Ordering), (Self, Ordering, Ordering)) {
        let ((i_real, io_re), (f_real, fo_re)) = self.real.integer_and_fractional_parts();
        let ((i_imaginary, io_im), (f_imaginary, fo_im)) =
            self.imaginary.integer_and_fractional_parts();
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

    /// Splits a [`ComplexFloat`] into a Gaussian integer and a remainder, by truncating each part
    /// toward zero. The parts of the integer and of the remainder are rounded to the nearest values
    /// with the precisions of the corresponding parts of the input. The [`ComplexFloat`] is taken
    /// by reference. Each result comes with two [`Ordering`]s, indicating whether its real and
    /// imaginary parts are less than, equal to, or greater than those of the exact result. Whenever
    /// a part of a result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// For each part, integers, infinities, and NaNs are handled as in
    /// [`Float::integer_and_fractional_parts`](crate::Float::integer_and_fractional_parts). If a
    /// part is infinite, so is that part of the first result, and that part of the second result is
    /// zero.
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("-3.25+10.375i").unwrap();
    ///
    /// let ((i, io_re, io_im), (f, fo_re, fo_im)) = x.integer_and_fractional_parts_ref();
    /// assert_eq!(i.to_string(), "-3.00+10.00i");
    /// assert_eq!((io_re, io_im), (Equal, Equal));
    /// assert_eq!(f.to_string(), "-0.250+0.3750i");
    /// assert_eq!((fo_re, fo_im), (Equal, Equal));
    /// ```
    pub fn integer_and_fractional_parts_ref(
        &self,
    ) -> ((Self, Ordering, Ordering), (Self, Ordering, Ordering)) {
        let ((i_real, io_re), (f_real, fo_re)) = self.real.integer_and_fractional_parts_ref();
        let ((i_imaginary, io_im), (f_imaginary, fo_im)) =
            self.imaginary.integer_and_fractional_parts_ref();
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
}
