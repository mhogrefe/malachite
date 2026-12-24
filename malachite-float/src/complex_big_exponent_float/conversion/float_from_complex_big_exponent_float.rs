// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::complex_float::conversion::float_from_complex_float::FloatFromComplexFloatError;
use crate::{ComplexBigExponentFloat, Float};
use malachite_base::num::conversion::traits::ConvertibleFrom;

impl TryFrom<ComplexBigExponentFloat> for Float {
    type Error = FloatFromComplexFloatError;

    /// Converts a [`ComplexBigExponentFloat`] to a [`Float`], taking the
    /// [`ComplexBigExponentFloat`] by value. An error is returned if the imaginary part is not
    /// zero, or if the real part is too large or too small in absolute value for a [`Float`].
    ///
    /// When the imaginary part is zero, the result is the real part, which may be NaN or infinite.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the number of significant bits of
    /// the real part of `x`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::basic::traits::I;
    /// use malachite_float::{ComplexBigExponentFloat, Float};
    ///
    /// let z = ComplexBigExponentFloat::from_str("-1.5").unwrap();
    /// assert_eq!(Float::try_from(z).unwrap().to_string(), "-1.5");
    ///
    /// assert!(Float::try_from(ComplexBigExponentFloat::I).is_err());
    /// ```
    fn try_from(x: ComplexBigExponentFloat) -> Result<Self, Self::Error> {
        if x.imaginary == 0u32 {
            Self::try_from(x.real).map_err(|_| FloatFromComplexFloatError)
        } else {
            Err(FloatFromComplexFloatError)
        }
    }
}

impl TryFrom<&ComplexBigExponentFloat> for Float {
    type Error = FloatFromComplexFloatError;

    /// Converts a [`ComplexBigExponentFloat`] to a [`Float`], taking the
    /// [`ComplexBigExponentFloat`] by reference. An error is returned if the imaginary part is not
    /// zero, or if the real part is too large or too small in absolute value for a [`Float`].
    ///
    /// When the imaginary part is zero, the result is the real part, which may be NaN or infinite.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the number of significant bits of
    /// the real part of `x`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::basic::traits::I;
    /// use malachite_float::{ComplexBigExponentFloat, Float};
    ///
    /// let z = ComplexBigExponentFloat::from_str("-1.5").unwrap();
    /// assert_eq!(Float::try_from(&z).unwrap().to_string(), "-1.5");
    ///
    /// assert!(Float::try_from(&ComplexBigExponentFloat::I).is_err());
    /// ```
    fn try_from(x: &ComplexBigExponentFloat) -> Result<Self, Self::Error> {
        if x.imaginary == 0u32 {
            Self::try_from(&x.real).map_err(|_| FloatFromComplexFloatError)
        } else {
            Err(FloatFromComplexFloatError)
        }
    }
}

impl ConvertibleFrom<&ComplexBigExponentFloat> for Float {
    /// Determines whether a [`ComplexBigExponentFloat`] can be converted to a [`Float`], taking the
    /// [`ComplexBigExponentFloat`] by reference.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(1)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the parts of `x`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::basic::traits::I;
    /// use malachite_base::num::conversion::traits::ConvertibleFrom;
    /// use malachite_float::{ComplexBigExponentFloat, Float};
    ///
    /// assert_eq!(
    ///     Float::convertible_from(&ComplexBigExponentFloat::from_str("-1.5").unwrap()),
    ///     true
    /// );
    /// assert_eq!(Float::convertible_from(&ComplexBigExponentFloat::I), false);
    /// ```
    #[inline]
    fn convertible_from(x: &ComplexBigExponentFloat) -> bool {
        x.imaginary == 0u32 && Self::convertible_from(&x.real)
    }
}
