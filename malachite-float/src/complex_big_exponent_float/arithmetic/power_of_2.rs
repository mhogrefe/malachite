// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::{BigExponentFloat, ComplexBigExponentFloat};
use malachite_base::num::arithmetic::traits::PowerOf2;

impl PowerOf2<u64> for ComplexBigExponentFloat {
    /// Raises 2 to an integer power.
    ///
    /// $f(k) = 2^k$.
    ///
    /// The result is real: its imaginary part is zero. This never overflows.
    ///
    /// # Worst-case complexity
    /// Constant time and additional memory.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::arithmetic::traits::PowerOf2;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// assert_eq!(ComplexBigExponentFloat::power_of_2(0u64).to_string(), "1.0");
    /// assert_eq!(ComplexBigExponentFloat::power_of_2(3u64).to_string(), "8.0");
    /// assert_eq!(
    ///     ComplexBigExponentFloat::power_of_2(100u64).to_string(),
    ///     "1.3e30"
    /// );
    /// ```
    #[inline]
    fn power_of_2(pow: u64) -> Self {
        Self::from(BigExponentFloat::power_of_2(pow))
    }
}

impl PowerOf2<i64> for ComplexBigExponentFloat {
    /// Raises 2 to an integer power.
    ///
    /// $f(k) = 2^k$.
    ///
    /// The result is real: its imaginary part is zero. This never overflows or underflows.
    ///
    /// # Worst-case complexity
    /// Constant time and additional memory.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::arithmetic::traits::PowerOf2;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// assert_eq!(ComplexBigExponentFloat::power_of_2(0i64).to_string(), "1.0");
    /// assert_eq!(ComplexBigExponentFloat::power_of_2(3i64).to_string(), "8.0");
    /// assert_eq!(
    ///     ComplexBigExponentFloat::power_of_2(100i64).to_string(),
    ///     "1.3e30"
    /// );
    /// assert_eq!(
    ///     ComplexBigExponentFloat::power_of_2(-3i64).to_string(),
    ///     "0.12"
    /// );
    /// assert_eq!(
    ///     ComplexBigExponentFloat::power_of_2(-100i64).to_string(),
    ///     "7.9e-31"
    /// );
    /// ```
    #[inline]
    fn power_of_2(pow: i64) -> Self {
        Self::from(BigExponentFloat::power_of_2(pow))
    }
}
