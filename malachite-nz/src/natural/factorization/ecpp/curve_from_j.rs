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
use crate::natural::factorization::ecpp::mod_n::mod_inverse_nonzero;
use malachite_base::num::modular::traits::{Mod, ModAdd, ModMul, ModSub};

const N_1728: Natural = Natural::const_from(1728);

// The curve y^2 = x^3 + a x + b modulo n with j-invariant j (j != 0, 1728): a = 3k and b = 2k with
// k = j / (1728 - j). None if 1728 - j is not invertible modulo n.
//
// Requires j < n. For prime n >= 5, None is returned exactly when j = 1728 mod n, and the curve has
// j-invariant j and is nonsingular unless j = 0 (then a = b = 0). Takes one inversion and O(1)
// multiplications modulo n.
//
// This is equivalent to `_ecpp_curve_from_j` from `ecpp/prove.c`, FLINT 3.7.0-dev, returning None
// where FLINT would fail to invert 1728 - j.
pub fn curve_from_j(j: &Natural, n: &Natural) -> Option<(Natural, Natural)> {
    let t = mod_inverse_nonzero((&N_1728).mod_op(n).mod_sub(j, n), n)?;
    let k = j.mod_mul(t, n);
    let b = (&k).mod_add(&k, n);
    let a = (&b).mod_add(k, n);
    Some((a, b))
}
