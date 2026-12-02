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
use crate::natural::arithmetic::div_mod::DivModData;
use crate::natural::factorization::ecpp::mod_n::mod_inverse_nonzero;
use malachite_base::num::arithmetic::traits::{AddMul, DivModPrecomputed, Square};
use malachite_base::num::basic::traits::{One, Zero};
use malachite_base::num::logic::traits::{BitAccess, SignificantBits};
use malachite_base::num::modular::traits::{ModMul, ModNeg, ModSquare, ModSub};

// Arithmetic in F_{n^2} = F_n[s] / (s^2 - c), for a non-residue c modulo n: elements a + b s, as
// pairs (a, b).

// x mod n, for x a sum of a few products of residues, with data precomputed from n.
fn reduce(x: Natural, n: &Natural, data: &DivModData) -> Natural {
    x.div_mod_precomputed(n, data).1
}

// (a1 + b1 s) (a2 + b2 s), with three products (Karatsuba) and three reductions.
fn fn2_mul_precomputed(
    a1: &Natural,
    b1: &Natural,
    a2: &Natural,
    b2: &Natural,
    c: &Natural,
    n: &Natural,
    data: &DivModData,
) -> (Natural, Natural) {
    let aa = a1 * a2;
    let bb = b1 * b2;
    // a1 b2 + a2 b1 = (a1 + b1) (a2 + b2) - a1 a2 - b1 b2
    let u = reduce((a1 + b1) * (a2 + b2) - &aa - &bb, n, data);
    let t = reduce(aa.add_mul(c, reduce(bb, n, data)), n, data);
    (t, u)
}

// (a + b s)^2 = (a^2 + c b^2) + 2 a b s, with three squarings and three reductions.
fn fn2_square_precomputed(
    a: &Natural,
    b: &Natural,
    c: &Natural,
    n: &Natural,
    data: &DivModData,
) -> (Natural, Natural) {
    let aa = a.square();
    let bb = b.square();
    // 2 a b = (a + b)^2 - a^2 - b^2
    let u = reduce((a + b).square() - &aa - &bb, n, data);
    let t = reduce(aa.add_mul(c, reduce(bb, n, data)), n, data);
    (t, u)
}

// (a1 + b1 s) (a2 + b2 s) = (a1 a2 + c b1 b2) + (a1 b2 + a2 b1) s.
//
// Requires all inputs, c included, reduced modulo n; panics if n is 0. The product is correct for
// any c; F_{n^2} is a field only when n is prime and c a non-residue. The time is O(M(log n)):
// three products, a product by c, and three reductions.
//
// This is equivalent to `_fn2_mul` from `ecpp/roots.c` (with c = -3) and `_f2_mul` from
// `ecpp/tower.c`, FLINT 3.7.0-dev.
#[inline]
pub fn fn2_mul(
    a1: &Natural,
    b1: &Natural,
    a2: &Natural,
    b2: &Natural,
    c: &Natural,
    n: &Natural,
) -> (Natural, Natural) {
    fn2_mul_precomputed(a1, b1, a2, b2, c, n, &Natural::precompute_div_mod_data(n))
}

// (a + b s)^e, by left-to-right binary powering, with the reduction data for n computed once.
//
// Requires the same as `fn2_mul`. The time is O(log e M(log n)).
//
// This is equivalent to `_fn2_pow` from `ecpp/roots.c` (with c = -3) and `_f2_pow` from
// `ecpp/tower.c`, FLINT 3.7.0-dev.
pub fn fn2_pow(
    a: &Natural,
    b: &Natural,
    e: &Natural,
    c: &Natural,
    n: &Natural,
) -> (Natural, Natural) {
    let data = Natural::precompute_div_mod_data(n);
    let mut xa = Natural::ONE;
    let mut xb = Natural::ZERO;
    for i in (0..e.significant_bits()).rev() {
        (xa, xb) = fn2_square_precomputed(&xa, &xb, c, n, &data);
        if e.get_bit(i) {
            (xa, xb) = fn2_mul_precomputed(&xa, &xb, a, b, c, n, &data);
        }
    }
    (xa, xb)
}

// 1 / (a + b s) = (a - b s) / (a^2 - c b^2), or None if the norm a^2 - c b^2 is not invertible.
//
// This is equivalent to `_f2_inv` from `ecpp/tower.c`, FLINT 3.7.0-dev, returning None where FLINT
// would fail to invert the norm.
pub fn fn2_inv(a: &Natural, b: &Natural, c: &Natural, n: &Natural) -> Option<(Natural, Natural)> {
    let norm = mod_inverse_nonzero(a.mod_square(n).mod_sub(b.mod_square(n).mod_mul(c, n), n), n)?;
    let ra = a.mod_mul(&norm, n);
    let rb = b.mod_mul(&norm, n).mod_neg(n);
    Some((ra, rb))
}
