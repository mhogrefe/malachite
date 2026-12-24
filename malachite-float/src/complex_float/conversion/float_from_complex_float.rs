// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::{ComplexFloat, Float};
use malachite_base::num::conversion::traits::ConvertibleFrom;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FloatFromComplexFloatError;

impl TryFrom<ComplexFloat> for Float {
    type Error = FloatFromComplexFloatError;

    /// Converts a [`ComplexFloat`] to a [`Float`], taking the [`ComplexFloat`] by value. An error
    /// is returned if the imaginary part is not zero.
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
    /// use malachite_float::{ComplexFloat, Float};
    ///
    /// let z = ComplexFloat::from_str("-1.5").unwrap();
    /// assert_eq!(Float::try_from(z).unwrap().to_string(), "-1.5");
    ///
    /// assert!(Float::try_from(ComplexFloat::I).is_err());
    /// ```
    fn try_from(x: ComplexFloat) -> Result<Self, Self::Error> {
        if x.imaginary == 0u32 {
            Ok(x.real)
        } else {
            Err(FloatFromComplexFloatError)
        }
    }
}

impl TryFrom<&ComplexFloat> for Float {
    type Error = FloatFromComplexFloatError;

    /// Converts a [`ComplexFloat`] to a [`Float`], taking the [`ComplexFloat`] by reference. An
    /// error is returned if the imaginary part is not zero.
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
    /// use malachite_float::{ComplexFloat, Float};
    ///
    /// let z = ComplexFloat::from_str("-1.5").unwrap();
    /// assert_eq!(Float::try_from(&z).unwrap().to_string(), "-1.5");
    ///
    /// assert!(Float::try_from(&ComplexFloat::I).is_err());
    /// ```
    fn try_from(x: &ComplexFloat) -> Result<Self, Self::Error> {
        if x.imaginary == 0u32 {
            Ok(x.real.clone())
        } else {
            Err(FloatFromComplexFloatError)
        }
    }
}

impl ConvertibleFrom<&ComplexFloat> for Float {
    /// Determines whether a [`ComplexFloat`] can be converted to a [`Float`], taking the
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
    /// use malachite_float::{ComplexFloat, Float};
    ///
    /// assert_eq!(
    ///     Float::convertible_from(&ComplexFloat::from_str("-1.5").unwrap()),
    ///     true
    /// );
    /// assert_eq!(Float::convertible_from(&ComplexFloat::I), false);
    /// ```
    #[inline]
    fn convertible_from(x: &ComplexFloat) -> bool {
        x.imaginary == 0u32
    }
}
