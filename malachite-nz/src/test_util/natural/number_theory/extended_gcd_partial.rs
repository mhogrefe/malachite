// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::integer::Integer;
use crate::natural::Natural;
use malachite_base::num::arithmetic::traits::{DivMod, SubMulAssign};
use malachite_base::num::basic::traits::{NegativeOne, Zero};

// A reference for `extended_gcd_partial`: the extended Euclidean algorithm one step at a time, with
// `Natural` and `Integer` arithmetic, stopping at the first state whose `r1` is zero or at most
// `l`.
pub fn extended_gcd_partial_simple(
    mut r2: Natural,
    mut r1: Natural,
    l: &Natural,
) -> (Integer, Integer, Natural, Natural) {
    let mut co2 = Integer::ZERO;
    let mut co1 = Integer::NEGATIVE_ONE;
    while r1 != 0u32 && r1 > *l {
        let (q, r) = (&r2).div_mod(&r1);
        r2 = r1;
        r1 = r;
        co2.sub_mul_assign(&co1, Integer::from(q));
        core::mem::swap(&mut co2, &mut co1);
    }
    (co2, co1, r2, r1)
}
