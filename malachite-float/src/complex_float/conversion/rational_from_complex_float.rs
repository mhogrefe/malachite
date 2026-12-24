// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::ComplexFloat;
use malachite_base::num::conversion::traits::ConvertibleFrom;
use malachite_q::Rational;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RationalFromComplexFloatError;

impl TryFrom<ComplexFloat> for Rational {
    type Error = RationalFromComplexFloatError;

    /// Converts a [`ComplexFloat`] to a [`Rational`], taking the [`ComplexFloat`] by value. An
    /// error is returned if the value is not a finite real number.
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
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::Rational;
    ///
    /// let z = ComplexFloat::from_str("-1.5").unwrap();
    /// assert_eq!(Rational::try_from(z).unwrap().to_string(), "-3/2");
    ///
    /// assert!(Rational::try_from(ComplexFloat::I).is_err());
    /// ```
    fn try_from(x: ComplexFloat) -> Result<Self, Self::Error> {
        if x.imaginary == 0u32 {
            Self::try_from(x.real).map_err(|_| RationalFromComplexFloatError)
        } else {
            Err(RationalFromComplexFloatError)
        }
    }
}

impl TryFrom<&ComplexFloat> for Rational {
    type Error = RationalFromComplexFloatError;

    /// Converts a [`ComplexFloat`] to a [`Rational`], taking the [`ComplexFloat`] by reference. An
    /// error is returned if the value is not a finite real number.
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
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::Rational;
    ///
    /// let z = ComplexFloat::from_str("-1.5").unwrap();
    /// assert_eq!(Rational::try_from(&z).unwrap().to_string(), "-3/2");
    ///
    /// assert!(Rational::try_from(&ComplexFloat::I).is_err());
    /// ```
    fn try_from(x: &ComplexFloat) -> Result<Self, Self::Error> {
        if x.imaginary == 0u32 {
            Self::try_from(&x.real).map_err(|_| RationalFromComplexFloatError)
        } else {
            Err(RationalFromComplexFloatError)
        }
    }
}

impl ConvertibleFrom<&ComplexFloat> for Rational {
    /// Determines whether a [`ComplexFloat`] can be converted to a [`Rational`], taking the
    /// [`ComplexFloat`] by reference.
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
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::Rational;
    ///
    /// assert_eq!(
    ///     Rational::convertible_from(&ComplexFloat::from_str("-1.5").unwrap()),
    ///     true
    /// );
    /// assert_eq!(Rational::convertible_from(&ComplexFloat::I), false);
    /// ```
    #[inline]
    fn convertible_from(x: &ComplexFloat) -> bool {
        x.imaginary == 0u32 && Self::convertible_from(&x.real)
    }
}
