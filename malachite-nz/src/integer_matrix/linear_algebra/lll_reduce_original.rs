// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::integer_matrix::IntegerMatrix;
use crate::integer_matrix::linear_algebra::lll_reduce::lll_original;
use malachite_base::num::linear_algebra::lll::LllParams;

impl IntegerMatrix {
    /// LLL-reduces the linearly independent rows of an [`IntegerMatrix`] in place, by the original
    /// algorithm of Lenstra, Lenstra, and Lovász, giving the same basis as FLINT's
    /// `fmpz_mat_lll_original`.
    ///
    /// The rows of the result are a $(\delta, \eta)$-LLL-reduced basis of the lattice that the rows
    /// of the input generate, in the sense of [`LllParams`]. Unlike
    /// [`lll_reduce`](malachite_base::num::linear_algebra::traits::LllReduce::lll_reduce), whose
    /// algorithm may change, this function always gives the same basis: the one that FLINT's
    /// `fmpz_mat_lll_original` gives for the same matrix, $\delta$, and $\eta$. The Gram–Schmidt
    /// data are kept as integers, following Cohen, rather than as rationals, but every comparison
    /// is equivalent to FLINT's.
    ///
    /// # Worst-case complexity
    /// $T(d, n, b) = O(d^4 n b^2 \log (db) \log\log (db))$
    ///
    /// $M(d, n, b) = O(d^2 (d + n) b)$
    ///
    /// where $T$ is time, $M$ is additional memory, $d$ is the height of the matrix, $n$ is its
    /// width, and $b$ is the maximum number of significant bits of its elements.
    ///
    /// # Panics
    /// Panics if the rows are linearly dependent.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::linear_algebra::lll::LllParams;
    /// use malachite_nz::integer_matrix::IntegerMatrix;
    ///
    /// let mut a = IntegerMatrix::from_str("[1, 1, 1; -1, 0, 2; 3, 5, 6]").unwrap();
    /// a.lll_reduce_original_assign(LllParams::default());
    /// assert_eq!(a.to_string(), "[0, 1, 0; 1, 0, 1; -1, 0, 2]");
    /// ```
    ///
    /// This is equivalent to `fmpz_mat_lll_original` from `fmpz_mat/lll_original.c`, FLINT
    /// 3.7.0-dev, except that $\delta$ and $\eta$ are [`f64`]s rather than arbitrary rationals.
    pub fn lll_reduce_original_assign(&mut self, params: LllParams) {
        assert!(
            lll_original(self, None, params),
            "the rows of the matrix must be linearly independent"
        );
    }
}
