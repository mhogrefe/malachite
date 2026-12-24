// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::{BigExponentFloat, ComplexFloat, Float};
use malachite_base::num::basic::traits::Zero;
use malachite_base::num::conversion::traits::ConvertibleFrom;
use malachite_q::rational::conversion::primitive_float_from_rational::FloatConversionError;

impl TryFrom<BigExponentFloat> for ComplexFloat {
    type Error = FloatConversionError;

    /// Converts a [`BigExponentFloat`] to a [`ComplexFloat`], taking the [`BigExponentFloat`] by
    /// value.
    ///
    /// The value becomes the real part, and the imaginary part is zero. An error is returned if the
    /// value is too large or too small in absolute value for a [`Float`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `x.complexity()`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::{BigExponentFloat, ComplexFloat};
    ///
    /// let x = BigExponentFloat::from_str("1.5").unwrap();
    /// let z = ComplexFloat::try_from(x).unwrap();
    /// assert_eq!(z.to_string(), "1.5");
    /// ```
    fn try_from(x: BigExponentFloat) -> Result<Self, Self::Error> {
        Ok(Self {
            real: Float::try_from(x)?,
            imaginary: Float::ZERO,
        })
    }
}

impl TryFrom<&BigExponentFloat> for ComplexFloat {
    type Error = FloatConversionError;

    /// Converts a [`BigExponentFloat`] to a [`ComplexFloat`], taking the [`BigExponentFloat`] by
    /// reference.
    ///
    /// The value becomes the real part, and the imaginary part is zero. An error is returned if the
    /// value is too large or too small in absolute value for a [`Float`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `x.complexity()`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::{BigExponentFloat, ComplexFloat};
    ///
    /// let x = BigExponentFloat::from_str("1.5").unwrap();
    /// let z = ComplexFloat::try_from(&x).unwrap();
    /// assert_eq!(z.to_string(), "1.5");
    /// ```
    fn try_from(x: &BigExponentFloat) -> Result<Self, Self::Error> {
        Ok(Self {
            real: Float::try_from(x)?,
            imaginary: Float::ZERO,
        })
    }
}

impl ConvertibleFrom<&BigExponentFloat> for ComplexFloat {
    /// Determines whether a [`BigExponentFloat`] can be converted exactly to a [`ComplexFloat`],
    /// taking the [`BigExponentFloat`] by reference.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `x.complexity()`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::conversion::traits::ConvertibleFrom;
    /// use malachite_float::{BigExponentFloat, ComplexFloat};
    ///
    /// let x = BigExponentFloat::from_str("1.5").unwrap();
    /// assert_eq!(ComplexFloat::convertible_from(&x), true);
    /// ```
    #[inline]
    fn convertible_from(x: &BigExponentFloat) -> bool {
        Float::convertible_from(x)
    }
}
