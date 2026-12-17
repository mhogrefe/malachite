// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::integer::Integer;
use crate::integer_matrix::IntegerMatrix;
use crate::integer_matrix::linear_algebra::is_lll_reduced_d::certify_lll_reduced;
use crate::integer_matrix::linear_algebra::lll_reduce::{
    ExactLllParams, IntegralGramSchmidt, leading_zero_rows,
};
use malachite_base::num::linear_algebra::lll::LllParams;
use malachite_base::num::linear_algebra::traits::IsLllReduced;
use malachite_base::num::logic::traits::SignificantBits;

impl IsLllReduced for IntegerMatrix {
    /// Determines whether the rows of an [`IntegerMatrix`], after any leading zero rows, form a
    /// $(\delta, \eta)$-LLL-reduced basis.
    ///
    /// The rows after the leading zero rows must be linearly independent, size-reduced, $|\mu_{ij}|
    /// \leq \eta$, and satisfy Lovász's condition; see [`LllParams`]. A matrix with at most one
    /// nonzero row after its leading zero rows is reduced. The result of
    /// [`lll_reduce`](malachite_base::num::linear_algebra::traits::LllReduce::lll_reduce) is always
    /// reduced. The answer is always exact. When the elements are large, a floating-point test with
    /// rigorous error bounds is tried first; otherwise, or if it is inconclusive, the
    /// Gram–Schmidt data are computed exactly, as integers.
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
        m <= 1
            || certificate_worthwhile(
                m,
                n,
                rows.iter()
                    .map(SignificantBits::significant_bits)
                    .max()
                    .unwrap(),
            ) && certify_lll_reduced(rows, m, n, params)
            || is_lll_reduced_exact(rows, m, n, params)
    }
}

// Whether the certificate `certify_lll_reduced` is worth trying on `m` rows of width `n` whose
// elements have at most `bits` significant bits. The cost of the certificate hardly depends on the
// size of the elements, while the cost of the exact test grows with it, so below a threshold the
// exact test is faster even when the certificate succeeds. The thresholds were measured on reduced
// bases of random matrices; the certificate is relatively more expensive for very few rows and for
// rows much wider than their number.
const fn certificate_worthwhile(m: usize, n: usize, bits: u64) -> bool {
    bits >= if m <= 4 {
        256
    } else if n << 1 >= 3 * m {
        128
    } else {
        64
    }
}

// Determines exactly whether `rows`, the `m` rows of width `n` of a matrix with no leading zero
// rows, form a reduced basis. A matrix with at most one row is reduced.
pub(crate) fn is_lll_reduced_exact(
    rows: &[Integer],
    m: usize,
    n: usize,
    params: LllParams,
) -> bool {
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
