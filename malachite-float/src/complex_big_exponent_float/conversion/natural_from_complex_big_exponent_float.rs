// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::ComplexBigExponentFloat;
use crate::complex_float::conversion::natural_from_complex_float::NaturalFromComplexFloatError;
use malachite_base::num::conversion::traits::ConvertibleFrom;
use malachite_nz::natural::Natural;

impl TryFrom<ComplexBigExponentFloat> for Natural {
    type Error = NaturalFromComplexFloatError;

    /// Converts a [`ComplexBigExponentFloat`] to a [`Natural`], taking the
    /// [`ComplexBigExponentFloat`] by value. An error is returned if the value is not a
    /// non-negative integer.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the number of significant bits of
    /// the real part of `x` or the absolute value of its exponent, whichever is larger.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::basic::traits::I;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_nz::natural::Natural;
    ///
    /// let z = ComplexBigExponentFloat::from_str("123.0").unwrap();
    /// assert_eq!(Natural::try_from(z).unwrap().to_string(), "123");
    ///
    /// assert!(Natural::try_from(ComplexBigExponentFloat::I).is_err());
    /// ```
    fn try_from(x: ComplexBigExponentFloat) -> Result<Self, Self::Error> {
        if x.imaginary == 0u32 {
            Self::try_from(x.real).map_err(|_| NaturalFromComplexFloatError)
        } else {
            Err(NaturalFromComplexFloatError)
        }
    }
}

impl TryFrom<&ComplexBigExponentFloat> for Natural {
    type Error = NaturalFromComplexFloatError;

    /// Converts a [`ComplexBigExponentFloat`] to a [`Natural`], taking the
    /// [`ComplexBigExponentFloat`] by reference. An error is returned if the value is not a
    /// non-negative integer.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the number of significant bits of
    /// the real part of `x` or the absolute value of its exponent, whichever is larger.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::basic::traits::I;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_nz::natural::Natural;
    ///
    /// let z = ComplexBigExponentFloat::from_str("123.0").unwrap();
    /// assert_eq!(Natural::try_from(&z).unwrap().to_string(), "123");
    ///
    /// assert!(Natural::try_from(&ComplexBigExponentFloat::I).is_err());
    /// ```
    fn try_from(x: &ComplexBigExponentFloat) -> Result<Self, Self::Error> {
        if x.imaginary == 0u32 {
            Self::try_from(&x.real).map_err(|_| NaturalFromComplexFloatError)
        } else {
            Err(NaturalFromComplexFloatError)
        }
    }
}

impl ConvertibleFrom<&ComplexBigExponentFloat> for Natural {
    /// Determines whether a [`ComplexBigExponentFloat`] can be converted to a [`Natural`], taking
    /// the [`ComplexBigExponentFloat`] by reference.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_nz::natural::Natural;
    ///
    /// assert_eq!(
    ///     Natural::convertible_from(&ComplexBigExponentFloat::from_str("123.0").unwrap()),
    ///     true
    /// );
    /// assert_eq!(
    ///     Natural::convertible_from(&ComplexBigExponentFloat::I),
    ///     false
    /// );
    /// ```
    #[inline]
    fn convertible_from(x: &ComplexBigExponentFloat) -> bool {
        x.imaginary == 0u32 && Self::convertible_from(&x.real)
    }
}
