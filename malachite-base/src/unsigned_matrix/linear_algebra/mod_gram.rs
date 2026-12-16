// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::matrix::Matrix;
use crate::num::basic::unsigneds::PrimitiveUnsigned;
use crate::num::linear_algebra::traits::ModGram;
use crate::num::modular::traits::ModMul;
use crate::unsigned_matrix::UnsignedMatrix;

impl<T: PrimitiveUnsigned> ModGram<T> for UnsignedMatrix<T> {
    type Output = Self;

    /// Computes the Gram matrix of the rows of an [`UnsignedMatrix`] modulo $m$, taking it by
    /// value.
    ///
    /// The elements of the matrix must already be reduced modulo $m$. If $A$ is $h \times w$, the
    /// Gram matrix is the symmetric $h \times h$ matrix whose element in row $i$ and column $j$ is
    /// the dot product of rows $i$ and $j$ of $A$, reduced modulo $m$. If $A$ has no columns, it is
    /// the zero matrix. It is computed as the product of $A$ and its transpose modulo $m$.
    ///
    /// $$
    /// f(A) = AA^T.
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(h, w) = O(h^2w)$
    ///
    /// $M(h, w) = O(h^2 + hw)$
    ///
    /// where $T$ is time, $M$ is additional memory, $h$ is the height of the matrix, and $w$ is its
    /// width.
    ///
    /// # Panics
    /// Panics if $m$ is 0 or if any element is not reduced modulo $m$.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::linear_algebra::traits::ModGram;
    /// use malachite_base::unsigned_matrix::UnsignedMatrix;
    ///
    /// let a = UnsignedMatrix::<u64>::from_str("[1, 2; 3, 4]").unwrap();
    /// assert_eq!(a.mod_gram(7).to_string(), "[5, 4; 4, 4]");
    ///
    /// let a = UnsignedMatrix::<u8>::from_str("[]_{2,0}").unwrap();
    /// assert_eq!(a.mod_gram(5).to_string(), "[0, 0; 0, 0]");
    /// ```
    ///
    /// This is the modular version of `fmpz_mat_gram` from `fmpz_mat/gram.c`, FLINT 3.7.0-dev;
    /// FLINT has no `nmod_mat_gram`.
    #[inline]
    fn mod_gram(self, m: T) -> Self {
        (&self).mod_gram(m)
    }
}

impl<T: PrimitiveUnsigned> ModGram<T> for &UnsignedMatrix<T> {
    type Output = UnsignedMatrix<T>;

    /// Computes the Gram matrix of the rows of an [`UnsignedMatrix`] modulo $m$, taking it by
    /// reference.
    ///
    /// The elements of the matrix must already be reduced modulo $m$. If $A$ is $h \times w$, the
    /// Gram matrix is the symmetric $h \times h$ matrix whose element in row $i$ and column $j$ is
    /// the dot product of rows $i$ and $j$ of $A$, reduced modulo $m$. If $A$ has no columns, it is
    /// the zero matrix. It is computed as the product of $A$ and its transpose modulo $m$.
    ///
    /// $$
    /// f(A) = AA^T.
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(h, w) = O(h^2w)$
    ///
    /// $M(h, w) = O(h^2 + hw)$
    ///
    /// where $T$ is time, $M$ is additional memory, $h$ is the height of the matrix, and $w$ is its
    /// width.
    ///
    /// # Panics
    /// Panics if $m$ is 0 or if any element is not reduced modulo $m$.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::linear_algebra::traits::ModGram;
    /// use malachite_base::unsigned_matrix::UnsignedMatrix;
    ///
    /// let a = UnsignedMatrix::<u64>::from_str("[1, 2; 3, 4]").unwrap();
    /// assert_eq!((&a).mod_gram(7).to_string(), "[5, 4; 4, 4]");
    ///
    /// let a = UnsignedMatrix::<u8>::from_str("[]_{2,0}").unwrap();
    /// assert_eq!((&a).mod_gram(5).to_string(), "[0, 0; 0, 0]");
    /// ```
    ///
    /// This is the modular version of `fmpz_mat_gram` from `fmpz_mat/gram.c`, FLINT 3.7.0-dev;
    /// FLINT has no `nmod_mat_gram`.
    #[inline]
    fn mod_gram(self, m: T) -> UnsignedMatrix<T> {
        self.mod_mul(&self.transpose(), m)
    }
}
