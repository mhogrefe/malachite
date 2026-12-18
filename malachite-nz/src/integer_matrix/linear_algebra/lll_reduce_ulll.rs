// Copyright © 2026 Mikhail Hogrefe
//
// Uses code adopted from the FLINT Library.
//
//      Copyright © 2009, 2010 William Hart
//
//      Copyright © 2009, 2010 Andy Novocin
//
//      Copyright © 2014 Abhinav Baid
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

//! ULLL, which LLL-reduces a matrix with large elements by repeatedly reducing a truncated copy of
//! it, ported from FLINT's `fmpz_lll_with_removal_ulll` for a basis given by its rows, with the
//! Gram matrix approximated in floating point and without removals.

use crate::integer::Integer;
use crate::integer_matrix::IntegerMatrix;
use crate::integer_matrix::linear_algebra::lll_reduce_l2::{L2Strategy, lll_l2_d};
use crate::integer_matrix::linear_algebra::lll_reduce_l2_mpf::lll_mpf;
use alloc::vec::Vec;
use malachite_base::num::arithmetic::traits::ShrRound;
use malachite_base::num::basic::traits::{One, Zero};
use malachite_base::num::linear_algebra::lll::LllParams;
use malachite_base::num::linear_algebra::traits::IsLllReduced;
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::rounding_modes::RoundingMode::*;

// The maximum number of significant bits of the elements of `a`, as FLINT's `fmpz_mat_max_bits`
// followed by `FLINT_ABS`.
fn max_bits(a: &IntegerMatrix) -> u64 {
    a.elements
        .iter()
        .map(SignificantBits::significant_bits)
        .max()
        .unwrap_or(0)
}

// Sets `big` to the r x (r + c) matrix whose first r columns form the identity matrix and whose
// remaining columns are the elements of the r x c matrix `fm` divided by 2^s and truncated toward
// zero, as FLINT's `fmpz_mat_scalar_tdiv_q_2exp`.
fn set_truncated(big: &mut IntegerMatrix, fm: &IntegerMatrix, s: u64) {
    let r = fm.height;
    let c = fm.width;
    let w = r + c;
    let mut elements = Vec::with_capacity(r * w);
    for (i, row) in fm.elements.chunks_exact(c.max(1)).take(r).enumerate() {
        elements.extend((0..r).map(|j| if i == j { Integer::ONE } else { Integer::ZERO }));
        elements.extend(row.iter().map(|x| x.shr_round(s, Down).0));
    }
    *big = IntegerMatrix {
        elements,
        height: r,
        width: w,
    };
}

// FLINT's `fmpz_lll_wrapper_with_removal_knapsack` with a null `gs_B`, for a basis with an
// approximate Gram matrix: the knapsack strategy of the double-precision L^2 algorithm, then the
// heuristic one, then the multiprecision one, each tried only if the previous one failed or gave a
// matrix that is not reduced. Returns whether the result is reduced; `lll_mpf` checks its own
// results.
fn lll_wrapper_knapsack(
    b: &mut IntegerMatrix,
    mut u: Option<&mut IntegerMatrix>,
    params: LllParams,
) -> bool {
    for strategy in [L2Strategy::Knapsack, L2Strategy::Heuristic] {
        if lll_l2_d(b, u.as_deref_mut(), params, strategy) && b.is_lll_reduced(params) {
            return true;
        }
    }
    lll_mpf(b, u, params)
}

crate_test_fn! {
// LLL-reduces the rows of `fm`, applying the same row operations to `um`. While the elements of
// `fm` have more than `new_size` bits, the matrix [I | T], where T is `fm` truncated to `new_size`
// bits, is reduced instead, and its left block, the transformation that reduced T, is applied to
// `fm`; once that stops shrinking the elements enough, `fm` itself is reduced. Returns whether the
// final result is reduced; either way, `fm` (and `um`) have been changed by unimodular row
// operations only.
//
// This is equivalent to `fmpz_lll_with_removal_ulll` from `fmpz_lll/lll_with_removal_ulll.c`, FLINT
// 3.7.0-dev, for a basis with an approximate Gram matrix and a null `gs_B`.
lll_ulll(
    fm: &mut IntegerMatrix,
    mut um: Option<&mut IntegerMatrix>,
    new_size: u64,
    params: LllParams,
) -> bool {
    let r = fm.height;
    let mut mbits = max_bits(fm);
    let mut prev_mbits = mbits;
    let mut big_td = IntegerMatrix {
        elements: Vec::new(),
        height: 0,
        width: 0,
    };
    let mut full_prec = mbits <= new_size;
    if !full_prec {
        set_truncated(&mut big_td, fm, mbits - new_size);
    }
    loop {
        if full_prec {
            return lll_wrapper_knapsack(fm, um, params);
        }
        // FLINT ignores the result of reducing the truncated matrix: only its left block is used.
        lll_wrapper_knapsack(&mut big_td, um.as_deref_mut(), params);
        let w = big_td.width;
        let is_u_i = (0..r).all(|i| {
            big_td.elements[i * w..i * w + r]
                .iter()
                .enumerate()
                .all(|(j, x)| *x == u32::from(i == j))
        });
        if !is_u_i {
            let mut u_elements = Vec::with_capacity(r * r);
            for row in big_td.elements.chunks_exact(w) {
                u_elements.extend_from_slice(&row[..r]);
            }
            let u = IntegerMatrix {
                elements: u_elements,
                height: r,
                width: r,
            };
            *fm = &u * &*fm;
        }
        mbits = max_bits(fm);
        if mbits > new_size && mbits + (new_size >> 2) <= prev_mbits && !is_u_i {
            set_truncated(&mut big_td, fm, mbits - new_size);
        } else {
            full_prec = true;
        }
        prev_mbits = mbits;
    }
}}
