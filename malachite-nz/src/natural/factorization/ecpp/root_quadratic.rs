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
use crate::natural::factorization::ecpp::mod_n::{mod_inverse_small, mod_mul_small};
use malachite_base::num::modular::traits::{ModMul, ModSqrt, ModSquare, ModSub};

// A root of x^2 + c1 x + c0 modulo n, or None if the discriminant is not a square.
//
// Requires c1 and c0 reduced modulo n and n odd. For prime n a root is found exactly when the
// polynomial has one; for other n a returned value is still a root (when Malachite's square root
// succeeds). The time is that of `mod_sqrt`.
//
// This is equivalent to `_root_quadratic` from `ecpp/roots.c`, FLINT 3.7.0-dev.
pub fn root_quadratic(c1: &Natural, c0: &Natural, n: &Natural) -> Option<Natural> {
    let d = c1.mod_square(n).mod_sub(mod_mul_small(c0, 4, n), n);
    let r = d.mod_sqrt(n)?;
    Some(r.mod_sub(c1, n).mod_mul(mod_inverse_small(2, n)?, n))
}
