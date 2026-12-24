// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::{ComplexBigExponentFloat, ComplexFloat};

impl PartialEq<ComplexFloat> for ComplexBigExponentFloat {
    /// Determines whether a [`ComplexBigExponentFloat`] is equal to a [`ComplexFloat`].
    ///
    /// They are equal when their real parts are equal and their imaginary parts are equal. A value
    /// with a NaN part is not equal to anything. Zeros of either sign are equal.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(1)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the parts of `self` and `other`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::{ComplexBigExponentFloat, ComplexFloat};
    ///
    /// assert!(
    ///     ComplexBigExponentFloat::from_str("1.5-2.0i").unwrap()
    ///         == ComplexFloat::from_str("1.5-2.0i").unwrap()
    /// );
    /// assert!(
    ///     ComplexBigExponentFloat::from_str("1.5-2.0i").unwrap()
    ///         != ComplexFloat::from_str("1.5+2.0i").unwrap()
    /// );
    /// ```
    #[inline]
    fn eq(&self, other: &ComplexFloat) -> bool {
        self.real == other.real && self.imaginary == other.imaginary
    }
}

impl PartialEq<ComplexBigExponentFloat> for ComplexFloat {
    /// Determines whether a [`ComplexFloat`] is equal to a [`ComplexBigExponentFloat`].
    ///
    /// They are equal when their real parts are equal and their imaginary parts are equal. A value
    /// with a NaN part is not equal to anything. Zeros of either sign are equal.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(1)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the parts of `self` and `other`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::{ComplexBigExponentFloat, ComplexFloat};
    ///
    /// assert!(
    ///     ComplexFloat::from_str("1.5-2.0i").unwrap()
    ///         == ComplexBigExponentFloat::from_str("1.5-2.0i").unwrap()
    /// );
    /// assert!(
    ///     ComplexFloat::from_str("1.5+2.0i").unwrap()
    ///         != ComplexBigExponentFloat::from_str("1.5-2.0i").unwrap()
    /// );
    /// ```
    #[inline]
    fn eq(&self, other: &ComplexBigExponentFloat) -> bool {
        *other == *self
    }
}
