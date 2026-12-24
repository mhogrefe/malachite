// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::conversion::from_rational::BigExponentFloatFromRationalError;
use crate::{BigExponentFloat, ComplexBigExponentFloat};
use malachite_base::num::basic::traits::Zero;
use malachite_base::num::conversion::traits::ConvertibleFrom;
use malachite_q::Rational;

impl TryFrom<Rational> for ComplexBigExponentFloat {
    type Error = BigExponentFloatFromRationalError;

    /// Converts a [`Rational`] to a [`ComplexBigExponentFloat`], taking the [`Rational`] by value.
    ///
    /// The value becomes the real part, and the imaginary part is zero. An error is returned if the
    /// value is not a dyadic rational.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::Rational;
    ///
    /// let x = Rational::from_signeds(-3, 2);
    /// let z = ComplexBigExponentFloat::try_from(x).unwrap();
    /// assert_eq!(z.real.to_string(), "-1.5");
    /// assert_eq!(z.imaginary.to_string(), "0.0");
    ///
    /// assert!(ComplexBigExponentFloat::try_from(Rational::from_signeds(1, 3)).is_err());
    /// ```
    fn try_from(x: Rational) -> Result<Self, Self::Error> {
        Ok(Self {
            real: BigExponentFloat::try_from(x)?,
            imaginary: BigExponentFloat::ZERO,
        })
    }
}

impl TryFrom<&Rational> for ComplexBigExponentFloat {
    type Error = BigExponentFloatFromRationalError;

    /// Converts a [`Rational`] to a [`ComplexBigExponentFloat`], taking the [`Rational`] by
    /// reference.
    ///
    /// The value becomes the real part, and the imaginary part is zero. An error is returned if the
    /// value is not a dyadic rational.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::Rational;
    ///
    /// let x = Rational::from_signeds(-3, 2);
    /// let z = ComplexBigExponentFloat::try_from(&x).unwrap();
    /// assert_eq!(z.real.to_string(), "-1.5");
    /// assert_eq!(z.imaginary.to_string(), "0.0");
    ///
    /// assert!(ComplexBigExponentFloat::try_from(&Rational::from_signeds(1, 3)).is_err());
    /// ```
    fn try_from(x: &Rational) -> Result<Self, Self::Error> {
        Ok(Self {
            real: BigExponentFloat::try_from(x)?,
            imaginary: BigExponentFloat::ZERO,
        })
    }
}

impl ConvertibleFrom<&Rational> for ComplexBigExponentFloat {
    /// Determines whether a [`Rational`] can be converted exactly to a [`ComplexBigExponentFloat`],
    /// taking the [`Rational`] by reference.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::Rational;
    ///
    /// let x = Rational::from_signeds(-3, 2);
    /// assert_eq!(ComplexBigExponentFloat::convertible_from(&x), true);
    ///
    /// let x = Rational::from_signeds(1, 3);
    /// assert_eq!(ComplexBigExponentFloat::convertible_from(&x), false);
    /// ```
    #[inline]
    fn convertible_from(x: &Rational) -> bool {
        BigExponentFloat::convertible_from(x)
    }
}
