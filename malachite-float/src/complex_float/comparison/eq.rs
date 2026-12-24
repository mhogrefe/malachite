// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::{ComparableComplexFloat, ComparableComplexFloatRef, ComparableFloatRef, ComplexFloat};

impl PartialEq for ComplexFloat {
    /// Compares two [`ComplexFloat`]s for equality.
    ///
    /// The values are equal when their real parts are equal and their imaginary parts are equal,
    /// following the IEEE 754 standard: a value with a NaN part is not equal to anything, not even
    /// itself. Positive zero is equal to negative zero, and parts with different precisions are
    /// equal if they represent the same numeric value.
    ///
    /// For different equality behavior, consider using [`ComparableComplexFloat`] or
    /// [`ComparableComplexFloatRef`].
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
    /// use malachite_base::num::basic::traits::{I, NaN, One, Zero};
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(ComplexFloat::I, ComplexFloat::I);
    /// assert_ne!(ComplexFloat::I, ComplexFloat::ONE);
    /// assert_ne!(ComplexFloat::NAN, ComplexFloat::NAN);
    /// assert_eq!(ComplexFloat::ZERO, ComplexFloat::from_str("-0.0").unwrap());
    /// assert_eq!(
    ///     ComplexFloat::ONE,
    ///     ComplexFloat::from_str("1.0#100").unwrap()
    /// );
    /// ```
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        self.real == other.real && self.imaginary == other.imaginary
    }
}

impl PartialEq for ComparableComplexFloat {
    /// Compares two [`ComparableComplexFloat`]s for equality.
    ///
    /// The values are equal when their real parts are identical and their imaginary parts are
    /// identical, including the signs of zeros and the precisions. NaN is identical to NaN.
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
    /// use malachite_base::num::basic::traits::{I, NaN, One};
    /// use malachite_float::{ComparableComplexFloat, ComplexFloat};
    ///
    /// assert_eq!(
    ///     ComparableComplexFloat(ComplexFloat::I),
    ///     ComparableComplexFloat(ComplexFloat::I)
    /// );
    /// assert_ne!(
    ///     ComparableComplexFloat(ComplexFloat::I),
    ///     ComparableComplexFloat(ComplexFloat::ONE)
    /// );
    /// assert_eq!(
    ///     ComparableComplexFloat(ComplexFloat::NAN),
    ///     ComparableComplexFloat(ComplexFloat::NAN)
    /// );
    /// assert_ne!(
    ///     ComparableComplexFloat(ComplexFloat::ONE),
    ///     ComparableComplexFloat(ComplexFloat::from_str("1.0#100").unwrap())
    /// );
    /// ```
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        self.as_ref() == other.as_ref()
    }
}

impl Eq for ComparableComplexFloat {}

impl<'a> PartialEq<ComparableComplexFloatRef<'a>> for ComparableComplexFloatRef<'_> {
    /// Compares two [`ComparableComplexFloatRef`]s for equality.
    ///
    /// The values are equal when their real parts are identical and their imaginary parts are
    /// identical, including the signs of zeros and the precisions. NaN is identical to NaN.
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
    /// use malachite_float::{ComparableComplexFloatRef, ComplexFloat};
    ///
    /// let i = ComplexFloat::I;
    /// let one = ComplexFloat::ONE;
    /// let nan = ComplexFloat::NAN;
    /// assert_eq!(ComparableComplexFloatRef(&i), ComparableComplexFloatRef(&i));
    /// assert_ne!(
    ///     ComparableComplexFloatRef(&i),
    ///     ComparableComplexFloatRef(&one)
    /// );
    /// assert_eq!(
    ///     ComparableComplexFloatRef(&nan),
    ///     ComparableComplexFloatRef(&nan)
    /// );
    /// ```
    #[inline]
    fn eq(&self, other: &ComparableComplexFloatRef<'a>) -> bool {
        ComparableFloatRef(&self.0.real) == ComparableFloatRef(&other.0.real)
            && ComparableFloatRef(&self.0.imaginary) == ComparableFloatRef(&other.0.imaginary)
    }
}

impl Eq for ComparableComplexFloatRef<'_> {}
