// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::ComplexBigExponentFloat;
use core::cmp::Ordering;
use malachite_base::num::comparison::traits::PartialOrdAbs;
use malachite_nz::integer::Integer;

impl PartialOrdAbs<Integer> for ComplexBigExponentFloat {
    /// Compares the absolute values of a [`ComplexBigExponentFloat`] and an [`Integer`].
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
    /// bits of `other` and of the parts of `self`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::comparison::traits::PartialOrdAbs;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_nz::integer::Integer;
    /// use std::cmp::Ordering::*;
    ///
    /// // |3.0+4.0i| = 5
    /// let x = ComplexBigExponentFloat::from_str("3.0+4.0i").unwrap();
    /// let y = Integer::from_str("-5").unwrap();
    /// let z = Integer::from_str("-6").unwrap();
    /// assert_eq!(x.partial_cmp_abs(&y), Some(Equal));
    /// assert!(x.lt_abs(&z));
    /// ```
    #[inline]
    fn partial_cmp_abs(&self, other: &Integer) -> Option<Ordering> {
        self.partial_cmp_abs(&Self::from(other))
    }
}

impl PartialOrdAbs<ComplexBigExponentFloat> for Integer {
    /// Compares the absolute values of an [`Integer`] and a [`ComplexBigExponentFloat`].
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
    /// bits of `self` and of the parts of `other`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::comparison::traits::PartialOrdAbs;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_nz::integer::Integer;
    /// use std::cmp::Ordering::*;
    ///
    /// // |3.0+4.0i| = 5
    /// let x = ComplexBigExponentFloat::from_str("3.0+4.0i").unwrap();
    /// let y = Integer::from_str("-5").unwrap();
    /// let z = Integer::from_str("-6").unwrap();
    /// assert_eq!(y.partial_cmp_abs(&x), Some(Equal));
    /// assert!(z.gt_abs(&x));
    /// ```
    #[inline]
    fn partial_cmp_abs(&self, other: &ComplexBigExponentFloat) -> Option<Ordering> {
        other.partial_cmp_abs(self).map(Ordering::reverse)
    }
}
