// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::gaussian_integer::GaussianInteger;

impl Clone for GaussianInteger {
    /// Clones a [`GaussianInteger`].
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
    /// use malachite_nz::gaussian_integer::GaussianInteger;
    ///
    /// let x = GaussianInteger::from_str("2+i").unwrap();
    /// assert_eq!(x.clone().to_string(), "2+i");
    /// ```
    #[inline]
    fn clone(&self) -> Self {
        Self {
            real: self.real.clone(),
            imaginary: self.imaginary.clone(),
        }
    }

    /// Copies a [`GaussianInteger`] into `self`, reusing `self`'s memory where possible.
    ///
    /// The real and imaginary parts are copied with their own `clone_from`s, which reuse
    /// `self`'s memory where they can.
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
    /// use malachite_nz::gaussian_integer::GaussianInteger;
    ///
    /// let mut x = GaussianInteger::from_str("1000000000000000000000000-3i").unwrap();
    /// x.clone_from(&GaussianInteger::from_str("2+i").unwrap());
    /// assert_eq!(x.to_string(), "2+i");
    /// ```
    #[inline]
    fn clone_from(&mut self, source: &Self) {
        self.real.clone_from(&source.real);
        self.imaginary.clone_from(&source.imaginary);
    }
}
