// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::Rational;

impl Clone for Rational {
    /// Clones a [`Rational`].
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
    /// use malachite_q::Rational;
    ///
    /// let x = Rational::from_str("-22/7").unwrap();
    /// assert_eq!(x.clone().to_string(), "-22/7");
    /// ```
    #[inline]
    fn clone(&self) -> Self {
        Self {
            sign: self.sign,
            numerator: self.numerator.clone(),
            denominator: self.denominator.clone(),
        }
    }

    /// Copies a [`Rational`] into `self`, reusing `self`'s memory where possible.
    ///
    /// The numerator and denominator are copied with
    /// [`Natural::clone_from`](malachite_nz::natural::Natural), which copies the limbs into
    /// `self`'s existing allocations when both values store their limbs on the heap.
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
    /// use malachite_q::Rational;
    ///
    /// let mut x = Rational::from_str("1000000000000000000000000/3").unwrap();
    /// x.clone_from(&Rational::from_str("-22/7").unwrap());
    /// assert_eq!(x.to_string(), "-22/7");
    /// ```
    #[inline]
    fn clone_from(&mut self, source: &Self) {
        self.sign = source.sign;
        self.numerator.clone_from(&source.numerator);
        self.denominator.clone_from(&source.denominator);
    }
}
