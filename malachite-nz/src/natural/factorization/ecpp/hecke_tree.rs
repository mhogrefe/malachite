// Copyright © 2026 Mikhail Hogrefe
//
// Uses code adopted from the FLINT Library.
//
//      Copyright © 2026 Fredrik Johansson
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::gaussian_integer::GaussianInteger;
use crate::natural::factorization::ecpp::complex_poly::{
    ComplexPolynomial, complex_poly_add, complex_poly_mul,
};
use alloc::vec::Vec;

// For the values ys[lo..hi] and the vectors cs[j][lo..hi], j < cs.len(): the polynomial V = prod_k
// (x - y_k) and the Lagrange numerators W_j = sum_k c_{j, k} prod_{l != k} (x - y_l), at precision
// p, by a subproduct tree: for a split S = S1 u S2, V = V1 V2 and W = W1 V2 + W2 V1. Products only,
// so the errors stay small (synthetic division by x - y_k loses a number of bits proportional to
// the height at each step).
//
// Requires lo < hi <= ys.len() and hi <= cs[j].len() for each j; panics otherwise. With k = hi -
// lo, c = cs.len(), and w the size of the coefficients of V, the time is O((c + 1) M(k w) log k)
// and the memory O((c + 1) k w).
//
// This is equivalent to `_hecke_tree` from `ecpp/tower.c`, FLINT 3.7.0-dev.
pub fn hecke_tree(
    ys: &[GaussianInteger],
    cs: &[Vec<GaussianInteger>],
    lo: usize,
    hi: usize,
    p: u64,
) -> (ComplexPolynomial, Vec<ComplexPolynomial>) {
    assert!(lo < hi);
    if hi - lo == 1 {
        let v = ComplexPolynomial::x_minus(&ys[lo], p);
        let ws = cs
            .iter()
            .map(|c| ComplexPolynomial::constant(&c[lo]))
            .collect();
        (v, ws)
    } else {
        let mid = lo + ((hi - lo) >> 1);
        let (v1, ws1) = hecke_tree(ys, cs, lo, mid, p);
        let (v2, ws2) = hecke_tree(ys, cs, mid, hi, p);
        let v = complex_poly_mul(&v1, &v2, p);
        let ws = ws1
            .iter()
            .zip(ws2.iter())
            .map(|(w1, w2)| {
                complex_poly_add(&complex_poly_mul(w1, &v2, p), &complex_poly_mul(w2, &v1, p))
            })
            .collect();
        (v, ws)
    }
}
