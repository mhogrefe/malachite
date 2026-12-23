// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::integer_matrix::IntegerMatrix;
use crate::integer_matrix::linear_algebra::lll_reduce_gram::lll_reduce_gram_helper;
use crate::natural::Natural;
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::linear_algebra::lll::LllParams;
use malachite_base::num::linear_algebra::traits::LllReduceGramWithRemovalAndTransform;

impl LllReduceGramWithRemovalAndTransform<&Natural> for IntegerMatrix {
    type Output = (Self, Self, u64);

    /// LLL-reduces a basis given by its Gram matrix $G$, an [`IntegerMatrix`], with removal, giving
    /// the result together with a transformation matrix, taking $G$ by value.
    ///
    /// The result and the number $d'$ of vectors kept are those that
    /// [`lll_reduce_gram_with_removal`](malachite_base::num::linear_algebra::traits::LllReduceGramWithRemoval::lll_reduce_gram_with_removal)
    /// returns, and the transformation matrix is a unimodular matrix $U$ such that the result is
    /// $UGU^T$: if $G$ is the Gram matrix of a basis $B$, given by its rows, the result is the Gram
    /// matrix of the basis $UB$. $U$ is not unique, and only these properties are promised.
    ///
    /// # Worst-case complexity
    /// $T(d, b) = O(d^4 b^2 \log (db) \log\log (db))$
    ///
    /// $M(d, b) = O(d^3 b)$
    ///
    /// where $T$ is time, $M$ is additional memory, $d$ is the height of the matrix, and $b$ is the
    /// maximum number of significant bits of its elements and of `bound`. The reduction is usually
    /// much faster: it is first attempted with floating-point Gram–Schmidt data, and the bound is
    /// that of the exact algorithm that finishes it when that fails. If the vectors are linearly
    /// dependent and the floating-point attempts fail, the Hermite normal form of the matrix is
    /// computed first.
    ///
    /// # Panics
    /// Panics if the matrix is not square or not symmetric. If it is symmetric but not positive
    /// semidefinite, the result is unspecified, and the function may panic.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::basic::traits::One;
    /// use malachite_base::num::linear_algebra::lll::LllParams;
    /// use malachite_base::num::linear_algebra::traits::LllReduceGramWithRemovalAndTransform;
    /// use malachite_nz::integer_matrix::IntegerMatrix;
    /// use malachite_nz::natural::Natural;
    ///
    /// // The Gram matrix of the basis [1, 1, 1; -1, 0, 2; 3, 5, 6].
    /// let g = IntegerMatrix::from_str("[3, 1, 14; 1, 5, 9; 14, 9, 70]").unwrap();
    /// let (h, u, newd) =
    ///     g.lll_reduce_gram_with_removal_and_transform(LllParams::default(), &Natural::ONE);
    /// assert_eq!(h.to_string(), "[1, 0, 0; 0, 2, 1; 0, 1, 5]");
    /// assert_eq!(u.to_string(), "[-4, -1, 1; 5, 1, -1; 0, 1, 0]");
    /// assert_eq!(newd, 1);
    /// ```
    #[cfg_attr(dylint_lib = "malachite_lints", expect(long_lines))]
    fn lll_reduce_gram_with_removal_and_transform(
        mut self,
        params: LllParams,
        bound: &Natural,
    ) -> (Self, Self, u64) {
        let (u, newd) = lll_reduce_gram_helper(&mut self, true, params, Some(bound));
        (self, u.unwrap(), u64::exact_from(newd))
    }
}

impl LllReduceGramWithRemovalAndTransform<&Natural> for &IntegerMatrix {
    type Output = (IntegerMatrix, IntegerMatrix, u64);

    /// LLL-reduces a basis given by its Gram matrix $G$, an [`IntegerMatrix`], with removal, giving
    /// the result together with a transformation matrix, taking $G$ by reference.
    ///
    /// The result and the number $d'$ of vectors kept are those that
    /// [`lll_reduce_gram_with_removal`](malachite_base::num::linear_algebra::traits::LllReduceGramWithRemoval::lll_reduce_gram_with_removal)
    /// returns, and the transformation matrix is a unimodular matrix $U$ such that the result is
    /// $UGU^T$: if $G$ is the Gram matrix of a basis $B$, given by its rows, the result is the Gram
    /// matrix of the basis $UB$. $U$ is not unique, and only these properties are promised.
    ///
    /// # Worst-case complexity
    /// $T(d, b) = O(d^4 b^2 \log (db) \log\log (db))$
    ///
    /// $M(d, b) = O(d^3 b)$
    ///
    /// where $T$ is time, $M$ is additional memory, $d$ is the height of the matrix, and $b$ is the
    /// maximum number of significant bits of its elements and of `bound`. The reduction is usually
    /// much faster: it is first attempted with floating-point Gram–Schmidt data, and the bound is
    /// that of the exact algorithm that finishes it when that fails. If the vectors are linearly
    /// dependent and the floating-point attempts fail, the Hermite normal form of the matrix is
    /// computed first.
    ///
    /// # Panics
    /// Panics if the matrix is not square or not symmetric. If it is symmetric but not positive
    /// semidefinite, the result is unspecified, and the function may panic.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::basic::traits::One;
    /// use malachite_base::num::linear_algebra::lll::LllParams;
    /// use malachite_base::num::linear_algebra::traits::LllReduceGramWithRemovalAndTransform;
    /// use malachite_nz::integer_matrix::IntegerMatrix;
    /// use malachite_nz::natural::Natural;
    ///
    /// // The Gram matrix of the basis [1, 1, 1; -1, 0, 2; 3, 5, 6].
    /// let g = IntegerMatrix::from_str("[3, 1, 14; 1, 5, 9; 14, 9, 70]").unwrap();
    /// let (h, u, newd) =
    ///     (&g).lll_reduce_gram_with_removal_and_transform(LllParams::default(), &Natural::ONE);
    /// assert_eq!(h.to_string(), "[1, 0, 0; 0, 2, 1; 0, 1, 5]");
    /// assert_eq!(u.to_string(), "[-4, -1, 1; 5, 1, -1; 0, 1, 0]");
    /// assert_eq!(newd, 1);
    /// ```
    #[cfg_attr(dylint_lib = "malachite_lints", expect(long_lines))]
    #[inline]
    fn lll_reduce_gram_with_removal_and_transform(
        self,
        params: LllParams,
        bound: &Natural,
    ) -> (IntegerMatrix, IntegerMatrix, u64) {
        self.clone()
            .lll_reduce_gram_with_removal_and_transform(params, bound)
    }
}
