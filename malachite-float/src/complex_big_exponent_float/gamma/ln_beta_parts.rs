// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::big_exponent_float::arithmetic::sum::sum_helper;
use crate::big_exponent_float::bracket::{
    BOUND_PREC, Bracket, encl_add, encl_div_signed, encl_exact, encl_mul_signed, encl_neg,
    encl_sub, pi_encl,
};
use crate::big_exponent_float::gamma::beta::BetaArguments;
use crate::big_exponent_float::gamma::gamma::{
    LnGammaState, ln_gamma_shift_threshold, ln_gamma_terms, ln_of_encl,
};
use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::arithmetic::sparse::{
    EXACT, SparseComplex, SparseLimits, SparseReal,
};
use crate::complex_big_exponent_float::bracket::{
    ComplexBracket, complex_encl_abs_squared, complex_encl_conjugate, unrounded_from_bracket,
};
use crate::complex_big_exponent_float::gamma::beta_parts::{
    ComplexBetaArguments, LARGE_EXPONENT, Limits, Method, NAN_PARTS, NEAR_EXPONENT, Point,
    abs_encl, arg_encl, conjugate_if, fill_parts, is_finite, is_pole, is_rational_pole,
    sparse_from_encl,
};
use crate::complex_big_exponent_float::gamma::gamma_parts::{stirling_encl, stirling_mu_encl};
use crate::complex_big_exponent_float::gamma::ln_gamma_parts::{
    arctan_quotient_encl, rising_product_with_turns,
};
use crate::complex_big_exponent_float::rounding::beside;
use alloc::vec;
use alloc::vec::Vec;
use core::cmp::Ordering::*;
use core::cmp::max;
use core::mem::swap;
use core::slice::from_ref;
use malachite_base::num::arithmetic::traits::{AddMul, NegAssign, PowerOf2, Square, SubMul};
use malachite_base::num::basic::traits::{NaN, NegativeInfinity, One, Two, Zero};
use malachite_base::num::comparison::traits::PartialOrdAbs;
use malachite_base::num::conversion::traits::SaturatingFrom;
use malachite_base::num::exponential::traits::CeilingLogBase2;
use malachite_base::rounding_modes::RoundingMode::*;
use malachite_nz::integer::Integer;
use malachite_q::gaussian_rational::GaussianRational;

// The logarithm of the beta function of complex numbers a and b is ln Gamma(a) + ln Gamma(b) - ln
// Gamma(s), where s = a + b, with the principal branch of ln Gamma, as in
// `AzComplexBigExpFloat/LnBeta.lean`, Azurite. The real part is ln|B(a, b)|. The rest is different.
//
// - The multiples of pi in the imaginary parts, which may cancel, are added exactly.
// - If a part of a or b is large, the logarithms are combined, so that the working precision
//   doesn't depend on their size. See `ComplexBetaArguments::ln_large_enclosure`.
// - The errors of the parts are small relative to the terms that are added. This isn't enough if a
//   part is very close to 0 while the terms aren't, or if it is very close to a number with few
//   bits, which can only happen if it is close to 0. In these cases the exact products from
//   `beta_parts.rs` are used: ln|B(a, b)| is the logarithm of a number that is close to 1, and the
//   imaginary part is the argument of a number that is close to the positive real axis.
//
// A part is 0 in these cases:
//
// - The real part is 0 if |B(a, b)| = 1. If a or b is a positive integer n, B(a, b) is a rational
//   function of the other number z, whose absolute value may be 1: |B(1, i)| = 1, for example. If a
//   + b is an integer and a isn't real, |B(a, b)| is transcendental, as explained in
//   `beta_parts.rs`.
// - The imaginary part is 0 if B(a, b) is positive and the arguments of the three gamma functions
//   cancel. If a or b is an integer and the other number z isn't real, this is impossible, since
//   the imaginary part is minus the sum of the arguments of z, z + 1, ..., z + n - 1, which all
//   have the same sign. If a - conj(b) is an integer n, it is the sum of the arguments of n numbers
//   and of a multiple of pi. It is 0 if n = 0 and Re(a) > 0, but there are other cases where it is
//   0, with n = 4, for example: a = (59 - 109i) / 80, b = (-261 + 109i) / 80.
//
// If a part isn't 0, and B(a, b) is a rational function of a or b, or that multiplied by pi /
// sin(pi a), the part is irrational. It isn't known whether there are any other cases where a part
// has few bits. If there were such a case, the loop would not terminate.

fn half((lo, hi): Bracket) -> Bracket {
    (lo >> 1u32, hi >> 1u32)
}

// The sum of finite numbers. The error is relative.
fn sum_encl(terms: &[BigExponentFloat], prec: u64) -> Bracket {
    (
        sum_helper(terms.iter(), prec, Floor).0,
        sum_helper(terms.iter(), prec, Ceiling).0,
    )
}

// The logarithm of 1 + x, where x > -1. The error is relative.
fn ln_1_plus_encl(x: &Bracket, prec: u64) -> Bracket {
    (
        x.0.ln_1_plus_x_prec_round_ref(prec, Floor).0,
        x.1.ln_1_plus_x_prec_round_ref(prec, Ceiling).0,
    )
}

// The complex number `parts[0]` + pi * p + (`parts[1]` + pi * q)i, where p and q are the sums of
// the terms in `pi_multiples`, divided by the common denominator of the arguments.
struct Logarithm {
    parts: ComplexBracket,
    pi_multiples: [Vec<BigExponentFloat>; 2],
}

impl Logarithm {
    const fn new(parts: ComplexBracket) -> Self {
        Self {
            parts,
            pi_multiples: [Vec::new(), Vec::new()],
        }
    }

    fn add(mut self, prec: u64, other: Self) -> Self {
        for (x, y) in self.parts.iter_mut().zip(other.parts) {
            *x = encl_add(prec, x, &y);
        }
        for (xs, ys) in self.pi_multiples.iter_mut().zip(other.pi_multiples) {
            xs.extend(ys);
        }
        self
    }

    fn neg(mut self) -> Self {
        self.parts = self.parts.map(|x| encl_neg(&x));
        for xs in &mut self.pi_multiples {
            xs.iter_mut().for_each(NegAssign::neg_assign);
        }
        self
    }

    fn sub(self, prec: u64, other: Self) -> Self {
        self.add(prec, other.neg())
    }

    fn conjugate_if(mut self, b: bool) -> Self {
        if b {
            self.parts = complex_encl_conjugate(self.parts);
            self.pi_multiples[1]
                .iter_mut()
                .for_each(NegAssign::neg_assign);
        }
        self
    }

    fn enclosure(self, prec: u64, arguments: &ComplexBetaArguments) -> ComplexBracket {
        let pi = pi_encl(prec);
        let mut out = self.parts;
        for (x, terms) in out.iter_mut().zip(&self.pi_multiples) {
            let multiple = arguments.quotient(terms, prec);
            if multiple.0 != 0u32 {
                *x = encl_add(prec, x, &encl_mul_signed(prec, &multiple, &pi));
            }
        }
        out
    }
}

fn scale_sparse(x: &SparseReal, k: i64) -> SparseReal {
    x.mul(&SparseReal::new(&k.into()), EXACT)
}

// If e is the exponent of the first term of a number whose error is much smaller, the absolute
// value of the number is at least 2^(e - 2).
fn least_exponent(x: &SparseReal) -> Option<Integer> {
    let e = x.leading_exponent()?;
    x.error_exponent()
        .is_none_or(|error| *error <= e - const { Integer::const_from_unsigned(8) })
        .then(|| e - Integer::TWO)
}

// The argument of x + yi, not yet rounded, if x is positive and y / x is small.
//
// This is arctan(q), where q = y / x, and arctan(q) = q - q^3 / 3 + q^5 / 5 - ..., where the sum of
// the terms that are omitted is less than |q|^7 / 7. So the result is found even if it is very
// close to a number with few bits.
fn small_argument(
    [x, y]: [&SparseReal; 2],
    prec: u64,
    limits: SparseLimits,
) -> Option<BigExponentFloat> {
    if x.sign() != Some(Greater) {
        return None;
    }
    if y.is_zero() {
        return Some(BigExponentFloat::ZERO);
    }
    let (e_y, e_x) = (y.exponent()?, least_exponent(x)?);
    if &e_y - &e_x > NEAR_EXPONENT {
        return None;
    }
    let mul = |x: &SparseReal, y: &SparseReal| x.mul(y, limits);
    let (x_squared, y_squared) = (mul(x, x), mul(y, y));
    let x_fourth = mul(&x_squared, &x_squared);
    // (15yx^4 - 5y^3 x^2 + 3y^5) / (15x^5)
    let cube = mul(y, &y_squared);
    let mut numerator = scale_sparse(&mul(y, &x_fourth), 15)
        .sub(&scale_sparse(&mul(&cube, &x_squared), 5), limits)
        .add(&scale_sparse(&mul(&cube, &y_squared), 3), limits);
    numerator
        .add_error(e_y * const { Integer::const_from_unsigned(7) } - (e_x << 1u32) + Integer::TWO);
    numerator.unrounded_quotient(&scale_sparse(&mul(&x_fourth, x), 15), prec, EXACT)
}

impl ComplexBetaArguments {
    // Whether the imaginary part of z is negative
    fn is_lower(&self, z: &Point) -> bool {
        self.quotient(&z.im, BOUND_PREC).1 < 0u32
    }

    // The logarithm L(z) of sin(pi z) that is real if z is between 0 and 1, and analytic in the
    // upper half-plane and in the lower one. If z is real, this is the limit from above, or from
    // below if `from_below` is true. z isn't an integer.
    //
    // Let z = k + r + iy, where k is an integer, r is at most about 1/2 in absolute value, and y >=
    // 0. Then L(z) = ln(sin(pi(r + iy))) - pi k i, with the principal logarithm.
    //
    // It satisfies ln Gamma(z) + ln Gamma(1 - z) = ln pi - L(z), where, if z is real, both limits
    // are taken such that z is on the same side.
    fn ln_sin_pi(&self, z: &Point, from_below: bool, prec: u64) -> Option<Logarithm> {
        let is_real = self.exponent(&z.im).is_none();
        let is_lower = if is_real {
            from_below
        } else {
            self.is_lower(z)
        };
        let mut im = z.im.clone();
        if is_lower {
            im.iter_mut().for_each(NegAssign::neg_assign);
        }
        let (mut kd, _, r) = self.reduce(&z.re);
        kd.iter_mut().for_each(NegAssign::neg_assign);
        let ([mut factor, _], _) = self.sin_cos_pi(
            &Point {
                re: r,
                im: im.clone(),
            },
            prec,
        )?;
        let ln = half(ln_of_encl(&complex_encl_abs_squared(prec, &factor), prec));
        let is_left = factor[0].1 < 0u32;
        if is_left {
            // The argument is pi minus that of the mirror image.
            factor[0] = encl_neg(&factor[0]);
            kd.push(self.d());
        }
        let mut arg = arg_encl(prec, &factor)?;
        if is_left {
            arg = encl_neg(&arg);
        }
        Some(
            Logarithm {
                parts: [ln, arg],
                pi_multiples: [im, kd],
            }
            .conjugate_if(is_lower),
        )
    }

    // ln Gamma(z). The error is about 2^-w if the parts of z are at most about 2^`extra` in
    // absolute value. If z is a negative real number, this is the limit from above.
    //
    // This is like `GammaArgument::ln_enclosure`, but z may be real, and it is given by a sum.
    fn ln_gamma(&self, z: &Point, w: u64, extra: u64, state: &LnGammaState) -> Option<Logarithm> {
        let threshold = ln_gamma_shift_threshold(w, w);
        let prec =
            w + extra + (threshold.ceiling_log_base_2() << 2) + (u64::from(w.ilog2()) << 1) + 16;
        let is_left = self.is_left(z);
        let right = if is_left {
            self.complement(z)
        } else {
            z.clone()
        };
        let is_lower = self.is_lower(&right);
        let x = conjugate_if(self.enclose(&right, prec), is_lower);
        let ([mut re, mut im], shift) = stirling_encl(prec, w, threshold, &x, state)?;
        let pi = pi_encl(prec);
        re = encl_add(
            prec,
            &re,
            &half(ln_of_encl(&(&pi.0 << 1u32, &pi.1 << 1u32), prec)),
        );
        let mut multiple = Vec::new();
        if shift != 0 {
            let (q, turns) = rising_product_with_turns(prec, &x, 0, shift)?;
            let ln = half(ln_of_encl(&complex_encl_abs_squared(prec, &q), prec));
            re = encl_sub(prec, &re, &ln);
            im = encl_sub(prec, &im, &arctan_quotient_encl(prec, &q[0], &q[1]));
            if turns != 0 {
                multiple.push((self.d() >> 1u32) * BigExponentFloat::from(-turns));
            }
        }
        let out = Logarithm {
            parts: [re, im],
            pi_multiples: [Vec::new(), multiple],
        }
        .conjugate_if(is_lower);
        Some(if is_left {
            // ln Gamma(z) = ln pi - L(z) - ln Gamma(1 - z)
            Logarithm::new([ln_of_encl(&pi, prec), encl_exact(BigExponentFloat::ZERO)])
                .sub(prec, self.ln_sin_pi(z, false, prec)?)
                .sub(prec, out)
        } else {
            out
        })
    }

    // mu(z) = ln Gamma(z) - (z - 1/2) ln z + z - ln(2 pi) / 2, where z is large.
    //
    // If z is close to the negative real axis, this is -mu(-z) - ln(1 - e^(2 pi i z)) if the
    // imaginary part of z is nonnegative, by the reflection formula. The logarithm is L(z) + pi i z
    // - pi i / 2 + ln 2, with the function L from `ln_sin_pi`.
    fn ln_gamma_mu(&self, z: &Point, w: u64, prec: u64, state: &LnGammaState) -> Option<Logarithm> {
        let is_lower = self.is_lower(z);
        let x = conjugate_if(self.enclose(z, prec), is_lower);
        let norm = complex_encl_abs_squared(prec, &x);
        let e = u64::saturating_from(&(norm.0.get_exponent().unwrap() >> 1u32));
        let mu =
            |x: &ComplexBracket| stirling_mu_encl(prec, w, ln_gamma_terms(w, e), x, &norm, state);
        let out = if x[0].1 < 0u32 && -&x[0].1 > x[1].1 {
            // -conj(z)
            let minus_mu = Logarithm::new(mu(&[encl_neg(&x[0]), x[1].clone()]))
                .conjugate_if(true)
                .neg();
            let mut upper = z.clone();
            if is_lower {
                upper.im.iter_mut().for_each(NegAssign::neg_assign);
            }
            let mut ln = self.ln_sin_pi(&upper, false, prec)?;
            ln.pi_multiples[0].extend(upper.im.iter().map(|x| -x));
            ln.pi_multiples[1].extend(upper.re);
            ln.pi_multiples[1].push(-self.d() >> 1u32);
            ln.parts[0] = encl_add(
                prec,
                &ln.parts[0],
                &ln_of_encl(&encl_exact(BigExponentFloat::TWO), prec),
            );
            minus_mu.sub(prec, ln)
        } else {
            Logarithm::new(mu(&x))
        };
        Some(out.conjugate_if(is_lower))
    }

    // ln B(a, b), if a, b, and a + b are all large, and a + b isn't much smaller than a and b. By
    // Stirling's formula, this is
    //
    // ln(2 pi) / 2 + (a - 1/2)(ln a - ln s) + (b - 1/2)(ln b - ln s) - ln(s) / 2 + mu(a) + mu(b) -
    // mu(s).
    //
    // The imaginary parts of the differences of the logarithms are the angles between the numbers,
    // unless the angle between a and b that contains s contains the negative real axis. The angles
    // and the logarithms are computed from exact sums of products, so that nothing is lost if they
    // are small.
    fn ln_huge_enclosure(&self, w: u64, state: &LnGammaState) -> Option<ComplexBracket> {
        let (a, b, s) = (self.a_point(), self.b_point(), self.sum_point());
        let e = max(self.size(&a), self.size(&b));
        let prec = w + (u64::from(e.saturating_add(4).ilog2()) << 1) + 32;
        let ([p, q], [r, t]) = (&self.a, &self.b);
        let a_norm = [p.square(), q.square()];
        let b_norm = [r.square(), t.square()];
        let dot = [p * r, q * t];
        // Re(a * conj(s)), Re(b * conj(s)), and Im(a * conj(s)) = -Im(b * conj(s))
        let cross = sum_encl(&[q * r, -(p * t)], prec);
        let concat = |xs: &[BigExponentFloat; 2], ys: &[BigExponentFloat; 2]| {
            xs.iter().chain(ys).cloned().collect::<Vec<_>>()
        };
        let s_norm = complex_encl_abs_squared(
            prec,
            &[sum_encl(&[p.clone(), r.clone()], prec), sum_encl(&[q.clone(), t.clone()], prec)],
        );
        // ln|a / s| or ln|b / s|
        let ln_quotient = |norm: &[BigExponentFloat; 2], other: &[BigExponentFloat; 2]| {
            let mut terms = concat(&dot, &dot);
            terms.extend(other.iter().cloned());
            let norm = sum_encl(norm, prec);
            let v = encl_div_signed(prec, &sum_encl(&terms, prec), &norm);
            encl_neg(&half(if v.0 > -0.5f64 {
                ln_1_plus_encl(&v, prec)
            } else {
                ln_of_encl(&encl_div_signed(prec, &s_norm, &norm), prec)
            }))
        };
        let angle = |z: &Point, norm: &[BigExponentFloat; 2], cross: Bracket| {
            let dot = sum_encl(&concat(norm, &dot), prec);
            if dot.1 < 0u32 && cross.0 == 0u32 && cross.1 == 0u32 {
                // z and s have opposite directions. They aren't real, because a and b aren't.
                let pi = pi_encl(prec);
                Some(if self.is_lower(z) { encl_neg(&pi) } else { pi })
            } else {
                arg_encl(prec, &[dot, cross])
            }
        };
        let angle_a = angle(&a, &a_norm, cross.clone())?;
        let angle_b = angle(&b, &b_norm, encl_neg(&cross))?;
        let mut logs = [
            Logarithm::new([ln_quotient(&a_norm, &b_norm), angle_a]),
            Logarithm::new([ln_quotient(&b_norm, &a_norm), angle_b]),
        ];
        let is_lower = [&a, &b, &s].map(|z| self.is_lower(z));
        // cross has the sign of Im(a * conj(b)), and Im(conj(a) * b) is positive if the angle from
        // a to b is less than pi.
        let turn = if is_lower[0] == is_lower[1] {
            None
        } else if is_lower[1] {
            (cross.1 < 0u32).then_some(!is_lower[2])
        } else {
            (cross.0 > 0u32).then_some(!is_lower[2])
        };
        if let Some(s_is_upper) = turn {
            // The logarithm of the number that isn't on the same side as s has another multiple of
            // 2 pi i.
            let i = usize::from(is_lower[0] != s_is_upper);
            logs[i].pi_multiples[1].push(if s_is_upper {
                -BigExponentFloat::TWO
            } else {
                BigExponentFloat::TWO
            });
        }
        let ln_s = {
            let s = self.enclose(&s, prec);
            let arg = if s[0].1 < 0u32 && s[1].0 == 0u32 {
                pi_encl(prec)
            } else {
                arg_encl(prec, &s)?
            };
            [half(ln_of_encl(&complex_encl_abs_squared(prec, &s), prec)), arg]
        };
        let pi = pi_encl(prec);
        let mut out = Logarithm::new([
            half(encl_sub(
                prec,
                &ln_of_encl(&(&pi.0 << 1u32, &pi.1 << 1u32), prec),
                &ln_s[0],
            )),
            encl_neg(&half(ln_s[1].clone())),
        ]);
        for ([x, y], ln) in [&self.a, &self.b].into_iter().zip(logs) {
            // The product of x - 1/2 + iy and the logarithm
            let x_minus_half = self.quotient(&[x.clone(), -self.d() >> 1u32], prec);
            let y_encl = self.quotient(from_ref(y), prec);
            let [re, im] = &ln.parts;
            let parts = [
                encl_sub(
                    prec,
                    &encl_mul_signed(prec, &x_minus_half, re),
                    &encl_mul_signed(prec, &y_encl, im),
                ),
                encl_add(
                    prec,
                    &encl_mul_signed(prec, &x_minus_half, im),
                    &encl_mul_signed(prec, &y_encl, re),
                ),
            ];
            let mut pi_multiples = [Vec::new(), Vec::new()];
            if let [k] = ln.pi_multiples[1].as_slice() {
                pi_multiples = [vec![-(k * y)], vec![k * x, -(k * self.d()) >> 1u32]];
            }
            out = out.add(
                prec,
                Logarithm {
                    parts,
                    pi_multiples,
                },
            );
        }
        Some(
            out.add(prec, self.ln_gamma_mu(&a, w, prec, state)?)
                .add(prec, self.ln_gamma_mu(&b, w, prec, state)?)
                .sub(prec, self.ln_gamma_mu(&s, w, prec, state)?)
                .enclosure(prec, self),
        )
    }

    // ln B(a, b), if a part of a or b is large. Let y be the least of a, b, and c = 1 - a - b, and
    // let L be the function from `ln_sin_pi`.
    //
    // - If y is a or b, and x is the other one, this is ln Gamma(y) + ln Gamma(x) - ln Gamma(x +
    //   y).
    // - If y = c, it is ln pi - L(b) - ln Gamma(s) + ln Gamma(a) - ln Gamma(a + y).
    //
    // If x or t = x + y is close to the negative real axis, ln Gamma(x) - ln Gamma(t) = L(t) - L(x)
    // + ln Gamma(1 - t) - ln Gamma(1 - x). See `ComplexBetaArguments::large_enclosure`.
    //
    // If y is a or b, and it is large, too, `ln_huge_enclosure` is used instead of the first
    // formula, whose terms may be much greater than their sum.
    fn ln_large_enclosure(&self, w: u64, state: &LnGammaState) -> Option<ComplexBracket> {
        let (mut a, mut b, s) = (self.a_point(), self.b_point(), self.sum_point());
        let c = self.complement(&s);
        let [a_norm, b_norm, c_norm] = [&a, &b, &c]
            .map(|z| complex_encl_abs_squared(BOUND_PREC, &self.enclose(z, BOUND_PREC)).1);
        let c_is_least = c_norm <= a_norm && c_norm <= b_norm;
        if c_is_least {
            if self.integer_sign(&b).is_some() {
                swap(&mut a, &mut b);
            }
        } else if a_norm <= b_norm {
            // Now b is the least number.
            swap(&mut a, &mut b);
        }
        let size = self.size(if c_is_least { &c } else { &b });
        if !c_is_least && size > LARGE_EXPONENT {
            return self.ln_huge_enclosure(w, state);
        }
        let extra = (u64::from(max(self.size(&a), self.size(&b)).saturating_add(4).ilog2()) << 1)
            + size.min(LARGE_EXPONENT)
            + 1;
        let prec = w + extra + 32;
        let mut x = a;
        let (mut out, y, mut t) = if c_is_least {
            (
                Logarithm::new([
                    ln_of_encl(&pi_encl(prec), prec),
                    encl_exact(BigExponentFloat::ZERO),
                ])
                .sub(prec, self.ln_sin_pi(&b, false, prec)?)
                .sub(prec, self.ln_gamma(&s, w, extra, state)?),
                c,
                self.complement(&b),
            )
        } else {
            (self.ln_gamma(&b, w, extra, state)?, b, s)
        };
        let is_far_left = |z: &Point| {
            let [x, y] = self.enclose(z, BOUND_PREC);
            x.1 < 0u32 && -&x.1 > abs_encl(&y).1
        };
        if is_far_left(&x) || is_far_left(&t) {
            // If t = 1 - b is real, b is the limit from above, so t is the limit from below.
            out = out
                .add(prec, self.ln_sin_pi(&t, c_is_least, prec)?)
                .sub(prec, self.ln_sin_pi(&x, false, prec)?);
            (x, t) = (self.complement(&t), self.complement(&x));
        }
        let quotient = self.ln_gamma_quotient([&x, &y, &t], w, prec, state)?;
        Some(
            out.add(prec, Logarithm::new(quotient))
                .enclosure(prec, self),
        )
    }

    // Enclosures of the parts of ln B(a, b) at the Ziv level `w`, or `None` if there are none at
    // this level
    fn ln_enclosure(&self, w: u64, state: &LnGammaState) -> Option<ComplexBracket> {
        let (a, b) = (self.a_point(), self.b_point());
        let size = max(self.size(&a), self.size(&b));
        if size > LARGE_EXPONENT {
            return self.ln_large_enclosure(w, state);
        }
        // The size of the logarithm of a gamma function is at most about 2^e * e.
        let extra = size + (u64::from((size + 4).ilog2()) << 1);
        let prec = w + extra + 16;
        Some(
            self.ln_gamma(&a, w, extra, state)?
                .add(prec, self.ln_gamma(&b, w, extra, state)?)
                .sub(prec, self.ln_gamma(&self.sum_point(), w, extra, state)?)
                .enclosure(prec, self),
        )
    }

    // The parts of ln B(a, b), not yet rounded, if they are small, and a, b, or a + b is close to
    // an integer. A part isn't always found. `is_small` tells which parts are known to be small.
    // `p` is the working precision.
    //
    // Let B(a, b) = (x + yi) / d, where x is positive.
    //
    // - The real part is ln(1 + u) / 2, where u = (x^2 + y^2 - d^2) / d^2, and ln(1 + u) / 2 = u /
    //   2
    //   - u^2 / 4 + u^3 / 6 - ..., where the sum of the terms that are omitted is less than u^4 /
    //     4.
    // - The imaginary part is the argument of x + yi. See `small_argument`.
    //
    // If a + b is close to an integer and no other number is, only the imaginary part is
    // considered, and it is known that it isn't close to a number with few bits.
    fn ln_parts_near_integers(
        &self,
        method: Method,
        is_small: [bool; 2],
        precs: [u64; 2],
        p: u64,
        limits: Limits,
        state: &LnGammaState,
    ) -> Option<[Option<BigExponentFloat>; 2]> {
        let (quotient, sine) = self.near_integer_quotient(method, p, limits, state)?;
        let limits = limits.products;
        if let Some((b, _)) = sine {
            if !is_small[1] {
                return None;
            }
            let arg = arg_encl(p, &self.pi_over_sin_factor(&quotient, &b, p)?.0)?;
            return Some([None, unrounded_from_bracket(&arg, precs[1])]);
        }
        let (
            SparseComplex {
                real: x,
                imaginary: y,
            },
            d,
        ) = quotient.evaluate(self.d.as_ref());
        let mul = |x: &SparseReal, y: &SparseReal| x.mul(y, limits);
        let real = || {
            let d_squared = mul(&d, &d);
            let u = mul(&x, &x)
                .add(&mul(&y, &y), limits)
                .sub(&d_squared, limits);
            if u.is_zero() {
                return Some(BigExponentFloat::ZERO);
            }
            let (e_u, e_d) = (u.exponent()?, least_exponent(&d_squared)?);
            if &e_u - &e_d > NEAR_EXPONENT {
                return None;
            }
            let u_squared = mul(&u, &u);
            // (6ud^4 - 3u^2 d^2 + 2u^3) / (12d^6), where u and d^2 are the numbers that were just
            // computed
            let d_fourth = mul(&d_squared, &d_squared);
            let mut numerator = scale_sparse(&mul(&u, &d_fourth), 6)
                .sub(&scale_sparse(&mul(&u_squared, &d_squared), 3), limits)
                .add(&scale_sparse(&mul(&u_squared, &u), 2), limits);
            numerator.add_error((e_u << 2u32) - e_d + Integer::TWO);
            numerator.unrounded_quotient(
                &scale_sparse(&mul(&d_fourth, &d_squared), 12),
                precs[0],
                EXACT,
            )
        };
        Some([
            if is_small[0] { real() } else { None },
            if is_small[1] {
                small_argument([&x, &y], precs[1], limits)
            } else {
                None
            },
        ])
    }

    // The logarithm of the gamma function of z, for the imaginary part only, where z = u + vi. If z
    // is large, |v| must be much smaller than |u|. Exponents of errors that aren't included in the
    // result are appended to `errors`. If z is a negative real number, this is the limit from
    // above.
    fn ln_gamma_near_real_axis(
        &self,
        z: &Point,
        p: u64,
        errors: &mut Vec<Integer>,
        state: &LnGammaState,
    ) -> Option<Logarithm> {
        let size = self.size(z);
        if size <= LARGE_EXPONENT {
            return self.ln_gamma(z, p, size + 8, state);
        }
        let zero = || encl_exact(BigExponentFloat::ZERO);
        let is_left = self.is_left(z);
        let right = if is_left {
            self.complement(z)
        } else {
            z.clone()
        };
        let mut out = Logarithm::new([zero(), zero()]);
        if let Some(e_v) = self.exponent(&right.im) {
            let e_u = self.exponent(&right.re)?;
            if &e_v - &e_u > -2i32 {
                return None;
            }
            // Im(ln Gamma(u + vi)) = v(ln u + r), where |r| < 1 / u + 4v^2 / u^2
            let least_u = e_u - Integer::TWO;
            errors.push(&e_v - &least_u);
            errors.push(
                e_v * const { Integer::const_from_unsigned(3) } - (least_u << 1u32) + Integer::TWO,
            );
            let [u, v] = self.enclose(&right, p);
            out.parts[1] = encl_mul_signed(p, &v, &ln_of_encl(&u, p));
        }
        Some(if is_left {
            // ln Gamma(z) = ln pi - L(z) - ln Gamma(1 - z)
            out.add(p, self.ln_sin_pi(z, false, p)?).neg()
        } else {
            out
        })
    }

    // The imaginary part of ln B(a, b), not yet rounded, if one of the numbers a and b, which is
    // called g = c + di here, is much smaller than the other one, h, and h is close to the real
    // axis. Let z = x + yi be h or 1 - a - b, whichever has a positive real part. Then the
    // imaginary part may be close to -cy / x. `p` is the working precision.
    //
    // ln Gamma(z + g) - ln Gamma(z) = g ln z + g(g - 1) / (2z) + e, where, by Stirling's formula,
    // |e| is at most |g|(2 + |g|)^2 / |z|^2. By Cauchy's estimate, since e is real if z and g are,
    // with circles whose radii are proportional to x and 2 + |g|, |Im(e)| is less than 2^10 *
    // (|g|(2 + |g|)^2 * |y| / x^3 + (2 + |g|)^2 * |d| / x^2). So with q = y / x, the imaginary part
    // of ln Gamma(z) - ln Gamma(z + g) is
    //
    // -cq + cq^3 / 3 + c(c - 1)q / (2x) - d ln|z|,
    //
    // with an error of less than that bound, |cq^5|, |c(c - 1)q^3 / x|, and |d|(2|c| + 1) / x.
    //
    // The rest of ln B(a, b) is ln Gamma(g) if z = h, and ln Gamma(g) + L(a + b) - L(h) if z = 1 -
    // a - b, as in `ln_large_enclosure`, where L is the function from `ln_sin_pi`.
    //
    // If a and b are both large, and 1 - a - b is much smaller, the imaginary part isn't close to
    // such a quotient, since it contains a large multiple of pi.
    fn ln_imaginary_part_near_quotient(
        &self,
        prec: u64,
        p: u64,
        state: &LnGammaState,
    ) -> Option<BigExponentFloat> {
        let (mut a, mut b, s) = (self.a_point(), self.b_point(), self.sum_point());
        if self.a[0] < self.b[0] {
            swap(&mut a, &mut b);
        }
        let t = self.complement(&s);
        // Whether g is much smaller than z, and z is close to the positive real axis
        let is_valid = |z: &Point, g: &Point| {
            let (Some(e_x), Some(e_y)) = (self.exponent(&z.re), self.exponent(&z.im)) else {
                return false;
            };
            let least_x = e_x - Integer::TWO;
            self.quotient(&z.re, BOUND_PREC).0 > 0u32
                && least_x >= 16u32
                && e_y - &least_x <= NEAR_EXPONENT
                && self.exponent(&g.re).is_some()
                && [&g.re, &g.im]
                    .into_iter()
                    .filter_map(|x| self.exponent(x))
                    .all(|e| e - &least_x <= -9i32)
        };
        let mut errors = Vec::new();
        let (z, g, rest) = if is_valid(&a, &b) {
            let rest = self.ln_gamma_near_real_axis(&b, p, &mut errors, state)?;
            (a, b, rest)
        } else if is_valid(&t, &a) {
            let rest = self
                .ln_gamma_near_real_axis(&a, p, &mut errors, state)?
                .add(p, self.ln_sin_pi(&s, false, p)?)
                .sub(p, self.ln_sin_pi(&b, false, p)?);
            (t, a, rest)
        } else {
            return None;
        };
        let [_, mut rest] = rest.enclosure(p, self);
        let (e_x, e_y) = (self.exponent(&z.re)?, self.exponent(&z.im)?);
        let (e_c, e_d) = (self.exponent(&g.re)?, self.exponent(&g.im));
        let e_g = max(Some(&e_c), e_d.as_ref()).unwrap() + Integer::ONE;
        let least_x = e_x - Integer::TWO;
        let e_q = &e_y - &least_x;
        // An exponent of 2 + |g|
        let e_g_2 = max(&e_g, &Integer::ONE) + Integer::ONE;
        let three = const { Integer::const_from_unsigned(3) };
        let ten = const { Integer::const_from_unsigned(10) };
        errors.push((&e_g + (&e_g_2 << 1u32) + &e_y + &ten).sub_mul(&least_x, &three));
        errors.push((&e_c).add_mul(&e_q, &const { Integer::const_from_unsigned(5) }));
        errors.push((&e_c + &e_g_2 - &least_x).add_mul(&e_q, &three));
        if let Some(e_d) = e_d {
            errors.push(&e_d + (&e_g_2 << 1u32) - (&least_x << 1u32) + &ten);
            errors.push(&e_d + &e_g_2 + Integer::TWO - &least_x);
            let ln = half(ln_of_encl(
                &complex_encl_abs_squared(p, &self.enclose(&z, p)),
                p,
            ));
            rest = encl_sub(p, &rest, &encl_mul_signed(p, &self.quotient(&g.im, p), &ln));
        }
        // The first terms, multiplied by 6x^3 D, where D is the common denominator, are -6cyx^2 +
        // 2cy^3 + 3c(c - D)yx.
        let mul = |factors: &[&SparseReal]| {
            let mut out = factors[0].clone();
            for x in &factors[1..] {
                out = out.mul(x, EXACT);
            }
            out
        };
        let number = |x: i64| SparseReal::new(&x.into());
        let mut c_minus_one = g.re.clone();
        c_minus_one.push(-self.d());
        let [x, y, c, c_minus_one] =
            [z.re, z.im, g.re, c_minus_one].map(|x| SparseReal::from_terms(x, None, EXACT));
        let cy = mul(&[&c, &y]);
        let mut numerator = mul(&[&cy, &x, &x, &number(-6)])
            .add(&mul(&[&cy, &y, &y, &number(2)]), EXACT)
            .add(&mul(&[&cy, &c_minus_one, &x, &number(3)]), EXACT);
        let denominator = mul(&[&x, &x, &x, &SparseReal::new(&self.d()), &number(6)]);
        numerator = numerator.add(&sparse_from_encl(&rest).mul(&denominator, EXACT), EXACT);
        let e_denominator = denominator.exponent()?;
        for e in errors {
            numerator.add_error(e + &e_denominator);
        }
        numerator.unrounded_quotient(&denominator, prec, EXACT)
    }

    // The real part of ln B(a, b), not yet rounded, if a = x + yi and b = d + ci, where y and c
    // have the same sign, 1 is much smaller than |c|, |c| and |x| are much smaller than |y|, and
    // |d| is much smaller than |c|. Then the real part may be close to -|c|x / |y|. `p` is the
    // working precision.
    //
    // Suppose that y and c are positive. With the formula from `ln_imaginary_part_near_quotient`
    // and Stirling's formula for ln Gamma(b), the real part of ln B(a, b) is
    //
    // -cq + cq^3 / 3 + c^2 q / (2y) + d(ln|b| - ln|a|) - ln|b| / 2 + ln(2 pi) / 2,
    //
    // where q = x / y, with an error of less than 2^10 * (c^3 |x| / y^3 + c^2 |d| / y^2), |cq^5|,
    // |2c^2 q^3 / y|, |2cd / y|, |d^3 / c^2|, 1 / c, and c / y. The last two bounds must be small,
    // since the logarithms may cancel: if d = -1/2 and y = c^2, their sum is close to ln(2 pi) / 2.
    fn ln_real_part_near_quotient(&self, prec: u64, p: u64) -> Option<BigExponentFloat> {
        let (mut a, mut b) = (&self.a, &self.b);
        if a[1].lt_abs(&b[1]) {
            swap(&mut a, &mut b);
        }
        let ([x, y], [d, c]) = (a, b);
        let is_lower = *y < 0u32;
        if (*c < 0u32) != is_lower {
            return None;
        }
        let (y, c) = if is_lower {
            (-y, -c)
        } else {
            (y.clone(), c.clone())
        };
        let term = |x: &BigExponentFloat| self.exponent(from_ref(x));
        let (e_x, e_y, e_c, e_d) = (term(x)?, term(&y)?, term(&c)?, term(d));
        let (least_y, least_c) = (&e_y - Integer::TWO, &e_c - Integer::TWO);
        let e_q = &e_x - &least_y;
        if least_c < 16u32
            || &e_c - &least_y > -8i32
            || e_q > -8i32
            || e_d.as_ref().is_some_and(|e| e - &least_c > -8i32)
        {
            return None;
        }
        let three = const { Integer::const_from_unsigned(3) };
        let ten = const { Integer::const_from_unsigned(10) };
        let mut errors = vec![
            -&least_c,
            &e_c - &least_y,
            (&e_x + &ten).add_mul(&e_c - &least_y, &three),
            (&e_c).add_mul(&e_q, &const { Integer::const_from_unsigned(5) }),
            ((&e_c << 1u32) - &least_y + Integer::ONE).add_mul(&e_q, &three),
        ];
        let ln = |z: &[BigExponentFloat; 2]| {
            let z = z.each_ref().map(|x| self.quotient(from_ref(x), p));
            half(ln_of_encl(&complex_encl_abs_squared(p, &z), p))
        };
        let pi = pi_encl(p);
        let ln_b = ln(b);
        let mut rest = half(encl_sub(
            p,
            &ln_of_encl(&(&pi.0 << 1u32, &pi.1 << 1u32), p),
            &ln_b,
        ));
        if let Some(e_d) = e_d {
            errors.push(&e_d + (&e_c << 1u32) - (&least_y << 1u32) + &ten);
            errors.push(&e_d + &e_c - &least_y + Integer::ONE);
            errors.push(e_d * &three - (least_c << 1u32));
            rest = encl_add(
                p,
                &rest,
                &encl_mul_signed(
                    p,
                    &self.quotient(from_ref(d), p),
                    &encl_sub(p, &ln_b, &ln(a)),
                ),
            );
        }
        // The first terms, multiplied by 6y^3 D, where D is the common denominator, are -6cxy^2 +
        // 2cx^3 + 3c^2 xy.
        let [x, y, c] = [x, &y, &c].map(SparseReal::new);
        let mul = |x: &SparseReal, y: &SparseReal| x.mul(y, EXACT);
        let (cx, y_squared) = (mul(&c, &x), mul(&y, &y));
        let mut numerator = scale_sparse(&mul(&cx, &y_squared), -6)
            .add(&scale_sparse(&mul(&cx, &mul(&x, &x)), 2), EXACT)
            .add(&scale_sparse(&mul(&cx, &mul(&c, &y)), 3), EXACT);
        let denominator = scale_sparse(&mul(&mul(&y_squared, &y), &SparseReal::new(&self.d())), 6);
        numerator = numerator.add(&sparse_from_encl(&rest).mul(&denominator, EXACT), EXACT);
        let e_denominator = denominator.exponent()?;
        for e in errors {
            numerator.add_error(e + &e_denominator);
        }
        numerator.unrounded_quotient(&denominator, prec, EXACT)
    }

    // The parts of ln B(a, b), not yet rounded. The parts that are already known are in `found`.
    fn unrounded_ln(
        &self,
        mut found: [Option<BigExponentFloat>; 2],
        precs: [u64; 2],
    ) -> [BigExponentFloat; 2] {
        let state = LnGammaState::new(false);
        let mut w = max(precs[0], precs[1]) + 32;
        let mut level = 0;
        let small = BigExponentFloat::power_of_2(const { NEAR_EXPONENT as i64 });
        loop {
            if let Some(parts) = self.ln_enclosure(w, &state) {
                let mut is_small = parts
                    .each_ref()
                    .map(|(lo, hi)| *lo > -&small && *hi < small);
                fill_parts(
                    &mut found,
                    [
                        unrounded_from_bracket(&parts[0], precs[0]),
                        unrounded_from_bracket(&parts[1], precs[1]),
                    ],
                );
                let limits = self.limits(w, level);
                // The product and B(a, b) have the same argument, up to a multiple of pi.
                if found[1].is_none()
                    && is_small[1]
                    && let Some(SparseComplex { real, imaginary }) = self.conjugate_product(limits)
                {
                    let (x, y) = if real.sign() == Some(Less) {
                        (real.neg(), imaginary.neg())
                    } else {
                        (real, imaginary)
                    };
                    found[1] = small_argument([&x, &y], precs[1], limits.products);
                }
                for method in [Method::Both, Method::One, Method::Sum] {
                    for (is_small, found) in is_small.iter_mut().zip(&found) {
                        *is_small &= found.is_none();
                    }
                    if is_small == [false; 2] {
                        break;
                    }
                    if let Some(parts) =
                        self.ln_parts_near_integers(method, is_small, precs, w, limits, &state)
                    {
                        fill_parts(&mut found, parts);
                    }
                }
                if found[0].is_none() {
                    found[0] = self.ln_real_part_near_quotient(precs[0], w);
                }
                if found[1].is_none() {
                    found[1] = self.ln_imaginary_part_near_quotient(precs[1], w, &state);
                }
            }
            if found.iter().all(Option::is_some) {
                return found.map(Option::unwrap);
            }
            w <<= 1;
            level += 1;
        }
    }

    // The imaginary part of ln B(a, b), not yet rounded, if a and b are real, or if b = conj(a).
    // This is pi times the sum of the floors of a and b, minus that of a + b, where only negative
    // numbers are considered, and where a and b are omitted if they aren't real.
    fn unrounded_ln_imaginary_part_if_exact(&self, prec: u64) -> BigExponentFloat {
        let mut multiple = Vec::new();
        for (z, is_sum) in
            [(self.a_point(), false), (self.b_point(), false), (self.sum_point(), true)]
        {
            if self.exponent(&z.im).is_some() || self.quotient(&z.re, BOUND_PREC).1 >= 0u32 {
                continue;
            }
            let (mut floor, _, r) = self.reduce(&z.re);
            if self.quotient(&r, BOUND_PREC).0 < 0u32 {
                floor.push(-self.d());
            }
            multiple.extend(floor.into_iter().map(|x| if is_sum { -x } else { x }));
        }
        if self.exponent(&multiple).is_none() {
            return BigExponentFloat::ZERO;
        }
        // This terminates, since pi is irrational.
        let mut w = prec + 32;
        loop {
            let multiple = self.quotient(&multiple, w);
            if let Some(x) =
                unrounded_from_bracket(&encl_mul_signed(w, &multiple, &pi_encl(w)), prec)
            {
                return x;
            }
            w <<= 1;
        }
    }

    // The parts of ln B(a, b), not yet rounded, where `real` is given if a and b are real. If
    // `only_real` is true, the imaginary part isn't computed.
    fn unrounded_ln_parts(
        &self,
        real: Option<&BetaArguments>,
        precs: [u64; 2],
        only_real: bool,
    ) -> [BigExponentFloat; 2] {
        if self.integer_sign(&self.sum_point()) == Some(false) {
            return [BigExponentFloat::NEGATIVE_INFINITY, BigExponentFloat::NAN];
        }
        if let Some(real) = real {
            let (t, _, o) = real.ln_abs_beta(true, precs[0] + 2, Floor);
            // No number with `prec` + 1 bits is strictly between t and the next number with `prec`
            // + 2 bits.
            let re = if o == Equal {
                t
            } else {
                beside(t, true, precs[0])
            };
            return [
                re,
                if only_real {
                    BigExponentFloat::ZERO
                } else {
                    self.unrounded_ln_imaginary_part_if_exact(precs[1])
                },
            ];
        }
        let imaginary = if only_real {
            Some(BigExponentFloat::ZERO)
        } else if self.a[0] == self.b[0] && self.a[1] == -&self.b[1] {
            Some(self.unrounded_ln_imaginary_part_if_exact(precs[1]))
        } else {
            None
        };
        self.unrounded_ln([None, imaginary], precs)
    }
}

// The parts of ln B(a, b), not yet rounded: rounding either part of the result to the corresponding
// precision, with any rounding mode, gives the same value and `Ordering` as rounding that part of
// the exact value. If `only_real` is true, the second part is meaningless.
//
// This is equivalent to `lnBetaPart` from `AzComplexBigExpFloat/LnBeta.lean`, Azurite, except that
// it has no fuel, and that the parts aren't rounded.
pub(crate) fn unrounded_ln_beta(
    a: ComplexBigExponentFloat,
    b: ComplexBigExponentFloat,
    precs: [u64; 2],
    only_real: bool,
) -> [BigExponentFloat; 2] {
    if !is_finite(&a) || !is_finite(&b) || is_pole(&a) || is_pole(&b) {
        return NAN_PARTS;
    }
    let real = (a.imaginary == 0u32 && b.imaginary == 0u32)
        .then(|| BetaArguments::from_floats(a.real.clone(), b.real.clone()));
    ComplexBetaArguments::from_floats(a, b).unrounded_ln_parts(real.as_ref(), precs, only_real)
}

// This is `unrounded_ln_beta` for a `ComplexBigExponentFloat` and a `GaussianRational`.
//
// This is equivalent to `lnBetaFloatGaussianRatPart` from
// `AzComplexBigExpFloat/LnBetaGaussianRat.lean`, Azurite, except that it has no fuel, and that the
// parts aren't rounded.
pub(crate) fn unrounded_ln_beta_float_rational(
    a: ComplexBigExponentFloat,
    b: &GaussianRational,
    precs: [u64; 2],
    only_real: bool,
) -> [BigExponentFloat; 2] {
    if !is_finite(&a) || is_pole(&a) || is_rational_pole(b) {
        return NAN_PARTS;
    }
    let real = (a.imaginary == 0u32 && b.numerator_ref().imaginary == 0u32)
        .then(|| BetaArguments::from_float_and_rational(a.real.clone(), &b.real()));
    ComplexBetaArguments::from_float_and_rational(a, b).unrounded_ln_parts(
        real.as_ref(),
        precs,
        only_real,
    )
}

// This is `unrounded_ln_beta` for `GaussianRational`s.
//
// This is equivalent to `lnBetaGaussianRatPart` from `AzComplexBigExpFloat/LnBetaGaussianRat.lean`,
// Azurite, except that it has no fuel, and that the parts aren't rounded.
pub(crate) fn unrounded_ln_beta_rational(
    a: &GaussianRational,
    b: &GaussianRational,
    precs: [u64; 2],
    only_real: bool,
) -> [BigExponentFloat; 2] {
    if is_rational_pole(a) || is_rational_pole(b) {
        return NAN_PARTS;
    }
    let real = (a.numerator_ref().imaginary == 0u32 && b.numerator_ref().imaginary == 0u32)
        .then(|| BetaArguments::from_rationals(&a.real(), &b.real()));
    ComplexBetaArguments::from_rationals(a, b).unrounded_ln_parts(real.as_ref(), precs, only_real)
}
