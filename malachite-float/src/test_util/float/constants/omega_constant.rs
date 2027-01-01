// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::Float;
use malachite_base::num::basic::traits::One;
use malachite_base::rounding_modes::RoundingMode;
use std::cmp::Ordering;

// The omega constant is W_0(1).
pub fn omega_constant_prec_round_simple(prec: u64, rm: RoundingMode) -> (Float, Ordering) {
    Float::ONE.lambert_w0_prec_round(prec, rm)
}
