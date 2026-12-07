// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::gaussian_rational::GaussianRational;

impl Clone for GaussianRational {
    /// Clones a [`GaussianRational`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the total number of limbs in
    /// `self`'s real and imaginary parts.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_q::gaussian_rational::GaussianRational;
    ///
    /// let x = GaussianRational::from_str("1/2-3i/4").unwrap();
    /// assert_eq!(x.clone().to_string(), "1/2-3i/4");
    /// ```
    #[inline]
    fn clone(&self) -> Self {
        Self {
            numerator: self.numerator.clone(),
            denominator: self.denominator.clone(),
        }
    }

    /// Copies a [`GaussianRational`] into `self`, reusing `self`'s memory where possible.
    ///
    /// The real and imaginary parts are copied with their own `clone_from`s, which reuse `self`'s
    /// memory where they can.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the total number of limbs in
    /// `source`'s real and imaginary parts.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_q::gaussian_rational::GaussianRational;
    ///
    /// let mut x = GaussianRational::from_str("1000000000000000000000000-3i/4").unwrap();
    /// x.clone_from(&GaussianRational::from_str("1/2-3i/4").unwrap());
    /// assert_eq!(x.to_string(), "1/2-3i/4");
    /// ```
    #[inline]
    fn clone_from(&mut self, source: &Self) {
        self.numerator.clone_from(&source.numerator);
        self.denominator.clone_from(&source.denominator);
    }
}
