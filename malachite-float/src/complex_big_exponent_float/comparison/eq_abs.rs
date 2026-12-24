// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::{
    ComparableComplexBigExponentFloat, ComparableComplexBigExponentFloatRef,
};
use core::cmp::Ordering::*;
use malachite_base::num::comparison::traits::{EqAbs, OrdAbs, PartialOrdAbs};

impl EqAbs for ComplexBigExponentFloat {
    /// Determines whether the absolute values of two [`ComplexBigExponentFloat`]s are equal.
    ///
    /// The absolute value of a complex number is its distance from the origin. A complex value with
    /// an infinite part is infinite, even if its other part is NaN, and all infinities have the
    /// same absolute value. Otherwise, a value with a NaN part is not equal in absolute value to
    /// anything.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the parts of `self` and `other`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::comparison::traits::EqAbs;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// // |3.0+4.0i| = 5
    /// let x = ComplexBigExponentFloat::from_str("3.0+4.0i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("4.0-3.0i").unwrap();
    /// let z = ComplexBigExponentFloat::from_str("4.0-4.0i").unwrap();
    /// assert!(x.eq_abs(&y));
    /// assert!(x.ne_abs(&z));
    /// ```
    #[inline]
    fn eq_abs(&self, other: &Self) -> bool {
        self.partial_cmp_abs(other) == Some(Equal)
    }
}

impl EqAbs for ComparableComplexBigExponentFloatRef<'_> {
    /// Determines whether the absolute values of two [`ComparableComplexBigExponentFloatRef`]s are
    /// equal.
    ///
    /// Values whose absolute value is NaN are equal to each other in absolute value.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the parts of `self` and `other`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::basic::traits::NaN;
    /// use malachite_base::num::comparison::traits::EqAbs;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
    ///
    /// let x = ComplexBigExponentFloat::from_str("3.0+4.0i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("-5.0i").unwrap();
    /// let z = ComplexBigExponentFloat::NAN;
    /// assert!(
    ///     ComparableComplexBigExponentFloatRef(&x)
    ///         .eq_abs(&ComparableComplexBigExponentFloatRef(&y))
    /// );
    /// assert!(
    ///     ComparableComplexBigExponentFloatRef(&x)
    ///         .ne_abs(&ComparableComplexBigExponentFloatRef(&z))
    /// );
    /// assert!(
    ///     ComparableComplexBigExponentFloatRef(&z)
    ///         .eq_abs(&ComparableComplexBigExponentFloatRef(&z))
    /// );
    /// ```
    #[inline]
    fn eq_abs(&self, other: &Self) -> bool {
        self.cmp_abs(other) == Equal
    }
}

impl EqAbs for ComparableComplexBigExponentFloat {
    /// Determines whether the absolute values of two [`ComparableComplexBigExponentFloat`]s are
    /// equal.
    ///
    /// Values whose absolute value is NaN are equal to each other in absolute value.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the parts of `self` and `other`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::basic::traits::NaN;
    /// use malachite_base::num::comparison::traits::EqAbs;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloat;
    ///
    /// let x = ComplexBigExponentFloat::from_str("3.0+4.0i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("-5.0i").unwrap();
    /// let z = ComplexBigExponentFloat::NAN;
    /// let (x, y, z) = (
    ///     ComparableComplexBigExponentFloat(x),
    ///     ComparableComplexBigExponentFloat(y),
    ///     ComparableComplexBigExponentFloat(z),
    /// );
    /// assert!(x.eq_abs(&y));
    /// assert!(x.ne_abs(&z));
    /// assert!(z.eq_abs(&z));
    /// ```
    #[inline]
    fn eq_abs(&self, other: &Self) -> bool {
        self.cmp_abs(other) == Equal
    }
}
