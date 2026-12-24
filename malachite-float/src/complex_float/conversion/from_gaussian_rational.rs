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
use malachite_q::gaussian_rational::GaussianRational;
use malachite_q::rational::conversion::primitive_float_from_rational::FloatConversionError;

impl TryFrom<GaussianRational> for ComplexFloat {
    type Error = FloatConversionError;

    /// Converts a [`GaussianRational`] to a [`ComplexFloat`], taking the [`GaussianRational`] by
    /// value.
    ///
    /// The parts are converted separately. An error is returned if a part is not a dyadic rational,
    /// or is too large or too small in absolute value for a [`Float`].
    ///
    /// The precision of a nonzero part is the minimum precision that represents it exactly.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `x.significant_bits()`.
    ///
    /// # Examples
    /// ```
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::str::FromStr;
    ///
    /// let x = GaussianRational::from_str("3/2-i").unwrap();
    /// let z = ComplexFloat::try_from(x).unwrap();
    /// assert_eq!(z.real.to_string(), "1.5");
    /// assert_eq!(z.imaginary.to_string(), "-1.0");
    ///
    /// assert!(ComplexFloat::try_from(GaussianRational::from_str("1/3+i").unwrap()).is_err());
    /// ```
    fn try_from(x: GaussianRational) -> Result<Self, Self::Error> {
        let (real, imaginary) = x.into_real_and_imaginary();
        Ok(Self {
            real: Float::try_from(real)?,
            imaginary: Float::try_from(imaginary)?,
        })
    }
}

impl TryFrom<&GaussianRational> for ComplexFloat {
    type Error = FloatConversionError;

    /// Converts a [`GaussianRational`] to a [`ComplexFloat`], taking the [`GaussianRational`] by
    /// reference.
    ///
    /// The parts are converted separately. An error is returned if a part is not a dyadic rational,
    /// or is too large or too small in absolute value for a [`Float`].
    ///
    /// The precision of a nonzero part is the minimum precision that represents it exactly.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `x.significant_bits()`.
    ///
    /// # Examples
    /// ```
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::str::FromStr;
    ///
    /// let x = GaussianRational::from_str("3/2-i").unwrap();
    /// let z = ComplexFloat::try_from(&x).unwrap();
    /// assert_eq!(z.real.to_string(), "1.5");
    /// assert_eq!(z.imaginary.to_string(), "-1.0");
    ///
    /// assert!(ComplexFloat::try_from(&GaussianRational::from_str("1/3+i").unwrap()).is_err());
    /// ```
    fn try_from(x: &GaussianRational) -> Result<Self, Self::Error> {
        Ok(Self {
            real: Float::try_from(x.real())?,
            imaginary: Float::try_from(x.imaginary())?,
        })
    }
}

impl ConvertibleFrom<&GaussianRational> for ComplexFloat {
    /// Determines whether a [`GaussianRational`] can be converted exactly to a [`ComplexFloat`],
    /// taking the [`GaussianRational`] by reference.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `x.significant_bits()`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::conversion::traits::ConvertibleFrom;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::str::FromStr;
    ///
    /// let x = GaussianRational::from_str("3/2-i").unwrap();
    /// assert_eq!(ComplexFloat::convertible_from(&x), true);
    ///
    /// let x = GaussianRational::from_str("1/3+i").unwrap();
    /// assert_eq!(ComplexFloat::convertible_from(&x), false);
    /// ```
    #[inline]
    fn convertible_from(x: &GaussianRational) -> bool {
        Float::convertible_from(&x.real()) && Float::convertible_from(&x.imaginary())
    }
}

impl ComplexFloat {
    /// Converts a [`GaussianRational`] to a [`ComplexFloat`], rounding each part with the specified
    /// rounding modes: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`. The [`GaussianRational`] is taken by value. Two [`Ordering`]s
    /// are also returned, indicating whether the real and imaginary parts of the result are less
    /// than, equal to, or greater than those of the original value.
    ///
    /// A part that is zero becomes positive zero, which has no precision.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::from_rational_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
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
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    /// use std::str::FromStr;
    ///
    /// let x = GaussianRational::from_str("1/3-i/7").unwrap();
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::from_gaussian_rational_prec_round(x, 10, 5, Floor, Ceiling);
    /// assert_eq!(z.real.to_string(), "0.33301");
    /// assert_eq!(z.imaginary.to_string(), "-0.141");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    pub fn from_gaussian_rational_prec_round(
        x: GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let (real, imaginary) = x.into_real_and_imaginary();
        let (real, o_re) = Float::from_rational_prec_round(real, prec_re, rm_re);
        let (imaginary, o_im) = Float::from_rational_prec_round(imaginary, prec_im, rm_im);
        (Self { real, imaginary }, o_re, o_im)
    }

    /// Converts a [`GaussianRational`] to a [`ComplexFloat`], rounding each part with the specified
    /// rounding modes: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`. The [`GaussianRational`] is taken by reference. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// result are less than, equal to, or greater than those of the original value.
    ///
    /// A part that is zero becomes positive zero, which has no precision.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::from_rational_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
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
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    /// use std::str::FromStr;
    ///
    /// let x = GaussianRational::from_str("1/3-i/7").unwrap();
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::from_gaussian_rational_prec_round_ref(&x, 10, 5, Floor, Ceiling);
    /// assert_eq!(z.real.to_string(), "0.33301");
    /// assert_eq!(z.imaginary.to_string(), "-0.141");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    pub fn from_gaussian_rational_prec_round_ref(
        x: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let (real, o_re) = Float::from_rational_prec_round(x.real(), prec_re, rm_re);
        let (imaginary, o_im) = Float::from_rational_prec_round(x.imaginary(), prec_im, rm_im);
        (Self { real, imaginary }, o_re, o_im)
    }

    /// Converts a [`GaussianRational`] to a [`ComplexFloat`], rounding each part to the nearest
    /// value: the real part to `prec_re` bits, and the imaginary part to `prec_im` bits. The
    /// [`GaussianRational`] is taken by value. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the result are less than, equal to, or greater than
    /// those of the original value.
    ///
    /// A part that is zero becomes positive zero, which has no precision.
    ///
    /// Overflow and underflow are handled, for each part, as in [`Float::from_rational_prec`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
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
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    /// use std::str::FromStr;
    ///
    /// let x = GaussianRational::from_str("1/3-i/7").unwrap();
    /// let (z, o_re, o_im) = ComplexFloat::from_gaussian_rational_prec(x, 10, 5);
    /// assert_eq!(z.real.to_string(), "0.33350");
    /// assert_eq!(z.imaginary.to_string(), "-0.141");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    pub fn from_gaussian_rational_prec(
        x: GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        let (real, imaginary) = x.into_real_and_imaginary();
        let (real, o_re) = Float::from_rational_prec(real, prec_re);
        let (imaginary, o_im) = Float::from_rational_prec(imaginary, prec_im);
        (Self { real, imaginary }, o_re, o_im)
    }

    /// Converts a [`GaussianRational`] to a [`ComplexFloat`], rounding each part to the nearest
    /// value: the real part to `prec_re` bits, and the imaginary part to `prec_im` bits. The
    /// [`GaussianRational`] is taken by reference. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the result are less than, equal to, or greater than
    /// those of the original value.
    ///
    /// A part that is zero becomes positive zero, which has no precision.
    ///
    /// Overflow and underflow are handled, for each part, as in [`Float::from_rational_prec`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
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
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    /// use std::str::FromStr;
    ///
    /// let x = GaussianRational::from_str("1/3-i/7").unwrap();
    /// let (z, o_re, o_im) = ComplexFloat::from_gaussian_rational_prec_ref(&x, 10, 5);
    /// assert_eq!(z.real.to_string(), "0.33350");
    /// assert_eq!(z.imaginary.to_string(), "-0.141");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    pub fn from_gaussian_rational_prec_ref(
        x: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        let (real, o_re) = Float::from_rational_prec(x.real(), prec_re);
        let (imaginary, o_im) = Float::from_rational_prec(x.imaginary(), prec_im);
        (Self { real, imaginary }, o_re, o_im)
    }
}
