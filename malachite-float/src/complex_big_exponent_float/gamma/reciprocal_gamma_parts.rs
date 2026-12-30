// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::big_exponent_float::gamma::gamma::{LnGammaState, gamma_int_bound};
use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::arithmetic::sparse::{EXACT, SparseReal};
use crate::complex_big_exponent_float::gamma::gamma_parts::{
    GammaArgument, unrounded_by_symmetry, unrounded_by_symmetry_rational, unrounded_parts,
};
use crate::complex_big_exponent_float::rounding::nudged;
use core::cmp::max;
use malachite_base::num::arithmetic::traits::{AddMul, IsPowerOf2, NegAssign, Parity, Square};
use malachite_base::num::basic::traits::{One, OneHalf};
use malachite_base::num::conversion::traits::RoundingFrom;
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::num::number_theory::traits::Factorial;
use malachite_base::rounding_modes::RoundingMode::*;
use malachite_nz::integer::Integer;
use malachite_nz::natural::Natural;
use malachite_q::gaussian_rational::GaussianRational;

// The reciprocal gamma function is computed with the enclosures of `GammaArgument::enclosure`,
// except where a part is extremely close to a number with few bits.
impl GammaArgument {
    // The real part of 1 / Gamma(z), if z = n + bi, where n is 1, 2, or 3 and b is so small that
    // the result rounds in the same way as numbers slightly greater or less than 1 / (n - 1)!.
    //
    // Let f(t) = Gamma(n) / Gamma(n + t). The coefficient of t^2 in its power series is (psi(n)^2 -
    // psi'(n)) / 2, where psi is the digamma function: this is about -0.66, -0.23, and 0.23. So
    // Re(f(bi)) is greater than 1 if n is 1 or 2, and less if n = 3, as long as the terms from t^4
    // on are less than 0.22b^2. By Weierstrass's product, |1 / Gamma(1 + t)| < 2.1 if |t| = 1/2, so
    // |f(t)| < 2.1 / ((1 - 1/2)(1 - 1/4)) < 5.7, and Cauchy's estimate shows that those terms are
    // less than 5.7(2b)^4 / (1 - 4b^2) in absolute value. If b < 2^-5, that is less than 0.1b^2, so
    // |Re(f(bi)) - 1| < b^2.
    //
    // This replaces `crgamPosRe` from `AzComplexBigExpFloat/ReciprocalGammaNear.lean`, Azurite.
    fn reciprocal_real_part_near_reciprocal_factorial(
        &self,
        prec: u64,
    ) -> Option<BigExponentFloat> {
        let e = self.exponent(&self.b)?;
        if self.reflection.is_some() || e > -5i32 {
            return None;
        }
        let n = self.integer_real_part()?;
        let is_3 = n == 3u32;
        let v = if is_3 {
            BigExponentFloat::ONE_HALF
        } else if n < 3u32 {
            BigExponentFloat::ONE
        } else {
            return None;
        };
        nudged(v, is_3, &(e << 1u32), prec)
    }

    // The imaginary part of 1 / Gamma(z), if z = -n + bi, where n is a nonnegative integer and b is
    // so small that the result rounds in the same way as numbers slightly greater or less than
    // (-1)^n * n! * b.
    //
    // 1 / Gamma(-n + t) = (-1)^n * n! * t * f(t), where f(t) = (1 - t)(1 - t / 2)...(1 - t / n) /
    // Gamma(1 + t). If c_n is the negative of the coefficient of t^2 in the power series of f(t),
    // Re(f(bi)) = 1 + c_n * b^2 + r. With the harmonic numbers H_n and Euler's constant gamma, c_0
    // = pi^2 / 12 - gamma^2 / 2, about 0.656, and c_n - c_(n - 1) = (gamma - H_(n - 1)) / n. So c_1
    // is about 1.233, the c_n decrease from there on, c_5 is about 0.099, and c_6 is about -0.186.
    //
    // Let m = n + 2, which is at least 2 and at least H_n. If |t| = 1 / m, |(1 - t)...(1 - t / n)|
    // <= e^(H_n / m) <= e, and |1 / Gamma(1 + t)| < 2.1, so |f(t)| < 5.8. By Cauchy's estimate, |r|
    // < 5.8(mb)^4 / (1 - (mb)^2) and |Re(f(bi)) - 1| < 5.8(mb)^2 / (1 - (mb)^2). If m^2 * b < 1/16,
    // |r| < 0.03b^2, so the sign of c_n decides, and the second bound is less than 8(mb)^2.
    //
    // This replaces `crgamNegIm` from `AzComplexBigExpFloat/ReciprocalGammaNear.lean`, Azurite.
    fn reciprocal_imaginary_part_near_zero(&self, prec: u64) -> Option<BigExponentFloat> {
        self.reflection.as_ref()?;
        let d = self.d();
        if !d.is_power_of_2() {
            // The number n! * b is not a `BigExponentFloat`.
            return None;
        }
        let n = -self.integer_real_part()?;
        if n > gamma_int_bound(prec) {
            return None;
        }
        let n = u64::rounding_from(&n, Exact).0;
        let m_bits = Integer::from((n + 2).significant_bits());
        let e = self.exponent(&self.b)?;
        if &e + (&m_bits << 1u32) > -4i32 {
            return None;
        }
        let g = ((e + m_bits) << 1u32) + const { Integer::const_from_unsigned(3) };
        let mut v = BigExponentFloat::from(Natural::factorial(n)) * &self.b;
        let v_prec = v.get_prec().unwrap();
        v.div_prec_assign(d, v_prec);
        if n.odd() {
            v.neg_assign();
        }
        nudged(v, n > 5, &g, prec)
    }

    // The parts of 1 / Gamma(z), not yet rounded, if z is close to 0. A part isn't always found.
    // `p` is the working precision.
    //
    // 1 / Gamma(z) = z + gamma * z^2 + cz^3 + r, where c = gamma^2 / 2 - pi^2 / 12. Since |1 /
    // Gamma(1 + z)| < 2.1 if |z| = 1/2, Cauchy's estimate shows that the coefficient of z^(k + 1)
    // is less than 2.1 * 2^k in absolute value. The coefficients are real, and |Im(z^k)| <=
    // k|Im(z)| * |z|^(k - 1). Adding this up for k >= 3 gives |Re(r)| < 2^5 * |z|^4 and |Im(r)| <
    // 2^7 * |Im(z)| * |z|^3, if |z| < 2^-16.
    //
    // This replaces `crgamTiny` from `AzComplexBigExpFloat/ReciprocalGammaNear.lean`, Azurite.
    fn reciprocal_parts_near_zero(
        &self,
        precs: [u64; 2],
        p: u64,
    ) -> Option<[Option<BigExponentFloat>; 2]> {
        let (a, b) = (&self.a, &self.b);
        let e_b = self.exponent(b)?;
        // |z| < 2^(r + 1/2)
        let r = if let Some(e_a) = self.exponent(a) {
            max(e_a, e_b.clone())
        } else {
            e_b.clone()
        };
        if r > -17i32 {
            return None;
        }
        let d = self.d();
        // The parts of d^3 / Gamma(z) are computed.
        let e_d = d.get_exponent().unwrap() * const { Integer::const_from_unsigned(3) };
        let gamma = BigExponentFloat::eulers_constant_prec(p).0;
        let c = (gamma.square_prec_ref(p).0 >> 1u32)
            .sub_prec(
                BigExponentFloat::pi_prec(p)
                    .0
                    .square_prec(p)
                    .0
                    .div_prec(const { BigExponentFloat::const_from_unsigned(12) }, p)
                    .0,
                p,
            )
            .0;
        let three = const { BigExponentFloat::const_from_unsigned(3) };
        let sparse = SparseReal::new;
        let product = |x: &SparseReal, y: &BigExponentFloat| x.mul(&sparse(y), EXACT);
        // The product of x and an approximation of gamma or c, whose errors are less than 2^-p and
        // 2^(2 - p). The error must be relative to x, because Re(z^2) may be 0.
        let term = |x: &SparseReal, y: &BigExponentFloat| {
            let mut out = product(x, y);
            if let Some(e) = x.leading_exponent() {
                out.add_error(e - Integer::from(p) + const { Integer::const_from_unsigned(3) });
            }
            out
        };
        let a_squared = product(&sparse(a), a);
        let b_squared = product(&sparse(b), b);
        let d_squared = (&d).square();
        let mut real = product(&sparse(a), &d_squared)
            .add(
                &term(&product(&a_squared.sub(&b_squared, EXACT), &d), &gamma),
                EXACT,
            )
            .add(
                &term(
                    &product(&a_squared.sub(&product(&b_squared, &three), EXACT), a),
                    &c,
                ),
                EXACT,
            );
        real.add_error((&r << 2u32) + &e_d + const { Integer::const_from_unsigned(7) });
        let mut imaginary = product(&sparse(b), &d_squared)
            .add(
                &term(&product(&product(&sparse(a), b), &(&d << 1u32)), &gamma),
                EXACT,
            )
            .add(
                &term(
                    &product(&product(&a_squared, &three).sub(&b_squared, EXACT), b),
                    &c,
                ),
                EXACT,
            );
        imaginary.add_error(
            (e_b + e_d).add_mul(r, const { Integer::const_from_unsigned(3) })
                + const { Integer::const_from_unsigned(9) },
        );
        let denominator = product(&sparse(&d_squared), &d);
        let part = |x: &SparseReal, prec| x.unrounded_quotient(&denominator, prec, EXACT);
        Some([part(&real, precs[0]), part(&imaginary, precs[1])])
    }

    // The parts of 1 / Gamma(z), not yet rounded, as in `GammaArgument::unrounded`.
    fn unrounded_reciprocal(&self, precs: [u64; 2], for_float: bool) -> [BigExponentFloat; 2] {
        let state = LnGammaState::new(false);
        unrounded_parts(
            [
                self.reciprocal_real_part_near_reciprocal_factorial(precs[0]),
                self.reciprocal_imaginary_part_near_zero(precs[1]),
            ],
            precs,
            |w| self.reciprocal_parts_near_zero(precs, w),
            |w| self.enclosure(w, true, for_float, &state),
        )
    }
}

// The parts of 1 / Gamma(z), not yet rounded: rounding either part of the result to the
// corresponding precision, with any rounding mode, gives the same value and `Ordering` as rounding
// that part of the exact value. If `for_float` is true, this only holds for `Float`s, whose
// exponents are bounded. z is finite and not real.
//
// It isn't known whether a part of the reciprocal gamma function of a number that isn't real can be
// 0 or another number with few bits. If there were such a part, this would not terminate.
pub(crate) fn unrounded_reciprocal_gamma(
    z: ComplexBigExponentFloat,
    precs: [u64; 2],
    for_float: bool,
) -> [BigExponentFloat; 2] {
    unrounded_by_symmetry(z, |z| z.unrounded_reciprocal(precs, for_float))
}

// This is `unrounded_reciprocal_gamma` for `GaussianRational`s.
pub(crate) fn unrounded_reciprocal_gamma_rational(
    z: &GaussianRational,
    precs: [u64; 2],
    for_float: bool,
) -> [BigExponentFloat; 2] {
    unrounded_by_symmetry_rational(z, |z| z.unrounded_reciprocal(precs, for_float))
}
