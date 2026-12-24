// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::{ComplexFloat, Float};
use core::cmp::Ordering;
use malachite_base::num::conversion::traits::ConvertibleFrom;
use malachite_base::rounding_modes::RoundingMode;
use malachite_nz::gaussian_integer::GaussianInteger;
use malachite_q::rational::conversion::primitive_float_from_rational::FloatConversionError;

impl TryFrom<GaussianInteger> for ComplexFloat {
    type Error = FloatConversionError;

    /// Converts a [`GaussianInteger`] to a [`ComplexFloat`], taking the [`GaussianInteger`] by
    /// value.
    ///
    /// The parts are converted separately. An error is returned if a part is too large in absolute
    /// value for a [`Float`].
    ///
    /// The precision of a nonzero part is the minimum precision that represents it exactly.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `x.significant_bits()`.
    ///
    /// # Examples
    /// ```
    /// use malachite_float::ComplexFloat;
    /// use malachite_nz::gaussian_integer::GaussianInteger;
    /// use std::str::FromStr;
    ///
    /// let x = GaussianInteger::from_str("2-3i").unwrap();
    /// let z = ComplexFloat::try_from(x).unwrap();
    /// assert_eq!(z.real.to_string(), "2.0");
    /// assert_eq!(z.imaginary.to_string(), "-3.0");
    /// ```
    fn try_from(x: GaussianInteger) -> Result<Self, Self::Error> {
        Ok(Self {
            real: Float::try_from(x.real)?,
            imaginary: Float::try_from(x.imaginary)?,
        })
    }
}

impl TryFrom<&GaussianInteger> for ComplexFloat {
    type Error = FloatConversionError;

    /// Converts a [`GaussianInteger`] to a [`ComplexFloat`], taking the [`GaussianInteger`] by
    /// reference.
    ///
    /// The parts are converted separately. An error is returned if a part is too large in absolute
    /// value for a [`Float`].
    ///
    /// The precision of a nonzero part is the minimum precision that represents it exactly.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `x.significant_bits()`.
    ///
    /// # Examples
    /// ```
    /// use malachite_float::ComplexFloat;
    /// use malachite_nz::gaussian_integer::GaussianInteger;
    /// use std::str::FromStr;
    ///
    /// let x = GaussianInteger::from_str("2-3i").unwrap();
    /// let z = ComplexFloat::try_from(&x).unwrap();
    /// assert_eq!(z.real.to_string(), "2.0");
    /// assert_eq!(z.imaginary.to_string(), "-3.0");
    /// ```
    fn try_from(x: &GaussianInteger) -> Result<Self, Self::Error> {
        Ok(Self {
            real: Float::try_from(&x.real)?,
            imaginary: Float::try_from(&x.imaginary)?,
        })
    }
}

impl ConvertibleFrom<&GaussianInteger> for ComplexFloat {
    /// Determines whether a [`GaussianInteger`] can be converted exactly to a [`ComplexFloat`],
    /// taking the [`GaussianInteger`] by reference.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `x.significant_bits()`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::conversion::traits::ConvertibleFrom;
    /// use malachite_float::ComplexFloat;
    /// use malachite_nz::gaussian_integer::GaussianInteger;
    /// use std::str::FromStr;
    ///
    /// let x = GaussianInteger::from_str("2-3i").unwrap();
    /// assert_eq!(ComplexFloat::convertible_from(&x), true);
    /// ```
    #[inline]
    fn convertible_from(x: &GaussianInteger) -> bool {
        Float::convertible_from(&x.real) && Float::convertible_from(&x.imaginary)
    }
}

impl ComplexFloat {
    /// Converts a [`GaussianInteger`] to a [`ComplexFloat`], rounding each part with the specified
    /// rounding modes: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`. The [`GaussianInteger`] is taken by value. Two [`Ordering`]s
    /// are also returned, indicating whether the real and imaginary parts of the result are less
    /// than, equal to, or greater than those of the original value.
    ///
    /// A part that is zero becomes positive zero, which has no precision.
    ///
    /// Overflow and underflow are handled, for each part, as in [`Float::from_integer_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(x.significant_bits(), prec_re,
    /// prec_im)`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use malachite_nz::gaussian_integer::GaussianInteger;
    /// use std::cmp::Ordering::*;
    /// use std::str::FromStr;
    ///
    /// let x = GaussianInteger::from_str("123-45i").unwrap();
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::from_gaussian_integer_prec_round(x, 4, 2, Floor, Ceiling);
    /// assert_eq!(z.real.to_string(), "120.0");
    /// assert_eq!(z.imaginary.to_string(), "-32.0");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    pub fn from_gaussian_integer_prec_round(
        x: GaussianInteger,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let (real, o_re) = Float::from_integer_prec_round(x.real, prec_re, rm_re);
        let (imaginary, o_im) = Float::from_integer_prec_round(x.imaginary, prec_im, rm_im);
        (Self { real, imaginary }, o_re, o_im)
    }

    /// Converts a [`GaussianInteger`] to a [`ComplexFloat`], rounding each part with the specified
    /// rounding modes: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`. The [`GaussianInteger`] is taken by reference. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// result are less than, equal to, or greater than those of the original value.
    ///
    /// A part that is zero becomes positive zero, which has no precision.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::from_integer_prec_round_ref`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(x.significant_bits(), prec_re,
    /// prec_im)`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use malachite_nz::gaussian_integer::GaussianInteger;
    /// use std::cmp::Ordering::*;
    /// use std::str::FromStr;
    ///
    /// let x = GaussianInteger::from_str("123-45i").unwrap();
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::from_gaussian_integer_prec_round_ref(&x, 4, 2, Floor, Ceiling);
    /// assert_eq!(z.real.to_string(), "120.0");
    /// assert_eq!(z.imaginary.to_string(), "-32.0");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    pub fn from_gaussian_integer_prec_round_ref(
        x: &GaussianInteger,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let (real, o_re) = Float::from_integer_prec_round_ref(&x.real, prec_re, rm_re);
        let (imaginary, o_im) = Float::from_integer_prec_round_ref(&x.imaginary, prec_im, rm_im);
        (Self { real, imaginary }, o_re, o_im)
    }

    /// Converts a [`GaussianInteger`] to a [`ComplexFloat`], rounding each part to the nearest
    /// value: the real part to `prec_re` bits, and the imaginary part to `prec_im` bits. The
    /// [`GaussianInteger`] is taken by value. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the result are less than, equal to, or greater than
    /// those of the original value.
    ///
    /// A part that is zero becomes positive zero, which has no precision.
    ///
    /// Overflow and underflow are handled, for each part, as in [`Float::from_integer_prec`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(x.significant_bits(), prec_re,
    /// prec_im)`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use malachite_float::ComplexFloat;
    /// use malachite_nz::gaussian_integer::GaussianInteger;
    /// use std::cmp::Ordering::*;
    /// use std::str::FromStr;
    ///
    /// let x = GaussianInteger::from_str("123-45i").unwrap();
    /// let (z, o_re, o_im) = ComplexFloat::from_gaussian_integer_prec(x, 4, 2);
    /// assert_eq!(z.real.to_string(), "120.0");
    /// assert_eq!(z.imaginary.to_string(), "-48.0");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    pub fn from_gaussian_integer_prec(
        x: GaussianInteger,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        let (real, o_re) = Float::from_integer_prec(x.real, prec_re);
        let (imaginary, o_im) = Float::from_integer_prec(x.imaginary, prec_im);
        (Self { real, imaginary }, o_re, o_im)
    }

    /// Converts a [`GaussianInteger`] to a [`ComplexFloat`], rounding each part to the nearest
    /// value: the real part to `prec_re` bits, and the imaginary part to `prec_im` bits. The
    /// [`GaussianInteger`] is taken by reference. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the result are less than, equal to, or greater than
    /// those of the original value.
    ///
    /// A part that is zero becomes positive zero, which has no precision.
    ///
    /// Overflow and underflow are handled, for each part, as in [`Float::from_integer_prec_ref`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(x.significant_bits(), prec_re,
    /// prec_im)`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use malachite_float::ComplexFloat;
    /// use malachite_nz::gaussian_integer::GaussianInteger;
    /// use std::cmp::Ordering::*;
    /// use std::str::FromStr;
    ///
    /// let x = GaussianInteger::from_str("123-45i").unwrap();
    /// let (z, o_re, o_im) = ComplexFloat::from_gaussian_integer_prec_ref(&x, 4, 2);
    /// assert_eq!(z.real.to_string(), "120.0");
    /// assert_eq!(z.imaginary.to_string(), "-48.0");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    pub fn from_gaussian_integer_prec_ref(
        x: &GaussianInteger,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        let (real, o_re) = Float::from_integer_prec_ref(&x.real, prec_re);
        let (imaginary, o_im) = Float::from_integer_prec_ref(&x.imaginary, prec_im);
        (Self { real, imaginary }, o_re, o_im)
    }
}
