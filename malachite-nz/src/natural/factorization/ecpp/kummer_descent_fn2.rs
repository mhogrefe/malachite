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
use crate::natural::factorization::ecpp::fn2::{fn2_inv, fn2_mul, fn2_pow};
use crate::natural::factorization::ecpp::kummer_descent::{
    eval_integer_poly_mod, eval_k_doubled, kummer_a, kummer_b,
};
use crate::natural::factorization::ecpp::mod_n::mod_inverse_small;
use crate::natural::factorization::ecpp::rng::EcppRng;
use crate::natural_polynomial::NaturalPolynomial;
use alloc::vec::Vec;
use malachite_base::fail_on_untested_path;
use malachite_base::num::arithmetic::traits::{DivExact, DivExactAssign, Square};
use malachite_base::num::basic::traits::{One, Zero};
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::modular::traits::{
    DivisibleBy, ModAdd, ModAddAssign, ModMul, ModNeg, ModPow,
};
use malachite_base::num::number_theory::traits::JacobiSymbol;
use malachite_base::polynomial::modular::traits::ModEvaluate;

// sum_{j < p - 1} 2 c_j zeta^j in F_{n^2}, where c_j is the K-valued Hecke numerator at index(j)
// (an element of F_n) and zeta_powers holds zeta^0, ..., zeta^{p - 2}.
fn kummer_sum_fn2(
    w: &[IntegerPolynomial],
    index: impl Fn(usize) -> usize,
    r: &Natural,
    sqrt_d: &Natural,
    zeta_powers: &[(Natural, Natural)],
    n: &Natural,
) -> (Natural, Natural) {
    let (mut sa, mut sb) = (Natural::ZERO, Natural::ZERO);
    for (j, (za, zb)) in zeta_powers.iter().enumerate() {
        let t = eval_k_doubled(w, index(j), r, sqrt_d, n);
        sa.mod_add_assign((&t).mod_mul(za, n), n);
        sb.mod_add_assign(t.mod_mul(zb, n), n);
    }
    (sa, sb)
}

// The Kummer descent through a level of prime degree p in F_{n^2}, for n = -1 mod p with p exactly
// dividing n + 1: a p-th root of a p-th power A is A^e with p e = 1 mod (n^2 - 1) / p, and the
// result x = (tr + sum theta_s) / p lies in F_n. The arguments are as for `kummer_descent`.
//
// None, without other work, unless p exactly divides n + 1; None also for p = 2 (p has no inverse
// modulo the even (n^2 - 1) / p). Panics for even n, in the non-residue search. A returned x is
// always a root of u. For correct data, None comes from the wrong sign of sqrt(D) (theta^p != A),
// from A = 0, or, with probability about 2^-100 or p^-100, from failed random searches.
//
// With N as for `kummer_descent` and M = M(log n), the time is O(p^2 N M) for the data, plus
// reducing their coefficients modulo n, and O(log n M) for three exponentiations in F_{n^2} (zeta,
// theta and the check theta^p = A), which dominate for large n.
//
// This is equivalent to `_kummer_descent_f2` from `ecpp/tower.c`, FLINT 3.7.0-dev.
#[allow(clippy::too_many_arguments)]
pub fn kummer_descent_fn2(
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
    let big_p = Natural::from(p64);
    // p must divide n + 1 exactly once
    let mut t = n + Natural::ONE;
    if !(&t).divisible_by(&big_p) {
        return None;
    }
    t.div_exact_assign(&big_p);
    if (&t).divisible_by(&big_p) {
        return None;
    }
    // a non-residue c, and a primitive p-th root of unity zeta = g^((n^2 - 1) / p)
    let mut c = None;
    for _ in 0..100 {
        let x = rng.random_mod(n);
        if (&x).jacobi_symbol(n) == -1 {
            c = Some(x);
            break;
        }
    }
    let c = c?;
    let e = (n.square() - Natural::ONE).div_exact(&big_p);
    let mut zeta = None;
    for _ in 0..100 {
        let ta = rng.random_mod(n);
        let tb = rng.random_mod(n);
        let (za, zb) = fn2_pow(&ta, &tb, &e, &c, n);
        if !(za == 1u32 && zb == 0u32) && !(za == 0u32 && zb == 0u32) {
            zeta = Some((za, zb));
            break;
        }
    }
    let (za, zb) = zeta?;
    let mut zeta_powers = Vec::with_capacity(p - 1);
    zeta_powers.push((Natural::ONE, Natural::ZERO));
    for j in 1..p - 1 {
        let (pa, pb) = &zeta_powers[j - 1];
        let next = fn2_mul(pa, pb, &za, &zb, &c, n);
        zeta_powers.push(next);
    }
    // 1 / p, and deninv / (2 p^{p-1}), applied once to each sum
    let inv_p = mod_inverse_small(p64, n)?;
    let factor = (&inv_p)
        .mod_pow(&Natural::from(p64 - 1), n)
        .mod_mul(deninv, n)
        .mod_mul(mod_inverse_small(2, n)?, n);
    // A = sum_j A_j zeta^j / p^{p-1}
    let (aa, ab) = kummer_sum_fn2(w, |j| kummer_a(p, j), r, sqrt_d, &zeta_powers, n);
    let (aa, ab) = (aa.mod_mul(&factor, n), ab.mod_mul(&factor, n));
    if aa == 0u32 && ab == 0u32 {
        // not reached by the tests
        fail_on_untested_path("kummer_descent_fn2, A = 0");
        return None;
    }
    // theta = A^e2 with p e2 = 1 mod (n^2 - 1) / p; check theta^p = A
    let e2 = mod_inverse_small(p64, &e)?;
    let (tha, thb) = fn2_pow(&aa, &ab, &e2, &c, n);
    if fn2_pow(&tha, &thb, &big_p, &c, n) != (aa.clone(), ab.clone()) {
        return None;
    }
    // the beta_s factor, divided by A
    let (ia, ib) = fn2_inv(&aa, &ab, &c, n)?;
    let (fa, fb) = (ia.mod_mul(&factor, n), ib.mod_mul(&factor, n));
    // x = (tr + theta + sum_{s >= 2} beta_s theta^s / A) / p
    let mut xa = eval_integer_poly_mod(&w[p - 1], r, n)
        .mod_mul(deninv, n)
        .mod_neg(n)
        .mod_add(&tha, n);
    let mut xb = thb.clone();
    // theta^s
    let (mut ta, mut tb) = (tha.clone(), thb.clone());
    for s in 2..p {
        (ta, tb) = fn2_mul(&ta, &tb, &tha, &thb, &c, n);
        let (ba, bb) = kummer_sum_fn2(w, |j| kummer_b(p, s, j), r, sqrt_d, &zeta_powers, n);
        let (ba, bb) = fn2_mul(&ba, &bb, &ta, &tb, &c, n);
        let (ba, bb) = fn2_mul(&ba, &bb, &fa, &fb, &c, n);
        xa.mod_add_assign(ba, n);
        xb.mod_add_assign(bb, n);
    }
    // not in F_n: wrong data
    if xb != 0u32 {
        // not reached by the tests (either sign of sqrt(D) gives a root)
        fail_on_untested_path("kummer_descent_fn2, x not in F_n");
        return None;
    }
    let x = xa.mod_mul(inv_p, n);
    if u.mod_evaluate(&x, n) == 0u32 {
        Some(x)
    } else {
        // not reached by the tests
        fail_on_untested_path("kummer_descent_fn2, a root that does not check");
        None
    }
}
