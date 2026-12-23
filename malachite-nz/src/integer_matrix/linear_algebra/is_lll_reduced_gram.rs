// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::integer::Integer;
use crate::integer_matrix::IntegerMatrix;
use crate::integer_matrix::linear_algebra::is_lll_reduced::is_lll_reduced_exact_input;
use crate::integer_matrix::linear_algebra::is_lll_reduced_d::certify_lll_reduced_gram;
use crate::integer_matrix::linear_algebra::is_lll_reduced_mpf::certify_lll_reduced_gram_mpf;
use crate::integer_matrix::linear_algebra::lll_reduce::LllInput;
use alloc::vec::Vec;
use core::cmp::{max, min};
use malachite_base::num::linear_algebra::lll::LllParams;
use malachite_base::num::linear_algebra::traits::IsLllReducedGram;
use malachite_base::num::logic::traits::SignificantBits;

// Panics unless `a` is square and symmetric, as a Gram matrix is.
pub(crate) fn assert_gram(a: &IntegerMatrix) {
    let d = a.height;
    assert_eq!(d, a.width, "a Gram matrix must be square");
    for i in 0..d {
        for j in 0..i {
            assert!(
                a.elements[i * d + j] == a.elements[j * d + i],
                "a Gram matrix must be symmetric"
            );
        }
    }
}

// The number of leading zero vectors of the basis whose `d` by `d` Gram matrix is `g`: the number
// of leading zero diagonal elements. In a positive semidefinite matrix, a zero diagonal element has
// zeros in its row and column.
pub(crate) fn leading_zero_gram_rows(g: &[Integer], d: usize) -> usize {
    (0..d).take_while(|&i| g[i * d + i] == 0u32).count()
}

// The Gram matrix of the basis whose `d` by `d` Gram matrix is `g`, without its first `zeros`
// vectors.
pub(crate) fn gram_tail(g: &[Integer], d: usize, zeros: usize) -> Vec<Integer> {
    let mut out = Vec::with_capacity((d - zeros) * (d - zeros));
    for i in zeros..d {
        out.extend_from_slice(&g[i * d + zeros..(i + 1) * d]);
    }
    out
}

// Whether the certificate `certify_lll_reduced_gram` is worth trying on the `m` by `m` Gram matrix
// `g` of a basis with no zero vectors: `certificate_worthwhile` for a basis, with the size of a
// vector taken to be half the number of bits of its squared length.
pub(crate) fn gram_certificate_worthwhile(g: &[Integer], m: usize) -> bool {
    let mut min_bits = u64::MAX;
    let mut max_bits = 0;
    for i in 0..m {
        let bits = g[i * m + i].significant_bits().div_ceil(2);
        min_bits = min(min_bits, bits);
        max_bits = max(max_bits, bits);
    }
    max_bits - min_bits < 64 && max_bits >= if m <= 4 { 256 } else { 64 }
}

impl IsLllReducedGram for IntegerMatrix {
    /// Determines whether an [`IntegerMatrix`] is the Gram matrix of a basis that, after any
    /// leading zero vectors, is $(\delta, \eta)$-LLL-reduced.
    ///
    /// The matrix $G$ must be the Gram matrix $BB^T$ of some basis $B$, given by its rows: it must
    /// be symmetric and positive semidefinite. The answer is whether
    /// [`IsLllReduced`](malachite_base::num::linear_algebra::traits::IsLllReduced) would accept
    /// $B$, which depends only on $G$: the vectors after the leading zero vectors, the leading zero
    /// diagonal elements of $G$, must be linearly independent, size-reduced, $|\mu_{ij}| \leq
    /// \eta$, and satisfy Lovász's condition; see [`LllParams`]. The answer is always exact. When
    /// the elements are large, a floating-point test with rigorous error bounds is tried first;
    /// otherwise, or if it is inconclusive, the Gram–Schmidt data are computed exactly, as
    /// integers. If the matrix is symmetric but not positive semidefinite, the result is
    /// unspecified.
    ///
    /// # Worst-case complexity
    /// $T(d, b) = O(d^4 b \log (db) \log\log (db))$
    ///
    /// $M(d, b) = O(d^3 b)$
    ///
    /// where $T$ is time, $M$ is additional memory, $d$ is the height of the matrix, and $b$ is the
    /// maximum number of significant bits of its elements.
    ///
    /// # Panics
    /// Panics if the matrix is not square or not symmetric.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::linear_algebra::lll::LllParams;
    /// use malachite_base::num::linear_algebra::traits::IsLllReducedGram;
    /// use malachite_nz::integer_matrix::IntegerMatrix;
    ///
    /// let params = LllParams::default();
    /// // The Gram matrix of the basis [1, 0; 0, 1].
    /// assert!(
    ///     IntegerMatrix::from_str("[1, 0; 0, 1]")
    ///         .unwrap()
    ///         .is_lll_reduced_gram(params)
    /// );
    /// // The Gram matrix of the basis [1, 0; 5, 1], which is not size-reduced.
    /// assert!(
    ///     !IntegerMatrix::from_str("[1, 5; 5, 26]")
    ///         .unwrap()
    ///         .is_lll_reduced_gram(params)
    /// );
    /// // The Gram matrix of the basis [0, 0; 1, 0; 0, 1], whose leading zero vector is ignored.
    /// assert!(
    ///     IntegerMatrix::from_str("[0, 0, 0; 0, 1, 0; 0, 0, 1]")
    ///         .unwrap()
    ///         .is_lll_reduced_gram(params)
    /// );
    /// // The Gram matrix of the basis [1, 0; 0, 0], whose vectors are linearly dependent.
    /// assert!(
    ///     !IntegerMatrix::from_str("[1, 0; 0, 0]")
    ///         .unwrap()
    ///         .is_lll_reduced_gram(params)
    /// );
    /// ```
    ///
    /// This is equivalent to `fmpz_lll_is_reduced` from `fmpz_lll/is_reduced.c`, FLINT 3.7.0-dev,
    /// for a Gram matrix (and to `fmpz_mat_is_reduced_gram` from `fmpz_mat/is_reduced_gram.c`),
    /// except that leading zero vectors are ignored, as they are for a basis, where FLINT divides
    /// by a zero Gram–Schmidt length, and that it panics if the matrix is not square or not
    /// symmetric.
    fn is_lll_reduced_gram(&self, params: LllParams) -> bool {
        assert_gram(self);
        let d = self.height;
        let zeros = leading_zero_gram_rows(&self.elements, d);
        let m = d - zeros;
        if m <= 1 {
            return true;
        }
        let g = gram_tail(&self.elements, d, zeros);
        gram_certificate_worthwhile(&g, m) && certify_lll_reduced_gram(&g, m, params)
            || is_lll_reduced_exact_input(LllInput::Gram(&g), m, params)
    }
}

// Determines whether `a`, a square symmetric matrix, is the Gram matrix of a basis that, after any
// leading zero vectors, is (delta, eta)-reduced, as `is_lll_reduced_gram` does, but trying the
// certificate `certify_lll_reduced_gram_mpf` with `prec` bits of precision before the exact test.
// This is for Gram matrices from the multiprecision L^2 algorithm with precision `prec`.
//
// This is equivalent to `fmpz_lll_is_reduced` from `fmpz_lll/is_reduced.c`, FLINT 3.7.0-dev, for a
// Gram matrix, with the differences of `is_lll_reduced_gram`.
pub(crate) fn is_lll_reduced_gram_with_prec(
    a: &IntegerMatrix,
    params: LllParams,
    prec: u64,
) -> bool {
    let d = a.height;
    let zeros = leading_zero_gram_rows(&a.elements, d);
    let m = d - zeros;
    if m <= 1 {
        return true;
    }
    let g = gram_tail(&a.elements, d, zeros);
    gram_certificate_worthwhile(&g, m) && certify_lll_reduced_gram(&g, m, params)
        || certify_lll_reduced_gram_mpf(&g, m, params, prec)
        || is_lll_reduced_exact_input(LllInput::Gram(&g), m, params)
}

crate_test_fn! {
// Tries to certify that `a` is the Gram matrix of a basis that, after any leading zero vectors, is
// (delta, eta)-reduced, using floating-point arithmetic with rigorous error bounds. Returns `true`
// only if it is; `false` means that the test is inconclusive.
is_lll_reduced_gram_d(a: &IntegerMatrix, params: LllParams) -> bool {
    let d = a.height;
    let zeros = leading_zero_gram_rows(&a.elements, d);
    let m = d - zeros;
    m <= 1 || certify_lll_reduced_gram(&gram_tail(&a.elements, d, zeros), m, params)
}
}

crate_test_fn! {
// `is_lll_reduced_gram_d`, with `prec` bits of precision.
is_lll_reduced_gram_mpf(a: &IntegerMatrix, params: LllParams, prec: u64) -> bool {
    let d = a.height;
    let zeros = leading_zero_gram_rows(&a.elements, d);
    let m = d - zeros;
    m <= 1 || certify_lll_reduced_gram_mpf(&gram_tail(&a.elements, d, zeros), m, params, prec)
}
}
