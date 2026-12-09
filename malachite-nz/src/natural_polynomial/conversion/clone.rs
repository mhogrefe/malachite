// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::natural_polynomial::NaturalPolynomial;

impl Clone for NaturalPolynomial {
    /// Clones a [`NaturalPolynomial`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the total number of limbs in
    /// `self`'s coefficients.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_nz::natural_polynomial::NaturalPolynomial;
    ///
    /// let x = NaturalPolynomial::from_str("x^3+2*x+3").unwrap();
    /// assert_eq!(x.clone().to_string(), "x^3+2*x+3");
    /// ```
    #[inline]
    fn clone(&self) -> Self {
        Self {
            coefficients: self.coefficients.clone(),
        }
    }

    /// Copies a [`NaturalPolynomial`] into `self`, reusing `self`'s memory where possible.
    ///
    /// The coefficients are copied with `Vec::clone_from`, which reuses `self`'s vector and copies
    /// each one with its own `clone_from`, so that a heap-allocated coefficient reuses its memory
    /// too.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the total number of limbs in
    /// `source`'s coefficients.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_nz::natural_polynomial::NaturalPolynomial;
    ///
    /// let mut x = NaturalPolynomial::from_str("1000000000000000000000000*x^2+1").unwrap();
    /// x.clone_from(&NaturalPolynomial::from_str("x^3+2*x+3").unwrap());
    /// assert_eq!(x.to_string(), "x^3+2*x+3");
    /// ```
    #[inline]
    fn clone_from(&mut self, source: &Self) {
        self.coefficients.clone_from(&source.coefficients);
    }
}
