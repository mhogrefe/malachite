// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::ComplexBigExponentFloat;
use malachite_q::Rational;

impl PartialEq<Rational> for ComplexBigExponentFloat {
    /// Determines whether a [`ComplexBigExponentFloat`] is equal to a [`Rational`].
    ///
    /// They are equal when the imaginary part of the [`ComplexBigExponentFloat`] is zero and its
    /// real part is equal to the [`Rational`]. A value with a NaN or infinite part is not equal to
    /// any [`Rational`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(1)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of `other` and the parts of `self`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::Rational;
    ///
    /// assert!(
    ///     ComplexBigExponentFloat::from_str("-0.75").unwrap()
    ///         == Rational::from_str("-3/4").unwrap()
    /// );
    /// assert!(
    ///     ComplexBigExponentFloat::from_str("-0.75+1.0i").unwrap()
    ///         != Rational::from_str("-3/4").unwrap()
    /// );
    /// ```
    #[inline]
    fn eq(&self, other: &Rational) -> bool {
        self.imaginary == 0u32 && self.real == *other
    }
}

impl PartialEq<ComplexBigExponentFloat> for Rational {
    /// Determines whether a [`Rational`] is equal to a [`ComplexBigExponentFloat`].
    ///
    /// They are equal when the imaginary part of the [`ComplexBigExponentFloat`] is zero and its
    /// real part is equal to the [`Rational`]. A value with a NaN or infinite part is not equal to
    /// any [`Rational`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(1)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of `self` and the parts of `other`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::Rational;
    ///
    /// assert!(
    ///     Rational::from_str("-3/4").unwrap()
    ///         == ComplexBigExponentFloat::from_str("-0.75").unwrap()
    /// );
    /// assert!(
    ///     Rational::from_str("-3/4").unwrap()
    ///         != ComplexBigExponentFloat::from_str("-0.75+1.0i").unwrap()
    /// );
    /// ```
    #[inline]
    fn eq(&self, other: &ComplexBigExponentFloat) -> bool {
        *other == *self
    }
}
