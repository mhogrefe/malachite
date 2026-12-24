// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::ComplexBigExponentFloat;
use crate::complex_float::conversion::gaussian_rational_from_complex_float::*;
use malachite_base::num::conversion::traits::ConvertibleFrom;
use malachite_q::Rational;
use malachite_q::gaussian_rational::GaussianRational;

impl TryFrom<ComplexBigExponentFloat> for GaussianRational {
    type Error = GaussianRationalFromComplexFloatError;

    /// Converts a [`ComplexBigExponentFloat`] to a [`GaussianRational`], taking the
    /// [`ComplexBigExponentFloat`] by value. An error is returned if the parts are not both finite.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum, over the parts of `x`,
    /// of the number of significant bits and the absolute value of the exponent.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::basic::traits::NaN;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    ///
    /// let z = ComplexBigExponentFloat::from_str("0.5-0.75i").unwrap();
    /// assert_eq!(
    ///     GaussianRational::try_from(z).unwrap().to_string(),
    ///     "1/2-3i/4"
    /// );
    ///
    /// assert!(GaussianRational::try_from(ComplexBigExponentFloat::NAN).is_err());
    /// ```
    fn try_from(x: ComplexBigExponentFloat) -> Result<Self, Self::Error> {
        let real = Rational::try_from(x.real).map_err(|_| GaussianRationalFromComplexFloatError)?;
        let imaginary =
            Rational::try_from(x.imaginary).map_err(|_| GaussianRationalFromComplexFloatError)?;
        Ok(Self::from_real_and_imaginary(real, imaginary))
    }
}

impl TryFrom<&ComplexBigExponentFloat> for GaussianRational {
    type Error = GaussianRationalFromComplexFloatError;

    /// Converts a [`ComplexBigExponentFloat`] to a [`GaussianRational`], taking the
    /// [`ComplexBigExponentFloat`] by reference. An error is returned if the parts are not both
    /// finite.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum, over the parts of `x`,
    /// of the number of significant bits and the absolute value of the exponent.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::basic::traits::NaN;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    ///
    /// let z = ComplexBigExponentFloat::from_str("0.5-0.75i").unwrap();
    /// assert_eq!(
    ///     GaussianRational::try_from(&z).unwrap().to_string(),
    ///     "1/2-3i/4"
    /// );
    ///
    /// assert!(GaussianRational::try_from(&ComplexBigExponentFloat::NAN).is_err());
    /// ```
    fn try_from(x: &ComplexBigExponentFloat) -> Result<Self, Self::Error> {
        let real =
            Rational::try_from(&x.real).map_err(|_| GaussianRationalFromComplexFloatError)?;
        let imaginary =
            Rational::try_from(&x.imaginary).map_err(|_| GaussianRationalFromComplexFloatError)?;
        Ok(Self::from_real_and_imaginary(real, imaginary))
    }
}

impl ConvertibleFrom<&ComplexBigExponentFloat> for GaussianRational {
    /// Determines whether a [`ComplexBigExponentFloat`] can be converted to a [`GaussianRational`],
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
    /// use malachite_base::num::basic::traits::NaN;
    /// use malachite_base::num::conversion::traits::ConvertibleFrom;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    ///
    /// assert_eq!(
    ///     GaussianRational::convertible_from(
    ///         &ComplexBigExponentFloat::from_str("0.5-0.75i").unwrap()
    ///     ),
    ///     true
    /// );
    /// assert_eq!(
    ///     GaussianRational::convertible_from(&ComplexBigExponentFloat::NAN),
    ///     false
    /// );
    /// ```
    #[inline]
    fn convertible_from(x: &ComplexBigExponentFloat) -> bool {
        Rational::convertible_from(&x.real) && Rational::convertible_from(&x.imaginary)
    }
}
