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

use crate::natural::Natural;
use crate::natural::factorization::ecpp::EcppStep;
use crate::natural::factorization::ecpp::candidate::{EcppCandidate, EcppSearch};
use crate::natural::factorization::ecpp::class_poly_root::class_poly_root_with_pi_cache;
use crate::natural::factorization::ecpp::curve_from_j::curve_from_j;
use crate::natural::factorization::ecpp::find_point::find_point;
use crate::natural::factorization::ecpp::fixed_pi::PiCache;
use crate::natural::factorization::ecpp::rng::EcppRng;
use malachite_base::num::arithmetic::traits::DivExact;
use malachite_base::num::basic::traits::{One, Zero};
use malachite_base::num::modular::traits::{ModMul, ModMulAssign, ModPow, ModSquare};
use malachite_base::num::number_theory::traits::JacobiSymbol;

const THREE: Natural = Natural::const_from(3);

// Realises a candidate (D, m, q) for n: finds a curve of order m and a point on it, trying the
// twists of the curve in turn. Returns the step, NotFound if it did not work out, and Composite if
// n was found to be composite.
//
// Requires n odd with n coprime to 2D (see `class_poly_root`), q dividing m, and, for D = -3, n = 1
// mod 3. A returned step has a point P on its curve with m P = O and (m / q) P != O, so it passes
// `EcppStep::verify` when q > (n^{1/4} + 1)^2, also for composite n. For prime n with a candidate
// from Cornacchia, a curve of order m is among the twists, and NotFound comes only from unlucky
// random draws, a failed class-polynomial root, or (rarely) a root j = 1728 mod n; Composite, from
// n composite (see `find_point`).
// The time is that of `class_poly_root` (none for D = -3 and -4) plus up to 2, 4, or 6 calls of
// `find_point`.
//
// This is equivalent to `_ecpp_realise` from `ecpp/prove.c`, FLINT 3.7.0-dev, without its
// two-thread path (the two twists of a curve with j != 0, 1728 are tried one after the other).
// FLINT searches for the generator of the twists without a bound; here the search gives up after
// 100 draws. A root j = 1728 of the class polynomial, where FLINT would fail to invert 1728 - j,
// gives NotFound.
#[inline]
pub fn realise(n: &Natural, c: &EcppCandidate, rng: &mut EcppRng) -> EcppSearch<EcppStep> {
    realise_with_pi_cache(n, c, rng, &mut PiCache::default())
}

// `realise`, with pi and the roots of unity from `pi`, which the prover shares between all the
// class polynomials of a proof.
pub fn realise_with_pi_cache(
    n: &Natural,
    c: &EcppCandidate,
    rng: &mut EcppRng,
    pi: &mut PiCache,
) -> EcppSearch<EcppStep> {
    let k = (&c.m).div_exact(&c.q);
    // a generator of the twists: a non-square (and a non-cube for D = -3)
    let e3 = if c.d == -3 {
        Some((n - Natural::ONE).div_exact(THREE))
    } else {
        None
    };
    let mut g = None;
    for _ in 0..100 {
        let x = rng.random_mod(n);
        if (&x).jacobi_symbol(n) != -1 {
            continue;
        }
        if let Some(e3) = &e3
            && (&x).mod_pow(e3, n) == 1u32
        {
            continue;
        }
        g = Some(x);
        break;
    }
    let Some(g) = g else {
        return EcppSearch::NotFound;
    };
    let (mut a, mut b, ntwists) = match c.d {
        // y^2 = x^3 + g^i, i = 0..5
        -3 => (Natural::ZERO, Natural::ONE, 6),
        // y^2 = x^3 + g^i x, i = 0..3
        -4 => (Natural::ONE, Natural::ZERO, 4),
        _ => {
            let Some(j) = class_poly_root_with_pi_cache(c, n, rng, pi) else {
                return EcppSearch::NotFound;
            };
            let Some((a, b)) = curve_from_j(&j, n) else {
                return EcppSearch::NotFound;
            };
            (a, b, 2)
        }
    };
    for twist in 0..ntwists {
        if twist > 0 {
            match c.d {
                -3 => b.mod_mul_assign(&g, n),
                -4 => a.mod_mul_assign(&g, n),
                _ => {
                    // (a, b) -> (a g^2, b g^3)
                    let t = (&g).mod_square(n);
                    a.mod_mul_assign(&t, n);
                    b.mod_mul_assign(t.mod_mul(&g, n), n);
                }
            }
        }
        match find_point(&a, &b, &c.q, &k, n, rng) {
            EcppSearch::Composite => return EcppSearch::Composite,
            EcppSearch::Found((x, y)) => {
                return EcppSearch::Found(EcppStep {
                    n: n.clone(),
                    d: c.d,
                    a,
                    b,
                    m: c.m.clone(),
                    q: c.q.clone(),
                    x,
                    y,
                });
            }
            EcppSearch::NotFound => {}
        }
    }
    EcppSearch::NotFound
}
