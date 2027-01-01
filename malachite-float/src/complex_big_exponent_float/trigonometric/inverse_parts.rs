// Copyright © 2027 Mikhail Hogrefe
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
use alloc::vec;
use alloc::vec::Vec;
use core::cmp::Ordering::{self, *};
use core::cmp::max;
use core::mem::swap;
use itertools::Itertools;
use malachite_base::num::arithmetic::traits::{Abs, NegAssign, Reciprocal, Square};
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
    Acsc,
    Asec,
    Acot,
    Acsch,
    Asech,
    Acoth,
}

impl InverseFunction {
    // If f(z) is g(1 / z) for one of the first six functions g, returns (g, true). Otherwise, f is
    // one of them, and (f, false) is returned.
    const fn base(self) -> (Self, bool) {
        match self {
            Acsc => (Asin, true),
            Asec => (Acos, true),
            Acot => (Atan, true),
            Acsch => (Asinh, true),
            Asech => (Acosh, true),
            Acoth => (Atanh, true),
            _ => (self, false),
        }
    }

    // Whether the parts of f(x + yi) are negative, or negative zeros, given whether x and y are.
    // The real parts of the inverse cosine and secant, and of the hyperbolic ones, are never
    // negative.
    pub(crate) const fn signs(self, x_is_negative: bool, y_is_negative: bool) -> [bool; 2] {
        let (base, is_reciprocal) = self.base();
        // The imaginary part of a reciprocal has the opposite sign.
        let y_is_negative = y_is_negative != is_reciprocal;
        match base {
            Acos => [false, !y_is_negative],
            Acosh => [false, y_is_negative],
            _ => [x_is_negative, y_is_negative],
        }
    }

    // Whether the parts of f(x + yi) are given by `InversePart`s at y + xi, rather than x + yi.
    // This is one of the first six functions.
    //
    // If asin(y + xi) = u + vi, then asinh(x + yi) = v + ui. The same is true for the inverse
    // tangent and the inverse hyperbolic tangent. acosh(x + yi) is i or -i times acos(x + yi).
    const fn swaps_arguments(self) -> bool {
        matches!(self, Asinh | Atanh)
    }

    // What the absolute values of the parts of f(x + yi) are, given whether x is negative. This is
    // one of the first six functions.
    const fn parts(self, x_is_negative: bool) -> [InversePart; 2] {
        match self {
            Asin => [AsinReal, AsinImaginary],
            Acos => [AcosReal { x_is_negative }, AsinImaginary],
            Atan => [AtanReal, AtanImaginary],
            Asinh => [AsinImaginary, AsinReal],
            Acosh => [AsinImaginary, AcosReal { x_is_negative }],
            _ => [AtanImaginary, AtanReal],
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

// Nonnegative numbers x and y, multiplied by a positive number s, so that everything that is needed
// is a sum of a few exact terms. s is d^2 if x = a / d and y = b / d. If x = a / (a^2 + b^2) and y
// = b / (a^2 + b^2), then x - yi = 1 / (a + bi), and s is a^2 + b^2. That sum is not computed
// exactly, since the exponents of a and b may be very different.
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
    // sx and sy
    sx: BigExponentFloat,
    sy: BigExponentFloat,
    // Terms whose sums are s, s^2, and s(x^2 + y^2)
    s: Vec<BigExponentFloat>,
    s_squared: Vec<BigExponentFloat>,
    s_abs_squared: Vec<BigExponentFloat>,
    h_is_negative: bool,
}

fn sum<'a, I: IntoIterator<Item = &'a BigExponentFloat>>(terms: I, prec: u64) -> BigExponentFloat {
    sum_helper(terms.into_iter(), prec, Nearest).0
}

impl InverseArgument {
    // x = a / d and y = b / d
    fn new(a: &BigExponentFloat, b: &BigExponentFloat, d: &BigExponentFloat) -> Self {
        let d_squared = d.square();
        Self {
            sx: a * d,
            sy: b * d,
            s_squared: vec![(&d_squared).square()],
            s: vec![d_squared],
            s_abs_squared: vec![a.square(), b.square()],
            h_is_negative: false,
        }
        .with_sign_of_h()
    }

    // x = a / (a^2 + b^2) and y = b / (a^2 + b^2)
    fn new_reciprocal(a: BigExponentFloat, b: BigExponentFloat) -> Self {
        let a_squared = (&a).square();
        let b_squared = (&b).square();
        Self {
            sx: a,
            sy: b,
            s_squared: vec![
                (&a_squared).square(),
                (&a_squared * &b_squared) << 1u32,
                (&b_squared).square(),
            ],
            s: vec![a_squared, b_squared],
            s_abs_squared: vec![BigExponentFloat::ONE],
            h_is_negative: false,
        }
        .with_sign_of_h()
    }

    fn with_sign_of_h(mut self) -> Self {
        self.h_is_negative = self.sh(1) < 0u32;
        self
    }

    // sh. The error is 1.
    fn sh(&self, w: u64) -> BigExponentFloat {
        let minus_s = self.s.iter().map(|x| -x).collect_vec();
        sum(self.s_abs_squared.iter().chain(&minus_s), w)
    }

    // s(1 + x^2 + y^2). The error is 1.
    fn s_plus_s_abs_squared(&self, w: u64) -> BigExponentFloat {
        sum(self.s.iter().chain(&self.s_abs_squared), w)
    }

    // The square root of s. The error is less than 2.
    fn sqrt_s(&self, w: u64) -> BigExponentFloat {
        sum(&self.s, w).sqrt_prec(w).0
    }

    // s(|h| + sqrt(h^2 + 4c^2)), given sc, where c is x or y. The error is 3.
    fn s_root_sum(&self, sc: &BigExponentFloat, w: u64) -> BigExponentFloat {
        let h = self.sh(w).abs();
        let root = (sc << 1u32).hypot_prec_val_ref(&h, w).0;
        root.add_prec(h, w).0
    }

    // [p, q], times the square root of s. The errors are at most 4.
    fn scaled_p_and_q(&self, w: u64) -> [BigExponentFloat; 2] {
        let greater = (self.s_root_sum(&self.sy, w) >> 1u32).sqrt_prec(w).0;
        let less = self.sy.div_prec_ref_ref(&greater, w).0;
        if self.h_is_negative {
            [less, greater]
        } else {
            [greater, less]
        }
    }

    // r, given p. Both are multiplied by the square root of s, which is also given. The error is 6.
    fn scaled_r(
        &self,
        p: &BigExponentFloat,
        sqrt_s: &BigExponentFloat,
        w: u64,
    ) -> BigExponentFloat {
        self.sx
            .div_prec_ref_val(p.hypot_prec_ref_ref(sqrt_s, w).0, w)
            .0
    }

    // The error is less than 16.
    fn approximation(&self, part: InversePart, w: u64) -> BigExponentFloat {
        // 2atan(m / (1 + n)), if m and n are given with errors of at most 6, multiplied by the
        // square root of s, and the quotient is at most 1. The error is less than 15.
        let double_atan = |m: BigExponentFloat, n: BigExponentFloat, sqrt_s| {
            m.div_prec(n.add_prec(sqrt_s, w).0, w).0.atan_prec(w).0 << 1u32
        };
        match part {
            AsinReal => {
                let [p, q] = self.scaled_p_and_q(w);
                let sqrt_s = self.sqrt_s(w);
                double_atan(self.scaled_r(&p, &sqrt_s, w), q, sqrt_s)
            }
            AcosReal { x_is_negative } => {
                let [p, q] = self.scaled_p_and_q(w);
                let sqrt_s = self.sqrt_s(w);
                let acos = double_atan(q, self.scaled_r(&p, &sqrt_s, w), sqrt_s);
                if x_is_negative {
                    // The difference is at least pi / 2, and the subtrahend is at most that.
                    BigExponentFloat::pi_prec(w).0.sub_prec(acos, w).0
                } else {
                    acos
                }
            }
            AsinImaginary => {
                let [p, _] = self.scaled_p_and_q(w);
                p.div_prec(self.sqrt_s(w), w).0.asinh_prec(w).0
            }
            AtanReal => {
                let atan = (&self.sx << 1u32)
                    .div_prec(self.s_root_sum(&self.sx, w), w)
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
                let mut numerator = &self.sy << 1u32;
                let t = numerator
                    .div_prec_ref_val(self.s_plus_s_abs_squared(w), w)
                    .0;
                if t < 0.5f64 {
                    // The error of the inverse hyperbolic tangent is at most 4 / 3 times that of t.
                    t.atanh_prec(w).0 >> 1u32
                } else {
                    // This is ln((1 + t) / (1 - t)) / 4. The quotient is at least 3, so the error
                    // of its logarithm is less than its own.
                    let terms = || self.s.iter().chain(&self.s_abs_squared);
                    let plus = sum(terms().chain([&numerator]), w);
                    numerator.neg_assign();
                    let minus = sum(terms().chain([&numerator]), w);
                    plus.div_prec(minus, w).0.ln_prec(w).0 >> 2u32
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
        // For the parts of an inverse tangent, g is c / (1 - x^2 - y^2) or c / (1 + x^2 + y^2).
        let (is_atan, is_atan_real, sc) = match part {
            AtanReal => (true, true, &self.sx),
            AtanImaginary => (true, false, &self.sy),
            _ => (false, false, &self.sx),
        };
        // If the part is one of an inverse tangent, `other` is s times the denominator of g.
        // Otherwise it is p or q, times the square root of s.
        let (g, other) = if is_atan {
            let denominator = if is_atan_real {
                -self.sh(w)
            } else {
                self.s_plus_s_abs_squared(w)
            };
            (sc.div_prec_ref_ref(&denominator, w).0, denominator)
        } else {
            let [p, q] = self.scaled_p_and_q(w);
            let sqrt_s = self.sqrt_s(w);
            let (g, other) = match part {
                AsinReal => (self.scaled_r(&p, &sqrt_s, w), p),
                AsinImaginary => (p, q),
                _ => (q, p),
            };
            (g.div_prec(sqrt_s, w).0, other)
        };
        // The error of g is at most 9.
        let double_g_exponent = g.get_exponent().unwrap() << 1u32;
        if double_g_exponent > -Integer::from(prec + 6) {
            return None;
        }
        let t = g.round_to_prec_ref(prec + 1).0;
        let minus = |x: BigExponentFloat, is_negative| if is_negative { -x } else { x };
        // g - t. The error is less than 32.
        let first = if is_atan {
            // sc - st(1 - x^2 - y^2) or sc - st(1 + x^2 + y^2), divided by `other`
            let mut terms = vec![sc.clone()];
            terms.extend(self.s.iter().map(|x| -(x * &t)));
            terms.extend(
                self.s_abs_squared
                    .iter()
                    .map(|x| minus(x * &t, !is_atan_real)),
            );
            sum(&terms, w).div_prec(other, w).0
        } else {
            // The polynomials given above, times s^2, where s^2(x^2 + y^2) = (sx)^2 + (sy)^2
            let sx_squared = (&self.sx).square();
            let sy_squared = (&self.sy).square();
            let t_squared = (&t).square();
            let t_fourth = (&t_squared).square();
            let is_asin_real = matches!(part, AsinReal);
            let is_asin_imaginary = matches!(part, AsinImaginary);
            let mut terms = vec![
                minus(&sx_squared * &t_squared, is_asin_real || is_asin_imaginary),
                minus(&sy_squared * &t_squared, is_asin_real || is_asin_imaginary),
                if is_asin_real {
                    sx_squared
                } else {
                    -sy_squared
                },
            ];
            for x in &self.s_squared {
                terms.push(x * &t_fourth);
                terms.push(minus(x * &t_squared, !is_asin_imaginary));
            }
            let numerator = sum(&terms, w);
            let s = sum(&self.s, w);
            let mut factor_terms = vec![other.square_prec(w).0];
            // (r^2 - t^2)(1 + p^2 - t^2), or the negative of (q^2 - t^2)(p^2 + t^2) or of (p^2 -
            // t^2)(q^2 + t^2)
            let numerator = if is_asin_real {
                factor_terms.extend(self.s.iter().cloned());
                factor_terms.extend(self.s.iter().map(|x| -(x * &t_squared)));
                numerator
            } else {
                factor_terms.extend(self.s.iter().map(|x| x * &t_squared));
                -numerator
            };
            let denominator = g
                .add_prec_ref_ref(&t, w)
                .0
                .mul_prec(sum(&factor_terms, w), w)
                .0
                .mul_prec(s, w)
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
        InverseArgument::new(a, b, &BigExponentFloat::ONE).unrounded_part(part, prec)
    } else {
        BigExponentFloat::NAN
    }
}

// This is `unrounded_float_part` for (a + bi) / (a^2 + b^2). a + bi isn't 0.
fn unrounded_reciprocal_float_part(
    part: InversePart,
    a: &BigExponentFloat,
    b: &BigExponentFloat,
    prec: u64,
) -> BigExponentFloat {
    const ZERO: BigExponentFloat = BigExponentFloat::ZERO;
    if a.is_infinite() || b.is_infinite() {
        return unrounded_float_part(part, &ZERO, &ZERO, prec);
    } else if a.is_nan() || b.is_nan() {
        // A zero part remains zero.
        return unrounded_float_part(part, a, b, prec);
    }
    match (part, *a == 0u32, *b == 0u32) {
        (AsinReal, true, _) | (AtanImaginary, _, true) => ZERO,
        (AcosReal { .. }, true, _) => unrounded_pi_over_2(prec),
        (AsinReal, _, true) => {
            if *a >= 1u32 {
                unrounded_real(prec, |p| a.acsc_prec_round_ref(p, Down))
            } else {
                unrounded_pi_over_2(prec)
            }
        }
        (AcosReal { x_is_negative }, _, true) => {
            if *a >= 1u32 {
                let a = if x_is_negative { -a } else { a.clone() };
                unrounded_real(prec, |p| a.asec_prec_round_ref(p, Down))
            } else if x_is_negative {
                unrounded_pi(prec)
            } else {
                ZERO
            }
        }
        (AsinImaginary, _, true) => {
            if *a >= 1u32 {
                ZERO
            } else {
                unrounded_real(prec, |p| a.asech_prec_round_ref(p, Down))
            }
        }
        (AtanReal, true, _) => {
            if *b >= 1u32 {
                ZERO
            } else {
                unrounded_pi_over_2(prec)
            }
        }
        (AtanImaginary, true, _) if *b == 1u32 => BigExponentFloat::INFINITY,
        _ => InverseArgument::new_reciprocal(a.clone(), b.clone()).unrounded_part(part, prec),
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
//
// `x_is_negative` is the sign of the real part, which matters even if z is 0.
pub(crate) fn unrounded_inverse_parts(
    function: InverseFunction,
    z: &ComplexBigExponentFloat,
    x_is_negative: bool,
    precs: [u64; 2],
) -> [BigExponentFloat; 2] {
    let (function, is_reciprocal) = function.base();
    let (mut a, mut b) = ((&z.real).abs(), (&z.imaginary).abs());
    if function.swaps_arguments() {
        swap(&mut a, &mut b);
    }
    if is_reciprocal && a == 0u32 && b == 0u32 {
        // The reciprocal is infinite, and like a zero with the same signs, it is real.
        let infinity = ComplexBigExponentFloat::from(BigExponentFloat::INFINITY);
        return unrounded_inverse_parts(function, &infinity, x_is_negative, precs);
    }
    let unrounded = if is_reciprocal {
        unrounded_reciprocal_float_part
    } else {
        unrounded_float_part
    };
    let [first, second] = function.parts(x_is_negative);
    [unrounded(first, &a, &b, precs[0]), unrounded(second, &a, &b, precs[1])]
}

// This is `unrounded_inverse_parts` for a `GaussianRational`.
pub(crate) fn unrounded_inverse_parts_rational(
    function: InverseFunction,
    z: &GaussianRational,
    precs: [u64; 2],
) -> [BigExponentFloat; 2] {
    let x_is_negative = z.numerator_ref().real < 0u32;
    if let Ok(z) = ComplexBigExponentFloat::try_from(z) {
        return unrounded_inverse_parts(function, &z, x_is_negative, precs);
    }
    let (function, is_reciprocal) = function.base();
    if is_reciprocal {
        // z isn't 0. The sign of the imaginary part doesn't matter here.
        return unrounded_inverse_parts_rational(function, &z.reciprocal(), precs);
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
        &BigExponentFloat::from(a),
        &BigExponentFloat::from(b),
        &BigExponentFloat::from(z.denominator_ref()),
    );
    let [first, second] = function.parts(x_is_negative);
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
    if matches!(function, Acsch) && *z == 0u32 {
        // The real part is infinite, but its sign is unknown.
        return (ComplexBigExponentFloat::NAN, Equal, Equal);
    }
    let x_is_negative = z.real < 0u32;
    with_signs(
        unrounded_inverse_parts(function, z, x_is_negative, [prec_re, prec_im]),
        function.signs(x_is_negative, z.imaginary < 0u32),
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
    if matches!(function, Acsch) && *z == 0u32 {
        return (ComplexBigExponentFloat::NAN, Equal, Equal);
    }
    let numerator = z.numerator_ref();
    with_signs(
        unrounded_inverse_parts_rational(function, z, [prec_re, prec_im]),
        function.signs(numerator.real < 0u32, numerator.imaginary < 0u32),
    )
    .round_to_prec_round(prec_re, prec_im, rm_re, rm_im)
}
