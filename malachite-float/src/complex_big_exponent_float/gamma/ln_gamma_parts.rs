// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::big_exponent_float::bracket::{
    Bracket, ZIV_GUARD_BITS, atan_encl, encl_add, encl_div, encl_exact, encl_mul, encl_mul_signed,
    encl_neg, encl_sub, pi_encl,
};
use crate::big_exponent_float::gamma::gamma::{LnGammaState, ln_gamma_shift_threshold, ln_of_encl};
use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::arithmetic::sparse::{EXACT, SparseReal};
use crate::complex_big_exponent_float::bracket::{
    ComplexBracket, complex_encl_abs_squared, complex_encl_mul, unrounded_from_bracket,
};
use crate::complex_big_exponent_float::gamma::gamma_parts::{
    GammaArgument, stirling_encl, unrounded_by_symmetry, unrounded_by_symmetry_rational,
    unrounded_parts,
};
use alloc::vec;
use core::cmp::Ordering::*;
use malachite_base::fail_on_untested_path;
use malachite_base::num::arithmetic::traits::NegAssign;
use malachite_base::num::basic::traits::{OneHalf, Two, Zero};
use malachite_base::num::exponential::traits::CeilingLogBase2;
use malachite_base::rounding_modes::RoundingMode::*;
use malachite_nz::integer::Integer;
use malachite_q::gaussian_rational::GaussianRational;

// The logarithm of the gamma function of z = a + bi with b > 0 is computed with the quantities from
// `gamma_parts.rs`. The branch is the one that is real if z is a positive real number and analytic
// except where z is a nonpositive real number.
//
// - If a >= 1/2, ln Gamma(z) = S + ln(2 pi) / 2 - (ln z + ln(z + 1) + ... + ln(z + n - 1)).
// - If a < 1/2, let k be an integer nearest to a, and r = a - k. Then ln Gamma(z) = ln pi + pi k i
//   - ln(sin(pi(r + bi))) - conj(ln Gamma(1 - conj(z))), with the principal logarithm of the sine.

// An enclosure of the arctangent of y / x, where x is positive
pub(crate) fn arctan_quotient_encl(prec: u64, x: &Bracket, y: &Bracket) -> Bracket {
    if y.0 > 0u32 {
        atan_encl(prec, &encl_div(prec, y, x))
    } else if y.1 < 0u32 {
        encl_neg(&atan_encl(prec, &encl_div(prec, &encl_neg(y), x)))
    } else {
        // This includes y = 0.
        let end = |y: &BigExponentFloat, rm| {
            y.div_prec_round_ref_ref(&x.0, prec, rm)
                .0
                .atan_prec_round(prec, rm)
                .0
        };
        (end(&y.0, Floor), end(&y.1, Ceiling))
    }
}

// A complex number q and an integer m such that i^m * q = (z + i)(z + i + 1)...(z + j - 1), where i
// < j, and such that the sum of the arguments of the factors, which are between 0 and pi / 2, is m
// * pi / 2 + arctan(Im(q) / Re(q)). The result is `None` if the enclosures are too wide.
//
// By induction, the absolute value of that arctangent is at most arctan(2). So for a product of two
// such numbers, the sum of the two angles is between -2 * arctan(2) and 2 * arctan(2). This is
// changed by at most one quarter turn, so that the absolute value of the angle is less than 2 *
// arctan(2) + pi / 2 < 2 * pi - arctan(2). So if the point that has been reached has an argument
// whose absolute value is at most arctan(2), then the angle is that argument, and not another one
// that differs by a multiple of 2 * pi.
//
// This replaces `clgamRising` from `AzComplexBigExpFloat/LnGammaBracket.lean`, Azurite.
pub(crate) fn rising_product_with_turns(
    prec: u64,
    z: &ComplexBracket,
    i: u64,
    j: u64,
) -> Option<(ComplexBracket, i64)> {
    let ([re, im], mut turns) = if j - i == 1 {
        let re = encl_add(prec, &z[0], &encl_exact(BigExponentFloat::from(i)));
        ([re, z[1].clone()], 0)
    } else {
        let mid = i.midpoint(j);
        let (p, m) = rising_product_with_turns(prec, z, i, mid)?;
        let (q, n) = rising_product_with_turns(prec, z, mid, j)?;
        (complex_encl_mul(prec, &p, &q), m + n)
    };
    let minus_im = encl_neg(&im);
    let q = if im.0 > re.0 {
        turns += 1;
        [im, encl_neg(&re)]
    } else if minus_im.0 > re.0 {
        turns -= 1;
        [minus_im, re]
    } else {
        [re, im]
    };
    let twice = &q[0].0 << 1u32;
    if q[0].0 <= 0u32 || q[1].1 > twice || q[1].0 < -twice {
        // The relative widths of the enclosures are small.
        fail_on_untested_path("rising_product_with_turns, argument not determined");
        return None;
    }
    Some((q, turns))
}

impl GammaArgument {
    // Enclosures of the parts of ln Gamma(z), where z is this number, at the Ziv level `w`, or
    // `None` if there are none at this level. The errors are small relative to the terms that are
    // added, all of which are small multiples of the imaginary part of z if that is small, 0 < Re z
    // and only the imaginary part of the result is considered.
    //
    // This is equivalent to `clgamBoxE`, `clgamBox`, and `clgamBoxRat` from
    // `AzComplexBigExpFloat/LnGammaBracket.lean` and
    // `AzComplexBigExpFloat/LnGammaGaussianRat.lean`, Azurite.
    fn ln_enclosure(&self, w: u64, state: &LnGammaState) -> Option<ComplexBracket> {
        let threshold = ln_gamma_shift_threshold(w, w);
        let prec = w + (threshold.ceiling_log_base_2() << 2) + (u64::from(w.ilog2()) << 1) + 16;
        let halved = |(lo, hi): Bracket| (lo >> 1u32, hi >> 1u32);
        let x = self.stirling_argument(prec);
        let ([re, mut im], shift) = stirling_encl(prec, w, threshold, &x, state)?;
        let pi = pi_encl(prec);
        let mut re = encl_add(
            prec,
            &re,
            &halved(ln_of_encl(&(&pi.0 << 1u32, &pi.1 << 1u32), prec)),
        );
        if shift != 0 {
            let (q, turns) = rising_product_with_turns(prec, &x, 0, shift)?;
            let ln = halved(ln_of_encl(&complex_encl_abs_squared(prec, &q), prec));
            re = encl_sub(prec, &re, &ln);
            im = encl_sub(prec, &im, &arctan_quotient_encl(prec, &q[0], &q[1]));
            if turns != 0 {
                let turns = encl_exact(BigExponentFloat::from(turns) >> 1u32);
                im = encl_sub(prec, &im, &encl_mul_signed(prec, &turns, &pi));
            }
        }
        let Some(reflection) = &self.reflection else {
            return Some([re, im]);
        };
        let pi_b = encl_mul(prec, &x[1], &pi);
        let (s, is_negative) = self.scaled_sin_pi_abs(prec, &pi_b)?;
        let ln = halved(ln_of_encl(&complex_encl_abs_squared(prec, &s), prec));
        re = encl_sub(
            prec,
            &encl_sub(prec, &ln_of_encl(&pi, prec), &encl_add(prec, &ln, &pi_b)),
            &re,
        );
        // The argument of the sine is t or pi - t, where t, the argument of s, is between 0 and pi
        // / 2.
        let t = if s[1].0 <= s[0].0 {
            arctan_quotient_encl(prec, &s[0], &s[1])
        } else {
            encl_sub(
                prec,
                &halved(pi.clone()),
                &arctan_quotient_encl(prec, &s[1], &s[0]),
            )
        };
        let (multiple, t) = if is_negative {
            (self.quotient(&[&reflection.kd, &-self.d()], prec), t)
        } else {
            (self.quotient(&[&reflection.kd], prec), encl_neg(&t))
        };
        im = encl_add(prec, &im, &t);
        if multiple.0 != 0u32 {
            im = encl_add(prec, &im, &encl_mul_signed(prec, &multiple, &pi));
        }
        Some([re, im])
    }

    // The real part of ln Gamma(z), not yet rounded, if z = n + bi, where n is 1 or 2 and b < 2^(-p
    // / 2 - 4). `p` is the working precision.
    //
    // If b < 1, Re(ln Gamma(1 + bi)) = -zeta(2) * b^2 / 2 + zeta(4) * b^4 / 4 - ..., and Re(ln
    // Gamma(2 + bi)) = -(zeta(2) - 1) * b^2 / 2 + (zeta(4) - 1) * b^4 / 4 - ... . The absolute
    // values of the terms decrease, so the sum is between the first term and the sum of the first
    // two, and zeta(4) / 4 < 1/2.
    //
    // This is equivalent to `clgamNear?` from `AzComplexBigExpFloat/LnGammaNear.lean`, Azurite,
    // except that it is also used for rational numbers.
    fn ln_real_part_near_zero(&self, prec: u64, p: u64) -> Option<BigExponentFloat> {
        if self.exponent(&self.b)? > -Integer::from((p >> 1) + 4) || self.reflection.is_some() {
            return None;
        }
        let n = self.integer_real_part()?;
        if n > 2u32 {
            return None;
        }
        let pi = pi_encl(p);
        let mut c = encl_div(
            p,
            &encl_mul(p, &pi, &pi),
            &encl_exact(const { BigExponentFloat::const_from_unsigned(12) }),
        );
        if n == 2u32 {
            c = encl_sub(p, &c, &encl_exact(BigExponentFloat::ONE_HALF));
        }
        let b = self.quotient(&[&self.b], p);
        let b_squared = encl_mul(p, &b, &b);
        let (lo, mut hi) = encl_neg(&encl_mul(p, &c, &b_squared));
        let b_fourth = b_squared.1.square_prec_round(p, Ceiling).0;
        hi.add_prec_round_assign(b_fourth >> 1u32, p, Ceiling);
        unrounded_from_bracket(&(lo, hi), prec)
    }

    // The imaginary part of ln Gamma(z), not yet rounded, if z is close to 0 and b is so much
    // smaller than a, which is positive, that the result is close to -b / a, and that is a
    // `BigExponentFloat`. `p` is the working precision.
    //
    // Let q = b / a. ln Gamma(z) = -ln z - gamma * z + zeta(2) * z^2 / 2 - zeta(3) * z^3 / 3 + ...,
    // so the imaginary part is -arctan(q) - gamma * b + r. Since |Im(z^k)| <= kb|z|^(k - 1), |r| <
    // 2b|z| < 4ab if z is small. And arctan(q) is less than q - q^3 / 3 + q^5 / 5, and greater than
    // q - q^3 / 3.
    //
    // Azurite has no such special case. It runs out of fuel instead.
    fn ln_imaginary_part_near_quotient(&self, prec: u64, p: u64) -> Option<BigExponentFloat> {
        let e_a = self.exponent(&self.a)?;
        if self.a < 0u32 || e_a > -16i32 {
            return None;
        }
        // If q has more than `prec` + 1 bits, it isn't too close to a number with fewer.
        let (q, o) = self.b.div_prec_ref_ref(&self.a, prec + 1);
        let e_q = q.get_exponent()?.clone();
        if o != Equal || e_q > -16i32 {
            return None;
        }
        let e_b = self.exponent(&self.b)?;
        let p_integer = Integer::from(p);
        // The relative errors of these numbers are less than 2^(3 - p).
        let cube = q
            .square_prec_ref(p)
            .0
            .mul_prec_val_ref(&q, p)
            .0
            .div_prec(const { BigExponentFloat::const_from_unsigned(3) }, p)
            .0;
        let gamma_b = BigExponentFloat::eulers_constant_prec(p)
            .0
            .mul_prec(self.quotient(&[&self.b], p).0, p)
            .0;
        let mut sum = SparseReal::from_terms(
            vec![-q, cube, -gamma_b],
            Some(&e_q * const { Integer::const_from_unsigned(5) }),
            EXACT,
        );
        sum.add_error(e_a + &e_b + Integer::TWO);
        sum.add_error(
            e_q * const { Integer::const_from_unsigned(3) } - &p_integer
                + const { Integer::const_from_unsigned(3) },
        );
        sum.add_error(e_b - p_integer + const { Integer::const_from_unsigned(3) });
        sum.unrounded(prec)
    }

    // The parts of ln Gamma(z), not yet rounded, as in `GammaArgument::unrounded`.
    fn unrounded_ln(&self, precs: [u64; 2]) -> [BigExponentFloat; 2] {
        let state = LnGammaState::new(false);
        unrounded_parts(
            [None, None],
            precs,
            |w| {
                Some([
                    self.ln_real_part_near_zero(precs[0], w),
                    self.ln_imaginary_part_near_quotient(precs[1], w),
                ])
            },
            |w| self.ln_enclosure(w, &state),
        )
    }

    // The real part of ln Gamma(z), not yet rounded, as in `GammaArgument::unrounded`
    fn unrounded_ln_abs(&self, prec: u64) -> BigExponentFloat {
        let state = LnGammaState::new(false);
        // The imaginary part isn't needed.
        let [y, _] = unrounded_parts(
            [None, Some(BigExponentFloat::ZERO)],
            [prec, prec],
            |w| Some([self.ln_real_part_near_zero(prec, w), None]),
            |w| self.ln_enclosure(w, &state),
        );
        y
    }
}

// The parts of ln Gamma(z), not yet rounded: rounding either part of the result to the
// corresponding precision, with any rounding mode, gives the same value and `Ordering` as rounding
// that part of the exact value. z is finite and not real.
//
// It isn't known whether a part of the logarithm of the gamma function of a number that isn't real
// can be 0 or another number with few bits. If there were such a part, this would not terminate.
pub(crate) fn unrounded_ln_gamma(
    z: ComplexBigExponentFloat,
    precs: [u64; 2],
) -> [BigExponentFloat; 2] {
    unrounded_by_symmetry(z, |z| z.unrounded_ln(precs))
}

// This is `unrounded_ln_gamma` for `GaussianRational`s.
pub(crate) fn unrounded_ln_gamma_rational(
    z: &GaussianRational,
    precs: [u64; 2],
) -> [BigExponentFloat; 2] {
    unrounded_by_symmetry_rational(z, |z| z.unrounded_ln(precs))
}

// This is `unrounded_ln_gamma` for the real part only.
pub(crate) fn unrounded_ln_abs_gamma(z: ComplexBigExponentFloat, prec: u64) -> BigExponentFloat {
    let b = if z.imaginary < 0u32 {
        -z.imaginary
    } else {
        z.imaginary
    };
    GammaArgument::new(z.real, b).unrounded_ln_abs(prec)
}

// This is `unrounded_ln_abs_gamma` for `GaussianRational`s.
pub(crate) fn unrounded_ln_abs_gamma_rational(z: &GaussianRational, prec: u64) -> BigExponentFloat {
    let mut argument = GammaArgument::new_rational(z);
    if argument.b < 0u32 {
        argument.b.neg_assign();
    }
    argument.unrounded_ln_abs(prec)
}

// A number that rounds to `prec` bits, with any rounding mode, in the same way as k * pi, where k
// is nonzero. This always terminates, since k * pi is irrational.
//
// This is equivalent to `piIntPrecRound` from `AzComplexBigExpFloat/LnGammaAxis.lean`, Azurite.
pub(crate) fn unrounded_multiple_of_pi(k: &Integer, prec: u64) -> BigExponentFloat {
    let k = encl_exact(BigExponentFloat::from(k));
    let mut w = prec + ZIV_GUARD_BITS;
    loop {
        if let Some(x) = unrounded_from_bracket(&encl_mul_signed(w, &k, &pi_encl(w)), prec) {
            return x;
        }
        w <<= 1;
    }
}
