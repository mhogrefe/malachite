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
use malachite_base::num::linear_algebra::traits::{
    LllReduceGramWithRemoval, LllReduceGramWithRemovalAssign,
};

impl LllReduceGramWithRemoval<&Natural> for IntegerMatrix {
    type Output = (Self, u64);

    /// LLL-reduces a basis given by its Gram matrix, an [`IntegerMatrix`], with removal, taking it
    /// by value.
    ///
    /// The matrix $G$ must be the Gram matrix $BB^T$ of some basis $B$, given by its rows: it must
    /// be symmetric and positive semidefinite. The result is the Gram matrix of a basis of the
    /// lattice that the rows of $B$ generate that is LLL-reduced with removal, as
    /// [`lll_reduce_with_removal`](malachite_base::num::linear_algebra::traits::LllReduceWithRemoval::lll_reduce_with_removal)
    /// promises for the rows of a matrix: its first $d'$ vectors, after any leading zero vectors,
    /// are $(\delta, \eta)$-LLL-reduced, in the sense of [`LllParams`], and its remaining vectors
    /// have squared Gram–Schmidt lengths greater than `bound`, with $d'$ as small as possible.
    /// The result is $UGU^T$ for a unimodular matrix $U$, and is returned together with $d'$.
    ///
    /// A Gram matrix that is already reduced is returned unchanged, with the smallest possible
    /// $d'$. Otherwise, a reduced basis is not unique, and only the properties above are promised:
    /// the result for a given input may change in future versions.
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
    /// use malachite_base::num::linear_algebra::traits::LllReduceGramWithRemoval;
    /// use malachite_nz::integer_matrix::IntegerMatrix;
    /// use malachite_nz::natural::Natural;
    ///
    /// // The Gram matrix of the basis [1, 1, 1; -1, 0, 2; 3, 5, 6].
    /// let g = IntegerMatrix::from_str("[3, 1, 14; 1, 5, 9; 14, 9, 70]").unwrap();
    /// let (h, newd) = g.lll_reduce_gram_with_removal(LllParams::default(), &Natural::ONE);
    /// // Only the first vector, of squared length 1, is kept.
    /// assert_eq!(h.to_string(), "[1, 0, 0; 0, 2, 1; 0, 1, 5]");
    /// assert_eq!(newd, 1);
    /// ```
    #[cfg_attr(dylint_lib = "malachite_lints", expect(long_lines))]
    fn lll_reduce_gram_with_removal(mut self, params: LllParams, bound: &Natural) -> (Self, u64) {
        let newd = u64::exact_from(lll_reduce_gram_helper(&mut self, false, params, Some(bound)).1);
        (self, newd)
    }
}

impl LllReduceGramWithRemoval<&Natural> for &IntegerMatrix {
    type Output = (IntegerMatrix, u64);

    /// LLL-reduces a basis given by its Gram matrix, an [`IntegerMatrix`], with removal, taking it
    /// by reference.
    ///
    /// The matrix $G$ must be the Gram matrix $BB^T$ of some basis $B$, given by its rows: it must
    /// be symmetric and positive semidefinite. The result is the Gram matrix of a basis of the
    /// lattice that the rows of $B$ generate that is LLL-reduced with removal, as
    /// [`lll_reduce_with_removal`](malachite_base::num::linear_algebra::traits::LllReduceWithRemoval::lll_reduce_with_removal)
    /// promises for the rows of a matrix: its first $d'$ vectors, after any leading zero vectors,
    /// are $(\delta, \eta)$-LLL-reduced, in the sense of [`LllParams`], and its remaining vectors
    /// have squared Gram–Schmidt lengths greater than `bound`, with $d'$ as small as possible.
    /// The result is $UGU^T$ for a unimodular matrix $U$, and is returned together with $d'$.
    ///
    /// A Gram matrix that is already reduced is returned unchanged, with the smallest possible
    /// $d'$. Otherwise, a reduced basis is not unique, and only the properties above are promised:
    /// the result for a given input may change in future versions.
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
    /// use malachite_base::num::linear_algebra::traits::LllReduceGramWithRemoval;
    /// use malachite_nz::integer_matrix::IntegerMatrix;
    /// use malachite_nz::natural::Natural;
    ///
    /// // The Gram matrix of the basis [1, 1, 1; -1, 0, 2; 3, 5, 6].
    /// let g = IntegerMatrix::from_str("[3, 1, 14; 1, 5, 9; 14, 9, 70]").unwrap();
    /// let (h, newd) = (&g).lll_reduce_gram_with_removal(LllParams::default(), &Natural::ONE);
    /// // Only the first vector, of squared length 1, is kept.
    /// assert_eq!(h.to_string(), "[1, 0, 0; 0, 2, 1; 0, 1, 5]");
    /// assert_eq!(newd, 1);
    /// ```
    #[cfg_attr(dylint_lib = "malachite_lints", expect(long_lines))]
    #[inline]
    fn lll_reduce_gram_with_removal(
        self,
        params: LllParams,
        bound: &Natural,
    ) -> (IntegerMatrix, u64) {
        self.clone().lll_reduce_gram_with_removal(params, bound)
    }
}

impl LllReduceGramWithRemovalAssign<&Natural> for IntegerMatrix {
    /// LLL-reduces a basis given by its Gram matrix, an [`IntegerMatrix`], with removal, in place,
    /// returning the number $d'$ of vectors that are kept.
    ///
    /// See [`lll_reduce_gram_with_removal`](LllReduceGramWithRemoval::lll_reduce_gram_with_removal)
    /// for what the result is.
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
    /// use malachite_base::num::linear_algebra::traits::LllReduceGramWithRemovalAssign;
    /// use malachite_nz::integer_matrix::IntegerMatrix;
    /// use malachite_nz::natural::Natural;
    ///
    /// // The Gram matrix of the basis [1, 1, 1; -1, 0, 2; 3, 5, 6].
    /// let mut g = IntegerMatrix::from_str("[3, 1, 14; 1, 5, 9; 14, 9, 70]").unwrap();
    /// // Only the first vector, of squared length 1, is kept.
    /// assert_eq!(
    ///     g.lll_reduce_gram_with_removal_assign(LllParams::default(), &Natural::ONE),
    ///     1
    /// );
    /// assert_eq!(g.to_string(), "[1, 0, 0; 0, 2, 1; 0, 1, 5]");
    /// ```
    #[inline]
    fn lll_reduce_gram_with_removal_assign(&mut self, params: LllParams, bound: &Natural) -> u64 {
        u64::exact_from(lll_reduce_gram_helper(self, false, params, Some(bound)).1)
    }
}
