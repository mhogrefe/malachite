// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::integer_matrix::IntegerMatrix;
use crate::integer_matrix::linear_algebra::lll_reduce::lll_reduce_helper;
use crate::natural::Natural;
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::linear_algebra::lll::LllParams;
use malachite_base::num::linear_algebra::traits::LllReduceWithRemovalAndTransform;

impl LllReduceWithRemovalAndTransform<&Natural> for IntegerMatrix {
    type Output = (Self, Self, u64);

    /// LLL-reduces the rows of an [`IntegerMatrix`] with removal, taking it by value. Returns the
    /// result, the transformation matrix, and the number of rows kept.
    ///
    /// Let $d'$ be the number of rows kept. The first $d'$ rows of the result, after any leading
    /// zero rows, are a $(\delta, \eta)$-LLL-reduced basis, in the sense of [`LllParams`]; every
    /// later row has a squared Gram–Schmidt length greater than `bound`; and $d'$ is as small as
    /// possible, so that row $d' - 1$, if there is one, has a squared Gram–Schmidt length at most
    /// `bound`. All the rows together are a basis of the lattice that the rows of the input
    /// generate, preceded by zero rows if they are linearly dependent, and the result has the same
    /// shape as the input. Every vector of the lattice whose squared length is at most `bound` is a
    /// combination of the first $d'$ rows. The rows after the first $d'$ are not necessarily
    /// reduced.
    ///
    /// The transformation matrix $U$ is unimodular and satisfies $UA = B$, where $A$ is the input
    /// and $B$ the result. A matrix that is already reduced, in the sense of
    /// [`LllReduce`](malachite_base::num::linear_algebra::traits::LllReduce), is returned
    /// unchanged, with $U = I$. Otherwise, the basis returned for a given input may change in
    /// future versions; only the properties above are promised.
    ///
    /// # Worst-case complexity
    /// $T(d, n, b) = O(d^4 n b^2 \log (db) \log\log (db))$
    ///
    /// $M(d, n, b) = O(d^2 (d + n) b)$
    ///
    /// where $T$ is time, $M$ is additional memory, $d$ is the height of the matrix, $n$ is its
    /// width, and $b$ is the maximum number of significant bits of its elements and of `bound`. The
    /// reduction is usually much faster: it is first attempted with floating-point Gram–Schmidt
    /// data, and the bound is that of the exact algorithm that finishes it when that fails.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::basic::traits::One;
    /// use malachite_base::num::linear_algebra::lll::LllParams;
    /// use malachite_base::num::linear_algebra::traits::LllReduceWithRemovalAndTransform;
    /// use malachite_nz::integer_matrix::IntegerMatrix;
    /// use malachite_nz::natural::Natural;
    ///
    /// let a = IntegerMatrix::from_str("[1, 1, 1; -1, 0, 2; 3, 5, 6]").unwrap();
    /// let (b, u, newd) = a
    ///     .clone()
    ///     .lll_reduce_with_removal_and_transform(LllParams::default(), &Natural::ONE);
    /// assert_eq!(b.to_string(), "[0, 1, 0; 1, 0, 1; -1, 0, 2]");
    /// assert_eq!(u.to_string(), "[-4, -1, 1; 5, 1, -1; 0, 1, 0]");
    /// assert_eq!(newd, 1);
    /// assert_eq!(u * a, b);
    /// ```
    fn lll_reduce_with_removal_and_transform(
        mut self,
        params: LllParams,
        bound: &Natural,
    ) -> (Self, Self, u64) {
        let (u, newd) = lll_reduce_helper(&mut self, true, params, Some(bound));
        (self, u.unwrap(), u64::exact_from(newd))
    }
}

impl LllReduceWithRemovalAndTransform<&Natural> for &IntegerMatrix {
    type Output = (IntegerMatrix, IntegerMatrix, u64);

    /// LLL-reduces the rows of an [`IntegerMatrix`] with removal, taking it by reference. Returns
    /// the result, the transformation matrix, and the number of rows kept.
    ///
    /// Let $d'$ be the number of rows kept. The first $d'$ rows of the result, after any leading
    /// zero rows, are a $(\delta, \eta)$-LLL-reduced basis, in the sense of [`LllParams`]; every
    /// later row has a squared Gram–Schmidt length greater than `bound`; and $d'$ is as small as
    /// possible, so that row $d' - 1$, if there is one, has a squared Gram–Schmidt length at most
    /// `bound`. All the rows together are a basis of the lattice that the rows of the input
    /// generate, preceded by zero rows if they are linearly dependent, and the result has the same
    /// shape as the input. Every vector of the lattice whose squared length is at most `bound` is a
    /// combination of the first $d'$ rows. The rows after the first $d'$ are not necessarily
    /// reduced.
    ///
    /// The transformation matrix $U$ is unimodular and satisfies $UA = B$, where $A$ is the input
    /// and $B$ the result. A matrix that is already reduced, in the sense of
    /// [`LllReduce`](malachite_base::num::linear_algebra::traits::LllReduce), is returned
    /// unchanged, with $U = I$. Otherwise, the basis returned for a given input may change in
    /// future versions; only the properties above are promised.
    ///
    /// # Worst-case complexity
    /// $T(d, n, b) = O(d^4 n b^2 \log (db) \log\log (db))$
    ///
    /// $M(d, n, b) = O(d^2 (d + n) b)$
    ///
    /// where $T$ is time, $M$ is additional memory, $d$ is the height of the matrix, $n$ is its
    /// width, and $b$ is the maximum number of significant bits of its elements and of `bound`. The
    /// reduction is usually much faster: it is first attempted with floating-point Gram–Schmidt
    /// data, and the bound is that of the exact algorithm that finishes it when that fails.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::basic::traits::One;
    /// use malachite_base::num::linear_algebra::lll::LllParams;
    /// use malachite_base::num::linear_algebra::traits::LllReduceWithRemovalAndTransform;
    /// use malachite_nz::integer_matrix::IntegerMatrix;
    /// use malachite_nz::natural::Natural;
    ///
    /// let a = IntegerMatrix::from_str("[1, 1, 1; -1, 0, 2; 3, 5, 6]").unwrap();
    /// let (b, u, newd) =
    ///     (&a).lll_reduce_with_removal_and_transform(LllParams::default(), &Natural::ONE);
    /// assert_eq!(b.to_string(), "[0, 1, 0; 1, 0, 1; -1, 0, 2]");
    /// assert_eq!(u.to_string(), "[-4, -1, 1; 5, 1, -1; 0, 1, 0]");
    /// assert_eq!(newd, 1);
    /// assert_eq!(u * a, b);
    /// ```
    #[inline]
    fn lll_reduce_with_removal_and_transform(
        self,
        params: LllParams,
        bound: &Natural,
    ) -> (IntegerMatrix, IntegerMatrix, u64) {
        self.clone()
            .lll_reduce_with_removal_and_transform(params, bound)
    }
}
