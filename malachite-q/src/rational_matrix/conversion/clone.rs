// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::rational_matrix::RationalMatrix;

impl Clone for RationalMatrix {
    /// Clones a [`RationalMatrix`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the total number of limbs in
    /// `self`'s elements.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_q::rational_matrix::RationalMatrix;
    ///
    /// let x = RationalMatrix::from_str("[1, 1/2; 0, 1]").unwrap();
    /// assert_eq!(x.clone().to_string(), "[1, 1/2; 0, 1]");
    /// ```
    #[inline]
    fn clone(&self) -> Self {
        Self {
            elements: self.elements.clone(),
            height: self.height,
            width: self.width,
        }
    }

    /// Copies a [`RationalMatrix`] into `self`, reusing `self`'s memory where possible.
    ///
    /// The elements are copied with `Vec::clone_from`, which reuses `self`'s vector and copies
    /// each element with its own `clone_from`, so that a heap-allocated element reuses its
    /// memory too.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the total number of limbs in
    /// `source`'s elements.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_q::rational_matrix::RationalMatrix;
    ///
    /// let mut x = RationalMatrix::from_str("[1000000000000000000000000, 1/3; 2, 3]").unwrap();
    /// x.clone_from(&RationalMatrix::from_str("[1, 1/2; 0, 1]").unwrap());
    /// assert_eq!(x.to_string(), "[1, 1/2; 0, 1]");
    /// ```
    #[inline]
    fn clone_from(&mut self, source: &Self) {
        self.elements.clone_from(&source.elements);
        self.height = source.height;
        self.width = source.width;
    }
}
