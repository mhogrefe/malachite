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

//! The $L^2$ algorithm of Nguyen and Stehlé with multiprecision Gram–Schmidt data, ported from
//! FLINT's `fmpz_lll_mpf2` and `fmpz_lll_mpf` for a basis given by its rows, with the Gram matrix
//! approximated in floating point. The result may fail to be reduced; callers check it.

use crate::integer::Integer;
use crate::integer_matrix::IntegerMatrix;
use crate::integer_matrix::linear_algebra::is_lll_reduced::is_lll_reduced_with_prec;
use crate::integer_matrix::linear_algebra::is_lll_reduced_with_removal::*;
use crate::integer_matrix::linear_algebra::lll_float::LllFloat;
use crate::integer_matrix::linear_algebra::lll_packed::{
    PACKED_MAX_LIMBS_MPF, PACKED_MAX_SIZE, PackedRows, packed_limbs,
};
use crate::integer_matrix::linear_algebra::lll_reduce::leading_zero_rows;
use crate::integer_matrix::linear_algebra::lll_reduce_l2::{
    move_row, row_sub_mul, truncation_exceeds, update_after_insertion,
};
use crate::natural::Natural;
use alloc::vec;
use alloc::vec::Vec;
use core::cmp::Ordering::*;
use malachite_base::num::arithmetic::traits::AddMulAssign;
use malachite_base::num::basic::traits::{NegativeOne, One, Zero};
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::factorization::checked_next_prime::U64_MAX_PRIME;
use malachite_base::num::linear_algebra::lll::LllParams;
use malachite_base::num::linear_algebra::traits::{ModRank, Rank};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::num::modular::traits::Mod;

// FLINT's `SIZE_RED_FAILURE_THRESH`.
const SIZE_RED_FAILURE_THRESH: i64 = 5;

// initial - sum(x_i * y_i), approximately. This is `_gr_vec_dot` with `subtract` set.
fn dot_sub(initial: &LllFloat, xs: &[LllFloat], ys: &[LllFloat], prec: u64) -> LllFloat {
    LllFloat::dot(Some(initial), true, xs, ys, prec)
}

// sum(x_i * y_i), approximately. This is `_gr_vec_dot` without an initial value.
fn dot(xs: &[LllFloat], ys: &[LllFloat], prec: u64) -> LllFloat {
    // If the elements are integers with at most bx and by bits, every partial sum has at most bx +
    // by + bits(n) bits; if that is at most `prec`, the sum may be accumulated exactly.
    let int_bits = |zs: &[LllFloat]| {
        zs.iter().try_fold(0, |acc, z| {
            (z.exponent == 0).then(|| acc.max(z.mantissa.significant_bits()))
        })
    };
    if let (Some(bx), Some(by)) = (int_bits(xs), int_bits(ys))
        && bx + by + u64::exact_from(xs.len()).significant_bits() <= prec
    {
        let mut sum = Integer::ZERO;
        for (x, y) in xs.iter().zip(ys) {
            sum.add_mul_assign(&x.mantissa, &y.mantissa);
        }
        return LllFloat {
            mantissa: sum,
            exponent: 0,
        };
    }
    LllFloat::dot(None, false, xs, ys, prec)
}

struct L2Mpf<'a> {
    b: &'a mut IntegerMatrix,
    // The rows of `b` in packed form, if they are small enough; `b` is then only updated at the
    // end, and the scalar products are computed exactly from the packed rows.
    packed: Option<PackedRows>,
    u: Option<&'a mut IntegerMatrix>,
    d: usize,
    prec: u64,
    // Approximations of the rows.
    app_b: Vec<Vec<LllFloat>>,
    mu: Vec<Vec<LllFloat>>,
    r: Vec<Vec<LllFloat>>,
    // Approximations of the scalar products of the rows, None when not yet computed.
    app_sp: Vec<Option<LllFloat>>,
    s: Vec<LllFloat>,
    eta: f64,
}

impl L2Mpf<'_> {
    // Sets app_b[i] to the approximation of row i of B or, with packed rows, recomputes the bit
    // bound of row i.
    fn set_app_row(&mut self, i: usize) {
        if let Some(p) = self.packed.as_mut() {
            p.tighten(i);
            return;
        }
        let n = self.b.width;
        let prec = self.prec;
        for (x, y) in self.app_b[i]
            .iter_mut()
            .zip(&self.b.elements[i * n..(i + 1) * n])
        {
            *x = LllFloat::from_integer(y, prec);
        }
    }

    // Computes the approximate scalar product of rows i and j, if it is not known, and returns its
    // index in `app_sp`.
    fn compute_sp(&mut self, i: usize, j: usize) -> usize {
        let k = i * self.d + j;
        if self.app_sp[k].is_none() {
            let x = if let Some(p) = self.packed.as_ref() {
                LllFloat::from_integer(&p.dot(i, j, self.b.width), self.prec)
            } else {
                // A row's norm uses the same dot product as other scalar products.
                dot(&self.app_b[i], &self.app_b[j], self.prec)
            };
            self.app_sp[k] = Some(x);
        }
        k
    }

    // The approximate scalar product of rows i and j, computing it if necessary.
    fn sp(&mut self, i: usize, j: usize) -> &LllFloat {
        let k = self.compute_sp(i, j);
        self.app_sp[k].as_ref().unwrap()
    }

    // Subtracts x times row j from row `kappa`, in B and in U.
    fn sub_rows(&mut self, kappa: usize, j: usize, x: &Integer) {
        if let Some(p) = self.packed.as_mut() {
            if *x == 1u32 {
                p.row_sub(kappa, j);
            } else if *x == -1i32 {
                p.row_add(kappa, j);
            } else {
                p.row_sub_mul(kappa, j, x);
            }
        } else {
            let n = self.b.width;
            row_sub_mul(&mut self.b.elements, n, kappa, j, x, n);
        }
        if let Some(u) = self.u.as_mut() {
            let w = u.width;
            row_sub_mul(&mut u.elements, w, kappa, j, x, w);
        }
    }

    // FLINT's `fmpz_lll_check_babai_heuristic`, for a basis: size-reduces row `kappa` and computes
    // its Gram–Schmidt data. Returns false if the size reduction does not converge.
    fn check_babai(&mut self, kappa: usize, a: usize, zeros: isize, kappamax: usize) -> bool {
        let prec = self.prec;
        let z1 = usize::exact_from(zeros + 1);
        let mut aa = a.max(z1);
        let halfplus = LllFloat::from_f64((self.eta + 0.5) / 2.0);
        let onedothalfplus = LllFloat::from_f64(1.0 + (self.eta + 0.5) / 2.0);
        let mut loops = 0u64;
        let mut max_expo = i64::MAX;
        loop {
            let mut test = false;
            for j in aa..kappa {
                let k = self.compute_sp(kappa, j);
                let rtmp = dot_sub(
                    self.app_sp[k].as_ref().unwrap(),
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
            for j in (z1..kappa).rev() {
                // The relaxed size-reduction condition.
                if self.mu[kappa][j].cmp_abs(&halfplus) != Greater {
                    continue;
                }
                test = true;
                let (lo, hi) = self.mu.split_at_mut(kappa);
                let mu_j = &lo[j][z1..j];
                let mu_kappa = &mut hi[0];
                if mu_kappa[j].cmp_abs(&onedothalfplus) == Greater {
                    // FLINT rounds mu to the nearest integer in floating point, so the multiplier
                    // is the integer rounded to the working precision.
                    let xf = LllFloat::from_integer(&mu_kappa[j].round_to_integer(), prec);
                    let x = xf.to_integer();
                    for (m, n) in mu_kappa[z1..j].iter_mut().zip(mu_j) {
                        *m = m.sub_mul(&xf, n, prec);
                    }
                    self.sub_rows(kappa, j, &x);
                } else {
                    // X = 1 or -1
                    let x = if mu_kappa[j].sign() == Less {
                        for (m, n) in mu_kappa[z1..j].iter_mut().zip(mu_j) {
                            *m = m.add(n, prec);
                        }
                        Integer::NEGATIVE_ONE
                    } else {
                        for (m, n) in mu_kappa[z1..j].iter_mut().zip(mu_j) {
                            *m = m.sub(n, prec);
                        }
                        Integer::ONE
                    };
                    self.sub_rows(kappa, j, &x);
                }
            }
            if test {
                self.set_app_row(kappa);
                aa = z1;
                let d = self.d;
                for i in z1..=kappa {
                    self.app_sp[kappa * d + i] = None;
                }
                for i in kappa + 1..=kappamax.min(d - 1) {
                    self.app_sp[i * d + kappa] = None;
                }
            }
            loops += 1;
            if !test {
                break;
            }
        }
        self.s[z1] = self.sp(kappa, kappa).clone();
        for k in z1..kappa.saturating_sub(1) {
            self.s[k + 1] = self.s[k].sub_mul(&self.mu[kappa][k], &self.r[kappa][k], prec);
        }
        true
    }
}

// Runs the L^2 algorithm with Gram–Schmidt data of precision `prec` on the rows of `b`, applying
// the same row operations to `u`. Returns false if it fails for lack of precision; either way, `b`
// (and `u`) have been changed by unimodular row operations only.
//
// This is equivalent to `fmpz_lll_mpf2` from `fmpz_lll/lll_mpf.c`, FLINT 3.7.0-dev, for a basis
// with an approximate Gram matrix and no removals, except that the floating-point operations other
// than dot products are rounded to nearest, ties to even, rather than as FLINT's `nfloat` rounds
// them, and that the dot products are computed as `nfloat` computes them at every precision, while
// FLINT uses `arf` above 66 limbs.
crate_test_fn! {
#[inline]
lll_l2_mpf(
    b: &mut IntegerMatrix,
    u: Option<&mut IntegerMatrix>,
    params: LllParams,
    prec: u64,
) -> bool {
    lll_l2_mpf_with_packing(b, u, params, prec, true)
}}

crate_test_fn! {
// `lll_l2_mpf`, with the rows packed, as in FLINT, if `allow_packing` is true and the elements are
// small enough; the scalar products are then computed exactly, so the result may differ.
#[allow(clippy::too_many_lines)]
lll_l2_mpf_with_packing(
    b: &mut IntegerMatrix,
    u: Option<&mut IntegerMatrix>,
    params: LllParams,
    prec: u64,
    allow_packing: bool,
) -> bool {
    lll_l2_mpf_core(b, u, params, prec, allow_packing, None).is_some()
}}

crate_test_fn! {
// `lll_l2_mpf` with removal: rows whose squared Gram–Schmidt lengths are estimated to exceed
// `bound` are removed from the end. Returns `None` if the reduction fails, and otherwise the number
// of rows that are kept.
//
// This is equivalent to `fmpz_lll_mpf2_with_removal` from `fmpz_lll/lll_mpf.c`, FLINT 3.7.0-dev,
// for a basis with an approximate Gram matrix, with the same differences as `lll_l2_mpf`.
#[inline]
lll_l2_mpf_with_removal(
    b: &mut IntegerMatrix,
    u: Option<&mut IntegerMatrix>,
    params: LllParams,
    prec: u64,
    bound: &Natural,
) -> Option<usize> {
    lll_l2_mpf_core(b, u, params, prec, true, Some(bound))
}}

// The multiprecision L^2 algorithm, with removal if `gs_b` is given. Returns `None` if it fails,
// and otherwise the number of rows kept: all of them, without removal.
#[allow(clippy::too_many_lines)]
fn lll_l2_mpf_core(
    b: &mut IntegerMatrix,
    u: Option<&mut IntegerMatrix>,
    params: LllParams,
    prec: u64,
    allow_packing: bool,
    gs_b: Option<&Natural>,
) -> Option<usize> {
    let d = b.height;
    let n = b.width;
    if d == 0 {
        return Some(0);
    }
    let ctt = LllFloat::from_f64((params.delta() + 1.0) / 2.0);
    // Pack the rows if their elements are small; the scalar products are then computed exactly.
    let packed = if allow_packing {
        let m = packed_limbs(b);
        (m <= PACKED_MAX_LIMBS_MPF && d * n * m <= PACKED_MAX_SIZE)
            .then(|| PackedRows::from_matrix(b, m))
    } else {
        None
    };
    let mut l2 = L2Mpf {
        packed,
        app_b: vec![vec![LllFloat::ZERO; n]; d],
        mu: vec![vec![LllFloat::ZERO; d]; d],
        r: vec![vec![LllFloat::ZERO; d]; d],
        app_sp: vec![None; d * d],
        s: vec![LllFloat::ZERO; d],
        eta: params.eta(),
        prec,
        b,
        u,
        d,
    };
    if l2.packed.is_none() {
        for i in 0..d {
            l2.set_app_row(i);
        }
    }
    let mut alpha = vec![0usize; d];
    let mut app_sp_tmp: Vec<Option<LllFloat>> = vec![None; d];
    let mut i = 0;
    loop {
        if l2.sp(i, i).sign() != Equal {
            break;
        }
        i += 1;
        if i >= d {
            break;
        }
    }
    // All rows with index at most `zeros` are zero.
    let mut zeros = isize::exact_from(i) - 1;
    let mut kappa = i + 1;
    let mut kappamax = kappa;
    if zeros < isize::exact_from(d) - 1 {
        l2.r[i][i] = l2.sp(i, i).clone();
    }
    // The number of rows not yet removed: FLINT's d, which a removal decreases.
    let mut d_active = d;
    while kappa < d_active {
        kappamax = kappamax.max(kappa);
        if let Some(p) = l2.packed.as_mut() {
            p.maybe_shrink();
        }
        if !l2.check_babai(kappa, alpha[kappa], zeros, kappamax) {
            if let Some(p) = l2.packed.as_ref() {
                p.to_matrix(l2.b);
            }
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
        // Find the insertion index.
        let kappa2 = kappa;
        if let Some(bound) = gs_b
            && kappa == d_active - 1
        {
            // The last row is removed, without being moved, if a heuristic lower bound on its final
            // squared Gram–Schmidt length exceeds the bound.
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
        let z2 = zeros + 2;
        loop {
            kappa -= 1;
            if isize::exact_from(kappa) > zeros + 1 {
                tmp = l2.r[kappa - 1][kappa - 1].mul(&ctt, prec);
            }
            if !(isize::exact_from(kappa) >= z2 && l2.s[kappa - 1].cmp_value(&tmp) != Greater) {
                break;
            }
        }
        // Update mu and r.
        l2.mu[kappa..=kappa2].rotate_right(1);
        l2.r[kappa..=kappa2].rotate_right(1);
        l2.r[kappa][kappa] = l2.s[kappa].clone();
        // Update B, U, and appB.
        if let Some(p) = l2.packed.as_mut() {
            p.move_row(kappa2, kappa);
        } else {
            move_row(&mut l2.b.elements, n, kappa2, kappa);
        }
        if let Some(u) = l2.u.as_mut() {
            let w = u.width;
            move_row(&mut u.elements, w, kappa2, kappa);
        }
        l2.app_b[kappa..=kappa2].rotate_right(1);
        update_after_insertion(
            &mut alpha,
            &mut l2.app_sp,
            &mut app_sp_tmp,
            kappa,
            kappa2,
            kappamax,
        );
        if l2.r[kappa][kappa].sign() != Greater {
            zeros += 1;
            kappa += 1;
            l2.app_sp[kappa * d + kappa] = None;
            l2.r[kappa][kappa] = l2.sp(kappa, kappa).clone();
        }
        kappa += 1;
    }
    if let Some(p) = l2.packed.as_ref() {
        p.to_matrix(l2.b);
    }
    let mut newd = d_active;
    if let Some(bound) = gs_b {
        // Rows are removed from the end while half their squared Gram–Schmidt lengths exceed the
        // bound.
        while newd != 0 && truncation_exceeds(&l2.r[newd - 1][newd - 1].mul_2exp(-1), bound) {
            newd -= 1;
        }
    }
    Some(newd)
}

// Reduces the rows of `b` by the multiprecision L^2 algorithm with increasing precision, applying
// the same row operations to `u`, until the result is reduced. Returns false, leaving `b` and `u`
// changed by unimodular row operations only, so that the caller can finish the reduction exactly,
// in two cases where FLINT would keep increasing the precision indefinitely: if the rows after the
// leading zero rows are linearly dependent, since a dependent row's Gram–Schmidt length is
// rounded to a tiny positive number rather than to zero, so that the size reduction of the rows
// after it never converges; and if the precision exceeds the size of the integers that the exact
// algorithm would use.
//
// This is equivalent to `fmpz_lll_mpf` from `fmpz_lll/lll_mpf.c`, FLINT 3.7.0-dev, for a basis with
// an approximate Gram matrix.
crate_test_fn! {
#[inline]
lll_mpf(
    b: &mut IntegerMatrix,
    u: Option<&mut IntegerMatrix>,
    params: LllParams,
) -> bool {
    lll_mpf_core(b, u, params, None).is_some()
}}

crate_test_fn! {
// `lll_mpf` with removal. Returns `None` if it gives up, and otherwise the smallest number of rows
// that can be kept, as `lll_removal_newd_exact` determines it.
//
// This is equivalent to `fmpz_lll_mpf_with_removal` from `fmpz_lll/lll_mpf.c`, FLINT 3.7.0-dev, for
// a basis with an approximate Gram matrix, with the same differences as `lll_mpf`.
#[inline]
lll_mpf_with_removal(
    b: &mut IntegerMatrix,
    u: Option<&mut IntegerMatrix>,
    params: LllParams,
    bound: &Natural,
) -> Option<usize> {
    lll_mpf_core(b, u, params, Some(bound))
}}

// The multiprecision L^2 algorithm with increasing precision, with removal if `gs_b` is given.
// Returns `None` if it gives up, and otherwise the number of rows kept: all of them, without
// removal.
fn lll_mpf_core(
    b: &mut IntegerMatrix,
    mut u: Option<&mut IntegerMatrix>,
    params: LllParams,
    gs_b: Option<&Natural>,
) -> Option<usize> {
    let n = b.width;
    let zeros = leading_zero_rows(&b.elements, b.height, n);
    let m = b.height - zeros;
    let rows = IntegerMatrix {
        elements: b.elements[zeros * n..].to_vec(),
        height: m,
        width: n,
    };
    // The rank modulo a prime is at most the rank, so the exact rank is only needed when the rank
    // modulo the prime is deficient.
    let full = u64::exact_from(m);
    if (&rows).mod_op(U64_MAX_PRIME).mod_rank(U64_MAX_PRIME) < full && rows.rank() < full {
        return None;
    }
    // The Gram determinants of the rows have at most 2 d (bits + log_2 n) bits.
    let max_bits = b
        .elements
        .iter()
        .map(SignificantBits::significant_bits)
        .max()
        .unwrap_or(0);
    let bits_per_row = max_bits + u64::exact_from(b.width).significant_bits();
    let max_prec = ((u64::exact_from(b.height) * bits_per_row) << 1) + 64;
    let mut prec = 0;
    let mut loops = 0;
    loop {
        if loops < 20 {
            prec += 64;
        } else {
            prec <<= 1;
        }
        let result = lll_l2_mpf_core(b, u.as_deref_mut(), params, prec, true, gs_b);
        loops += 1;
        let newd = match (result, gs_b) {
            (Some(_), None) => is_lll_reduced_with_prec(b, params, prec).then_some(b.height),
            (Some(newd), Some(bound)) => {
                is_lll_reduced_with_removal_with_prec(b, params, bound, newd, prec)
            }
            (None, _) => None,
        };
        if newd.is_some() {
            return newd;
        }
        if prec > max_prec {
            return None;
        }
    }
}
