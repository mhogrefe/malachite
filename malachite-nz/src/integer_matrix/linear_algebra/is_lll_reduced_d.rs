// Copyright © 2026 Mikhail Hogrefe
//
// Uses code adopted from the FLINT Library.
//
//      Copyright © 2014 Abhinav Baid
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
use crate::integer_matrix::linear_algebra::lll_reduce_l2::get_d_2exp;
use crate::natural::Natural;
use alloc::vec;
use alloc::vec::Vec;
use core::cmp::Ordering::{self, *};
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::linear_algebra::lll::LllParams;
use malachite_base::num::logic::traits::SignificantBits;

// Elements with more significant bits than this are scaled down by a power of 2 before the test.
const MAX_UNSCALED_BITS: u64 = 256;

#[derive(Clone, Copy)]
enum Rounding {
    Down,
    Up,
}

use Rounding::*;

// Rounds x up or down to the next f64, which is a valid bound in that direction whenever x is
// within one ulp of the exact result.
#[inline]
const fn round(x: f64, r: Rounding) -> f64 {
    match r {
        Down => x.next_down(),
        Up => x.next_up(),
    }
}

// 2^-969. Below this magnitude, the error terms used for directed rounding may underflow, so
// results are rounded outward unconditionally.
const TINY: f64 = f64::from_bits(54 << 52);

// Rounds x, the result of an operation rounded to nearest, in the direction r, given an error term
// with the sign of (exact result - x).
#[inline]
fn round_with_error(x: f64, err: f64, r: Rounding) -> f64 {
    match r {
        Down if err < 0.0 => x.next_down(),
        Up if err > 0.0 => x.next_up(),
        _ => x,
    }
}

// The operations below are correctly rounded in the direction r, as with a directed rounding mode,
// except near underflow and overflow, where they are rounded outward by up to one more ulp. The
// error of a sum is exact by Knuth's TwoSum, and the errors of products, quotients, and square
// roots are exact by fused multiply-add.

#[inline]
fn add(x: f64, y: f64, r: Rounding) -> f64 {
    let s = x + y;
    if !s.is_finite() {
        return round(s, r);
    }
    let y_part = s - x;
    round_with_error(s, (x - (s - y_part)) + (y - y_part), r)
}

#[inline]
fn sub(x: f64, y: f64, r: Rounding) -> f64 {
    add(x, -y, r)
}

#[inline]
fn mul(x: f64, y: f64, r: Rounding) -> f64 {
    let p = x * y;
    if x == 0.0 || y == 0.0 {
        p
    } else if !p.is_finite() || libm::fabs(p) < TINY {
        round(p, r)
    } else {
        round_with_error(p, fma!(x, y, -p), r)
    }
}

#[inline]
fn div(x: f64, y: f64, r: Rounding) -> f64 {
    let q = x / y;
    if x == 0.0 && y != 0.0 {
        q
    } else if !q.is_finite() || libm::fabs(q) < TINY || libm::fabs(x) < TINY {
        round(q, r)
    } else {
        // x / y - q = rem / y.
        let rem = fma!(-q, y, x);
        round_with_error(q, if y < 0.0 { -rem } else { rem }, r)
    }
}

#[inline]
fn sqrt_up(x: f64) -> f64 {
    let s = libm::sqrt(x);
    if !s.is_finite() || x < TINY {
        round(s, Up)
    } else {
        round_with_error(s, fma!(-s, s, x), Up)
    }
}

// max(|x|, |y|), or NaN if either is NaN, so that a NaN is never discarded.
#[inline]
fn max_abs(x: f64, y: f64) -> f64 {
    if x.is_nan() || y.is_nan() {
        f64::NAN
    } else {
        libm::fmax(libm::fabs(x), libm::fabs(y))
    }
}

// max(x, y), or NaN if either is NaN.
#[inline]
fn max_nan(x: f64, y: f64) -> f64 {
    if x.is_nan() || y.is_nan() {
        f64::NAN
    } else {
        libm::fmax(x, y)
    }
}

// The product of the `ar` by `br` matrix `a` and the `br` by `bc` matrix `b`, row-major, with every
// operation rounded in the direction `r`.
fn mat_mul(a: &[f64], b: &[f64], ar: usize, br: usize, bc: usize, r: Rounding) -> Vec<f64> {
    let mut c = vec![0.0; ar * bc];
    for i in 0..ar {
        let a_row = &a[i * br..(i + 1) * br];
        for j in 0..bc {
            let mut s = 0.0;
            for (k, &x) in a_row.iter().enumerate() {
                s = add(s, mul(x, b[k * bc + j], r), r);
            }
            c[i * bc + j] = s;
        }
    }
    c
}

fn transpose(a: &[f64], rows: usize, cols: usize) -> Vec<f64> {
    let mut t = vec![0.0; rows * cols];
    for i in 0..rows {
        for j in 0..cols {
            t[j * rows + i] = a[i * cols + j];
        }
    }
    t
}

// An upper bound of norm^2 / (1 - norm), for 0 <= norm < 1.
fn neumann_tail(norm: f64) -> f64 {
    div(mul(norm, norm, Up), sub(1.0, norm, Down), Up)
}

// Given lower and upper bounds `wd` and `wu` of a `rows` by `cols` matrix W, returns an upper bound
// of |W^T W - I|, entrywise, computed in midpoint-radius form.
fn gram_minus_identity_bound(wd: &[f64], wu: &[f64], rows: usize, cols: usize) -> Vec<f64> {
    // The midpoint and radius of W.
    let (mid, rad): (Vec<f64>, Vec<f64>) = wd
        .iter()
        .zip(wu)
        .map(|(&lo, &hi)| {
            let mid = div(add(hi, lo, Up), 2.0, Up);
            (mid, sub(mid, lo, Up))
        })
        .unzip();
    let mid_t = transpose(&mid, rows, cols);
    let rad_t = transpose(&rad, rows, cols);
    let mut lo = mat_mul(&mid_t, &mid, cols, rows, cols, Down);
    let mut hi = mat_mul(&mid_t, &mid, cols, rows, cols, Up);
    for i in 0..cols {
        let k = i * cols + i;
        lo[k] = sub(lo[k], 1.0, Down);
        hi[k] = sub(hi[k], 1.0, Up);
    }
    let abs_mid_t: Vec<f64> = mid_t.iter().map(|&x| libm::fabs(x)).collect();
    let abs_mid_plus_rad: Vec<f64> = mid
        .iter()
        .zip(&rad)
        .map(|(&x, &r)| add(libm::fabs(x), r, Up))
        .collect();
    let mut bound = mat_mul(&rad_t, &abs_mid_plus_rad, cols, rows, cols, Up);
    let cross = mat_mul(&abs_mid_t, &rad, cols, rows, cols, Up);
    for k in 0..cols * cols {
        bound[k] = add(add(bound[k], max_abs(lo[k], hi[k]), Up), cross[k], Up);
    }
    bound
}

// The exponent s such that the elements of `rows`, scaled by 2^-s, have at most MAX_UNSCALED_BITS
// bits.
fn scale_exponent(rows: &[Integer]) -> i64 {
    let max_bits = rows
        .iter()
        .map(SignificantBits::significant_bits)
        .max()
        .unwrap_or(0);
    i64::exact_from(max_bits.saturating_sub(MAX_UNSCALED_BITS))
}

// Compares x * 2^e, for a finite x, with `bound`.
fn cmp_2exp_with_bound(x: f64, e: i64, bound: &Natural) -> Ordering {
    let mut x = LllFloat::from_f64(x);
    if x.mantissa != 0u32 {
        x.exponent += e;
    }
    x.cmp_value(&LllFloat {
        mantissa: Integer::from(bound),
        exponent: 0,
    })
}

// Converts the `n` rows of width `m` to the `m` by `n` transposed matrix of f64s, scaled by 2^-s so
// that no element exceeds 2^MAX_UNSCALED_BITS. Also returns an entrywise bound on the conversion
// error, or `None` if every conversion is exact.
fn to_f64_transpose(rows: &[Integer], n: usize, m: usize) -> (Vec<f64>, Option<Vec<f64>>) {
    let s = scale_exponent(rows);
    let mut a = vec![0.0; m * n];
    let mut err: Option<Vec<f64>> = None;
    for k in 0..n {
        for j in 0..m {
            let x = &rows[k * m + j];
            if *x == 0u32 {
                continue;
            }
            let (mantissa, e) = get_d_2exp(x);
            let v = libm::scalbn(mantissa, i32::exact_from(e - s));
            a[j * n + k] = v;
            // The value is exact if it has at most 53 significant bits and its lowest set bit is
            // not below the smallest subnormal after scaling.
            let tz = i64::exact_from(x.trailing_zeros().unwrap());
            let exact = e - tz <= 53 && tz - s >= -1074;
            if !exact {
                // Truncation to 53 bits is off by less than 2^(e - s - 53), and scaling into the
                // subnormal range by at most 2^-1074 more.
                let bound = add(
                    libm::scalbn(1.0, i32::exact_from((e - s - 53).max(-1100))),
                    f64::from_bits(1),
                    Up,
                );
                err.get_or_insert_with(|| vec![0.0; m * n])[j * n + k] = bound;
            }
        }
    }
    (a, err)
}

// The R factor of a QR factorization of the m by n matrix A, the transpose of a basis, by modified
// Gram–Schmidt, rounding to nearest, or `None` if a diagonal element is 0.
fn qr_r(a: &[f64], m: usize, n: usize) -> Option<Vec<f64>> {
    let mut q = a.to_vec();
    let mut r = vec![0.0; n * n];
    for k in 0..n {
        for i in 0..k {
            let mut s = 0.0;
            for j in 0..m {
                s += q[j * n + i] * q[j * n + k];
            }
            r[i * n + k] = s;
            for j in 0..m {
                q[j * n + k] -= s * q[j * n + i];
            }
        }
        let mut s = 0.0;
        for j in 0..m {
            let x = q[j * n + k];
            s += x * x;
        }
        s = libm::sqrt(s);
        r[k * n + k] = s;
        if s == 0.0 {
            return None;
        }
        let s = 1.0 / s;
        for j in 0..m {
            q[j * n + k] *= s;
        }
    }
    Some(r)
}

// The Cholesky factor R, with R^T R = A, of the symmetric n by n matrix A, rounding to nearest, or
// `None` if a diagonal element of R would not be positive.
//
// This is the factorization in the branch of `fmpz_lll_is_reduced_d` from
// `fmpz_lll/is_reduced_d.c`, FLINT 3.7.0-dev, for a Gram matrix.
fn cholesky_r(a: &[f64], n: usize) -> Option<Vec<f64>> {
    let mut r = vec![0.0; n * n];
    for j in 0..n {
        r[j * n + j] = a[j * n + j];
        for i in 0..j {
            let mut x = a[j * n + i];
            for k in 0..i {
                x -= r[k * n + i] * r[k * n + j];
            }
            r[i * n + j] = x;
            let rii = r[i * n + i];
            if rii != 0.0 {
                let x = x / rii;
                r[i * n + j] = x;
                r[j * n + j] -= x * x;
            }
        }
        let rjj = r[j * n + j];
        if rjj.partial_cmp(&0.0) != Some(Greater) {
            return None;
        }
        r[j * n + j] = libm::sqrt(rjj);
    }
    Some(r)
}

// Given the n by n matrix A, the f64 approximation of a scaled Gram matrix G with entrywise
// conversion error bounded by `a_err`, and V, returns an upper bound of |V^T G V - I|, entrywise.
// V^T G is enclosed in an interval, which is multiplied by V in midpoint-radius form.
fn quadratic_form_minus_identity_bound(
    a: &[f64],
    a_err: Option<&[f64]>,
    v: &[f64],
    n: usize,
) -> Vec<f64> {
    let vt = transpose(v, n, n);
    let mut xd = mat_mul(&vt, a, n, n, n, Down);
    let mut xu = mat_mul(&vt, a, n, n, n, Up);
    if let Some(a_err) = a_err {
        let abs_vt: Vec<f64> = vt.iter().map(|&x| libm::fabs(x)).collect();
        let e = mat_mul(&abs_vt, a_err, n, n, n, Up);
        for k in 0..n * n {
            xd[k] = sub(xd[k], e[k], Down);
            xu[k] = add(xu[k], e[k], Up);
        }
    }
    let (mid, rad): (Vec<f64>, Vec<f64>) = xd
        .iter()
        .zip(&xu)
        .map(|(&lo, &hi)| {
            let mid = div(add(hi, lo, Up), 2.0, Up);
            (mid, sub(mid, lo, Up))
        })
        .unzip();
    let mut lo = mat_mul(&mid, v, n, n, n, Down);
    let mut hi = mat_mul(&mid, v, n, n, n, Up);
    for i in 0..n {
        let k = i * n + i;
        lo[k] = sub(lo[k], 1.0, Down);
        hi[k] = sub(hi[k], 1.0, Up);
    }
    let abs_v: Vec<f64> = v.iter().map(|&x| libm::fabs(x)).collect();
    let spread = mat_mul(&rad, &abs_v, n, n, n, Up);
    lo.iter()
        .zip(&hi)
        .zip(&spread)
        .map(|((&l, &h), &x)| add(max_abs(l, h), x, Up))
        .collect()
}

// Tries to certify that the `n` linearly independent rows of width `m` in `rows`, with n >= 2, form
// a (delta, eta)-reduced basis, using floating-point arithmetic with rigorous error bounds. Returns
// `true` only if they do; `false` means that the test is inconclusive.
//
// This is equivalent to `fmpz_lll_is_reduced_d` from `fmpz_lll/is_reduced_d.c`, FLINT 3.7.0-dev,
// for a basis given by its rows, with these differences:
// - Directed rounding is emulated with error-free transformations, since the rounding mode cannot
//   be changed, and FLINT's compiled code may fuse some multiplications and additions, so the
//   bounds may differ in their last bits.
// - Elements are scaled by a power of 2 if they are large, and an element that is not exactly
//   representable contributes its conversion error to the bound on Q = AV; FLINT instead certifies
//   the rounded matrix.
// - The bound norm^2 / (1 - norm) divides by 1 - norm rounded down rather than up, and the lower
//   bound of |mu| used in Lovász's condition is clamped at 0 before it is squared.
#[inline]
pub(crate) fn certify_lll_reduced(rows: &[Integer], n: usize, m: usize, params: LllParams) -> bool {
    certify_core(LllInput::Basis(rows, m), n, params, None).is_some()
}

// Tries to certify that the basis whose Gram matrix is `g`, `n` by `n`, with n >= 2 and the basis
// linearly independent, is (delta, eta)-reduced, as `certify_lll_reduced` does for a basis.
//
// This is equivalent to `fmpz_lll_is_reduced_d` from `fmpz_lll/is_reduced_d.c`, FLINT 3.7.0-dev,
// for a Gram matrix, with the differences of `certify_lll_reduced`, and this one: the bound on |V^T
// G V - I| is computed in midpoint-radius form, as the bound on |(AV)^T (AV) - I| is for a basis,
// rather than from products of the bounds of V^T G and V, which do not enclose the product when V
// has elements of both signs.
#[inline]
pub(crate) fn certify_lll_reduced_gram(g: &[Integer], n: usize, params: LllParams) -> bool {
    certify_core(LllInput::Gram(g), n, params, None).is_some()
}

// Tries to certify that the first `newd` of the `n` linearly independent rows of width `m` in
// `rows`, with n >= 2, form a (delta, eta)-reduced basis, and that every later row has a squared
// Gram–Schmidt length greater than `bound`. If it does, it also tries to find the smallest number
// of rows that can be kept, removing rows from the end of the kept ones while their squared
// Gram–Schmidt lengths are certified to exceed `bound`, and to certify that the next row's does
// not. Returns that number of rows if it succeeds; `None` means that the test is inconclusive.
//
// This is equivalent to `fmpz_lll_is_reduced_d_with_removal` from
// `fmpz_lll/is_reduced_d_with_removal.c`, FLINT 3.7.0-dev, for a basis given by its rows, with the
// differences of `certify_lll_reduced`, and these: the removed rows are not required to be
// size-reduced against the kept ones, nor the first removed row to satisfy Lovász's condition;
// their squared Gram–Schmidt lengths must exceed `bound`, rather than be at least `bound`; and
// the smallest number of rows to keep is found.
#[inline]
pub(crate) fn certify_lll_reduced_with_removal(
    rows: &[Integer],
    n: usize,
    m: usize,
    params: LllParams,
    bound: &Natural,
    newd: usize,
) -> Option<usize> {
    certify_core(LllInput::Basis(rows, m), n, params, Some((bound, newd)))
}

// `certify_lll_reduced_with_removal`, for the basis whose Gram matrix is `g`, `n` by `n`.
//
// This is equivalent to `fmpz_lll_is_reduced_d_with_removal` from
// `fmpz_lll/is_reduced_d_with_removal.c`, FLINT 3.7.0-dev, for a Gram matrix, with the differences
// of `certify_lll_reduced_with_removal` and `certify_lll_reduced_gram`.
#[inline]
pub(crate) fn certify_lll_reduced_gram_with_removal(
    g: &[Integer],
    n: usize,
    params: LllParams,
    bound: &Natural,
    newd: usize,
) -> Option<usize> {
    certify_core(LllInput::Gram(g), n, params, Some((bound, newd)))
}

// `certify_lll_reduced`, with removal if `removal`, a bound and a number of rows to keep, is given.
// Returns the number of rows that can be kept, or `None` if the test is inconclusive.
#[allow(clippy::too_many_lines)]
fn certify_core(
    input: LllInput<'_>,
    n: usize,
    params: LllParams,
    removal: Option<(&Natural, usize)>,
) -> Option<usize> {
    let kept = removal.map_or(n, |(_, newd)| newd);
    // The squared Gram–Schmidt lengths computed below are scaled by 2^-scale.
    let (scale, m, (a, a_err)) = match input {
        LllInput::Basis(rows, m) => (scale_exponent(rows) << 1, m, to_f64_transpose(rows, n, m)),
        LllInput::Gram(g) => (scale_exponent(g), n, to_f64_transpose(g, n, n)),
    };
    // The R factor: of a QR factorization of A, the transpose of the basis, or of a Cholesky
    // factorization of A, the Gram matrix.
    let r = match input {
        LllInput::Basis(..) => qr_r(&a, m, n)?,
        LllInput::Gram(_) => cholesky_r(&a, n)?,
    };
    // V, an approximate inverse of R.
    let mut v = vec![0.0; n * n];
    for j in (0..n).rev() {
        v[j * n + j] = 1.0 / r[j * n + j];
        for i in j + 1..n {
            let mut x = v[j * n + i];
            for k in j + 1..n {
                x += v[k * n + i] * r[j * n + k];
            }
            v[j * n + i] = x * -v[j * n + j];
        }
    }
    // Bounds on RV, its distance to the identity, and |(RV)^-1|.
    let wd = mat_mul(&r, &v, n, n, n, Down);
    let wu = mat_mul(&r, &v, n, n, n, Up);
    let mut norm = 0.0;
    for i in 0..n {
        let mut s = 0.0;
        for j in 0..n {
            let k = i * n + j;
            let x = if i == j {
                max_abs(sub(wd[k], 1.0, Down), sub(wu[k], 1.0, Up))
            } else {
                max_abs(wd[k], wu[k])
            };
            s = add(s, x, Up);
        }
        norm = max_nan(norm, s);
    }
    // A NaN fails the test.
    if norm.partial_cmp(&1.0) != Some(Less) {
        return None;
    }
    // |(RV)^-1| <= |2I - RV| + norm^2 / (1 - norm) on and above the diagonal. Below it, RV is
    // approximately 0 and its inverse is 0.
    let tail = neumann_tail(norm);
    let mut bound = vec![0.0; n * n];
    for i in 0..n {
        for j in 0..n {
            let k = i * n + j;
            bound[k] = match i.cmp(&j) {
                Equal => add(
                    max_abs(sub(wd[k], 2.0, Down), sub(wu[k], 2.0, Up)),
                    tail,
                    Up,
                ),
                Less => add(max_abs(wd[k], wu[k]), tail, Up),
                Greater => max_abs(wd[k], wu[k]),
            };
        }
    }
    // |(RV)^T (RV) - I|.
    let bound2 = gram_minus_identity_bound(&wd, &wu, n, n);
    let bound3 = match input {
        // |(AV)^T (AV) - I|, from bounds on AV, which approximates the orthogonal factor Q.
        LllInput::Basis(..) => {
            let mut wd = mat_mul(&a, &v, m, n, n, Down);
            let mut wu = mat_mul(&a, &v, m, n, n, Up);
            if let Some(a_err) = &a_err {
                let abs_v: Vec<f64> = v.iter().map(|&x| libm::fabs(x)).collect();
                let e = mat_mul(a_err, &abs_v, m, n, n, Up);
                for k in 0..m * n {
                    wd[k] = sub(wd[k], e[k], Down);
                    wu[k] = add(wu[k], e[k], Up);
                }
            }
            gram_minus_identity_bound(&wd, &wu, m, n)
        }
        // |V^T A V - I|, the same quantity, since A is the Gram matrix of the basis.
        LllInput::Gram(_) => quadratic_form_minus_identity_bound(&a, a_err.as_deref(), &v, n),
    };
    drop(a);
    let bound_t = transpose(&bound, n, n);
    let sum: Vec<f64> = bound2
        .iter()
        .zip(&bound3)
        .map(|(&x, &y)| add(libm::fabs(x), libm::fabs(y), Up))
        .collect();
    let bound = mat_mul(&sum, &bound, n, n, n, Up);
    let mut bound = mat_mul(&bound_t, &bound, n, n, n, Up);
    let mut norm = 0.0;
    for i in 0..n {
        let mut s = 0.0;
        for j in 0..n {
            s = add(s, libm::fabs(bound[i * n + j]), Up);
        }
        norm = max_nan(norm, s);
    }
    // A NaN fails the test.
    if norm.partial_cmp(&1.0) != Some(Less) {
        return None;
    }
    let tail = neumann_tail(norm);
    for i in 0..n {
        for j in 0..n {
            let k = i * n + j;
            bound[k] = if j >= i { add(bound[k], tail, Up) } else { 0.0 };
        }
    }
    let abs_r: Vec<f64> = r.iter().map(|&x| libm::fabs(x)).collect();
    // An entrywise bound on the distance between R and the exact R factor of A.
    let bound = mat_mul(&bound, &abs_r, n, n, n, Up);
    let delta = params.delta();
    let eta = params.eta();
    for i in 0..kept.saturating_sub(1) {
        let ii = i * n + i;
        // Size reduction: |r_ij| <= eta r_ii.
        let ti = mul(sub(r[ii], bound[ii], Down), eta, Down);
        for j in i + 1..kept {
            let tj = add(libm::fabs(r[i * n + j]), bound[i * n + j], Up);
            if !matches!(tj.partial_cmp(&ti), Some(Less | Equal)) {
                return None;
            }
        }
        // Lovász's condition: r_{i+1,i+1} >= r_ii sqrt(delta - mu^2), where mu = r_{i,i+1} / r_ii.
        let ti = add(r[ii], bound[ii], Up);
        let jj = (i + 1) * n + i + 1;
        let tj = sub(r[jj], bound[jj], Down);
        let mu = div(
            max_nan(sub(libm::fabs(r[ii + 1]), bound[ii + 1], Down), 0.0),
            ti,
            Down,
        );
        let s = -sub(mul(mu, mu, Down), delta, Down);
        let s = mul(sqrt_up(s), ti, Up);
        if !matches!(s.partial_cmp(&tj), Some(Less | Equal)) {
            return None;
        }
    }
    let Some((gs_bound, _)) = removal else {
        return Some(n);
    };
    // Lower and upper bounds on the squared Gram–Schmidt length of row i, scaled by 2^-scale.
    let lower = |i: usize| {
        let ii = i * n + i;
        let x = max_nan(sub(r[ii], bound[ii], Down), 0.0);
        mul(x, x, Down)
    };
    let upper = |i: usize| {
        let ii = i * n + i;
        let x = add(r[ii], bound[ii], Up);
        mul(x, x, Up)
    };
    let exceeds = |x: f64| x.is_finite() && cmp_2exp_with_bound(x, scale, gs_bound) == Greater;
    if !(kept..n).all(|i| exceeds(lower(i))) {
        return None;
    }
    let mut kept = kept;
    while kept != 0 && exceeds(lower(kept - 1)) {
        kept -= 1;
    }
    if kept != 0 {
        let x = upper(kept - 1);
        if !(x.is_finite() && cmp_2exp_with_bound(x, scale, gs_bound) != Greater) {
            return None;
        }
    }
    Some(kept)
}

crate_test_fn! {
// Tries to certify that the rows of `a`, after any leading zero rows, form a (delta, eta)-reduced
// basis, using floating-point arithmetic with rigorous error bounds. Returns `true` only if they
// do; `false` means that the test is inconclusive.
is_lll_reduced_d(a: &IntegerMatrix, params: LllParams) -> bool {
    let m = a.width;
    let zeros = leading_zero_rows(&a.elements, a.height, m);
    let n = a.height - zeros;
    n <= 1 || certify_lll_reduced(&a.elements[zeros * m..], n, m, params)
}
}

crate_test_fn! {
// Tries to certify that the rows of `a`, with `newd` rows kept, are reduced with removal, and to
// find the smallest number of rows that can be kept, as `certify_lll_reduced_with_removal` does.
// Returns `None` if the test is inconclusive, which it always is if `newd` is not between the
// number of leading zero rows and the height, or if there are fewer than two other rows.
is_lll_reduced_d_with_removal(
    a: &IntegerMatrix,
    params: LllParams,
    bound: &Natural,
    newd: u64,
) -> Option<u64> {
    let m = a.width;
    let zeros = leading_zero_rows(&a.elements, a.height, m);
    let n = a.height - zeros;
    let newd = usize::try_from(newd).ok()?;
    if n < 2 || newd < zeros || newd > a.height {
        return None;
    }
    certify_lll_reduced_with_removal(&a.elements[zeros * m..], n, m, params, bound, newd - zeros)
        .map(|kept| u64::exact_from(zeros + kept))
}
}
