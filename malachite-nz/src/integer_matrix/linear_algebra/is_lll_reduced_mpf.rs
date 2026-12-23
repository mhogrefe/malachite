// Copyright © 2026 Mikhail Hogrefe
//
// Uses code adopted from the FLINT Library.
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

use crate::integer::Integer;
use crate::integer_matrix::IntegerMatrix;
use crate::integer_matrix::linear_algebra::lll_float::LllFloat;
use crate::integer_matrix::linear_algebra::lll_reduce::{LllInput, leading_zero_rows};
use crate::natural::Natural;
use alloc::vec;
use alloc::vec::Vec;
use core::cmp::Ordering::*;
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::linear_algebra::lll::LllParams;
use malachite_base::rounding_modes::RoundingMode::{self, *};

// The smallest precision used. FLINT requires at least 53 bits, so that `delta` and `eta` are
// exact, and uses at least 64.
const MIN_PREC: u64 = 64;

// max(|x|, |y|).
fn max_abs(x: &LllFloat, y: &LllFloat) -> LllFloat {
    if x.cmp_abs(y) == Less {
        y.abs()
    } else {
        x.abs()
    }
}

// max(x, y).
fn max(x: LllFloat, y: LllFloat) -> LllFloat {
    if x.cmp_value(&y) == Less { y } else { x }
}

// The product of the `ar` by `br` matrix `a` and the `br` by `bc` matrix `b`, row-major, with each
// element a dot product rounded in the direction `rm`.
fn mat_mul(
    a: &[LllFloat],
    b: &[LllFloat],
    ar: usize,
    br: usize,
    bc: usize,
    prec: u64,
    rm: RoundingMode,
) -> Vec<LllFloat> {
    let b_t = transpose(b, br, bc);
    let mut c = Vec::with_capacity(ar * bc);
    for a_row in a.chunks_exact(br).take(ar) {
        for b_col in b_t.chunks_exact(br) {
            c.push(LllFloat::dot_rm(None, false, a_row, b_col, prec, rm));
        }
    }
    c
}

fn transpose(a: &[LllFloat], rows: usize, cols: usize) -> Vec<LllFloat> {
    let mut t = vec![LllFloat::ZERO; rows * cols];
    for i in 0..rows {
        for j in 0..cols {
            t[j * rows + i] = a[i * cols + j].clone();
        }
    }
    t
}

// An upper bound of norm^2 / (1 - norm), for 0 <= norm < 1.
fn neumann_tail(norm: &LllFloat, prec: u64) -> LllFloat {
    norm.mul_rm(norm, prec, Ceiling).div_rm(
        &LllFloat::from_f64(1.0).sub_rm(norm, prec, Floor),
        prec,
        Ceiling,
    )
}

// The largest row sum of |x| over the `n` by `n` matrix x, rounded up.
fn row_sum_norm(x: &[LllFloat], n: usize, prec: u64) -> LllFloat {
    let mut norm = LllFloat::ZERO;
    for row in x.chunks_exact(n) {
        let mut s = LllFloat::ZERO;
        for y in row {
            s = s.add_rm(&y.abs(), prec, Ceiling);
        }
        norm = max(norm, s);
    }
    norm
}

// Given lower and upper bounds `wd` and `wu` of a `rows` by `cols` matrix W, returns an upper bound
// of |W^T W - I|, entrywise, computed in midpoint-radius form.
fn gram_minus_identity_bound(
    wd: &[LllFloat],
    wu: &[LllFloat],
    rows: usize,
    cols: usize,
    prec: u64,
) -> Vec<LllFloat> {
    let one = LllFloat::from_f64(1.0);
    let two = LllFloat::from_f64(2.0);
    // The midpoint and radius of W.
    let (mid, rad): (Vec<LllFloat>, Vec<LllFloat>) = wd
        .iter()
        .zip(wu)
        .map(|(lo, hi)| {
            let mid = hi.add_rm(lo, prec, Ceiling).div_rm(&two, prec, Ceiling);
            let rad = mid.sub_rm(lo, prec, Ceiling);
            (mid, rad)
        })
        .unzip();
    let mid_t = transpose(&mid, rows, cols);
    let rad_t = transpose(&rad, rows, cols);
    let mut lo = mat_mul(&mid_t, &mid, cols, rows, cols, prec, Floor);
    let mut hi = mat_mul(&mid_t, &mid, cols, rows, cols, prec, Ceiling);
    for i in 0..cols {
        let k = i * cols + i;
        lo[k] = lo[k].sub_rm(&one, prec, Floor);
        hi[k] = hi[k].sub_rm(&one, prec, Ceiling);
    }
    let abs_mid_t: Vec<LllFloat> = mid_t.iter().map(LllFloat::abs).collect();
    let abs_mid_plus_rad: Vec<LllFloat> = mid
        .iter()
        .zip(&rad)
        .map(|(x, r)| x.abs().add_rm(r, prec, Ceiling))
        .collect();
    let mut bound = mat_mul(&rad_t, &abs_mid_plus_rad, cols, rows, cols, prec, Ceiling);
    let cross = mat_mul(&abs_mid_t, &rad, cols, rows, cols, prec, Ceiling);
    for (k, b) in bound.iter_mut().enumerate() {
        *b = b
            .add_rm(&max_abs(&lo[k], &hi[k]), prec, Ceiling)
            .add_rm(&cross[k], prec, Ceiling);
    }
    bound
}

// The Cholesky factor R, with R^T R = G, of the `n` by `n` Gram matrix `g`, whose elements are
// rounded to `prec` bits, computed rounding to nearest, or `None` if a diagonal element of R would
// not be positive.
//
// This is the factorization in the branch of `fmpz_lll_is_reduced_mpfr` from
// `fmpz_lll/is_reduced_mpfr.c`, FLINT 3.7.0-dev, for a Gram matrix, except that each update `x -
// yz` is rounded once.
fn cholesky_r(g: &[Integer], n: usize, prec: u64) -> Option<Vec<LllFloat>> {
    let mut r = vec![LllFloat::ZERO; n * n];
    for j in 0..n {
        r[j * n + j] = LllFloat::from_integer(&g[j * n + j], prec);
        for i in 0..j {
            let mut x = LllFloat::from_integer(&g[j * n + i], prec);
            for k in 0..i {
                x = x.sub_mul(&r[k * n + i], &r[k * n + j], prec);
            }
            if r[i * n + i].sign() != Equal {
                x = x.div(&r[i * n + i], prec);
                r[j * n + j] = r[j * n + j].sub_mul(&x, &x, prec);
            }
            r[i * n + j] = x;
        }
        if r[j * n + j].sign() != Greater {
            return None;
        }
        r[j * n + j] = r[j * n + j].sqrt_rm(prec, Nearest);
    }
    Some(r)
}

// Given the exact `n` by `n` Gram matrix `a` and V, returns an upper bound of |V^T A V - I|,
// entrywise. V^T A is enclosed in an interval, which is multiplied by V in midpoint-radius form.
fn quadratic_form_minus_identity_bound(
    a: &[LllFloat],
    v: &[LllFloat],
    n: usize,
    prec: u64,
) -> Vec<LllFloat> {
    let one = LllFloat::from_f64(1.0);
    let two = LllFloat::from_f64(2.0);
    let vt = transpose(v, n, n);
    let xd = mat_mul(&vt, a, n, n, n, prec, Floor);
    let xu = mat_mul(&vt, a, n, n, n, prec, Ceiling);
    let (mid, rad): (Vec<LllFloat>, Vec<LllFloat>) = xd
        .iter()
        .zip(&xu)
        .map(|(lo, hi)| {
            let mid = hi.add_rm(lo, prec, Ceiling).div_rm(&two, prec, Ceiling);
            let rad = mid.sub_rm(lo, prec, Ceiling);
            (mid, rad)
        })
        .unzip();
    let mut lo = mat_mul(&mid, v, n, n, n, prec, Floor);
    let mut hi = mat_mul(&mid, v, n, n, n, prec, Ceiling);
    for i in 0..n {
        let k = i * n + i;
        lo[k] = lo[k].sub_rm(&one, prec, Floor);
        hi[k] = hi[k].sub_rm(&one, prec, Ceiling);
    }
    let abs_v: Vec<LllFloat> = v.iter().map(LllFloat::abs).collect();
    let spread = mat_mul(&rad, &abs_v, n, n, n, prec, Ceiling);
    lo.iter()
        .zip(&hi)
        .zip(&spread)
        .map(|((l, h), x)| max_abs(l, h).add_rm(x, prec, Ceiling))
        .collect()
}

// Tries to certify that the `n` linearly independent rows of width `m` in `rows`, with n >= 2, form
// a (delta, eta)-reduced basis, using floating-point arithmetic with `prec` bits of precision and
// rigorous error bounds. Returns `true` only if they do; `false` means that the test is
// inconclusive.
//
// This is equivalent to `fmpz_lll_is_reduced_mpfr` from `fmpz_lll/is_reduced_mpfr.c`, FLINT
// 3.7.0-dev, for a basis given by its rows, with these differences:
// - The basis is not rounded to the working precision where it enters the bound on Q = AV, which is
//   computed with directed rounding from the exact elements; FLINT instead certifies the basis
//   rounded to `prec` bits. Elsewhere, as in the Gram–Schmidt process, elements are rounded.
// - The dot products are computed as `nfloat` computes them at every precision, while FLINT uses
//   `nfloat` only up to 66 limbs.
// - A zero diagonal element of R, or a negative argument of a square root, fails the test, where
//   FLINT's operations report an error, which also fails it.
// - The bound norm^2 / (1 - norm) divides by 1 - norm rounded down rather than up.
// - The lower bound of |mu| used in Lovász's condition is clamped at 0 before it is squared.
// These are the same as the differences of `certify_lll_reduced` from `fmpz_lll_is_reduced_d`.
#[inline]
pub(crate) fn certify_lll_reduced_mpf(
    rows: &[Integer],
    n: usize,
    m: usize,
    params: LllParams,
    prec: u64,
) -> bool {
    certify_core(LllInput::Basis(rows, m), n, params, prec, None).is_some()
}

// `certify_lll_reduced_mpf`, for the basis whose Gram matrix is `g`, `n` by `n`.
//
// This is equivalent to `fmpz_lll_is_reduced_mpfr` from `fmpz_lll/is_reduced_mpfr.c`, FLINT
// 3.7.0-dev, for a Gram matrix, with the differences of `certify_lll_reduced_mpf`, and this one:
// the bound on |V^T G V - I| is computed in midpoint-radius form, from the exact Gram matrix,
// rather than from products of the bounds of V^T G and V, which do not enclose the product when V
// has elements of both signs.
#[inline]
pub(crate) fn certify_lll_reduced_gram_mpf(
    g: &[Integer],
    n: usize,
    params: LllParams,
    prec: u64,
) -> bool {
    certify_core(LllInput::Gram(g), n, params, prec, None).is_some()
}

// Tries to certify that the first `newd` of the `n` linearly independent rows of width `m` in
// `rows`, with n >= 2, form a (delta, eta)-reduced basis, and that every later row has a squared
// Gram–Schmidt length greater than `bound`, as `certify_lll_reduced_with_removal` does, using
// floating-point arithmetic with `prec` bits of precision. Returns the smallest number of rows that
// can be kept if it succeeds; `None` means that the test is inconclusive.
//
// This is equivalent to `fmpz_lll_is_reduced_mpfr_with_removal` from
// `fmpz_lll/is_reduced_mpfr_with_removal.c`, FLINT 3.7.0-dev, for a basis given by its rows, with
// the differences of `certify_lll_reduced_mpf` and those of `certify_lll_reduced_with_removal`.
#[inline]
pub(crate) fn certify_lll_reduced_mpf_with_removal(
    rows: &[Integer],
    n: usize,
    m: usize,
    params: LllParams,
    prec: u64,
    bound: &Natural,
    newd: usize,
) -> Option<usize> {
    certify_core(LllInput::Basis(rows, m), n, params, prec, Some((bound, newd)))
}

// `certify_lll_reduced_mpf_with_removal`, for the basis whose Gram matrix is `g`, `n` by `n`.
//
// This is equivalent to `fmpz_lll_is_reduced_mpfr_with_removal` from
// `fmpz_lll/is_reduced_mpfr_with_removal.c`, FLINT 3.7.0-dev, for a Gram matrix, with the
// differences of `certify_lll_reduced_mpf_with_removal` and `certify_lll_reduced_gram_mpf`.
#[inline]
pub(crate) fn certify_lll_reduced_gram_mpf_with_removal(
    g: &[Integer],
    n: usize,
    params: LllParams,
    prec: u64,
    bound: &Natural,
    newd: usize,
) -> Option<usize> {
    certify_core(LllInput::Gram(g), n, params, prec, Some((bound, newd)))
}

// `certify_lll_reduced_mpf`, with removal if `removal`, a bound and a number of rows to keep, is
// given. Returns the number of rows that can be kept, or `None` if the test is inconclusive.
#[allow(clippy::too_many_lines)]
fn certify_core(
    input: LllInput<'_>,
    n: usize,
    params: LllParams,
    prec: u64,
    removal: Option<(&Natural, usize)>,
) -> Option<usize> {
    let kept = removal.map_or(n, |(_, newd)| newd);
    let prec = prec.max(MIN_PREC);
    let one = LllFloat::from_f64(1.0);
    let two = LllFloat::from_f64(2.0);
    // A, exactly: the m by n transpose of the basis, or the n by n Gram matrix. And the R factor:
    // of a QR factorization of A, or of a Cholesky factorization of A.
    let (m, a, r) = match input {
        LllInput::Basis(rows, m) => {
        // A, the m by n transpose of the basis, exactly.
        let mut a = vec![LllFloat::ZERO; m * n];
        for k in 0..n {
            for j in 0..m {
                a[j * n + k] = LllFloat {
                    mantissa: rows[k * m + j].clone(),
                    exponent: 0,
                };
            }
        }
        // A QR factorization of A by modified Gram–Schmidt, rounding to nearest. The columns of Q
        // are stored as the rows of its transpose.
        let mut q_t: Vec<LllFloat> = rows
            .iter()
            .map(|x| LllFloat::from_integer(x, prec))
            .collect();
        let mut r = vec![LllFloat::ZERO; n * n];
        for k in 0..n {
            let (q_lo, q_hi) = q_t.split_at_mut(k * m);
            let q_k = &mut q_hi[..m];
            for (i, q_i) in q_lo.chunks_exact(m).enumerate() {
                let s = LllFloat::dot(None, false, q_i, q_k, prec);
                for (x, y) in q_k.iter_mut().zip(q_i) {
                    *x = x.sub_mul(&s, y, prec);
                }
                r[i * n + k] = s;
            }
            let s = LllFloat::dot(None, false, q_k, q_k, prec).sqrt_rm(prec, Nearest);
            if s.sign() == Equal {
                return None;
            }
            let inv = one.div(&s, prec);
            for x in q_k.iter_mut() {
                *x = x.mul(&inv, prec);
            }
            r[k * n + k] = s;
        }
        drop(q_t);
            (m, a, r)
        }
        LllInput::Gram(g) => {
            let a: Vec<LllFloat> = g
                .iter()
                .map(|x| LllFloat {
                    mantissa: x.clone(),
                    exponent: 0,
                })
                .collect();
            (n, a, cholesky_r(g, n, prec)?)
        }
    };
    // V, an approximate inverse of R, computed as its transpose.
    let mut v_t = vec![LllFloat::ZERO; n * n];
    for j in (0..n).rev() {
        let vjj = one.div(&r[j * n + j], prec);
        let neg_vjj = vjj.neg();
        let r_j = &r[j * n + j + 1..(j + 1) * n];
        for i in j + 1..n {
            let x = LllFloat::dot(None, false, &v_t[i * n + j + 1..(i + 1) * n], r_j, prec);
            v_t[i * n + j] = x.mul(&neg_vjj, prec);
        }
        v_t[j * n + j] = vjj;
    }
    let v = transpose(&v_t, n, n);
    drop(v_t);
    // Bounds on RV, its distance to the identity, and |(RV)^-1|.
    let wd = mat_mul(&r, &v, n, n, n, prec, Floor);
    let wu = mat_mul(&r, &v, n, n, n, prec, Ceiling);
    let mut norm = LllFloat::ZERO;
    for i in 0..n {
        let mut s = LllFloat::ZERO;
        for j in 0..n {
            let k = i * n + j;
            let x = if i == j {
                max_abs(
                    &wd[k].sub_rm(&one, prec, Floor),
                    &wu[k].sub_rm(&one, prec, Ceiling),
                )
            } else {
                max_abs(&wd[k], &wu[k])
            };
            s = s.add_rm(&x, prec, Ceiling);
        }
        norm = max(norm, s);
    }
    if norm.cmp_value(&one) != Less {
        return None;
    }
    // |(RV)^-1| <= |2I - RV| + norm^2 / (1 - norm) on and above the diagonal. Below it, RV is
    // approximately 0 and its inverse is 0.
    let tail = neumann_tail(&norm, prec);
    let mut bound = vec![LllFloat::ZERO; n * n];
    for i in 0..n {
        for j in 0..n {
            let k = i * n + j;
            bound[k] = match i.cmp(&j) {
                Equal => max_abs(
                    &wd[k].sub_rm(&two, prec, Floor),
                    &wu[k].sub_rm(&two, prec, Ceiling),
                )
                .add_rm(&tail, prec, Ceiling),
                Less => max_abs(&wd[k], &wu[k]).add_rm(&tail, prec, Ceiling),
                Greater => max_abs(&wd[k], &wu[k]),
            };
        }
    }
    // |(RV)^T (RV) - I|.
    let bound2 = gram_minus_identity_bound(&wd, &wu, n, n, prec);
    let bound3 = match input {
        // |(AV)^T (AV) - I|, from bounds on AV, which approximates the orthogonal factor Q.
        LllInput::Basis(..) => {
            let wd = mat_mul(&a, &v, m, n, n, prec, Floor);
            let wu = mat_mul(&a, &v, m, n, n, prec, Ceiling);
            gram_minus_identity_bound(&wd, &wu, m, n, prec)
        }
        // |V^T A V - I|, the same quantity, since A is the Gram matrix of the basis.
        LllInput::Gram(_) => quadratic_form_minus_identity_bound(&a, &v, n, prec),
    };
    drop(a);
    let bound_t = transpose(&bound, n, n);
    let sum: Vec<LllFloat> = bound2
        .iter()
        .zip(&bound3)
        .map(|(x, y)| x.abs().add_rm(&y.abs(), prec, Ceiling))
        .collect();
    let bound = mat_mul(&sum, &bound, n, n, n, prec, Ceiling);
    let mut bound = mat_mul(&bound_t, &bound, n, n, n, prec, Ceiling);
    let norm = row_sum_norm(&bound, n, prec);
    if norm.cmp_value(&one) != Less {
        return None;
    }
    let tail = neumann_tail(&norm, prec);
    for i in 0..n {
        for j in 0..n {
            let k = i * n + j;
            bound[k] = if j >= i {
                bound[k].add_rm(&tail, prec, Ceiling)
            } else {
                LllFloat::ZERO
            };
        }
    }
    let abs_r: Vec<LllFloat> = r.iter().map(LllFloat::abs).collect();
    // An entrywise bound on the distance between R and the exact R factor of A.
    let bound = mat_mul(&bound, &abs_r, n, n, n, prec, Ceiling);
    let delta = LllFloat::from_f64(params.delta());
    let eta = LllFloat::from_f64(params.eta());
    for i in 0..kept.saturating_sub(1) {
        let ii = i * n + i;
        // Size reduction: |r_ij| <= eta r_ii.
        let ti = r[ii]
            .sub_rm(&bound[ii], prec, Floor)
            .mul_rm(&eta, prec, Floor);
        for j in i + 1..kept {
            let k = i * n + j;
            let tj = r[k].abs().add_rm(&bound[k], prec, Ceiling);
            if tj.cmp_value(&ti) == Greater {
                return None;
            }
        }
        // Lovász's condition: r_{i+1,i+1} >= r_ii sqrt(delta - mu^2), where mu = r_{i,i+1} / r_ii.
        let ti = r[ii].add_rm(&bound[ii], prec, Ceiling);
        let jj = (i + 1) * n + i + 1;
        let tj = r[jj].sub_rm(&bound[jj], prec, Floor);
        let mu = max(
            r[ii + 1].abs().sub_rm(&bound[ii + 1], prec, Floor),
            LllFloat::ZERO,
        )
        .div_rm(&ti, prec, Floor);
        let s = delta.sub_rm(&mu.mul_rm(&mu, prec, Floor), prec, Ceiling);
        if s.sign() == Less {
            return None;
        }
        let s = s.sqrt_rm(prec, Ceiling).mul_rm(&ti, prec, Ceiling);
        if s.cmp_value(&tj) == Greater {
            return None;
        }
    }
    let Some((gs_bound, _)) = removal else {
        return Some(n);
    };
    let gs_bound = LllFloat {
        mantissa: Integer::from(gs_bound),
        exponent: 0,
    };
    // Lower and upper bounds on the squared Gram–Schmidt length of row i.
    let lower = |i: usize| {
        let ii = i * n + i;
        let x = max(r[ii].sub_rm(&bound[ii], prec, Floor), LllFloat::ZERO);
        x.mul_rm(&x, prec, Floor)
    };
    let upper = |i: usize| {
        let ii = i * n + i;
        let x = r[ii].add_rm(&bound[ii], prec, Ceiling);
        x.mul_rm(&x, prec, Ceiling)
    };
    let exceeds = |x: LllFloat| x.cmp_value(&gs_bound) == Greater;
    if !(kept..n).all(|i| exceeds(lower(i))) {
        return None;
    }
    let mut kept = kept;
    while kept != 0 && exceeds(lower(kept - 1)) {
        kept -= 1;
    }
    if kept != 0 && upper(kept - 1).cmp_value(&gs_bound) == Greater {
        return None;
    }
    Some(kept)
}

crate_test_fn! {
// Tries to certify that the rows of `a`, after any leading zero rows, form a (delta, eta)-reduced
// basis, using floating-point arithmetic with `prec` bits of precision and rigorous error bounds.
// Returns `true` only if they do; `false` means that the test is inconclusive.
is_lll_reduced_mpf(a: &IntegerMatrix, params: LllParams, prec: u64) -> bool {
    let m = a.width;
    let zeros = leading_zero_rows(&a.elements, a.height, m);
    let n = a.height - zeros;
    n <= 1 || certify_lll_reduced_mpf(&a.elements[zeros * m..], n, m, params, prec)
}
}

crate_test_fn! {
// Tries to certify that the rows of `a`, with `newd` rows kept, are reduced with removal, and to
// find the smallest number of rows that can be kept, as `certify_lll_reduced_mpf_with_removal`
// does. Returns `None` if the test is inconclusive, which it always is if `newd` is not between the
// number of leading zero rows and the height, or if there are fewer than two other rows.
is_lll_reduced_mpf_with_removal(
    a: &IntegerMatrix,
    params: LllParams,
    bound: &Natural,
    newd: u64, prec: u64,
) -> Option<u64> {
    let m = a.width;
    let zeros = leading_zero_rows(&a.elements, a.height, m);
    let n = a.height - zeros;
    let newd = usize::try_from(newd).ok()?;
    if n < 2 || newd < zeros || newd > a.height {
        return None;
    }
    certify_lll_reduced_mpf_with_removal(
        &a.elements[zeros * m..],
        n,
        m,
        params,
        prec,
        bound,
        newd - zeros,
    )
        .map(|kept| u64::exact_from(zeros + kept))
}
}
