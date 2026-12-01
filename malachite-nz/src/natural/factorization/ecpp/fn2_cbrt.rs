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
use crate::natural::factorization::ecpp::fn2::{fn2_mul, fn2_pow};
use crate::natural::factorization::ecpp::mod_n::mod_inverse_small;
use malachite_base::num::arithmetic::traits::{DivExact, Square};
use malachite_base::num::basic::traits::One;

const THREE: Natural = Natural::const_from(3);

// u with u^3 = z in F_{n^2} = F_n[s] / (s^2 + 3), for n = 2, 5 mod 9 (so that 3 divides n^2 - 1
// exactly once and a cube root of a cube z is z^e with 3 e = 1 mod (n^2 - 1) / 3); or None if z is
// not a cube.
//
// Requires za and zb reduced modulo n and n > 3; panics if n < 3. When 9 divides n^2 - 1 (n = 1, 8
// mod 9) the method misses some cubes and returns None for them. The time is O(log n M(log n)), for
// a power with an exponent of about 2 log n bits.
//
// This is equivalent to `_cbrt_fn2` from `ecpp/roots.c`, FLINT 3.7.0-dev.
pub fn fn2_cbrt(za: &Natural, zb: &Natural, n: &Natural) -> Option<(Natural, Natural)> {
    let c = n - THREE;
    let t = (n.square() - Natural::ONE).div_exact(THREE);
    let e = mod_inverse_small(3, &t)?;
    let (ua, ub) = fn2_pow(za, zb, &e, &c, n);
    let (ca, cb) = fn2_mul(&ua, &ub, &ua, &ub, &c, n);
    let (ca, cb) = fn2_mul(&ca, &cb, &ua, &ub, &c, n);
    if ca == *za && cb == *zb {
        Some((ua, ub))
    } else {
        None
    }
}
