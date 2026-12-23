// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::integer::Integer;
use crate::integer_matrix::IntegerMatrix;
use crate::integer_matrix::linear_algebra::is_lll_reduced_d::certify_lll_reduced_gram_with_removal;
use crate::integer_matrix::linear_algebra::is_lll_reduced_gram::{
    assert_gram, gram_certificate_worthwhile, gram_tail, leading_zero_gram_rows,
};
use crate::integer_matrix::linear_algebra::is_lll_reduced_mpf::*;
use crate::integer_matrix::linear_algebra::is_lll_reduced_with_removal::removal_newd_exact_input;
use crate::integer_matrix::linear_algebra::lll_reduce::LllInput;
use crate::natural::Natural;
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::linear_algebra::lll::LllParams;
use malachite_base::num::linear_algebra::traits::IsLllReducedGramWithRemoval;

// Given the `d` by `d` Gram matrix `g` of a basis, determines exactly whether its first `newd`
// vectors, after any leading zero vectors, are reduced and every later vector has a squared
// Gram–Schmidt length greater than `bound`. If so, returns the smallest number of vectors that
// can be kept, as `lll_removal_newd_exact` does for a basis given by its rows. Otherwise, returns
// `None`.
pub(crate) fn gram_removal_newd_exact(
    g: &[Integer],
    d: usize,
    params: LllParams,
    bound: &Natural,
    newd: usize,
) -> Option<usize> {
    if newd > d {
        return None;
    }
    let zeros = leading_zero_gram_rows(g, d);
    // A zero vector has squared length 0, which does not exceed the bound.
    if newd < zeros {
        return None;
    }
    let tail = gram_tail(g, d, zeros);
    removal_newd_exact_input(
        LllInput::Gram(&tail),
        d - zeros,
        params,
        bound,
        newd - zeros,
    )
    .map(|kept| zeros + kept)
}

// Determines whether `a`, a square symmetric matrix, is the Gram matrix of a basis that is reduced
// with removal, with `newd` vectors kept, and if so returns the smallest number of vectors that can
// be kept, as `gram_removal_newd_exact` does. The certificate
// `certify_lll_reduced_gram_with_removal` is tried first, if it is likely to be worth it, then
// `certify_lll_reduced_gram_mpf_with_removal` with `prec` bits of precision, and then the exact
// test.
//
// This is equivalent to `fmpz_lll_is_reduced_with_removal` from
// `fmpz_lll/is_reduced_with_removal.c`, FLINT 3.7.0-dev, for a Gram matrix, with the differences of
// `is_lll_reduced_with_removal_with_prec`.
pub(crate) fn is_lll_reduced_gram_with_removal_with_prec(
    a: &IntegerMatrix,
    params: LllParams,
    bound: &Natural,
    newd: usize,
    prec: u64,
) -> Option<usize> {
    let d = a.height;
    let zeros = leading_zero_gram_rows(&a.elements, d);
    if (zeros..=d).contains(&newd) && d - zeros >= 2 {
        let m = d - zeros;
        let g = gram_tail(&a.elements, d, zeros);
        let kept = newd - zeros;
        if let Some(kept) = (gram_certificate_worthwhile(&g, m)
            .then(|| certify_lll_reduced_gram_with_removal(&g, m, params, bound, kept))
            .flatten())
        .or_else(|| certify_lll_reduced_gram_mpf_with_removal(&g, m, params, prec, bound, kept))
        {
            return Some(zeros + kept);
        }
    }
    gram_removal_newd_exact(&a.elements, d, params, bound, newd)
}

impl IsLllReducedGramWithRemoval<&Natural> for IntegerMatrix {
    /// Determines whether an [`IntegerMatrix`] is the Gram matrix of a basis that is LLL-reduced
    /// with removal, with `newd` vectors kept.
    ///
    /// The matrix $G$ must be the Gram matrix $BB^T$ of some basis $B$, given by its rows: it must
    /// be symmetric and positive semidefinite. The answer is whether
    /// [`is_lll_reduced_with_removal`](malachite_base::num::linear_algebra::traits::IsLllReducedWithRemoval::is_lll_reduced_with_removal)
    /// would accept $B$ with the same arguments, which depends only on $G$: whether the first
    /// `newd` vectors, after any leading zero vectors, form a $(\delta, \eta)$-LLL-reduced basis,
    /// in the sense of [`LllParams`]; every later vector has a squared Gram–Schmidt length
    /// greater than `bound`; and `newd` is as small as possible, so that vector `newd` - 1, if
    /// there is one, has a squared Gram–Schmidt length at most `bound`. A leading zero vector is
    /// never removed, since its squared length is 0. The answer is always exact: the Gram–Schmidt
    /// data are computed exactly, as integers. If the matrix is symmetric but not positive
    /// semidefinite, the result is unspecified.
    ///
    /// # Worst-case complexity
    /// $T(d, b) = O(d^4 b \log (db) \log\log (db))$
    ///
    /// $M(d, b) = O(d^3 b)$
    ///
    /// where $T$ is time, $M$ is additional memory, $d$ is the height of the matrix, and $b$ is the
    /// maximum number of significant bits of its elements and of `bound`.
    ///
    /// # Panics
    /// Panics if the matrix is not square or not symmetric.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::basic::traits::{One, Zero};
    /// use malachite_base::num::linear_algebra::lll::LllParams;
    /// use malachite_base::num::linear_algebra::traits::IsLllReducedGramWithRemoval;
    /// use malachite_nz::integer_matrix::IntegerMatrix;
    /// use malachite_nz::natural::Natural;
    ///
    /// // The Gram matrix of the basis [0, 1, 0; 1, 0, 1; -1, 0, 2].
    /// let g = IntegerMatrix::from_str("[1, 0, 0; 0, 2, 1; 0, 1, 5]").unwrap();
    /// let params = LllParams::default();
    /// let bound = Natural::ONE;
    /// assert!(g.is_lll_reduced_gram_with_removal(params, &bound, 1));
    /// // Vector 0 has squared length 1, which does not exceed the bound.
    /// assert!(!g.is_lll_reduced_gram_with_removal(params, &bound, 0));
    /// // Vector 1 has squared length 2, so 2 is not as small as possible.
    /// assert!(!g.is_lll_reduced_gram_with_removal(params, &bound, 2));
    ///
    /// // The Gram matrix of the basis [0, 0; 0, -1; 1, 0]. Zero vectors are always kept.
    /// let g = IntegerMatrix::from_str("[0, 0, 0; 0, 1, 0; 0, 0, 1]").unwrap();
    /// assert!(g.is_lll_reduced_gram_with_removal(params, &Natural::ZERO, 1));
    /// assert!(!g.is_lll_reduced_gram_with_removal(params, &Natural::ZERO, 0));
    /// ```
    ///
    /// This is equivalent to `fmpz_lll_is_reduced_with_removal` from
    /// `fmpz_lll/is_reduced_with_removal.c`, FLINT 3.7.0-dev, for a Gram matrix (and to
    /// `fmpz_mat_is_reduced_gram_with_removal` from `fmpz_mat/is_reduced_gram_with_removal.c`),
    /// except that leading zero vectors are ignored, where FLINT divides by a zero Gram–Schmidt
    /// length; that the removed vectors' squared Gram–Schmidt lengths must be greater than
    /// `bound`, as FLINT's documentation says, where FLINT's implementation accepts equality; that
    /// `newd` must be as small as possible; and that it panics if the matrix is not square or not
    /// symmetric.
    #[cfg_attr(dylint_lib = "malachite_lints", expect(long_lines))]
    fn is_lll_reduced_gram_with_removal(
        &self,
        params: LllParams,
        bound: &Natural,
        newd: u64,
    ) -> bool {
        assert_gram(self);
        usize::try_from(newd).is_ok_and(|newd| {
            gram_removal_newd_exact(&self.elements, self.height, params, bound, newd) == Some(newd)
        })
    }
}

crate_test_fn! {
// Tries to certify that `a` is the Gram matrix of a basis that is reduced with removal, with `newd`
// vectors kept, and to find the smallest number of vectors that can be kept, as
// `certify_lll_reduced_gram_with_removal` does. Returns `None` if the test is inconclusive, which
// it always is if `newd` is not between the number of leading zero vectors and the height, or if
// there are fewer than two other vectors.
is_lll_reduced_gram_d_with_removal(
    a: &IntegerMatrix,
    params: LllParams,
    bound: &Natural,
    newd: u64,
) -> Option<u64> {
    let d = a.height;
    let zeros = leading_zero_gram_rows(&a.elements, d);
    let m = d - zeros;
    let newd = usize::try_from(newd).ok()?;
    if m < 2 || newd < zeros || newd > d {
        return None;
    }
    certify_lll_reduced_gram_with_removal(
        &gram_tail(&a.elements, d, zeros),
        m,
        params,
        bound,
        newd - zeros,
    )
    .map(|kept| u64::exact_from(zeros + kept))
}
}

crate_test_fn! {
// `is_lll_reduced_gram_d_with_removal`, with `prec` bits of precision.
is_lll_reduced_gram_mpf_with_removal(
    a: &IntegerMatrix,
    params: LllParams,
    prec: u64,
    bound: &Natural,
    newd: u64,
) -> Option<u64> {
    let d = a.height;
    let zeros = leading_zero_gram_rows(&a.elements, d);
    let m = d - zeros;
    let newd = usize::try_from(newd).ok()?;
    if m < 2 || newd < zeros || newd > d {
        return None;
    }
    certify_lll_reduced_gram_mpf_with_removal(
        &gram_tail(&a.elements, d, zeros),
        m,
        params,
        prec,
        bound,
        newd - zeros,
    )
    .map(|kept| u64::exact_from(zeros + kept))
}
}

crate_test_fn! {
// The smallest number of vectors that can be kept, as `gram_removal_newd_exact` computes it.
is_lll_reduced_gram_exact_with_removal(
    a: &IntegerMatrix,
    params: LllParams,
    bound: &Natural,
    newd: u64,
) -> Option<u64> {
    gram_removal_newd_exact(&a.elements, a.height, params, bound, usize::try_from(newd).ok()?)
        .map(u64::exact_from)
}
}
