// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::{BigExponentFloat, ComplexFloat};

impl PartialEq<BigExponentFloat> for ComplexFloat {
    /// Determines whether a [`ComplexFloat`] is equal to a [`BigExponentFloat`].
    ///
    /// They are equal when the imaginary part of the [`ComplexFloat`] is zero and its real part is
    /// equal to the [`BigExponentFloat`]. A value with a NaN part is not equal to anything. Zeros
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
    /// use malachite_float::{BigExponentFloat, ComplexFloat};
    ///
    /// assert!(
    ///     ComplexFloat::from_str("1.5").unwrap() == BigExponentFloat::from_str("1.5").unwrap()
    /// );
    /// assert!(
    ///     ComplexFloat::from_str("1.5+1.0i").unwrap()
    ///         != BigExponentFloat::from_str("1.5").unwrap()
    /// );
    /// ```
    #[inline]
    fn eq(&self, other: &BigExponentFloat) -> bool {
        self.imaginary == 0u32 && self.real == *other
    }
}

impl PartialEq<ComplexFloat> for BigExponentFloat {
    /// Determines whether a [`BigExponentFloat`] is equal to a [`ComplexFloat`].
    ///
    /// They are equal when the imaginary part of the [`ComplexFloat`] is zero and its real part is
    /// equal to the [`BigExponentFloat`]. A value with a NaN part is not equal to anything. Zeros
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
    /// use malachite_float::{BigExponentFloat, ComplexFloat};
    ///
    /// assert!(
    ///     BigExponentFloat::from_str("1.5").unwrap() == ComplexFloat::from_str("1.5").unwrap()
    /// );
    /// assert!(
    ///     BigExponentFloat::from_str("1.5").unwrap()
    ///         != ComplexFloat::from_str("1.5+1.0i").unwrap()
    /// );
    /// ```
    #[inline]
    fn eq(&self, other: &ComplexFloat) -> bool {
        *other == *self
    }
}
