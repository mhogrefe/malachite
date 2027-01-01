// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::Float;
use crate::big_exponent_float::BigExponentFloat;
use crate::complex_big_exponent_float::hyperbolic::reciprocal_parts::ReciprocalFunction::*;
use crate::complex_big_exponent_float::hyperbolic::reciprocal_parts::*;
use crate::complex_big_exponent_float::hyperbolic::tanh::TanhParts;
use crate::complex_float::exponential::exp::clamped_real_part;
use crate::complex_float::exponential::exp_gaussian_rational::clamped_real_part_rational;
use core::cmp::Ordering::{self, *};
use malachite_base::num::basic::traits::{Infinity, NaN, NegativeInfinity, NegativeZero, Zero};
use malachite_base::rounding_modes::RoundingMode;
use malachite_q::Rational;

// The parts of a function at 0, if it is a pole, given the sign of the real part of the argument.
// They are the same as those of the reciprocal.
const fn pole_parts(
    function: ReciprocalFunction,
    is_negative: bool,
) -> TanhParts<(Float, Ordering)> {
    let infinity = (
        if is_negative {
            Float::NEGATIVE_INFINITY
        } else {
            Float::INFINITY
        },
        Equal,
    );
    let nan = (Float::NAN, Equal);
    match function {
        Csch | Coth => [infinity, nan],
        _ => [nan, infinity],
    }
}

// The parts of a function, correctly rounded. See `ReciprocalFunction` for the meanings of a and b.
//
// If |a| is so large that it is clamped, the real part of `Coth` is extremely close to 1 or -1, on
// a side that doesn't depend on a, and all the other parts are zero or underflow, as in the case of
// the exponential.
pub(crate) fn reciprocal_parts(
    function: ReciprocalFunction,
    a: &Float,
    b: &Float,
    precs: TanhParts<u64>,
    rms: TanhParts<RoundingMode>,
) -> TanhParts<(Float, Ordering)> {
    assert!(!precs.contains(&0));
    if function.has_pole_at_0() && *a == 0u32 && *b == 0u32 {
        let x = if matches!(function, Csch | Coth) {
            a
        } else {
            b
        };
        return pole_parts(function, x.is_sign_negative());
    }
    let big_a = clamped_real_part(a);
    let big_b = BigExponentFloat::from(b);
    let is_finite = a.is_finite() && b.is_finite();
    let mut signs = [false; 2];
    let mut parts = if is_finite {
        unrounded_reciprocal(function, &big_a, &big_b, precs)
    } else {
        [const { BigExponentFloat::NAN }; 2]
    };
    if !is_finite || *a == 0u32 || *b == 0u32 {
        // If a and b are finite, only the signs of the zeros are needed.
        let special = special_reciprocal(
            function,
            (&big_a, a.is_sign_negative()),
            (&big_b, b.is_sign_negative()),
        );
        for ((part, sign), (x, x_is_negative)) in parts.iter_mut().zip(&mut signs).zip(special) {
            *sign = x_is_negative;
            if !is_finite {
                *part = x;
            }
        }
    }
    negate_parts(function, &mut parts);
    let negations = function.negations();
    let round = |x: BigExponentFloat, i: usize| {
        if x != 0u32 {
            Float::from_big_exponent_float_prec_round(x, precs[i], rms[i])
        } else if signs[i] != negations[i] {
            (Float::NEGATIVE_ZERO, Equal)
        } else {
            (Float::ZERO, Equal)
        }
    };
    let [x, y] = parts;
    [round(x, 0), round(y, 1)]
}

// This is `reciprocal_parts` for `Rational`s. A zero part is positive.
pub(crate) fn reciprocal_rational_parts(
    function: ReciprocalFunction,
    a: Rational,
    b: &Rational,
    precs: TanhParts<u64>,
    rms: TanhParts<RoundingMode>,
) -> TanhParts<(Float, Ordering)> {
    assert!(!precs.contains(&0));
    if function.has_pole_at_0() && a == 0u32 && *b == 0u32 {
        return pole_parts(function, false);
    }
    let mut parts =
        unrounded_reciprocal_rational(function, &clamped_real_part_rational(a), b, precs);
    negate_parts(function, &mut parts);
    let [x, y] = parts;
    [
        Float::from_big_exponent_float_prec_round(x, precs[0], rms[0]),
        Float::from_big_exponent_float_prec_round(y, precs[1], rms[1]),
    ]
}
