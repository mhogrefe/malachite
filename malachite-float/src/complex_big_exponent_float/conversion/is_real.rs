// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::ComplexBigExponentFloat;
use malachite_base::num::conversion::traits::IsReal;

impl IsReal for &ComplexBigExponentFloat {
    /// Determines whether a [`ComplexBigExponentFloat`] is a real number: whether its imaginary
    /// part is zero and its real part is finite. NaN and the infinities are not real numbers.
    ///
    /// # Worst-case complexity
    /// Constant time and additional memory.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::{I, NaN, One, OneHalf};
    /// use malachite_base::num::conversion::traits::IsReal;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// assert_eq!(ComplexBigExponentFloat::ONE.is_real(), true);
    /// assert_eq!(ComplexBigExponentFloat::I.is_real(), false);
    /// assert_eq!(ComplexBigExponentFloat::ONE_HALF.is_real(), true);
    /// assert_eq!(ComplexBigExponentFloat::NAN.is_real(), false);
    /// ```
    #[inline]
    fn is_real(self) -> bool {
        self.imaginary == 0u32 && self.real.is_finite()
    }
}
