// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::ComplexFloat;
use malachite_nz::gaussian_integer::GaussianInteger;

impl PartialEq<GaussianInteger> for ComplexFloat {
    /// Determines whether a [`ComplexFloat`] is equal to a [`GaussianInteger`].
    ///
    /// They are equal when their real parts are equal and their imaginary parts are equal. A value
    /// with a NaN or infinite part is not equal to any [`GaussianInteger`]. Zeros of either sign
    /// are equal.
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
    /// use malachite_base::num::basic::traits::{I, One};
    /// use malachite_float::ComplexFloat;
    /// use malachite_nz::gaussian_integer::GaussianInteger;
    ///
    /// assert!(ComplexFloat::ONE == GaussianInteger::ONE);
    /// assert!(ComplexFloat::I != GaussianInteger::ONE);
    /// assert!(ComplexFloat::I == GaussianInteger::I);
    /// ```
    #[inline]
    fn eq(&self, other: &GaussianInteger) -> bool {
        self.real == other.real && self.imaginary == other.imaginary
    }
}

impl PartialEq<ComplexFloat> for GaussianInteger {
    /// Determines whether a [`GaussianInteger`] is equal to a [`ComplexFloat`].
    ///
    /// They are equal when their real parts are equal and their imaginary parts are equal. A value
    /// with a NaN or infinite part is not equal to any [`GaussianInteger`]. Zeros of either sign
    /// are equal.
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
    /// use malachite_base::num::basic::traits::{I, One};
    /// use malachite_float::ComplexFloat;
    /// use malachite_nz::gaussian_integer::GaussianInteger;
    ///
    /// assert!(GaussianInteger::ONE == ComplexFloat::ONE);
    /// assert!(GaussianInteger::ONE != ComplexFloat::I);
    /// assert!(GaussianInteger::I == ComplexFloat::I);
    /// ```
    #[inline]
    fn eq(&self, other: &ComplexFloat) -> bool {
        *other == *self
    }
}
