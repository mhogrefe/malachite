// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::Rational;
use crate::rational_matrix::RationalMatrix;
use alloc::vec::Vec;
use malachite_base::matrix::Matrix;
use malachite_base::num::conversion::traits::ExactFrom;

impl RationalMatrix {
    /// Returns the Hilbert matrix of a given shape: the matrix whose element in row $i$ and column
    /// $j$, counting from 0, is $1/(i + j + 1)$.
    ///
    /// The matrix need not be square. A square Hilbert matrix is symmetric, positive definite, and
    /// notoriously ill-conditioned, which makes it a standard test of exact and approximate linear
    /// algebra.
    ///
    /// $$
    /// f(h, w) = H, \quad \text{where} \quad H_{ij} = \frac{1}{i + j + 1}.
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `height * width`.
    ///
    /// # Panics
    /// Panics if the number of elements does not fit in a `usize`.
    ///
    /// # Examples
    /// ```
    /// use malachite_q::rational_matrix::RationalMatrix;
    ///
    /// assert_eq!(
    ///     RationalMatrix::hilbert(3, 3).to_string(),
    ///     "[1, 1/2, 1/3; 1/2, 1/3, 1/4; 1/3, 1/4, 1/5]"
    /// );
    /// assert_eq!(
    ///     RationalMatrix::hilbert(2, 4).to_string(),
    ///     "[1, 1/2, 1/3, 1/4; 1/2, 1/3, 1/4, 1/5]"
    /// );
    /// assert_eq!(RationalMatrix::hilbert(0, 3).to_string(), "[]_{0,3}");
    /// ```
    ///
    /// This is equivalent to `fmpq_mat_hilbert_matrix` from `fmpq_mat/hilbert_matrix.c`, FLINT
    /// 3.7.0-dev.
    pub fn hilbert(height: u64, width: u64) -> Self {
        let mut elements = Vec::with_capacity(usize::exact_from(height * width));
        for i in 0..height {
            elements.extend((0..width).map(|j| Rational::from_unsigneds(1, i + j + 1)));
        }
        Self::from_owned_elements(height, width, elements)
    }
}
