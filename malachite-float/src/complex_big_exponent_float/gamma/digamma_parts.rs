// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::big_exponent_float::bracket::{
    BOUND_PREC, Bracket, atan_encl, encl_add, encl_div, encl_div_signed, encl_exact, encl_mul,
    encl_mul_signed, encl_sub, encl_widen, lesser, one_minus_exp_neg_encl, pi_encl,
};
use crate::big_exponent_float::exponential::exp::power_of_2_integer;
use crate::big_exponent_float::gamma::digamma::digamma_helper;
use crate::big_exponent_float::gamma::gamma::{LnGammaState, ln_gamma_shift_threshold, ln_of_encl};
use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::arithmetic::sparse::{EXACT, SparseReal};
use crate::complex_big_exponent_float::bracket::{
    ComplexBracket, complex_encl_abs_squared, complex_encl_conjugate, complex_encl_mul,
};
use crate::complex_big_exponent_float::gamma::gamma_parts::{
    GammaArgument, complex_abs_bound, secant_squared_bound, shifted_argument, stirling_terms,
    unrounded_by_symmetry, unrounded_by_symmetry_rational, unrounded_parts,
};
use alloc::vec;
use core::cmp::Ordering::*;
use core::cmp::max;
use malachite_base::num::arithmetic::traits::{Parity, Square};
use malachite_base::num::basic::traits::{One, Two, Zero};
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::exponential::traits::CeilingLogBase2;
use malachite_base::rounding_modes::RoundingMode::*;
use malachite_nz::integer::Integer;
use malachite_q::gaussian_rational::GaussianRational;

// The digamma function psi of z = a + bi with b > 0 is computed with the quantities from
// `gamma_parts.rs`, following Azurite's `AzComplexBigExpFloat/Digamma.lean` and the files that it
// is based on.
//
// - If a >= 1/2, psi(z) = ln y - 1 / (2y) + nu(y) - (1 / z + 1 / (z + 1) + ... + 1 / (z + n - 1)),
//   where y = z + n. nu(y) is enclosed by the derivative of Stirling's series.
// - If a < 1/2, psi(z) = conj(psi(1 - conj(z))) - pi * cot(pi z).
//
// In the first case, every term of the imaginary part other than Im(nu(y)) is positive, and all of
// them, including the bound for the error of nu(y), are small multiples of b if b is small. So the
// error of the imaginary part is relative. This replaces the use of the trigamma function in
// Azurite.

// nu(y) = psi(y) - ln y + 1 / (2y), where y = x + bi, x and b are positive, `inverse` encloses 1 /
// y, and `abs_squared` encloses |y|^2, by the series -c_1 / y^2 + c_2 / y^4 - c_3 / y^6 + ...,
// using fewer than `m` terms. c_k = (2k - 1) * a_k, where the a_k are the coefficients of
// Stirling's series.
//
// Let U = 2|y| / (|y| + x). If the series is ended before the kth term, the absolute value of the
// remainder R(y) is at most U^(k + 1) * c_k / |y|^(2k). Its derivative is the remainder of the
// series of the trigamma function, and
//
// R'(y) = (2k + 1) * (the integral of (B - B(t)) / (t + y)^(2k + 2) for t from 0 to infinity),
//
// where B is a Bernoulli number, B(t) is a periodic Bernoulli function, and B - B(t) doesn't change
// its sign (see https://dlmf.nist.gov/5.11#ii). Since |t + y| >= (t + |y|) / sqrt(U), |R'(y)| is at
// most 2k * c_k * U^(k + 1) / |y|^(2k + 1). Integrating this from x to y shows that |Im(R(y))| is
// at most 2k * b * c_k * U^(k + 1) / x^(2k + 1).
//
// This is equivalent to `cpsiNu` from `AzComplexBigExpFloat/DigammaBracket.lean`, Azurite, except
// for the bound for the imaginary part.
fn digamma_nu_encl(
    prec: u64,
    w: u64,
    m: u64,
    y: &ComplexBracket,
    inverse: &ComplexBracket,
    y_abs_squared: &Bracket,
    state: &LnGammaState,
) -> ComplexBracket {
    let mul_up = |x: &BigExponentFloat, y: &BigExponentFloat| {
        x.mul_prec_round_ref_ref(y, BOUND_PREC, Ceiling).0
    };
    let [x, b] = y;
    let u = secant_squared_bound(y, y_abs_squared);
    // Upper bounds for 1 / x and 1 / x^2
    let x_inverse = x.0.reciprocal_prec_round_ref(BOUND_PREC, Ceiling).0;
    let x_inverse_square = mul_up(&x_inverse, &x_inverse);
    let tolerance = power_of_2_integer(-Integer::from(w + 16));
    let inverse_square = complex_encl_mul(prec, inverse, inverse);
    // 1 / y^(2k)
    let mut p = inverse_square.clone();
    // U^(k + 1)
    let mut u_power = mul_up(&u, &u);
    // 1 / x^(2k + 1)
    let mut x_power = mul_up(&x_inverse, &x_inverse_square);
    let mut sum = [const { (BigExponentFloat::ZERO, BigExponentFloat::ZERO) }; 2];
    let mut k = 1;
    loop {
        let odd = encl_exact(BigExponentFloat::from((k << 1) - 1));
        let c = encl_mul(prec, &state.stirling_coefficient(k, prec), &odd);
        let term = p.each_ref().map(|p| encl_mul_signed(prec, p, &c));
        let remainder = mul_up(&u_power, &complex_abs_bound(&term));
        if k >= m || remainder <= tolerance {
            let imaginary_remainder = [&u_power, &x_power, &BigExponentFloat::from(k << 1)]
                .into_iter()
                .fold(mul_up(&b.1, &c.1), |r, x| mul_up(&r, x));
            let [re, im] = &sum;
            return [
                encl_widen(prec, re, &remainder),
                encl_widen(prec, im, &lesser(remainder, imaginary_remainder)),
            ];
        }
        for (s, t) in sum.iter_mut().zip(&term) {
            *s = if k.odd() {
                encl_sub(prec, s, t)
            } else {
                encl_add(prec, s, t)
            };
        }
        p = complex_encl_mul(prec, &p, &inverse_square);
        u_power = mul_up(&u_power, &u);
        x_power = mul_up(&x_power, &x_inverse_square);
        k += 1;
    }
}

// psi(x + bi), where x is at least about 1/2 and b > 0. The result is `None` if the enclosures are
// too wide.
//
// This is equivalent to `cpsiDirect` from `AzComplexBigExpFloat/DigammaBracket.lean`, Azurite,
// except that the threshold need not be a power of 2.
fn digamma_right_encl(
    prec: u64,
    w: u64,
    threshold: u64,
    x: &ComplexBracket,
    state: &LnGammaState,
) -> Option<ComplexBracket> {
    let (y, shift) = shifted_argument(prec, threshold, x)?;
    let norm = complex_encl_abs_squared(prec, &y);
    let (ln_lo, ln_hi) = ln_of_encl(&norm, prec);
    let ln = (ln_lo >> 1u32, ln_hi >> 1u32);
    let arg = atan_encl(prec, &encl_div(prec, &y[1], &y[0]));
    let inverse = complex_encl_conjugate(y.clone()).map(|z| encl_div_signed(prec, &z, &norm));
    let terms = stirling_terms(w, threshold, &norm);
    let nu = digamma_nu_encl(prec, w, terms, &y, &inverse, &norm, state);
    let half_inverse = inverse.map(|(lo, hi)| (lo >> 1u32, hi >> 1u32));
    let mut re = encl_add(prec, &encl_sub(prec, &ln, &half_inverse[0]), &nu[0]);
    let mut im = encl_add(prec, &encl_sub(prec, &arg, &half_inverse[1]), &nu[1]);
    if shift != 0 {
        // 1 / (x + j + bi) = (x + j - bi) * r, where r = 1 / ((x + j)^2 + b^2)
        let one = encl_exact(BigExponentFloat::ONE);
        let b_squared = encl_mul(prec, &x[1], &x[1]);
        let mut sum = encl_exact(BigExponentFloat::ZERO);
        let mut r_sum = encl_exact(BigExponentFloat::ZERO);
        for j in 0..shift {
            let x = encl_add(prec, &x[0], &encl_exact(BigExponentFloat::from(j)));
            let norm = encl_add(prec, &encl_mul(prec, &x, &x), &b_squared);
            let r = encl_div(prec, &one, &norm);
            sum = encl_add(prec, &sum, &encl_mul(prec, &x, &r));
            r_sum = encl_add(prec, &r_sum, &r);
        }
        re = encl_sub(prec, &re, &sum);
        im = encl_add(prec, &im, &encl_mul(prec, &x[1], &r_sum));
    }
    Some([re, im])
}

impl GammaArgument {
    // Enclosures of the parts of psi(z), where z is this number, at the Ziv level `w`, or `None` if
    // there are none at this level.
    //
    // If a < 1/2, let r be the difference between a and an integer nearest to it, s = sin(pi |r|),
    // c = cos(pi r), h = 1 - e^(-2 pi b), and D = 4(1 - h)s^2 + h^2. Then the real part of pi *
    // cot(pi z) is 4 pi (1 - h)sc / D, or its negative if r is negative, and the imaginary part is
    // -pi * h * (2 - h) / D.
    //
    // This is equivalent to `cpsiBoxE`, `cpsiBox`, and `cpsiBoxRat` from
    // `AzComplexBigExpFloat/DigammaBracket.lean` and
    // `AzComplexBigExpFloat/DigammaGaussianRat.lean`, Azurite.
    pub(crate) fn digamma_enclosure(&self, w: u64, state: &LnGammaState) -> Option<ComplexBracket> {
        let threshold = ln_gamma_shift_threshold(w, w);
        let prec = w + (threshold.ceiling_log_base_2() << 1) + (u64::from(w.ilog2()) << 1) + 16;
        let x = self.stirling_argument(prec);
        let [re, im] = digamma_right_encl(prec, w, threshold, &x, state)?;
        if self.reflection.is_none() {
            return Some([re, im]);
        }
        let ([c, s], is_negative) = self.cos_sin_pi_abs(prec)?;
        let pi = pi_encl(prec);
        let pi_b = encl_mul(prec, &x[1], &pi);
        let h = one_minus_exp_neg_encl(prec, &(&pi_b.0 << 1u32, &pi_b.1 << 1u32));
        let (q_lo, q_hi) = encl_sub(prec, &encl_exact(BigExponentFloat::ONE), &h);
        let four_q_s = encl_mul_signed(prec, &(q_lo << 2u32, q_hi << 2u32), &s);
        // This is positive, because h is, and because its square is about 1 if the lower bound for
        // e^(-2 pi b) is negative.
        let d = encl_add(
            prec,
            &encl_mul_signed(prec, &four_q_s, &s),
            &encl_mul(prec, &h, &h),
        );
        let pi_over_d = encl_div(prec, &pi, &d);
        let cot_re = encl_mul_signed(prec, &encl_mul_signed(prec, &four_q_s, &c), &pi_over_d);
        let two_minus_h = encl_sub(prec, &encl_exact(BigExponentFloat::TWO), &h);
        let minus_cot_im = encl_mul(prec, &encl_mul(prec, &h, &two_minus_h), &pi_over_d);
        Some([
            if is_negative {
                encl_add(prec, &re, &cot_re)
            } else {
                encl_sub(prec, &re, &cot_re)
            },
            encl_sub(prec, &minus_cot_im, &im),
        ])
    }

    // The parts of psi(z), not yet rounded, if z is close to a pole. A part isn't always found. `p`
    // is the working precision.
    //
    // Let z = -n + t, where t = u + bi, n is a nonnegative integer, and |u| and b are less than
    // 2^-17. psi(z) + 1 / t is the sum of a constant and of 1 / (k + 1) - 1 / (z + k) for the k >=
    // 0 other than n, and its value at t = 0 is psi(n + 1). The derivative of this sum is that of
    // the terms 1 / (z + k)^2, whose absolute values add up to less than 2 * zeta(2) * 1.01 < 4. So
    // the real part of psi(z) is -u / |t|^2 + psi(n + 1) + e, where |e| < 4|t|. The imaginary part
    // is the sum of b / |z + k|^2 for all k >= 0, so it is b / |t|^2 + qb, where 3/4 < q < 15/4.
    //
    // This replaces `cpsiTinyRe`, `cpsiTinyIm`, and `cpsiTinyRat?` from
    // `AzComplexBigExpFloat/DigammaNear.lean` and `AzComplexBigExpFloat/DigammaGaussianRat.lean`,
    // Azurite, which are only for n = 0.
    fn digamma_parts_near_pole(
        &self,
        precs: [u64; 2],
        p: u64,
    ) -> Option<[Option<BigExponentFloat>; 2]> {
        let kd = &self.reflection.as_ref()?.kd;
        // t = (u + bi) / d
        let u = &self.a - kd;
        let b = &self.b;
        let e_b = self.exponent(b)?;
        // |t| < 2^(r + 1/2)
        let r = if let Some(e_u) = self.exponent(&u) {
            max(e_u, e_b)
        } else {
            e_b
        };
        if r > -17i32 {
            return None;
        }
        let d = self.d();
        let sparse = SparseReal::new;
        let product = |x: &SparseReal, y: &BigExponentFloat| x.mul(&sparse(y), EXACT);
        // N = u^2 + b^2
        let norm = product(&sparse(&u), &u).add(&product(&sparse(b), b), EXACT);
        // n + 1
        let n = self
            .quotient(&[&d, &-kd], max(1, d.get_prec().unwrap() + p))
            .0;
        let bound = power_of_2_integer(r + const { Integer::const_from_unsigned(3) });
        // The real part is (-ud + N(psi(n + 1) + e)) / N.
        let minus_u_d = product(&sparse(&-&u), &d);
        let real = |c: BigExponentFloat| {
            minus_u_d
                .add(&product(&norm, &c), EXACT)
                .unrounded_quotient(&norm, precs[0], EXACT)
        };
        let re = common_value([
            real(
                digamma_helper(&n, p, Floor)
                    .0
                    .sub_prec_round_val_ref(&bound, p, Floor)
                    .0,
            ),
            real(
                digamma_helper(&n, p, Ceiling)
                    .0
                    .add_prec_round(bound, p, Ceiling)
                    .0,
            ),
        ]);
        // The imaginary part is (bd^2 + Nqb) / (Nd).
        let b_d_squared = product(&sparse(b), &(&d).square());
        let norm_b = product(&norm, b);
        let norm_d = product(&norm, &d);
        let imaginary = |q| {
            b_d_squared
                .add(&product(&norm_b, &BigExponentFloat::exact_from(q)), EXACT)
                .unrounded_quotient(&norm_d, precs[1], EXACT)
        };
        Some([re, common_value([0.75f64, 3.75f64].map(imaginary))])
    }

    // The imaginary part of psi(z), not yet rounded, if a is large and b is so much smaller that
    // the result is close to b / a, and that is a `BigExponentFloat`. `p` is the working precision.
    //
    // Let q = b / a. The imaginary part is arctan(q) + b / (2|z|^2) + Im(nu(z)). arctan(q) is
    // between q - q^3 / 3 and q - q^3 / 3 + q^5 / 5. b / (2|z|^2) is less than b / (2a^2) by at
    // most q^3 / (2a). And |Im(nu(z))| < b / (5a^3), by the bound for no terms.
    //
    // Azurite has no such special case.
    fn digamma_imaginary_part_near_quotient(&self, prec: u64, p: u64) -> Option<BigExponentFloat> {
        if self.reflection.is_some() {
            return None;
        }
        // 1 / a < 2^i
        let i = self.d().get_exponent().unwrap() - self.a.get_exponent()? + Integer::ONE;
        if i > -16i32 {
            return None;
        }
        // If q has more than `prec` + 1 bits, it isn't too close to a number with fewer.
        let (q, o) = self.b.div_prec_ref_ref(&self.a, prec + 1);
        let e_q = q.get_exponent()?.clone();
        if o != Equal || e_q > -16i32 {
            return None;
        }
        // The relative errors of these numbers are less than 2^(3 - p).
        let cube = q
            .square_prec_ref(p)
            .0
            .mul_prec_val_ref(&q, p)
            .0
            .div_prec(const { BigExponentFloat::const_from_unsigned(3) }, p)
            .0;
        let half = q.div_prec_ref_val(self.quotient(&[&self.a], p).0, p).0 >> 1u32;
        let p = Integer::from(p);
        let three = const { Integer::const_from_unsigned(3) };
        let e_cube = &e_q * &three;
        let mut sum = SparseReal::from_terms(
            vec![q, -cube, half],
            Some(&e_q * const { Integer::const_from_unsigned(5) }),
            EXACT,
        );
        sum.add_error(&e_cube + &i);
        sum.add_error(&e_q + (&i << 1u32));
        sum.add_error(e_cube - &p + &three);
        sum.add_error(e_q + i - p + three);
        sum.unrounded(prec)
    }

    // The parts of psi(z), not yet rounded, as in `GammaArgument::unrounded`.
    fn unrounded_digamma(&self, precs: [u64; 2]) -> [BigExponentFloat; 2] {
        let state = LnGammaState::new(false);
        unrounded_parts(
            [None, None],
            precs,
            |w| {
                self.digamma_parts_near_pole(precs, w).or_else(|| {
                    Some([None, self.digamma_imaginary_part_near_quotient(precs[1], w)])
                })
            },
            |w| self.digamma_enclosure(w, &state),
        )
    }
}

// If x and y are the results of `SparseReal::unrounded_quotient` for the ends of an interval, and
// they are equal, every number in the interval rounds in the same way as they do.
fn common_value([x, y]: [Option<BigExponentFloat>; 2]) -> Option<BigExponentFloat> {
    if x == y { x } else { None }
}

// The parts of psi(z), not yet rounded: rounding either part of the result to the corresponding
// precision, with any rounding mode, gives the same value and `Ordering` as rounding that part of
// the exact value. z is finite and not real.
//
// It isn't known whether a part of the digamma function of a number that isn't real can be 0 or
// another number with few bits. If there were such a part, this would not terminate.
pub(crate) fn unrounded_digamma(
    z: ComplexBigExponentFloat,
    precs: [u64; 2],
) -> [BigExponentFloat; 2] {
    unrounded_by_symmetry(z, |z| z.unrounded_digamma(precs))
}

// This is `unrounded_digamma` for `GaussianRational`s.
pub(crate) fn unrounded_digamma_rational(
    z: &GaussianRational,
    precs: [u64; 2],
) -> [BigExponentFloat; 2] {
    unrounded_by_symmetry_rational(z, |z| z.unrounded_digamma(precs))
}
