// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::Float;
use malachite_base::num::basic::integers::PrimitiveInt;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::platform::Limb;
use std::cmp::Ordering::{self, *};

// A bound for Gamma(1/4): a lower one if `rm` is `Floor`, and an upper one if it is `Ceiling`. It
// uses the formula Gamma(1/4)^2 = 2 * varpi * sqrt(tau), where varpi is the lemniscate constant.
fn gamma_one_quarter_bound(prec: u64, rm: RoundingMode) -> Float {
    let lemniscate_constant = Float::lemniscate_constant_prec_round(prec, rm).0;
    let sqrt_tau = Float::tau_prec_round(prec, rm).0.sqrt_round(rm).0;
    (lemniscate_constant.mul_round(sqrt_tau, rm).0 << 1u32)
        .sqrt_round(rm)
        .0
}

pub fn gamma_one_quarter_prec_round_simple(prec: u64, rm: RoundingMode) -> (Float, Ordering) {
    let mut working_prec = prec + 10;
    let mut increment = Limb::WIDTH;
    loop {
        let lo = gamma_one_quarter_bound(working_prec, Floor);
        let hi = gamma_one_quarter_bound(working_prec, Ceiling);
        let (gamma_one_quarter_lo, mut o_lo) = Float::from_float_prec_round(lo, prec, rm);
        let (gamma_one_quarter_hi, mut o_hi) = Float::from_float_prec_round(hi, prec, rm);
        if o_lo == Equal {
            o_lo = o_hi;
        }
        if o_hi == Equal {
            o_hi = o_lo;
        }
        if o_lo == o_hi && gamma_one_quarter_lo == gamma_one_quarter_hi {
            return (gamma_one_quarter_lo, o_lo);
        }
        working_prec += increment;
        increment = working_prec >> 1;
    }
}
