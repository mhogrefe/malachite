// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::ComplexBigExponentFloat;
use malachite_base::num::arithmetic::traits::IsUnit;

impl IsUnit for ComplexBigExponentFloat {
    /// Determines whether a [`ComplexBigExponentFloat`] is a unit: whether it is finite and
    /// nonzero, so that it has a multiplicative inverse. Values with a NaN or infinite part are not
    /// units.
    ///
    /// # Worst-case complexity
    /// Constant time and additional memory.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::IsUnit;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// assert_eq!(
    ///     ComplexBigExponentFloat::from_str("1.5-2.0i")
    ///         .unwrap()
    ///         .is_unit(),
    ///     true
    /// );
    /// assert_eq!(
    ///     ComplexBigExponentFloat::from_str("1.0i").unwrap().is_unit(),
    ///     true
    /// );
    /// assert_eq!(
    ///     ComplexBigExponentFloat::from_str("0.0").unwrap().is_unit(),
    ///     false
    /// );
    /// assert_eq!(
    ///     ComplexBigExponentFloat::from_str("Infinity")
    ///         .unwrap()
    ///         .is_unit(),
    ///     false
    /// );
    /// assert_eq!(
    ///     ComplexBigExponentFloat::from_str("1.0+NaN*i")
    ///         .unwrap()
    ///         .is_unit(),
    ///     false
    /// );
    /// ```
    #[inline]
    fn is_unit(&self) -> bool {
        self.real.is_finite() && self.imaginary.is_finite() && *self != 0u32
    }
}
