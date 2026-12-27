// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::big_exponent_float::arithmetic::sum::sum_helper;
use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::hyperbolic::sinh_cosh::unrounded_real;
use crate::complex_big_exponent_float::rounding::{beside, is_decisive, working_prec};
use InverseFunction::*;
use InversePart::*;
use core::cmp::{Ordering, max};
use core::mem::swap;
use malachite_base::num::arithmetic::traits::{Abs, NegAssign, Square};
use malachite_base::num::basic::integers::PrimitiveInt;
use malachite_base::num::basic::traits::{Infinity, NaN, One, Zero};
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::integer::Integer;
use malachite_nz::platform::Limb;
use malachite_q::Rational;
use malachite_q::gaussian_rational::GaussianRational;

// The functions whose parts are computed here
#[derive(Clone, Copy)]
pub(crate) enum InverseFunction {
    Asin,
    Acos,
    Atan,
    Asinh,
    Acosh,
    Atanh,
}

impl InverseFunction {
    // Whether the parts of f(x + yi) are negative, or negative zeros, given whether x and y are.
    // The real parts of the inverse cosine and the inverse hyperbolic cosine are never negative.
    pub(crate) const fn signs(self, x_is_negative: bool, y_is_negative: bool) -> [bool; 2] {
        match self {
            Asin | Atan | Asinh | Atanh => [x_is_negative, y_is_negative],
            Acos => [false, !y_is_negative],
            Acosh => [false, y_is_negative],
        }
    }

    // Whether the parts of f(x + yi) are given by `InversePart`s at y + xi, rather than x + yi.
    //
    // If asin(y + xi) = u + vi, then asinh(x + yi) = v + ui. The same is true for the inverse
    // tangent and the inverse hyperbolic tangent. acosh(x + yi) is i or -i times acos(x + yi).
    const fn swaps_arguments(self) -> bool {
        matches!(self, Asinh | Atanh)
    }

    // What the absolute values of the parts of f(x + yi) are, given whether x is negative
    const fn parts(self, x_is_negative: bool) -> [InversePart; 2] {
        match self {
            Asin => [AsinReal, AsinImaginary],
            Acos => [AcosReal { x_is_negative }, AsinImaginary],
            Atan => [AtanReal, AtanImaginary],
            Asinh => [AsinImaginary, AsinReal],
            Acosh => [AsinImaginary, AcosReal { x_is_negative }],
            Atanh => [AtanImaginary, AtanReal],
        }
    }
}

// The absolute value of a part of an inverse function at x + yi. It only depends on |x| and |y|,
// except for the real part of the inverse cosine, which also depends on the sign of x. The
// imaginary part of the inverse cosine is the negative of that of the inverse sine.
#[derive(Clone, Copy)]
enum InversePart {
    AsinReal,
    AcosReal { x_is_negative: bool },
    AsinImaginary,
    AtanReal,
    AtanImaginary,
}

// The numbers x = a / d and y = b / d, where a and b are nonnegative and d is positive.
//
// Let h = x^2 + y^2 - 1, and define the nonnegative numbers p and q by 2p^2 = sqrt(h^2 + 4y^2) + h
// and 2q^2 = sqrt(h^2 + 4y^2) - h. Let r = x / sqrt(1 + p^2). Then pq = y and q^2 + r^2 = 1, and
// - asin(x + yi) = asin(r) + asinh(p)i, where asin(r) = 2atan(r / (1 + q));
// - the real part of acos(x + yi) is acos(r) = 2atan(q / (1 + r)), and that of acos(-x + yi) is pi
//   minus this;
// - the real part of atan(x + yi) is atan(t) if h < 0, and pi / 2 - atan(t) otherwise, where t = 2x
//   / (|h| + sqrt(h^2 + 4x^2));
// - the imaginary part of atan(x + yi) is atanh(2y / (1 + x^2 + y^2)) / 2.
//
// Only h is computed by subtracting, and it is rounded just once. So the relative errors are small,
// even if x + yi is extremely close to a branch point, or x and y have very different sizes. In the
// comments below, the errors are relative, and are given as multiples of 2^-w. Products of errors
// are ignored.
struct InverseArgument {
    a: BigExponentFloat,
    b: BigExponentFloat,
    d: BigExponentFloat,
    // a^2, b^2, and d^2
    squares: [BigExponentFloat; 3],
    h_is_negative: bool,
}

fn sum(terms: &[BigExponentFloat], prec: u64) -> BigExponentFloat {
    sum_helper(terms.iter(), prec, Nearest).0
}

impl InverseArgument {
    fn new(a: BigExponentFloat, b: BigExponentFloat, d: BigExponentFloat) -> Self {
        let squares = [(&a).square(), (&b).square(), (&d).square()];
        let mut x = Self {
            a,
            b,
            d,
            squares,
            h_is_negative: false,
        };
        x.h_is_negative = x.scaled_h(1) < 0u32;
        x
    }

    // hd^2. The error is 1.
    fn scaled_h(&self, w: u64) -> BigExponentFloat {
        let [a_squared, b_squared, d_squared] = &self.squares;
        sum_helper([a_squared, b_squared, &-d_squared].into_iter(), w, Nearest).0
    }

    // (|h| + sqrt(h^2 + 4(c / d)^2))d^2, where c is a or b. The error is 3.
    fn scaled_root_sum(&self, c: &BigExponentFloat, w: u64) -> BigExponentFloat {
        let h = self.scaled_h(w).abs();
        let root = ((c * &self.d) << 1u32).hypot_prec_val_ref(&h, w).0;
        root.add_prec(h, w).0
    }

    // [pd, qd]. The errors are at most 4.
    fn scaled_p_and_q(&self, w: u64) -> [BigExponentFloat; 2] {
        let greater = (self.scaled_root_sum(&self.b, w) >> 1u32).sqrt_prec(w).0;
        let less = (&self.b * &self.d).div_prec_val_ref(&greater, w).0;
        if self.h_is_negative {
            [less, greater]
        } else {
            [greater, less]
        }
    }

    // rd, given pd. The error is 6.
    fn scaled_r(&self, p: &BigExponentFloat, w: u64) -> BigExponentFloat {
        (&self.a * &self.d)
            .div_prec(p.hypot_prec_ref_ref(&self.d, w).0, w)
            .0
    }

    // 2atan(m / (d + n)), if the errors of m and n are at most 6, and the quotient is at most 1.
    // The error is less than 15.
    fn double_atan(&self, m: BigExponentFloat, n: BigExponentFloat, w: u64) -> BigExponentFloat {
        m.div_prec(n.add_prec_val_ref(&self.d, w).0, w)
            .0
            .atan_prec(w)
            .0
            << 1u32
    }

    // The error is less than 16.
    fn approximation(&self, part: InversePart, w: u64) -> BigExponentFloat {
        match part {
            AsinReal => {
                let [p, q] = self.scaled_p_and_q(w);
                self.double_atan(self.scaled_r(&p, w), q, w)
            }
            AcosReal { x_is_negative } => {
                let [p, q] = self.scaled_p_and_q(w);
                let r = self.scaled_r(&p, w);
                let acos = self.double_atan(q, r, w);
                if x_is_negative {
                    // The difference is at least pi / 2, and the subtrahend is at most that.
                    BigExponentFloat::pi_prec(w).0.sub_prec(acos, w).0
                } else {
                    acos
                }
            }
            AsinImaginary => {
                let [p, _] = self.scaled_p_and_q(w);
                p.div_prec_val_ref(&self.d, w).0.asinh_prec(w).0
            }
            AtanReal => {
                let atan = ((&self.a * &self.d) << 1u32)
                    .div_prec(self.scaled_root_sum(&self.a, w), w)
                    .0
                    .atan_prec(w)
                    .0;
                if self.h_is_negative {
                    atan
                } else {
                    // The difference is at least pi / 4, and the subtrahend is at most that.
                    BigExponentFloat::pi_over_2_prec(w).0.sub_prec(atan, w).0
                }
            }
            AtanImaginary => {
                let [a_squared, b_squared, d_squared] = self.squares.clone();
                let numerator = (&self.b * &self.d) << 1u32;
                let mut terms = [a_squared, b_squared, d_squared, BigExponentFloat::ZERO];
                let t = numerator.div_prec_ref_val(sum(&terms, w), w).0;
                if t < 0.5f64 {
                    // The error of the inverse hyperbolic tangent is at most 4 / 3 times that of t.
                    t.atanh_prec(w).0 >> 1u32
                } else {
                    // This is ln((1 + t) / (1 - t)) / 4. The quotient is at least 3, so the error
                    // of its logarithm is less than its own.
                    terms[3] = numerator;
                    let plus = sum(&terms, w);
                    terms[3].neg_assign();
                    plus.div_prec(sum(&terms, w), w).0.ln_prec(w).0 >> 2u32
                }
            }
        }
    }

    // If the part is tiny, a number that rounds to `prec` bits, with any rounding mode, in the same
    // way as the part, or `None` if w is too small to find one.
    //
    // A tiny part f is extremely close to a number g, which may have few bits, or itself be
    // extremely close to a number t with few bits. g is r, q, or p, where f is asin(r), asin(q), or
    // asinh(p); or x / (1 - x^2 - y^2) or y / (1 + x^2 + y^2), where f is atan(2g) / 2 or atanh(2g)
    // / 2. So f - g is g^3 / 6 or 4g^3 / 3 or the negative of one of these, with a relative error
    // of less than 4g^2.
    //
    // Let t be g rounded to `prec` + 1 bits. The sign of f - t = (g - t) + (f - g) determines the
    // result. g - t can be written as a quotient whose numerator is computed from its exact terms.
    // If g is r, q, or p, this follows from
    // - (t^2 - r^2)(t^2 - 1 - p^2) = t^4 - (x^2 + y^2 + 1)t^2 + x^2,
    // - (t^2 - q^2)(t^2 + p^2) = t^4 + (x^2 + y^2 - 1)t^2 - y^2, and
    // - (t^2 - p^2)(t^2 + q^2) = t^4 - (x^2 + y^2 - 1)t^2 - y^2.
    fn tiny_part(&self, part: InversePart, prec: u64, w: u64) -> Option<BigExponentFloat> {
        if matches!(
            part,
            AcosReal {
                x_is_negative: true
            }
        ) || matches!(part, AtanReal if !self.h_is_negative)
        {
            return None;
        }
        let [a_squared, b_squared, d_squared] = &self.squares;
        // For the parts of an inverse tangent, g is c / d divided by 1 - x^2 - y^2 or 1 + x^2 +
        // y^2.
        let (is_atan, is_atan_real, c) = match part {
            AtanReal => (true, true, &self.a),
            AtanImaginary => (true, false, &self.b),
            _ => (false, false, &self.a),
        };
        // If the part is one of an inverse tangent, `other` is d^2 times the denominator of g.
        // Otherwise it is pd or qd.
        let (g, other) = if is_atan {
            let denominator = if is_atan_real {
                -self.scaled_h(w)
            } else {
                sum(&self.squares, w)
            };
            (
                (c * &self.d).div_prec_val_ref(&denominator, w).0,
                denominator,
            )
        } else {
            let [p, q] = self.scaled_p_and_q(w);
            let (g, other) = match part {
                AsinReal => (self.scaled_r(&p, w), p),
                AsinImaginary => (p, q),
                _ => (q, p),
            };
            (g.div_prec_val_ref(&self.d, w).0, other)
        };
        // The error of g is at most 7.
        let g_exponent = g.get_exponent().unwrap();
        let double_g_exponent = g_exponent << 1u32;
        if double_g_exponent > -Integer::from(prec + 6) {
            return None;
        }
        let t = g.round_to_prec_ref(prec + 1).0;
        let td = &t * &self.d;
        let td_squared = (&td).square();
        // g - t. The error is less than 32.
        let first = if is_atan {
            let signed = |x: BigExponentFloat| if is_atan_real { x } else { -x };
            sum(
                &[c * &self.d, -(&t * d_squared), signed(&t * a_squared), signed(&t * b_squared)],
                w,
            )
            .div_prec(other, w)
            .0
        } else {
            let mut terms = [
                if matches!(part, AsinReal) {
                    a_squared * d_squared
                } else {
                    -(b_squared * d_squared)
                },
                (&td_squared).square(),
                a_squared * &td_squared,
                b_squared * &td_squared,
                d_squared * &td_squared,
            ];
            // The signs of the last three terms
            let is_negative = match part {
                AsinReal => [true, true, true],
                AsinImaginary => [true, true, false],
                _ => [false, false, true],
            };
            for (term, is_negative) in terms[2..].iter_mut().zip(is_negative) {
                if is_negative {
                    term.neg_assign();
                }
            }
            let numerator = sum(&terms, w);
            let other_squared = other.square_prec(w).0;
            // (r^2 - t^2)(1 + p^2 - t^2), or the negative of (q^2 - t^2)(p^2 + t^2) or of (p^2 -
            // t^2)(q^2 + t^2)
            let (numerator, factor) = if matches!(part, AsinReal) {
                (
                    numerator,
                    sum(&[other_squared, d_squared.clone(), -td_squared], w),
                )
            } else {
                (-numerator, other_squared.add_prec(td_squared, w).0)
            };
            let denominator = (&g * &self.d)
                .add_prec(td, w)
                .0
                .mul_prec(factor, w)
                .0
                .mul_prec_val_ref(&self.d, w)
                .0;
            numerator.div_prec(denominator, w).0
        };
        // f - g. The error is less than 32, plus the relative error mentioned above.
        let mut second = g
            .square_prec_ref(w)
            .0
            .mul_prec_val_ref(&g, w)
            .0
            .div_prec(const { BigExponentFloat::const_from_unsigned(3) }, w)
            .0;
        if is_atan {
            second <<= 2u32;
        } else {
            second >>= 1u32;
        }
        if matches!(part, AsinImaginary | AtanReal) {
            second.neg_assign();
        }
        let second_exponent = second.get_exponent().unwrap();
        let max_exponent = max(first.get_exponent(), Some(second_exponent)).unwrap();
        let error_exponent = max(
            max_exponent + const { Integer::const_from_unsigned(7) } - Integer::from(w),
            second_exponent + double_g_exponent + const { Integer::const_from_unsigned(3) },
        );
        let difference = first.add_prec(second, w).0;
        difference
            .get_exponent()
            .is_some_and(|e| *e > error_exponent)
            .then(|| beside(t, difference > 0u32, prec))
    }

    // A number that rounds to `prec` bits, with any rounding mode, in the same way as the part. If
    // the part is a real part, x is nonzero, and unless it is `AtanReal`, y is nonzero. If it is
    // `AtanImaginary`, x + yi is not i.
    //
    // The part is irrational. If it is extremely close to a number with few bits, it is tiny.
    fn unrounded_part(&self, part: InversePart, prec: u64) -> BigExponentFloat {
        let mut w = working_prec(prec);
        let mut increment = Limb::WIDTH;
        loop {
            let f = self.approximation(part, w);
            if is_decisive(&f, prec, w - 4) {
                return f;
            } else if let Some(f) = self.tiny_part(part, prec, w) {
                return f;
            }
            w += increment;
            increment = w >> 1;
        }
    }
}

fn unrounded_pi_over_2(prec: u64) -> BigExponentFloat {
    unrounded_real(prec, |p| BigExponentFloat::pi_over_2_prec_round(p, Down))
}

fn unrounded_pi(prec: u64) -> BigExponentFloat {
    unrounded_real(prec, |p| BigExponentFloat::pi_prec_round(p, Down))
}

// A number that rounds to `prec` bits, with any rounding mode, in the same way as a part of an
// inverse function at a + bi, where a and b are nonnegative or NaN.
//
// If a + bi is on a branch cut, the part is the limit from the first quadrant, or from the second
// one, if `x_is_negative` is true. The special values are those of the C99 standard.
fn unrounded_float_part(
    part: InversePart,
    a: &BigExponentFloat,
    b: &BigExponentFloat,
    prec: u64,
) -> BigExponentFloat {
    let is_finite = a.is_finite() && b.is_finite();
    match part {
        AsinReal if *a == 0u32 => return BigExponentFloat::ZERO,
        AsinReal if !is_finite => {
            return unrounded_real(prec, |p| a.atan2_prec_round_ref_ref(b, p, Down));
        }
        AsinReal if *b == 0u32 => {
            return if *a <= 1u32 {
                unrounded_real(prec, |p| a.asin_prec_round_ref(p, Down))
            } else {
                unrounded_pi_over_2(prec)
            };
        }
        AcosReal { .. } if *a == 0u32 => return unrounded_pi_over_2(prec),
        AcosReal { x_is_negative } if !is_finite || *b == 0u32 => {
            let a = if x_is_negative { -a } else { a.clone() };
            return if !is_finite {
                unrounded_real(prec, |p| b.atan2_prec_round_ref_ref(&a, p, Down))
            } else if a < -1i32 {
                unrounded_pi(prec)
            } else if a > 1u32 {
                BigExponentFloat::ZERO
            } else {
                unrounded_real(prec, |p| a.acos_prec_round_ref(p, Down))
            };
        }
        AsinImaginary if a.is_infinite() || b.is_infinite() => return BigExponentFloat::INFINITY,
        AsinImaginary if is_finite && *b == 0u32 => {
            return if *a <= 1u32 {
                BigExponentFloat::ZERO
            } else {
                unrounded_real(prec, |p| a.acosh_prec_round_ref(p, Down))
            };
        }
        AtanReal if a.is_infinite() || !a.is_nan() && b.is_infinite() => {
            return unrounded_pi_over_2(prec);
        }
        AtanReal if is_finite && *a == 0u32 => {
            return if *b <= 1u32 {
                BigExponentFloat::ZERO
            } else {
                unrounded_pi_over_2(prec)
            };
        }
        AtanImaginary if a.is_infinite() || b.is_infinite() || *b == 0u32 => {
            return BigExponentFloat::ZERO;
        }
        AtanImaginary if *a == 0u32 && *b == 1u32 => return BigExponentFloat::INFINITY,
        _ => {}
    }
    if is_finite {
        InverseArgument::new(a.clone(), b.clone(), BigExponentFloat::ONE).unrounded_part(part, prec)
    } else {
        BigExponentFloat::NAN
    }
}

// This is `unrounded_float_part` for x + yi, where x and y are nonnegative.
fn unrounded_rational_part(
    part: InversePart,
    x: &Rational,
    y: &Rational,
    argument: &InverseArgument,
    prec: u64,
) -> BigExponentFloat {
    match part {
        AsinReal if *x == 0u32 => BigExponentFloat::ZERO,
        AsinReal if *y == 0u32 => {
            if *x <= 1u32 {
                unrounded_real(prec, |p| {
                    BigExponentFloat::asin_rational_prec_round_ref(x, p, Down)
                })
            } else {
                unrounded_pi_over_2(prec)
            }
        }
        AcosReal { .. } if *x == 0u32 => unrounded_pi_over_2(prec),
        AcosReal { x_is_negative } if *y == 0u32 => {
            if *x <= 1u32 {
                let x = if x_is_negative { -x } else { x.clone() };
                unrounded_real(prec, |p| {
                    BigExponentFloat::acos_rational_prec_round_ref(&x, p, Down)
                })
            } else if x_is_negative {
                unrounded_pi(prec)
            } else {
                BigExponentFloat::ZERO
            }
        }
        AsinImaginary if *y == 0u32 => {
            if *x <= 1u32 {
                BigExponentFloat::ZERO
            } else {
                unrounded_real(prec, |p| {
                    BigExponentFloat::acosh_rational_prec_round_ref(x, p, Down)
                })
            }
        }
        AtanReal if *x == 0u32 => {
            if *y <= 1u32 {
                BigExponentFloat::ZERO
            } else {
                unrounded_pi_over_2(prec)
            }
        }
        AtanImaginary if *y == 0u32 => BigExponentFloat::ZERO,
        AtanImaginary if *x == 0u32 && *y == 1u32 => BigExponentFloat::INFINITY,
        _ => argument.unrounded_part(part, prec),
    }
}

// The absolute values of the parts of an inverse function at z, not yet rounded: rounding one of
// them to the corresponding precision, with any rounding mode, gives the same value and `Ordering`
// as rounding that of the exact part. The signs are given by `InverseFunction::signs`.
pub(crate) fn unrounded_inverse_parts(
    function: InverseFunction,
    z: &ComplexBigExponentFloat,
    precs: [u64; 2],
) -> [BigExponentFloat; 2] {
    let (mut a, mut b) = ((&z.real).abs(), (&z.imaginary).abs());
    if function.swaps_arguments() {
        swap(&mut a, &mut b);
    }
    let [first, second] = function.parts(z.real < 0u32);
    [unrounded_float_part(first, &a, &b, precs[0]), unrounded_float_part(second, &a, &b, precs[1])]
}

// This is `unrounded_inverse_parts` for a `GaussianRational`.
pub(crate) fn unrounded_inverse_parts_rational(
    function: InverseFunction,
    z: &GaussianRational,
    precs: [u64; 2],
) -> [BigExponentFloat; 2] {
    if let Ok(z) = ComplexBigExponentFloat::try_from(z) {
        return unrounded_inverse_parts(function, &z, precs);
    }
    let numerator = z.numerator_ref();
    let (mut a, mut b) = (
        numerator.real.unsigned_abs_ref(),
        numerator.imaginary.unsigned_abs_ref(),
    );
    let (mut x, mut y) = (z.real().abs(), z.imaginary().abs());
    if function.swaps_arguments() {
        swap(&mut a, &mut b);
        swap(&mut x, &mut y);
    }
    let argument = InverseArgument::new(
        BigExponentFloat::from(a),
        BigExponentFloat::from(b),
        BigExponentFloat::from(z.denominator_ref()),
    );
    let [first, second] = function.parts(numerator.real < 0u32);
    [
        unrounded_rational_part(first, &x, &y, &argument, precs[0]),
        unrounded_rational_part(second, &x, &y, &argument, precs[1]),
    ]
}

fn with_signs(
    [real, imaginary]: [BigExponentFloat; 2],
    [real_is_negative, imaginary_is_negative]: [bool; 2],
) -> ComplexBigExponentFloat {
    ComplexBigExponentFloat {
        real: if real_is_negative { -real } else { real },
        imaginary: if imaginary_is_negative {
            -imaginary
        } else {
            imaginary
        },
    }
}

// An inverse function of z, correctly rounded. Zeros count as positive.
pub(crate) fn inverse_helper(
    function: InverseFunction,
    z: &ComplexBigExponentFloat,
    (prec_re, prec_im): (u64, u64),
    (rm_re, rm_im): (RoundingMode, RoundingMode),
) -> (ComplexBigExponentFloat, Ordering, Ordering) {
    assert_ne!(prec_re, 0);
    assert_ne!(prec_im, 0);
    with_signs(
        unrounded_inverse_parts(function, z, [prec_re, prec_im]),
        function.signs(z.real < 0u32, z.imaginary < 0u32),
    )
    .round_to_prec_round(prec_re, prec_im, rm_re, rm_im)
}

// This is `inverse_helper` for a `GaussianRational`.
pub(crate) fn inverse_rational_helper(
    function: InverseFunction,
    z: &GaussianRational,
    (prec_re, prec_im): (u64, u64),
    (rm_re, rm_im): (RoundingMode, RoundingMode),
) -> (ComplexBigExponentFloat, Ordering, Ordering) {
    assert_ne!(prec_re, 0);
    assert_ne!(prec_im, 0);
    let numerator = z.numerator_ref();
    with_signs(
        unrounded_inverse_parts_rational(function, z, [prec_re, prec_im]),
        function.signs(numerator.real < 0u32, numerator.imaginary < 0u32),
    )
    .round_to_prec_round(prec_re, prec_im, rm_re, rm_im)
}
