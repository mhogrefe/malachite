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
use crate::natural::factorization::ecpp::mod_n::{mod_inverse_nonzero, mod_mul_small};
use malachite_base::num::arithmetic::traits::Parity;
use malachite_base::num::basic::traits::Two;
use malachite_base::num::modular::traits::{
    DivisibleBy, Mod, ModAdd, ModMul, ModPow, ModPowAssign, ModPowerOf2, ModSquare, ModSub,
};

const THREE: Natural = Natural::const_from(3);
const FOUR: Natural = Natural::const_from(4);
const SIX: Natural = Natural::const_from(6);
const SIXTEEN: Natural = Natural::const_from(16);

// j modulo n from a root g of the class polynomial of the Weber invariant for D = -4m, or None if
// the result is not defined (F = 0 modulo n).
//
// Requires d = -4m with Weber's invariant applicable (see `weber_ok`; the result is meaningless
// otherwise) and g < n. Returns None exactly when F is not invertible modulo n (for prime n: F =
// 0). Takes O(1) multiplications and one inversion modulo n.
//
// This is equivalent to `_weber_to_j` from `ecpp/tower.c`, FLINT 3.7.0-dev, returning None where
// FLINT would fail to invert F.
pub fn weber_to_j(g: &Natural, d: i64, n: &Natural) -> Option<Natural> {
    let abs_d = d.unsigned_abs();
    let m = abs_d >> 2;
    let e = if abs_d.divisible_by(3) {
        Natural::TWO
    } else {
        SIX
    };
    let mut f = g.mod_pow(&e, n);
    match m.mod_power_of_2(3) {
        5 => f = mod_mul_small(&f, 64, n),
        3 => f.mod_pow_assign(&FOUR, n),
        7 => f = mod_mul_small(&f, 8, n).mod_pow(&FOUR, n),
        _ => f = mod_mul_small(&f, 8, n).mod_square(n),
    }
    let sixteen = SIXTEEN.mod_op(n);
    let t = if m.odd() {
        (&f).mod_sub(&sixteen, n)
    } else {
        (&f).mod_add(&sixteen, n)
    }
    .mod_pow(&THREE, n);
    Some(t.mod_mul(mod_inverse_nonzero(f, n)?, n))
}
