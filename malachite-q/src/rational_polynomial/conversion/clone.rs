// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::rational_polynomial::RationalPolynomial;

impl Clone for RationalPolynomial {
    /// Clones a [`RationalPolynomial`].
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
    /// use malachite_q::rational_polynomial::RationalPolynomial;
    ///
    /// let x = RationalPolynomial::from_str("1/2*x^2+1/3*x+1/4").unwrap();
    /// assert_eq!(x.clone().to_string(), "1/2*x^2+1/3*x+1/4");
    /// ```
    #[inline]
    fn clone(&self) -> Self {
        Self {
            numerator: self.numerator.clone(),
            denominator: self.denominator.clone(),
        }
    }

    /// Copies a [`RationalPolynomial`] into `self`, reusing `self`'s memory where possible.
    ///
    /// The numerator polynomial and the denominator are copied with their own `clone_from`s,
    /// which reuse `self`'s memory where they can.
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
    /// use malachite_q::rational_polynomial::RationalPolynomial;
    ///
    /// let mut x = RationalPolynomial::from_str("1/3*x+1000000000000000000000000").unwrap();
    /// x.clone_from(&RationalPolynomial::from_str("1/2*x^2+1/3*x+1/4").unwrap());
    /// assert_eq!(x.to_string(), "1/2*x^2+1/3*x+1/4");
    /// ```
    #[inline]
    fn clone_from(&mut self, source: &Self) {
        self.numerator.clone_from(&source.numerator);
        self.denominator.clone_from(&source.denominator);
    }
}
