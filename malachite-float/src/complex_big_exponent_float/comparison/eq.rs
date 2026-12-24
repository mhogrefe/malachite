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
    ComplexBigExponentFloat,
};

impl PartialEq for ComplexBigExponentFloat {
    /// Compares two [`ComplexBigExponentFloat`]s for equality.
    ///
    /// The values are equal when their real parts are equal and their imaginary parts are equal,
    /// following the IEEE 754 standard: a value with a NaN part is not equal to anything, not even
    /// itself.
    ///
    /// For different equality behavior, consider using [`ComparableComplexBigExponentFloat`] or
    /// [`ComparableComplexBigExponentFloatRef`].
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
    /// use malachite_base::num::basic::traits::{I, NaN, One};
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// assert_eq!(ComplexBigExponentFloat::I, ComplexBigExponentFloat::I);
    /// assert_ne!(ComplexBigExponentFloat::I, ComplexBigExponentFloat::ONE);
    /// assert_ne!(ComplexBigExponentFloat::NAN, ComplexBigExponentFloat::NAN);
    /// ```
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        self.real == other.real && self.imaginary == other.imaginary
    }
}

impl PartialEq for ComparableComplexBigExponentFloat {
    /// Compares two [`ComparableComplexBigExponentFloat`]s for equality.
    ///
    /// The values are equal when their real parts are identical and their imaginary parts are
    /// identical. NaN is identical to NaN.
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
    /// use malachite_base::num::basic::traits::{I, NaN, One};
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloat;
    ///
    /// assert_eq!(
    ///     ComparableComplexBigExponentFloat(ComplexBigExponentFloat::I),
    ///     ComparableComplexBigExponentFloat(ComplexBigExponentFloat::I)
    /// );
    /// assert_ne!(
    ///     ComparableComplexBigExponentFloat(ComplexBigExponentFloat::I),
    ///     ComparableComplexBigExponentFloat(ComplexBigExponentFloat::ONE)
    /// );
    /// assert_eq!(
    ///     ComparableComplexBigExponentFloat(ComplexBigExponentFloat::NAN),
    ///     ComparableComplexBigExponentFloat(ComplexBigExponentFloat::NAN)
    /// );
    /// ```
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        self.as_ref() == other.as_ref()
    }
}

impl Eq for ComparableComplexBigExponentFloat {}

impl<'a> PartialEq<ComparableComplexBigExponentFloatRef<'a>>
    for ComparableComplexBigExponentFloatRef<'_>
{
    /// Compares two [`ComparableComplexBigExponentFloatRef`]s for equality.
    ///
    /// The values are equal when their real parts are identical and their imaginary parts are
    /// identical. NaN is identical to NaN.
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
    /// use malachite_base::num::basic::traits::{I, NaN, One};
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
    ///
    /// let i = ComplexBigExponentFloat::I;
    /// let one = ComplexBigExponentFloat::ONE;
    /// let nan = ComplexBigExponentFloat::NAN;
    /// assert_eq!(
    ///     ComparableComplexBigExponentFloatRef(&i),
    ///     ComparableComplexBigExponentFloatRef(&i)
    /// );
    /// assert_ne!(
    ///     ComparableComplexBigExponentFloatRef(&i),
    ///     ComparableComplexBigExponentFloatRef(&one)
    /// );
    /// assert_eq!(
    ///     ComparableComplexBigExponentFloatRef(&nan),
    ///     ComparableComplexBigExponentFloatRef(&nan)
    /// );
    /// ```
    #[inline]
    fn eq(&self, other: &ComparableComplexBigExponentFloatRef<'a>) -> bool {
        ComparableBigExponentFloatRef(&self.0.real) == ComparableBigExponentFloatRef(&other.0.real)
            && ComparableBigExponentFloatRef(&self.0.imaginary)
                == ComparableBigExponentFloatRef(&other.0.imaginary)
    }
}

impl Eq for ComparableComplexBigExponentFloatRef<'_> {}
