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
use crate::complex_float::comparison::cmp_abs::{abs_is_nan, partial_cmp_abs_parts};
use core::cmp::Ordering;
use malachite_base::num::comparison::traits::{OrdAbs, PartialOrdAbs};

impl PartialOrdAbs for ComplexBigExponentFloat {
    /// Compares the absolute values of two [`ComplexBigExponentFloat`]s.
    ///
    /// The absolute value of a complex number is its distance from the origin. A complex value with
    /// an infinite part is infinite, even if its other part is NaN, and all infinities have the
    /// same absolute value. Otherwise, a value with a NaN part is not comparable to anything.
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
    /// use malachite_base::num::comparison::traits::PartialOrdAbs;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// // |3.0+4.0i| = 5
    /// let x = ComplexBigExponentFloat::from_str("3.0+4.0i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("4.0-3.0i").unwrap();
    /// let z = ComplexBigExponentFloat::from_str("4.0-4.0i").unwrap();
    /// assert_eq!(x.partial_cmp_abs(&y), Some(Equal));
    /// assert!(x.lt_abs(&z));
    /// ```
    #[inline]
    fn partial_cmp_abs(&self, other: &Self) -> Option<Ordering> {
        partial_cmp_abs_parts(&self.real, &self.imaginary, &other.real, &other.imaginary)
    }
}

impl OrdAbs for ComparableComplexBigExponentFloatRef<'_> {
    /// Compares the absolute values of two [`ComparableComplexBigExponentFloatRef`]s.
    ///
    /// This is a total preorder, unlike the comparison of the absolute values of
    /// [`ComplexBigExponentFloat`]s: values whose absolute value is NaN are equal to each other in
    /// absolute value, and less than all others. (A value is not NaN in absolute value if it has an
    /// infinite part.)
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
    /// use malachite_base::num::comparison::traits::OrdAbs;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("3.0+4.0i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("-5.0i").unwrap();
    /// let z = ComplexBigExponentFloat::NAN;
    /// assert_eq!(
    ///     ComparableComplexBigExponentFloatRef(&x)
    ///         .cmp_abs(&ComparableComplexBigExponentFloatRef(&y)),
    ///     Equal
    /// );
    /// assert_eq!(
    ///     ComparableComplexBigExponentFloatRef(&x)
    ///         .cmp_abs(&ComparableComplexBigExponentFloatRef(&z)),
    ///     Greater
    /// );
    /// assert_eq!(
    ///     ComparableComplexBigExponentFloatRef(&z)
    ///         .cmp_abs(&ComparableComplexBigExponentFloatRef(&z)),
    ///     Equal
    /// );
    /// ```
    fn cmp_abs(&self, other: &Self) -> Ordering {
        let nan = |z: &ComplexBigExponentFloat| abs_is_nan(&z.real, &z.imaginary);
        self.0
            .partial_cmp_abs(other.0)
            .unwrap_or_else(|| nan(other.0).cmp(&nan(self.0)))
    }
}

impl PartialOrdAbs for ComparableComplexBigExponentFloatRef<'_> {
    /// Compares the absolute values of two [`ComparableComplexBigExponentFloatRef`]s.
    ///
    /// See the documentation for the [`OrdAbs`] implementation.
    #[inline]
    fn partial_cmp_abs(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp_abs(other))
    }
}

impl OrdAbs for ComparableComplexBigExponentFloat {
    /// Compares the absolute values of two [`ComparableComplexBigExponentFloat`]s.
    ///
    /// This is a total preorder, unlike the comparison of the absolute values of
    /// [`ComplexBigExponentFloat`]s: values whose absolute value is NaN are equal to each other in
    /// absolute value, and less than all others. (A value is not NaN in absolute value if it has an
    /// infinite part.)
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
    /// use malachite_base::num::comparison::traits::OrdAbs;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("3.0+4.0i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("-5.0i").unwrap();
    /// let z = ComplexBigExponentFloat::NAN;
    /// let (x, y, z) = (
    ///     ComparableComplexBigExponentFloat(x),
    ///     ComparableComplexBigExponentFloat(y),
    ///     ComparableComplexBigExponentFloat(z),
    /// );
    /// assert_eq!(x.cmp_abs(&y), Equal);
    /// assert_eq!(x.cmp_abs(&z), Greater);
    /// assert_eq!(z.cmp_abs(&z), Equal);
    /// ```
    #[inline]
    fn cmp_abs(&self, other: &Self) -> Ordering {
        self.as_ref().cmp_abs(&other.as_ref())
    }
}

impl PartialOrdAbs for ComparableComplexBigExponentFloat {
    /// Compares the absolute values of two [`ComparableComplexBigExponentFloat`]s.
    ///
    /// See the documentation for the [`OrdAbs`] implementation.
    #[inline]
    fn partial_cmp_abs(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp_abs(other))
    }
}
