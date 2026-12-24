// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::ComplexBigExponentFloat;
use malachite_nz::gaussian_integer::GaussianInteger;

impl PartialEq<GaussianInteger> for ComplexBigExponentFloat {
    /// Determines whether a [`ComplexBigExponentFloat`] is equal to a [`GaussianInteger`].
    ///
    /// They are equal when their real parts are equal and their imaginary parts are equal. A value
    /// with a NaN or infinite part is not equal to any [`GaussianInteger`].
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_nz::gaussian_integer::GaussianInteger;
    ///
    /// assert!(
    ///     ComplexBigExponentFloat::from_str("2.0-3.0i").unwrap()
    ///         == GaussianInteger::from_str("2-3i").unwrap()
    /// );
    /// assert!(
    ///     ComplexBigExponentFloat::from_str("2.0-3.5i").unwrap()
    ///         != GaussianInteger::from_str("2-3i").unwrap()
    /// );
    /// ```
    #[inline]
    fn eq(&self, other: &GaussianInteger) -> bool {
        self.real == other.real && self.imaginary == other.imaginary
    }
}

impl PartialEq<ComplexBigExponentFloat> for GaussianInteger {
    /// Determines whether a [`GaussianInteger`] is equal to a [`ComplexBigExponentFloat`].
    ///
    /// They are equal when their real parts are equal and their imaginary parts are equal. A value
    /// with a NaN or infinite part is not equal to any [`GaussianInteger`].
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_nz::gaussian_integer::GaussianInteger;
    ///
    /// assert!(
    ///     GaussianInteger::from_str("2-3i").unwrap()
    ///         == ComplexBigExponentFloat::from_str("2.0-3.0i").unwrap()
    /// );
    /// assert!(
    ///     GaussianInteger::from_str("2-3i").unwrap()
    ///         != ComplexBigExponentFloat::from_str("2.0-3.5i").unwrap()
    /// );
    /// ```
    #[inline]
    fn eq(&self, other: &ComplexBigExponentFloat) -> bool {
        *other == *self
    }
}
