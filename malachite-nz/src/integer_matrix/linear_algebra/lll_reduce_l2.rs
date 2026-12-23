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

//! The $L^2$ algorithm of Nguyen and Stehlé, with Gram–Schmidt data in double precision, ported
//! from FLINT's `fmpz_lll_d` and `fmpz_lll_d_heuristic` for a basis given by its rows, with the
//! Gram matrix approximated in floating point. The result may fail to be reduced; callers check it.

use crate::integer::Integer;
use crate::integer_matrix::IntegerMatrix;
use crate::integer_matrix::linear_algebra::lll_float::LllFloat;
use crate::integer_matrix::linear_algebra::lll_packed::{
    PACKED_MAX_LIMBS, PACKED_MAX_SIZE, PackedRows, packed_limbs,
};
use crate::natural::Natural;
use alloc::vec;
use alloc::vec::Vec;
use core::cmp::Ordering::*;
use malachite_base::num::arithmetic::traits::{AddMulAssign, SubMulAssign};
use malachite_base::num::basic::traits::{NegativeOne, One, Zero};
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::linear_algebra::lll::LllParams;
use malachite_base::num::logic::traits::SignificantBits;

// The number of mantissa bits of an f64 that the reduction relies on, FLINT's `CPU_SIZE_1`.
pub(crate) const CPU_SIZE_1: i64 = 53;
// 2^53 - 1, the largest integer handled as an exact f64, FLINT's `FMPZ_LLL_MAX_LONG`.
pub(crate) const MAX_LONG: f64 = 9007199254740991.0;
// FLINT's `SIZE_RED_FAILURE_THRESH`.
pub(crate) const SIZE_RED_FAILURE_THRESH: i64 = 5;

// Whether x, truncated to an integer, is greater than `bound`; that is, whether x >= bound + 1.
// This is FLINT's comparison of a Gram–Schmidt length, converted to an `fmpz` by truncation, with
// `gs_B`.
pub(crate) fn truncation_exceeds(x: &LllFloat, bound: &Natural) -> bool {
    x.cmp_value(&LllFloat {
        mantissa: Integer::from(bound + Natural::ONE),
        exponent: 0,
    }) != Less
}

// Whether x * 2^e, truncated to an integer, is greater than `bound`, as `truncation_exceeds`. This
// is FLINT's `fmpz_set_d_2exp` followed by a comparison with `gs_B`.
pub(crate) fn truncation_2exp_exceeds(x: f64, e: i64, bound: &Natural) -> bool {
    x.is_finite() && {
        let mut x = LllFloat::from_f64(x);
        x.exponent += e;
        truncation_exceeds(&x, bound)
    }
}

#[inline]
pub(crate) fn mul_2exp(x: f64, e: i64) -> f64 {
    libm::scalbn(x, i32::exact_from(e.clamp(-4000, 4000)))
}

fn dot(xs: &[f64], ys: &[f64]) -> f64 {
    let mut sum = 0.0;
    for (x, y) in xs.iter().zip(ys) {
        sum += x * y;
    }
    sum
}

fn norm(xs: &[f64]) -> f64 {
    let mut sum = 0.0;
    for x in xs {
        sum += x * x;
    }
    sum
}

// Returns (m, e) with |m| in [1/2, 1) and x = m 2^e, m truncated to 53 bits, or (0, 0) for zero.
// This is FLINT's `fmpz_get_d_2exp`.
pub(crate) fn get_d_2exp(x: &Integer) -> (f64, i64) {
    let bits = x.significant_bits();
    if bits == 0 {
        return (0.0, 0);
    }
    let abs = x.unsigned_abs_ref();
    let top = if bits <= 53 {
        u64::exact_from(abs)
    } else {
        u64::exact_from(&(abs >> (bits - 53)))
    };
    #[allow(clippy::cast_precision_loss)]
    let m = mul_2exp(top as f64, -i64::exact_from(bits.min(53)));
    (if *x < 0u32 { -m } else { m }, i64::exact_from(bits))
}

crate_test_fn! {
// Sets `out` to approximations of `xs` scaled by 2^-e, where e is the largest exponent of the
// elements, and returns e. This is FLINT's `_fmpz_vec_get_d_vec_2exp`.
get_d_vec_2exp(out: &mut [f64], xs: &[Integer]) -> i64 {
    let mut max_exp = 0;
    let mut exps = Vec::with_capacity(xs.len());
    for (o, x) in out.iter_mut().zip(xs) {
        let (m, e) = get_d_2exp(x);
        *o = m;
        exps.push(e);
        max_exp = max_exp.max(e);
    }
    for (o, e) in out.iter_mut().zip(exps) {
        *o = mul_2exp(*o, e - max_exp);
    }
    max_exp
}}

// The largest distance, over the rows i, between column i and the last nonzero element of row i.
// This is FLINT's `fmpz_lll_shift`.
fn shift(b: &IntegerMatrix) -> usize {
    let n = b.width;
    let mut shift = 0;
    for i in 0..b.height {
        let row = &b.elements[i * n..(i + 1) * n];
        let mut j = n;
        while j > i + shift + 1 && row[j - 1] == 0u32 {
            j -= 1;
        }
        // The last nonzero column considered is j - 1.
        if j > 0 && j - 1 > i && shift < j - 1 - i {
            shift = j - 1 - i;
        }
    }
    shift
}

// Row operations on a matrix of width `width` stored row-major: row k -= x * row j, for the first
// `len` columns.
pub(crate) fn row_sub_mul(
    xs: &mut [Integer],
    width: usize,
    k: usize,
    j: usize,
    x: &Integer,
    len: usize,
) {
    if k > j {
        let (lo, hi) = xs.split_at_mut(k * width);
        for (a, b) in hi[..len].iter_mut().zip(&lo[j * width..j * width + len]) {
            a.sub_mul_assign(x, b);
        }
    } else {
        let (lo, hi) = xs.split_at_mut(j * width);
        for (a, b) in lo[k * width..k * width + len].iter_mut().zip(&hi[..len]) {
            a.sub_mul_assign(x, b);
        }
    }
}

// Moves row `i` of a row-major matrix of width `width` to position `j`, shifting the rows in
// between.
pub(crate) fn move_row<T>(xs: &mut [T], width: usize, i: usize, j: usize) {
    if i > j {
        xs[j * width..(i + 1) * width].rotate_right(width);
    } else if i < j {
        xs[i * width..(j + 1) * width].rotate_left(width);
    }
}

// After row `kappa2` of the L^2 algorithm has been moved to position `kappa < kappa2`, updates
// `alpha`, which records for each row the lowest index whose Gram–Schmidt data may have changed,
// and `app_sp`, the d x d row-major matrix of approximate scalar products of the rows, of which the
// lower triangle up to row `kappamax` is used. `tmp` is scratch space of length d.
pub(crate) fn update_after_insertion<T: Clone>(
    alpha: &mut [usize],
    app_sp: &mut [T],
    tmp: &mut [T],
    kappa: usize,
    kappa2: usize,
    kappamax: usize,
) {
    let d = alpha.len();
    let kappamax = kappamax.min(d - 1);
    for a in &mut alpha[kappa..kappa2] {
        if kappa <= *a {
            *a = kappa;
        }
    }
    for i in (kappa + 1..=kappa2).rev() {
        alpha[i] = alpha[i - 1];
    }
    for a in &mut alpha[kappa2 + 1..=kappamax] {
        if kappa < *a {
            *a = kappa;
        }
    }
    alpha[kappa] = kappa;
    tmp[..=kappa2].clone_from_slice(&app_sp[kappa2 * d..=kappa2 * d + kappa2]);
    for i in kappa2 + 1..=kappamax {
        tmp[i] = app_sp[i * d + kappa2].clone();
    }
    for i in (kappa + 1..=kappa2).rev() {
        for j in 0..kappa {
            app_sp[i * d + j] = app_sp[(i - 1) * d + j].clone();
        }
        app_sp[i * d + kappa] = tmp[i - 1].clone();
        for j in kappa + 1..=i {
            app_sp[i * d + j] = app_sp[(i - 1) * d + j - 1].clone();
        }
        for j in kappa2 + 1..=kappamax {
            app_sp[j * d + i] = app_sp[j * d + i - 1].clone();
        }
    }
    app_sp[kappa * d..kappa * d + kappa].clone_from_slice(&tmp[..kappa]);
    app_sp[kappa * d + kappa] = tmp[kappa2].clone();
    for i in kappa2 + 1..=kappamax {
        app_sp[i * d + kappa] = tmp[i].clone();
    }
}

struct L2<'a> {
    b: &'a mut IntegerMatrix,
    // The rows of `b` in packed form, if they are small enough; `b` is then only updated at the
    // end.
    packed: Option<PackedRows>,
    u: Option<&'a mut IntegerMatrix>,
    d: usize,
    // Approximations of the rows, scaled by 2^-expo[i].
    app_b: Vec<Vec<f64>>,
    expo: Vec<i64>,
    mu: Vec<Vec<f64>>,
    r: Vec<Vec<f64>>,
    // Approximations of the scalar products of the rows, NaN when not yet computed.
    app_sp: Vec<f64>,
    s: Vec<f64>,
    eta: f64,
    heuristic: bool,
}

impl L2<'_> {
    #[inline]
    fn sp(&self, i: usize, j: usize) -> f64 {
        self.app_sp[i * self.d + j]
    }

    #[inline]
    fn set_sp(&mut self, i: usize, j: usize, x: f64) {
        self.app_sp[i * self.d + j] = x;
    }

    // FLINT's `fmpz_lll_heuristic_dot`: the scalar product of rows k and j from their
    // approximations, recomputed exactly when it is small enough to indicate cancellation.
    fn heuristic_dot(&self, k: usize, j: usize, len: usize) -> f64 {
        let (v1, v2) = (&self.app_b[k][..len], &self.app_b[j][..len]);
        let mut sum = dot(v1, v2);
        let tmp = norm(v1) * norm(v2) * mul_2exp(1.0, -70);
        if sum * sum <= tmp {
            // With packed rows, this is FLINT's `fmpz_lll_packed_heuristic_dot`.
            let sp = if let Some(p) = self.packed.as_ref() {
                p.dot(k, j, len)
            } else {
                let n = self.b.width;
                let mut sp = Integer::ZERO;
                for (x, y) in self.b.elements[k * n..k * n + len]
                    .iter()
                    .zip(&self.b.elements[j * n..j * n + len])
                {
                    sp.add_mul_assign(x, y);
                }
                sp
            };
            let (m, e) = get_d_2exp(&sp);
            sum = mul_2exp(m, e - self.expo[k] - self.expo[j]);
        }
        sum
    }

    fn compute(&mut self, i: usize, j: usize, len: usize) {
        let x = if self.heuristic {
            self.heuristic_dot(i, j, len)
        } else if i != j {
            dot(&self.app_b[i][..len], &self.app_b[j][..len])
        } else {
            norm(&self.app_b[i][..len])
        };
        self.set_sp(i, j, x);
    }

    // Subtracts x times row j from row `kappa`, in B (first `len` columns) and in U.
    fn sub_rows(&mut self, kappa: usize, j: usize, x: &Integer, len: usize) {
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
            row_sub_mul(&mut self.b.elements, n, kappa, j, x, len);
        }
        if let Some(u) = self.u.as_mut() {
            let w = u.width;
            row_sub_mul(&mut u.elements, w, kappa, j, x, w);
        }
    }

    // Subtracts xx 2^e times row j from row `kappa`, in B (first `len` columns) and in U.
    fn sub_rows_shl(&mut self, kappa: usize, j: usize, xx: i64, e: u64, len: usize) {
        if let Some(p) = self.packed.as_mut() {
            p.row_sub_mul_i64_shl(kappa, j, xx, e);
            if let Some(u) = self.u.as_mut() {
                let w = u.width;
                row_sub_mul(&mut u.elements, w, kappa, j, &(Integer::from(xx) << e), w);
            }
        } else {
            self.sub_rows(kappa, j, &(Integer::from(xx) << e), len);
        }
    }

    // Recomputes the approximation of row `i`, whose first `len` elements may be nonzero, and its
    // exponent.
    fn set_app_row(&mut self, i: usize, len: usize) {
        self.expo[i] = if let Some(p) = self.packed.as_mut() {
            p.get_d_vec_2exp(&mut self.app_b[i], i)
        } else {
            let w = self.b.width;
            get_d_vec_2exp(
                &mut self.app_b[i][..len],
                &self.b.elements[i * w..i * w + len],
            )
        };
    }

    // FLINT's `fmpz_lll_check_babai` (or `fmpz_lll_check_babai_heuristic_d`): size-reduces row
    // `kappa` and computes its Gram–Schmidt data. Returns false if the size reduction does not
    // converge.
    //
    // With `cur_kappa`, this is FLINT's `fmpz_lll_advance_check_babai` (or
    // `fmpz_lll_advance_check_babai_heuristic_d`): row `kappa`, which lies beyond `cur_kappa`, is
    // size-reduced against the rows before `cur_kappa` only, and its squared Gram–Schmidt length
    // is not computed.
    #[allow(clippy::too_many_lines)]
    fn check_babai(
        &mut self,
        cur_kappa: Option<usize>,
        kappa: usize,
        a: usize,
        zeros: isize,
        kappamax: usize,
        n: usize,
    ) -> bool {
        let advance = cur_kappa.is_some();
        let limit = cur_kappa.unwrap_or(kappa);
        let z1 = usize::exact_from(zeros + 1);
        let mut aa = a.max(z1);
        let halfplus = (self.eta + 0.5) / 2.0;
        let onedothalfplus = 1.0 + halfplus;
        let mut loops = 0u64;
        let mut max_expo = i64::MAX;
        loop {
            let mut test = false;
            for j in aa..limit {
                if self.sp(kappa, j).is_nan() {
                    self.compute(kappa, j, n);
                }
                self.r[kappa][j] = match j.cmp(&(z1 + 1)) {
                    Greater => {
                        let mut tmp = self.mu[j][z1] * self.r[kappa][z1];
                        let mut rtmp = self.sp(kappa, j) - tmp;
                        for k in z1 + 1..j - 1 {
                            tmp = self.mu[j][k] * self.r[kappa][k];
                            rtmp -= tmp;
                        }
                        tmp = self.mu[j][j - 1] * self.r[kappa][j - 1];
                        rtmp - tmp
                    }
                    Equal => {
                        let tmp = self.mu[j][z1] * self.r[kappa][z1];
                        self.sp(kappa, j) - tmp
                    }
                    Less => self.sp(kappa, j),
                };
                self.mu[kappa][j] = self.r[kappa][j] / self.r[j][j];
            }
            if loops >= 20 {
                let mut new_max_expo = i64::MIN;
                for j in 0..kappa {
                    let e = i64::from(libm::frexp(self.mu[kappa][j]).1);
                    new_max_expo = new_max_expo.max(self.expo[kappa] - self.expo[j] + e);
                }
                if new_max_expo > max_expo.saturating_sub(SIZE_RED_FAILURE_THRESH) {
                    return false;
                }
                max_expo = new_max_expo;
            }
            for j in (z1..limit).rev() {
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
                if tmp <= onedothalfplus {
                    // X = 1 or -1
                    let x = if self.mu[kappa][j] >= 0.0 {
                        for k in z1..j {
                            let t = mul_2exp(self.mu[j][k], exponent);
                            self.mu[kappa][k] -= t;
                        }
                        Integer::ONE
                    } else {
                        for k in z1..j {
                            let t = mul_2exp(self.mu[j][k], exponent);
                            self.mu[kappa][k] += t;
                        }
                        Integer::NEGATIVE_ONE
                    };
                    self.sub_rows(kappa, j, &x, n);
                } else {
                    let mut tmp = mul_2exp(self.mu[kappa][j], -exponent);
                    if libm::fabs(tmp) < MAX_LONG {
                        tmp = if tmp < 0.0 {
                            libm::ceil(tmp - 0.5)
                        } else {
                            libm::floor(tmp + 0.5)
                        };
                        for k in z1..j {
                            let mut rtmp = tmp * self.mu[j][k];
                            rtmp = mul_2exp(rtmp, exponent);
                            self.mu[kappa][k] -= rtmp;
                        }
                        #[allow(clippy::cast_possible_truncation)]
                        let xx = tmp as i64;
                        self.sub_rows(kappa, j, &Integer::from(xx), n);
                    } else {
                        let (m, e) = libm::frexp(self.mu[kappa][j]);
                        #[allow(clippy::cast_possible_truncation)]
                        let xx = (m * MAX_LONG) as i64;
                        let mut exponent =
                            i64::from(e) + self.expo[kappa] - self.expo[j] - CPU_SIZE_1;
                        #[allow(clippy::cast_precision_loss)]
                        let mut xf = xx as f64;
                        if exponent <= 0 {
                            // FLINT shifts the multiplier itself in this case, which is extremely
                            // rare.
                            xf = mul_2exp(xf, -exponent);
                            let x = Integer::from(xx) << u64::exact_from(-exponent);
                            exponent = 0;
                            self.sub_rows(kappa, j, &x, n);
                        } else {
                            self.sub_rows_shl(kappa, j, xx, u64::exact_from(exponent), n);
                        }
                        for k in z1..j {
                            let mut rtmp = xf * self.mu[j][k];
                            rtmp = mul_2exp(rtmp, exponent + self.expo[j] - self.expo[kappa]);
                            self.mu[kappa][k] -= rtmp;
                        }
                    }
                }
            }
            if test {
                self.set_app_row(kappa, n);
                aa = z1;
                for i in z1..=limit {
                    self.set_sp(kappa, i, f64::NAN);
                }
                for i in limit + 1..=kappamax {
                    self.set_sp(i, kappa, f64::NAN);
                }
            } else if advance {
                for i in z1..=limit {
                    self.set_sp(kappa, i, f64::NAN);
                }
            }
            loops += 1;
            if !test {
                break;
            }
        }
        if !advance {
            if self.sp(kappa, kappa).is_nan() {
                self.compute(kappa, kappa, n);
            }
            self.s[z1] = self.sp(kappa, kappa);
            for k in z1..kappa.saturating_sub(1) {
                let tmp = self.mu[kappa][k] * self.r[kappa][k];
                self.s[k + 1] = self.s[k] - tmp;
            }
        }
        true
    }

    // `check_babai` with heuristic scalar products, whatever `self.heuristic` is.
    fn check_babai_heuristic(
        &mut self,
        cur_kappa: Option<usize>,
        kappa: usize,
        a: usize,
        zeros: isize,
        kappamax: usize,
        n: usize,
    ) -> bool {
        let heuristic = self.heuristic;
        self.heuristic = true;
        let ok = self.check_babai(cur_kappa, kappa, a, zeros, kappamax, n);
        self.heuristic = heuristic;
        ok
    }
}

crate_test_enum! {
// The variants of the double-precision L^2 algorithm that FLINT uses.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
L2Strategy {
    // FLINT's `fmpz_lll_d`.
    Plain,
    // FLINT's `fmpz_lll_d_heuristic`: scalar products are recomputed exactly when cancellation is
    // detected.
    Heuristic,
    // FLINT's `fmpz_lll_d_with_removal_knapsack` with a null `gs_B`: the rows beyond the current
    // one are occasionally size-reduced in advance, which speeds up the reduction of knapsack-type
    // lattices.
    Knapsack,
}}

// Runs the L^2 algorithm with double-precision Gram–Schmidt data on the rows of `b`, applying the
// same row operations to `u`. Returns false if it fails for lack of precision or runs out of
// iterations; either way, `b` (and `u`) have been changed by unimodular row operations only.
//
// This is equivalent to `_fmpz_lll_d` from `fmpz_lll/lll_d.c`, FLINT 3.7.0-dev, for a basis with an
// approximate Gram matrix and no removals, as called by the functions named in `L2Strategy`.
crate_test_fn! {
#[inline]
lll_l2_d(
    b: &mut IntegerMatrix,
    u: Option<&mut IntegerMatrix>,
    params: LllParams,
    strategy: L2Strategy,
) -> bool {
    lll_l2_d_with_packing(b, u, params, strategy, true)
}}

crate_test_fn! {
// `lll_l2_d`, with the rows packed, as in FLINT, if `allow_packing` is true and the elements are
// small enough. The result does not depend on whether the rows are packed.
#[allow(clippy::too_many_lines)]
lll_l2_d_with_packing(
    b: &mut IntegerMatrix,
    u: Option<&mut IntegerMatrix>,
    params: LllParams,
    strategy: L2Strategy,
    allow_packing: bool,
) -> bool {
    lll_l2_d_core(b, u, params, strategy, allow_packing, None).is_some()
}}

crate_test_fn! {
// `lll_l2_d` with removal: rows whose squared Gram–Schmidt lengths are estimated to exceed
// `bound` are removed from the end. Returns `None` if the reduction fails, and otherwise the number
// of rows that are kept.
//
// This is equivalent to `_fmpz_lll_d` from `fmpz_lll/lll_d.c`, FLINT 3.7.0-dev, for a basis with an
// approximate Gram matrix and removals, as called by `fmpz_lll_d_with_removal` (`Plain`),
// `fmpz_lll_d_heuristic_with_removal` (`Heuristic`), and `fmpz_lll_d_with_removal_knapsack`
// (`Knapsack`).
#[inline]
lll_l2_d_with_removal(
    b: &mut IntegerMatrix,
    u: Option<&mut IntegerMatrix>,
    params: LllParams,
    strategy: L2Strategy,
    bound: &Natural,
) -> Option<usize> {
    lll_l2_d_core(b, u, params, strategy, true, Some(bound))
}}

// The L^2 algorithm with double-precision Gram–Schmidt data, with removal if `gs_b` is given.
// Returns `None` if it fails, and otherwise the number of rows kept: all of them, without removal.
#[allow(clippy::too_many_lines)]
fn lll_l2_d_core(
    b: &mut IntegerMatrix,
    u: Option<&mut IntegerMatrix>,
    params: LllParams,
    strategy: L2Strategy,
    allow_packing: bool,
    gs_b: Option<&Natural>,
) -> Option<usize> {
    let knapsack = strategy == L2Strategy::Knapsack;
    let d = b.height;
    let n = b.width;
    if d == 0 {
        return Some(0);
    }
    let delta = params.delta();
    let ctt = (delta + 1.0) / 2.0;
    let shift = shift(b);
    let nff_cutoff = if knapsack { 150 } else { 50 };
    // Pack the rows if their elements are small.
    let packed = if allow_packing {
        let m = packed_limbs(b);
        (m <= PACKED_MAX_LIMBS && d * n * m <= PACKED_MAX_SIZE)
            .then(|| PackedRows::from_matrix(b, m))
    } else {
        None
    };
    let mut l2 = L2 {
        packed,
        app_b: vec![vec![0.0; n]; d],
        expo: vec![0; d],
        mu: vec![vec![0.0; d]; d],
        r: vec![vec![0.0; d]; d],
        app_sp: vec![f64::NAN; d * d],
        s: vec![0.0; d],
        eta: params.eta(),
        heuristic: strategy == L2Strategy::Heuristic,
        b,
        u,
        d,
    };
    let mut max_exp = 0i64;
    for i in 0..d {
        l2.set_app_row(i, n);
        max_exp = max_exp.max(l2.expo[i]);
    }
    #[allow(
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss
    )]
    let max_iter = {
        let df = d as f64;
        ((df - 1.0)
            + (df - 1.0) * df * (2.0 * max_exp as f64 + libm::log2(df))
                / libm::log2(8.0 / (delta + 7.0))) as u64
    };
    let mut alpha = vec![0usize; d];
    let mut app_sp_tmp = vec![0.0; d];
    let mut i = 0;
    loop {
        let x = norm(&l2.app_b[i]);
        l2.set_sp(i, i, x);
        if x > 0.0 {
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
        l2.r[i][i] = l2.sp(i, i);
    }
    let mut num_failed_fast = 0;
    let mut heuristic_fail = false;
    // Whether the loop stopped because of a failure noticed at the start of an iteration; as in
    // FLINT, a failure of the last advance size reduction is not noticed.
    let mut failed = false;
    let mut newvec = 0u64;
    let mut newvec_max = 1u64;
    let mut iter = 0u64;
    // The number of rows not yet removed: FLINT's d, which a removal decreases.
    let mut d_active = d;
    while kappa < d_active {
        if iter >= max_iter {
            break;
        }
        iter += 1;
        let mut new_kappa = false;
        if kappa > kappamax {
            // The first time a new kappa is reached; the knapsack strategy size-reduces in advance
            // at exponentially growing intervals.
            kappamax = kappa;
            newvec += 1;
            if newvec > newvec_max {
                newvec_max <<= 1;
                newvec = 0;
                new_kappa = true;
            }
        }
        let len = (kappamax + 1 + shift).min(n);
        let babai_ok = num_failed_fast < nff_cutoff && {
            if let Some(p) = l2.packed.as_mut() {
                p.maybe_shrink();
            }
            l2.check_babai(None, kappa, alpha[kappa], zeros, kappamax, len)
        };
        if !babai_ok {
            num_failed_fast += 1;
            heuristic_fail =
                !l2.check_babai_heuristic(None, kappa, alpha[kappa], zeros, kappamax, len);
        }
        // As in FLINT, a failure of the advance size reduction below is only noticed here, in the
        // next iteration, unless another failure of the size reduction of kappa overwrites it.
        if heuristic_fail {
            failed = true;
            break;
        }
        if new_kappa && knapsack {
            for kappa2 in (kappa + 1..d_active).rev() {
                if !l2.check_babai(Some(kappa), kappa2, alpha[kappa2], zeros, kappa + 1, n) {
                    heuristic_fail = !l2.check_babai_heuristic(
                        Some(kappa),
                        kappa2,
                        alpha[kappa2],
                        zeros,
                        kappa + 1,
                        n,
                    );
                }
            }
        }
        // Lovász's condition, relaxed to (delta + 1) / 2.
        let tmp = mul_2exp(
            l2.r[kappa - 1][kappa - 1] * ctt,
            (l2.expo[kappa - 1] - l2.expo[kappa]) << 1,
        );
        if tmp <= l2.s[kappa - 1] {
            alpha[kappa] = kappa;
            let tmp = l2.mu[kappa][kappa - 1] * l2.r[kappa][kappa - 1];
            l2.r[kappa][kappa] = l2.s[kappa - 1] - tmp;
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
            let tmp = 2.0 * l2.mu[kappa][kappa - 1] * l2.r[kappa][kappa - 1];
            if truncation_2exp_exceeds(l2.s[kappa - 1] - tmp, l2.expo[kappa] << 1, bound) {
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
                tmp = mul_2exp(
                    l2.r[kappa - 1][kappa - 1] * ctt,
                    (l2.expo[kappa - 1] - l2.expo[kappa2]) << 1,
                );
            }
            if !(isize::exact_from(kappa) >= z2 && l2.s[kappa - 1] <= tmp) {
                break;
            }
        }
        // Update mu and r.
        l2.mu[kappa..=kappa2].rotate_right(1);
        l2.r[kappa..=kappa2].rotate_right(1);
        l2.r[kappa][kappa] = l2.s[kappa];
        // Update B, U, appB, and expo.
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
        l2.expo[kappa..=kappa2].rotate_right(1);
        update_after_insertion(
            &mut alpha,
            &mut l2.app_sp,
            &mut app_sp_tmp,
            kappa,
            kappa2,
            kappamax,
        );
        if l2.r[kappa][kappa] <= 0.0 {
            zeros += 1;
            kappa += 1;
            let x = norm(&l2.app_b[kappa]);
            l2.set_sp(kappa, kappa, x);
            l2.r[kappa][kappa] = x;
        }
        kappa += 1;
    }
    if let Some(p) = l2.packed.as_ref() {
        p.to_matrix(l2.b);
    }
    if failed || kappa < d_active {
        return None;
    }
    let mut newd = d_active;
    if let Some(bound) = gs_b {
        // Rows are removed from the end while half their squared Gram–Schmidt lengths exceed the
        // bound.
        while newd != 0
            && truncation_2exp_exceeds(
                l2.r[newd - 1][newd - 1],
                (l2.expo[newd - 1] << 1) - 1,
                bound,
            )
        {
            newd -= 1;
        }
    }
    Some(newd)
}
