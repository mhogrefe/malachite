// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::big_exponent_float::exponential::exp::power_of_2_integer;
use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::arithmetic::sparse::{EXACT, SparseReal};
use crate::complex_big_exponent_float::exponential::lambert_w_parts::{
    bits_above, bits_below, branch_point_approximation, exponent_or, exponent_size, split,
    w0_approximation,
};
use crate::complex_big_exponent_float::hyperbolic::sinh_cosh::unrounded_real;
use crate::complex_big_exponent_float::rounding::working_prec;
use alloc::vec;
use core::cmp::Ordering::*;
use core::cmp::{max, min};
use malachite_base::num::arithmetic::traits::{AddMul, Parity, Pow, PowerOf2, Square};
use malachite_base::num::basic::integers::PrimitiveInt;
use malachite_base::num::basic::traits::{Infinity, NaN, NegativeInfinity, One, Two, Zero};
use malachite_base::num::conversion::traits::SaturatingFrom;
use malachite_base::rounding_modes::RoundingMode::*;
use malachite_nz::integer::Integer;
use malachite_nz::platform::Limb;
use malachite_q::gaussian_rational::GaussianRational;

// The number z = A + Bi = (a + bi) / d, where b and d are positive.
//
// Let w = u + vi = |w|e^(ti) be the Wright omega function of z. Then w + ln(w) = z, so v + t = B
// and u + ln|w| = A, where 0 < v < B and 0 < t < pi. For a real number m, let s = B - m and H(m) =
// m cos(s) / sin(s) + ln(m / sin(s)) - A. Then
// - u = v cos(t) / sin(t),
// - |w| = v / sin(t), and
// - v is the zero of H.
//
// H is increasing on the interval max(0, B - pi) < m < B, and v is its only zero there. So the
// signs of H on both sides of an approximation of v prove how accurate it is, no matter how it was
// found. This has been formalized in Lean, as part of the Azurite project.
struct WrightOmegaArgument {
    a: BigExponentFloat,
    b: BigExponentFloat,
    d: BigExponentFloat,
}

// Each of the positive numbers v, t, and pi - t may be extremely small, and the smallest one
// determines the others accurately. So that one is computed first.
#[derive(Clone, Copy, Eq, PartialEq)]
enum Unknown {
    // v
    Imaginary,
    // t
    Argument,
    // pi - t. This is only used if B > pi.
    Supplement,
}

// The functions of m that belong to a value of the unknown, or to every number that is close enough
// to that value.
struct Evaluation {
    // m
    v: SparseReal,
    // B - m
    t: SparseReal,
    // m cos(t) / sin(t)
    u: SparseReal,
    // ln(m / sin(t))
    ln_abs: SparseReal,
    // H(m)
    h: SparseReal,
}

impl Evaluation {
    // |1 + w|^2, where w = u + vi
    fn w_plus_1_squared(&self, w: u64) -> BigExponentFloat {
        let u_plus_1 = self.u.rounded(w).0.add_prec(BigExponentFloat::ONE, w).0;
        let v = self.v.rounded(w).0;
        u_plus_1.square_prec(w).0.add_prec(v.square_prec(w).0, w).0
    }

    // The Newton step H(m) / H'(m), where H'(m) = |1 + w|^2 / m. It is a step for m, or for the
    // unknown, which is m or -m plus a constant.
    fn newton_step(&self, unknown: Unknown, w: u64) -> BigExponentFloat {
        let numerator = self.h.rounded(w).0.mul_prec(self.v.rounded(w).0, w).0;
        let step = numerator.div_prec(self.w_plus_1_squared(w), w).0;
        if unknown == Unknown::Argument {
            -step
        } else {
            step
        }
    }
}

// How many bits of accuracy are lost if the error of the unknown is relatively less than
// 2^(-`bits`). This is negative if x is more accurate than the unknown.
fn lost_bits(x: &SparseReal, bits: u64) -> Integer {
    let bits = Integer::from(bits);
    match (x.leading_exponent(), x.error_exponent()) {
        (_, None) => -bits,
        (None, _) => bits,
        (Some(e), Some(error)) => min(error - e, Integer::ZERO) + bits,
    }
}

impl WrightOmegaArgument {
    // A number that rounds to `prec` bits, with any rounding mode, in the same way as x / d, or
    // `None` if it can't be found because of the error of x.
    fn unrounded_quotient(&self, x: &SparseReal, prec: u64) -> Option<BigExponentFloat> {
        if self.d == 1u32 {
            x.unrounded(prec)
        } else {
            x.unrounded_quotient(&SparseReal::new(&self.d), prec, EXACT)
        }
    }

    // c - xd, where c is a or b
    fn difference(&self, c: &BigExponentFloat, x: &SparseReal) -> SparseReal {
        let c = SparseReal::new(c);
        if self.d == 1u32 {
            c.sub(x, EXACT)
        } else {
            c.sub(&x.mul(&SparseReal::new(&self.d), EXACT), EXACT)
        }
    }

    fn quotient(&self, x: &SparseReal, w: u64) -> SparseReal {
        if self.d == 1u32 {
            x.single_term(w)
        } else {
            x.div(&SparseReal::new(&self.d), w).unwrap()
        }
    }

    // B - pi, with about w correct bits
    fn b_minus_pi(&self, w: u64) -> BigExponentFloat {
        let mut pi_prec = w + 16;
        loop {
            let difference = self.difference(&self.b, &pi(pi_prec));
            // B is rational, so the difference is not zero.
            if lost_bits(&difference, w) <= 0u32 {
                return self.quotient(&difference, w).rounded(w).0;
            }
            pi_prec <<= 1;
        }
    }

    // The functions of m, computed with a precision of w bits, or `None` if m isn't known to be in
    // the interval on which H is increasing.
    fn evaluate(&self, unknown: Unknown, x: &SparseReal, w: u64) -> Option<Evaluation> {
        let b_minus = |x: &SparseReal| self.quotient(&self.difference(&self.b, x), w);
        let (v, t) = match unknown {
            Unknown::Imaginary => (x.clone(), b_minus(x)),
            Unknown::Argument => (b_minus(x), x.clone()),
            Unknown::Supplement => {
                let t = pi(w).sub(x, EXACT).single_term(w);
                (b_minus(&t), t)
            }
        };
        // If t is between -3 and 6, and its sine is positive, then t is between 0 and pi.
        let angle = if unknown == Unknown::Supplement {
            x
        } else {
            &t
        };
        if v.sign() != Some(Greater) || !(-2i32..=5).contains(&angle.rounded(64).0) {
            return None;
        }
        let (sin, mut cos) = angle.sin_cos(w);
        if sin.sign() != Some(Greater) {
            return None;
        }
        if unknown == Unknown::Supplement {
            cos = cos.neg();
        }
        let abs = v.div(&sin, w)?;
        let u = abs.mul(&cos, EXACT).single_term(w);
        let ln_abs = abs.ln(w)?;
        let h = u
            .add(&ln_abs, EXACT)
            .sub(&self.quotient(&SparseReal::new(&self.a), w), EXACT);
        Some(Evaluation { v, t, u, ln_abs, h })
    }

    // e^(A + Bi), with an absolute error in each part of about 2^-w times its absolute value
    fn exponential(&self, w: u64) -> (SparseReal, SparseReal) {
        let a = self.quotient(&SparseReal::new(&self.a), w + 2 + self.a_bits());
        let (x, a_error) = a.rounded(w + 2 + self.a_bits());
        let r = x.exp_prec(w).0;
        // The error of A is less than 1 / 2, so the relative error of e^A is less than twice that.
        let r_exponent = r.get_exponent().unwrap();
        let mut error = r_exponent - Integer::from(w);
        if let Some(e) = a_error {
            error = max(error, r_exponent + e + Integer::ONE);
        }
        let r = SparseReal::from_terms(vec![r], Some(error + Integer::ONE), EXACT);
        let (sin, cos) = self.quotient(&SparseReal::new(&self.b), w).sin_cos(w);
        (r.mul(&cos, EXACT), r.mul(&sin, EXACT))
    }

    // The number of bits of A before the binary point
    fn a_bits(&self) -> u64 {
        bits_above(&self.a.div_prec_ref_ref(&self.d, 1).0)
    }

    // ew + 1, where w is e^z, if both parts of z + 1 - pi i are less than 1 in absolute value. The
    // branch point of the Lambert W function is at -1 / e. `b_minus_pi` has w bits.
    fn branch_point_distance(
        &self,
        b_minus_pi: &BigExponentFloat,
        w: u64,
    ) -> Option<ComplexBigExponentFloat> {
        let a_plus_1 = self
            .quotient(
                &SparseReal::new(&self.a).add(&SparseReal::new(&self.d), EXACT),
                w,
            )
            .rounded(w)
            .0;
        let is_small = |x: &BigExponentFloat| x.get_exponent().is_none_or(|e| *e <= 0u32);
        (is_small(&a_plus_1) && is_small(b_minus_pi)).then(|| {
            // e^z = -e^(z - pi i)
            -ComplexBigExponentFloat {
                real: a_plus_1,
                imaginary: b_minus_pi.clone(),
            }
            .exp_x_minus_1_prec(w, w)
            .0
        })
    }

    // A number close to w. If B < pi, w is W_0(e^z), where W_0 is a branch of the Lambert W
    // function.
    fn initial_approximation(
        &self,
        b_minus_pi: BigExponentFloat,
        distance: Option<ComplexBigExponentFloat>,
        w: u64,
    ) -> ComplexBigExponentFloat {
        const THREE_HALVES: BigExponentFloat =
            BigExponentFloat::const_from_unsigned_times_power_of_2(3, -1);
        let is_below_pi = b_minus_pi < 0u32;
        if let Some(distance) = distance
            && max(
                distance.real.get_exponent(),
                distance.imaginary.get_exponent(),
            )
            .is_none_or(|e| *e < 0u32)
        {
            return branch_point_approximation(distance, !is_below_pi, w);
        }
        let mut z = ComplexBigExponentFloat {
            real: self.a.div_prec_ref_ref(&self.d, w).0,
            imaginary: self.b.div_prec_ref_ref(&self.d, w).0,
        };
        if is_below_pi && z.real < THREE_HALVES {
            let (real, imaginary) = self.exponential(w);
            let y = ComplexBigExponentFloat {
                real: real.rounded(w).0,
                imaginary: imaginary.rounded(w).0,
            };
            w0_approximation(y, w)
        } else if !is_below_pi && b_minus_pi < 2u32 && z.real < 0u32 {
            // Close to the line on which the function is discontinuous, the imaginary part may be
            // tiny. It is accurate if l is z - pi i and w is l - ln(-l) + ....
            z.imaginary = b_minus_pi;
            let ln = (-&z).ln_prec(w, w).0;
            z.sub_prec(ln, w, w).0
        } else {
            // w = z - ln(z) + ln(z) / z + ...
            let ln = z.ln_prec_ref(w, w).0;
            let quotient = ln.div_prec_ref_ref(&z, w, w).0;
            z.sub_prec(ln, w, w).0.add_prec(quotient, w, w).0
        }
    }

    // Newton's method for the unknown, with a fixed precision, starting from x. The iterates are
    // kept between 0 and `high`, and these bounds are updated by the signs of H, and split if a
    // step leaves them, or if there have been many steps. The result is `None` if there are more
    // than `max_steps` steps.
    fn newton(
        &self,
        unknown: Unknown,
        mut x: BigExponentFloat,
        mut high: BigExponentFloat,
        w: u64,
        max_steps: u64,
    ) -> Option<BigExponentFloat> {
        const MIN_SPLIT_STEP: u64 = 16;
        let mut low = BigExponentFloat::ZERO;
        for i in 0..max_steps {
            let mut next = None;
            if x > low && x < high {
                let is_less = if let Some(evaluation) =
                    self.evaluate(unknown, &SparseReal::new(&x), w)
                {
                    let step = evaluation.newton_step(unknown, w);
                    let new_x = x.sub_prec_ref_ref(&step, w).0;
                    let h = evaluation.h.rounded(w).0;
                    let is_small =
                        |y: &BigExponentFloat, bound| y.get_exponent().is_none_or(|e| *e <= bound);
                    // If m is close to B, the step for m may be small even though m is not close to
                    // the solution. But then H(m) is close to u. The steps for the other unknowns
                    // are not small in this case.
                    let is_h_small = || {
                        let u = evaluation.u.rounded(1).0;
                        let u_exponent = max(exponent_or(&u, &Integer::ZERO), Integer::ZERO);
                        is_small(&h, u_exponent - const { Integer::const_from_unsigned(3) })
                    };
                    if is_small(
                        &step,
                        x.get_exponent().unwrap() - const { Integer::const_from_unsigned(20) },
                    ) && (unknown != Unknown::Imaginary || is_h_small())
                    {
                        return Some(new_x);
                    }
                    next = Some(new_x);
                    (h < 0u32) != (unknown == Unknown::Argument)
                } else {
                    // The unknown is only too small if B - m is too great.
                    unknown == Unknown::Imaginary
                        && self
                            .difference(&(&self.b - &self.d), &SparseReal::new(&x))
                            .rounded(1)
                            .0
                            > 0u32
                };
                if is_less {
                    low = x;
                } else {
                    high = x;
                }
            }
            x = next
                .filter(|x| *x > low && *x < high && (i < MIN_SPLIT_STEP || i.even()))
                .unwrap_or_else(|| split(&low, &high, w));
        }
        None
    }

    // An approximation of the unknown with a relative error of about 2^-`target`, given one with
    // about 20 correct bits. `extra` bits are added to the precisions, because of the condition of
    // the equation. If `is_retry`, the convergence is not predicted, but observed.
    fn refined(
        &self,
        unknown: Unknown,
        mut x: BigExponentFloat,
        target: u64,
        extra: u64,
        is_retry: bool,
    ) -> Option<BigExponentFloat> {
        const MAX_STEPS: usize = 100;
        let mut bits = 20;
        for _ in 0..MAX_STEPS {
            let next_bits = min(target, bits << 1);
            let w = next_bits + extra;
            let evaluation = self.evaluate(unknown, &SparseReal::new(&x), w)?;
            let step = evaluation.newton_step(unknown, min(w, bits + 64));
            let correct_bits = step.get_exponent().map_or(target, |e| {
                let old_bits = u64::saturating_from(&(x.get_exponent().unwrap() - e));
                if is_retry {
                    old_bits
                } else {
                    // The relative error after the step is about the square of the relative step.
                    (old_bits << 1).saturating_sub(8 + bits_below(&evaluation.w_plus_1_squared(1)))
                }
            });
            x.sub_prec_assign(step, w);
            bits = min(correct_bits, next_bits);
            if bits >= target {
                return Some(x);
            }
            bits = max(bits, 8);
        }
        None
    }

    // The parts of w, or `None` for a part that is not known yet, computed with a working precision
    // of w bits. `retry_bits` is 0 at first, and grows if this has to be called again; it is added
    // to the other precisions, so that a failure of Newton's method can't be repeated forever. See
    // `unrounded`.
    fn parts(
        &self,
        precs: [u64; 2],
        w: u64,
        retry_bits: u64,
    ) -> Option<[Option<BigExponentFloat>; 2]> {
        const MIN_MAX_STEPS: u64 = 200;
        const FIRST_BITS: u64 = 40;
        let b_minus_pi = self.b_minus_pi(64);
        let distance = self.branch_point_distance(&b_minus_pi, 64);
        let nearness = distance.as_ref().map_or(0, |z| {
            let bits = |x: &BigExponentFloat| if *x == 0u32 { u64::MAX } else { bits_below(x) };
            min(bits(&z.real), bits(&z.imaginary))
        });
        let mut start_prec = 64
            + exponent_size(&self.a)
            + exponent_size(&self.b)
            + exponent_size(&self.d)
            + nearness
            + bits_below(&b_minus_pi)
            + retry_bits;
        let is_below_pi = b_minus_pi < 0u32;
        if is_below_pi && self.a < 0u32 {
            // v is about e^A sin(B), and H contains its logarithm.
            start_prec += self.a_bits();
        }
        let approximation = self.initial_approximation(b_minus_pi, distance, start_prec);
        let [u, v] = [approximation.real, approximation.imaginary];
        let t = v.atan2_prec_ref_ref(&u, start_prec).0;
        let supplement = v.atan2_prec_ref_val(-u, start_prec).0;
        // This is greater than B, but not by much.
        let b = self.b.div_prec_round_ref_ref(&self.d, start_prec, Up).0
            * const { BigExponentFloat::const_from_unsigned_times_power_of_2(17, -4) };
        let four = BigExponentFloat::power_of_2(2i64);
        let (unknown, x, high) = if !is_below_pi && supplement <= v && supplement <= t {
            (Unknown::Supplement, supplement, four)
        } else if v <= t {
            (Unknown::Imaginary, v, b)
        } else {
            (Unknown::Argument, t, if b < four { b } else { four })
        };
        let x = self.newton(unknown, x, high, start_prec, MIN_MAX_STEPS + retry_bits)?;
        let evaluation = self.evaluate(unknown, &SparseReal::new(&x), start_prec)?;
        // This includes the condition of the unknown.
        let error = evaluation.h.error_exponent()?
            + evaluation.v.leading_exponent()?
            + Integer::from(start_prec)
            - evaluation.w_plus_1_squared(start_prec).get_exponent()?
            - x.get_exponent()?;
        let extra = u64::saturating_from(&error) + 16 + retry_bits;
        // How much more accurate the unknown has to be than the parts. This is only an estimate, so
        // x need not be this accurate.
        let with_error = |x: &BigExponentFloat, bits: u64| {
            let error = x.get_exponent().unwrap() - Integer::from(bits);
            SparseReal::from_terms(vec![x.clone()], Some(error), EXACT)
        };
        let evaluation = self.evaluate(unknown, &with_error(&x, FIRST_BITS), start_prec)?;
        let lost = |x: &SparseReal, y: &SparseReal| {
            min(lost_bits(x, FIRST_BITS), lost_bits(y, FIRST_BITS))
        };
        let lost = max(
            lost(&evaluation.u, &self.difference(&self.a, &evaluation.ln_abs)),
            lost(&evaluation.v, &self.difference(&self.b, &evaluation.t)),
        );
        let target = max(u64::saturating_from(&(lost + Integer::from(w))), 20) + 10;
        let x = self.refined(unknown, x, target, extra, retry_bits != 0)?;
        let test_prec = target + extra;
        let radius = &x >> (target - 4);
        let low = x.sub_prec_round_ref_ref(&radius, test_prec, Floor).0;
        let high = x.add_prec_round_ref_ref(&radius, test_prec, Ceiling).0;
        let sign = |x: BigExponentFloat| {
            self.evaluate(unknown, &SparseReal::new(&x), test_prec)?
                .h
                .sign()
        };
        let signs = (sign(low)?, sign(high)?);
        if signs
            != if unknown == Unknown::Argument {
                (Greater, Less)
            } else {
                (Less, Greater)
            }
        {
            return None;
        }
        // The exact value of the unknown is between `low` and `high`.
        let evaluation = self.evaluate(unknown, &with_error(&x, target - 5), test_prec)?;
        // u = A - ln|w| and v = B - t may be extremely close to A and B.
        Some([
            evaluation.u.unrounded(precs[0]).or_else(|| {
                self.unrounded_quotient(&self.difference(&self.a, &evaluation.ln_abs), precs[0])
            }),
            evaluation.v.unrounded(precs[1]).or_else(|| {
                self.unrounded_quotient(&self.difference(&self.b, &evaluation.t), precs[1])
            }),
        ])
    }

    // A part of w, if A = 1 and B is small, or `None` if this isn't accurate enough. d is 1.
    //
    // The function w -> w + ln(w) maps 1 to 1, and if |p| = 1 / 2, |p + ln(1 + p)| >= 2|p| - |p|^2
    // / 2 - |p|^3 / 3 - ... > 4 / 5. So the inverse function is analytic, and differs from 1 by
    // less than 1 / 2, if |z - 1| < 4 / 5. Therefore the coefficient of (z - 1)^n in its power
    // series is at most (5 / 4)^n / 2 in absolute value, and if |z - 1| <= 1 / 4, the terms from
    // the nth on add up to less than (5|z - 1| / 4)^n. The series starts with 1 + y / 2 + y^2 / 16
    // - y^3 / 192, where y = z - 1.
    fn part_near_1(&self, is_imaginary: bool, prec: u64) -> Option<BigExponentFloat> {
        let b = &self.b;
        let b_exponent = b.get_exponent().unwrap();
        if self.a != 1u32 || *b_exponent > -4i32 {
            return None;
        }
        // 5B / 4 < 2^(b_exponent + 1/3)
        let error = |n: u32| Integer::TWO.add_mul(b_exponent, Integer::from(n));
        if is_imaginary {
            // (96B + B^3) / 192
            let terms = vec![b * const { BigExponentFloat::const_from_unsigned(96) }, b.pow(3u64)];
            // The error is also multiplied by 192 < 2^8.
            SparseReal::from_terms(
                terms,
                Some(error(5) + const { Integer::const_from_unsigned(8) }),
                EXACT,
            )
            .unrounded_quotient(
                &SparseReal::new(&const { BigExponentFloat::const_from_unsigned(192) }),
                prec,
                EXACT,
            )
        } else {
            let terms = vec![BigExponentFloat::ONE, -(b.square() >> 4u32)];
            SparseReal::from_terms(terms, Some(error(4)), EXACT).unrounded(prec)
        }
    }

    // The parts of w, or `None` for a part that is not known, if B < 3 and A is so negative that w
    // is close to y = e^z.
    //
    // w is W_0(y), which is the sum of (-n)^(n - 1) y^n / n! for n > 0. If |y| <= 1 / 8, the terms
    // after the first add up to less than 2(e|y|)^2, and their imaginary parts to less than
    // 2e|Im(y)|(e|y|), as in `LambertWArgument::series_part`.
    fn parts_near_0(&self, precs: [u64; 2], w: u64) -> Option<[Option<BigExponentFloat>; 2]> {
        // ln(2) < 7 / 10
        let bound = BigExponentFloat::from(min(precs[0], precs[1]) * 7 / 10 + 3);
        if self.a > -(bound * &self.d)
            || self.b > &self.d * const { BigExponentFloat::const_from_unsigned(3) }
        {
            return None;
        }
        let (mut real, mut imaginary) = self.exponential(w);
        let four = const { Integer::const_from_unsigned(4) };
        let imaginary_exponent = imaginary.exponent()?;
        let exponent = max(real.exponent()?, imaginary_exponent.clone()) + Integer::ONE;
        real.add_error((&exponent << 1u32) + &four);
        imaginary.add_error(exponent + imaginary_exponent + four);
        Some([real.unrounded(precs[0]), imaginary.unrounded(precs[1])])
    }

    // The parts of w, not yet rounded: rounding either part of the result to the corresponding
    // precision, with any rounding mode, gives the same value and `Ordering` as rounding that part
    // of the exact value.
    //
    // The parts are irrational, which follows from Schanuel's conjecture. This has been formalized
    // in Lean, as part of the Azurite project.
    fn unrounded(&self, precs: [u64; 2]) -> [BigExponentFloat; 2] {
        let mut found = [None, None];
        if self.d == 1u32 {
            found = [self.part_near_1(false, precs[0]), self.part_near_1(true, precs[1])];
        }
        let first_w = working_prec(max(precs[0], precs[1]));
        let mut w = first_w;
        let mut increment = Limb::WIDTH;
        loop {
            for i in 0..2 {
                if found.iter().any(Option::is_none)
                    && let Some(parts) = if i == 0 {
                        self.parts_near_0(precs, w)
                    } else {
                        self.parts(precs, w, w - first_w)
                    }
                {
                    for (old, new) in found.iter_mut().zip(parts) {
                        if old.is_none() {
                            *old = new;
                        }
                    }
                }
            }
            if let [Some(_), Some(_)] = &found {
                return found.map(Option::unwrap);
            }
            w += increment;
            increment = w >> 1;
        }
    }
}

// pi, computed with a precision of w bits
fn pi(w: u64) -> SparseReal {
    SparseReal::from_terms(
        vec![BigExponentFloat::pi_prec(w).0],
        Some(Integer::TWO - Integer::from(w)),
        EXACT,
    )
}

// Whether x < pi, where x >= 0
fn is_below_pi(x: &BigExponentFloat) -> bool {
    *x < 3u32
        || *x < 4u32
            && WrightOmegaArgument {
                a: BigExponentFloat::ZERO,
                b: x.clone(),
                d: BigExponentFloat::ONE,
            }
            .b_minus_pi(1)
                < 0u32
}

// If w, the value of the Wright omega function at A + Bi, is so close to 0 that its parts are far
// below the least positive `Float`, returns numbers that are, too, and have the same signs. x is A
// and y is |B|, or slightly greater numbers. `cos` computes the cosine of B with a precision of 1
// bit.
//
// If A <= -2^31 and |B| < pi, w is e^z(1 + r) with |r| < 2^(-2^31).
fn far_underflow<F: FnOnce() -> BigExponentFloat>(
    x: &BigExponentFloat,
    y: &BigExponentFloat,
    cos: F,
) -> Option<[BigExponentFloat; 2]> {
    const BOUND: BigExponentFloat = BigExponentFloat::const_from_signed_times_power_of_2(-1, 31);
    if !x.is_finite() || *x > BOUND || !y.is_finite() || !is_below_pi(y) {
        return None;
    }
    let cos = cos();
    let tiny = power_of_2_integer(-Integer::power_of_2(40));
    (*cos.get_exponent()? > -0x40000000i32).then(|| {
        let imaginary = if *y == 0u32 {
            BigExponentFloat::ZERO
        } else {
            tiny.clone()
        };
        [if cos > 0u32 { tiny } else { -tiny }, imaginary]
    })
}

// The parts of the Wright omega function of z, not yet rounded, as in
// `WrightOmegaArgument::unrounded`. z may be real, infinite, or NaN. If `is_float`, the parts will
// be converted to `Float`s.
//
// If the real part of z tends to -infinity, w is close to e^z if |Im(z)| < pi, and to z - ln(-z) -+
// pi i otherwise.
pub(crate) fn unrounded_wright_omega(
    z: &ComplexBigExponentFloat,
    is_float: bool,
    precs: [u64; 2],
) -> [BigExponentFloat; 2] {
    let (a, b) = (&z.real, &z.imaginary);
    let b_abs = if *b < 0u32 { -b } else { b.clone() };
    let [real, imaginary] = if b.is_infinite() {
        let real = if a.is_nan() || *a == BigExponentFloat::INFINITY {
            a.clone()
        } else {
            BigExponentFloat::NEGATIVE_INFINITY
        };
        [real, BigExponentFloat::INFINITY]
    } else if *a == BigExponentFloat::INFINITY {
        [BigExponentFloat::INFINITY, b_abs]
    } else if b.is_nan() || a.is_nan() && *b != 0u32 {
        [const { BigExponentFloat::NAN }; 2]
    } else if is_float && let Some(parts) = far_underflow(a, &b_abs, || b_abs.cos_prec_ref(1).0) {
        parts
    } else if *b == 0u32 {
        let real = unrounded_real(precs[0], |p| a.wright_omega_prec_round_ref(p, Down));
        [real, BigExponentFloat::ZERO]
    } else if !a.is_infinite() {
        WrightOmegaArgument {
            a: a.clone(),
            b: b_abs,
            d: BigExponentFloat::ONE,
        }
        .unrounded(precs)
    } else if is_below_pi(&b_abs) {
        [const { BigExponentFloat::ZERO }; 2]
    } else {
        let mut w = working_prec(precs[1]);
        let b_abs = SparseReal::new(&b_abs);
        let imaginary = loop {
            if let Some(x) = b_abs.sub(&pi(w), EXACT).unrounded(precs[1]) {
                break x;
            }
            w <<= 1;
        };
        [BigExponentFloat::NEGATIVE_INFINITY, imaginary]
    };
    // The function maps conjugates to conjugates.
    [real, if *b < 0u32 { -imaginary } else { imaginary }]
}

// This is `unrounded_wright_omega` for a `GaussianRational`.
pub(crate) fn unrounded_wright_omega_rational(
    z: &GaussianRational,
    is_float: bool,
    precs: [u64; 2],
) -> [BigExponentFloat; 2] {
    if let Ok(z) = ComplexBigExponentFloat::try_from(z) {
        return unrounded_wright_omega(&z, is_float, precs);
    }
    let numerator = z.numerator_ref();
    let is_negative = numerator.imaginary < 0u32;
    let a = BigExponentFloat::from(&numerator.real);
    let b = BigExponentFloat::from(numerator.imaginary.unsigned_abs_ref());
    let d = BigExponentFloat::from(z.denominator_ref());
    let [real, imaginary] = if is_float
        && let Some(parts) = far_underflow(
            &a.div_prec_round_ref_ref(&d, 64, Ceiling).0,
            &b.div_prec_round_ref_ref(&d, 64, Ceiling).0,
            || BigExponentFloat::cos_rational_prec(z.imaginary(), 1).0,
        ) {
        parts
    } else if b == 0u32 {
        let x = z.real();
        let real = unrounded_real(precs[0], |p| {
            BigExponentFloat::wright_omega_rational_prec_round_ref(&x, p, Down)
        });
        [real, BigExponentFloat::ZERO]
    } else {
        WrightOmegaArgument { a, b, d }.unrounded(precs)
    };
    [real, if is_negative { -imaginary } else { imaginary }]
}
