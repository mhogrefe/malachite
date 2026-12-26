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
    /// Rounds each part of a [`ComplexBigExponentFloat`] to an integer: the real part to an integer
    /// representable with `prec_re` bits, in the direction given by `rm_re`, and the imaginary part
    /// to one representable with `prec_im` bits, in the direction given by `rm_im`. The
    /// [`ComplexBigExponentFloat`] is taken by value. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the result are less than, equal to, or
    /// greater than those of the input. Whenever a part of the result is NaN, its [`Ordering`] is
    /// `Equal`.
    ///
    /// For each part, there is a single rounding to an integer representable at the target
    /// precision. For example, a part equal to 10.5 rounded to the nearest integer at a precision
    /// of 2 bits gives 12: it is not first rounded to 10.
    ///
    /// `Floor` and `Ceiling` are the floor and ceiling functions, `Down` is truncation, `Up` rounds
    /// away from zero, and `Nearest` rounds to the nearest integer with ties to even. `Exact` is
    /// not allowed.
    ///
    /// An [`Ordering`] of `Equal` means that the part was an integer (or infinite or NaN). The
    /// converse is false: an integer that needs more bits than the target precision is also
    /// rounded. To find out whether the input was a Gaussian integer, use
    /// [`is_gaussian_integer`](
    /// malachite_base::num::conversion::traits::IsGaussianInteger::is_gaussian_integer).
    ///
    /// For each part, NaNs, infinities, and zeros are handled as in
    /// [`BigExponentFloat::round_to_integer_prec_round`](
    /// crate::BigExponentFloat::round_to_integer_prec_round).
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
    /// Panics if `prec_re` or `prec_im` is zero, or if `rm_re` or `rm_im` is `Exact`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("2.5-10.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().round_to_integer_prec_round(4, 2, Floor, Nearest);
    /// assert_eq!(z.to_string(), "2.0-12.0i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = x.round_to_integer_prec_round(4, 4, Up, Down);
    /// assert_eq!(z.to_string(), "3.0-10.0i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    pub fn round_to_integer_prec_round(
        self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let (real, o_re, _) = self.real.round_to_integer_prec_round(prec_re, rm_re);
        let (imaginary, o_im, _) = self.imaginary.round_to_integer_prec_round(prec_im, rm_im);
        (Self { real, imaginary }, o_re, o_im)
    }

    /// Rounds each part of a [`ComplexBigExponentFloat`] to an integer: the real part to an integer
    /// representable with `prec_re` bits, in the direction given by `rm_re`, and the imaginary part
    /// to one representable with `prec_im` bits, in the direction given by `rm_im`. The
    /// [`ComplexBigExponentFloat`] is taken by reference. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the result are less than, equal to, or
    /// greater than those of the input. Whenever a part of the result is NaN, its [`Ordering`] is
    /// `Equal`.
    ///
    /// For each part, there is a single rounding to an integer representable at the target
    /// precision. For example, a part equal to 10.5 rounded to the nearest integer at a precision
    /// of 2 bits gives 12: it is not first rounded to 10.
    ///
    /// `Floor` and `Ceiling` are the floor and ceiling functions, `Down` is truncation, `Up` rounds
    /// away from zero, and `Nearest` rounds to the nearest integer with ties to even. `Exact` is
    /// not allowed.
    ///
    /// An [`Ordering`] of `Equal` means that the part was an integer (or infinite or NaN). The
    /// converse is false: an integer that needs more bits than the target precision is also
    /// rounded. To find out whether the input was a Gaussian integer, use
    /// [`is_gaussian_integer`](
    /// malachite_base::num::conversion::traits::IsGaussianInteger::is_gaussian_integer).
    ///
    /// For each part, NaNs, infinities, and zeros are handled as in
    /// [`BigExponentFloat::round_to_integer_prec_round`](
    /// crate::BigExponentFloat::round_to_integer_prec_round).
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
    /// Panics if `prec_re` or `prec_im` is zero, or if `rm_re` or `rm_im` is `Exact`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("2.5-10.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.round_to_integer_prec_round_ref(4, 2, Floor, Nearest);
    /// assert_eq!(z.to_string(), "2.0-12.0i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = x.round_to_integer_prec_round_ref(4, 4, Up, Down);
    /// assert_eq!(z.to_string(), "3.0-10.0i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    pub fn round_to_integer_prec_round_ref(
        &self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let (real, o_re, _) = self.real.round_to_integer_prec_round_ref(prec_re, rm_re);
        let (imaginary, o_im, _) = self
            .imaginary
            .round_to_integer_prec_round_ref(prec_im, rm_im);
        (Self { real, imaginary }, o_re, o_im)
    }

    /// Rounds each part of a [`ComplexBigExponentFloat`] to the nearest integer representable at a
    /// given precision: `prec_re` bits for the real part, and `prec_im` bits for the imaginary
    /// part. The [`ComplexBigExponentFloat`] is taken by value. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the result are less than, equal
    /// to, or greater than those of the input. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// For each part, there is a single rounding to an integer representable at the target
    /// precision. For example, a part equal to 10.5 rounded to the nearest integer at a precision
    /// of 2 bits gives 12: it is not first rounded to 10.
    ///
    /// Ties are rounded to even.
    ///
    /// An [`Ordering`] of `Equal` means that the part was an integer (or infinite or NaN). The
    /// converse is false: an integer that needs more bits than the target precision is also
    /// rounded. To find out whether the input was a Gaussian integer, use
    /// [`is_gaussian_integer`](
    /// malachite_base::num::conversion::traits::IsGaussianInteger::is_gaussian_integer).
    ///
    /// For each part, NaNs, infinities, and zeros are handled as in
    /// [`BigExponentFloat::round_to_integer_prec`](crate::BigExponentFloat::round_to_integer_prec).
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
    /// let x = ComplexBigExponentFloat::from_str("2.5-10.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().round_to_integer_prec(4, 2);
    /// assert_eq!(z.to_string(), "2.0-12.0i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = x.round_to_integer_prec(2, 4);
    /// assert_eq!(z.to_string(), "2.0-10.0i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    pub fn round_to_integer_prec(self, prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        let (real, o_re, _) = self.real.round_to_integer_prec(prec_re);
        let (imaginary, o_im, _) = self.imaginary.round_to_integer_prec(prec_im);
        (Self { real, imaginary }, o_re, o_im)
    }

    /// Rounds each part of a [`ComplexBigExponentFloat`] to the nearest integer representable at a
    /// given precision: `prec_re` bits for the real part, and `prec_im` bits for the imaginary
    /// part. The [`ComplexBigExponentFloat`] is taken by reference. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the result are less than, equal
    /// to, or greater than those of the input. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// For each part, there is a single rounding to an integer representable at the target
    /// precision. For example, a part equal to 10.5 rounded to the nearest integer at a precision
    /// of 2 bits gives 12: it is not first rounded to 10.
    ///
    /// Ties are rounded to even.
    ///
    /// An [`Ordering`] of `Equal` means that the part was an integer (or infinite or NaN). The
    /// converse is false: an integer that needs more bits than the target precision is also
    /// rounded. To find out whether the input was a Gaussian integer, use
    /// [`is_gaussian_integer`](
    /// malachite_base::num::conversion::traits::IsGaussianInteger::is_gaussian_integer).
    ///
    /// For each part, NaNs, infinities, and zeros are handled as in
    /// [`BigExponentFloat::round_to_integer_prec`](crate::BigExponentFloat::round_to_integer_prec).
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
    /// let x = ComplexBigExponentFloat::from_str("2.5-10.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.round_to_integer_prec_ref(4, 2);
    /// assert_eq!(z.to_string(), "2.0-12.0i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = x.round_to_integer_prec_ref(2, 4);
    /// assert_eq!(z.to_string(), "2.0-10.0i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    pub fn round_to_integer_prec_ref(
        &self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        let (real, o_re, _) = self.real.round_to_integer_prec_ref(prec_re);
        let (imaginary, o_im, _) = self.imaginary.round_to_integer_prec_ref(prec_im);
        (Self { real, imaginary }, o_re, o_im)
    }

    /// Rounds each part of a [`ComplexBigExponentFloat`] to an integer, in the direction given by
    /// `rm_re` for the real part and by `rm_im` for the imaginary part. The
    /// [`ComplexBigExponentFloat`] is taken by value. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the result are less than, equal to, or
    /// greater than those of the input. Whenever a part of the result is NaN, its [`Ordering`] is
    /// `Equal`.
    ///
    /// The integers are exact: since a [`BigExponentFloat`](crate::BigExponentFloat) has no fixed
    /// precision, any integer can be returned.
    ///
    /// `Floor` and `Ceiling` are the floor and ceiling functions, `Down` is truncation, `Up` rounds
    /// away from zero, and `Nearest` rounds to the nearest integer with ties to even. `Exact` is
    /// not allowed.
    ///
    /// An [`Ordering`] of `Equal` means that the part was an integer (or infinite or NaN). To find
    /// out whether the input was a Gaussian integer, use
    /// [`is_gaussian_integer`](
    /// malachite_base::num::conversion::traits::IsGaussianInteger::is_gaussian_integer).
    ///
    /// For each part, NaNs, infinities, and zeros are handled as in
    /// [`BigExponentFloat::round_to_integer_round`](
    /// crate::BigExponentFloat::round_to_integer_round).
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
    /// Panics if `rm_re` or `rm_im` is `Exact`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("2.5-10.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().round_to_integer_round(Floor, Up);
    /// assert_eq!(z.to_string(), "2.0-11.0i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = x.round_to_integer_round(Nearest, Ceiling);
    /// assert_eq!(z.to_string(), "2.0-10.0i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    pub fn round_to_integer_round(
        self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let (real, o_re, _) = self.real.round_to_integer_round(rm_re);
        let (imaginary, o_im, _) = self.imaginary.round_to_integer_round(rm_im);
        (Self { real, imaginary }, o_re, o_im)
    }

    /// Rounds each part of a [`ComplexBigExponentFloat`] to an integer, in the direction given by
    /// `rm_re` for the real part and by `rm_im` for the imaginary part. The
    /// [`ComplexBigExponentFloat`] is taken by reference. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the result are less than, equal to, or
    /// greater than those of the input. Whenever a part of the result is NaN, its [`Ordering`] is
    /// `Equal`.
    ///
    /// The integers are exact: since a [`BigExponentFloat`](crate::BigExponentFloat) has no fixed
    /// precision, any integer can be returned.
    ///
    /// `Floor` and `Ceiling` are the floor and ceiling functions, `Down` is truncation, `Up` rounds
    /// away from zero, and `Nearest` rounds to the nearest integer with ties to even. `Exact` is
    /// not allowed.
    ///
    /// An [`Ordering`] of `Equal` means that the part was an integer (or infinite or NaN). To find
    /// out whether the input was a Gaussian integer, use
    /// [`is_gaussian_integer`](
    /// malachite_base::num::conversion::traits::IsGaussianInteger::is_gaussian_integer).
    ///
    /// For each part, NaNs, infinities, and zeros are handled as in
    /// [`BigExponentFloat::round_to_integer_round`](
    /// crate::BigExponentFloat::round_to_integer_round).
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
    /// Panics if `rm_re` or `rm_im` is `Exact`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("2.5-10.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.round_to_integer_round_ref(Floor, Up);
    /// assert_eq!(z.to_string(), "2.0-11.0i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = x.round_to_integer_round_ref(Nearest, Ceiling);
    /// assert_eq!(z.to_string(), "2.0-10.0i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    pub fn round_to_integer_round_ref(
        &self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let (real, o_re, _) = self.real.round_to_integer_round_ref(rm_re);
        let (imaginary, o_im, _) = self.imaginary.round_to_integer_round_ref(rm_im);
        (Self { real, imaginary }, o_re, o_im)
    }

    /// Rounds each part of a [`ComplexBigExponentFloat`] to the nearest integer. The result is the
    /// Gaussian integer closest to the input, unless a part is infinite or NaN. The
    /// [`ComplexBigExponentFloat`] is taken by value. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the result are less than, equal to, or
    /// greater than those of the input. Whenever a part of the result is NaN, its [`Ordering`] is
    /// `Equal`.
    ///
    /// The integers are exact: since a [`BigExponentFloat`](crate::BigExponentFloat) has no fixed
    /// precision, any integer can be returned.
    ///
    /// Ties are rounded to even.
    ///
    /// An [`Ordering`] of `Equal` means that the part was an integer (or infinite or NaN). To find
    /// out whether the input was a Gaussian integer, use
    /// [`is_gaussian_integer`](
    /// malachite_base::num::conversion::traits::IsGaussianInteger::is_gaussian_integer).
    ///
    /// For each part, NaNs, infinities, and zeros are handled as in
    /// [`BigExponentFloat::round_to_integer`](crate::BigExponentFloat::round_to_integer).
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
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("2.5-10.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.round_to_integer();
    /// assert_eq!(z.to_string(), "2.0-10.0i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    pub fn round_to_integer(self) -> (Self, Ordering, Ordering) {
        let (real, o_re, _) = self.real.round_to_integer();
        let (imaginary, o_im, _) = self.imaginary.round_to_integer();
        (Self { real, imaginary }, o_re, o_im)
    }

    /// Rounds each part of a [`ComplexBigExponentFloat`] to the nearest integer. The result is the
    /// Gaussian integer closest to the input, unless a part is infinite or NaN. The
    /// [`ComplexBigExponentFloat`] is taken by reference. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the result are less than, equal to, or
    /// greater than those of the input. Whenever a part of the result is NaN, its [`Ordering`] is
    /// `Equal`.
    ///
    /// The integers are exact: since a [`BigExponentFloat`](crate::BigExponentFloat) has no fixed
    /// precision, any integer can be returned.
    ///
    /// Ties are rounded to even.
    ///
    /// An [`Ordering`] of `Equal` means that the part was an integer (or infinite or NaN). To find
    /// out whether the input was a Gaussian integer, use
    /// [`is_gaussian_integer`](
    /// malachite_base::num::conversion::traits::IsGaussianInteger::is_gaussian_integer).
    ///
    /// For each part, NaNs, infinities, and zeros are handled as in
    /// [`BigExponentFloat::round_to_integer`](crate::BigExponentFloat::round_to_integer).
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
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("2.5-10.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.round_to_integer_ref();
    /// assert_eq!(z.to_string(), "2.0-10.0i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    pub fn round_to_integer_ref(&self) -> (Self, Ordering, Ordering) {
        let (real, o_re, _) = self.real.round_to_integer_ref();
        let (imaginary, o_im, _) = self.imaginary.round_to_integer_ref();
        (Self { real, imaginary }, o_re, o_im)
    }
}
