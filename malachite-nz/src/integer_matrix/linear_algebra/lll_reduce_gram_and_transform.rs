// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::integer_matrix::IntegerMatrix;
use crate::integer_matrix::linear_algebra::lll_reduce_gram::lll_reduce_gram_helper;
use malachite_base::num::linear_algebra::lll::LllParams;
use malachite_base::num::linear_algebra::traits::LllReduceGramAndTransform;

impl LllReduceGramAndTransform for IntegerMatrix {
    type Output = (Self, Self);

    /// LLL-reduces a basis given by its Gram matrix $G$, an [`IntegerMatrix`], giving the result
    /// together with a transformation matrix, taking $G$ by value.
    ///
    /// The result is the Gram matrix that
    /// [`lll_reduce_gram`](malachite_base::num::linear_algebra::traits::LllReduceGram::lll_reduce_gram)
    /// returns, together with a unimodular matrix $U$ such that it is $UGU^T$: if $G$ is the Gram
    /// matrix of a basis $B$, given by its rows, the result is the Gram matrix of the basis $UB$.
    /// $U$ is not unique, and only these properties are promised.
    ///
    /// # Worst-case complexity
    /// $T(d, b) = O(d^4 b^2 \log (db) \log\log (db))$
    ///
    /// $M(d, b) = O(d^3 b)$
    ///
    /// where $T$ is time, $M$ is additional memory, $d$ is the height of the matrix, and $b$ is the
    /// maximum number of significant bits of its elements. The reduction is usually much faster: it
    /// is first attempted with floating-point Gram–Schmidt data, and the bound is that of the
    /// exact algorithm that finishes it when that fails. If the vectors are linearly dependent and
    /// the floating-point attempts fail, the Hermite normal form of the matrix is computed first.
    ///
    /// # Panics
    /// Panics if the matrix is not square or not symmetric. If it is symmetric but not positive
    /// semidefinite, the result is unspecified, and the function may panic.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::linear_algebra::lll::LllParams;
    /// use malachite_base::num::linear_algebra::traits::LllReduceGramAndTransform;
    /// use malachite_nz::integer_matrix::IntegerMatrix;
    ///
    /// // The Gram matrix of the basis [1, 1, 1; -1, 0, 2; 3, 5, 6].
    /// let g = IntegerMatrix::from_str("[3, 1, 14; 1, 5, 9; 14, 9, 70]").unwrap();
    /// let (h, u) = g.lll_reduce_gram_and_transform(LllParams::default());
    /// assert_eq!(h.to_string(), "[1, 0, 0; 0, 2, 1; 0, 1, 5]");
    /// assert_eq!(u.to_string(), "[-4, -1, 1; 5, 1, -1; 0, 1, 0]");
    ///
    /// // Dependent vectors give zero vectors first: the Gram matrix of [2, 4; 3, 6; 1, 1].
    /// let g = IntegerMatrix::from_str("[20, 30, 6; 30, 45, 9; 6, 9, 2]").unwrap();
    /// let (h, u) = g.lll_reduce_gram_and_transform(LllParams::default());
    /// assert_eq!(h.to_string(), "[0, 0, 0; 0, 1, 0; 0, 0, 1]");
    /// assert_eq!(u.to_string(), "[3, -2, 0; 1, -1, 1; 1, -1, 2]");
    /// ```
    #[cfg_attr(dylint_lib = "malachite_lints", expect(long_lines))]
    fn lll_reduce_gram_and_transform(mut self, params: LllParams) -> (Self, Self) {
        let u = lll_reduce_gram_helper(&mut self, true, params, None)
            .0
            .unwrap();
        (self, u)
    }
}

impl LllReduceGramAndTransform for &IntegerMatrix {
    type Output = (IntegerMatrix, IntegerMatrix);

    /// LLL-reduces a basis given by its Gram matrix $G$, an [`IntegerMatrix`], giving the result
    /// together with a transformation matrix, taking $G$ by reference.
    ///
    /// The result is the Gram matrix that
    /// [`lll_reduce_gram`](malachite_base::num::linear_algebra::traits::LllReduceGram::lll_reduce_gram)
    /// returns, together with a unimodular matrix $U$ such that it is $UGU^T$: if $G$ is the Gram
    /// matrix of a basis $B$, given by its rows, the result is the Gram matrix of the basis $UB$.
    /// $U$ is not unique, and only these properties are promised.
    ///
    /// # Worst-case complexity
    /// $T(d, b) = O(d^4 b^2 \log (db) \log\log (db))$
    ///
    /// $M(d, b) = O(d^3 b)$
    ///
    /// where $T$ is time, $M$ is additional memory, $d$ is the height of the matrix, and $b$ is the
    /// maximum number of significant bits of its elements. The reduction is usually much faster: it
    /// is first attempted with floating-point Gram–Schmidt data, and the bound is that of the
    /// exact algorithm that finishes it when that fails. If the vectors are linearly dependent and
    /// the floating-point attempts fail, the Hermite normal form of the matrix is computed first.
    ///
    /// # Panics
    /// Panics if the matrix is not square or not symmetric. If it is symmetric but not positive
    /// semidefinite, the result is unspecified, and the function may panic.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::linear_algebra::lll::LllParams;
    /// use malachite_base::num::linear_algebra::traits::LllReduceGramAndTransform;
    /// use malachite_nz::integer_matrix::IntegerMatrix;
    ///
    /// // The Gram matrix of the basis [1, 1, 1; -1, 0, 2; 3, 5, 6].
    /// let g = IntegerMatrix::from_str("[3, 1, 14; 1, 5, 9; 14, 9, 70]").unwrap();
    /// let (h, u) = (&g).lll_reduce_gram_and_transform(LllParams::default());
    /// assert_eq!(h.to_string(), "[1, 0, 0; 0, 2, 1; 0, 1, 5]");
    /// assert_eq!(u.to_string(), "[-4, -1, 1; 5, 1, -1; 0, 1, 0]");
    ///
    /// // Dependent vectors give zero vectors first: the Gram matrix of [2, 4; 3, 6; 1, 1].
    /// let g = IntegerMatrix::from_str("[20, 30, 6; 30, 45, 9; 6, 9, 2]").unwrap();
    /// let (h, u) = (&g).lll_reduce_gram_and_transform(LllParams::default());
    /// assert_eq!(h.to_string(), "[0, 0, 0; 0, 1, 0; 0, 0, 1]");
    /// assert_eq!(u.to_string(), "[3, -2, 0; 1, -1, 1; 1, -1, 2]");
    /// ```
    #[cfg_attr(dylint_lib = "malachite_lints", expect(long_lines))]
    #[inline]
    fn lll_reduce_gram_and_transform(self, params: LllParams) -> (IntegerMatrix, IntegerMatrix) {
        self.clone().lll_reduce_gram_and_transform(params)
    }
}
