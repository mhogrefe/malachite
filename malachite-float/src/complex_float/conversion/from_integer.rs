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
use malachite_nz::integer::Integer;
use malachite_q::rational::conversion::primitive_float_from_rational::FloatConversionError;

impl TryFrom<Integer> for ComplexFloat {
    type Error = FloatConversionError;

    /// Converts an [`Integer`] to a [`ComplexFloat`], taking the [`Integer`] by value.
    ///
    /// The value becomes the real part, and the imaginary part is zero. An error is returned if the
    /// value is too large for a [`Float`].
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
    /// use malachite_nz::integer::Integer;
    ///
    /// let x = Integer::from_str("-123").unwrap();
    /// let z = ComplexFloat::try_from(x).unwrap();
    /// assert_eq!(z.to_string(), "-123.0");
    /// ```
    fn try_from(x: Integer) -> Result<Self, Self::Error> {
        Ok(Self {
            real: Float::try_from(x)?,
            imaginary: Float::ZERO,
        })
    }
}

impl TryFrom<&Integer> for ComplexFloat {
    type Error = FloatConversionError;

    /// Converts an [`Integer`] to a [`ComplexFloat`], taking the [`Integer`] by reference.
    ///
    /// The value becomes the real part, and the imaginary part is zero. An error is returned if the
    /// value is too large for a [`Float`].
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
    /// use malachite_nz::integer::Integer;
    ///
    /// let x = Integer::from_str("-123").unwrap();
    /// let z = ComplexFloat::try_from(&x).unwrap();
    /// assert_eq!(z.to_string(), "-123.0");
    /// ```
    fn try_from(x: &Integer) -> Result<Self, Self::Error> {
        Ok(Self {
            real: Float::try_from(x)?,
            imaginary: Float::ZERO,
        })
    }
}

impl ConvertibleFrom<&Integer> for ComplexFloat {
    /// Determines whether an [`Integer`] can be converted exactly to a [`ComplexFloat`], taking the
    /// [`Integer`] by reference.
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
    /// use malachite_nz::integer::Integer;
    ///
    /// let x = Integer::from_str("-123").unwrap();
    /// assert_eq!(ComplexFloat::convertible_from(&x), true);
    /// ```
    #[inline]
    fn convertible_from(x: &Integer) -> bool {
        Float::convertible_from(x)
    }
}
