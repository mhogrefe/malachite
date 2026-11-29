// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::gaussian_integer::GaussianInteger;
use crate::natural::factorization::ecpp::eta::{eta_sums_q_and_q_squared, form_c, reduce_form};
use crate::natural::factorization::ecpp::fixed::{
    complex_div, complex_mul, complex_one, complex_pow, complex_set_prec, complex_square,
};
use crate::natural::factorization::ecpp::fixed_exp::{cm_exp, cm_exp_bits};
use crate::natural::factorization::ecpp::fixed_pi::PiCache;

const GUARD_BITS: u64 = 32;

// j(tau) at precision p, for tau = (-b + sqrt(d)) / (2a), where (a, b, (b^2 - d) / (4a)) is a
// positive definite form.
//
// j is invariant under SL_2(Z), so the form is reduced first. With q = exp(2 pi i tau) and h =
// (eta(tau) / eta(2 tau))^24 = r^24 / q, where r = P(q) / P(q^2) and P(q) = sum_n (-1)^n
// q^(n (3n - 1) / 2), j = (h + 256)^3 / h^2 = (r^24 + 256 q)^3 / (r^48 q). In the fundamental
// domain |q| < 0.005 and r is close to 1, so only the factor 1 / q, which is computed directly, is
// large, and the rest needs log2 |1 / q| guard bits.
//
// The result is within about one unit in the last place. The cost is O(sqrt(w) M(w)), where w = p +
// log2 |1 / q| + 32 and log2 |1 / q| is about 4.53 sqrt(|d|) / a for the reduced form: about 2
// sqrt(2 w / 7) multiplications for the two series, which share their powers of q, and O(w^(1/3))
// for the one exponential (1 / q; q is its reciprocal).
//
// Panics if a <= 0, d >= 0, or (b^2 - d) / (4a) is not an integer.
//
// FLINT's `acb_modular_j` computes j from theta constants instead; the values agree.
#[inline]
pub fn j_invariant(a: i64, b: i64, d: i64, p: u64) -> GaussianInteger {
    j_invariant_with_pi_cache(a, b, d, p, &mut PiCache::default())
}

// `j_invariant`, with pi from `pi`.
pub fn j_invariant_with_pi_cache(
    a: i64,
    b: i64,
    d: i64,
    p: u64,
    pi: &mut PiCache,
) -> GaussianInteger {
    assert!(a > 0 && d < 0);
    let (a, b, _, _) = reduce_form(a, b, form_c(a, b, d));
    // 1 / q, at absolute precision p + 32, which is relative precision p + 32 + log2 |1 / q|; then
    // q, at absolute precision p + log2 |1 / q| + 32, as its reciprocal, which is cheaper than a
    // second exponential
    let w_inv_q = p + GUARD_BITS;
    let inv_q = cm_exp(a, b, d, -1, 1, w_inv_q, pi);
    let w = p + cm_exp_bits(a, d, -1, 1) + GUARD_BITS;
    let q = complex_div(&complex_one(w_inv_q), &inv_q, w);
    let (pq, pq2) = eta_sums_q_and_q_squared(&q, w);
    let r = complex_div(&pq, &pq2, w);
    let r24 = complex_pow(&r, 24, w);
    let u = &r24 + (&q << 8u32);
    let v = complex_div(&complex_pow(&u, 3, w), &complex_square(&r24, w), w);
    complex_set_prec(&complex_mul(&v, &inv_q, w), w_inv_q, p)
}
