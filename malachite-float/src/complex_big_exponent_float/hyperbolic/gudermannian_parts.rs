// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::complex_big_exponent_float::arithmetic::sparse::{EXACT, SparseReal};
use crate::complex_big_exponent_float::hyperbolic::sinh_cosh::unrounded_real;
use crate::complex_big_exponent_float::rounding::{is_decisive, working_prec};
use alloc::vec;
use core::cmp::max;
use malachite_base::num::arithmetic::traits::{NegAssign, Pow, Square};
use malachite_base::num::basic::integers::PrimitiveInt;
use malachite_base::num::basic::traits::{NaN, Zero};
use malachite_base::num::comparison::traits::PartialOrdAbs;
use malachite_base::rounding_modes::RoundingMode::*;
use malachite_nz::integer::Integer;
use malachite_nz::platform::Limb;
use malachite_q::Rational;

// The Gudermannian function is gd(z) = 2 arctan(tanh(z / 2)), and its inverse is 2 artanh(tan(z /
// 2)). If
// - U(x, y) = arg(cos(y) + sinh(x)i), and
// - V(x, y) = artanh(sin(y) / cosh(x)),
//
// then the value of gd at x + yi is U(x, y) + V(x, y)i, and that of its inverse is V(y, x) + U(y,
// x)i. So both functions are computed in terms of x and y, where x is the argument of the
// hyperbolic functions and y that of the trigonometric ones, and the parts are always given in the
// order U, V.
pub(crate) type GudermannianParts<T> = [T; 2];

// If |x|, |y| < 2^e, where e <= 0, U(x, y) and V(x, y) are close to x and y. This function returns
// a number that rounds to `prec` bits, with any rounding mode, in the same way as U(x, y), or, if
// `is_v`, as V(y, x), or `None` if the error bound is too large. x is nonzero.
//
// The coefficient of z^(2k + 1) in the power series of gd is, up to its sign, the coefficient of
// z^(2k) in that of the secant, divided by 2k + 1, and the latter is less than (4 / pi)(2 /
// pi)^(2k). Each part of z^(2k + 1) is at most 2k + 1 times |z|^(2k), times the same part of z. So
// the terms of a part after the first two, z - z^3 / 6, add up to less than |xz^4| / 4.
fn tiny_part(
    x: &BigExponentFloat,
    y: &BigExponentFloat,
    e: &Integer,
    is_v: bool,
    prec: u64,
) -> Option<BigExponentFloat> {
    if *e > 0u32 || -(e << 2u32) < prec {
        return None;
    }
    const SIX: BigExponentFloat = BigExponentFloat::const_from_unsigned(6);
    const THREE: BigExponentFloat = BigExponentFloat::const_from_unsigned(3);
    // The real part of 6z - z^3 is 6x - x^3 + 3xy^2, and the imaginary part is 6y + y^3 - 3x^2y.
    // The terms of the third degree don't add up to 0, since 3 isn't the square of a rational
    // number.
    let cube = x.pow(3u64);
    let mixed = y.square() * x * THREE;
    let terms = if is_v {
        vec![x * SIX, cube, -mixed]
    } else {
        vec![x * SIX, -cube, mixed]
    };
    // |z|^4 < 2^(4e + 2), and 6 / 4 < 2.
    let error = x.get_exponent().unwrap() + (e << 2u32) + const { Integer::const_from_unsigned(3) };
    SparseReal::from_terms(terms, Some(error), EXACT).unrounded_quotient(
        &SparseReal::new(&SIX),
        prec,
        EXACT,
    )
}

// Fills in the parts that are `None`. x and y are nonzero, and |`x_floor`| <= |x|. `sinh` and
// `sin_cos` compute the functions of x and y with a given precision, rounding to nearest.
//
// U is the argument of cos(y) + sinh(x)i. Relative errors of cos(y) and sinh(x) change it by at
// most |sin(U)cos(U)| times these errors, so its relative error is not much greater than their sum.
// If |x| >= 3, |U| differs from pi / 2 by less than 1 / sinh|x| < 2^-|x|.
//
// If V = artanh(q), then V = arsinh(q / sqrt(1 - q^2)), and here q / sqrt(1 - q^2) is sin(y) /
// sqrt(sinh(x)^2 + cos(y)^2). So nothing cancels, and arsinh doesn't increase relative errors.
//
// Both parts are irrational if x and y are nonzero and rational, which follows from Schanuel's
// conjecture. This has been formalized in Lean, as part of the Azurite project. U is only extremely
// close to a simple number if x is huge, or if both x and y are tiny, and V only in the latter
// case.
fn refine_parts<
    F: Fn(u64) -> BigExponentFloat,
    G: Fn(u64) -> (BigExponentFloat, BigExponentFloat),
>(
    mut parts: GudermannianParts<Option<BigExponentFloat>>,
    precs: GudermannianParts<u64>,
    x_floor: &BigExponentFloat,
    sinh: F,
    sin_cos: G,
) -> GudermannianParts<BigExponentFloat> {
    let mut w = working_prec(max(precs[0], precs[1]));
    let mut increment = Limb::WIDTH;
    loop {
        // All the relative errors are less than 2^(2 - w).
        let p = w + 1;
        if parts[0].is_none() && x_floor.ge_abs(&w) {
            let mut u = BigExponentFloat::pi_prec(p).0 >> 1u32;
            if *x_floor < 0u32 {
                u.neg_assign();
            }
            if is_decisive(&u, precs[0], w - 2) {
                parts[0] = Some(u);
            }
        }
        if parts.iter().any(Option::is_none) {
            let sinh = sinh(p);
            let (sin, cos) = sin_cos(p);
            if parts[0].is_none() {
                let u = sinh.atan2_prec_ref_ref(&cos, p).0;
                if is_decisive(&u, precs[0], w - 2) {
                    parts[0] = Some(u);
                }
            }
            if parts[1].is_none() {
                let v = sin.div_prec(sinh.hypot_prec(cos, p).0, p).0.asinh_prec(p).0;
                if is_decisive(&v, precs[1], w - 2) {
                    parts[1] = Some(v);
                }
            }
        }
        if let [Some(_), Some(_)] = &parts {
            return parts.map(Option::unwrap);
        }
        w += increment;
        increment = w >> 1;
    }
}

fn unrounded_pi(prec: u64) -> BigExponentFloat {
    unrounded_real(prec, |p| BigExponentFloat::pi_prec_round(p, Down))
}

// U(x, y) and V(x, y), not yet rounded: rounding a part to the corresponding precision, with any
// rounding mode, gives the same value and `Ordering` as rounding the exact part. Each part comes
// with a `bool` that indicates whether it is negative, which matters if it is zero. The sign bits
// of x and y must also be given, since they may be zero.
//
// If x is infinite, U is pi / 2 with the sign of x, and V is 0, no matter what y is, with the sign
// of sin(y), where the sine of an infinity has the sign of the infinity, and that of NaN is
// positive. If x is NaN and y is 0, U is NaN and V is y. In all the other cases in which one of
// them is infinite or NaN, both parts are NaN.
//
// If x is 0 and cos(y) < 0, x + yi is on a branch cut, and the sign of x determines the side.
pub(crate) fn unrounded_gudermannian(
    (x, x_is_negative): (&BigExponentFloat, bool),
    (y, y_is_negative): (&BigExponentFloat, bool),
    precs: GudermannianParts<u64>,
) -> GudermannianParts<(BigExponentFloat, bool)> {
    let with_sign =
        |x: BigExponentFloat, is_negative| (if is_negative { -x } else { x }, is_negative);
    if x.is_infinite() {
        let sin_is_negative = if y.is_finite() && *y != 0u32 {
            y.sin_prec_ref(1).0 < 0u32
        } else {
            y_is_negative && !y.is_nan()
        };
        return [
            with_sign(unrounded_pi(precs[0]) >> 1u32, x_is_negative),
            (BigExponentFloat::ZERO, sin_is_negative),
        ];
    } else if !y.is_finite() || x.is_nan() && *y != 0u32 {
        return [const { (BigExponentFloat::NAN, false) }; 2];
    } else if *y == 0u32 {
        return [
            (
                unrounded_real(precs[0], |p| x.gudermannian_prec_round_ref(p, Down)),
                x_is_negative,
            ),
            (BigExponentFloat::ZERO, y_is_negative),
        ];
    }
    let sin_cos = |w| {
        let (sin, cos, _, _) = y.sin_cos_prec_ref(w);
        (sin, cos)
    };
    let parts = if *x == 0u32 {
        [
            Some(if sin_cos(1).1 < 0u32 {
                with_sign(unrounded_pi(precs[0]), x_is_negative).0
            } else {
                BigExponentFloat::ZERO
            }),
            tiny_part(y, x, y.get_exponent().unwrap(), true, precs[1]),
        ]
    } else {
        let e = max(x.get_exponent(), y.get_exponent()).unwrap();
        [tiny_part(x, y, e, false, precs[0]), tiny_part(y, x, e, true, precs[1])]
    };
    let [u, v] = refine_parts(parts, precs, x, |w| x.sinh_prec_ref(w).0, sin_cos);
    [(u, x_is_negative), (v, false)]
}

// This is `unrounded_gudermannian` for `Rational`s. A part that is zero is not negative.
pub(crate) fn unrounded_gudermannian_rational(
    x: &Rational,
    y: &Rational,
    precs: GudermannianParts<u64>,
) -> GudermannianParts<BigExponentFloat> {
    if let (Ok(x), Ok(y)) = (BigExponentFloat::try_from(x), BigExponentFloat::try_from(y)) {
        return unrounded_gudermannian((&x, x < 0u32), (&y, y < 0u32), precs).map(|(x, _)| x);
    } else if *y == 0u32 {
        return [
            unrounded_real(precs[0], |p| {
                BigExponentFloat::gudermannian_rational_prec_round_ref(x, p, Down)
            }),
            BigExponentFloat::ZERO,
        ];
    }
    let sin_cos = |w| {
        let (sin, cos, _, _) = BigExponentFloat::sin_cos_rational_prec_ref(y, w);
        (sin, cos)
    };
    let u = (*x == 0u32).then(|| {
        if sin_cos(1).1 < 0u32 {
            unrounded_pi(precs[0])
        } else {
            BigExponentFloat::ZERO
        }
    });
    refine_parts(
        [u, None],
        precs,
        &BigExponentFloat::from_rational_prec_round_ref(x, 64, Down).0,
        |w| BigExponentFloat::sinh_rational_prec_ref(x, w).0,
        sin_cos,
    )
}
