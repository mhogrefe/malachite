// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::ComplexBigExponentFloat;
use core::cmp::Ordering::*;
use malachite_base::num::comparison::traits::{EqAbs, PartialOrdAbs};
use malachite_nz::gaussian_integer::GaussianInteger;

impl EqAbs<GaussianInteger> for ComplexBigExponentFloat {
    /// Determines whether the absolute values of a [`ComplexBigExponentFloat`] and a
    /// [`GaussianInteger`] are equal.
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
    /// use malachite_nz::gaussian_integer::GaussianInteger;
    ///
    /// // |3.0+4.0i| = 5
    /// let x = ComplexBigExponentFloat::from_str("3.0+4.0i").unwrap();
    /// let y = GaussianInteger::from_str("4-3i").unwrap();
    /// let z = GaussianInteger::from_str("4-4i").unwrap();
    /// assert!(x.eq_abs(&y));
    /// assert!(x.ne_abs(&z));
    /// ```
    #[inline]
    fn eq_abs(&self, other: &GaussianInteger) -> bool {
        self.partial_cmp_abs(other) == Some(Equal)
    }
}

impl EqAbs<ComplexBigExponentFloat> for GaussianInteger {
    /// Determines whether the absolute values of a [`GaussianInteger`] and a
    /// [`ComplexBigExponentFloat`] are equal.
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
    /// use malachite_nz::gaussian_integer::GaussianInteger;
    ///
    /// // |3.0+4.0i| = 5
    /// let x = ComplexBigExponentFloat::from_str("3.0+4.0i").unwrap();
    /// let y = GaussianInteger::from_str("4-3i").unwrap();
    /// let z = GaussianInteger::from_str("4-4i").unwrap();
    /// assert!(y.eq_abs(&x));
    /// assert!(z.ne_abs(&x));
    /// ```
    #[inline]
    fn eq_abs(&self, other: &ComplexBigExponentFloat) -> bool {
        other.eq_abs(self)
    }
}
