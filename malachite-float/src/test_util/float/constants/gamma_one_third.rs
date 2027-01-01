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
use malachite_q::Rational;
use std::cmp::Ordering::{self, *};

// A bound for Gamma(1/3): a lower one if `rm` is `Floor`, and an upper one if it is `Ceiling`. It
// uses the formula Gamma(1/3)^3 = 2 * 2^(1/3) * pi^2 / AGM(sqrt((sqrt(3) + 3/2) / 2), 3^(1/4)).
fn gamma_one_third_bound(prec: u64, rm: RoundingMode) -> Float {
    let sqrt_3 = Float::sqrt_3_prec_round(prec, -rm).0;
    let x = (sqrt_3
        .add_rational_round_ref_val(const { Rational::const_from_unsigneds(3, 2) }, -rm)
        .0
        >> 1u32)
        .sqrt_round(-rm)
        .0;
    let agm = x.agm_round(sqrt_3.sqrt_round(-rm).0, -rm).0;
    let cube = Float::cbrt_2_prec_round(prec, rm)
        .0
        .mul_round(Float::pi_prec_round(prec, rm).0.square_round(rm).0, rm)
        .0
        .div_round(agm, rm)
        .0
        << 1u32;
    cube.cbrt_round(rm).0
}

pub fn gamma_one_third_prec_round_simple(prec: u64, rm: RoundingMode) -> (Float, Ordering) {
    let mut working_prec = prec + 10;
    let mut increment = Limb::WIDTH;
    loop {
        let lo = gamma_one_third_bound(working_prec, Floor);
        let hi = gamma_one_third_bound(working_prec, Ceiling);
        let (gamma_one_third_lo, mut o_lo) = Float::from_float_prec_round(lo, prec, rm);
        let (gamma_one_third_hi, mut o_hi) = Float::from_float_prec_round(hi, prec, rm);
        if o_lo == Equal {
            o_lo = o_hi;
        }
        if o_hi == Equal {
            o_hi = o_lo;
        }
        if o_lo == o_hi && gamma_one_third_lo == gamma_one_third_hi {
            return (gamma_one_third_lo, o_lo);
        }
        working_prec += increment;
        increment = working_prec >> 1;
    }
}
