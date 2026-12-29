// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::big_exponent_float::arithmetic::sum::sum_helper;
use crate::big_exponent_float::exponential::exp::power_of_2_integer;
use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::arithmetic::sparse::{EXACT, SparseReal};
use crate::complex_big_exponent_float::hyperbolic::sinh_cosh::unrounded_real;
use crate::complex_big_exponent_float::rounding::{is_decisive_absolute, refine, working_prec};
use alloc::vec::Vec;
use core::cmp::{max, min};
use malachite_base::num::arithmetic::traits::{NegAssign, Parity, Pow, PowerOf2};
use malachite_base::num::basic::integers::PrimitiveInt;
use malachite_base::num::basic::traits::{Infinity, NaN, NegativeInfinity, One, Two, Zero};
use malachite_base::num::comparison::traits::PartialOrdAbs;
use malachite_base::num::conversion::traits::SaturatingFrom;
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::num::number_theory::traits::{BinomialCoefficient, Factorial};
use malachite_base::rounding_modes::RoundingMode::*;
use malachite_nz::integer::Integer;
use malachite_nz::natural::Natural;
use malachite_nz::platform::Limb;
use malachite_q::gaussian_rational::GaussianRational;

// The number z = (a + bi) / d, where d is positive, and a or b is nonzero.
//
// Let w = u + vi be a value of a branch of the Lambert W function at z, in the upper half-plane.
// Then w + ln(w) = ln|z| + ti, where t is an argument of z, and 0 < v < t. For a real number m, let
// S(m) = b cos(m) - a sin(m) = |a + bi|sin(t - m) and C(m) = a cos(m) + b sin(m) = |a + bi|cos(t -
// m). Since we^w = z,
// - u = vC(v) / S(v), and
// - v is the zero of H(m) = mC(m) / S(m) + ln(md / S(m)).
//
// H is increasing on the interval max(0, t - pi) < m < t, on which S is positive, and v is its only
// zero there. So the signs of H on both sides of an approximation of v prove how accurate it is, no
// matter how it was found. This has been formalized in Lean, as part of the Azurite project.
struct LambertWArgument {
    a: BigExponentFloat,
    b: BigExponentFloat,
    d: BigExponentFloat,
}

// The value of a function at m, or at every number that is close enough to m, with the exponents of
// error bounds: the errors are less than 2 to the power of these.
struct Evaluation {
    // mC(m) / S(m)
    u: BigExponentFloat,
    u_error: Integer,
    h: BigExponentFloat,
    h_error: Integer,
    // How many bits are lost by cancellation in S and C
    loss: u64,
}

impl Evaluation {
    // |1 + w|^2, where w = u + vi
    fn w_plus_1_squared(&self, v: &BigExponentFloat, w: u64) -> BigExponentFloat {
        let u_plus_1_squared = self
            .u
            .add_prec_ref_val(BigExponentFloat::ONE, w)
            .0
            .square_prec(w)
            .0;
        u_plus_1_squared.add_prec(v.square_prec_ref(w).0, w).0
    }

    // The Newton step H(v) / H'(v) at v, where H'(v) = |1 + w|^2 / v
    fn newton_step(&self, v: &BigExponentFloat, w: u64) -> BigExponentFloat {
        let numerator = self.h.mul_prec_ref_ref(v, w).0;
        numerator.div_prec(self.w_plus_1_squared(v, w), w).0
    }
}

fn two_pi_times(k: &Integer, w: u64) -> BigExponentFloat {
    let two_k = BigExponentFloat::from(k) << 1u32;
    BigExponentFloat::pi_prec(w).0.mul_prec(two_k, w).0
}

fn sum(terms: &[BigExponentFloat], prec: u64) -> BigExponentFloat {
    sum_helper(terms.iter(), prec, Nearest).0
}

// The exponent of x, or that of a number that is negligible if x is 0
pub(crate) fn exponent_or(x: &BigExponentFloat, default: &Integer) -> Integer {
    x.get_exponent().unwrap_or(default).clone()
}

// The number of bits before the binary point
pub(crate) fn bits_above(x: &BigExponentFloat) -> u64 {
    x.get_exponent().map_or(0, u64::saturating_from)
}

// The number of zeros after the binary point
pub(crate) fn bits_below(x: &BigExponentFloat) -> u64 {
    x.get_exponent().map_or(0, |e| u64::saturating_from(&-e))
}

pub(crate) fn exponent_size(x: &BigExponentFloat) -> u64 {
    x.get_exponent()
        .map_or(0, SignificantBits::significant_bits)
}

// A number between `low` and `high`, where 0 <= `low` < `high`. If the bounds have very different
// exponents, the exponent of the result is between theirs, so that few steps are needed to reach
// even an extremely small number.
pub(crate) fn split(low: &BigExponentFloat, high: &BigExponentFloat, w: u64) -> BigExponentFloat {
    let high_exponent = high.get_exponent().unwrap();
    let shift = if let Some(low_exponent) = low.get_exponent() {
        (high_exponent - low_exponent) >> 1u32
    } else {
        Integer::from(high_exponent.unsigned_abs_ref()) + Integer::ONE
    };
    if shift > 1u32 {
        high * power_of_2_integer(-shift)
    } else {
        low.add_prec_ref_ref(high, w).0 >> 1u32
    }
}

fn complex_ratio(n: u32, d: u32, w: u64) -> ComplexBigExponentFloat {
    ComplexBigExponentFloat::from(
        BigExponentFloat::from(n)
            .div_prec(BigExponentFloat::from(d), w)
            .0,
    )
}

// A number close to W_0(z), or, if `is_other_branch`, to the value of the branch that meets W_0 at
// the branch point, -1 / e, if `distance`, which is ez + 1, is small.
//
// If p = sqrt(2(ez + 1)), then w = -1 + p - p^2 / 3 + 11p^3 / 72 - ... on one of the branches, and
// the same with -p on the other one.
pub(crate) fn branch_point_approximation(
    distance: ComplexBigExponentFloat,
    is_other_branch: bool,
    w: u64,
) -> ComplexBigExponentFloat {
    let one = ComplexBigExponentFloat::from(BigExponentFloat::ONE);
    let mut p = (distance << 1u32).sqrt_prec(w, w).0;
    if is_other_branch {
        p.neg_assign();
    }
    // -1 + p(1 + p(-1 / 3 + 11p / 72))
    let mut x = complex_ratio(11, 72, w).mul_prec_val_ref(&p, w, w).0;
    x.sub_prec_assign(complex_ratio(1, 3, w), w, w);
    x.mul_prec_assign_ref(&p, w, w);
    x.add_prec_assign_ref(&one, w, w);
    x.mul_prec_assign(p, w, w);
    x.sub_prec(one, w, w).0
}

// A number close to W_0(z)
pub(crate) fn w0_approximation(z: ComplexBigExponentFloat, w: u64) -> ComplexBigExponentFloat {
    LambertWArgument::new(z.real, z.imaginary, BigExponentFloat::ONE)
        .initial_approximation(&Integer::ZERO, w)
}

impl LambertWArgument {
    const fn new(a: BigExponentFloat, b: BigExponentFloat, d: BigExponentFloat) -> Self {
        Self { a, b, d }
    }

    fn with_prec(&self, prec: u64) -> ComplexBigExponentFloat {
        ComplexBigExponentFloat {
            real: self.a.div_prec_ref_ref(&self.d, prec).0,
            imaginary: self.b.div_prec_ref_ref(&self.d, prec).0,
        }
    }

    // The argument of z plus 2 pi k, with an error of less than 1 / 16
    fn total_argument(&self, k: &Integer) -> BigExponentFloat {
        let prec = k.significant_bits() + 80;
        self.b
            .atan2_prec_ref_ref(&self.a, prec)
            .0
            .add_prec(two_pi_times(k, prec), prec)
            .0
    }

    // The functions u and H at every number whose distance from m is less than 2^`spread`, or at m
    // only, if `spread` is `None`. The result is `None` if S(m) isn't known to be positive with
    // some accuracy. m is positive.
    fn evaluate(
        &self,
        m: &BigExponentFloat,
        spread: Option<&Integer>,
        w: u64,
    ) -> Option<Evaluation> {
        let (a, b) = (&self.a, &self.b);
        let w_i = Integer::from(w);
        let (s, c, _, _) = m.sin_cos_prec_ref(w);
        // The derivatives of the sine and cosine are at most 1.
        let trig_error = |x: &BigExponentFloat| {
            let e = x.get_exponent().unwrap() - &w_i;
            match spread {
                None => e,
                Some(spread) => max(&e, spread) + Integer::ONE,
            }
        };
        let (s_error, c_error) = (trig_error(&s), trig_error(&c));
        // p cos(m) + q sin(m), with its error, and the number of bits that are lost
        let combination = |p: &BigExponentFloat, q: &BigExponentFloat| {
            let terms = [p * &c, q * &s];
            let greatest = max(terms[0].get_exponent(), terms[1].get_exponent())
                .unwrap()
                .clone();
            let value = sum(&terms, w);
            let error = max(
                p.get_exponent().map(|e| e + &c_error),
                q.get_exponent().map(|e| e + &s_error),
            )
            .unwrap();
            let error = max(error, &greatest - &w_i) + Integer::TWO;
            let loss = &greatest - exponent_or(&value, &(&greatest - &w_i));
            (value, error, u64::saturating_from(&loss))
        };
        let (big_s, big_s_error, s_loss) = combination(b, &-a);
        let (big_c, big_c_error, c_loss) = combination(a, b);
        if big_s <= 0u32 {
            return None;
        }
        // The relative error of m / S(m) is less than 2^`relative_error`.
        let mut relative_error = max(
            big_s_error - big_s.get_exponent().unwrap() + Integer::ONE,
            -&w_i,
        );
        if let Some(spread) = spread {
            relative_error = max(
                relative_error,
                spread - m.get_exponent().unwrap() + Integer::ONE,
            );
        }
        relative_error += const { Integer::const_from_unsigned(3) };
        if relative_error > -4i32 {
            return None;
        }
        let quotient = m.div_prec_ref_val(big_s, w).0;
        let u = quotient.mul_prec_ref_val(big_c, w).0;
        let quotient_exponent = quotient.get_exponent().unwrap().clone();
        let mut u_error = quotient_exponent + big_c_error;
        if let Some(e) = u.get_exponent() {
            u_error = max(u_error, e + &relative_error);
        }
        u_error += Integer::TWO;
        let ln = quotient.mul_prec_val_ref(&self.d, w).0.ln_prec(w).0;
        let ln_error = max(
            exponent_or(&ln, &relative_error) - &w_i,
            &relative_error + Integer::ONE,
        ) + Integer::ONE;
        let h = u.add_prec_ref_val(ln, w).0;
        let h_error = max(
            max(&u_error, &ln_error),
            &(exponent_or(&h, &u_error) - &w_i),
        ) + Integer::TWO;
        Some(Evaluation {
            u,
            u_error,
            h,
            h_error,
            loss: s_loss + c_loss,
        })
    }

    // Whether v is less than m, or `None` if that is not known. t is an approximation of the
    // argument.
    fn is_v_less(&self, t: &BigExponentFloat, m: &BigExponentFloat, w: u64) -> Option<bool> {
        if *m <= 0u32 {
            return None;
        }
        // If S(m) is positive and t - m is between -3 and 6, then t - m is between 0 and pi.
        let difference = t.sub_prec_ref_ref(m, 64).0;
        if !(-2i32..=5).contains(&difference) {
            return None;
        }
        let evaluation = self.evaluate(m, None, w)?;
        evaluation
            .h
            .get_exponent()
            .is_some_and(|e| *e > evaluation.h_error)
            .then_some(evaluation.h > 0u32)
    }

    // ez + 1, where w is large enough to account for the cancellation
    fn branch_point_distance(&self, w: u64) -> ComplexBigExponentFloat {
        let e_prec = w + self.a.get_prec().unwrap_or(1) + self.d.get_prec().unwrap();
        let e = BigExponentFloat::e_prec(e_prec).0;
        let quotient = |x: BigExponentFloat| x.div_prec_val_ref(&self.d, w).0;
        ComplexBigExponentFloat {
            real: quotient(sum(&[&e * &self.a, self.d.clone()], w)),
            imaginary: quotient(e.mul_prec_val_ref(&self.b, w).0),
        }
    }

    // A number close to w
    fn initial_approximation(&self, k: &Integer, w: u64) -> ComplexBigExponentFloat {
        const ONE: BigExponentFloat = BigExponentFloat::ONE;
        const NEGATIVE_ONE_HALF: BigExponentFloat =
            BigExponentFloat::const_from_signed_times_power_of_2(-1, -1);
        let real = |x: BigExponentFloat| ComplexBigExponentFloat::from(x);
        let ratio = |n: u32, d: u32| complex_ratio(n, d, w);
        let add = |x: ComplexBigExponentFloat, y: ComplexBigExponentFloat| x.add_prec(y, w, w).0;
        let mul = |x: &ComplexBigExponentFloat, y: &ComplexBigExponentFloat| {
            x.mul_prec_ref_ref(y, w, w).0
        };
        let z = self.with_prec(w);
        let distance = self.branch_point_distance(w);
        let is_at_most = |x: &ComplexBigExponentFloat, e: i32| {
            max(x.real.get_exponent(), x.imaginary.get_exponent()).is_none_or(|f| *f <= e)
        };
        // Whether z is close to a real number less than -1 / 2. Then w is not small, and the second
        // and third cases are not accurate.
        let is_near_left_axis = z.real < NEGATIVE_ONE_HALF && z.imaginary.le_abs(&z.real);
        if (*k == 0u32 || *k == 1u32 && z.imaginary < 0u32) && is_at_most(&distance, -1) {
            branch_point_approximation(distance, *k == 1u32, w)
        } else if *k == 0u32 && is_at_most(&z, 2) && !is_near_left_axis {
            // The last case is not accurate if z is close to a real number between 0 and 3, so this
            // one includes all such z. z(1 + 4z / 3) / (1 + 7z / 3 + 5z^2 / 6)
            let numerator = mul(&z, &add(mul(&z, &ratio(4, 3)), real(ONE)));
            let x = add(mul(&z, &ratio(5, 6)), ratio(7, 3));
            let denominator = add(mul(&z, &x), real(ONE));
            numerator.div_prec(denominator, w, w).0
        } else if *k == 1u32
            && z.imaginary < 0u32
            && z.real < 0u32
            && is_at_most(&z, 0)
            && !is_near_left_axis
        {
            // The imaginary part may be tiny here. It is accurate if l is ln(-z) and w is l -
            // ln(-l) + ....
            let l = (-z).ln_prec(w, w).0;
            let ln = (-&l).ln_prec(w, w).0;
            l.sub_prec(ln, w, w).0
        } else {
            // If l is ln(z), then w = l - ln(l) + ln(l) / l + ....
            let mut l = z.ln_prec(w, w).0;
            l.imaginary.add_prec_assign(two_pi_times(k, w), w);
            let ln = l.ln_prec_ref(w, w).0;
            let quotient = ln.div_prec_ref_ref(&l, w, w).0;
            add(l.sub_prec(ln, w, w).0, quotient)
        }
    }

    // Newton's method for v, with a fixed precision, starting from v. The iterates are kept between
    // bounds, which are updated by the signs of H, and split if a step leaves them, or if there
    // have been many steps. The result is `None` if there are more than `max_steps` steps.
    fn newton(
        &self,
        t: &BigExponentFloat,
        mut v: BigExponentFloat,
        w: u64,
        max_steps: u64,
    ) -> Option<BigExponentFloat> {
        const MIN_SPLIT_STEP: u64 = 16;
        let mut low = BigExponentFloat::ZERO;
        let mut high = t.add_prec_ref_val(BigExponentFloat::power_of_2(-4i64), w).0;
        for i in 0..max_steps {
            let mut next = None;
            if v > low && v < high {
                let difference = t.sub_prec_ref_ref(&v, w).0;
                let evaluation = if difference > 5u32 || difference < -1i32 {
                    None
                } else {
                    self.evaluate(&v, None, w)
                };
                // S(v) is negative if v is outside of the interval.
                let is_less = if let Some(evaluation) = &evaluation {
                    let step = evaluation.newton_step(&v, w);
                    let new_v = v.sub_prec_ref_ref(&step, w).0;
                    // Near t, S is tiny and u is huge, so the step may be small even though v is
                    // not close to the solution. But then H(v) is close to u.
                    let is_small =
                        |x: &BigExponentFloat, bound| x.get_exponent().is_none_or(|e| *e <= bound);
                    let u_exponent = max(exponent_or(&evaluation.u, &Integer::ZERO), Integer::ZERO);
                    if is_small(
                        &step,
                        v.get_exponent().unwrap() - const { Integer::const_from_unsigned(20) },
                    ) && is_small(
                        &evaluation.h,
                        u_exponent - const { Integer::const_from_unsigned(3) },
                    ) {
                        return Some(new_v);
                    }
                    next = Some(new_v);
                    evaluation.h < 0u32
                } else {
                    difference > 1u32
                };
                if is_less {
                    low = v;
                } else {
                    high = v;
                }
            }
            v = next
                .filter(|x| *x > low && *x < high && (i < MIN_SPLIT_STEP || i.even()))
                .unwrap_or_else(|| split(&low, &high, w));
        }
        None
    }

    // An approximation of v with a relative error of about 2^-`target`, given one with about 20
    // correct bits. `extra` bits are added to the precisions, because of the condition of the
    // equation and the cancellation.
    fn refined(
        &self,
        mut v: BigExponentFloat,
        target: u64,
        extra: u64,
    ) -> Option<BigExponentFloat> {
        const MAX_STEPS: usize = 100;
        let mut bits = 20;
        for _ in 0..MAX_STEPS {
            let next_bits = min(target, bits << 1);
            let w = next_bits + extra;
            let evaluation = self.evaluate(&v, None, w)?;
            let step = evaluation.newton_step(&v, min(w, bits + 64));
            // The relative error after the step is about the square of the relative step.
            let square = step.get_exponent().map_or(target, |e| {
                (u64::saturating_from(&(v.get_exponent().unwrap() - e)) << 1)
                    .saturating_sub(8 + bits_above(&evaluation.u))
            });
            v.sub_prec_assign(step, w);
            bits = min(square, next_bits);
            if bits >= target {
                return Some(v);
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
        k: &Integer,
        t: &BigExponentFloat,
        precs: [u64; 2],
        w: u64,
        retry_bits: u64,
    ) -> Option<[Option<BigExponentFloat>; 2]> {
        const MIN_MAX_STEPS: u64 = 200;
        let k_bits = k.significant_bits();
        let sizes =
            k_bits + exponent_size(&self.a) + exponent_size(&self.b) + exponent_size(&self.d);
        let distance = self.branch_point_distance(64);
        let mut nearness = bits_below(&distance.real);
        if self.b != 0u32 {
            nearness = min(nearness, bits_below(&distance.imaginary));
        }
        // If k is large, v is about 2 pi k, and an absolute error in v makes the error in vC(v) /
        // S(v) about v times as large. So the bits of k count twice.
        let start_prec = 64 + sizes + k_bits + (nearness << 1) + retry_bits;
        let v = self.newton(
            t,
            self.initial_approximation(k, start_prec).imaginary,
            start_prec,
            MIN_MAX_STEPS + retry_bits,
        )?;
        let evaluation = self.evaluate(&v, None, start_prec)?;
        let u_bits = bits_above(&evaluation.u);
        // This includes the condition of v.
        let extra = evaluation.loss
            + bits_below(&evaluation.w_plus_1_squared(&v, start_prec))
            + (u_bits << 1)
            + sizes
            + 16
            + retry_bits;
        // The condition of u as a function of v
        let u_condition = evaluation.u.get_exponent().map_or(0, |e| {
            u64::saturating_from(&((v.get_exponent().unwrap() << 1u32) - e + Integer::ONE))
        }) + u_bits;
        let target = w + min(u_condition, (w + k_bits) << 1) + 10;
        let v = self.refined(v, target, extra)?;
        let test_prec = target + extra;
        let radius = &v >> (target - 4);
        let low = v.sub_prec_round_ref_ref(&radius, test_prec, Floor).0;
        let high = v.add_prec_round_ref_ref(&radius, test_prec, Ceiling).0;
        if self.is_v_less(t, &low, test_prec) != Some(false)
            || self.is_v_less(t, &high, test_prec) != Some(true)
        {
            return None;
        }
        let v_error = radius.get_exponent().unwrap() + Integer::ONE;
        let evaluation = self.evaluate(&v, Some(&v_error), test_prec)?;
        Some([
            is_decisive_absolute(&evaluation.u, precs[0], &evaluation.u_error)
                .then_some(evaluation.u),
            is_decisive_absolute(&v, precs[1], &v_error).then_some(v),
        ])
    }

    // A part of W_0(z), from the first terms of its power series, or `None` if z is not tiny enough
    // for the working precision w, or if this isn't accurate enough. d is 1.
    //
    // W_0(z) is the sum of (-n)^(n - 1) z^n / n! for n > 0. The terms are computed exactly, because
    // a part may be extremely close to a number with few bits: if y is tiny, the real part of
    // W_0(yi) is y^2 - 8y^4 / 3 + ....
    //
    // If |z| <= 1 / 8, then n^(n - 1) / n! < e^n / n, so the terms from the Nth on add up to less
    // than 2(e|z|)^N, and since the imaginary part of z^n is at most n|y||z|^(n - 1), their
    // imaginary parts add up to less than 2e|y|(e|z|)^(N - 1).
    fn series_part(&self, is_imaginary: bool, prec: u64, w: u64) -> Option<BigExponentFloat> {
        const MIN_ZEROS: u64 = 8;
        const MAX_TERMS: u64 = 40;
        let (a, b) = (&self.a, &self.b);
        // e|z| < 2^-zeros
        let exponent = max(a.get_exponent(), b.get_exponent()).unwrap()
            + const { Integer::const_from_unsigned(3) };
        if exponent > -Integer::from(MIN_ZEROS) {
            return None;
        }
        let zeros = u64::saturating_from(&-&exponent);
        let n = w / zeros + 7;
        if n > MAX_TERMS {
            return None;
        }
        // Everything is multiplied by (n - 1)!.
        let factorial = Natural::factorial(n - 1);
        let mut terms = Vec::new();
        let mut quotient = factorial.clone();
        for i in 1..n {
            quotient /= Natural::from(i);
            let mut coefficient = Integer::from(i).pow(i - 1) * Integer::from(&quotient);
            if i.even() {
                coefficient.neg_assign();
            }
            // The real or imaginary part of (a + bi)^i
            for j in (u64::from(is_imaginary)..=i).step_by(2) {
                let mut c = &coefficient
                    * Integer::from(Natural::binomial_coefficient(
                        Natural::from(i),
                        Natural::from(j),
                    ));
                if (j >> 1).odd() {
                    c.neg_assign();
                }
                terms.push(BigExponentFloat::from(c) * a.pow(i - j) * b.pow(j));
            }
        }
        let mut error = &exponent * Integer::from(n - u64::from(is_imaginary));
        if is_imaginary {
            error += b.get_exponent()? + const { Integer::const_from_unsigned(3) };
        }
        error += Integer::from(factorial.significant_bits()) + Integer::ONE;
        SparseReal::from_terms(terms, Some(error), EXACT).unrounded_quotient(
            &SparseReal::new(&BigExponentFloat::from(factorial)),
            prec,
            EXACT,
        )
    }

    // The parts of w, not yet rounded: rounding either part of the result to the corresponding
    // precision, with any rounding mode, gives the same value and `Ordering` as rounding that part
    // of the exact value. W_k(z) must be in the upper half-plane.
    //
    // The parts are irrational, which follows from Schanuel's conjecture. This has been formalized
    // in Lean, as part of the Azurite project.
    fn unrounded(&self, k: &Integer, precs: [u64; 2]) -> [BigExponentFloat; 2] {
        let t = self.total_argument(k);
        let first_w = working_prec(max(precs[0], precs[1]));
        let mut w = first_w;
        let mut increment = Limb::WIDTH;
        let mut found = [None, None];
        loop {
            if *k == 0u32 && self.d == 1u32 {
                for (i, part) in found.iter_mut().enumerate() {
                    if part.is_none() {
                        *part = self.series_part(i == 1, precs[i], w);
                    }
                }
            }
            if found.iter().any(Option::is_none)
                && let Some(parts) = self.parts(k, &t, precs, w, w - first_w)
            {
                for (old, new) in found.iter_mut().zip(parts) {
                    if old.is_none() {
                        *old = new;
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

// Whether W_k(z) is in the upper half-plane, where z = (a + bi) / d is nonzero. If b is 0,
// `is_above_branch_point` tells whether z >= -1 / e.
fn is_upper(
    a: &BigExponentFloat,
    b: &BigExponentFloat,
    is_above_branch_point: bool,
    k: &Integer,
) -> bool {
    *k > 0u32 || *k == 0u32 && (*b > 0u32 || *b == 0u32 && *a < 0u32 && !is_above_branch_point)
}

// The parts of W_k(z), not yet rounded, as in `LambertWArgument::unrounded`, but in either
// half-plane. z is nonzero, and if it is real, it belongs to the upper side of a branch cut.
// `real_value` computes the real part of W_0(z) (if its argument is true) or W_-1(z) if that is
// real.
fn unrounded_nonzero_lambert_w<F: FnOnce(bool, u64) -> BigExponentFloat>(
    mut z: LambertWArgument,
    is_above_branch_point: bool,
    k: &Integer,
    real_value: F,
    precs: [u64; 2],
) -> [BigExponentFloat; 2] {
    if is_upper(&z.a, &z.b, is_above_branch_point, k) {
        return z.unrounded(k, precs);
    }
    // W_k(z) is the conjugate of W_j(y), where y is the conjugate of z. If z is negative, y is on
    // the lower side of the cut, and the branch of the upper side with the same value is needed.
    let mut j = -k;
    if z.b == 0u32 && z.a < 0u32 {
        j -= Integer::ONE;
    }
    z.b.neg_assign();
    if is_upper(&z.a, &z.b, is_above_branch_point, &j) {
        let [real, imaginary] = z.unrounded(&j, precs);
        [real, -imaginary]
    } else {
        [real_value(*k == 0u32, precs[0]), BigExponentFloat::ZERO]
    }
}

// A number that rounds to `prec` bits, with any rounding mode, in the same way as j pi / 4.
fn unrounded_quarter_pi_multiple(j: &Integer, prec: u64) -> BigExponentFloat {
    if *j == 0u32 {
        return BigExponentFloat::ZERO;
    }
    let j = BigExponentFloat::from(j) >> 2u32;
    let approximate = |w| BigExponentFloat::pi_prec(w).0.mul_prec_val_ref(&j, w).0;
    let w = working_prec(prec);
    refine(approximate(w), prec, w, approximate)
}

// The parts of W_k(z), not yet rounded, as in `unrounded_nonzero_lambert_w`. z may be zero,
// infinite, or NaN. If it is zero, `x_is_negative` is the sign of its real part.
//
// If z tends to 0, and k is not 0, or if z tends to infinity, then W_k(z) = ln(z) + 2 pi ik -
// ln(ln(z) + 2 pi ik) + ..., so its real part tends to -infinity or infinity. In the first case,
// the second logarithm tends to pi i if k > 0 and to -pi i if k < 0, plus a real number, and in the
// second case its imaginary part tends to 0.
pub(crate) fn unrounded_lambert_w(
    z: &ComplexBigExponentFloat,
    x_is_negative: bool,
    k: &Integer,
    precs: [u64; 2],
) -> [BigExponentFloat; 2] {
    let (a, b) = (&z.real, &z.imaginary);
    let is_infinite = a.is_infinite() || b.is_infinite();
    if a.is_nan() || b.is_nan() {
        let real = if is_infinite {
            BigExponentFloat::INFINITY
        } else {
            BigExponentFloat::NAN
        };
        return [real, BigExponentFloat::NAN];
    } else if is_infinite {
        // 4 / pi times the argument of z
        let octant = match (a.is_infinite(), b.is_infinite()) {
            (true, true) if *a > 0u32 => 1,
            (true, true) => 3,
            (_, true) => 2,
            _ if *a > 0u32 => 0,
            _ => 4,
        };
        let octant = if *b < 0u32 { -octant } else { octant };
        return [
            BigExponentFloat::INFINITY,
            unrounded_quarter_pi_multiple(&((k << 3u32) + Integer::from(octant)), precs[1]),
        ];
    } else if *a == 0u32 && *b == 0u32 {
        if *k == 0u32 {
            return [const { BigExponentFloat::ZERO }; 2];
        }
        let mut octant = if *k > 0u32 { -4 } else { 4 };
        if x_is_negative {
            octant += 4;
        }
        return [
            BigExponentFloat::NEGATIVE_INFINITY,
            unrounded_quarter_pi_multiple(&((k << 3u32) + Integer::from(octant)), precs[1]),
        ];
    }
    // W_0 is only real for x >= -1 / e.
    let is_above_branch_point = *b != 0u32 || *a > 0u32 || !a.lambert_w0_prec_ref(1).0.is_nan();
    unrounded_nonzero_lambert_w(
        LambertWArgument::new(a.clone(), b.clone(), BigExponentFloat::ONE),
        is_above_branch_point,
        k,
        |is_principal, prec| {
            unrounded_real(prec, |p| {
                if is_principal {
                    a.lambert_w0_prec_round_ref(p, Down)
                } else {
                    a.lambert_w_minus_1_prec_round_ref(p, Down)
                }
            })
        },
        precs,
    )
}

// This is `unrounded_lambert_w` for a `GaussianRational`.
pub(crate) fn unrounded_lambert_w_rational(
    z: &GaussianRational,
    k: &Integer,
    precs: [u64; 2],
) -> [BigExponentFloat; 2] {
    if let Ok(z) = ComplexBigExponentFloat::try_from(z) {
        return unrounded_lambert_w(&z, false, k, precs);
    }
    let numerator = z.numerator_ref();
    let x = z.real();
    let is_above_branch_point = numerator.imaginary != 0u32
        || x > 0u32
        || !BigExponentFloat::lambert_w0_rational_prec_ref(&x, 1)
            .0
            .is_nan();
    unrounded_nonzero_lambert_w(
        LambertWArgument::new(
            BigExponentFloat::from(&numerator.real),
            BigExponentFloat::from(&numerator.imaginary),
            BigExponentFloat::from(z.denominator_ref()),
        ),
        is_above_branch_point,
        k,
        |is_principal, prec| {
            unrounded_real(prec, |p| {
                if is_principal {
                    BigExponentFloat::lambert_w0_rational_prec_round_ref(&x, p, Down)
                } else {
                    BigExponentFloat::lambert_w_minus_1_rational_prec_round_ref(&x, p, Down)
                }
            })
        },
        precs,
    )
}
