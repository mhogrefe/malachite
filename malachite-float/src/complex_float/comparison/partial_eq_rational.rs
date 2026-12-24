// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::ComplexFloat;
use malachite_q::Rational;

impl PartialEq<Rational> for ComplexFloat {
    /// Determines whether a [`ComplexFloat`] is equal to a [`Rational`].
    ///
    /// They are equal when the imaginary part of the [`ComplexFloat`] is zero and its real part is
    /// equal to the [`Rational`]. A value with a NaN or infinite part is not equal to any
    /// [`Rational`]. Zeros of either sign are equal.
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
    /// use malachite_base::num::basic::traits::{I, One, OneHalf};
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::Rational;
    ///
    /// assert!(ComplexFloat::ONE == Rational::ONE);
    /// assert!(ComplexFloat::I != Rational::ONE);
    /// assert!(ComplexFloat::ONE_HALF == Rational::ONE_HALF);
    /// ```
    #[inline]
    fn eq(&self, other: &Rational) -> bool {
        self.imaginary == 0u32 && self.real == *other
    }
}

impl PartialEq<ComplexFloat> for Rational {
    /// Determines whether a [`Rational`] is equal to a [`ComplexFloat`].
    ///
    /// They are equal when the imaginary part of the [`ComplexFloat`] is zero and its real part is
    /// equal to the [`Rational`]. A value with a NaN or infinite part is not equal to any
    /// [`Rational`]. Zeros of either sign are equal.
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
    /// use malachite_base::num::basic::traits::{I, One, OneHalf};
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::Rational;
    ///
    /// assert!(Rational::ONE == ComplexFloat::ONE);
    /// assert!(Rational::ONE != ComplexFloat::I);
    /// assert!(Rational::ONE_HALF == ComplexFloat::ONE_HALF);
    /// ```
    #[inline]
    fn eq(&self, other: &ComplexFloat) -> bool {
        *other == *self
    }
}
