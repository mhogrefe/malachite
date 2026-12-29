// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::arithmetic::sparse::{EXACT, SparseComplex, SparseReal};
use crate::complex_big_exponent_float::hyperbolic::sinh_cosh::unrounded_real;
use crate::complex_big_exponent_float::rounding::{is_decisive_absolute, working_prec};
use core::cmp::Ordering::{self, *};
use core::cmp::max;
use malachite_base::num::arithmetic::traits::{Conjugate, NegAssign};
use malachite_base::num::basic::integers::PrimitiveInt;
use malachite_base::num::basic::traits::{Infinity, NaN, NegativeInfinity, One, Zero};
use malachite_base::num::comparison::traits::PartialOrdAbs;
use malachite_base::num::exponential::traits::CeilingLogBase2;
use malachite_base::rounding_modes::RoundingMode::*;
use malachite_nz::integer::Integer;
use malachite_nz::platform::Limb;
use malachite_q::gaussian_rational::GaussianRational;

// The AGM of z and w is the common limit of the sequences a and b, where a_0 = z, b_0 = w, a_(n+1)
// = (a_n + b_n) / 2, and b_(n+1) is the right square root of a_n * b_n: the one that is closer to
// a_(n+1). If both are equally close, which only happens if w / z is negative, it is the one for
// which b_1 / a_1 has a positive imaginary part. This definition and the properties below have been
// formalized in Lean, as part of the Azurite project.
//
// - The right root r satisfies Re(r / a_n) >= 0, and Im(r / a_n) has the same sign as Im(b_n /
//   a_n).
// - If n > 0, the angle between a_n and b_n is at most pi / 2, and the next one is at most half of
//   it.
// - If d_n = a_n - b_n, then d_(n+1) = d_n^2 / (4(a_(n+1) + b_(n+1))), and |AGM(z, w) - a_n| <=
//   |d_n|.

// The numbers z / d and w / d, where d is positive (1 if it is `None`), z and w are finite and
// nonzero, z != -w, and w / z is not positive.
struct AgmArguments {
    z: ComplexBigExponentFloat,
    w: ComplexBigExponentFloat,
    d: Option<BigExponentFloat>,
    // The sign of the imaginary part of b_1 / z
    side: Ordering,
}

// An e such that |z| < 2^(e + 1/2). z is nonzero.
fn exponent(z: &ComplexBigExponentFloat) -> &Integer {
    max(z.real.get_exponent(), z.imaginary.get_exponent()).unwrap()
}

fn halve(z: ComplexBigExponentFloat) -> ComplexBigExponentFloat {
    z >> 1u32
}

impl AgmArguments {
    // r is close to a square root of zw. Whether it is the right one, and not its negative
    fn is_right_root(&self, r: &ComplexBigExponentFloat) -> bool {
        const PREC: u64 = 10;
        let q = r.mul_prec_ref_val((&self.z).conjugate(), PREC, PREC).0;
        // The greater part of r / z in absolute value is not close to 0.
        if q.real.ge_abs(&q.imaginary) {
            q.real > 0u32
        } else {
            q.imaginary.partial_cmp(&0u32) == Some(self.side)
        }
    }

    // An approximation of AGM(z, w) / d, computed with a precision of p bits, and an e such that
    // the errors of its parts are less than 2^e.
    //
    // Let u = 2^-p. Rounding both parts of a complex number changes it by a relative amount of at
    // most u. If the relative errors of a_n and b_n are at most h, and the angle between a_n and
    // b_n is t, then |a_n + b_n| >= (|a_n| + |b_n|)cos(t / 2), so the relative error of a_(n+1) is
    // at most h / cos(t / 2) + u, and that of b_(n+1) is at most h + 3u / 2, apart from products of
    // these quantities. The errors of a_1 and b_1 are at most 3u / 2, and the product of the
    // numbers 1 / cos(t / 2) is less than cos(pi / 4)^-1 * cos(pi / 8)^-1 * ... = pi / 2, so the
    // error of a_n is less than (pi / 2)(3nu / 2) < 3nu.
    //
    // The iteration ends with a_(n+1) when |d_n| is less than 2^(-p / 2)|a_n|, which means that
    // |d_(n+1)| is less than u|a_(n+1)| / 4. Including that, and the errors from dividing by d, the
    // relative error is less than (3n + 6)u, and the absolute value is less than 3/2 times 2 to the
    // power of the exponent.
    fn approximation(&self, p: u64) -> (ComplexBigExponentFloat, Integer) {
        let half_p = Integer::from(p.div_ceil(2) + 2);
        let mean = |a: &ComplexBigExponentFloat, b: &ComplexBigExponentFloat| {
            halve(a.add_prec_ref_ref(b, p, p).0)
        };
        let root = |a: &ComplexBigExponentFloat, b: &ComplexBigExponentFloat| {
            a.mul_prec_ref_ref(b, p, p).0.sqrt_prec(p, p).0
        };
        let mut a = mean(&self.z, &self.w);
        let mut b = root(&self.z, &self.w);
        if !self.is_right_root(&b) {
            b.neg_assign();
        }
        let mut n = 1u64;
        loop {
            const PREC: u64 = 10;
            let difference = a.sub_prec_ref_ref(&b, PREC, PREC).0;
            let is_last = difference == 0u32 || *exponent(&difference) <= exponent(&a) - &half_p;
            let next_a = mean(&a, &b);
            n += 1;
            if is_last {
                a = next_a;
                break;
            }
            b = root(&a, &b);
            // The angle between b and a is at most pi / 4, unless b has the wrong sign.
            if b.mul_prec_ref_val((&a).conjugate(), PREC, PREC).0.real < 0u32 {
                b.neg_assign();
            }
            a = next_a;
        }
        if let Some(d) = &self.d {
            a.real.div_prec_assign_ref(d, p);
            a.imaginary.div_prec_assign_ref(d, p);
        }
        let e = exponent(&a) - Integer::from(p) + Integer::from((n * 5 + 9).ceiling_log_base_2());
        (a, e)
    }

    // The parts of AGM(z, w) / d, not yet rounded, or `None` for a part that is not known yet.
    //
    // This computes AGM(z, w) - a_1 = -(d_1 + d_2 + ...) / 2, keeping track of the errors of the
    // real and imaginary parts separately, and without any cancellation that is caused by z and w
    // being close to each other or to a line. So a part may be extremely small, or extremely close
    // to that of a_1, which is known exactly.
    fn accurate_parts(
        &self,
        precs: [u64; 2],
        p: u64,
        found: &mut [Option<BigExponentFloat>; 2],
    ) -> Option<()> {
        let z = SparseComplex::new(&self.z);
        let w = SparseComplex::new(&self.w);
        // d_(n+1), given d_n, a_(n+1), and b_(n+1)
        let next_difference = |d: &SparseComplex, a: &SparseComplex, b: &SparseComplex| {
            let square = d.mul(d, EXACT).single_terms(p);
            square
                .half()
                .half()
                .div(&a.add(b, EXACT).single_terms(p), p)
        };
        let mean = |a: &SparseComplex, b: &SparseComplex| a.add(b, EXACT).half().single_terms(p);
        let mut a = mean(&z, &w);
        let mut b = right_root(&z, &w, Some(self.side), p)?;
        let mut d = next_difference(&z.add(&w.neg(), EXACT), &a, &b)?;
        // a_n - a_1
        let mut s = SparseComplex::zero();
        loop {
            // |d| < 2^`radius`
            let radius = max(d.real.exponent(), d.imaginary.exponent()).map(|e| e + Integer::ONE);
            let is_done = |s: &SparseReal| {
                radius.as_ref().is_none_or(|r| {
                    s.leading_exponent()
                        .is_some_and(|e| *r <= e - Integer::from(p))
                        || s.error_exponent().is_some_and(|e| r <= e)
                })
            };
            if (found[0].is_some() || is_done(&s.real))
                && (found[1].is_some() || is_done(&s.imaginary))
            {
                for (i, (found, (s, (z, w)))) in found
                    .iter_mut()
                    .zip([
                        (&s.real, (&self.z.real, &self.w.real)),
                        (&s.imaginary, (&self.z.imaginary, &self.w.imaginary)),
                    ])
                    .enumerate()
                {
                    if found.is_none() {
                        let mut sum = SparseReal::new(z)
                            .add(&SparseReal::new(w), EXACT)
                            .half()
                            .add(s, EXACT);
                        if let Some(radius) = &radius {
                            sum.add_error(radius.clone());
                        }
                        *found = if let Some(d) = &self.d {
                            sum.unrounded_quotient(&SparseReal::new(d), precs[i], EXACT)
                        } else {
                            sum.unrounded(precs[i])
                        };
                    }
                }
                return Some(());
            }
            let next_a = mean(&a, &b);
            b = right_root(&a, &b, None, p)?;
            a = next_a;
            s = s.add(&d.clone().half().neg(), EXACT).single_terms(p);
            d = next_difference(&d, &a, &b)?;
        }
    }

    // Whether the real and imaginary parts of AGM(z, w) are known to be 0.
    //
    // If b_n is the conjugate of a_n, the AGM is real, and if it is the negative of the conjugate,
    // the AGM is imaginary. For n = 0 that is easy to recognize. For n = 1 it means that the square
    // of b_1, zw, is the square of the conjugate of a_1. Then b_1 is the conjugate itself if its
    // product with a_1 has a positive real part, that is, if the square of a_1 does. An example is
    // AGM(2, -6 - 8i), where a_1 = -2 - 4i and b_1 = 2 - 4i.
    fn zero_parts(&self) -> [bool; 2] {
        let (z, w) = (&self.z, &self.w);
        if z.real == w.real && z.imaginary == -&w.imaginary {
            return [false, true];
        } else if z.real == -&w.real && z.imaginary == w.imaginary {
            return [true, false];
        }
        let (z, w) = (SparseComplex::new(z), SparseComplex::new(w));
        let a = z.add(&w, EXACT).half();
        let c = a.clone().conjugate();
        let difference = z.mul(&w, EXACT).add(&c.mul(&c, EXACT).neg(), EXACT);
        if !difference.real.is_zero() || !difference.imaginary.is_zero() {
            return [false; 2];
        }
        // The parts of a_1 can't have the same absolute value, since the quotient of b_1 and a_1
        // would be i or -i, and z and w would be (1 + sqrt(2))a_1 and (1 - sqrt(2))a_1.
        let is_real = a.mul(&a, EXACT).real.sign() == Some(Greater);
        [!is_real, is_real]
    }

    // The parts of AGM(z, w) / d, not yet rounded: rounding either part of the result to the
    // corresponding precision, with any rounding mode, gives the same value and `Ordering` as
    // rounding that part of the exact value.
    //
    // It isn't known whether a part that `zero_parts` doesn't recognize can be 0 or another number
    // with few bits. If there were such a part, this would not terminate.
    fn unrounded(&self, precs: [u64; 2]) -> [BigExponentFloat; 2] {
        // The error bound of `approximation` requires a precision that isn't very small.
        const MIN_PREC: u64 = 40;
        let mut p = working_prec(max(max(precs[0], precs[1]), MIN_PREC));
        let (q, e) = self.approximation(p);
        let mut found = [None, None];
        for ((found, q), prec) in found.iter_mut().zip([q.real, q.imaginary]).zip(precs) {
            if is_decisive_absolute(&q, prec, &e) {
                *found = Some(q);
            }
        }
        if found.iter().any(Option::is_none) {
            for (found, is_zero) in found.iter_mut().zip(self.zero_parts()) {
                if is_zero {
                    *found = Some(BigExponentFloat::ZERO);
                }
            }
        }
        let mut increment = Limb::WIDTH << 1;
        while found.iter().any(Option::is_none) {
            p += increment;
            increment = p >> 1;
            self.accurate_parts(precs, p, &mut found);
        }
        found.map(Option::unwrap)
    }
}

// The square root of ab that is on the same side of a as b, or `None` if the errors are too large.
// `side` is the sign of the imaginary part of b / a if the angle between a and b may be greater
// than pi / 2, or, if b / a is negative, that of the imaginary part of the right root over a.
fn right_root(
    a: &SparseComplex,
    b: &SparseComplex,
    side: Option<Ordering>,
    p: u64,
) -> Option<SparseComplex> {
    let r = a.mul(b, EXACT).single_terms(p).sqrt(p)?;
    let q = r.mul(&a.clone().conjugate(), EXACT);
    let is_right = match (q.real.sign(), side) {
        (Some(o @ (Less | Greater)), _) => o == Greater,
        (_, Some(side)) => match q.imaginary.sign()? {
            Equal => return None,
            o => o == side,
        },
        _ => return None,
    };
    Some(if is_right { r } else { r.neg() })
}

// The parts of AGM(z / d, w / d), not yet rounded, as in `AgmArguments::unrounded`. z and w are
// finite. `real_agm` computes the real part of the AGM (if its argument is false) or the imaginary
// part if w / z is positive.
fn unrounded_finite_agm<F: Fn(bool, u64) -> BigExponentFloat>(
    z: ComplexBigExponentFloat,
    w: ComplexBigExponentFloat,
    d: Option<BigExponentFloat>,
    real_agm: F,
    precs: [u64; 2],
) -> [BigExponentFloat; 2] {
    if z == 0u32 || w == 0u32 || (z.real == -&w.real && z.imaginary == -&w.imaginary) {
        return [const { BigExponentFloat::ZERO }; 2];
    }
    // The sign of the imaginary part of w / z
    let mut side = (&z.real * &w.imaginary)
        .partial_cmp(&(&z.imaginary * &w.real))
        .unwrap();
    if side == Equal {
        let (x, y) = if z.real == 0u32 {
            (&z.imaginary, &w.imaginary)
        } else {
            (&z.real, &w.real)
        };
        if (*x > 0u32) == (*y > 0u32) {
            return [real_agm(false, precs[0]), real_agm(true, precs[1])];
        }
        // b_1 / z is imaginary, and a_1 / z is positive if |z| > |w|.
        side = x.partial_cmp_abs(y).unwrap();
    }
    AgmArguments { z, w, d, side }.unrounded(precs)
}

// The AGM of two numbers that don't have opposite signs, as in `unrounded_real`
fn unrounded_real_agm(x: &BigExponentFloat, y: &BigExponentFloat, prec: u64) -> BigExponentFloat {
    let is_negative = *x < 0u32;
    let x = if is_negative { -x } else { x.clone() };
    let y = if is_negative { -y } else { y.clone() };
    let z = unrounded_real(prec, |p| x.agm_prec_round_ref_ref(&y, p, Down));
    if is_negative { -z } else { z }
}

// The parts of AGM(z, w), not yet rounded, as in `AgmArguments::unrounded`. z and w may have any
// value.
pub(crate) fn unrounded_agm(
    z: &ComplexBigExponentFloat,
    w: &ComplexBigExponentFloat,
    precs: [u64; 2],
) -> [BigExponentFloat; 2] {
    let (a, b, c, d) = (&z.real, &z.imaginary, &w.real, &w.imaginary);
    if [a, b, c, d].iter().all(|x| x.is_finite()) {
        return unrounded_finite_agm(
            z.clone(),
            w.clone(),
            None,
            |is_imaginary, prec| {
                let (x, y) = if is_imaginary { (b, d) } else { (a, c) };
                unrounded_real_agm(x, y, prec)
            },
            precs,
        );
    }
    // The result is only an infinity if z and w are both real or both imaginary, with the same
    // sign.
    let infinity = |x: &BigExponentFloat, y: &BigExponentFloat| {
        if *x > 0u32 && *y > 0u32 {
            Some(BigExponentFloat::INFINITY)
        } else if *x < 0u32 && *y < 0u32 {
            Some(BigExponentFloat::NEGATIVE_INFINITY)
        } else {
            None
        }
    };
    if *b == 0u32
        && *d == 0u32
        && let Some(x) = infinity(a, c)
    {
        [x, BigExponentFloat::ZERO]
    } else if *a == 0u32
        && *c == 0u32
        && let Some(x) = infinity(b, d)
    {
        [BigExponentFloat::ZERO, x]
    } else {
        [const { BigExponentFloat::NAN }; 2]
    }
}

// This is `unrounded_agm` for `GaussianRational`s.
pub(crate) fn unrounded_agm_rational(
    z: &GaussianRational,
    w: &GaussianRational,
    precs: [u64; 2],
) -> [BigExponentFloat; 2] {
    if let (Ok(z), Ok(w)) = (
        ComplexBigExponentFloat::try_from(z),
        ComplexBigExponentFloat::try_from(w),
    ) {
        return unrounded_agm(&z, &w, precs);
    }
    let d_z = BigExponentFloat::from(z.denominator_ref());
    let d_w = BigExponentFloat::from(w.denominator_ref());
    let scaled = |z: &GaussianRational, d: &BigExponentFloat| {
        let numerator = z.numerator_ref();
        ComplexBigExponentFloat {
            real: BigExponentFloat::from(&numerator.real) * d,
            imaginary: BigExponentFloat::from(&numerator.imaginary) * d,
        }
    };
    unrounded_finite_agm(
        scaled(z, &d_w),
        scaled(w, &d_z),
        Some(d_z * d_w),
        |is_imaginary, prec| {
            let (x, y) = if is_imaginary {
                (z.imaginary(), w.imaginary())
            } else {
                (z.real(), w.real())
            };
            let is_negative = x < 0u32;
            let (x, y) = if is_negative { (-x, -y) } else { (x, y) };
            let z = unrounded_real(prec, |p| {
                BigExponentFloat::agm_rational_prec_round_ref_ref(&x, &y, p, Down)
            });
            if is_negative { -z } else { z }
        },
        precs,
    )
}
