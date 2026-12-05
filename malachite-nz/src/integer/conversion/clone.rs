// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::integer::Integer;

impl Clone for Integer {
    /// Clones an [`Integer`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `self.significant_bits()`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_nz::integer::Integer;
    ///
    /// let x = Integer::from_str("-1000000000000000000000000").unwrap();
    /// assert_eq!(x.clone().to_string(), "-1000000000000000000000000");
    /// ```
    #[inline]
    fn clone(&self) -> Self {
        Self {
            sign: self.sign,
            abs: self.abs.clone(),
        }
    }

    /// Copies an [`Integer`] into `self`, reusing `self`'s memory where possible.
    ///
    /// The absolute value is copied with [`Natural::clone_from`](crate::natural::Natural), which
    /// copies the limbs into `self`'s existing allocation when both values store their limbs on
    /// the heap.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `source.significant_bits()`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_nz::integer::Integer;
    ///
    /// let mut x = Integer::from_str("1000000000000000000000000").unwrap();
    /// x.clone_from(&Integer::from_str("-2000000000000000000000000").unwrap());
    /// assert_eq!(x.to_string(), "-2000000000000000000000000");
    ///
    /// x.clone_from(&Integer::from_str("123").unwrap());
    /// assert_eq!(x.to_string(), "123");
    /// ```
    #[inline]
    fn clone_from(&mut self, source: &Self) {
        self.sign = source.sign;
        self.abs.clone_from(&source.abs);
    }
}
