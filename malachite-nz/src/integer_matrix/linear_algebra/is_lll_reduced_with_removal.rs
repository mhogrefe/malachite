// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::integer::Integer;
use crate::integer_matrix::IntegerMatrix;
use crate::integer_matrix::linear_algebra::is_lll_reduced::certificate_worthwhile;
use crate::integer_matrix::linear_algebra::is_lll_reduced_d::certify_lll_reduced_with_removal;
use crate::integer_matrix::linear_algebra::is_lll_reduced_mpf::certify_lll_reduced_mpf_with_removal;
use crate::integer_matrix::linear_algebra::lll_reduce::{
    ExactLllParams, IntegralGramSchmidt, LllInput, leading_zero_rows,
};
use crate::natural::Natural;
use core::cmp::Ordering::*;
use malachite_base::num::comparison::traits::OrdProduct;
use malachite_base::num::linear_algebra::lll::LllParams;
use malachite_base::num::linear_algebra::traits::IsLllReducedWithRemoval;

// Whether the squared Gram–Schmidt length d_next / d of a row, where d > 0 is the Gram
// determinant of the rows before it and d_next that of the rows up to it, exceeds `bound`.
fn length_exceeds(bound: &Natural, d: &Integer, d_next: &Integer) -> bool {
    Natural::cmp_product(bound, d.unsigned_abs_ref(), d_next.unsigned_abs_ref()) == Less
}

// Given the `height` rows of width `n` in `elements`, determines exactly whether the first `newd`
// rows, after any leading zero rows, form a reduced basis and every later row has a squared
// Gram–Schmidt length greater than `bound`. If so, returns the smallest `newd'` <= `newd` for
// which this still holds: rows are removed from the end of the kept ones while their squared
// Gram–Schmidt lengths exceed `bound`. Otherwise, returns `None`.
pub(crate) fn lll_removal_newd_exact(
    elements: &[Integer],
    height: usize,
    n: usize,
    params: LllParams,
    bound: &Natural,
    newd: usize,
) -> Option<usize> {
    if newd > height {
        return None;
    }
    let zeros = leading_zero_rows(elements, height, n);
    // A zero row has squared length 0, which does not exceed the bound.
    if newd < zeros {
        return None;
    }
    let m = height - zeros;
    removal_newd_exact_input(
        LllInput::Basis(&elements[zeros * n..], n),
        m,
        params,
        bound,
        newd - zeros,
    )
    .map(|kept| zeros + kept)
}

// `lll_removal_newd_exact`, for a basis of `m` rows with no leading zero rows, given by its rows or
// its Gram matrix, with `kept` rows kept. Returns the smallest number of rows that can be kept, or
// `None`.
pub(crate) fn removal_newd_exact_input(
    input: LllInput<'_>,
    m: usize,
    params: LllParams,
    bound: &Natural,
    kept: usize,
) -> Option<usize> {
    let exact_params = ExactLllParams::new(params);
    let mut gs = IntegralGramSchmidt::new(m);
    for i in 0..m {
        if !gs.add_row_from_products(m, i, |j| input.product(m, i, j)) {
            return None;
        }
        if i < kept {
            for j in 0..i {
                if exact_params.exceeds_eta(&gs.lambda[i * m + j], &gs.d[j + 1]) {
                    return None;
                }
            }
            if i != 0
                && !exact_params.satisfies_lovasz(
                    &gs.d[i - 1],
                    &gs.d[i],
                    &gs.d[i + 1],
                    &gs.lambda[i * m + i - 1],
                )
            {
                return None;
            }
        } else if !length_exceeds(bound, &gs.d[i], &gs.d[i + 1]) {
            return None;
        }
    }
    let mut kept = kept;
    while kept != 0 && length_exceeds(bound, &gs.d[kept - 1], &gs.d[kept]) {
        kept -= 1;
    }
    Some(kept)
}

// Determines whether the rows of `a`, with `newd` rows kept, are reduced with removal, as
// `lll_removal_newd_exact` does, returning the smallest number of rows that can be kept, or `None`.
// The certificate `certify_lll_reduced_with_removal` is tried first, if it is likely to be worth
// it, then `certify_lll_reduced_mpf_with_removal` with `prec` bits of precision, and then the exact
// test.
//
// This is equivalent to `fmpz_lll_is_reduced_with_removal` from
// `fmpz_lll/is_reduced_with_removal.c`, FLINT 3.7.0-dev, for a basis, except that it also finds the
// smallest number of rows to keep, and that `newd` counts the leading zero rows, which FLINT strips
// before using it.
pub(crate) fn is_lll_reduced_with_removal_with_prec(
    a: &IntegerMatrix,
    params: LllParams,
    bound: &Natural,
    newd: usize,
    prec: u64,
) -> Option<usize> {
    let n = a.width;
    let zeros = leading_zero_rows(&a.elements, a.height, n);
    if (zeros..=a.height).contains(&newd) && a.height - zeros >= 2 {
        let rows = &a.elements[zeros * n..];
        let m = a.height - zeros;
        let kept = newd - zeros;
        if let Some(kept) = (certificate_worthwhile(rows, m, n)
            .then(|| certify_lll_reduced_with_removal(rows, m, n, params, bound, kept))
            .flatten())
        .or_else(|| certify_lll_reduced_mpf_with_removal(rows, m, n, params, prec, bound, kept))
        {
            return Some(zeros + kept);
        }
    }
    lll_removal_newd_exact(&a.elements, a.height, n, params, bound, newd)
}

impl IsLllReducedWithRemoval<&Natural> for IntegerMatrix {
    /// Determines whether the rows of an [`IntegerMatrix`] are LLL-reduced with removal, with
    /// `newd` rows kept.
    ///
    /// That is, whether the first `newd` rows, after any leading zero rows, form a $(\delta,
    /// \eta)$-LLL-reduced basis, in the sense of [`LllParams`]; every later row has a squared
    /// Gram–Schmidt length greater than `bound`; and `newd` is as small as possible, so that row
    /// `newd` - 1, if there is one, has a squared Gram–Schmidt length at most `bound`. A leading
    /// zero row is never removed, since its squared length is 0. For any matrix, at most one value
    /// of `newd` satisfies these conditions, and for the result of
    /// [`LllReduceWithRemoval`](malachite_base::num::linear_algebra::traits::LllReduceWithRemoval)
    /// it is the number of rows that it keeps. The answer is always exact: the Gram–Schmidt data
    /// are computed exactly, as integers.
    ///
    /// # Worst-case complexity
    /// $T(d, n, b) = O(d^2 (d + n) d b \log (db) \log\log (db))$
    ///
    /// $M(d, n, b) = O(d^3 b)$
    ///
    /// where $T$ is time, $M$ is additional memory, $d$ is the height of the matrix, $n$ is its
    /// width, and $b$ is the maximum number of significant bits of its elements and of `bound`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::basic::traits::{One, Zero};
    /// use malachite_base::num::linear_algebra::lll::LllParams;
    /// use malachite_base::num::linear_algebra::traits::IsLllReducedWithRemoval;
    /// use malachite_nz::integer_matrix::IntegerMatrix;
    /// use malachite_nz::natural::Natural;
    ///
    /// let a = IntegerMatrix::from_str("[0, 1, 0; 1, 0, 1; -1, 0, 2]").unwrap();
    /// let params = LllParams::default();
    /// let bound = Natural::ONE;
    /// assert!(a.is_lll_reduced_with_removal(params, &bound, 1));
    /// // Row 0 has squared length 1, which does not exceed the bound.
    /// assert!(!a.is_lll_reduced_with_removal(params, &bound, 0));
    /// // Row 1 has squared length 2, so 2 is not as small as possible.
    /// assert!(!a.is_lll_reduced_with_removal(params, &bound, 2));
    ///
    /// // Zero rows are always kept.
    /// let a = IntegerMatrix::from_str("[0, 0; 0, -1; 1, 0]").unwrap();
    /// assert!(a.is_lll_reduced_with_removal(params, &Natural::ZERO, 1));
    /// assert!(!a.is_lll_reduced_with_removal(params, &Natural::ZERO, 0));
    /// ```
    #[inline]
    fn is_lll_reduced_with_removal(&self, params: LllParams, bound: &Natural, newd: u64) -> bool {
        usize::try_from(newd).is_ok_and(|newd| {
            lll_removal_newd_exact(&self.elements, self.height, self.width, params, bound, newd)
                == Some(newd)
        })
    }
}
