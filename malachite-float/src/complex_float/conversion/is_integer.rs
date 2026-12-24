// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::ComplexFloat;
use malachite_base::num::conversion::traits::IsInteger;

impl IsInteger for &ComplexFloat {
    /// Determines whether a [`ComplexFloat`] is an integer: whether its imaginary part is zero and
    /// its real part is an integer.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(1)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the parts of `self`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::{I, NaN, One, OneHalf};
    /// use malachite_base::num::conversion::traits::IsInteger;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(ComplexFloat::ONE.is_integer(), true);
    /// assert_eq!(ComplexFloat::I.is_integer(), false);
    /// assert_eq!(ComplexFloat::ONE_HALF.is_integer(), false);
    /// assert_eq!(ComplexFloat::NAN.is_integer(), false);
    /// ```
    #[inline]
    fn is_integer(self) -> bool {
        (&self.real).is_integer() && self.imaginary == 0u32
    }
}
