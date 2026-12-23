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

//! The $L^2$ algorithm of Nguyen and Stehlé, with Gram–Schmidt data in double precision, for a
//! basis given by its exact Gram matrix, ported from FLINT's `fmpz_lll_d` for the `GRAM`
//! representation. The result may fail to be reduced; callers check it.

use crate::integer::Integer;
use crate::integer_matrix::IntegerMatrix;
use crate::integer_matrix::linear_algebra::lll_reduce_l2::{
    CPU_SIZE_1, MAX_LONG, SIZE_RED_FAILURE_THRESH, get_d_2exp, move_row, mul_2exp, row_sub_mul,
    truncation_2exp_exceeds,
};
use crate::natural::Natural;
use alloc::vec;
use alloc::vec::Vec;
use core::cmp::Ordering::*;
use malachite_base::num::arithmetic::traits::AddMulAssign;
use malachite_base::num::basic::traits::Zero;
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::linear_algebra::lll::LllParams;

// The state of the algorithm. The lower triangle of `g` is the Gram matrix of the current basis;
// its upper triangle is not read or kept up to date until the end. `expo[i]` is the exponent of
// g[i][i], by which the Gram–Schmidt data of vector i are scaled.
struct L2Gram<'a> {
    g: &'a mut IntegerMatrix,
    u: Option<&'a mut IntegerMatrix>,
    // The number of vectors not yet removed: FLINT's d, which a removal decreases.
    d: usize,
    expo: Vec<i64>,
    mu: Vec<Vec<f64>>,
    r: Vec<Vec<f64>>,
    s: Vec<f64>,
    eta: f64,
}

impl L2Gram<'_> {
    #[inline]
    fn gm(&self, i: usize, j: usize) -> &Integer {
        &self.g.elements[i * self.g.width + j]
    }

    #[inline]
    fn gm_mut(&mut self, i: usize, j: usize) -> &mut Integer {
        let w = self.g.width;
        &mut self.g.elements[i * w + j]
    }

    // g[i][j], converted to an f64 and scaled by 2^-expo[k].
    fn gm_scaled(&self, i: usize, j: usize, k: usize) -> f64 {
        let (m, e) = get_d_2exp(self.gm(i, j));
        mul_2exp(m, e - self.expo[k])
    }

    // Swaps g[i1][j1] and g[i2][j2].
    fn swap_gm(&mut self, i1: usize, j1: usize, i2: usize, j2: usize) {
        let w = self.g.width;
        self.g.elements.swap(i1 * w + j1, i2 * w + j2);
    }

    // Subtracts x times row j of U from row `kappa`.
    fn sub_u_rows(&mut self, kappa: usize, j: usize, x: &Integer) {
        if let Some(u) = self.u.as_mut() {
            let w = u.width;
            row_sub_mul(&mut u.elements, w, kappa, j, x, w);
        }
    }

    // FLINT's `fmpz_lll_check_babai` for a Gram matrix: size-reduces vector `kappa` against the
    // vectors before it, computing its Gram–Schmidt data and updating the Gram matrix exactly.
    // Returns false if the size reduction does not seem to converge.
    //
    // This is equivalent to `_fmpz_lll_check_babai` from `fmpz_lll/lll_check_babai.c`, FLINT
    // 3.7.0-dev, for a Gram matrix (or a basis with an exact Gram matrix) and without advance size
    // reduction.
    #[allow(clippy::too_many_lines)]
    fn check_babai(&mut self, kappa: usize, a: usize, zeros: isize) -> bool {
        let z1 = usize::exact_from(zeros + 1);
        let aa = if isize::exact_from(a) > zeros { a } else { z1 };
        let mut aa = aa;
        let halfplus = (self.eta + 0.5) / 2.0;
        let onedothalfplus = 1.0 + halfplus;
        let mut max_expo = i64::from(i32::MAX);
        let mut loops = 0u64;
        loop {
            let mut test = false;
            // Compute the Gram–Schmidt data for stage kappa.
            for j in aa..kappa {
                let x = match j.cmp(&(z1 + 1)) {
                    Greater => {
                    let tmp = mul_2exp(
                        self.mu[j][z1] * self.r[kappa][z1],
                        self.expo[j] - self.expo[z1],
                    );
                    let mut rtmp = self.gm_scaled(kappa, j, kappa) - tmp;
                    for k in z1 + 1..j - 1 {
                        let tmp = mul_2exp(
                            self.mu[j][k] * self.r[kappa][k],
                            self.expo[j] - self.expo[k],
                        );
                        rtmp -= tmp;
                    }
                    let tmp = mul_2exp(
                        self.mu[j][j - 1] * self.r[kappa][j - 1],
                        self.expo[j] - self.expo[j - 1],
                    );
                    rtmp - tmp
                    }
                    Equal => {
                    let tmp = mul_2exp(
                        self.mu[j][z1] * self.r[kappa][z1],
                        self.expo[j] - self.expo[z1],
                    );
                    self.gm_scaled(kappa, j, kappa) - tmp
                    }
                    Less => self.gm_scaled(kappa, j, kappa),
                };
                self.r[kappa][j] = x;
                self.mu[kappa][j] = x / self.r[j][j];
            }
            if loops >= 20 {
                let mut new_max_expo = i64::from(i32::MIN);
                for j in 0..kappa {
                    let expo2 = i64::from(libm::frexp(self.mu[kappa][j]).1);
                    new_max_expo = new_max_expo.max(self.expo[kappa] - self.expo[j] + expo2);
                }
                if new_max_expo > max_expo - SIZE_RED_FAILURE_THRESH {
                    return false;
                }
                max_expo = new_max_expo;
            }
            // Compute the multipliers X_j.
            let mut x = vec![Integer::ZERO; kappa - z1];
            for j in (z1..kappa).rev() {
                // The relaxed size-reduction condition.
                let tmp = mul_2exp(
                    libm::fabs(self.mu[kappa][j]),
                    self.expo[kappa] - self.expo[j],
                );
                if tmp <= halfplus {
                    continue;
                }
                test = true;
                let exponent = self.expo[j] - self.expo[kappa];
                // The cases X = +-1 are handled separately.
                if tmp <= onedothalfplus {
                    let sign = if self.mu[kappa][j] >= 0.0 { 1.0 } else { -1.0 };
                    x[j - z1] = Integer::from(if sign > 0.0 { 1 } else { -1 });
                    for k in z1..j {
                        let tmp = mul_2exp(self.mu[j][k], exponent);
                        self.mu[kappa][k] -= sign * tmp;
                    }
                    let xj = x[j - z1].clone();
                    self.sub_u_rows(kappa, j, &xj);
                    continue;
                }
                // Now |X| >= 2.
                let tmp = mul_2exp(self.mu[kappa][j], -exponent);
                if tmp < MAX_LONG && tmp > -MAX_LONG {
                    let tmp = if tmp < 0.0 {
                        libm::ceil(tmp - 0.5)
                    } else {
                        libm::floor(tmp + 0.5)
                    };
                    for k in z1..j {
                        let rtmp = mul_2exp(tmp * self.mu[j][k], exponent);
                        self.mu[kappa][k] -= rtmp;
                    }
                    #[allow(clippy::cast_possible_truncation)]
                    let xx = tmp as i64;
                    x[j - z1] = Integer::from(xx);
                    self.sub_u_rows(kappa, j, &Integer::from(xx));
                } else {
                    let (m, e) = libm::frexp(self.mu[kappa][j]);
                    #[allow(clippy::cast_possible_truncation)]
                    let mut xx = (m * MAX_LONG) as i64;
                    let exponent =
                        i64::from(e) + self.expo[kappa] - self.expo[j] - CPU_SIZE_1;
                    if exponent <= 0 {
                        // This case is extremely rare.
                        xx <<= -exponent;
                        x[j - z1] = Integer::from(xx);
                        self.sub_u_rows(kappa, j, &Integer::from(xx));
                        for k in z1..j {
                            #[allow(clippy::cast_precision_loss)]
                            let rtmp = mul_2exp(
                                (xx as f64) * self.mu[j][k],
                                self.expo[j] - self.expo[kappa],
                            );
                            self.mu[kappa][k] -= rtmp;
                        }
                    } else {
                        let xj = Integer::from(xx) << u64::exact_from(exponent);
                        self.sub_u_rows(kappa, j, &xj);
                        x[j - z1] = xj;
                        for k in z1..j {
                            #[allow(clippy::cast_precision_loss)]
                            let rtmp = mul_2exp(
                                (xx as f64) * self.mu[j][k],
                                exponent + self.expo[j] - self.expo[kappa],
                            );
                            self.mu[kappa][k] -= rtmp;
                        }
                    }
                }
            }
            if test {
                aa = z1;
                self.update_gram(kappa, z1, &x);
            }
            loops += 1;
            if !test {
                break;
            }
        }
        let (m, e) = get_d_2exp(self.gm(kappa, kappa));
        self.s[z1] = mul_2exp(m, e - self.expo[kappa]);
        for k in z1..kappa.saturating_sub(1) {
            let tmp = mul_2exp(
                self.mu[kappa][k] * self.r[kappa][k],
                self.expo[kappa] - self.expo[k],
            );
            self.s[k + 1] = self.s[k] - tmp;
        }
        true
    }

    // After vector `kappa` has had x[j - z1] times vector j subtracted from it, for z1 <= j <
    // kappa, updates the Gram matrix: its diagonal element, the rest of its row, and its column.
    fn update_gram(&mut self, kappa: usize, z1: usize, x: &[Integer]) {
        let mut t;
        for j in z1..kappa {
            let xj = &x[j - z1];
            t = xj * xj;
            let gjj = self.gm(j, j).clone();
            self.gm_mut(kappa, kappa).add_mul_assign(&t, &gjj);
            t = (xj * self.gm(kappa, j)) << 1u32;
            *self.gm_mut(kappa, kappa) -= &t;
            for i in z1..j {
                t = (&x[i - z1] * xj * self.gm(j, i)) << 1u32;
                *self.gm_mut(kappa, kappa) += &t;
            }
        }
        self.expo[kappa] = get_d_2exp(self.gm(kappa, kappa)).1;
        for i in z1..kappa {
            let mut sum = Integer::ZERO;
            for j in z1..=i {
                sum.add_mul_assign(&x[j - z1], self.gm(i, j));
            }
            for j in i + 1..kappa {
                sum.add_mul_assign(&x[j - z1], self.gm(j, i));
            }
            *self.gm_mut(kappa, i) -= sum;
        }
        for i in kappa + 1..self.g.height {
            let mut sum = Integer::ZERO;
            for j in z1..kappa {
                sum.add_mul_assign(&x[j - z1], self.gm(i, j));
            }
            *self.gm_mut(i, kappa) -= sum;
        }
    }

    // After vector `kappa2` has been moved to position `kappa < kappa2`, permutes the lower
    // triangle of the Gram matrix accordingly.
    //
    // This is step 8 of the main loop of `_fmpz_lll_d` from `fmpz_lll/lll_d.c`, FLINT 3.7.0-dev,
    // for an exact Gram matrix.
    fn move_gram_row(&mut self, kappa: usize, kappa2: usize) {
        let d = self.d;
        for j in (kappa + 1..=kappa2).rev() {
            for i in kappa2..d {
                self.swap_gm(i, j, i, j - 1);
            }
            for i in 0..kappa {
                self.swap_gm(j, i, j - 1, i);
            }
        }
        for j in (kappa + 1..=kappa2).rev() {
            for i in (kappa + 1..=j).rev() {
                self.swap_gm(j, i, j - 1, i - 1);
            }
        }
        let mut j = 0;
        while j << 1 < kappa2 - kappa {
            self.swap_gm(kappa + j, kappa, kappa2 - j, kappa);
            j += 1;
        }
    }
}

crate_test_fn! {
// The L^2 algorithm with double-precision Gram–Schmidt data, for the basis whose `d` by `d` Gram
// matrix is `g`, which is replaced by the Gram matrix of the reduced basis. The same operations
// are applied to the rows of `u`, if given. With `bound`, vectors whose squared Gram–Schmidt
// lengths are estimated to exceed it are removed from the end. Returns `None` if the reduction
// fails, and otherwise the number of vectors that are kept: all of them, without removal.
//
// This is equivalent to `_fmpz_lll_d` from `fmpz_lll/lll_d.c`, FLINT 3.7.0-dev, for a Gram matrix,
// as called by `fmpz_lll_d` (without `bound`) and `fmpz_lll_d_with_removal_knapsack` (with it):
// for a Gram matrix the two differ only in the removals.
#[allow(clippy::too_many_lines)]
lll_l2_gram_d(
    g: &mut IntegerMatrix,
    u: Option<&mut IntegerMatrix>,
    params: LllParams,
    bound: Option<&Natural>,
) -> Option<usize> {
    let d = g.height;
    if d == 0 {
        return Some(0);
    }
    if let Some(u) = u.as_ref() {
        assert_eq!(u.height, d, "the transform must have as many rows as the Gram matrix");
    }
    let delta = params.delta();
    let ctt = (delta + 1.0) / 2.0;
    let mut l2 = L2Gram {
        g,
        u,
        d,
        expo: vec![0; d],
        mu: vec![vec![0.0; d]; d],
        r: vec![vec![0.0; d]; d],
        s: vec![0.0; d],
        eta: params.eta(),
    };
    // Initialization.
    let mut max_exp = 0u64;
    for i in 0..d {
        let e = get_d_2exp(l2.gm(i, i)).1;
        l2.expo[i] = e;
        max_exp = max_exp.max(u64::try_from(e).unwrap_or(0));
    }
    #[allow(
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss
    )]
    let max_iter = {
        let d64 = u64::exact_from(d);
        ((d64 - 1) as f64
            + ((d64 - 1) * d64 * max_exp) as f64 / libm::log2(8.0 / (delta + 7.0))) as u64
    };
    // The vectors with index at most `zeros` are zero vectors.
    let mut i = 0;
    while *l2.gm(i, i) <= 0u32 {
        i += 1;
        if i >= d {
            break;
        }
    }
    let mut zeros = isize::exact_from(i) - 1;
    let mut kappa = i + 1;
    let mut kappamax = kappa;
    if zeros < isize::exact_from(d) - 1 {
        l2.r[i][i] = l2.gm_scaled(i, i, i);
    }
    let mut alpha = vec![0usize; d];
    let mut num_failed_fast = 0;
    let mut iter = 0u64;
    while kappa < l2.d {
        if iter >= max_iter {
            break;
        }
        iter += 1;
        kappamax = kappamax.max(kappa);
        // The Babai algorithm. For a Gram matrix, FLINT's heuristic version is the same as the
        // plain one.
        let babai_ok = num_failed_fast < 50 && l2.check_babai(kappa, alpha[kappa], zeros);
        if !babai_ok {
            num_failed_fast += 1;
            if !l2.check_babai(kappa, alpha[kappa], zeros) {
                return None;
            }
        }
        // Lovász's condition.
        let tmp = mul_2exp(
            l2.r[kappa - 1][kappa - 1] * ctt,
            l2.expo[kappa - 1] - l2.expo[kappa],
        );
        if tmp <= l2.s[kappa - 1] {
            alpha[kappa] = kappa;
            let tmp = mul_2exp(
                l2.mu[kappa][kappa - 1] * l2.r[kappa][kappa - 1],
                l2.expo[kappa] - l2.expo[kappa - 1],
            );
            l2.r[kappa][kappa] = l2.s[kappa - 1] - tmp;
            kappa += 1;
            continue;
        }
        // Find the insertion index; `kappa2` remains the initial kappa.
        let kappa2 = kappa;
        if let Some(bound) = bound
            && kappa == l2.d - 1
        {
            // The last vector is removed, without being moved, if a heuristic lower bound on its
            // final squared Gram–Schmidt length exceeds the bound.
            let tmp = mul_2exp(
                2.0 * l2.mu[kappa][kappa - 1] * l2.r[kappa][kappa - 1],
                l2.expo[kappa] - l2.expo[kappa - 1],
            );
            if truncation_2exp_exceeds(l2.s[kappa - 1] - tmp, l2.expo[kappa], bound) {
                l2.d -= 1;
            }
            if kappa >= l2.d {
                break;
            }
        }
        let mut tmp = tmp;
        loop {
            kappa -= 1;
            if isize::exact_from(kappa) > zeros + 1 {
                tmp = mul_2exp(
                    l2.r[kappa - 1][kappa - 1] * ctt,
                    l2.expo[kappa - 1] - l2.expo[kappa2],
                );
            }
            if !(isize::exact_from(kappa) >= zeros + 2 && l2.s[kappa - 1] <= tmp) {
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
        l2.r[kappa][kappa] = l2.s[kappa];
        // Update U, expo, and the Gram matrix.
        if let Some(u) = l2.u.as_mut() {
            let w = u.width;
            move_row(&mut u.elements, w, kappa2, kappa);
        }
        l2.expo[kappa..=kappa2].rotate_right(1);
        l2.move_gram_row(kappa, kappa2);
        if l2.r[kappa][kappa] <= 0.0 {
            zeros += 1;
            kappa += 1;
            l2.r[kappa][kappa] = l2.gm_scaled(kappa, kappa, kappa);
        }
        kappa += 1;
    }
    // Restore the upper triangle of the Gram matrix.
    let w = l2.g.width;
    for i in 0..d {
        for j in i + 1..d {
            l2.g.elements[i * w + j] = l2.g.elements[j * w + i].clone();
        }
    }
    let mut newd = l2.d;
    if let Some(bound) = bound {
        // Vectors are removed from the end while half their squared Gram–Schmidt lengths exceed
        // the bound.
        while newd != 0
            && truncation_2exp_exceeds(l2.r[newd - 1][newd - 1], l2.expo[newd - 1] - 1, bound)
        {
            newd -= 1;
        }
    }
    if kappa < l2.d {
        return None;
    }
    Some(newd)
}}
