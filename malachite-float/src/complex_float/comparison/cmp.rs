// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::{ComparableComplexFloat, ComparableComplexFloatRef, ComparableFloatRef};
use core::cmp::Ordering;

impl Ord for ComparableComplexFloatRef<'_> {
    /// Compares two [`ComparableComplexFloatRef`]s.
    ///
    /// The order is lexicographic: real parts are compared first, and imaginary parts break ties.
    /// The parts are compared like [`ComparableFloatRef`]s. This is a total order, and it agrees
    /// with [`ComparableComplexFloatRef`] equality, but it is not compatible with arithmetic: no
    /// total order on the complex numbers is.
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
    /// use malachite_float::{ComparableComplexFloatRef, ComplexFloat};
    ///
    /// let zero = ComplexFloat::ZERO;
    /// let one = ComplexFloat::ONE;
    /// let i = ComplexFloat::I;
    /// let negative_i = ComplexFloat::NEGATIVE_I;
    /// // 0 < i, since the real parts are equal and 0 < 1
    /// assert!(ComparableComplexFloatRef(&zero) < ComparableComplexFloatRef(&i));
    /// // -i < i
    /// assert!(ComparableComplexFloatRef(&negative_i) < ComparableComplexFloatRef(&i));
    /// // i < 1, since 0 < 1 and the real parts are compared first
    /// assert!(ComparableComplexFloatRef(&i) < ComparableComplexFloatRef(&one));
    /// ```
    #[inline]
    fn cmp(&self, other: &Self) -> Ordering {
        ComparableFloatRef(&self.0.real)
            .cmp(&ComparableFloatRef(&other.0.real))
            .then_with(|| {
                ComparableFloatRef(&self.0.imaginary).cmp(&ComparableFloatRef(&other.0.imaginary))
            })
    }
}

impl PartialOrd for ComparableComplexFloatRef<'_> {
    /// Compares two [`ComparableComplexFloatRef`]s.
    ///
    /// See the documentation for the [`Ord`] implementation.
    #[inline]
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for ComparableComplexFloat {
    /// Compares two [`ComparableComplexFloat`]s.
    ///
    /// The order is lexicographic: real parts are compared first, and imaginary parts break ties.
    /// The parts are compared like [`ComparableFloatRef`]s. This is a total order, and it agrees
    /// with [`ComparableComplexFloat`] equality, but it is not compatible with arithmetic: no total
    /// order on the complex numbers is.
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
    /// use malachite_float::{ComparableComplexFloat, ComplexFloat};
    ///
    /// // 0 < i, since the real parts are equal and 0 < 1
    /// assert!(
    ///     ComparableComplexFloat(ComplexFloat::ZERO) < ComparableComplexFloat(ComplexFloat::I)
    /// );
    /// // -i < i
    /// assert!(
    ///     ComparableComplexFloat(ComplexFloat::NEGATIVE_I)
    ///         < ComparableComplexFloat(ComplexFloat::I)
    /// );
    /// // i < 1, since 0 < 1 and the real parts are compared first
    /// assert!(
    ///     ComparableComplexFloat(ComplexFloat::I) < ComparableComplexFloat(ComplexFloat::ONE)
    /// );
    /// ```
    #[inline]
    fn cmp(&self, other: &Self) -> Ordering {
        self.as_ref().cmp(&other.as_ref())
    }
}

impl PartialOrd for ComparableComplexFloat {
    /// Compares two [`ComparableComplexFloat`]s.
    ///
    /// See the documentation for the [`Ord`] implementation.
    #[inline]
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
