// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::gaussian_integer::GaussianInteger;
use crate::integer::Integer;
use crate::natural::factorization::ecpp::eta::{form_c, reduce_form};
use crate::natural::factorization::ecpp::fixed::{complex_div, real_shr_round};
use crate::natural::factorization::ecpp::fixed_exp::{
    cm_exp_argument, cm_exp_bits, exp_pi_i_rational,
};
use crate::natural::factorization::ecpp::fixed_limbs::j_parts;
use crate::natural::factorization::ecpp::fixed_pi::PiCache;
use malachite_base::num::arithmetic::traits::{DivRound, SubMul};
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::rounding_modes::RoundingMode::*;

const GUARD_BITS: u64 = 32;

// The extra bits of log(2) in the reduction of the exponent of 1 / q; the multiple k of log(2) is
// below 2^REDUCTION_BITS.
const REDUCTION_BITS: u64 = 32;

// j(tau) at precision p, for tau = (-b + sqrt(d)) / (2a), where (a, b, (b^2 - d) / (4a)) is a
// positive definite form.
//
// j is invariant under SL_2(Z), so the form is reduced first. With q = exp(2 pi i tau) and h =
// (eta(tau) / eta(2 tau))^24 = r^24 / q, where r = P(q) / P(q^2) and P(q) = sum_n (-1)^n
// q^(n (3n - 1) / 2), j = (h + 256)^3 / h^2 = (r^24 + 256 q)^3 / (r^48 q) = N / (D q), where N =
// (P(q)^24 + 256 q P(q^2)^24)^3 and D = P(q^2)^24 P(q)^48. In the fundamental domain |q| < 0.005
// and P(q) and P(q^2) are close to 1. With q = exp(z), -Re z = k log(2) + t, and Im z = pi j / 24 +
// r, q = 2^-k u for u = exp(-t) exp(i r) exp(pi i j / 24), which is about 1 in absolute value, and
// j = 2^k N / (D u): N and D u are computed in fixed point (`j_parts`), with log2 |1 / q| guard
// bits, and one division gives j.
//
// The result is within about one unit in the last place. The cost is O(sqrt(w) M(w)), where w = p +
// log2 |1 / q| + 32 and log2 |1 / q| is about 4.53 sqrt(|d|) / a for the reduced form: about 2
// sqrt(2 w / 7) multiplications for the two series, which share their powers of q, and O(w^(1/3))
// for the exponential q.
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
    // N and D u at precision p + log2 |1 / q| + 32, which is about log2 |j| + p + 32
    let w = p + cm_exp_bits(a, d, -1, 1) + GUARD_BITS;
    let (z, wz) = cm_exp_argument(a, b, d, 1, 1, w, pi);
    // -Re z = k log(2) + t, with log(2) to REDUCTION_BITS more bits, as k < 2^REDUCTION_BITS
    let ln_2 = pi.ln_2(wz + REDUCTION_BITS);
    let x = -&z.real << REDUCTION_BITS;
    let k = (&x).div_round(&ln_2, Floor).0;
    let t = real_shr_round(&x.sub_mul(&k, &ln_2), REDUCTION_BITS);
    let k = u64::exact_from(&k);
    // Im z = pi j / 24 + r, with |r| <= pi / 48
    let pi_wz = pi.get(wz);
    const TWENTY_FOUR: Integer = Integer::const_from_unsigned(24);
    let j = (&z.imaginary * TWENTY_FOUR).div_round(&pi_wz, Nearest).0;
    let r = &z.imaginary - (&pi_wz * &j).div_round(TWENTY_FOUR, Nearest).0;
    let root = exp_pi_i_rational(i64::exact_from(&j), 24, wz, pi);
    let (numerator, denominator) = j_parts(&t, &r, &root, k, wz, w, pi);
    complex_div(&numerator, &denominator, p + k)
}
