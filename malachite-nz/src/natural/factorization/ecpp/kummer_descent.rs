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

use crate::integer_polynomial::IntegerPolynomial;
use crate::natural::Natural;
use crate::natural::factorization::ecpp::mod_n::mod_inverse_small;
use crate::natural::factorization::ecpp::rng::EcppRng;
use crate::natural::factorization::ecpp::root_mod_p::root_mod_p;
use crate::natural_polynomial::NaturalPolynomial;
use alloc::vec::Vec;
use malachite_base::fail_on_untested_path;
use malachite_base::num::arithmetic::traits::DivExact;
use malachite_base::num::basic::traits::{One, Zero};
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::modular::traits::{
    Mod, ModAdd, ModAddAssign, ModInverse, ModMul, ModMulAssign, ModNeg, ModPow,
};
use malachite_base::polynomial::modular::traits::ModEvaluate;

// The index in the data of a level of degree p of the coordinate j of A (see `kummer_values`).
// Takes O(1) time.
//
// This is equivalent to `KUMMER_A` from `ecpp/tower.c`, FLINT 3.7.0-dev.
pub const fn kummer_a(p: usize, j: usize) -> usize {
    p + 1 + (j << 1)
}

// The index in the data of a level of degree p of the coordinate j of beta_s. Requires p >= 1 and s
// >= 2 (the subtractions overflow otherwise). Takes O(1) time.
//
// This is equivalent to `KUMMER_B` from `ecpp/tower.c`, FLINT 3.7.0-dev.
pub const fn kummer_b(p: usize, s: usize, j: usize) -> usize {
    p + 1 + (((p - 1) + (s - 2) * (p - 1) + j) << 1)
}

// f(x) modulo n, for an integer polynomial f of degree d and x < n. Panics if n = 0. The time is
// that of reducing the coefficients modulo n plus O(d M(log n)).
#[inline]
pub fn eval_integer_poly_mod(f: &IntegerPolynomial, x: &Natural, n: &Natural) -> Natural {
    f.mod_op(n).mod_evaluate(x, n)
}

// u(r) + v(r) sqrt(D) modulo n, twice the value of a K-valued Hecke numerator, its coordinates u
// and v at w[idx] and w[idx + 1]. The callers fold the halving into one factor. Panics if idx + 1
// >= w.len() or n = 0. Takes two evaluations by `eval_integer_poly_mod` and one multiplication.
//
// This is equivalent to `_eval_K` from `ecpp/tower.c`, FLINT 3.7.0-dev, times 2.
#[inline]
pub fn eval_k_doubled(
    w: &[IntegerPolynomial],
    idx: usize,
    r: &Natural,
    sqrt_d: &Natural,
    n: &Natural,
) -> Natural {
    eval_integer_poly_mod(&w[idx], r, n).mod_add(
        eval_integer_poly_mod(&w[idx + 1], r, n).mod_mul(sqrt_d, n),
        n,
    )
}

// sum_{j < p - 1} 2 c_j zeta^j modulo n, where c_j is the K-valued Hecke numerator at index(j) and
// zeta_powers holds zeta^0, ..., zeta^{p - 2}.
fn kummer_sum(
    w: &[IntegerPolynomial],
    index: impl Fn(usize) -> usize,
    r: &Natural,
    sqrt_d: &Natural,
    zeta_powers: &[Natural],
    n: &Natural,
) -> Natural {
    let mut sum = Natural::ZERO;
    for (j, z) in zeta_powers.iter().enumerate() {
        sum.mod_add_assign(eval_k_doubled(w, index(j), r, sqrt_d, n).mod_mul(z, n), n);
    }
    sum
}

// The Kummer descent through a level of prime degree p, for n = 1 mod p: r is the current root (the
// value of the generator y of L_i), deninv = 1 / V'(r), w the level's data, and u the relative
// polynomial (for checking). Returns a root of u, found from the p-th root of A and the beta_s, or
// None.
//
// Requires n = 1 mod p (the computation is meaningless otherwise), and w the data of a level of
// degree p with Kummer data (see `TowerNumerics`); panics if w is too short. A returned x is always
// a root of u. For prime n and correct data, None comes from the wrong sign of sqrt(D) (A then has
// no p-th root; the caller retries with -sqrt(D)), from A = 0 (seen only for small n), or, with
// probability about p^-100, from failed random searches; for even n it is always None.
//
// With N the degree of the data polynomials (the degree of the field below the level) and M = M(log
// n), the time is O(p^2 N M) for the (p - 1)^2 evaluations of the data, plus reducing their
// coefficients modulo n, and O(log n M) for zeta and for the p-th root (see `root_mod_p`).
//
// This is equivalent to `_kummer_descent` from `ecpp/tower.c`, FLINT 3.7.0-dev.
#[allow(clippy::too_many_arguments)]
pub fn kummer_descent(
    w: &[IntegerPolynomial],
    p: usize,
    r: &Natural,
    deninv: &Natural,
    sqrt_d: &Natural,
    u: &NaturalPolynomial,
    n: &Natural,
    rng: &mut EcppRng,
) -> Option<Natural> {
    let p64 = u64::exact_from(p);
    // a primitive p-th root of unity
    let e = (n - Natural::ONE).div_exact(Natural::from(p64));
    let mut zeta = None;
    for _ in 0..100 {
        let g = rng.random_mod(n);
        let z = g.mod_pow(&e, n);
        if z != 1u32 && z != 0u32 {
            zeta = Some(z);
            break;
        }
    }
    let zeta = zeta?;
    let mut zeta_powers = Vec::with_capacity(p - 1);
    zeta_powers.push(Natural::ONE);
    for j in 1..p - 1 {
        let next = (&zeta_powers[j - 1]).mod_mul(&zeta, n);
        zeta_powers.push(next);
    }
    // 1 / p, and deninv / (2 p^{p-1}), applied once to each sum
    let inv_p = mod_inverse_small(p64, n)?;
    let factor = (&inv_p)
        .mod_pow(&Natural::from(p64 - 1), n)
        .mod_mul(deninv, n)
        .mod_mul(mod_inverse_small(2, n)?, n);
    // A = sum_j A_j zeta^j / p^{p-1}
    let a = kummer_sum(w, |j| kummer_a(p, j), r, sqrt_d, &zeta_powers, n).mod_mul(&factor, n);
    if a == 0u32 {
        return None;
    }
    let theta = root_mod_p(&a, p64, n, rng)?;
    // the beta_s factor, divided by A
    let b_factor = factor.mod_mul((&a).mod_inverse(n)?, n);
    // x = (tr + theta + sum_{s >= 2} b_s theta^s) / p, tr = -c_{p-1}
    let mut x = eval_integer_poly_mod(&w[p - 1], r, n)
        .mod_mul(deninv, n)
        .mod_neg(n)
        .mod_add(&theta, n);
    let mut ths = theta.clone();
    for s in 2..p {
        // theta^s
        ths.mod_mul_assign(&theta, n);
        let b = kummer_sum(w, |j| kummer_b(p, s, j), r, sqrt_d, &zeta_powers, n)
            .mod_mul(&b_factor, n)
            .mod_mul(&ths, n);
        x.mod_add_assign(b, n);
    }
    x.mod_mul_assign(inv_p, n);
    if u.mod_evaluate(&x, n) == 0u32 {
        Some(x)
    } else {
        // not reached by the tests (either sign of sqrt(D) gives a root)
        fail_on_untested_path("kummer_descent, a root that does not check");
        None
    }
}
