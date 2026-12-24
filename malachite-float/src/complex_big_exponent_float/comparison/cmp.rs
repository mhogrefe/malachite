// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::ComparableBigExponentFloatRef;
use crate::complex_big_exponent_float::{
    ComparableComplexBigExponentFloat, ComparableComplexBigExponentFloatRef,
};
use core::cmp::Ordering;

impl Ord for ComparableComplexBigExponentFloatRef<'_> {
    /// Compares two [`ComparableComplexBigExponentFloatRef`]s.
    ///
    /// The order is lexicographic: real parts are compared first, and imaginary parts break ties.
    /// The parts are compared like [`ComparableBigExponentFloatRef`]s. This is a total order, and
    /// it agrees with [`ComparableComplexBigExponentFloatRef`] equality, but it is not compatible
    /// with arithmetic: no total order on the complex numbers is.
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
    /// use malachite_base::num::basic::traits::{I, NegativeI, One, Zero};
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
    ///
    /// let zero = ComplexBigExponentFloat::ZERO;
    /// let one = ComplexBigExponentFloat::ONE;
    /// let i = ComplexBigExponentFloat::I;
    /// let negative_i = ComplexBigExponentFloat::NEGATIVE_I;
    /// // 0 < i, since the real parts are equal and 0 < 1
    /// assert!(
    ///     ComparableComplexBigExponentFloatRef(&zero) < ComparableComplexBigExponentFloatRef(&i)
    /// );
    /// // -i < i
    /// assert!(
    ///     ComparableComplexBigExponentFloatRef(&negative_i)
    ///         < ComparableComplexBigExponentFloatRef(&i)
    /// );
    /// // i < 1, since 0 < 1 and the real parts are compared first
    /// assert!(
    ///     ComparableComplexBigExponentFloatRef(&i) < ComparableComplexBigExponentFloatRef(&one)
    /// );
    /// ```
    #[inline]
    fn cmp(&self, other: &Self) -> Ordering {
        ComparableBigExponentFloatRef(&self.0.real)
            .cmp(&ComparableBigExponentFloatRef(&other.0.real))
            .then_with(|| {
                ComparableBigExponentFloatRef(&self.0.imaginary)
                    .cmp(&ComparableBigExponentFloatRef(&other.0.imaginary))
            })
    }
}

impl PartialOrd for ComparableComplexBigExponentFloatRef<'_> {
    /// Compares two [`ComparableComplexBigExponentFloatRef`]s.
    ///
    /// See the documentation for the [`Ord`] implementation.
    #[inline]
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for ComparableComplexBigExponentFloat {
    /// Compares two [`ComparableComplexBigExponentFloat`]s.
    ///
    /// The order is lexicographic: real parts are compared first, and imaginary parts break ties.
    /// The parts are compared like [`ComparableBigExponentFloatRef`]s. This is a total order, and
    /// it agrees with [`ComparableComplexBigExponentFloat`] equality, but it is not compatible with
    /// arithmetic: no total order on the complex numbers is.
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
    /// use malachite_base::num::basic::traits::{I, NegativeI, One, Zero};
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloat;
    ///
    /// // 0 < i, since the real parts are equal and 0 < 1
    /// assert!(
    ///     ComparableComplexBigExponentFloat(ComplexBigExponentFloat::ZERO)
    ///         < ComparableComplexBigExponentFloat(ComplexBigExponentFloat::I)
    /// );
    /// // -i < i
    /// assert!(
    ///     ComparableComplexBigExponentFloat(ComplexBigExponentFloat::NEGATIVE_I)
    ///         < ComparableComplexBigExponentFloat(ComplexBigExponentFloat::I)
    /// );
    /// // i < 1, since 0 < 1 and the real parts are compared first
    /// assert!(
    ///     ComparableComplexBigExponentFloat(ComplexBigExponentFloat::I)
    ///         < ComparableComplexBigExponentFloat(ComplexBigExponentFloat::ONE)
    /// );
    /// ```
    #[inline]
    fn cmp(&self, other: &Self) -> Ordering {
        self.as_ref().cmp(&other.as_ref())
    }
}

impl PartialOrd for ComparableComplexBigExponentFloat {
    /// Compares two [`ComparableComplexBigExponentFloat`]s.
    ///
    /// See the documentation for the [`Ord`] implementation.
    #[inline]
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
