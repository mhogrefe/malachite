// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::integer_matrix::IntegerMatrix;
use crate::integer_matrix::linear_algebra::lll_reduce::lll_reduce_helper;
use malachite_base::num::linear_algebra::lll::LllParams;
use malachite_base::num::linear_algebra::traits::LllReduceAndTransform;

impl LllReduceAndTransform for IntegerMatrix {
    type Output = (Self, Self);

    /// LLL-reduces the rows of an [`IntegerMatrix`] $A$, giving the result $B$ together with a
    /// unimodular matrix $U$ such that $UA = B$, taking $A$ by value.
    ///
    /// $B$ is the matrix returned by
    /// [`lll_reduce`](malachite_base::num::linear_algebra::traits::LllReduce::lll_reduce): its rows
    /// are a $(\delta, \eta)$-LLL-reduced basis of the lattice that the rows of $A$ generate,
    /// preceded by zero rows if they are linearly dependent. $U$ is square, with as many rows as
    /// $A$, and has determinant $\pm 1$. When the rows of $A$ are linearly independent, $U$ is
    /// determined by $A$ and $B$; otherwise, its rows that give the zero rows of $B$ are a basis of
    /// the left nullspace of $A$.
    ///
    /// # Worst-case complexity
    /// $T(d, n, b) = O(d^4 (d + n) b^2 \log (db) \log\log (db))$
    ///
    /// $M(d, n, b) = O(d^2 (d + n) b)$
    ///
    /// where $T$ is time, $M$ is additional memory, $d$ is the height of the matrix, $n$ is its
    /// width, and $b$ is the maximum number of significant bits of its elements. The reduction is
    /// usually much faster: it is first attempted with floating-point Gram–Schmidt data, and the
    /// bound is that of the exact algorithm that finishes it when that fails. If the rows are
    /// linearly dependent and the floating-point attempts fail, the Hermite normal form and its
    /// transformation are computed first.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::linear_algebra::lll::LllParams;
    /// use malachite_base::num::linear_algebra::traits::LllReduceAndTransform;
    /// use malachite_nz::integer_matrix::IntegerMatrix;
    ///
    /// let a = IntegerMatrix::from_str("[1, 1, 1; -1, 0, 2; 3, 5, 6]").unwrap();
    /// let (b, u) = a.lll_reduce_and_transform(LllParams::default());
    /// assert_eq!(b.to_string(), "[0, 1, 0; 1, 0, 1; -1, 0, 2]");
    /// assert_eq!(u.to_string(), "[-4, -1, 1; 5, 1, -1; 0, 1, 0]");
    /// ```
    fn lll_reduce_and_transform(mut self, params: LllParams) -> (Self, Self) {
        let u = lll_reduce_helper(&mut self, true, params, None).0.unwrap();
        (self, u)
    }
}

impl LllReduceAndTransform for &IntegerMatrix {
    type Output = (IntegerMatrix, IntegerMatrix);

    /// LLL-reduces the rows of an [`IntegerMatrix`] $A$, giving the result $B$ together with a
    /// unimodular matrix $U$ such that $UA = B$, taking $A$ by reference.
    ///
    /// $B$ is the matrix returned by
    /// [`lll_reduce`](malachite_base::num::linear_algebra::traits::LllReduce::lll_reduce): its rows
    /// are a $(\delta, \eta)$-LLL-reduced basis of the lattice that the rows of $A$ generate,
    /// preceded by zero rows if they are linearly dependent. $U$ is square, with as many rows as
    /// $A$, and has determinant $\pm 1$. When the rows of $A$ are linearly independent, $U$ is
    /// determined by $A$ and $B$; otherwise, its rows that give the zero rows of $B$ are a basis of
    /// the left nullspace of $A$.
    ///
    /// # Worst-case complexity
    /// $T(d, n, b) = O(d^4 (d + n) b^2 \log (db) \log\log (db))$
    ///
    /// $M(d, n, b) = O(d^2 (d + n) b)$
    ///
    /// where $T$ is time, $M$ is additional memory, $d$ is the height of the matrix, $n$ is its
    /// width, and $b$ is the maximum number of significant bits of its elements. The reduction is
    /// usually much faster: it is first attempted with floating-point Gram–Schmidt data, and the
    /// bound is that of the exact algorithm that finishes it when that fails. If the rows are
    /// linearly dependent and the floating-point attempts fail, the Hermite normal form and its
    /// transformation are computed first.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::linear_algebra::lll::LllParams;
    /// use malachite_base::num::linear_algebra::traits::LllReduceAndTransform;
    /// use malachite_nz::integer_matrix::IntegerMatrix;
    ///
    /// let a = IntegerMatrix::from_str("[1, 1, 1; -1, 0, 2; 3, 5, 6]").unwrap();
    /// let (b, u) = (&a).lll_reduce_and_transform(LllParams::default());
    /// assert_eq!(b.to_string(), "[0, 1, 0; 1, 0, 1; -1, 0, 2]");
    /// assert_eq!(u.to_string(), "[-4, -1, 1; 5, 1, -1; 0, 1, 0]");
    /// ```
    #[inline]
    fn lll_reduce_and_transform(self, params: LllParams) -> (IntegerMatrix, IntegerMatrix) {
        self.clone().lll_reduce_and_transform(params)
    }
}
