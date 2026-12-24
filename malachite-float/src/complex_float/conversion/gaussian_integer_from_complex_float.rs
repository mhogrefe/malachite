// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::ComplexFloat;
use malachite_base::num::conversion::traits::ConvertibleFrom;
use malachite_nz::gaussian_integer::GaussianInteger;
use malachite_nz::integer::Integer;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct GaussianIntegerFromComplexFloatError;

impl TryFrom<ComplexFloat> for GaussianInteger {
    type Error = GaussianIntegerFromComplexFloatError;

    /// Converts a [`ComplexFloat`] to a [`GaussianInteger`], taking the [`ComplexFloat`] by value.
    /// An error is returned if the parts are not both integers.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum, over the parts of `x`,
    /// of the number of significant bits and the absolute value of the exponent.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use malachite_nz::gaussian_integer::GaussianInteger;
    ///
    /// let z = ComplexFloat::from_str("2.0-3.0i").unwrap();
    /// assert_eq!(GaussianInteger::try_from(z).unwrap().to_string(), "2-3i");
    ///
    /// assert!(GaussianInteger::try_from(ComplexFloat::from_str("1.5").unwrap()).is_err());
    /// ```
    fn try_from(x: ComplexFloat) -> Result<Self, Self::Error> {
        let real = Integer::try_from(x.real).map_err(|_| GaussianIntegerFromComplexFloatError)?;
        let imaginary =
            Integer::try_from(x.imaginary).map_err(|_| GaussianIntegerFromComplexFloatError)?;
        Ok(Self { real, imaginary })
    }
}

impl TryFrom<&ComplexFloat> for GaussianInteger {
    type Error = GaussianIntegerFromComplexFloatError;

    /// Converts a [`ComplexFloat`] to a [`GaussianInteger`], taking the [`ComplexFloat`] by
    /// reference. An error is returned if the parts are not both integers.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum, over the parts of `x`,
    /// of the number of significant bits and the absolute value of the exponent.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use malachite_nz::gaussian_integer::GaussianInteger;
    ///
    /// let z = ComplexFloat::from_str("2.0-3.0i").unwrap();
    /// assert_eq!(GaussianInteger::try_from(&z).unwrap().to_string(), "2-3i");
    ///
    /// assert!(GaussianInteger::try_from(&ComplexFloat::from_str("1.5").unwrap()).is_err());
    /// ```
    fn try_from(x: &ComplexFloat) -> Result<Self, Self::Error> {
        let real = Integer::try_from(&x.real).map_err(|_| GaussianIntegerFromComplexFloatError)?;
        let imaginary =
            Integer::try_from(&x.imaginary).map_err(|_| GaussianIntegerFromComplexFloatError)?;
        Ok(Self { real, imaginary })
    }
}

impl ConvertibleFrom<&ComplexFloat> for GaussianInteger {
    /// Determines whether a [`ComplexFloat`] can be converted to a [`GaussianInteger`], taking the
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
    /// use malachite_base::num::conversion::traits::ConvertibleFrom;
    /// use malachite_float::ComplexFloat;
    /// use malachite_nz::gaussian_integer::GaussianInteger;
    ///
    /// assert_eq!(
    ///     GaussianInteger::convertible_from(&ComplexFloat::from_str("2.0-3.0i").unwrap()),
    ///     true
    /// );
    /// assert_eq!(
    ///     GaussianInteger::convertible_from(&ComplexFloat::from_str("1.5").unwrap()),
    ///     false
    /// );
    /// ```
    #[inline]
    fn convertible_from(x: &ComplexFloat) -> bool {
        Integer::convertible_from(&x.real) && Integer::convertible_from(&x.imaginary)
    }
}
