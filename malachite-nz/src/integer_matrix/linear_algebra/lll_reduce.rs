// Copyright © 2026 Mikhail Hogrefe
//
// Uses code adopted from the FLINT Library.
//
//      Copyright © 2009, 2010 William Hart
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
use crate::integer_matrix::linear_algebra::is_lll_reduced::is_lll_reduced_exact;
use crate::integer_matrix::linear_algebra::is_lll_reduced_with_removal::*;
use crate::integer_matrix::linear_algebra::lll_reduce_l2::{
    L2Strategy, lll_l2_d, lll_l2_d_with_removal,
};
use crate::integer_matrix::linear_algebra::lll_reduce_l2_mpf::{lll_mpf, lll_mpf_with_removal};
use crate::integer_matrix::linear_algebra::lll_reduce_ulll::lll_ulll_core;
use crate::natural::Natural;
use alloc::vec;
use alloc::vec::Vec;
use core::cmp::Ordering::*;
use malachite_base::matrix::Matrix;
use malachite_base::num::arithmetic::traits::{
    AddMulAssign, DivExact, DivRound, MulAddMul, MulSubMul, Square, SubMulAssign,
};
use malachite_base::num::basic::traits::{One, Zero};
use malachite_base::num::comparison::traits::OrdProduct;
use malachite_base::num::conversion::traits::{ExactFrom, IntegerMantissaAndExponent};
use malachite_base::num::linear_algebra::lll::LllParams;
use malachite_base::num::linear_algebra::traits::{
    HermiteNormalForm, HermiteNormalFormAndTransform, IsLllReduced, LllReduce, LllReduceAssign,
};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::rounding_modes::RoundingMode::*;

// The parameters as exact fractions with power-of-2 denominators: delta = delta_m / 2^delta_k and
// eta = eta_m / 2^eta_k. Both parameters are less than 1, so their exponents are negative.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ExactLllParams {
    delta_m: u64,
    delta_k: u64,
    eta_m: u64,
    eta_k: u64,
}

impl ExactLllParams {
    pub(crate) fn new(params: LllParams) -> Self {
        let (delta_m, delta_e) = params.delta().integer_mantissa_and_exponent();
        let (eta_m, eta_e) = params.eta().integer_mantissa_and_exponent();
        Self {
            delta_m,
            delta_k: u64::exact_from(-delta_e),
            eta_m,
            eta_k: u64::exact_from(-eta_e),
        }
    }

    // Whether |lambda / d| > eta, for d > 0.
    pub(crate) fn exceeds_eta(&self, lambda: &Integer, d: &Integer) -> bool {
        Natural::cmp_product(
            d.unsigned_abs_ref(),
            &Natural::from(self.eta_m),
            &(lambda.unsigned_abs_ref() << self.eta_k),
        ) == Less
    }

    // Lovász's condition for row k, in terms of the Gram determinants d_{k-1}, d_k, and d_{k+1}
    // and lambda = lambda_{k,k-1}: B_k >= (delta - mu^2) B_{k-1} is d_{k+1} d_{k-1} + lambda^2 >=
    // delta d_k^2, after multiplying by d_k d_{k-1} > 0.
    pub(crate) fn satisfies_lovasz(
        &self,
        d_previous: &Integer,
        d: &Integer,
        d_next: &Integer,
        lambda: &Integer,
    ) -> bool {
        Integer::cmp_product(
            &d.square(),
            &Integer::from(self.delta_m),
            &(d_next.mul_add_mul(d_previous, lambda, lambda) << self.delta_k),
        ) != Greater
    }
}

// A basis whose reduction is tested: its `n` rows, each of the given width, or its `n` by `n` Gram
// matrix, whose element in row `i` and column `j` is the scalar product of rows `i` and `j`.
#[derive(Clone, Copy)]
pub(crate) enum LllInput<'a> {
    Basis(&'a [Integer], usize),
    Gram(&'a [Integer]),
}

impl LllInput<'_> {
    // The scalar product of rows `i` and `j` of a basis of `n` rows.
    pub(crate) fn product(&self, n: usize, i: usize, j: usize) -> Integer {
        match *self {
            LllInput::Basis(rows, width) => {
                let mut u = Integer::ZERO;
                for (x, y) in rows[i * width..(i + 1) * width]
                    .iter()
                    .zip(&rows[j * width..(j + 1) * width])
                {
                    u.add_mul_assign(x, y);
                }
                u
            }
            LllInput::Gram(g) => g[i * n + j].clone(),
        }
    }
}

// Integral Gram–Schmidt data for the first rows of a matrix with `m` rows: `d[i]` is the Gram
// determinant of the first `i` rows, with `d[0] = 1`, and `lambda[i * m + j] = d[j + 1] mu_{ij}`
// for `j < i`, an integer.
pub(crate) struct IntegralGramSchmidt {
    pub(crate) d: Vec<Integer>,
    pub(crate) lambda: Vec<Integer>,
}

impl IntegralGramSchmidt {
    pub(crate) fn new(m: usize) -> Self {
        let mut d = vec![Integer::ZERO; m + 1];
        d[0] = Integer::ONE;
        Self {
            d,
            lambda: vec![Integer::ZERO; m * m],
        }
    }

    // Computes the data for row `i` of `rows`, a matrix of width `n` with `m` rows, given the data
    // for the earlier rows, all of which must have nonzero Gram determinants. Returns whether `d[i
    // + 1]` is nonzero, that is, whether row `i` is independent of the earlier rows.
    //
    // This is step 2 of Algorithm 2.6.7 of Cohen, A Course in Computational Algebraic Number
    // Theory.
    pub(crate) fn add_row(&mut self, rows: &[Integer], n: usize, m: usize, i: usize) -> bool {
        let row_i = &rows[i * n..(i + 1) * n];
        self.add_row_from_products(m, i, |j| {
            let row_j = &rows[j * n..(j + 1) * n];
            let mut u = Integer::ZERO;
            for (x, y) in row_i.iter().zip(row_j) {
                u.add_mul_assign(x, y);
            }
            u
        })
    }

    // `add_row`, with the scalar product of rows `i` and `j`, for `j <= i`, given by `product(j)`,
    // as it is for a basis given by its Gram matrix.
    pub(crate) fn add_row_from_products(
        &mut self,
        m: usize,
        i: usize,
        product: impl Fn(usize) -> Integer,
    ) -> bool {
        for j in 0..=i {
            let mut u = product(j);
            for l in 0..j {
                u = (&self.d[l + 1])
                    .mul_sub_mul(&u, &self.lambda[i * m + l], &self.lambda[j * m + l])
                    .div_exact(&self.d[l]);
            }
            if j < i {
                self.lambda[i * m + j] = u;
            } else {
                self.d[i + 1] = u;
            }
        }
        self.d[i + 1] != 0u32
    }
}

// Subtracts `r` times the first `len` elements of row `l` of `xs`, a matrix of width `width`, from
// those of row `k`, where `l < k`.
fn sub_mul_row(xs: &mut [Integer], width: usize, k: usize, l: usize, r: &Integer, len: usize) {
    let (lo, hi) = xs.split_at_mut(k * width);
    for (x, y) in hi[..len].iter_mut().zip(&lo[l * width..l * width + len]) {
        x.sub_mul_assign(r, y);
    }
}

// Swaps rows `k - 1` and `k` of `xs`, a matrix of width `width`.
fn swap_adjacent_rows(xs: &mut [Integer], width: usize, k: usize) {
    let (lo, hi) = xs.split_at_mut(k * width);
    lo[(k - 1) * width..].swap_with_slice(&mut hi[..width]);
}

// Size-reduces row `offset + k` of `a` against row `offset + l`, for `l < k`, if |mu_{kl}| > eta,
// applying the same operation to `u` and updating `gs`, the integral Gram–Schmidt data of the `m`
// rows of `a` that start at row `offset`.
//
// This is the procedure REDI of Algorithm 2.6.7 of Cohen, A Course in Computational Algebraic
// Number Theory.
fn size_reduce_row(
    a: &mut IntegerMatrix,
    u: Option<&mut IntegerMatrix>,
    gs: &mut IntegralGramSchmidt,
    params: &ExactLllParams,
    m: usize,
    offset: usize,
    k: usize,
    l: usize,
) {
    let d = &gs.d[l + 1];
    let lambda = &gs.lambda[k * m + l];
    if !params.exceeds_eta(lambda, d) {
        return;
    }
    // r = ceil(mu - 1/2) = ceil((2 lambda - d) / (2 d))
    let r = ((lambda << 1u32) - d).div_round(d << 1u32, Ceiling).0;
    let n = a.width;
    sub_mul_row(&mut a.elements, n, offset + k, offset + l, &r, n);
    if let Some(u) = u {
        let w = u.width;
        sub_mul_row(&mut u.elements, w, offset + k, offset + l, &r, w);
    }
    sub_mul_row(&mut gs.lambda, m, k, l, &r, l);
    let d = gs.d[l + 1].clone();
    gs.lambda[k * m + l].sub_mul_assign(&r, &d);
}

// Size-reduces the rows of `a` after its leading zero rows exactly, so that |mu_{kl}| <= eta,
// applying the same operations to `u`. Those rows must be linearly independent. Returns whether the
// rows before row `newd` then satisfy Lovász's condition. Size reduction leaves the Gram–Schmidt
// vectors unchanged, but it can decrease |mu_{k,k-1}|, which makes Lovász's condition harder to
// satisfy: a matrix that was reduced with a larger eta need not be reduced afterwards.
pub(crate) fn size_reduce_exact(
    a: &mut IntegerMatrix,
    u: Option<&mut IntegerMatrix>,
    params: LllParams,
    newd: usize,
) -> bool {
    let n = a.width;
    let z = leading_zero_rows(&a.elements, a.height, n);
    let m = a.height - z;
    let mut gs = IntegralGramSchmidt::new(m);
    for i in 0..m {
        assert!(gs.add_row(&a.elements[z * n..], n, m, i));
    }
    size_reduce_all(a, u, gs, params, m, z, newd.saturating_sub(z))
}

// Size-reduces the `m` rows of `a` that start at row `offset`, whose integral Gram–Schmidt data
// are `gs`, so that |mu_{kl}| <= eta, applying the same operations to `u`. Returns whether the
// first `kept` of those rows then satisfy Lovász's condition.
fn size_reduce_all(
    a: &mut IntegerMatrix,
    mut u: Option<&mut IntegerMatrix>,
    mut gs: IntegralGramSchmidt,
    params: LllParams,
    m: usize,
    offset: usize,
    kept: usize,
) -> bool {
    let params = ExactLllParams::new(params);
    for k in 1..m {
        for l in (0..k).rev() {
            size_reduce_row(a, u.as_deref_mut(), &mut gs, &params, m, offset, k, l);
        }
    }
    (1..kept).all(|k| {
        params.satisfies_lovasz(
            &gs.d[k - 1],
            &gs.d[k],
            &gs.d[k + 1],
            &gs.lambda[k * m + k - 1],
        )
    })
}

// The integral Gram–Schmidt data of the basis whose `m` by `m` Gram matrix is `g`, if its leading
// principal minors are all positive, that is, if `g` is positive definite; otherwise, `None`.
fn positive_definite_gram_schmidt(g: &[Integer], m: usize) -> Option<IntegralGramSchmidt> {
    let mut gs = IntegralGramSchmidt::new(m);
    for i in 0..m {
        gs.add_row_from_products(m, i, |j| g[i * m + j].clone());
        if gs.d[i + 1] <= 0u32 {
            return None;
        }
    }
    Some(gs)
}

// Size-reduces the basis whose `m` by `m` Gram matrix is `g` exactly, as `size_reduce_exact` does,
// applying the row operations to the `m` rows of `v`; the Gram matrix of the size-reduced basis is
// then V G V^T, where V is the matrix of the operations. Returns whether the first `kept` vectors
// then satisfy Lovász's condition. Panics if `g` is not positive definite.
pub(crate) fn size_reduce_gram_exact(
    g: &[Integer],
    m: usize,
    v: &mut IntegerMatrix,
    params: LllParams,
    kept: usize,
) -> bool {
    let gs = positive_definite_gram_schmidt(g, m)
        .expect("the Gram matrix must be positive semidefinite");
    size_reduce_all(v, None, gs, params, m, 0, kept)
}

struct OriginalLll<'a> {
    a: &'a mut IntegerMatrix,
    u: Option<&'a mut IntegerMatrix>,
    gs: IntegralGramSchmidt,
    params: ExactLllParams,
    m: usize,
}

impl OriginalLll<'_> {
    // Size-reduces row `k` against row `l`, for `l < k`, if |mu_{kl}| > eta.
    fn size_reduce(&mut self, k: usize, l: usize) {
        size_reduce_row(
            self.a,
            self.u.as_deref_mut(),
            &mut self.gs,
            &self.params,
            self.m,
            0,
            k,
            l,
        );
    }

    // Swaps rows `k - 1` and `k` and updates the Gram–Schmidt data, as in the procedure SWAPI of
    // Algorithm 2.6.7 of Cohen, A Course in Computational Algebraic Number Theory.
    fn swap(&mut self, k: usize) {
        let m = self.m;
        let n = self.a.width;
        swap_adjacent_rows(&mut self.a.elements, n, k);
        if let Some(u) = self.u.as_mut() {
            let w = u.width;
            swap_adjacent_rows(&mut u.elements, w, k);
        }
        {
            let (lo, hi) = self.gs.lambda.split_at_mut(k * m);
            lo[(k - 1) * m..(k - 1) * m + k - 1].swap_with_slice(&mut hi[..k - 1]);
        }
        let lambda = self.gs.lambda[k * m + k - 1].clone();
        let b = (&self.gs.d[k - 1])
            .mul_add_mul(&self.gs.d[k + 1], &lambda, &lambda)
            .div_exact(&self.gs.d[k]);
        for i in k + 1..m {
            let t = self.gs.lambda[i * m + k].clone();
            let new_k = (&self.gs.d[k + 1])
                .mul_sub_mul(&self.gs.lambda[i * m + k - 1], &lambda, &t)
                .div_exact(&self.gs.d[k]);
            let new_k_minus_1 = (&b)
                .mul_add_mul(&t, &lambda, &new_k)
                .div_exact(&self.gs.d[k + 1]);
            self.gs.lambda[i * m + k] = new_k;
            self.gs.lambda[i * m + k - 1] = new_k_minus_1;
        }
        self.gs.d[k] = b;
    }

    fn lovasz(&self, k: usize) -> bool {
        self.params.satisfies_lovasz(
            &self.gs.d[k - 1],
            &self.gs.d[k],
            &self.gs.d[k + 1],
            &self.gs.lambda[k * self.m + k - 1],
        )
    }

    fn run(&mut self) {
        let mut k = 1;
        while k < self.m {
            self.size_reduce(k, k - 1);
            if self.lovasz(k) {
                for l in (0..k - 1).rev() {
                    self.size_reduce(k, l);
                }
                k += 1;
            } else {
                self.swap(k);
                if k > 1 {
                    k -= 1;
                }
            }
        }
    }
}

// LLL-reduces the rows of `a`, applying every row operation to `u` too, by the algorithm of FLINT's
// `fmpz_mat_lll_original`, with the Gram–Schmidt data kept as integers. Every comparison is
// equivalent to FLINT's comparison of rationals, so the result is the same. Returns `false`,
// leaving `a` and `u` unchanged, if the rows of `a` are linearly dependent.
//
// This is equivalent to `fmpz_mat_lll_original` from `fmpz_mat/lll_original.c`, FLINT 3.7.0-dev,
// with the integral Gram–Schmidt data of Algorithm 2.6.7 of Cohen, A Course in Computational
// Algebraic Number Theory.
pub(crate) fn lll_original(
    a: &mut IntegerMatrix,
    u: Option<&mut IntegerMatrix>,
    params: LllParams,
) -> bool {
    let m = a.height;
    if m == 0 {
        return true;
    }
    let mut gs = IntegralGramSchmidt::new(m);
    for i in 0..m {
        if !gs.add_row(&a.elements, a.width, m, i) {
            return false;
        }
    }
    OriginalLll {
        a,
        u,
        gs,
        params: ExactLllParams::new(params),
        m,
    }
    .run();
    true
}

// LLL-reduces the basis whose `m` by `m` Gram matrix is `g` by the algorithm of `lll_original`,
// applying every row operation to the `m` rows of `v`; the Gram matrix of the reduced basis is then
// V G V^T, where V is the matrix of the operations. Returns `false`, leaving `v` unchanged, unless
// `g` is positive definite, that is, unless the vectors are linearly independent (or, if `g` is not
// positive semidefinite, not a Gram matrix at all).
pub(crate) fn lll_original_gram(
    g: &[Integer],
    m: usize,
    v: &mut IntegerMatrix,
    params: LllParams,
) -> bool {
    if m == 0 {
        return true;
    }
    let Some(gs) = positive_definite_gram_schmidt(g, m) else {
        return false;
    };
    OriginalLll {
        a: v,
        u: None,
        gs,
        params: ExactLllParams::new(params),
        m,
    }
    .run();
    true
}

// The number of leading zero rows of a matrix with width `n`.
pub(crate) fn leading_zero_rows(elements: &[Integer], height: usize, n: usize) -> usize {
    if n == 0 {
        height
    } else {
        elements
            .chunks_exact(n)
            .take_while(|row| row.iter().all(|x| *x == 0u32))
            .count()
    }
}

// Reduces the rows of `a` after its `z` leading zero rows by `lll_original`, if they are linearly
// independent, returning whether they are, and, if `transform` is true, the transformation matrix.
fn lll_original_after_zero_rows(
    a: &mut IntegerMatrix,
    z: usize,
    transform: bool,
    params: LllParams,
) -> (bool, Option<IntegerMatrix>) {
    let m = a.height;
    let n = a.width;
    if z == 0 {
        let mut u = transform.then(|| IntegerMatrix::identity(u64::exact_from(m)));
        let independent = lll_original(a, u.as_mut(), params);
        return (independent, u);
    }
    if z == m {
        // Every row is zero, so the matrix is already reduced.
        return (
            true,
            transform.then(|| IntegerMatrix::identity(u64::exact_from(m))),
        );
    }
    let mut rest = IntegerMatrix {
        elements: a.elements[z * n..].to_vec(),
        height: m - z,
        width: n,
    };
    let mut v = transform.then(|| IntegerMatrix::identity(u64::exact_from(m - z)));
    if !lll_original(&mut rest, v.as_mut(), params) {
        return (false, None);
    }
    a.elements.truncate(z * n);
    a.elements.append(&mut rest.elements);
    let u = v.map(|v| {
        // The identity on the zero rows, and v on the others.
        let mut u = IntegerMatrix::identity(u64::exact_from(m));
        for (i, row) in v.elements.chunks_exact(m - z).enumerate() {
            u.elements[(z + i) * m + z..(z + i + 1) * m].clone_from_slice(row);
        }
        u
    });
    (true, u)
}

// The number of bits to which `fmpz_lll` truncates the elements in ULLL.
pub(crate) const ULLL_NEW_SIZE: u64 = 250;

// The parameters for the floating-point reduction: `params`, unless eta is 1/2, in which case eta
// is replaced by 0.51, or, if that is not less than sqrt(delta), by a value closer to 1/2.
pub(crate) fn float_lll_params(params: LllParams) -> LllParams {
    let delta = params.delta();
    if params.eta() != 0.5 {
        return params;
    }
    let mut e = 0.01;
    while e >= 1.0e-9 {
        let eta = 0.5 + e;
        // eta^2 is computed with an error below 2^-54, so this ensures that eta < sqrt(delta).
        if eta * eta + 1.0e-15 < delta {
            return LllParams::new(delta, eta);
        }
        e /= 2.0;
    }
    params
}

// The floating-point strategies of FLINT's `fmpz_lll_wrapper` (with `first` `Plain`) or
// `fmpz_lll_wrapper_with_removal_knapsack` (with `first` `Knapsack`), with removal if `gs_b` is
// given: the L^2 algorithm with double-precision Gram–Schmidt data using `first`, then the
// heuristic strategy, then the multiprecision strategy. Each result is accepted only if it is
// reduced, with removal. Returns `None` if all fail, and otherwise the number of rows kept: with
// removal, the smallest possible.
pub(crate) fn lll_wrapper(
    a: &mut IntegerMatrix,
    mut u: Option<&mut IntegerMatrix>,
    params: LllParams,
    first: L2Strategy,
    gs_b: Option<&Natural>,
) -> Option<usize> {
    for strategy in [first, L2Strategy::Heuristic] {
        let newd = if let Some(bound) = gs_b {
            lll_l2_d_with_removal(a, u.as_deref_mut(), params, strategy, bound).and_then(|newd| {
                is_lll_reduced_with_removal_with_prec(a, params, bound, newd, WRAPPER_PREC)
            })
        } else {
            (lll_l2_d(a, u.as_deref_mut(), params, strategy) && a.is_lll_reduced(params))
                .then_some(a.height)
        };
        if newd.is_some() {
            return newd;
        }
    }
    if let Some(bound) = gs_b {
        lll_mpf_with_removal(a, u, params, bound)
    } else {
        lll_mpf(a, u, params).then_some(a.height)
    }
}

// The precision of the multiprecision test with removal in `lll_wrapper`, as in FLINT.
pub(crate) const WRAPPER_PREC: u64 = 120;

// The number of rows of `a`, a reduced matrix, that are kept: all of them without removal, and
// otherwise the smallest number that can be kept with the bound `gs_b`.
fn rows_kept(a: &IntegerMatrix, params: LllParams, gs_b: Option<&Natural>) -> usize {
    gs_b.map_or(a.height, |bound| {
        lll_removal_newd_exact(&a.elements, a.height, a.width, params, bound, a.height).unwrap()
    })
}

// LLL-reduces the rows of `a` in place, with removal if `gs_b` is given, returning the
// transformation matrix if `transform` is true, and the number of rows kept: all of them without
// removal, and otherwise the smallest number that can be kept.
//
// A matrix that is already reduced is left unchanged. If its elements have more than
// `ULLL_NEW_SIZE` bits, it is reduced, as in FLINT's `fmpz_lll` and `fmpz_lll_with_removal`, by
// ULLL, which reduces copies of it truncated to `ULLL_NEW_SIZE` bits and finishes with the L^2
// algorithm. Otherwise, as in FLINT's `fmpz_lll_wrapper` and `fmpz_lll_wrapper_with_removal`, the
// L^2 algorithm with double-precision Gram–Schmidt data is tried first, then the same with scalar
// products recomputed exactly where they cancel, and then, as in `fmpz_lll_mpf`, with
// multiprecision Gram–Schmidt data of increasing precision; each result is accepted only if it is
// confirmed to be reduced, with removal if `gs_b` is given, with the number of rows kept made as
// small as possible. FLINT uses ULLL for every matrix, but without truncation, ULLL starts with the
// knapsack strategy, which is slower than the plain one on matrices that are not knapsack-like. If
// all fail, the reduction is finished exactly, from the partly reduced matrix, by
// `lll_reduce_exact`, and the number of rows kept is computed exactly.
pub(crate) fn lll_reduce_helper(
    a: &mut IntegerMatrix,
    transform: bool,
    params: LllParams,
    gs_b: Option<&Natural>,
) -> (Option<IntegerMatrix>, usize) {
    let mut u = transform.then(|| IntegerMatrix::identity(u64::exact_from(a.height)));
    // A reduced matrix is left unchanged. The exact test usually fails within the first few rows of
    // a matrix that is not reduced, so the certificate, which does all its work first, is skipped.
    let n = a.width;
    let zeros = leading_zero_rows(&a.elements, a.height, n);
    if is_lll_reduced_exact(&a.elements[zeros * n..], a.height - zeros, n, params) {
        return (u, rows_kept(a, params, gs_b));
    }
    // With eta = 1/2, the size-reduction condition of the L^2 algorithm leaves no room for rounding
    // errors: a mu of exactly +-1/2 can be computed as slightly larger in absolute value, reduced
    // to slightly more than 1/2 with the opposite sign, and so on, until the size reduction is
    // deemed not to converge, at every precision. The floating-point reduction therefore uses a
    // slightly larger eta, and its result is then size-reduced exactly.
    let float_params = float_lll_params(params);
    let max_bits = a
        .elements
        .iter()
        .map(SignificantBits::significant_bits)
        .max()
        .unwrap_or(0);
    let newd = if max_bits > ULLL_NEW_SIZE {
        lll_ulll_core(a, u.as_mut(), ULLL_NEW_SIZE, float_params, gs_b)
    } else {
        lll_wrapper(a, u.as_mut(), float_params, L2Strategy::Plain, gs_b)
    };
    // Size reduction leaves the Gram–Schmidt lengths, and therefore the number of rows to keep,
    // unchanged.
    if let Some(newd) = newd
        && (float_params.eta() == params.eta() || size_reduce_exact(a, u.as_mut(), params, newd))
    {
        return (u, newd);
    }
    let v = lll_reduce_exact(a, transform, params);
    // v transforms the partly reduced matrix, which u gave.
    (u.zip(v).map(|(u, v)| v * u), rows_kept(a, params, gs_b))
}

// LLL-reduces the rows of `a` exactly, returning the transformation matrix if `transform` is true.
// If the rows after the leading zero rows are linearly independent, they are reduced by
// `lll_original`. Otherwise, the rows are first replaced by the nonzero rows of their Hermite
// normal form, a basis of the same lattice, preceded by zero rows.
pub(crate) fn lll_reduce_exact(
    a: &mut IntegerMatrix,
    transform: bool,
    params: LllParams,
) -> Option<IntegerMatrix> {
    let m = a.height;
    let n = a.width;
    let z = leading_zero_rows(&a.elements, m, n);
    let (independent, u) = lll_original_after_zero_rows(a, z, transform, params);
    if independent {
        return u;
    }
    let (h, t) = if transform {
        let (h, t) = (&*a).hermite_normal_form_and_transform();
        (h, Some(t))
    } else {
        ((&*a).hermite_normal_form(), None)
    };
    // The nonzero rows of a Hermite normal form come first.
    let rank = if n == 0 {
        0
    } else {
        h.elements
            .chunks_exact(n)
            .take_while(|row| row.iter().any(|x| *x != 0u32))
            .count()
    };
    let mut basis = IntegerMatrix {
        elements: h.elements[..rank * n].to_vec(),
        height: rank,
        width: n,
    };
    let mut v = transform.then(|| IntegerMatrix::identity(u64::exact_from(rank)));
    assert!(lll_original(&mut basis, v.as_mut(), params));
    let mut elements = vec![Integer::ZERO; (m - rank) * n];
    elements.append(&mut basis.elements);
    a.elements = elements;
    let (t, v) = (t?, v?);
    // The rows of t below the rank give the zero rows; v times the rows above give the basis.
    let top = IntegerMatrix {
        elements: t.elements[..rank * m].to_vec(),
        height: rank,
        width: m,
    };
    let mut elements = t.elements[rank * m..].to_vec();
    elements.extend((v * top).elements);
    Some(IntegerMatrix {
        elements,
        height: m,
        width: m,
    })
}

impl LllReduce for IntegerMatrix {
    type Output = Self;

    /// LLL-reduces the rows of an [`IntegerMatrix`], taking it by value.
    ///
    /// The rows of the result are a $(\delta, \eta)$-LLL-reduced basis of the lattice that the rows
    /// of the input generate, in the sense of [`LllParams`]: they are size-reduced, $|\mu_{ij}|
    /// \leq \eta$, and satisfy Lovász's condition. If the rows are linearly dependent, the result
    /// begins with as many zero rows as the input has rows beyond its rank, followed by such a
    /// basis. The result has the same shape as the input. Its first nonzero row $b$ satisfies
    /// $\lVert b \rVert \leq (\delta - \eta^2)^{-(r - 1)/2} \lambda_1$, where $r$ is the rank and
    /// $\lambda_1$ is the length of a shortest nonzero vector of the lattice.
    ///
    /// A matrix that is already reduced in this sense is returned unchanged. Otherwise, a reduced
    /// basis is not unique, and only the properties above are promised: the basis returned for a
    /// given input may change in future versions.
    ///
    /// # Worst-case complexity
    /// $T(d, n, b) = O(d^4 n b^2 \log (db) \log\log (db))$
    ///
    /// $M(d, n, b) = O(d^2 (d + n) b)$
    ///
    /// where $T$ is time, $M$ is additional memory, $d$ is the height of the matrix, $n$ is its
    /// width, and $b$ is the maximum number of significant bits of its elements. The reduction is
    /// usually much faster: it is first attempted with floating-point Gram–Schmidt data, and the
    /// bound is that of the exact algorithm that finishes it when that fails. If the rows are
    /// linearly dependent and the floating-point attempts fail, the Hermite normal form is computed
    /// first.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::linear_algebra::lll::LllParams;
    /// use malachite_base::num::linear_algebra::traits::LllReduce;
    /// use malachite_nz::integer_matrix::IntegerMatrix;
    ///
    /// let a = IntegerMatrix::from_str("[1, 1, 1; -1, 0, 2; 3, 5, 6]").unwrap();
    /// assert_eq!(
    ///     a.lll_reduce(LllParams::default()).to_string(),
    ///     "[0, 1, 0; 1, 0, 1; -1, 0, 2]"
    /// );
    ///
    /// // Dependent rows give zero rows first.
    /// let a = IntegerMatrix::from_str("[2, 4; 3, 6; 1, 1]").unwrap();
    /// assert_eq!(
    ///     a.lll_reduce(LllParams::default()).to_string(),
    ///     "[0, 0; 0, -1; 1, 0]"
    /// );
    /// ```
    fn lll_reduce(mut self, params: LllParams) -> Self {
        lll_reduce_helper(&mut self, false, params, None);
        self
    }
}

impl LllReduce for &IntegerMatrix {
    type Output = IntegerMatrix;

    /// LLL-reduces the rows of an [`IntegerMatrix`], taking it by reference.
    ///
    /// The rows of the result are a $(\delta, \eta)$-LLL-reduced basis of the lattice that the rows
    /// of the input generate, in the sense of [`LllParams`]: they are size-reduced, $|\mu_{ij}|
    /// \leq \eta$, and satisfy Lovász's condition. If the rows are linearly dependent, the result
    /// begins with as many zero rows as the input has rows beyond its rank, followed by such a
    /// basis. The result has the same shape as the input. Its first nonzero row $b$ satisfies
    /// $\lVert b \rVert \leq (\delta - \eta^2)^{-(r - 1)/2} \lambda_1$, where $r$ is the rank and
    /// $\lambda_1$ is the length of a shortest nonzero vector of the lattice.
    ///
    /// A matrix that is already reduced in this sense is returned unchanged. Otherwise, a reduced
    /// basis is not unique, and only the properties above are promised: the basis returned for a
    /// given input may change in future versions.
    ///
    /// # Worst-case complexity
    /// $T(d, n, b) = O(d^4 n b^2 \log (db) \log\log (db))$
    ///
    /// $M(d, n, b) = O(d^2 (d + n) b)$
    ///
    /// where $T$ is time, $M$ is additional memory, $d$ is the height of the matrix, $n$ is its
    /// width, and $b$ is the maximum number of significant bits of its elements. The reduction is
    /// usually much faster: it is first attempted with floating-point Gram–Schmidt data, and the
    /// bound is that of the exact algorithm that finishes it when that fails. If the rows are
    /// linearly dependent and the floating-point attempts fail, the Hermite normal form is computed
    /// first.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::linear_algebra::lll::LllParams;
    /// use malachite_base::num::linear_algebra::traits::LllReduce;
    /// use malachite_nz::integer_matrix::IntegerMatrix;
    ///
    /// let a = IntegerMatrix::from_str("[1, 1, 1; -1, 0, 2; 3, 5, 6]").unwrap();
    /// assert_eq!(
    ///     (&a).lll_reduce(LllParams::default()).to_string(),
    ///     "[0, 1, 0; 1, 0, 1; -1, 0, 2]"
    /// );
    ///
    /// // Dependent rows give zero rows first.
    /// let a = IntegerMatrix::from_str("[2, 4; 3, 6; 1, 1]").unwrap();
    /// assert_eq!(
    ///     (&a).lll_reduce(LllParams::default()).to_string(),
    ///     "[0, 0; 0, -1; 1, 0]"
    /// );
    /// ```
    #[inline]
    fn lll_reduce(self, params: LllParams) -> IntegerMatrix {
        self.clone().lll_reduce(params)
    }
}

impl LllReduceAssign for IntegerMatrix {
    /// LLL-reduces the rows of an [`IntegerMatrix`] in place.
    ///
    /// See [`lll_reduce`](LllReduce::lll_reduce) for what the result is.
    ///
    /// # Worst-case complexity
    /// $T(d, n, b) = O(d^4 n b^2 \log (db) \log\log (db))$
    ///
    /// $M(d, n, b) = O(d^2 (d + n) b)$
    ///
    /// where $T$ is time, $M$ is additional memory, $d$ is the height of the matrix, $n$ is its
    /// width, and $b$ is the maximum number of significant bits of its elements. The reduction is
    /// usually much faster: it is first attempted with floating-point Gram–Schmidt data, and the
    /// bound is that of the exact algorithm that finishes it when that fails. If the rows are
    /// linearly dependent and the floating-point attempts fail, the Hermite normal form is computed
    /// first.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::linear_algebra::lll::LllParams;
    /// use malachite_base::num::linear_algebra::traits::LllReduceAssign;
    /// use malachite_nz::integer_matrix::IntegerMatrix;
    ///
    /// let mut a = IntegerMatrix::from_str("[1, 1, 1; -1, 0, 2; 3, 5, 6]").unwrap();
    /// a.lll_reduce_assign(LllParams::default());
    /// assert_eq!(a.to_string(), "[0, 1, 0; 1, 0, 1; -1, 0, 2]");
    /// ```
    #[inline]
    fn lll_reduce_assign(&mut self, params: LllParams) {
        lll_reduce_helper(self, false, params, None);
    }
}
