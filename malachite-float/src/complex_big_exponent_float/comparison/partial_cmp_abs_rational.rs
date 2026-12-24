// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::complex_float::comparison::cmp_abs::partial_cmp_abs_rational_parts;
use crate::{BigExponentFloat, ComplexBigExponentFloat};
use core::cmp::Ordering;
use malachite_base::num::basic::traits::Zero;
use malachite_base::num::comparison::traits::PartialOrdAbs;
use malachite_q::Rational;

impl PartialOrdAbs<Rational> for ComplexBigExponentFloat {
    /// Compares the absolute values of a [`ComplexBigExponentFloat`] and a [`Rational`].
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
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// // |3.0+4.0i| = 5
    /// let x = ComplexBigExponentFloat::from_str("3.0+4.0i").unwrap();
    /// let y = Rational::from_str("5").unwrap();
    /// let z = Rational::from_str("11/2").unwrap();
    /// assert_eq!(x.partial_cmp_abs(&y), Some(Equal));
    /// assert!(x.lt_abs(&z));
    /// ```
    #[inline]
    fn partial_cmp_abs(&self, other: &Rational) -> Option<Ordering> {
        partial_cmp_abs_rational_parts(
            &self.real,
            &self.imaginary,
            &BigExponentFloat::from(other.numerator_ref()),
            &BigExponentFloat::ZERO,
            other.denominator_ref(),
        )
    }
}

impl PartialOrdAbs<ComplexBigExponentFloat> for Rational {
    /// Compares the absolute values of a [`Rational`] and a [`ComplexBigExponentFloat`].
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
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// // |3.0+4.0i| = 5
    /// let x = ComplexBigExponentFloat::from_str("3.0+4.0i").unwrap();
    /// let y = Rational::from_str("5").unwrap();
    /// let z = Rational::from_str("11/2").unwrap();
    /// assert_eq!(y.partial_cmp_abs(&x), Some(Equal));
    /// assert!(z.gt_abs(&x));
    /// ```
    #[inline]
    fn partial_cmp_abs(&self, other: &ComplexBigExponentFloat) -> Option<Ordering> {
        other.partial_cmp_abs(self).map(Ordering::reverse)
    }
}
