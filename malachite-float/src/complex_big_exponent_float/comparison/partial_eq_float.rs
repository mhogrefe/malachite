// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::{ComplexBigExponentFloat, Float};

impl PartialEq<Float> for ComplexBigExponentFloat {
    /// Determines whether a [`ComplexBigExponentFloat`] is equal to a [`Float`].
    ///
    /// They are equal when the imaginary part of the [`ComplexBigExponentFloat`] is zero and its
    /// real part is equal to the [`Float`]. A value with a NaN part is not equal to anything. Zeros
    /// of either sign are equal.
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
    /// use core::str::FromStr;
    /// use malachite_float::{ComplexBigExponentFloat, Float};
    ///
    /// assert!(
    ///     ComplexBigExponentFloat::from_str("1.5").unwrap() == Float::from_str("1.5").unwrap()
    /// );
    /// assert!(
    ///     ComplexBigExponentFloat::from_str("1.5+1.0i").unwrap()
    ///         != Float::from_str("1.5").unwrap()
    /// );
    /// ```
    #[inline]
    fn eq(&self, other: &Float) -> bool {
        self.imaginary == 0u32 && self.real == *other
    }
}

impl PartialEq<ComplexBigExponentFloat> for Float {
    /// Determines whether a [`Float`] is equal to a [`ComplexBigExponentFloat`].
    ///
    /// They are equal when the imaginary part of the [`ComplexBigExponentFloat`] is zero and its
    /// real part is equal to the [`Float`]. A value with a NaN part is not equal to anything. Zeros
    /// of either sign are equal.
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
    /// use core::str::FromStr;
    /// use malachite_float::{ComplexBigExponentFloat, Float};
    ///
    /// assert!(
    ///     Float::from_str("1.5").unwrap() == ComplexBigExponentFloat::from_str("1.5").unwrap()
    /// );
    /// assert!(
    ///     Float::from_str("1.5").unwrap()
    ///         != ComplexBigExponentFloat::from_str("1.5+1.0i").unwrap()
    /// );
    /// ```
    #[inline]
    fn eq(&self, other: &ComplexBigExponentFloat) -> bool {
        *other == *self
    }
}
