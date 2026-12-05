// Copyright © 2026 Mikhail Hogrefe
//
// Uses code adopted from the FLINT Library.
//
//      Copyright © 2014 Fredrik Johansson
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

// The Dedekind eta function at CM points tau = (-b + sqrt(d)) / (2a), the roots in the upper half
// plane of the positive definite forms (a, b, c) of discriminant d = b^2 - 4ac < 0. Every point at
// which the ECPP prover evaluates eta or j is of this kind, so the reduction to the fundamental
// domain is done exactly, on the form, rather than numerically on tau.

use crate::gaussian_integer::GaussianInteger;
use crate::integer::Integer;
use crate::natural::factorization::ecpp::fixed::{
    complex_div, complex_mul, complex_one, complex_set_prec, complex_sqrt, complex_square,
    real_sqrt,
};
use crate::natural::factorization::ecpp::fixed_exp::{cm_exp_argument, exp_pi_i_rational};
use crate::natural::factorization::ecpp::fixed_limbs::eta_reduced;
use crate::natural::factorization::ecpp::fixed_pi::PiCache;
use alloc::vec;
use alloc::vec::Vec;
use malachite_base::num::arithmetic::traits::{AbsAssign, DivRound, Parity};
use malachite_base::num::basic::traits::Zero;
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::num::modular::traits::DivisibleBy;
use malachite_base::num::number_theory::traits::JacobiSymbol;
use malachite_base::rounding_modes::RoundingMode::*;

const GUARD_BITS: u64 = 32;

// The c of the form (a, b, c) of discriminant d = b^2 - 4ac. Panics if there is no such form.
pub fn form_c(a: i64, b: i64, d: i64) -> i64 {
    let c = (b * b - d) / (a << 2);
    assert_eq!(b * b - ((a * c) << 2), d);
    c
}

// An element [[m0, m1], [m2, m3]] of SL_2(Z), acting on tau as (m0 tau + m1) / (m2 tau + m3).
pub type Sl2z = [i64; 4];

// Reduces the positive definite form (a, b, c), returning the reduced form, |b| <= a <= c with b >=
// 0 when |b| = a or a = c, and the matrix g with tau' = g tau for the roots tau, tau' of the two
// forms. The matrix is normalized as in FLINT's psl2z: c > 0, or c = 0 and d > 0.
//
// The arithmetic is in i64, which the callers keep from overflowing: c never grows during the
// reduction, and b ends in (-a, a], so a, |b|, and c below 2^28 suffice for every function here
// (the prover's discriminants are below 2^25 in absolute value). Panics if a <= 0.
pub fn reduce_form(mut a: i64, mut b: i64, mut c: i64) -> (i64, i64, i64, Sl2z) {
    let mut g: Sl2z = [1, 0, 0, 1];
    loop {
        // tau + k has the form (a, b - 2ak, ...); choose k with b - 2ak in (-a, a]
        let k = (b - a).div_round(a << 1, Ceiling).0;
        if k != 0 {
            let d = b * b - ((a * c) << 2);
            b -= (a * k) << 1;
            c = form_c(a, b, d);
            g = [g[0] + k * g[2], g[1] + k * g[3], g[2], g[3]];
        }
        if a > c || (a == c && b < 0) {
            // -1 / tau has the form (c, -b, a)
            (a, b, c) = (c, -b, a);
            g = [-g[2], -g[3], g[0], g[1]];
        } else {
            break;
        }
    }
    if (g[2], g[3]) < (0, 0) {
        g = [-g[0], -g[1], -g[2], -g[3]];
    }
    (a, b, c, g)
}

// The Jacobi symbol (a / b), with (a / 1) = 1 and (a / -b) = (a / b), for odd b.
fn kronecker_1(a: i64, mut b: i64) -> i8 {
    b.abs_assign();
    if b == 1 { 1 } else { a.jacobi_symbol(b) }
}

// The integer r in [0, 24) with eta(g tau) = exp(pi i r / 12) sqrt(c tau + d) eta(tau) for g = [[a,
// b], [c, d]] in normal form.
//
// This is equivalent to `acb_modular_epsilon_arg` from `acb_modular/epsilon_arg.c`, FLINT
// 3.7.0-dev.
pub fn epsilon_arg(g: &Sl2z) -> u32 {
    let [a, b, c, d] = *g;
    if c == 0 {
        return u32::exact_from(b.rem_euclid(24));
    }
    let aa = a.rem_euclid(24);
    let bb = b.rem_euclid(24);
    let cc = c.rem_euclid(24);
    let dd = d.rem_euclid(24);
    let (u, mut r) = if cc.odd() {
        (
            kronecker_1(a, c),
            aa * bb + ((aa * cc) << 1) - 3 * cc + cc * dd * (1 - aa * aa),
        )
    } else {
        (
            kronecker_1(c, a),
            aa * bb - aa * cc + 3 * aa - 3 + cc * dd * (1 - aa * aa),
        )
    };
    if u == -1 {
        r += 12;
    }
    u32::exact_from(r.rem_euclid(24))
}

// The signs c_e in sum_{n in Z} (-1)^n q^(n (3n - 1) / 2) = sum_e c_e q^e, for e <= max_e: 1 at e =
// 0, (-1)^n at the pentagonal numbers e = n (3n - 1) / 2 and n (3n + 1) / 2, and 0 elsewhere.
pub(crate) fn pentagonal_signs(max_e: usize) -> Vec<i8> {
    let mut signs = vec![0; max_e + 1];
    signs[0] = 1;
    let mut n = 1usize;
    loop {
        let e1 = (n * (3 * n - 1)) >> 1;
        if e1 > max_e {
            break;
        }
        let sign = if n.odd() { -1 } else { 1 };
        signs[e1] = sign;
        let e2 = e1 + n;
        if e2 <= max_e {
            signs[e2] = sign;
        }
        n += 1;
    }
    signs
}

// sum_e signs[e] x^(k e) for e <= max_e, from the table of x^0, ..., x^m, Q = x^m, by Horner's rule
// in Q over blocks of m consecutive powers of x, where k = 1 or 2 is the step of the exponents in
// the table: each block is a signed sum of table entries, and each step of Horner's rule is one
// multiplication.
fn signed_power_sum(
    signs: &[i8],
    table: &[GaussianInteger],
    k: usize,
    max_e: usize,
    p: u64,
) -> GaussianInteger {
    let m = table.len() - 1;
    // the exponents k e of the table, in blocks [m u, m (u + 1))
    let top = k * max_e;
    let blocks = top / m + 1;
    let block = |u: usize| -> GaussianInteger {
        let mut sum = GaussianInteger::ZERO;
        for (v, power) in table[..m].iter().enumerate() {
            let x = m * u + v;
            if x > top || !x.divisible_by(k) {
                continue;
            }
            match signs[x / k] {
                1 => sum += power,
                -1 => sum -= power,
                _ => {}
            }
        }
        sum
    };
    let mut t = block(blocks - 1);
    for u in (0..blocks - 1).rev() {
        t = complex_mul(&t, &table[m], p) + block(u);
    }
    t
}

// The largest exponent e needed for the terms q^e of the series to drop below 2^-(p + 2): with |q|
// < 2^-lambda, lambda = p - b - 1 for the significant bits b of the parts of q, e lambda >= p + 2.
// For tau in the fundamental domain, lambda is at least about 7.
fn max_exponent(q: &GaussianInteger, p: u64) -> usize {
    let b = q
        .real
        .significant_bits()
        .max(q.imaginary.significant_bits());
    // |q| < 2^(b + 1 - p), since both parts are below 2^(b - p)
    let lambda = p.saturating_sub(b + 1).max(1);
    usize::exact_from((p + 2).div_ceil(lambda))
}

// The table x^0, ..., x^m at precision p.
fn power_table(x: &GaussianInteger, m: usize, p: u64) -> Vec<GaussianInteger> {
    let mut table = Vec::with_capacity(m + 1);
    table.push(complex_one(p));
    table.push(x.clone());
    for i in 2..=m {
        let next = if i.even() {
            complex_square(&table[i >> 1], p)
        } else {
            complex_mul(&table[i - 1], x, p)
        };
        table.push(next);
    }
    table
}

// The largest exponent e needed, the signs of the series up to it, and the table of powers q^0,
// ..., q^m with m = floor(sqrt(k e)), for k series sharing the table (k = 1 for P(q), 2 for P(q)
// and P(q^2)); None if q = 0.
fn pentagonal_setup(
    q: &GaussianInteger,
    p: u64,
    k: usize,
) -> Option<(usize, Vec<i8>, Vec<GaussianInteger>)> {
    if *q == 0u32 {
        return None;
    }
    let max_e = max_exponent(q, p);
    let m = (k * max_e).isqrt().max(1);
    Some((max_e, pentagonal_signs(max_e), power_table(q, m, p)))
}

// sum_{n in Z} (-1)^n q^(n (3n - 1) / 2) at precision p, for |q| small (at most exp(-pi sqrt(3))
// for tau in the fundamental domain): 1 - q - q^2 + q^5 + q^7 - ... The coefficients are signs at
// the sparse pentagonal exponents, so with a table of q^0, ..., q^m, m about sqrt(e) for the
// largest exponent e needed, the sum takes about 2 sqrt(e) multiplications and otherwise only
// additions.
pub fn eta_sum(q: &GaussianInteger, p: u64) -> GaussianInteger {
    let Some((max_e, signs, table)) = pentagonal_setup(q, p, 1) else {
        return complex_one(p);
    };
    signed_power_sum(&signs, &table, 1, max_e, p)
}

// The pair (P(q), P(q^2)) of `eta_sum`s, which share the table of powers of q: about 2 sqrt(2e)
// multiplications for the largest exponent e of q needed.
pub fn eta_sums_q_and_q_squared(q: &GaussianInteger, p: u64) -> (GaussianInteger, GaussianInteger) {
    let Some((max_e, signs, table)) = pentagonal_setup(q, p, 2) else {
        return (complex_one(p), complex_one(p));
    };
    (
        signed_power_sum(&signs, &table, 1, max_e, p),
        signed_power_sum(&signs, &table, 2, max_e >> 1, p),
    )
}

// c tau + d at precision p, for tau = (-b + sqrt(d)) / (2a).
fn transform_denominator(a: i64, b: i64, d: i64, gc: i64, gd: i64, p: u64) -> GaussianInteger {
    let two_a = Integer::from(a << 1);
    let sqrt_d = real_sqrt(&(Integer::from(d.unsigned_abs()) << p), p);
    GaussianInteger {
        real: (Integer::from(-gc * b) << p).div_round(&two_a, Nearest).0 + (Integer::from(gd) << p),
        imaginary: (Integer::from(gc) * sqrt_d).div_round(two_a, Nearest).0,
    }
}

// eta(tau) at precision p, for tau = (-b + sqrt(d)) / (2a), where (a, b, (b^2 - d) / (4a)) is a
// positive definite form: with tau' = g tau in the fundamental domain, eta(tau) = eta(tau') exp(-pi
// i epsilon(g) / 12) (c tau + d)^(-1/2), and eta(tau') = q^(1/24) sum_n (-1)^n q^(n (3n - 1) / 2),
// q = exp(2 pi i tau').
//
// The result is within about one unit in the last place. The cost is O(sqrt(w) M(w)), where w = p +
// log2(a) + 32: about 2 sqrt(w / 7) multiplications for the series (|q| < 2^-7 in the fundamental
// domain), and O(w^(1/3)) for the exponential.
//
// Panics if a <= 0, d >= 0, or (b^2 - d) / (4a) is not an integer.
//
// This is equivalent to `acb_modular_eta` from `acb_modular/eta.c`, FLINT 3.7.0-dev, at such
// points.
#[inline]
pub fn eta(a: i64, b: i64, d: i64, p: u64) -> GaussianInteger {
    eta_with_pi_cache(a, b, d, p, &mut PiCache::default())
}

// `eta`, with pi from `pi`.
pub fn eta_with_pi_cache(a: i64, b: i64, d: i64, p: u64, pi: &mut PiCache) -> GaussianInteger {
    assert!(a > 0 && d < 0);
    let (ar, br, _, g) = reduce_form(a, b, form_c(a, b, d));
    // (c tau + d)^(-1/2) may be as large as about sqrt(a)
    let w = p + GUARD_BITS + Integer::from(a).significant_bits();
    let eps = i64::from(epsilon_arg(&g));
    let root = exp_pi_i_rational(-eps, 12, w, pi);
    let (z, wz) = cm_exp_argument(ar, br, d, 1, 24, w, pi);
    let mut eta = eta_reduced(&z.real, &z.imaginary, wz, &root, w, pi);
    if g[2] != 0 {
        let s = complex_sqrt(&transform_denominator(a, b, d, g[2], g[3], w), w);
        eta = complex_div(&eta, &s, w);
    }
    complex_set_prec(&eta, w, p)
}
