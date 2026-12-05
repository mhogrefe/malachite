// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::Float;
use crate::InnerFloat::Finite;

impl Clone for Float {
    /// Clones a [`Float`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `self.get_prec()`.
    ///
    /// # Examples
    /// ```
    /// use malachite_float::Float;
    ///
    /// let x = Float::from(1.5);
    /// assert_eq!(x.clone().to_string(), "1.5");
    /// ```
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }

    /// Copies a [`Float`] into `self`, reusing `self`'s memory where possible.
    ///
    /// When both `self` and `source` are finite and nonzero, the significand is copied with
    /// [`Natural::clone_from`](malachite_nz::natural::Natural), which copies the limbs into
    /// `self`'s existing allocation when both significands store their limbs on the heap.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `source.get_prec()`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::Infinity;
    /// use malachite_float::Float;
    ///
    /// let mut x = Float::from(1.5);
    /// x.clone_from(&Float::from(-0.25));
    /// assert_eq!(x.to_string(), "-0.25");
    ///
    /// x.clone_from(&Float::INFINITY);
    /// assert_eq!(x.to_string(), "Infinity");
    /// ```
    #[inline]
    fn clone_from(&mut self, source: &Self) {
        match (&mut self.0, &source.0) {
            (
                Finite {
                    sign,
                    exponent,
                    precision,
                    significand,
                },
                Finite {
                    sign: source_sign,
                    exponent: source_exponent,
                    precision: source_precision,
                    significand: source_significand,
                },
            ) => {
                *sign = *source_sign;
                *exponent = *source_exponent;
                *precision = *source_precision;
                significand.clone_from(source_significand);
            }
            (x, y) => x.clone_from(y),
        }
    }
}
