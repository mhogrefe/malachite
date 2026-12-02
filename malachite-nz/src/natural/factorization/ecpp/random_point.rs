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
use crate::natural::factorization::ecpp::rng::EcppRng;
use malachite_base::num::modular::traits::{ModAdd, ModMul, ModSqrt, ModSquare};
use malachite_base::num::number_theory::traits::JacobiSymbol;

// A random point (x, y) on y^2 = x^3 + a x + b modulo n, or None if none was found in 200 tries.
//
// Requires a, b < n and n odd (the Jacobi symbol panics for even n). A returned point always lies
// on the curve, also for composite n. For prime n about half of the x have (x^3 + a x + b | n) = 1,
// so a point is found after about two draws, and None has probability about 2^-200; only for small
// n with few such x is it likely. The time is that of the expected two Jacobi symbols and one
// modular square root.
//
// This is equivalent to `_ecpp_random_point` from `ecpp/prove.c`, FLINT 3.7.0-dev.
pub fn random_point(
    a: &Natural,
    b: &Natural,
    n: &Natural,
    rng: &mut EcppRng,
) -> Option<(Natural, Natural)> {
    for _ in 0..200 {
        let x = rng.random_mod(n);
        let rhs = (&x)
            .mod_square(n)
            .mod_add(a, n)
            .mod_mul(&x, n)
            .mod_add(b, n);
        if (&rhs).jacobi_symbol(n) != 1 {
            continue;
        }
        // a returned square root is always a root, also for composite n
        if let Some(y) = rhs.mod_sqrt(n) {
            return Some((x, y));
        }
    }
    None
}
