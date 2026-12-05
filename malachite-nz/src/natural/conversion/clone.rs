// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::natural::InnerNatural::{Large, Small};
use crate::natural::Natural;

impl Clone for Natural {
    /// Clones a [`Natural`].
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
    /// use malachite_nz::natural::Natural;
    ///
    /// let x = Natural::from_str("1000000000000000000000000").unwrap();
    /// assert_eq!(x.clone().to_string(), "1000000000000000000000000");
    /// ```
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }

    /// Copies a [`Natural`] into `self`, reusing `self`'s memory where possible.
    ///
    /// When both `self` and `source` store their limbs on the heap, the limbs are copied into
    /// `self`'s existing allocation, which is only reallocated if it is too small. A derived
    /// implementation would allocate a new copy of `source` and free `self`'s memory every time.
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
    /// use malachite_nz::natural::Natural;
    ///
    /// let mut x = Natural::from_str("1000000000000000000000000").unwrap();
    /// x.clone_from(&Natural::from_str("2000000000000000000000000").unwrap());
    /// assert_eq!(x.to_string(), "2000000000000000000000000");
    ///
    /// x.clone_from(&Natural::from_str("123").unwrap());
    /// assert_eq!(x.to_string(), "123");
    /// ```
    #[inline]
    fn clone_from(&mut self, source: &Self) {
        match (&mut self.0, &source.0) {
            (Large(xs), Large(ys)) => xs.clone_from(ys),
            (x, &Small(y)) => *x = Small(y),
            (x, Large(ys)) => *x = Large(ys.clone()),
        }
    }
}
