// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::ComplexBigExponentFloat;
use malachite_base::num::arithmetic::traits::IsPowerOf2;

impl IsPowerOf2 for ComplexBigExponentFloat {
    /// Determines whether a [`ComplexBigExponentFloat`] is an integer power of 2.
    ///
    /// Only purely real, positive values qualify; in particular, $i$ and its multiples are not
    /// powers of 2. Values with a NaN or infinite part, and zero, are not powers of 2 either.
    ///
    /// $f(z) = (\exists n \in \Z : 2^n = z)$.
    ///
    /// # Worst-case complexity
    /// Constant time and additional memory.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::IsPowerOf2;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// assert_eq!(
    ///     ComplexBigExponentFloat::from_str("8.0")
    ///         .unwrap()
    ///         .is_power_of_2(),
    ///     true
    /// );
    /// assert_eq!(
    ///     ComplexBigExponentFloat::from_str("0.125")
    ///         .unwrap()
    ///         .is_power_of_2(),
    ///     true
    /// );
    /// assert_eq!(
    ///     ComplexBigExponentFloat::from_str("-8.0")
    ///         .unwrap()
    ///         .is_power_of_2(),
    ///     false
    /// );
    /// assert_eq!(
    ///     ComplexBigExponentFloat::from_str("3.0")
    ///         .unwrap()
    ///         .is_power_of_2(),
    ///     false
    /// );
    /// assert_eq!(
    ///     ComplexBigExponentFloat::from_str("8.0i")
    ///         .unwrap()
    ///         .is_power_of_2(),
    ///     false
    /// );
    /// assert_eq!(
    ///     ComplexBigExponentFloat::from_str("8.0+8.0i")
    ///         .unwrap()
    ///         .is_power_of_2(),
    ///     false
    /// );
    /// assert_eq!(
    ///     ComplexBigExponentFloat::from_str("0.0")
    ///         .unwrap()
    ///         .is_power_of_2(),
    ///     false
    /// );
    /// assert_eq!(
    ///     ComplexBigExponentFloat::from_str("Infinity")
    ///         .unwrap()
    ///         .is_power_of_2(),
    ///     false
    /// );
    /// ```
    #[inline]
    fn is_power_of_2(&self) -> bool {
        self.imaginary == 0u32 && self.real.is_power_of_2()
    }
}
