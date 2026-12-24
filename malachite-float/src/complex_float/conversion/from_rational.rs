// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::{ComplexFloat, Float};
use malachite_base::num::basic::traits::Zero;
use malachite_base::num::conversion::traits::ConvertibleFrom;
use malachite_q::Rational;
use malachite_q::rational::conversion::primitive_float_from_rational::FloatConversionError;

impl TryFrom<Rational> for ComplexFloat {
    type Error = FloatConversionError;

    /// Converts a [`Rational`] to a [`ComplexFloat`], taking the [`Rational`] by value.
    ///
    /// The value becomes the real part, and the imaginary part is zero. An error is returned if the
    /// value is not a dyadic rational, or is too large or too small in absolute value for a
    /// [`Float`].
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
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::Rational;
    ///
    /// let x = Rational::from_str("-3/2").unwrap();
    /// let z = ComplexFloat::try_from(x).unwrap();
    /// assert_eq!(z.to_string(), "-1.5");
    ///
    /// assert!(ComplexFloat::try_from(Rational::from_str("1/3").unwrap()).is_err());
    /// ```
    fn try_from(x: Rational) -> Result<Self, Self::Error> {
        Ok(Self {
            real: Float::try_from(x)?,
            imaginary: Float::ZERO,
        })
    }
}

impl TryFrom<&Rational> for ComplexFloat {
    type Error = FloatConversionError;

    /// Converts a [`Rational`] to a [`ComplexFloat`], taking the [`Rational`] by reference.
    ///
    /// The value becomes the real part, and the imaginary part is zero. An error is returned if the
    /// value is not a dyadic rational, or is too large or too small in absolute value for a
    /// [`Float`].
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
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::Rational;
    ///
    /// let x = Rational::from_str("-3/2").unwrap();
    /// let z = ComplexFloat::try_from(&x).unwrap();
    /// assert_eq!(z.to_string(), "-1.5");
    ///
    /// assert!(ComplexFloat::try_from(&Rational::from_str("1/3").unwrap()).is_err());
    /// ```
    fn try_from(x: &Rational) -> Result<Self, Self::Error> {
        Ok(Self {
            real: Float::try_from(x)?,
            imaginary: Float::ZERO,
        })
    }
}

impl ConvertibleFrom<&Rational> for ComplexFloat {
    /// Determines whether a [`Rational`] can be converted exactly to a [`ComplexFloat`], taking the
    /// [`Rational`] by reference.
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
    /// use core::str::FromStr;
    /// use malachite_base::num::conversion::traits::ConvertibleFrom;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::Rational;
    ///
    /// let x = Rational::from_str("-3/2").unwrap();
    /// assert_eq!(ComplexFloat::convertible_from(&x), true);
    ///
    /// let x = Rational::from_str("1/3").unwrap();
    /// assert_eq!(ComplexFloat::convertible_from(&x), false);
    /// ```
    #[inline]
    fn convertible_from(x: &Rational) -> bool {
        Float::convertible_from(x)
    }
}
