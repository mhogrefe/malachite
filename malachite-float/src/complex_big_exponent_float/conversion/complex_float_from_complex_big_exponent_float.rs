// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::{ComplexBigExponentFloat, ComplexFloat, Float};
use core::cmp::Ordering;
use malachite_base::num::conversion::traits::ConvertibleFrom;
use malachite_base::rounding_modes::RoundingMode;
use malachite_q::rational::conversion::primitive_float_from_rational::FloatConversionError;

impl TryFrom<ComplexBigExponentFloat> for ComplexFloat {
    type Error = FloatConversionError;

    /// Converts a [`ComplexBigExponentFloat`] to a [`ComplexFloat`], taking the
    /// [`ComplexBigExponentFloat`] by value.
    ///
    /// The parts are converted separately. An error is returned if a part is too large or too small
    /// in absolute value for a [`Float`]. A zero part becomes positive zero.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the parts of `x`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::I;
    /// use malachite_float::{ComplexBigExponentFloat, ComplexFloat};
    ///
    /// let z = ComplexFloat::try_from(ComplexBigExponentFloat::I).unwrap();
    /// assert_eq!(z.real.to_string(), "0.0");
    /// assert_eq!(z.imaginary.to_string(), "1.0");
    /// ```
    #[inline]
    fn try_from(x: ComplexBigExponentFloat) -> Result<Self, Self::Error> {
        Ok(Self {
            real: Float::try_from(x.real)?,
            imaginary: Float::try_from(x.imaginary)?,
        })
    }
}

impl TryFrom<&ComplexBigExponentFloat> for ComplexFloat {
    type Error = FloatConversionError;

    /// Converts a [`ComplexBigExponentFloat`] to a [`ComplexFloat`], taking the
    /// [`ComplexBigExponentFloat`] by reference.
    ///
    /// The parts are converted separately. An error is returned if a part is too large or too small
    /// in absolute value for a [`Float`]. A zero part becomes positive zero.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the parts of `x`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::I;
    /// use malachite_float::{ComplexBigExponentFloat, ComplexFloat};
    ///
    /// let z = ComplexFloat::try_from(&ComplexBigExponentFloat::I).unwrap();
    /// assert_eq!(z.real.to_string(), "0.0");
    /// assert_eq!(z.imaginary.to_string(), "1.0");
    /// ```
    #[inline]
    fn try_from(x: &ComplexBigExponentFloat) -> Result<Self, Self::Error> {
        Ok(Self {
            real: Float::try_from(&x.real)?,
            imaginary: Float::try_from(&x.imaginary)?,
        })
    }
}

impl ConvertibleFrom<&ComplexBigExponentFloat> for ComplexFloat {
    /// Determines whether a [`ComplexBigExponentFloat`] can be converted exactly to a
    /// [`ComplexFloat`], taking the [`ComplexBigExponentFloat`] by reference.
    ///
    /// # Worst-case complexity
    /// Constant time and additional memory.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::I;
    /// use malachite_base::num::conversion::traits::ConvertibleFrom;
    /// use malachite_float::{ComplexBigExponentFloat, ComplexFloat};
    ///
    /// assert_eq!(
    ///     ComplexFloat::convertible_from(&ComplexBigExponentFloat::I),
    ///     true
    /// );
    /// ```
    #[inline]
    fn convertible_from(x: &ComplexBigExponentFloat) -> bool {
        Float::convertible_from(&x.real) && Float::convertible_from(&x.imaginary)
    }
}

impl ComplexFloat {
    /// Converts a [`ComplexBigExponentFloat`] to a [`ComplexFloat`], rounding each part with the
    /// specified rounding modes: the real part to `prec_re` bits with `rm_re`, and the imaginary
    /// part to `prec_im` bits with `rm_im`. The [`ComplexBigExponentFloat`] is taken by value. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// result are less than, equal to, or greater than those of the original value.
    ///
    /// A part that is NaN, infinite, or zero is converted exactly. Overflow and underflow are
    /// handled, for each part, as in [`Float::from_big_exponent_float_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the complexities of the parts of `x`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::{BigExponentFloat, ComplexBigExponentFloat, ComplexFloat};
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat {
    ///     real: BigExponentFloat::from(1.75),
    ///     imaginary: BigExponentFloat::from(-1.25),
    /// };
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::from_complex_big_exponent_float_prec_round(x, 2, 1, Floor, Ceiling);
    /// assert_eq!(z.real.to_string(), "1.5");
    /// assert_eq!(z.imaginary.to_string(), "-1.0");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    pub fn from_complex_big_exponent_float_prec_round(
        x: ComplexBigExponentFloat,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let (real, o_re) = Float::from_big_exponent_float_prec_round(x.real, prec_re, rm_re);
        let (imaginary, o_im) =
            Float::from_big_exponent_float_prec_round(x.imaginary, prec_im, rm_im);
        (Self { real, imaginary }, o_re, o_im)
    }

    /// Converts a [`ComplexBigExponentFloat`] to a [`ComplexFloat`], rounding each part with the
    /// specified rounding modes: the real part to `prec_re` bits with `rm_re`, and the imaginary
    /// part to `prec_im` bits with `rm_im`. The [`ComplexBigExponentFloat`] is taken by reference.
    /// Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// result are less than, equal to, or greater than those of the original value.
    ///
    /// A part that is NaN, infinite, or zero is converted exactly. Overflow and underflow are
    /// handled, for each part, as in [`Float::from_big_exponent_float_prec_round_ref`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the complexities of the parts of `x`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::{BigExponentFloat, ComplexBigExponentFloat, ComplexFloat};
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat {
    ///     real: BigExponentFloat::from(1.75),
    ///     imaginary: BigExponentFloat::from(-1.25),
    /// };
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::from_complex_big_exponent_float_prec_round_ref(&x, 2, 1, Floor, Ceiling);
    /// assert_eq!(z.real.to_string(), "1.5");
    /// assert_eq!(z.imaginary.to_string(), "-1.0");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    pub fn from_complex_big_exponent_float_prec_round_ref(
        x: &ComplexBigExponentFloat,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let (real, o_re) = Float::from_big_exponent_float_prec_round_ref(&x.real, prec_re, rm_re);
        let (imaginary, o_im) =
            Float::from_big_exponent_float_prec_round_ref(&x.imaginary, prec_im, rm_im);
        (Self { real, imaginary }, o_re, o_im)
    }

    /// Converts a [`ComplexBigExponentFloat`] to a [`ComplexFloat`], rounding each part to the
    /// nearest value: the real part to `prec_re` bits, and the imaginary part to `prec_im` bits.
    /// The [`ComplexBigExponentFloat`] is taken by value. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the result are less than, equal to, or
    /// greater than those of the original value.
    ///
    /// A part that is NaN, infinite, or zero is converted exactly. Overflow and underflow are
    /// handled, for each part, as in [`Float::from_big_exponent_float_prec`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the complexities of the parts of `x`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use malachite_float::{BigExponentFloat, ComplexBigExponentFloat, ComplexFloat};
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat {
    ///     real: BigExponentFloat::from(1.75),
    ///     imaginary: BigExponentFloat::from(-1.25),
    /// };
    /// let (z, o_re, o_im) = ComplexFloat::from_complex_big_exponent_float_prec(x, 2, 1);
    /// assert_eq!(z.real.to_string(), "2.0");
    /// assert_eq!(z.imaginary.to_string(), "-1.0");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    pub fn from_complex_big_exponent_float_prec(
        x: ComplexBigExponentFloat,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        let (real, o_re) = Float::from_big_exponent_float_prec(x.real, prec_re);
        let (imaginary, o_im) = Float::from_big_exponent_float_prec(x.imaginary, prec_im);
        (Self { real, imaginary }, o_re, o_im)
    }

    /// Converts a [`ComplexBigExponentFloat`] to a [`ComplexFloat`], rounding each part to the
    /// nearest value: the real part to `prec_re` bits, and the imaginary part to `prec_im` bits.
    /// The [`ComplexBigExponentFloat`] is taken by reference. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the result are less than, equal to, or
    /// greater than those of the original value.
    ///
    /// A part that is NaN, infinite, or zero is converted exactly. Overflow and underflow are
    /// handled, for each part, as in [`Float::from_big_exponent_float_prec_ref`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the complexities of the parts of `x`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use malachite_float::{BigExponentFloat, ComplexBigExponentFloat, ComplexFloat};
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat {
    ///     real: BigExponentFloat::from(1.75),
    ///     imaginary: BigExponentFloat::from(-1.25),
    /// };
    /// let (z, o_re, o_im) = ComplexFloat::from_complex_big_exponent_float_prec_ref(&x, 2, 1);
    /// assert_eq!(z.real.to_string(), "2.0");
    /// assert_eq!(z.imaginary.to_string(), "-1.0");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    pub fn from_complex_big_exponent_float_prec_ref(
        x: &ComplexBigExponentFloat,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        let (real, o_re) = Float::from_big_exponent_float_prec_ref(&x.real, prec_re);
        let (imaginary, o_im) = Float::from_big_exponent_float_prec_ref(&x.imaginary, prec_im);
        (Self { real, imaginary }, o_re, o_im)
    }
}
