// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::integer_matrix::IntegerMatrix;
use crate::integer_matrix::linear_algebra::lll_reduce::{
    ExactLllParams, IntegralGramSchmidt, leading_zero_rows,
};
use malachite_base::num::linear_algebra::lll::LllParams;
use malachite_base::num::linear_algebra::traits::IsLllReduced;

impl IsLllReduced for IntegerMatrix {
    /// Determines whether the rows of an [`IntegerMatrix`], after any leading zero rows, form a
    /// $(\delta, \eta)$-LLL-reduced basis.
    ///
    /// The rows after the leading zero rows must be linearly independent, size-reduced, $|\mu_{ij}|
    /// \leq \eta$, and satisfy Lovász's condition; see [`LllParams`]. A matrix with at most one
    /// nonzero row after its leading zero rows is reduced. The result of
    /// [`lll_reduce`](malachite_base::num::linear_algebra::traits::LllReduce::lll_reduce) is always
    /// reduced. The test is exact: the Gram–Schmidt data are computed as integers.
    ///
    /// # Worst-case complexity
    /// $T(d, n, b) = O(d^2 (d + n) d b \log (db) \log\log (db))$
    ///
    /// $M(d, n, b) = O(d^3 b)$
    ///
    /// where $T$ is time, $M$ is additional memory, $d$ is the height of the matrix, $n$ is its
    /// width, and $b$ is the maximum number of significant bits of its elements.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::linear_algebra::lll::LllParams;
    /// use malachite_base::num::linear_algebra::traits::IsLllReduced;
    /// use malachite_nz::integer_matrix::IntegerMatrix;
    ///
    /// let params = LllParams::default();
    /// assert!(
    ///     IntegerMatrix::from_str("[1, 0; 0, 1]")
    ///         .unwrap()
    ///         .is_lll_reduced(params)
    /// );
    /// assert!(
    ///     !IntegerMatrix::from_str("[1, 0; 5, 1]")
    ///         .unwrap()
    ///         .is_lll_reduced(params)
    /// );
    /// assert!(
    ///     IntegerMatrix::from_str("[0, 0; 1, 0; 0, 1]")
    ///         .unwrap()
    ///         .is_lll_reduced(params)
    /// );
    /// assert!(
    ///     !IntegerMatrix::from_str("[1, 0; 0, 0]")
    ///         .unwrap()
    ///         .is_lll_reduced(params)
    /// );
    /// ```
    ///
    /// This is equivalent to `fmpz_lll_is_reduced` from `fmpz_lll/is_reduced.c`, FLINT 3.7.0-dev,
    /// for a basis given by its rows.
    fn is_lll_reduced(&self, params: LllParams) -> bool {
        let n = self.width;
        let zeros = leading_zero_rows(&self.elements, self.height, n);
        let rows = &self.elements[zeros * n..];
        let m = self.height - zeros;
        if m <= 1 {
            return true;
        }
        let params = ExactLllParams::new(params);
        let mut gs = IntegralGramSchmidt::new(m);
        for i in 0..m {
            if !gs.add_row(rows, n, m, i) {
                return false;
            }
            for j in 0..i {
                if params.exceeds_eta(&gs.lambda[i * m + j], &gs.d[j + 1]) {
                    return false;
                }
            }
            if i != 0
                && !params.satisfies_lovasz(
                    &gs.d[i - 1],
                    &gs.d[i],
                    &gs.d[i + 1],
                    &gs.lambda[i * m + i - 1],
                )
            {
                return false;
            }
        }
        true
    }
}
