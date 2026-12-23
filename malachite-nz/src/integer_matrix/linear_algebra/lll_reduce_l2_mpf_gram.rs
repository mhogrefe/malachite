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
//      Copyright © 2025 Fredrik Johansson
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

//! The $L^2$ algorithm of Nguyen and Stehlé with multiprecision Gram–Schmidt data, for a basis
//given
//! by its exact Gram matrix, ported from FLINT's `fmpz_lll_mpf2` for the `GRAM` representation. The
//! result may fail to be reduced; callers check it.

use crate::integer::Integer;
use crate::integer_matrix::IntegerMatrix;
use crate::integer_matrix::linear_algebra::lll_float::LllFloat;
use crate::integer_matrix::linear_algebra::lll_reduce_l2::{
    get_d_2exp, move_row, row_sub_mul, truncation_exceeds,
};
use crate::integer_matrix::linear_algebra::lll_reduce_l2_gram::{
    gram_max_iter, move_gram_row, symmetrize_gram, update_gram,
};
use crate::natural::Natural;
use alloc::vec;
use alloc::vec::Vec;
use core::cmp::Ordering::*;
use malachite_base::num::basic::traits::{NegativeOne, One, Zero};
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::linear_algebra::lll::LllParams;

// FLINT's `SIZE_RED_FAILURE_THRESH`.
const SIZE_RED_FAILURE_THRESH: i64 = 5;

// The state of the algorithm. The lower triangle of `g` is the Gram matrix of the current basis;
// its upper triangle is not read or kept up to date until the end.
struct L2MpfGram<'a> {
    g: &'a mut IntegerMatrix,
    u: Option<&'a mut IntegerMatrix>,
    prec: u64,
    mu: Vec<Vec<LllFloat>>,
    r: Vec<Vec<LllFloat>>,
    s: Vec<LllFloat>,
    eta: f64,
}

impl L2MpfGram<'_> {
    // g[i][j], rounded to the working precision.
    fn gm(&self, i: usize, j: usize) -> LllFloat {
        LllFloat::from_integer(&self.g.elements[i * self.g.width + j], self.prec)
    }

    // Subtracts x times row j of U from row `kappa`.
    fn sub_u_rows(&mut self, kappa: usize, j: usize, x: &Integer) {
        if let Some(u) = self.u.as_mut() {
            let w = u.width;
            row_sub_mul(&mut u.elements, w, kappa, j, x, w);
        }
    }

    // FLINT's `fmpz_lll_check_babai_heuristic` for a Gram matrix: size-reduces vector `kappa`
    // against the vectors before it, computing its Gram–Schmidt data and updating the Gram matrix
    // exactly. Returns false if the size reduction does not converge.
    //
    // This is equivalent to `_fmpz_lll_check_babai_heuristic` from
    // `fmpz_lll/check_babai_heuristic.c`, FLINT 3.7.0-dev, for a Gram matrix (or a basis with an
    // exact Gram matrix), with the differences of the version for a basis: each Gram–Schmidt
    // element is computed with a single dot product, and the multipliers are the elements of mu
    // rounded to the nearest integer exactly, then to the working precision. FLINT indexes its
    // vector of multipliers by j rather than j - zeros - 1, which writes past its end when there
    // are zero vectors.
    fn check_babai(&mut self, kappa: usize, a: usize, zeros: isize) -> bool {
        let prec = self.prec;
        let z1 = usize::exact_from(zeros + 1);
        let mut aa = a.max(z1);
        let halfplus = LllFloat::from_f64((self.eta + 0.5) / 2.0);
        let onedothalfplus = LllFloat::from_f64(1.0 + (self.eta + 0.5) / 2.0);
        let mut loops = 0u64;
        let mut max_expo = i64::MAX;
        loop {
            let mut test = false;
            // Compute the Gram–Schmidt data for stage kappa.
            for j in aa..kappa {
                let rtmp = LllFloat::dot(
                    Some(&self.gm(kappa, j)),
                    true,
                    &self.mu[j][z1..j],
                    &self.r[kappa][z1..j],
                    prec,
                );
                self.mu[kappa][j] = rtmp.div(&self.r[j][j], prec);
                self.r[kappa][j] = rtmp;
            }
            if loops >= 20 {
                let new_max_expo = self.mu[kappa][..kappa]
                    .iter()
                    .map(LllFloat::top)
                    .max()
                    .unwrap_or(i64::MIN);
                if new_max_expo > max_expo.saturating_sub(SIZE_RED_FAILURE_THRESH) {
                    return false;
                }
                max_expo = new_max_expo;
            }
            // Compute the multipliers X_j.
            let mut x = vec![Integer::ZERO; kappa - z1];
            for j in (z1..kappa).rev() {
                // The relaxed size-reduction condition.
                if self.mu[kappa][j].cmp_abs(&halfplus) != Greater {
                    continue;
                }
                test = true;
                let (lo, hi) = self.mu.split_at_mut(kappa);
                let mu_j = &lo[j][z1..j];
                let mu_kappa = &mut hi[0];
                let xj = if mu_kappa[j].cmp_abs(&onedothalfplus) == Greater {
                    let xf = LllFloat::from_integer(&mu_kappa[j].round_to_integer(), prec);
                    for (m, n) in mu_kappa[z1..j].iter_mut().zip(mu_j) {
                        *m = m.sub_mul(&xf, n, prec);
                    }
                    xf.to_integer()
                } else if mu_kappa[j].sign() == Less {
                    // X = -1
                    for (m, n) in mu_kappa[z1..j].iter_mut().zip(mu_j) {
                        *m = m.add(n, prec);
                    }
                    Integer::NEGATIVE_ONE
                } else {
                    // X = 1
                    for (m, n) in mu_kappa[z1..j].iter_mut().zip(mu_j) {
                        *m = m.sub(n, prec);
                    }
                    Integer::ONE
                };
                self.sub_u_rows(kappa, j, &xj);
                x[j - z1] = xj;
            }
            if test {
                aa = z1;
                update_gram(self.g, kappa, z1, &x);
            }
            loops += 1;
            if !test {
                break;
            }
        }
        self.s[z1] = self.gm(kappa, kappa);
        for k in z1..kappa.saturating_sub(1) {
            self.s[k + 1] = self.s[k].sub_mul(&self.mu[kappa][k], &self.r[kappa][k], prec);
        }
        true
    }
}

crate_test_fn! {
// The L^2 algorithm with Gram–Schmidt data of precision `prec`, for the basis whose `d` by `d`
// Gram matrix is `g`, which is replaced by the Gram matrix of the reduced basis. The same
// operations are applied to the rows of `u`, if given. With `bound`, vectors whose squared
// Gram–Schmidt lengths are estimated to exceed it are removed from the end. Returns `None` if the
// reduction fails for lack of precision, and otherwise the number of vectors that are kept: all of
// them, without removal. A failure may leave `g` inconsistent with `u`, as in FLINT.
//
// This is equivalent to `fmpz_lll_mpf2_with_removal` from `fmpz_lll/lll_mpf.c`, FLINT 3.7.0-dev,
// for a Gram matrix, with the differences of `check_babai`, and these: the floating-point
// operations other than dot products are rounded to nearest, ties to even, rather than as FLINT's
// `nfloat` rounds them, r_kk is computed as s - mu r with a single rounding, and the number of
// iterations is bounded as in the double-precision version, which makes the algorithm fail rather
// than run indefinitely on a matrix that is not positive semidefinite.
#[allow(clippy::too_many_lines)]
lll_l2_mpf_gram(
    g: &mut IntegerMatrix,
    u: Option<&mut IntegerMatrix>,
    params: LllParams,
    prec: u64,
    bound: Option<&Natural>,
) -> Option<usize> {
    let d = g.height;
    if d == 0 {
        return Some(0);
    }
    if let Some(u) = u.as_ref() {
        assert_eq!(u.height, d, "the transform must have as many rows as the Gram matrix");
    }
    let ctt = LllFloat::from_f64((params.delta() + 1.0) / 2.0);
    let mut l2 = L2MpfGram {
        g,
        u,
        prec,
        mu: vec![vec![LllFloat::ZERO; d]; d],
        r: vec![vec![LllFloat::ZERO; d]; d],
        s: vec![LllFloat::ZERO; d],
        eta: params.eta(),
    };
    // The vectors with index at most `zeros` are zero vectors.
    let mut i = 0;
    while l2.g.elements[i * d + i] <= 0u32 {
        i += 1;
        if i >= d {
            break;
        }
    }
    let mut zeros = isize::exact_from(i) - 1;
    let mut kappa = i + 1;
    let mut kappamax = kappa;
    if zeros < isize::exact_from(d) - 1 {
        l2.r[i][i] = l2.gm(i, i);
    }
    let mut alpha = vec![0usize; d];
    // FLINT has no iteration bound here; the bound of the double-precision version makes the loop
    // terminate when the matrix is not positive semidefinite.
    let max_exp = (0..d)
        .map(|i| u64::try_from(get_d_2exp(&l2.g.elements[i * d + i]).1).unwrap_or(0))
        .max()
        .unwrap();
    let max_iter = gram_max_iter(d, max_exp, params.delta());
    let mut iter = 0u64;
    // The number of vectors not yet removed: FLINT's d, which a removal decreases.
    let mut d_active = d;
    while kappa < d_active {
        if iter >= max_iter {
            return None;
        }
        iter += 1;
        kappamax = kappamax.max(kappa);
        if !l2.check_babai(kappa, alpha[kappa], zeros) {
            return None;
        }
        // Lovász's condition, relaxed to (delta + 1) / 2.
        let tmp = l2.r[kappa - 1][kappa - 1].mul(&ctt, prec);
        if tmp.cmp_value(&l2.s[kappa - 1]) != Greater {
            alpha[kappa] = kappa;
            l2.r[kappa][kappa] =
                l2.s[kappa - 1].sub_mul(&l2.mu[kappa][kappa - 1], &l2.r[kappa][kappa - 1], prec);
            kappa += 1;
            continue;
        }
        // Find the insertion index; `kappa2` remains the initial kappa.
        let kappa2 = kappa;
        if let Some(bound) = bound
            && kappa == d_active - 1
        {
            // The last vector is removed, without being moved, if a heuristic lower bound on its
            // final squared Gram–Schmidt length exceeds the bound.
            let t = l2.mu[kappa][kappa - 1]
                .mul(&l2.r[kappa][kappa - 1], prec)
                .mul_2exp(1);
            if truncation_exceeds(&l2.s[kappa - 1].sub(&t, prec), bound) {
                d_active -= 1;
            }
            if kappa >= d_active {
                break;
            }
        }
        let mut tmp = tmp;
        loop {
            kappa -= 1;
            if isize::exact_from(kappa) > zeros + 1 {
                tmp = l2.r[kappa - 1][kappa - 1].mul(&ctt, prec);
            }
            if !(isize::exact_from(kappa) >= zeros + 2
                && l2.s[kappa - 1].cmp_value(&tmp) != Greater)
            {
                break;
            }
        }
        for a in &mut alpha[kappa..kappa2] {
            if kappa <= *a {
                *a = kappa;
            }
        }
        for i in (kappa + 1..=kappa2).rev() {
            alpha[i] = alpha[i - 1];
        }
        for a in &mut alpha[kappa2 + 1..=kappamax.min(d - 1)] {
            if kappa < *a {
                *a = kappa;
            }
        }
        alpha[kappa] = kappa;
        // Update mu and r.
        l2.mu[kappa..=kappa2].rotate_right(1);
        l2.r[kappa..=kappa2].rotate_right(1);
        l2.r[kappa][kappa] = l2.s[kappa].clone();
        // Update U and the Gram matrix.
        if let Some(u) = l2.u.as_mut() {
            let w = u.width;
            move_row(&mut u.elements, w, kappa2, kappa);
        }
        move_gram_row(l2.g, d_active, kappa, kappa2);
        if l2.r[kappa][kappa].sign() != Greater {
            zeros += 1;
            kappa += 1;
            l2.r[kappa][kappa] = l2.gm(kappa, kappa);
        }
        kappa += 1;
    }
    symmetrize_gram(l2.g);
    let mut newd = d_active;
    if let Some(bound) = bound {
        // Vectors are removed from the end while half their squared Gram–Schmidt lengths exceed
        // the bound.
        while newd != 0 && truncation_exceeds(&l2.r[newd - 1][newd - 1].mul_2exp(-1), bound) {
            newd -= 1;
        }
    }
    Some(newd)
}}
