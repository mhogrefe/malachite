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

use crate::natural::factorization::ecpp::disc::EcppDisc;
use malachite_base::num::arithmetic::traits::Parity;

// Whether the class field tower (with the Weber invariant when possible) is the cheaper way to a
// curve for this discriminant. If it is, returns the discriminant to build the tower on: 4D for odd
// D and even v, D otherwise.
//
// This is equivalent to `ecpp_disc_use_tower` from `ecpp/disc.c`, FLINT 3.7.0-dev.
pub fn disc_use_tower(d: &EcppDisc, veven: bool) -> Option<i64> {
    if d.h >= 2 && (d.h <= 48 || d.weber(veven)) {
        Some(if d.d.odd() && veven { d.d << 2 } else { d.d })
    } else {
        None
    }
}
