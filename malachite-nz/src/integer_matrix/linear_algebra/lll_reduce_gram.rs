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

use crate::integer_matrix::IntegerMatrix;
use crate::integer_matrix::linear_algebra::is_lll_reduced::is_lll_reduced_exact_input;
use crate::integer_matrix::linear_algebra::is_lll_reduced_gram::{
    assert_gram, gram_tail, is_lll_reduced_gram_with_prec, leading_zero_gram_rows,
};
use crate::integer_matrix::linear_algebra::is_lll_reduced_gram_with_removal::*;
use crate::integer_matrix::linear_algebra::lll_reduce::{
    LllInput, WRAPPER_PREC, float_lll_params, lll_original_gram, size_reduce_gram_exact,
};
use crate::integer_matrix::linear_algebra::lll_reduce_l2_gram::lll_l2_gram_d;
use crate::integer_matrix::linear_algebra::lll_reduce_l2_mpf_gram::lll_l2_mpf_gram;
use crate::natural::Natural;
use malachite_base::matrix::Matrix;
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::factorization::checked_next_prime::U64_MAX_PRIME;
use malachite_base::num::linear_algebra::lll::LllParams;
use malachite_base::num::linear_algebra::traits::{
    HermiteNormalFormAndTransform, IsLllReducedGram, LllReduceGram, LllReduceGramAssign, ModRank,
    Rank,
};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::num::modular::traits::Mod;

// U G U^T.
fn congruence(u: &IntegerMatrix, g: &IntegerMatrix) -> IntegerMatrix {
    (u * g) * u.transpose()
}

// The block-diagonal matrix whose blocks are the `z` by `z` identity matrix and `v`.
fn embed(v: IntegerMatrix, z: usize) -> IntegerMatrix {
    if z == 0 {
        return v;
    }
    let m = v.height;
    let d = z + m;
    let mut u = IntegerMatrix::identity(u64::exact_from(d));
    for (i, row) in v.elements.chunks_exact(m.max(1)).enumerate().take(m) {
        u.elements[(z + i) * d + z..(z + i + 1) * d].clone_from_slice(row);
    }
    u
}

// The number of vectors of the reduced basis whose Gram matrix is `g` that are kept: all of them
// without removal, and otherwise the smallest number that can be kept with the bound `gs_b`.
fn gram_rows_kept(g: &IntegerMatrix, params: LllParams, gs_b: Option<&Natural>) -> usize {
    gs_b.map_or(g.height, |bound| {
        gram_removal_newd_exact(&g.elements, g.height, params, bound, g.height).unwrap()
    })
}

// Restores `g` and `u` to the saved values, after a failed reduction that may have left them
// inconsistent.
fn restore(
    g: &mut IntegerMatrix,
    u: Option<&mut IntegerMatrix>,
    saved_g: IntegerMatrix,
    saved_u: Option<IntegerMatrix>,
) {
    *g = saved_g;
    if let (Some(u), Some(saved_u)) = (u, saved_u) {
        *u = saved_u;
    }
}

// Reduces the basis whose Gram matrix is `g` by the multiprecision L^2 algorithm with increasing
// precision, applying the same row operations to `u`, until the result is reduced, with removal if
// `gs_b` is given. Returns `None` if it gives up, leaving `g` the Gram matrix of a basis obtained
// from the original one by the operations applied to `u`, and otherwise the number of vectors kept:
// all of them, without removal. It gives up, as `lll_mpf` does for a basis, if the vectors after
// the leading zero vectors are linearly dependent or if the precision exceeds the size of the
// integers that the exact algorithm would use. A failed run is undone, since it may leave `g`
// inconsistent with `u`.
//
// This is equivalent to `fmpz_lll_mpf_with_removal` from `fmpz_lll/lll_mpf.c`, FLINT 3.7.0-dev, for
// a Gram matrix, with these differences, and those of `lll_mpf`: each run starts from the result of
// the last successful run rather than from the result of the last run.
crate_test_fn! {
lll_mpf_gram(
    g: &mut IntegerMatrix,
    mut u: Option<&mut IntegerMatrix>,
    params: LllParams,
    gs_b: Option<&Natural>,
) -> Option<usize> {
    let d = g.height;
    let zeros = leading_zero_gram_rows(&g.elements, d);
    let m = d - zeros;
    let tail = IntegerMatrix {
        elements: gram_tail(&g.elements, d, zeros),
        height: m,
        width: m,
    };
    // The rank modulo a prime is at most the rank, so the exact rank is only needed when the rank
    // modulo the prime is deficient.
    let full = u64::exact_from(m);
    if (&tail).mod_op(U64_MAX_PRIME).mod_rank(U64_MAX_PRIME) < full && tail.rank() < full {
        return None;
    }
    // By Hadamard's inequality, the leading principal minors of a positive semidefinite matrix have
    // at most d b bits, where b is the maximum number of bits of the diagonal elements.
    let max_bits = (0..d)
        .map(|i| g.elements[i * d + i].significant_bits())
        .max()
        .unwrap_or(0);
    let max_prec = u64::exact_from(d) * max_bits + 64;
    let mut prec = 0;
    let mut loops = 0;
    loop {
        if loops < 20 {
            prec += 64;
        } else {
            prec <<= 1;
        }
        let saved_g = g.clone();
        let saved_u = u.as_deref().cloned();
        let result = lll_l2_mpf_gram(g, u.as_deref_mut(), params, prec, gs_b);
        loops += 1;
        let newd = match (result, gs_b) {
            (Some(_), None) => is_lll_reduced_gram_with_prec(g, params, prec).then_some(d),
            (Some(newd), Some(bound)) => {
                is_lll_reduced_gram_with_removal_with_prec(g, params, bound, newd, prec)
            }
            (None, _) => {
                restore(g, u.as_deref_mut(), saved_g, saved_u);
                None
            }
        };
        if newd.is_some() {
            return newd;
        }
        if prec > max_prec {
            return None;
        }
    }
}}

// The floating-point strategies of FLINT's `fmpz_lll_wrapper_with_removal_knapsack` for a Gram
// matrix, with removal if `gs_b` is given: the L^2 algorithm with double-precision Gram–Schmidt
// data, then the multiprecision strategy. Each result is accepted only if it is reduced, with
// removal. Returns `None` if both fail, leaving `g` the Gram matrix of a basis obtained from the
// original one by the operations applied to `u`, and otherwise the number of vectors kept: with
// removal, the smallest possible. Unlike FLINT, a failed double-precision run is undone before the
// multiprecision strategy starts, since it may leave `g` inconsistent with `u`.
crate_test_fn! {
lll_gram_wrapper(
    g: &mut IntegerMatrix,
    mut u: Option<&mut IntegerMatrix>,
    params: LllParams,
    gs_b: Option<&Natural>,
) -> Option<usize> {
    let saved_g = g.clone();
    let saved_u = u.as_deref().cloned();
    if let Some(newd) = lll_l2_gram_d(g, u.as_deref_mut(), params, gs_b) {
        let newd = if let Some(bound) = gs_b {
            is_lll_reduced_gram_with_removal_with_prec(g, params, bound, newd, WRAPPER_PREC)
        } else {
            g.is_lll_reduced_gram(params).then_some(newd)
        };
        if newd.is_some() {
            return newd;
        }
    } else {
        restore(g, u.as_deref_mut(), saved_g, saved_u);
    }
    lll_mpf_gram(g, u, params, gs_b)
}}

// LLL-reduces the basis whose Gram matrix is `g` exactly, replacing `g` by the Gram matrix of the
// reduced basis and returning the transformation matrix. If the vectors after the leading zero
// vectors are linearly independent, they are reduced by `lll_original_gram`. Otherwise, the
// transformation matrix T of the Hermite normal form H of `g` is used: since G x = 0 exactly when
// the vectors combined with the coefficients x sum to zero, the rows of T that give zero rows of H
// are a basis of the relations between the vectors, which give the zero vectors of the result, and
// the other rows give a basis of the lattice, which is then reduced. Panics if it finds that `g` is
// not positive semidefinite.
fn lll_reduce_gram_exact(g: &mut IntegerMatrix, params: LllParams) -> IntegerMatrix {
    let d = g.height;
    let zeros = leading_zero_gram_rows(&g.elements, d);
    let m = d - zeros;
    let mut v = IntegerMatrix::identity(u64::exact_from(m));
    let u = if lll_original_gram(&gram_tail(&g.elements, d, zeros), m, &mut v, params) {
        embed(v, zeros)
    } else {
        let (h, t) = (&*g).hermite_normal_form_and_transform();
        // The nonzero rows of a Hermite normal form come first.
        let rank = h
            .elements
            .chunks_exact(d)
            .take_while(|row| row.iter().any(|x| *x != 0u32))
            .count();
        let top = IntegerMatrix {
            elements: t.elements[..rank * d].to_vec(),
            height: rank,
            width: d,
        };
        let mut v = IntegerMatrix::identity(u64::exact_from(rank));
        assert!(
            lll_original_gram(&congruence(&top, g).elements, rank, &mut v, params),
            "the Gram matrix must be positive semidefinite"
        );
        let mut elements = t.elements[rank * d..].to_vec();
        elements.extend((v * top).elements);
        IntegerMatrix {
            elements,
            height: d,
            width: d,
        }
    };
    *g = congruence(&u, g);
    u
}

// LLL-reduces the basis whose Gram matrix is `g`, replacing `g` by the Gram matrix of the reduced
// basis, with removal if `gs_b` is given, returning the transformation matrix if `transform` is
// true, and the number of vectors kept: all of them without removal, and otherwise the smallest
// number that can be kept. Panics if `g` is not square or not symmetric.
//
// A Gram matrix that is already reduced is left unchanged. Otherwise, as in FLINT's `fmpz_lll` for
// a Gram matrix, the L^2 algorithm with double-precision Gram–Schmidt data is tried first, then
// with multiprecision Gram–Schmidt data of increasing precision; each result is accepted only if
// it is confirmed to be reduced, with removal if `gs_b` is given, with the number of vectors kept
// made as small as possible. If both fail, the reduction is finished exactly, from the partly
// reduced matrix, by `lll_reduce_gram_exact`, and the number of vectors kept is computed exactly.
// With eta = 1/2, the floating-point reduction uses a slightly larger eta, as it does for a basis,
// and its result is then size-reduced exactly.
pub(crate) fn lll_reduce_gram_helper(
    g: &mut IntegerMatrix,
    transform: bool,
    params: LllParams,
    gs_b: Option<&Natural>,
) -> (Option<IntegerMatrix>, usize) {
    assert_gram(g);
    let d = g.height;
    let mut u = transform.then(|| IntegerMatrix::identity(u64::exact_from(d)));
    let zeros = leading_zero_gram_rows(&g.elements, d);
    let tail = gram_tail(&g.elements, d, zeros);
    if is_lll_reduced_exact_input(LllInput::Gram(&tail), d - zeros, params) {
        return (u, gram_rows_kept(g, params, gs_b));
    }
    let float_params = float_lll_params(params);
    if let Some(newd) = lll_gram_wrapper(g, u.as_mut(), float_params, gs_b) {
        if float_params.eta() == params.eta() {
            return (u, newd);
        }
        // Size reduction leaves the Gram–Schmidt lengths, and therefore the number of vectors to
        // keep, unchanged.
        let zeros = leading_zero_gram_rows(&g.elements, d);
        let m = d - zeros;
        let mut v = IntegerMatrix::identity(u64::exact_from(m));
        let lovasz = size_reduce_gram_exact(
            &gram_tail(&g.elements, d, zeros),
            m,
            &mut v,
            params,
            newd - zeros,
        );
        let w = embed(v, zeros);
        *g = congruence(&w, g);
        u = u.map(|u| &w * &u);
        if lovasz {
            return (u, newd);
        }
    }
    let v = lll_reduce_gram_exact(g, params);
    (u.map(|u| &v * &u), gram_rows_kept(g, params, gs_b))
}

impl LllReduceGram for IntegerMatrix {
    type Output = Self;

    /// LLL-reduces a basis given by its Gram matrix, an [`IntegerMatrix`], taking it by value.
    ///
    /// The matrix $G$ must be the Gram matrix $BB^T$ of some basis $B$, given by its rows: it must
    /// be symmetric and positive semidefinite. $B$ itself is not needed. The result is the Gram
    /// matrix of a $(\delta, \eta)$-LLL-reduced basis of the lattice that the rows of $B$ generate,
    /// in the sense of [`LllParams`], preceded by zero vectors if the rows of $B$ are linearly
    /// dependent: it is $UGU^T$ for a unimodular matrix $U$ such that the rows of $UB$ have the
    /// properties that
    /// [`lll_reduce`](malachite_base::num::linear_algebra::traits::LllReduce::lll_reduce) promises.
    /// The number of leading zero vectors, that is, of leading zero diagonal elements, is the
    /// height of $G$ minus its rank.
    ///
    /// A Gram matrix that is already reduced in this sense is returned unchanged. Otherwise, a
    /// reduced basis is not unique, and only the properties above are promised: the result for a
    /// given input may change in future versions.
    ///
    /// # Worst-case complexity
    /// $T(d, b) = O(d^4 b^2 \log (db) \log\log (db))$
    ///
    /// $M(d, b) = O(d^3 b)$
    ///
    /// where $T$ is time, $M$ is additional memory, $d$ is the height of the matrix, and $b$ is the
    /// maximum number of significant bits of its elements. The reduction is usually much faster: it
    /// is first attempted with floating-point Gram–Schmidt data, and the bound is that of the
    /// exact algorithm that finishes it when that fails. If the vectors are linearly dependent and
    /// the floating-point attempts fail, the Hermite normal form of the matrix is computed first.
    ///
    /// # Panics
    /// Panics if the matrix is not square or not symmetric. If it is symmetric but not positive
    /// semidefinite, the result is unspecified, and the function may panic.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::linear_algebra::lll::LllParams;
    /// use malachite_base::num::linear_algebra::traits::LllReduceGram;
    /// use malachite_nz::integer_matrix::IntegerMatrix;
    ///
    /// // The Gram matrix of the basis [1, 1, 1; -1, 0, 2; 3, 5, 6].
    /// let g = IntegerMatrix::from_str("[3, 1, 14; 1, 5, 9; 14, 9, 70]").unwrap();
    /// assert_eq!(
    ///     g.lll_reduce_gram(LllParams::default()).to_string(),
    ///     "[1, 0, 0; 0, 2, 1; 0, 1, 5]"
    /// );
    ///
    /// // Dependent vectors give zero vectors first: the Gram matrix of [2, 4; 3, 6; 1, 1].
    /// let g = IntegerMatrix::from_str("[20, 30, 6; 30, 45, 9; 6, 9, 2]").unwrap();
    /// assert_eq!(
    ///     g.lll_reduce_gram(LllParams::default()).to_string(),
    ///     "[0, 0, 0; 0, 1, 0; 0, 0, 1]"
    /// );
    /// ```
    fn lll_reduce_gram(mut self, params: LllParams) -> Self {
        lll_reduce_gram_helper(&mut self, false, params, None);
        self
    }
}

impl LllReduceGram for &IntegerMatrix {
    type Output = IntegerMatrix;

    /// LLL-reduces a basis given by its Gram matrix, an [`IntegerMatrix`], taking it by reference.
    ///
    /// The matrix $G$ must be the Gram matrix $BB^T$ of some basis $B$, given by its rows: it must
    /// be symmetric and positive semidefinite. $B$ itself is not needed. The result is the Gram
    /// matrix of a $(\delta, \eta)$-LLL-reduced basis of the lattice that the rows of $B$ generate,
    /// in the sense of [`LllParams`], preceded by zero vectors if the rows of $B$ are linearly
    /// dependent: it is $UGU^T$ for a unimodular matrix $U$ such that the rows of $UB$ have the
    /// properties that
    /// [`lll_reduce`](malachite_base::num::linear_algebra::traits::LllReduce::lll_reduce) promises.
    /// The number of leading zero vectors, that is, of leading zero diagonal elements, is the
    /// height of $G$ minus its rank.
    ///
    /// A Gram matrix that is already reduced in this sense is returned unchanged. Otherwise, a
    /// reduced basis is not unique, and only the properties above are promised: the result for a
    /// given input may change in future versions.
    ///
    /// # Worst-case complexity
    /// $T(d, b) = O(d^4 b^2 \log (db) \log\log (db))$
    ///
    /// $M(d, b) = O(d^3 b)$
    ///
    /// where $T$ is time, $M$ is additional memory, $d$ is the height of the matrix, and $b$ is the
    /// maximum number of significant bits of its elements. The reduction is usually much faster: it
    /// is first attempted with floating-point Gram–Schmidt data, and the bound is that of the
    /// exact algorithm that finishes it when that fails. If the vectors are linearly dependent and
    /// the floating-point attempts fail, the Hermite normal form of the matrix is computed first.
    ///
    /// # Panics
    /// Panics if the matrix is not square or not symmetric. If it is symmetric but not positive
    /// semidefinite, the result is unspecified, and the function may panic.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::linear_algebra::lll::LllParams;
    /// use malachite_base::num::linear_algebra::traits::LllReduceGram;
    /// use malachite_nz::integer_matrix::IntegerMatrix;
    ///
    /// // The Gram matrix of the basis [1, 1, 1; -1, 0, 2; 3, 5, 6].
    /// let g = IntegerMatrix::from_str("[3, 1, 14; 1, 5, 9; 14, 9, 70]").unwrap();
    /// assert_eq!(
    ///     (&g).lll_reduce_gram(LllParams::default()).to_string(),
    ///     "[1, 0, 0; 0, 2, 1; 0, 1, 5]"
    /// );
    ///
    /// // Dependent vectors give zero vectors first: the Gram matrix of [2, 4; 3, 6; 1, 1].
    /// let g = IntegerMatrix::from_str("[20, 30, 6; 30, 45, 9; 6, 9, 2]").unwrap();
    /// assert_eq!(
    ///     (&g).lll_reduce_gram(LllParams::default()).to_string(),
    ///     "[0, 0, 0; 0, 1, 0; 0, 0, 1]"
    /// );
    /// ```
    #[inline]
    fn lll_reduce_gram(self, params: LllParams) -> IntegerMatrix {
        self.clone().lll_reduce_gram(params)
    }
}

impl LllReduceGramAssign for IntegerMatrix {
    /// LLL-reduces a basis given by its Gram matrix, an [`IntegerMatrix`], in place.
    ///
    /// See [`lll_reduce_gram`](LllReduceGram::lll_reduce_gram) for what the result is.
    ///
    /// # Worst-case complexity
    /// $T(d, b) = O(d^4 b^2 \log (db) \log\log (db))$
    ///
    /// $M(d, b) = O(d^3 b)$
    ///
    /// where $T$ is time, $M$ is additional memory, $d$ is the height of the matrix, and $b$ is the
    /// maximum number of significant bits of its elements. The reduction is usually much faster: it
    /// is first attempted with floating-point Gram–Schmidt data, and the bound is that of the
    /// exact algorithm that finishes it when that fails. If the vectors are linearly dependent and
    /// the floating-point attempts fail, the Hermite normal form of the matrix is computed first.
    ///
    /// # Panics
    /// Panics if the matrix is not square or not symmetric. If it is symmetric but not positive
    /// semidefinite, the result is unspecified, and the function may panic.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::linear_algebra::lll::LllParams;
    /// use malachite_base::num::linear_algebra::traits::LllReduceGramAssign;
    /// use malachite_nz::integer_matrix::IntegerMatrix;
    ///
    /// // The Gram matrix of the basis [1, 1, 1; -1, 0, 2; 3, 5, 6].
    /// let mut g = IntegerMatrix::from_str("[3, 1, 14; 1, 5, 9; 14, 9, 70]").unwrap();
    /// g.lll_reduce_gram_assign(LllParams::default());
    /// assert_eq!(g.to_string(), "[1, 0, 0; 0, 2, 1; 0, 1, 5]");
    /// ```
    #[inline]
    fn lll_reduce_gram_assign(&mut self, params: LllParams) {
        lll_reduce_gram_helper(self, false, params, None);
    }
}
