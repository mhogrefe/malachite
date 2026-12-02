// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::natural::Natural;
use malachite_base::num::modular::traits::{Mod, ModInverse, ModMul, ModSquare};

// Small helpers for arithmetic modulo n, the number being proven prime, shared by the root finding
// and the descent of the ECPP prover. All values are reduced modulo n.

// x k mod n.
//
// Panics if n is 0. The time is O(M(log n)).
#[inline]
pub fn mod_mul_small(x: &Natural, k: u64, n: &Natural) -> Natural {
    (x * Natural::from(k)).mod_op(n)
}

// 1 / x mod n, for x < n, or None if x is 0 or not invertible (`mod_inverse` panics on 0).
//
// The time is O(M(log n) log log n).
pub fn mod_inverse_nonzero(x: Natural, n: &Natural) -> Option<Natural> {
    if x == 0u32 { None } else { x.mod_inverse(n) }
}

// 1 / k mod n, or None if k is not invertible.
//
// Panics if n is 0. The time is O(M(log n) log log n), for the inverse.
#[inline]
pub fn mod_inverse_small(k: u64, n: &Natural) -> Option<Natural> {
    mod_inverse_nonzero(Natural::from(k).mod_op(n), n)
}

// x^3 mod n.
//
// Requires x < n. The time is O(M(log n)).
#[inline]
pub fn mod_cube(x: &Natural, n: &Natural) -> Natural {
    x.mod_square(n).mod_mul(x, n)
}
