// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::rational_matrix::RationalMatrix;
use malachite_base::matrix::Matrix;
use malachite_base::num::linear_algebra::traits::Gram;

impl Gram for RationalMatrix {
    type Output = Self;

    /// Computes the Gram matrix of the rows of a [`RationalMatrix`], taking it by value.
    ///
    /// If $A$ is $h \times w$, the Gram matrix $AA^T$ is the symmetric $h \times h$ matrix whose
    /// element in row $i$ and column $j$ is the dot product of rows $i$ and $j$ of $A$. If $A$ has
    /// no columns, it is the zero matrix. It is computed as the product of $A$ and its transpose.
    ///
    /// $$
    /// f(A) = AA^T.
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(h, w, m) = O(h^2 wm \log m \log\log m)$
    ///
    /// $M(h, w, m) = O((h^2 + hw)m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $h$ is the height of the matrix, $w$ is its
    /// width, and $m$ is the sum of the largest number of significant bits of the numerator or
    /// denominator of any of its elements and the number of significant bits of the least common
    /// multiple of the denominators in any of its rows.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::linear_algebra::traits::Gram;
    /// use malachite_q::rational_matrix::RationalMatrix;
    ///
    /// let a = RationalMatrix::from_str("[1/2, 1; 0, 2/3]").unwrap();
    /// assert_eq!(a.gram().to_string(), "[5/4, 2/3; 2/3, 4/9]");
    ///
    /// let a = RationalMatrix::from_str("[]_{2,0}").unwrap();
    /// assert_eq!(a.gram().to_string(), "[0, 0; 0, 0]");
    /// ```
    ///
    /// This is the rational version of `fmpz_mat_gram` from `fmpz_mat/gram.c`, FLINT 3.7.0-dev;
    /// FLINT has no `fmpq_mat_gram`.
    #[inline]
    fn gram(self) -> Self {
        (&self).gram()
    }
}

impl Gram for &RationalMatrix {
    type Output = RationalMatrix;

    /// Computes the Gram matrix of the rows of a [`RationalMatrix`], taking it by reference.
    ///
    /// If $A$ is $h \times w$, the Gram matrix $AA^T$ is the symmetric $h \times h$ matrix whose
    /// element in row $i$ and column $j$ is the dot product of rows $i$ and $j$ of $A$. If $A$ has
    /// no columns, it is the zero matrix. It is computed as the product of $A$ and its transpose.
    ///
    /// $$
    /// f(A) = AA^T.
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(h, w, m) = O(h^2 wm \log m \log\log m)$
    ///
    /// $M(h, w, m) = O((h^2 + hw)m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $h$ is the height of the matrix, $w$ is its
    /// width, and $m$ is the sum of the largest number of significant bits of the numerator or
    /// denominator of any of its elements and the number of significant bits of the least common
    /// multiple of the denominators in any of its rows.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::linear_algebra::traits::Gram;
    /// use malachite_q::rational_matrix::RationalMatrix;
    ///
    /// let a = RationalMatrix::from_str("[1/2, 1; 0, 2/3]").unwrap();
    /// assert_eq!((&a).gram().to_string(), "[5/4, 2/3; 2/3, 4/9]");
    ///
    /// let a = RationalMatrix::from_str("[]_{2,0}").unwrap();
    /// assert_eq!((&a).gram().to_string(), "[0, 0; 0, 0]");
    /// ```
    ///
    /// This is the rational version of `fmpz_mat_gram` from `fmpz_mat/gram.c`, FLINT 3.7.0-dev;
    /// FLINT has no `fmpq_mat_gram`.
    fn gram(self) -> RationalMatrix {
        self * self.transpose()
    }
}
