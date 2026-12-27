// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::hyperbolic::sinh_cosh::{special_sinh_cosh, unrounded_real};
use crate::complex_big_exponent_float::hyperbolic::tanh::*;
use crate::complex_big_exponent_float::rounding::{beside, nudged};
use core::cmp::Ordering::{self, *};
use core::cmp::max;
use malachite_base::num::arithmetic::traits::{NegAssign, Sign, Square};
use malachite_base::num::basic::traits::{NaN, One, Two, Zero};
use malachite_base::num::comparison::traits::PartialOrdAbs;
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::integer::Integer;
use malachite_q::Rational;

// The functions that are computed here. If S = sinh(a), C = cosh(a), s = sin(b), and c = cos(b),
// then
// - sech(a + bi) = (Cc - Ss i) / (S^2 + c^2)
// - csch(a + bi) = (Sc - Cs i) / (S^2 + s^2)
// - coth(a + bi) = (SC - sc i) / (S^2 + s^2)
// - sec(b + ai) = (Cc + Ss i) / (S^2 + c^2)
// - csc(b + ai) = (Cs - Sc i) / (S^2 + s^2)
// - cot(b + ai) = (sc - SC i) / (S^2 + s^2)
//
// So up to signs and order, the parts of the last three are those of the first three, and all six
// functions can be computed in terms of a and b, where a is the argument of the hyperbolic
// functions and b that of the trigonometric ones. The parts are always given in the order of the
// first three.
//
// The denominators are sums of squares, so nothing cancels, even close to a pole.
#[derive(Clone, Copy, Eq, PartialEq)]
pub(crate) enum ReciprocalFunction {
    Sech,
    Csch,
    Coth,
    Sec,
    Csc,
    Cot,
}

use ReciprocalFunction::*;

impl ReciprocalFunction {
    // Whether each part has a minus sign in front.
    pub(crate) const fn negations(self) -> TanhParts<bool> {
        match self {
            Sech | Csch | Coth => [false, true],
            Sec => [false, false],
            Csc | Cot => [true, false],
        }
    }

    // Whether 0 is a pole.
    pub(crate) const fn has_pole_at_0(self) -> bool {
        !matches!(self, Sech | Sec)
    }

    // The parts, without the minus signs.
    const fn quotients<'a>(
        self,
        sinh: &'a BigExponentFloat,
        cosh: &'a BigExponentFloat,
        sin: &'a BigExponentFloat,
        cos: &'a BigExponentFloat,
    ) -> HyperbolicQuotients<'a> {
        match self {
            Sech | Sec => ([(cosh, cos), (sinh, sin)], cos),
            Csch | Csc => ([(sinh, cos), (cosh, sin)], sin),
            Coth | Cot => ([(sinh, cosh), (sin, cos)], sin),
        }
    }

    // If a and b are tiny, the parts without the minus signs are close to a and b, divided by R =
    // a^2 + b^2. This function returns a k for each part, such that the difference is about a or b,
    // divided by k. `Sech` and `Sec` are different.
    const fn pole_corrections(self) -> TanhParts<i32> {
        match self {
            Coth | Cot => [3, -3],
            _ => [-6, 6],
        }
    }
}

// If |a|, |b| < 2^e, where e < 0, and a and b are nonzero, the parts of `Sech` are 1 and ab, times
// factors that differ from 1 by less than 2^(2e + 2).
//
// Up to smaller terms, the factors are 1 + d / 2 and 1 + 5d / 6, where d = b^2 - a^2. They are less
// than 1 if d <= 0. For the real part, let p = cosh(a) - 1 and q = 1 - cos(b); the factor is less
// than 1 if and only if p - q + p^2 + pq + q^2 > 0, and if d <= 0, then p >= a^2 / 2 >= b^2 / 2 >=
// q. For the imaginary part, sinh(a) sin(b) / ab is less than e^(-d / 6), and the denominator is
// greater than 1 - d.
//
// The factors are greater than 1 if d >= 2^(4e + 1), because of similar bounds for the terms of the
// fourth degree.
//
// Given 1 or ab as v, and the sign and the exponent of d, this function returns a number that
// rounds to `prec` bits, with any rounding mode, in the same way as the part; or `None`, if the
// part isn't close enough to v, or if d is too small to determine on which side of v the part is.
// In the latter case 0 < d < 2^(4e + 1), so the squares cancel, and the precision of a or b is at
// least about -e.
fn tiny_sech_part(
    v: BigExponentFloat,
    d_sign: Ordering,
    d_exponent: Option<&Integer>,
    e: &Integer,
    prec: u64,
) -> Option<BigExponentFloat> {
    let exceeds_v = d_sign == Greater;
    if exceeds_v && *d_exponent.unwrap() <= (e << 2u32) + Integer::ONE {
        return None;
    }
    nudged(v, !exceeds_v, &((e << 1u32) + Integer::TWO), prec)
}

// If |x|, |y| < 2^e, where e < 0, and x and y are nonzero, each part of `Csch` and `Coth` is x / R
// + x / k + r, where x is a or b, y is the other one, and R = a^2 + b^2. This follows from the
// Laurent series, 1 / z - z / 6 + 7z^3 / 360 - ... and 1 / z + z / 3 - z^3 / 45 + ..., since each
// part of z^n is at most n|z|^(n - 1) times that of z. Since R < 1 / 2, |r| < |x|R / 14 if k = 6 or
// -6, and |r| < |x|R / 12 if k = 3 or -3.
//
// So the part is close to x / R, but unlike in the case of the other functions, that isn't
// necessarily a number with few bits. It may also be extremely close to one, on either side, and
// about as close as the part is to x / R: for example, if y is a power of 2 and x is much smaller.
//
// So let q be x / R, rounded to `prec` + 2 bits in the direction of the part. If the difference
// between the part and x / R is small enough, then the part is next to q, and only the side needs
// to be determined. The difference between the part and q, times |k|R, is
//
// |k|x - |k|qR + sgn(k)xR + s, where |s| < |x|R^2 / 2 < 2^(f + 4e + 1)
//
// and f is the exponent of x. The sign of the sum is known if the other terms add up to at least
// that much. If they don't, they cancel, although they aren't 0, and the precision of a or b is at
// least proportional to -e.
//
// The result is a number that rounds to `prec` bits, with any rounding mode, in the same way as the
// part, or `None`, if the part isn't close enough to x / R or if the terms cancel.
fn tiny_quotient_part(
    x: &BigExponentFloat,
    y: &BigExponentFloat,
    k: i32,
    e: &Integer,
    prec: u64,
) -> Option<BigExponentFloat> {
    if !are_tiny(e, [prec; 2]) {
        return None;
    }
    let is_farther = k > 0;
    let q = ComplexBigExponentFloat {
        real: x.clone(),
        imaginary: y.clone(),
    }
    .reciprocal_prec_round(prec + 2, 1, if is_farther { Up } else { Down }, Down)
    .0
    .real;
    let abs_k = BigExponentFloat::from(k.unsigned_abs());
    let minus_kq = -(&abs_k * &q);
    let (signed_x, signed_y) = if is_farther {
        (x.clone(), y.clone())
    } else {
        (-x, -y)
    };
    // The terms are |k|x, -|k|qx^2, -|k|qy^2, sgn(k)x^3, and sgn(k)xy^2.
    let sum = BigExponentFloat::dot_prec_round(
        &[x.clone(), &minus_kq * x, minus_kq * y, x.square(), x * y],
        &[abs_k, x.clone(), y.clone(), signed_x, signed_y],
        10,
        Down,
    )
    .0;
    if *sum.get_exponent()? <= x.get_exponent().unwrap() + (e << 2u32) + Integer::ONE {
        return None;
    }
    Some(beside(q, sum > 0u32, prec))
}

// The parts that are extremely close to simpler numbers, because a and b are tiny.
fn tiny_parts(
    function: ReciprocalFunction,
    a: &BigExponentFloat,
    b: &BigExponentFloat,
    precs: TanhParts<u64>,
) -> TanhParts<Option<BigExponentFloat>> {
    let e = max(a.get_exponent(), b.get_exponent()).unwrap();
    if !are_tiny(e, precs) {
        return [None, None];
    }
    if function.has_pole_at_0() {
        let [k_0, k_1] = function.pole_corrections();
        return [
            tiny_quotient_part(a, b, k_0, e, precs[0]),
            tiny_quotient_part(b, a, k_1, e, precs[1]),
        ];
    }
    let d = BigExponentFloat::dot_prec_round(&[b.clone(), a.clone()], &[b.clone(), -a], 10, Down).0;
    let part = |v: BigExponentFloat, prec: u64| {
        tiny_sech_part(v, d.partial_cmp(&0u32).unwrap(), d.get_exponent(), e, prec)
    };
    [part(BigExponentFloat::ONE, precs[0]), part(a * b, precs[1])]
}

// The parts of a function without the minus signs, not yet rounded: rounding a part to the
// corresponding precision, with any rounding mode, gives the same value and `Ordering` as rounding
// the exact part. a and b are finite. If they are both 0, 0 must not be a pole.
//
// The general loop ends for the same reason as that of the hyperbolic tangent. For `Sech` and
// `Csch`, the exponentials are those of a + bi, a - bi, -a + bi, -a - bi, 2a, -2a, 2bi, -2bi, and
// 0, which are distinct.
//
// No other shortcuts are needed. If only one of a and b is tiny, the parts are close to it times
// transcendental factors of ordinary size, to transcendental numbers, or, close to a pole or zero
// other than 0, to simple numbers, but then only as close as the precision of b allows.
pub(crate) fn unrounded_reciprocal(
    function: ReciprocalFunction,
    a: &BigExponentFloat,
    b: &BigExponentFloat,
    precs: TanhParts<u64>,
) -> TanhParts<BigExponentFloat> {
    if *b == 0u32 {
        let real = unrounded_real(precs[0], |p| match function {
            Sech | Sec => a.sech_prec_round_ref(p, Down),
            Csch | Csc => a.csch_prec_round_ref(p, Down),
            Coth | Cot => a.coth_prec_round_ref(p, Down),
        });
        return [real, BigExponentFloat::ZERO];
    } else if *a == 0u32 {
        let zero = BigExponentFloat::ZERO;
        return match function {
            Sech | Sec => [unrounded_real(precs[0], |p| b.sec_prec_round_ref(p, Down)), zero],
            Csch | Csc => [zero, unrounded_real(precs[1], |p| b.csc_prec_round_ref(p, Down))],
            Coth | Cot => [zero, unrounded_real(precs[1], |p| b.cot_prec_round_ref(p, Down))],
        };
    }
    let mut parts = tiny_parts(function, a, b, precs);
    if matches!(function, Coth | Cot) && parts[0].is_none() {
        // coth(a + bi) = tanh(a + (b + pi / 2)i), and cos(2(b + pi / 2)) = -cos(2b).
        parts[0] = real_part_beside_1(
            *a > 0u32,
            a.get_exponent().unwrap(),
            || -(b << 1u32).cos_prec(10).0,
            precs[0],
        );
    }
    refine_quotients(
        parts,
        precs,
        |sinh, cosh, sin, cos| function.quotients(sinh, cosh, sin, cos),
        |w| {
            let (sinh, cosh, _, _) = a.sinh_cosh_prec_ref(w);
            (sinh, cosh)
        },
        |w| {
            let (sin, cos, _, _) = b.sin_cos_prec_ref(w);
            (sin, cos)
        },
    )
}

// The parts of a function without the minus signs if a or b is infinite or NaN, or the parts that
// are zero if both are finite. Each part comes with a `bool` that indicates whether it is negative,
// which matters if it is zero. The parts that are finite and nonzero for a finite a and b are
// unspecified. The sign bits of a and b must also be given, since they may be zero.
//
// If a is infinite, the parts are 0, except that the real part of `Coth` is 1 or -1, no matter what
// b is. Otherwise, a part whose numerator has a factor of 0 is 0, even if the other number is
// infinite or NaN, and all the other parts are NaN. The signs of the zeros are those of the
// numerators, where NaN is positive and the sine of an infinity has the sign of the infinity.
//
// If a and b are both 0, and 0 is a pole, the result is unspecified.
pub(crate) fn special_reciprocal(
    function: ReciprocalFunction,
    (a, a_is_negative): (&BigExponentFloat, bool),
    (b, b_is_negative): (&BigExponentFloat, bool),
) -> TanhParts<(BigExponentFloat, bool)> {
    // The numerators are the parts of the hyperbolic sine and cosine.
    let [sinh_re, sinh_im, cosh_re, cosh_im] =
        special_sinh_cosh((a, a_is_negative), (b, b_is_negative));
    let mut parts = match function {
        // The numerators are the same as those of the hyperbolic tangent.
        Coth | Cot => return special_tanh((a, a_is_negative), (b, b_is_negative)),
        Sech | Sec => [cosh_re, cosh_im],
        Csch | Csc => [sinh_re, sinh_im],
    };
    if a.is_infinite() {
        for (part, _) in &mut parts {
            *part = BigExponentFloat::ZERO;
        }
    }
    parts
}

// The parts of a function, correctly rounded.
//
// Since there is no negative zero, the parts are NaN at a pole.
pub(crate) fn reciprocal_parts(
    function: ReciprocalFunction,
    a: &BigExponentFloat,
    b: &BigExponentFloat,
    precs: TanhParts<u64>,
    rms: TanhParts<RoundingMode>,
) -> TanhParts<(BigExponentFloat, Ordering)> {
    assert!(!precs.contains(&0));
    let parts = if function.has_pole_at_0() && *a == 0u32 && *b == 0u32 {
        [const { BigExponentFloat::NAN }; 2]
    } else if a.is_finite() && b.is_finite() {
        unrounded_reciprocal(function, a, b, precs)
    } else {
        special_reciprocal(function, (a, *a < 0u32), (b, *b < 0u32)).map(|(x, _)| x)
    };
    round_parts(function, parts, precs, rms)
}

// Adds the minus signs to the parts and rounds them.
fn round_parts(
    function: ReciprocalFunction,
    mut parts: TanhParts<BigExponentFloat>,
    precs: TanhParts<u64>,
    rms: TanhParts<RoundingMode>,
) -> TanhParts<(BigExponentFloat, Ordering)> {
    negate_parts(function, &mut parts);
    let [x, y] = parts;
    [x.round_to_prec_round(precs[0], rms[0]), y.round_to_prec_round(precs[1], rms[1])]
}

pub(crate) fn negate_parts(function: ReciprocalFunction, parts: &mut TanhParts<BigExponentFloat>) {
    for (part, is_negated) in parts.iter_mut().zip(function.negations()) {
        if is_negated {
            part.neg_assign();
        }
    }
}

// This is `tiny_quotient_part` for `Rational`s, given R as r.
fn tiny_quotient_part_rational(
    x: &Rational,
    r: &Rational,
    k: i32,
    e: &Integer,
    prec: u64,
) -> Option<BigExponentFloat> {
    if !are_tiny(e, [prec; 2]) {
        return None;
    }
    let x_over_r = x / r;
    let rm = if k > 0 { Up } else { Down };
    let q = BigExponentFloat::from_rational_prec_round_ref(&x_over_r, prec + 2, rm).0;
    // This is the difference between the part and q, with an error of less than |x|R / 12.
    let difference = x_over_r - Rational::exact_from(&q) + x / Rational::from(k);
    if (&difference << 3u32).lt_abs(&(x * r)) {
        return None;
    }
    Some(beside(q, difference > 0u32, prec))
}

// This is `tiny_parts` for `Rational`s.
//
// If a and b are tiny, the loop for a part of `Sech` only takes too long if the number that the
// part is close to, which is 1 or ab, is dyadic. Otherwise its distance from the numbers with one
// more bit than the precision is limited by its denominator.
fn tiny_parts_rational(
    function: ReciprocalFunction,
    a: &Rational,
    b: &Rational,
    precs: TanhParts<u64>,
) -> TanhParts<Option<BigExponentFloat>> {
    let e = Integer::from(max(a.floor_log_base_2_abs(), b.floor_log_base_2_abs()) + 1);
    if !are_tiny(&e, precs) {
        return [None, None];
    }
    let (a_squared, b_squared) = (a.square(), b.square());
    if function.has_pole_at_0() {
        let r = a_squared + b_squared;
        let [k_0, k_1] = function.pole_corrections();
        return [
            tiny_quotient_part_rational(a, &r, k_0, &e, precs[0]),
            tiny_quotient_part_rational(b, &r, k_1, &e, precs[1]),
        ];
    }
    let d = b_squared - a_squared;
    let d_exponent = (d != 0u32).then(|| Integer::from(d.floor_log_base_2_abs() + 1));
    let part =
        |v: BigExponentFloat, prec: u64| tiny_sech_part(v, d.sign(), d_exponent.as_ref(), &e, prec);
    [
        part(BigExponentFloat::ONE, precs[0]),
        BigExponentFloat::try_from(a * b)
            .ok()
            .and_then(|ab| part(ab, precs[1])),
    ]
}

// This is `unrounded_reciprocal` for `Rational`s.
pub(crate) fn unrounded_reciprocal_rational(
    function: ReciprocalFunction,
    a: &Rational,
    b: &Rational,
    precs: TanhParts<u64>,
) -> TanhParts<BigExponentFloat> {
    if *b == 0u32 {
        let real = unrounded_real(precs[0], |p| match function {
            Sech | Sec => BigExponentFloat::sech_rational_prec_round_ref(a, p, Down),
            Csch | Csc => BigExponentFloat::csch_rational_prec_round_ref(a, p, Down),
            Coth | Cot => BigExponentFloat::coth_rational_prec_round_ref(a, p, Down),
        });
        return [real, BigExponentFloat::ZERO];
    } else if *a == 0u32 {
        let part = |f: fn(&Rational, u64, RoundingMode) -> (BigExponentFloat, Ordering), prec| {
            unrounded_real(prec, |p| f(b, p, Down))
        };
        let zero = BigExponentFloat::ZERO;
        return match function {
            Sech | Sec => [part(BigExponentFloat::sec_rational_prec_round_ref, precs[0]), zero],
            Csch | Csc => [zero, part(BigExponentFloat::csc_rational_prec_round_ref, precs[1])],
            Coth | Cot => [zero, part(BigExponentFloat::cot_rational_prec_round_ref, precs[1])],
        };
    }
    let mut parts = tiny_parts_rational(function, a, b, precs);
    if matches!(function, Coth | Cot) && parts[0].is_none() {
        // See `unrounded_reciprocal`.
        parts[0] = real_part_beside_1(
            *a > 0u32,
            &(Integer::from(a.floor_log_base_2_abs()) + Integer::ONE),
            || -BigExponentFloat::cos_rational_prec(b << 1u32, 10).0,
            precs[0],
        );
    }
    refine_quotients(
        parts,
        precs,
        |sinh, cosh, sin, cos| function.quotients(sinh, cosh, sin, cos),
        |w| {
            let (sinh, cosh, _, _) = BigExponentFloat::sinh_cosh_rational_prec_ref(a, w);
            (sinh, cosh)
        },
        |w| {
            let (sin, cos, _, _) = BigExponentFloat::sin_cos_rational_prec_ref(b, w);
            (sin, cos)
        },
    )
}

// This is `reciprocal_parts` for `Rational`s.
pub(crate) fn reciprocal_rational_parts(
    function: ReciprocalFunction,
    a: &Rational,
    b: &Rational,
    precs: TanhParts<u64>,
    rms: TanhParts<RoundingMode>,
) -> TanhParts<(BigExponentFloat, Ordering)> {
    assert!(!precs.contains(&0));
    let parts = if function.has_pole_at_0() && *a == 0u32 && *b == 0u32 {
        [const { BigExponentFloat::NAN }; 2]
    } else {
        unrounded_reciprocal_rational(function, a, b, precs)
    };
    round_parts(function, parts, precs, rms)
}
