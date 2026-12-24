// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::ComplexBigExponentFloat;
use malachite_base::num::arithmetic::traits::IsPowerOf2;
use malachite_q::gaussian_rational::GaussianRational;

impl PartialEq<GaussianRational> for ComplexBigExponentFloat {
    /// Determines whether a [`ComplexBigExponentFloat`] is equal to a [`GaussianRational`].
    ///
    /// They are equal when their real parts are equal and their imaginary parts are equal. A value
    /// with a NaN or infinite part is not equal to any [`GaussianRational`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the parts of `self` and `other`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    ///
    /// assert!(
    ///     ComplexBigExponentFloat::from_str("0.5-0.75i").unwrap()
    ///         == GaussianRational::from_str("1/2-3i/4").unwrap()
    /// );
    /// assert!(
    ///     ComplexBigExponentFloat::from_str("0.5-0.75i").unwrap()
    ///         != GaussianRational::from_str("1/2+3i/4").unwrap()
    /// );
    /// ```
    fn eq(&self, other: &GaussianRational) -> bool {
        // Both parts of `self` are dyadic rationals or not finite, and the numerator and
        // denominator of `other` have no common factor, so they cannot be equal unless the
        // denominator is a power of 2.
        other.denominator_ref().is_power_of_2()
            && self.real == other.real()
            && self.imaginary == other.imaginary()
    }
}

impl PartialEq<ComplexBigExponentFloat> for GaussianRational {
    /// Determines whether a [`GaussianRational`] is equal to a [`ComplexBigExponentFloat`].
    ///
    /// They are equal when their real parts are equal and their imaginary parts are equal. A value
    /// with a NaN or infinite part is not equal to any [`GaussianRational`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the parts of `self` and `other`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    ///
    /// assert!(
    ///     GaussianRational::from_str("1/2-3i/4").unwrap()
    ///         == ComplexBigExponentFloat::from_str("0.5-0.75i").unwrap()
    /// );
    /// assert!(
    ///     GaussianRational::from_str("1/2+3i/4").unwrap()
    ///         != ComplexBigExponentFloat::from_str("0.5-0.75i").unwrap()
    /// );
    /// ```
    #[inline]
    fn eq(&self, other: &ComplexBigExponentFloat) -> bool {
        *other == *self
    }
}
