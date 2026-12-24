// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::complex_float::conversion::big_exponent_float_from_complex_float::*;
use crate::{BigExponentFloat, ComplexBigExponentFloat};
use malachite_base::num::conversion::traits::ConvertibleFrom;

impl TryFrom<ComplexBigExponentFloat> for BigExponentFloat {
    type Error = BigExponentFloatFromComplexFloatError;

    /// Converts a [`ComplexBigExponentFloat`] to a [`BigExponentFloat`], taking the
    /// [`ComplexBigExponentFloat`] by value. An error is returned if the imaginary part is not
    /// zero.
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
    /// use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};
    ///
    /// let z = ComplexBigExponentFloat::from_str("-1.5").unwrap();
    /// assert_eq!(BigExponentFloat::try_from(z).unwrap().to_string(), "-1.5");
    ///
    /// assert!(BigExponentFloat::try_from(ComplexBigExponentFloat::I).is_err());
    /// ```
    fn try_from(x: ComplexBigExponentFloat) -> Result<Self, Self::Error> {
        if x.imaginary == 0u32 {
            Ok(x.real)
        } else {
            Err(BigExponentFloatFromComplexFloatError)
        }
    }
}

impl TryFrom<&ComplexBigExponentFloat> for BigExponentFloat {
    type Error = BigExponentFloatFromComplexFloatError;

    /// Converts a [`ComplexBigExponentFloat`] to a [`BigExponentFloat`], taking the
    /// [`ComplexBigExponentFloat`] by reference. An error is returned if the imaginary part is not
    /// zero.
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
    /// use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};
    ///
    /// let z = ComplexBigExponentFloat::from_str("-1.5").unwrap();
    /// assert_eq!(BigExponentFloat::try_from(&z).unwrap().to_string(), "-1.5");
    ///
    /// assert!(BigExponentFloat::try_from(&ComplexBigExponentFloat::I).is_err());
    /// ```
    fn try_from(x: &ComplexBigExponentFloat) -> Result<Self, Self::Error> {
        if x.imaginary == 0u32 {
            Ok(x.real.clone())
        } else {
            Err(BigExponentFloatFromComplexFloatError)
        }
    }
}

impl ConvertibleFrom<&ComplexBigExponentFloat> for BigExponentFloat {
    /// Determines whether a [`ComplexBigExponentFloat`] can be converted to a [`BigExponentFloat`],
    /// taking the [`ComplexBigExponentFloat`] by reference.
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
    /// use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};
    ///
    /// assert_eq!(
    ///     BigExponentFloat::convertible_from(&ComplexBigExponentFloat::from_str("-1.5").unwrap()),
    ///     true
    /// );
    /// assert_eq!(
    ///     BigExponentFloat::convertible_from(&ComplexBigExponentFloat::I),
    ///     false
    /// );
    /// ```
    #[inline]
    fn convertible_from(x: &ComplexBigExponentFloat) -> bool {
        x.imaginary == 0u32
    }
}
