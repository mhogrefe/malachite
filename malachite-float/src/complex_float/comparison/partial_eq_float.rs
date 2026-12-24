// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::{ComplexFloat, Float};

impl PartialEq<Float> for ComplexFloat {
    /// Determines whether a [`ComplexFloat`] is equal to a [`Float`].
    ///
    /// They are equal when the imaginary part of the [`ComplexFloat`] is zero and its real part is
    /// equal to the [`Float`]. A value with a NaN part is not equal to anything. Zeros of either
    /// sign are equal.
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
    /// use malachite_float::{ComplexFloat, Float};
    ///
    /// assert!(ComplexFloat::ONE == Float::ONE);
    /// assert!(ComplexFloat::I != Float::ONE);
    /// ```
    #[inline]
    fn eq(&self, other: &Float) -> bool {
        self.imaginary == 0u32 && self.real == *other
    }
}

impl PartialEq<ComplexFloat> for Float {
    /// Determines whether a [`Float`] is equal to a [`ComplexFloat`].
    ///
    /// They are equal when the imaginary part of the [`ComplexFloat`] is zero and its real part is
    /// equal to the [`Float`]. A value with a NaN part is not equal to anything. Zeros of either
    /// sign are equal.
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
    /// use malachite_float::{ComplexFloat, Float};
    ///
    /// assert!(Float::ONE == ComplexFloat::ONE);
    /// assert!(Float::ONE != ComplexFloat::I);
    /// ```
    #[inline]
    fn eq(&self, other: &ComplexFloat) -> bool {
        *other == *self
    }
}
