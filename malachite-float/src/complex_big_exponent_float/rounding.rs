// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::{ComplexFloat, Float};
use core::cmp::Ordering::{self, *};
use core::cmp::max;
use malachite_base::num::arithmetic::traits::RoundToMultipleOfPowerOf2;
use malachite_base::num::basic::integers::PrimitiveInt;
use malachite_base::num::basic::traits::One;
use malachite_base::num::conversion::traits::SaturatingFrom;
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::integer::Integer;
use malachite_nz::natural::Natural;
use malachite_nz::natural::arithmetic::float::round::float_can_round;
use malachite_nz::platform::Limb;
use malachite_q::Rational;

// These functions are used to round the parts of complex functions correctly. A function first
// computes an approximation of a part, and then a value that rounds in the same way as the exact
// part: the approximation itself, if it is decisive, or else a number beside a value that the exact
// part is close to. Finally, that value is rounded once.

// The precision with which a part is first computed, when the final precision is `prec`. It is at
// least `prec` + 16.
//
// It is one less than a multiple of the limb width, because the fastest algorithms for `Float`s
// with one or two limbs don't support precisions that use all the bits of the limbs.
pub(crate) fn working_prec(prec: u64) -> u64 {
    (prec + 17)
        .round_to_multiple_of_power_of_2(Limb::LOG_WIDTH, Ceiling)
        .0
        - 1
}

// Whether q rounds to `prec` bits, with any rounding mode, in the same way as every number whose
// distance from q is less than 2^(e - `accurate_bits`), where e is q's exponent.
//
// That is the case if t, the nearest number to q with `prec` + 1 bits, is at least that far away.
// All the values with `prec` bits, and the midpoints between them, have at most `prec` + 1 bits. t
// is that far away if the bits of q after the first `prec` + 1, up to the one at position
// `accurate_bits`, are neither all 0 nor all 1.
//
// The bits after the end of q's significand are 0. The significand may be much shorter than the
// precision that q was computed with, since trailing zeros aren't stored.
pub(crate) fn is_decisive(q: &BigExponentFloat, prec: u64, accurate_bits: u64) -> bool {
    let significand = q.significand_ref().unwrap();
    if significand.significant_bits() < accurate_bits {
        // The bits in question aren't all 1.
        q.get_prec().unwrap() > prec + 1
    } else {
        float_can_round(significand, accurate_bits, prec + 1, Down)
    }
}

// This is `is_decisive` for numbers whose distance from q is less than 2^`error_exponent`. If q is
// 0, it is not decisive.
pub(crate) fn is_decisive_absolute(
    q: &BigExponentFloat,
    prec: u64,
    error_exponent: &Integer,
) -> bool {
    q.get_exponent().is_some_and(|e| {
        let accurate_bits = e - error_exponent;
        accurate_bits > 0u32 && is_decisive(q, prec, u64::saturating_from(&accurate_bits))
    })
}

// A number slightly greater or less than t, which is nonzero and has at most `prec` + 1 bits: if t
// < 2^e in absolute value, where e is t's exponent, the difference is 2^(e - `prec` - 3), which is
// less than the distance from t to any other value with `prec` + 1 bits. So the result rounds to
// `prec` bits, with any rounding mode, in the same way as every number between t and the next such
// value on that side.
pub(crate) fn beside(t: BigExponentFloat, greater: bool, prec: u64) -> BigExponentFloat {
    let offset = BigExponentFloat::from_parts(
        greater,
        t.get_exponent().unwrap() - Integer::from(prec + 2),
        Natural::ONE,
    );
    t + offset
}

// If every number that differs from v by a relative amount of less than 2^g, and is closer to zero
// than v (if `toward_zero`) or farther away (otherwise), rounds to `prec` bits in the same way,
// returns such a number. v is finite and nonzero.
//
// Let b be the greater of `prec` + 1 and the precision of v, and let e be the exponent of v, so
// that 2^(e - 1) <= |v| < 2^e. Since v has at most b bits, the next number with b bits is at least
// 2^(e - b - 1) away, in either direction. The condition g <= -b - 1 ensures that the numbers in
// question are closer to v than that.
pub(crate) fn nudged(
    v: BigExponentFloat,
    toward_zero: bool,
    g: &Integer,
    prec: u64,
) -> Option<BigExponentFloat> {
    let b = max(prec + 1, v.get_prec().unwrap());
    if *g > -Integer::from(b + 1) {
        return None;
    }
    let greater = (v > 0u32) != toward_zero;
    Some(beside(v, greater, b - 1))
}

// The first decisive approximation of a real number in a Ziv loop. q is an approximation with a
// working precision of w bits, and `approximate` computes one with a given working precision. Their
// relative errors must be less than 2^(2 - w), and the number must not have `prec` + 1 bits or
// fewer.
pub(crate) fn refine<F: Fn(u64) -> BigExponentFloat>(
    mut q: BigExponentFloat,
    prec: u64,
    mut w: u64,
    approximate: F,
) -> BigExponentFloat {
    let mut increment = Limb::WIDTH;
    while !is_decisive(&q, prec, w - 2) {
        w += increment;
        increment = w >> 1;
        q = approximate(w);
    }
    q
}

// This is `refine` for approximations that are given along with exponents e, such that their errors
// are less than 2^e. The approximations may be 0.
pub(crate) fn refine_absolute<F: Fn(u64) -> (BigExponentFloat, Integer)>(
    (mut q, mut error_exponent): (BigExponentFloat, Integer),
    prec: u64,
    mut w: u64,
    approximate: F,
) -> BigExponentFloat {
    let mut increment = Limb::WIDTH;
    while !is_decisive_absolute(&q, prec, &error_exponent) {
        w += increment;
        increment = w >> 1;
        (q, error_exponent) = approximate(w);
    }
    q
}

// A number that rounds to `prec` bits, with any rounding mode, in the same way as x.
pub(crate) fn unrounded_rational(x: &Rational, prec: u64) -> BigExponentFloat {
    // If t has `prec` + 2 bits and is inexact, then no number with `prec` + 1 bits is strictly
    // between t and the next number with `prec` + 2 bits, and x is.
    let (t, o) = BigExponentFloat::from_rational_prec_round_ref(x, prec + 2, Down);
    if o == Equal {
        return t;
    }
    // Half an ulp away from zero
    let greater = t > 0u32;
    beside(t, greater, prec)
}

// Rounds the parts of z, but replaces the zero parts by those of `zeros`, since the zeros of z have
// no sign. The other parts of `zeros` are ignored.
pub(crate) fn round_with_signed_zeros(
    z: ComplexBigExponentFloat,
    zeros: ComplexFloat,
    (prec_re, prec_im): (u64, u64),
    (rm_re, rm_im): (RoundingMode, RoundingMode),
) -> (ComplexFloat, Ordering, Ordering) {
    let part = |z: BigExponentFloat, zero: Float, prec: u64, rm: RoundingMode| {
        if z == 0u32 {
            (zero, Equal)
        } else {
            Float::from_big_exponent_float_prec_round(z, prec, rm)
        }
    };
    let (real, o_re) = part(z.real, zeros.real, prec_re, rm_re);
    let (imaginary, o_im) = part(z.imaginary, zeros.imaginary, prec_im, rm_im);
    (ComplexFloat { real, imaginary }, o_re, o_im)
}
