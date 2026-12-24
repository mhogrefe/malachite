// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::ComplexFloat;
use malachite_nz::natural::Natural;

impl PartialEq<Natural> for ComplexFloat {
    /// Determines whether a [`ComplexFloat`] is equal to a [`Natural`].
    ///
    /// They are equal when the imaginary part of the [`ComplexFloat`] is zero and its real part is
    /// equal to the [`Natural`]. A value with a NaN or infinite part is not equal to any
    /// [`Natural`]. Zeros of either sign are equal.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(1)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of `other` and the parts of `self`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::{I, One};
    /// use malachite_float::ComplexFloat;
    /// use malachite_nz::natural::Natural;
    ///
    /// assert!(ComplexFloat::ONE == Natural::ONE);
    /// assert!(ComplexFloat::I != Natural::ONE);
    /// ```
    #[inline]
    fn eq(&self, other: &Natural) -> bool {
        self.imaginary == 0u32 && self.real == *other
    }
}

impl PartialEq<ComplexFloat> for Natural {
    /// Determines whether a [`Natural`] is equal to a [`ComplexFloat`].
    ///
    /// They are equal when the imaginary part of the [`ComplexFloat`] is zero and its real part is
    /// equal to the [`Natural`]. A value with a NaN or infinite part is not equal to any
    /// [`Natural`]. Zeros of either sign are equal.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(1)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of `self` and the parts of `other`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::{I, One};
    /// use malachite_float::ComplexFloat;
    /// use malachite_nz::natural::Natural;
    ///
    /// assert!(Natural::ONE == ComplexFloat::ONE);
    /// assert!(Natural::ONE != ComplexFloat::I);
    /// ```
    #[inline]
    fn eq(&self, other: &ComplexFloat) -> bool {
        *other == *self
    }
}
