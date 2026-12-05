// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::big_exponent_float::InnerBigExponentFloat::Finite;

impl Clone for BigExponentFloat {
    /// Clones a [`BigExponentFloat`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the total number of limbs in
    /// `self`'s exponent and significand.
    ///
    /// # Examples
    /// ```
    /// use malachite_float::BigExponentFloat;
    ///
    /// let x = BigExponentFloat::from(1.5);
    /// assert_eq!(x.clone().to_string(), "1.5");
    /// ```
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }

    /// Copies a [`BigExponentFloat`] into `self`, reusing `self`'s memory where possible.
    ///
    /// When both `self` and `source` are finite and nonzero, the exponent and the significand are
    /// copied with their own `clone_from`s, which reuse `self`'s memory where they can.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the total number of limbs in
    /// `source`'s exponent and significand.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::Infinity;
    /// use malachite_float::BigExponentFloat;
    ///
    /// let mut x = BigExponentFloat::from(1.5);
    /// x.clone_from(&BigExponentFloat::from(-0.25));
    /// assert_eq!(x.to_string(), "-0.25");
    ///
    /// x.clone_from(&BigExponentFloat::INFINITY);
    /// assert_eq!(x.to_string(), "Infinity");
    /// ```
    #[inline]
    fn clone_from(&mut self, source: &Self) {
        match (&mut self.0, &source.0) {
            (
                Finite {
                    sign,
                    exponent,
                    significand,
                },
                Finite {
                    sign: source_sign,
                    exponent: source_exponent,
                    significand: source_significand,
                },
            ) => {
                *sign = *source_sign;
                exponent.clone_from(source_exponent);
                significand.clone_from(source_significand);
            }
            (x, y) => x.clone_from(y),
        }
    }
}
