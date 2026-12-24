// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::ComplexFloat;
use malachite_base::num::conversion::traits::{IsGaussianInteger, IsInteger};

impl IsGaussianInteger for &ComplexFloat {
    /// Determines whether a [`ComplexFloat`] is a Gaussian integer: whether its real and imaginary
    /// parts are both integers.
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
    /// use malachite_base::num::conversion::traits::IsGaussianInteger;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(ComplexFloat::ONE.is_gaussian_integer(), true);
    /// assert_eq!(ComplexFloat::I.is_gaussian_integer(), true);
    /// assert_eq!(ComplexFloat::ONE_HALF.is_gaussian_integer(), false);
    /// assert_eq!(ComplexFloat::NAN.is_gaussian_integer(), false);
    /// ```
    #[inline]
    fn is_gaussian_integer(self) -> bool {
        (&self.real).is_integer() && (&self.imaginary).is_integer()
    }
}
