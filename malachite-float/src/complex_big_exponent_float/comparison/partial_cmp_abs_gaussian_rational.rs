// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::ComplexBigExponentFloat;
use crate::complex_float::comparison::cmp_abs::partial_cmp_abs_rational_parts;
use core::cmp::Ordering;
use malachite_base::num::comparison::traits::PartialOrdAbs;
use malachite_q::gaussian_rational::GaussianRational;

impl PartialOrdAbs<GaussianRational> for ComplexBigExponentFloat {
    /// Compares the absolute values of a [`ComplexBigExponentFloat`] and a [`GaussianRational`].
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
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// // |3.0+4.0i| = 5
    /// let x = ComplexBigExponentFloat::from_str("3.0+4.0i").unwrap();
    /// let y = GaussianRational::from_str("4-3i").unwrap();
    /// let z = GaussianRational::from_str("4-7i/2").unwrap();
    /// assert_eq!(x.partial_cmp_abs(&y), Some(Equal));
    /// assert!(x.lt_abs(&z));
    /// ```
    fn partial_cmp_abs(&self, other: &GaussianRational) -> Option<Ordering> {
        let numerator = Self::from(other.numerator_ref());
        partial_cmp_abs_rational_parts(
            &self.real,
            &self.imaginary,
            &numerator.real,
            &numerator.imaginary,
            other.denominator_ref(),
        )
    }
}

impl PartialOrdAbs<ComplexBigExponentFloat> for GaussianRational {
    /// Compares the absolute values of a [`GaussianRational`] and a [`ComplexBigExponentFloat`].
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
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// // |3.0+4.0i| = 5
    /// let x = ComplexBigExponentFloat::from_str("3.0+4.0i").unwrap();
    /// let y = GaussianRational::from_str("4-3i").unwrap();
    /// let z = GaussianRational::from_str("4-7i/2").unwrap();
    /// assert_eq!(y.partial_cmp_abs(&x), Some(Equal));
    /// assert!(z.gt_abs(&x));
    /// ```
    #[inline]
    fn partial_cmp_abs(&self, other: &ComplexBigExponentFloat) -> Option<Ordering> {
        other.partial_cmp_abs(self).map(Ordering::reverse)
    }
}
