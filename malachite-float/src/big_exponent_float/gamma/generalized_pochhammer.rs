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
    Bracket, encl_add, encl_div, encl_mul, encl_neg, rounding_possible, strict_bracket,
};
use crate::big_exponent_float::exponential::exp::power_of_2_integer;
use crate::big_exponent_float::gamma::beta::BetaArguments;
use crate::big_exponent_float::gamma::digamma::digamma_helper;
use crate::big_exponent_float::gamma::gamma::{LnGammaState, gamma_exp_encl, gamma_ln_bits};
use crate::big_exponent_float::gamma::pochhammer::{
    pochhammer_prec_round_helper, pochhammer_rational_prec_round_helper, quotient_exponent,
    rising_encl, stirling_quotient_encl,
};
use crate::complex_big_exponent_float::arithmetic::sparse::{
    EXACT, SparseReal, common_value, lowest_bit,
};
use crate::complex_big_exponent_float::rounding::nudged;
use core::cmp::Ordering::{self, *};
use core::cmp::max;
use malachite_base::num::arithmetic::traits::{Abs, Parity, Pow, PowerOf2};
use malachite_base::num::basic::traits::{NaN, One, Two, Zero};
use malachite_base::num::conversion::traits::{ExactFrom, IsInteger, RoundingFrom, SaturatingFrom};
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::integer::Integer;
use malachite_nz::natural::Natural;
use malachite_q::Rational;

// The generalized Pochhammer symbol is (x)_y = Gamma(x + y) / Gamma(x). If y is an integer, it is a
// product of |y| factors or its reciprocal, which also gives the value where both gamma functions
// have poles. The special values are those of Azurite's `AzBigExpFloat/GenPochhammer.lean`. If y is
// a nonnegative integer, it is Pochhammer's symbol; otherwise it is computed by Ziv's loop. These
// things are different from Azurite:
//
// - Both arguments are written with a common denominator, as for the beta function.
// - For large arguments, the logarithms of the gamma functions are combined, so that the working
//   precision depends on the size of ln|(x)_y|, and not on that of ln|Gamma(x)|.
// - If y is tiny, or if x is huge, (x)_y may be extremely close to a number with few bits. In these
//   cases it is rounded by means of its leading term and a bound for the rest.
//
// If y is an integer, Ziv's loop always ends. Let n = -y > 0, and let x = N / D in lowest terms.
// Then (x)_y is D^n divided by the product of the N - jD for 0 < j <= n. These numbers are coprime
// to D, so if the value is a dyadic rational, each of them is a power of 2, up to its sign. Powers
// of 2 in an arithmetic progression whose difference is coprime to them are few: n <= 3, and if n >
// 1, N and D have at most about as many bits as the value. `rational_value` covers these cases.
//
// If y is not an integer, it isn't known whether the value can have few bits, just as in Azurite.

// If n is at most this, (x)_-n is computed as a quotient, if x doesn't have too many bits.
const MAX_RATIONAL_N: u64 = 64;

// If |y| is at least 2 to the power of this, (x)_y is out of the range of `Float`.
const FLOAT_Y_EXPONENT: u32 = 40;

// The arguments x = a / d and y = b / d
pub(crate) struct GeneralizedPochhammerArguments(BetaArguments);

impl GeneralizedPochhammerArguments {
    pub(crate) fn from_floats(x: BigExponentFloat, y: BigExponentFloat) -> Self {
        Self(BetaArguments::from_floats(x, y))
    }

    pub(crate) fn from_rationals(x: &Rational, y: &Rational) -> Self {
        Self(BetaArguments::from_rationals(x, y))
    }

    // Whether y, which is an integer, is odd
    fn y_is_odd(&self) -> bool {
        let y = &self.0.b;
        if self.0.d.is_some() {
            self.0.nearest_integer(y).0.odd()
        } else {
            lowest_bit(y) == 0u32
        }
    }

    // Whether (x)_y is negative. It is not 0, and it is defined.
    //
    // If z is negative and not an integer, Gamma(z) is negative if and only if the floor of z is
    // odd.
    fn is_negative(&self) -> bool {
        let BetaArguments {
            a: x,
            b: y,
            a_is_integer,
            b_is_integer,
            ..
        } = &self.0;
        let s_is_negative = *x < -y;
        if *x > 0u32 && !s_is_negative {
            return false;
        }
        if *a_is_integer && *b_is_integer {
            // All the factors are negative.
            return self.y_is_odd();
        }
        let (k_x, r_x) = self.0.nearest_integer(x);
        let x_floor_is_odd = k_x.odd() != (r_x < 0u32);
        let gamma_x_is_negative = *x < 0u32 && x_floor_is_odd;
        let gamma_s_is_negative = s_is_negative
            && if *b_is_integer {
                x_floor_is_odd != self.y_is_odd()
            } else {
                let (k_y, r_y) = self.0.nearest_integer(y);
                let (shift, correction) = self.0.sum_correction(&r_x, &r_y);
                // The sign is correct because the sum is not 0.
                let r = sum_helper([&r_x, &r_y, &correction].into_iter(), 1, Nearest).0;
                (k_x + k_y + shift).odd() != (r < 0u32)
            };
        gamma_x_is_negative != gamma_s_is_negative
    }

    // (x)_-n = 1 / ((x - 1)(x - 2)...(x - n)), if y = -n is a small negative integer, and x doesn't
    // have too many bits.
    //
    // This is equivalent to `recipPochExact?` and `recipPochIntQuot` from
    // `AzBigExpFloat/GenPochhammer.lean`, Azurite, with a different bound.
    fn rational_value(&self, prec: u64, rm: RoundingMode) -> Option<(BigExponentFloat, Ordering)> {
        let x = &self.0.a;
        let n = self
            .0
            .small_integer(&-&self.0.b, self.0.b_is_integer, MAX_RATIONAL_N)?;
        if self.0.d.is_none() && n <= 2 {
            // The exponent of x may be very large or very small.
            let sparse = SparseReal::new;
            let x = sparse(x);
            let one = sparse(&BigExponentFloat::ONE);
            let mut numerator = one.clone();
            let mut denominator = x.sub(&one, EXACT);
            if n == 2 {
                let factor = x.sub(&sparse(&BigExponentFloat::TWO), EXACT);
                denominator = denominator.mul(&factor, EXACT);
            }
            if denominator.sign() == Some(Less) {
                numerator = numerator.neg();
                denominator = denominator.neg();
            }
            return numerator
                .unrounded_quotient(&denominator, prec, EXACT)
                .map(|y| y.round_to_prec_round(prec, rm));
        }
        let d = self.0.d();
        if n > 2 && *x != 0u32 {
            let bits = max(self.0.exponent(x), Integer::ONE) - lowest_bit(x).min(Integer::ZERO)
                + Integer::from(d.get_prec().unwrap());
            if bits > (prec << 1) + 1024 {
                return None;
            }
        }
        let mut factor = x - &d;
        let mut denominator = factor.clone();
        for _ in 1..n {
            factor -= &d;
            denominator *= &factor;
        }
        Some(d.pow(n).div_prec_round(denominator, prec, rm))
    }

    // (x)_y, not yet rounded, if x and y are both so small that the first of these factors
    // determines how the result is rounded:
    //
    // (x)_y = x / (x + y) * (1 - qy), where 1/8 < q < 1 if |x| and |y| are at most 1/16.
    //
    // For Gamma(1 + x + y) / Gamma(1 + x) = e^(ry), where r = psi(1 + t) for a t between x and x +
    // y, so that r is between -1 + 1/8 and -1/4.
    fn unrounded_if_both_tiny(&self, prec: u64) -> Option<BigExponentFloat> {
        let (x, y) = (&self.0.a, &self.0.b);
        if *x == 0u32 || self.0.exponent(x) > -4i32 || self.0.exponent(y) > -Integer::from(prec + 8)
        {
            return None;
        }
        // With numerators, this is x(d - qy) / ((x + y)d).
        let sparse = SparseReal::new;
        let d = sparse(&self.0.d());
        let mut x_sparse = sparse(x);
        let y = sparse(y);
        let mut denominator = x_sparse.add(&y, EXACT).mul(&d, EXACT);
        if denominator.sign() == Some(Less) {
            denominator = denominator.neg();
            x_sparse = x_sparse.neg();
        }
        common_value(
            [BigExponentFloat::power_of_2(-3i64), BigExponentFloat::ONE].map(|q| {
                x_sparse
                    .mul(&d.sub(&y.mul(&sparse(&q), EXACT), EXACT), EXACT)
                    .unrounded_quotient(&denominator, prec, EXACT)
            }),
        )
    }

    // (x)_y, not yet rounded, if y is so small that the first of these terms determines how the
    // result is rounded:
    //
    // (x)_y = 1 + c, where c is about y * psi(x).
    //
    // (x)_y = e^(ys), where s = psi(t) for a t between x and x + y, if there is no pole of psi
    // between them. psi is increasing, which gives an enclosure of s. And if |ys| <= 1, ys <=
    // e^(ys) - 1 <= ys + (ys)^2.
    fn unrounded_if_y_is_tiny(&self, prec: u64) -> Option<BigExponentFloat> {
        let (x, y) = (&self.0.a, &self.0.b);
        let e = self.0.exponent(y);
        if e > -Integer::from(prec + 16) {
            return None;
        }
        let mut w = prec + 32;
        let s = loop {
            // Enclose the numbers between x and x + y. If they are not positive, no integer may be
            // between them. x / d has at most this many bits before the point, and is at least 1 /
            // d away from an integer (or its lowest bit is).
            let x_prec = w + if *x > 0u32 {
                64
            } else {
                u64::saturating_from(&self.0.exponent(x))
                    + x.get_prec().unwrap()
                    + self.0.d.as_ref().map_or(0, |d| d.get_prec().unwrap() << 1)
            };
            let [x_0, x_1] = [self.0.quotient(&[x], x_prec), self.0.quotient(&[x, y], x_prec)];
            let (lo, hi) = if *y > 0u32 {
                (x_0.0, x_1.1)
            } else {
                (x_1.0, x_0.1)
            };
            if lo <= 0u32
                && (lo.is_integer()
                    || hi.is_integer()
                    || Integer::rounding_from(&lo, Floor).0 != Integer::rounding_from(&hi, Floor).0)
            {
                return None;
            }
            let s = (
                digamma_helper(&lo, w, Floor).0,
                digamma_helper(&hi, w, Ceiling).0,
            );
            // If x is close to a zero of psi, the sign of s is needed.
            if s.0 > 0u32 || s.1 < 0u32 {
                break s;
            }
            w <<= 1;
            if e > -Integer::from(w) {
                return None;
            }
        };
        let exponent = |x: &BigExponentFloat| x.get_exponent().cloned().unwrap_or(Integer::ZERO);
        let e_s = max(exponent(&s.0), exponent(&s.1));
        if &e + &e_s > 0u32 {
            return None;
        }
        // (ys)^2 / |y| < 2^(e + 2e_s)
        let error = power_of_2_integer(e + (e_s << 1u32));
        let c = if *y > 0u32 {
            (s.0, s.1.add_prec_round(error, w, Ceiling).0)
        } else {
            (s.0.sub_prec_round(error, w, Floor).0, s.1)
        };
        // With numerators, this is (d + yc) / d.
        let sparse = SparseReal::new;
        let d = sparse(&self.0.d());
        let y = sparse(y);
        common_value([c.0, c.1].map(|c| {
            d.add(&y.mul(&sparse(&c), EXACT), EXACT)
                .unrounded_quotient(&d, prec, EXACT)
        }))
    }

    // (x)_y, not yet rounded, if x is so large that the first of these factors determines how the
    // result is rounded:
    //
    // (x)_y = x^y * P, or (-1)^y * |x|^y * P if x is negative and y is an integer.
    //
    // Let x be positive. The logarithm of the gamma function is convex, and strictly so. If y is
    // negative, x is between x + y and x + 1, and if y > 1, x + 1 is between x and x + y; in both
    // cases it follows that P > 1. If 0 < y < 1, x + y is between x and x + 1, and P < 1. ln((x)_y)
    // is the integral of psi from x to x + y, and ln t - 1 / t < psi(t) < ln t. So if |y| <= x / 2,
    // |ln P| <= (y^2 + 2|y|) / x.
    //
    // If x is negative and y = -n, 1 / P is the product of the 1 + j / |x| for 0 < j <= n, so that
    // P < 1 and 1 - P <= n(n + 1) / (2|x|).
    //
    // In both cases, if |y| < 2^e, where e >= 0, and |x| >= 2^(f - 1), |P - 1| < 2^(2e + 4 - f).
    //
    // A `Rational` can only be this large if it has many bits, so this is only for
    // `BigExponentFloat`s.
    fn unrounded_if_x_is_huge(&self, prec: u64) -> Option<BigExponentFloat> {
        let (x, y) = (&self.0.a, &self.0.b);
        if self.0.d.is_some() || *x == 0u32 || *x < 0u32 && !self.0.b_is_integer {
            return None;
        }
        let e = max(self.0.exponent(y), Integer::ZERO);
        let g = (e << 1u32) + const { Integer::const_from_unsigned(4) } - self.0.exponent(x);
        if g > -Integer::from(prec) {
            return None;
        }
        // If x^y has many more bits than `prec`, the result is only close to a number with few bits
        // by accident.
        let (power, o) = x.abs().pow_prec_ref_ref(y, prec + 64);
        if o != Equal {
            return None;
        }
        let x_is_negative = *x < 0u32;
        nudged(
            if x_is_negative && self.y_is_odd() {
                -power
            } else {
                power
            },
            x_is_negative || *y > 0u32 && *y < 1u32,
            &g,
            prec,
        )
    }

    // An enclosure of |(x)_y| at the Ziv level `w`, or `None` if the enclosures are too wide. Let s
    // = x + y. By Gamma(z)Gamma(1 - z) = pi / sin(pi * z),
    //
    // - If x, s > 0, (x)_y = Gamma(s) / Gamma(x).
    // - If x, s < 0, (x)_y = sin(pi * x) / sin(pi * s) * Gamma(1 - x) / Gamma(1 - s). If y is an
    //   integer, the quotient of the sines is 1 or -1, also where they are 0.
    // - If x > 0 and s < 0, (x)_y = pi / (sin(pi * s) * Gamma(x) * Gamma(1 - s)).
    // - If x < 0 and s > 0, (x)_y = sin(pi * x) / pi * Gamma(s) * Gamma(1 - x).
    //
    // In the first two cases, `rising_encl` gives the quotient of the gamma functions. In the other
    // cases there is no cancellation.
    fn abs_encl(&self, w: u64, state: &LnGammaState) -> Option<Bracket> {
        let (x, y) = (&self.0.a, &self.0.b);
        let d = self.0.d.as_ref();
        let one = self.0.d();
        let (minus_x, minus_y) = (-x, -y);
        let prec = w + 16;
        let x_is_positive = *x > 0u32;
        if x_is_positive == (*x > minus_y) {
            let one_minus_x = [&one, &minus_x];
            let one_minus_s = [&one, &minus_x, &minus_y];
            let (from, to): (&[&BigExponentFloat], &[&BigExponentFloat]) = if x_is_positive {
                (&[x], &[x, y])
            } else {
                (&one_minus_s, &one_minus_x)
            };
            let is_reciprocal = *y < 0u32;
            let (t, q) = if is_reciprocal {
                rising_encl(d, to, from, &[&minus_y], w, state)
            } else {
                rising_encl(d, from, to, &[y], w, state)
            }?;
            let mut z = gamma_exp_encl(is_reciprocal, t, w)?;
            if let Some(q) = q {
                z = if is_reciprocal {
                    encl_div(prec, &z, &q)
                } else {
                    encl_mul(prec, &z, &q)
                };
            }
            if !x_is_positive && !self.0.b_is_integer {
                let (sin_x, sin_s) = self.abs_sines(prec)?;
                z = encl_div(prec, &encl_mul(prec, &z, &sin_x), &sin_s);
            }
            return Some(z);
        }
        // The product of the gamma functions of p and q is 2 pi * e^t / r.
        let (p, q): (&[&BigExponentFloat], &[&BigExponentFloat]) = if x_is_positive {
            (&[x], &[&one, &minus_x, &minus_y])
        } else {
            (&[x, y], &[&one, &minus_x])
        };
        let [e_p, e_q] = [p, q].map(|x| quotient_exponent(d, x));
        let bits = max(gamma_ln_bits(&e_p), gamma_ln_bits(&e_q));
        let w_ln = w + bits + 4;
        let (t_p, r_p) = stirling_quotient_encl(d, p, &e_p, w_ln, w, state)?;
        let (t_q, r_q) = stirling_quotient_encl(d, q, &e_q, w_ln, w, state)?;
        let t = encl_add(w_ln + bits, &t_p, &t_q);
        let r = match (r_p, r_q) {
            (Some(r_p), Some(r_q)) => Some(encl_mul(prec, &r_p, &r_q)),
            (r_p, r_q) => r_p.or(r_q),
        };
        let z = gamma_exp_encl(x_is_positive, t, w)?;
        Some(if x_is_positive {
            let z = r.map_or_else(|| z.clone(), |r| encl_mul(prec, &z, &r));
            let sin_s = if self.0.b_is_integer {
                self.0.abs_sin_pi(&[&self.0.nearest_integer(x).1], prec)?
            } else {
                self.abs_sines(prec)?.1
            };
            encl_div(prec, &z, &(sin_s.0 << 1u32, sin_s.1 << 1u32))
        } else {
            let z = r.map_or_else(|| z.clone(), |r| encl_div(prec, &z, &r));
            let sin_x = self.0.abs_sin_pi(&[&self.0.nearest_integer(x).1], prec)?;
            encl_mul(prec, &z, &(sin_x.0 << 1u32, sin_x.1 << 1u32))
        })
    }

    // |sin(pi * x)| and |sin(pi * (x + y))|, where y is not an integer. The sum of the remainders
    // is computed without cancellation.
    fn abs_sines(&self, prec: u64) -> Option<(Bracket, Bracket)> {
        let r_x = self.0.nearest_integer(&self.0.a).1;
        let r_y = self.0.nearest_integer(&self.0.b).1;
        let correction = self.0.sum_correction(&r_x, &r_y).1;
        let sin_s = self.0.abs_sin_pi(&[&r_x, &r_y, &correction], prec)?;
        // This is 0 if x is an integer, but then it isn't used.
        let sin_x = if r_x == 0u32 {
            (BigExponentFloat::ZERO, BigExponentFloat::ZERO)
        } else {
            self.0.abs_sin_pi(&[&r_x], prec)?
        };
        Some((sin_x, sin_s))
    }

    fn encl(&self, w: u64, state: &LnGammaState) -> Option<Bracket> {
        let z = self.abs_encl(w, state)?;
        Some(if self.is_negative() { encl_neg(&z) } else { z })
    }

    // (x)_y, rounded to `prec` bits with `rm`, where y is not a nonnegative integer. If `for_float`
    // is set, and the result is far out of the range of `Float`, it is replaced by another number
    // that is also out of range, on the same side. In this case y may also be a positive integer
    // that is at least 2^`FLOAT_Y_EXPONENT`.
    //
    // This is equivalent to `genPochRealFuel` from `AzBigExpFloat/GenPochhammer.lean` and
    // `genPochhammerRatPrecRoundFuel` from `AzBigExpFloat/GenPochhammerRat.lean`, Azurite, except
    // that Ziv's loop has no fuel.
    pub(crate) fn generalized_pochhammer(
        &self,
        prec: u64,
        rm: RoundingMode,
        for_float: bool,
    ) -> (BigExponentFloat, Ordering) {
        // Whether the gamma functions of x and of x + y have a pole. If both do, y is an integer.
        let x_is_pole = self.0.a <= 0u32 && self.0.a_is_integer;
        let s_is_pole = self.0.is_zero;
        if x_is_pole != s_is_pole {
            return (
                if x_is_pole {
                    BigExponentFloat::ZERO
                } else {
                    BigExponentFloat::NAN
                },
                Equal,
            );
        }
        if for_float && self.0.exponent(&self.0.b) > FLOAT_Y_EXPONENT {
            // Up to factors that are at least 2^(-2^32) or so and at most the reciprocal of that,
            // the result, or its reciprocal if y is negative, is at least Gamma(|y| / 2).
            assert_ne!(rm, Exact, "Inexact generalized Pochhammer symbol");
            let z = BigExponentFloat::power_of_2(if self.0.b > 0u32 {
                1i64 << 31
            } else {
                -1i64 << 31
            });
            return if self.is_negative() { -z } else { z }.round_to_prec_round(prec, rm);
        }
        if let Some(result) = self.rational_value(prec, rm) {
            return result;
        }
        assert_ne!(rm, Exact, "Inexact generalized Pochhammer symbol");
        if let Some(z) = self
            .unrounded_if_both_tiny(prec)
            .or_else(|| self.unrounded_if_y_is_tiny(prec))
            .or_else(|| self.unrounded_if_x_is_huge(prec))
        {
            return z.round_to_prec_round(prec, rm);
        }
        let state = LnGammaState::new(false);
        let mut w = max(64, prec + 32);
        loop {
            let (lo, hi) = strict_bracket(self.encl(w, &state), w);
            if let Some(result) = rounding_possible(
                &|p, rm| lo.round_to_prec_round_ref(p, rm),
                &|p, rm| hi.round_to_prec_round_ref(p, rm),
                prec,
                rm,
            ) {
                return result;
            }
            w <<= 1;
        }
    }
}

crate_test_fn! {
    // An enclosure of (x)_y at the Ziv level `w`. It is defined and not 0, and y is not 0.
    generalized_pochhammer_bracket(x: &Rational, y: &Rational, w: u64) -> Option<Bracket> {
        GeneralizedPochhammerArguments::from_rationals(x, y).encl(w, &LnGammaState::new(false))
    }
}

// This is equivalent to `genPochhammerPrecRound` from `AzBigExpFloat/GenPochhammer.lean`, Azurite,
// except that it has no fuel.
fn generalized_pochhammer_prec_round_helper(
    x: &BigExponentFloat,
    y: &BigExponentFloat,
    prec: u64,
    rm: RoundingMode,
) -> (BigExponentFloat, Ordering) {
    assert_ne!(prec, 0);
    if !x.is_finite() || !y.is_finite() {
        (BigExponentFloat::NAN, Equal)
    } else if *y >= 0u32 && y.is_integer() {
        pochhammer_prec_round_helper(x, &Natural::exact_from(y), prec, rm)
    } else {
        GeneralizedPochhammerArguments::from_floats(x.clone(), y.clone())
            .generalized_pochhammer(prec, rm, false)
    }
}

// This is equivalent to `genPochhammerRatPrecRound` from `AzBigExpFloat/GenPochhammerRat.lean`,
// Azurite, except that it has no fuel.
fn generalized_pochhammer_rational_prec_round_helper(
    x: &Rational,
    y: &Rational,
    prec: u64,
    rm: RoundingMode,
) -> (BigExponentFloat, Ordering) {
    assert_ne!(prec, 0);
    if *y >= 0u32 && y.is_integer() {
        pochhammer_rational_prec_round_helper(x, y.numerator_ref(), prec, rm)
    } else {
        GeneralizedPochhammerArguments::from_rationals(x, y).generalized_pochhammer(prec, rm, false)
    }
}

impl BigExponentFloat {
    /// Computes the generalized Pochhammer symbol $(x)_y$ of two [`BigExponentFloat`]s, rounding
    /// the result to the specified precision and with the specified rounding mode. Both
    /// [`BigExponentFloat`]s are taken by value. An [`Ordering`] is also returned, indicating
    /// whether the rounded value is less than, equal to, or greater than the exact value. Although
    /// `NaN`s are not comparable to any [`BigExponentFloat`], whenever this function returns a
    /// `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = (x)_y+\varepsilon.
    /// $$
    /// - If $(x)_y$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_y$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |(x)_y|\rfloor-p+1}$.
    /// - If $(x)_y$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |(x)_y|\rfloor-p}$.
    ///
    /// The generalized Pochhammer symbol is
    /// $$
    /// (x)_y = \frac{\Gamma(x+y)}{\Gamma(x)},
    /// $$
    /// where $\Gamma$ is the gamma function. If $y$ is a nonnegative integer, this is Pochhammer's
    /// symbol $x(x+1)\cdots(x+y-1)$, and if $y$ is a negative integer, it is
    /// $1/((x-1)(x-2)\cdots(x+y))$. These formulas also give the value if both $x$ and $x+y$ are
    /// poles of the gamma function. The result is rounded only once.
    ///
    /// Special cases:
    /// - $f(\text{NaN},x,p,m)=f(x,\text{NaN},p,m)=\text{NaN}$
    /// - $f(\pm\infty,x,p,m)=f(x,\pm\infty,p,m)=\text{NaN}$
    /// - $f(x,0,p,m)=1$ if $x$ is finite
    /// - $f(x,y,p,m)=0$ if $x$ is a nonpositive integer, and $y$ is not an integer or $y>-x$
    /// - $f(x,y,p,m)=\text{NaN}$ if $x+y$ is a nonpositive integer, but $x$ is not
    ///
    /// Warning: if $|y|$ is large, $\ln|(x)_y|$ is usually at least as large, so the working
    /// precision and the exponent of the result have at least as many bits as the exponent of $y$.
    ///
    /// The result is correctly rounded. If $y$ is an integer, this function always terminates: the
    /// cases where the result has few bits are found exactly. Otherwise, finding the result takes
    /// $(x)_y$ not to be a rounding boundary, which is a number with at most `prec + 1` significant
    /// bits. Nothing suggests that this ever fails, but this function would not terminate if it did
    /// fail.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::generalized_pochhammer_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec, self.significant_bits(),
    /// other.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with the specified precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::BigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = BigExponentFloat::from_str("0.75").unwrap();
    /// let y = BigExponentFloat::from_str("-2.3").unwrap();
    ///
    /// let (z, o) = x
    ///     .clone()
    ///     .generalized_pochhammer_prec_round(y.clone(), 5, Floor);
    /// assert_eq!(z.to_string(), "1.88");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x
    ///     .clone()
    ///     .generalized_pochhammer_prec_round(y.clone(), 20, Ceiling);
    /// assert_eq!(z.to_string(), "1.880001");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = x.generalized_pochhammer_prec_round(y, 20, Nearest);
    /// assert_eq!(z.to_string(), "1.880001");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn generalized_pochhammer_prec_round(
        self,
        other: Self,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        generalized_pochhammer_prec_round_helper(&self, &other, prec, rm)
    }

    /// Computes the generalized Pochhammer symbol $(x)_y$ of two [`BigExponentFloat`]s, rounding
    /// the result to the specified precision and with the specified rounding mode. The first
    /// [`BigExponentFloat`] is taken by value and the second by reference. An [`Ordering`] is also
    /// returned, indicating whether the rounded value is less than, equal to, or greater than the
    /// exact value. Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever this
    /// function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = (x)_y+\varepsilon.
    /// $$
    /// - If $(x)_y$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_y$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |(x)_y|\rfloor-p+1}$.
    /// - If $(x)_y$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |(x)_y|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::generalized_pochhammer_prec_round`] for the definition of the
    /// generalized Pochhammer symbol and the special cases.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::generalized_pochhammer_prec_val_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec, self.significant_bits(),
    /// other.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with the specified precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::BigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = BigExponentFloat::from_str("0.75").unwrap();
    /// let y = BigExponentFloat::from_str("-2.3").unwrap();
    ///
    /// let (z, o) = x
    ///     .clone()
    ///     .generalized_pochhammer_prec_round_val_ref(&y, 5, Floor);
    /// assert_eq!(z.to_string(), "1.88");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x
    ///     .clone()
    ///     .generalized_pochhammer_prec_round_val_ref(&y, 20, Ceiling);
    /// assert_eq!(z.to_string(), "1.880001");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = x.generalized_pochhammer_prec_round_val_ref(&y, 20, Nearest);
    /// assert_eq!(z.to_string(), "1.880001");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn generalized_pochhammer_prec_round_val_ref(
        self,
        other: &Self,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        generalized_pochhammer_prec_round_helper(&self, other, prec, rm)
    }

    /// Computes the generalized Pochhammer symbol $(x)_y$ of two [`BigExponentFloat`]s, rounding
    /// the result to the specified precision and with the specified rounding mode. The first
    /// [`BigExponentFloat`] is taken by reference and the second by value. An [`Ordering`] is also
    /// returned, indicating whether the rounded value is less than, equal to, or greater than the
    /// exact value. Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever this
    /// function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = (x)_y+\varepsilon.
    /// $$
    /// - If $(x)_y$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_y$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |(x)_y|\rfloor-p+1}$.
    /// - If $(x)_y$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |(x)_y|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::generalized_pochhammer_prec_round`] for the definition of the
    /// generalized Pochhammer symbol and the special cases.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::generalized_pochhammer_prec_ref_val`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec, self.significant_bits(),
    /// other.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with the specified precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::BigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = BigExponentFloat::from_str("0.75").unwrap();
    /// let y = BigExponentFloat::from_str("-2.3").unwrap();
    ///
    /// let (z, o) = x.generalized_pochhammer_prec_round_ref_val(y.clone(), 5, Floor);
    /// assert_eq!(z.to_string(), "1.88");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x.generalized_pochhammer_prec_round_ref_val(y.clone(), 20, Ceiling);
    /// assert_eq!(z.to_string(), "1.880001");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = x.generalized_pochhammer_prec_round_ref_val(y, 20, Nearest);
    /// assert_eq!(z.to_string(), "1.880001");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn generalized_pochhammer_prec_round_ref_val(
        &self,
        other: Self,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        generalized_pochhammer_prec_round_helper(self, &other, prec, rm)
    }

    /// Computes the generalized Pochhammer symbol $(x)_y$ of two [`BigExponentFloat`]s, rounding
    /// the result to the specified precision and with the specified rounding mode. Both
    /// [`BigExponentFloat`]s are taken by reference. An [`Ordering`] is also returned, indicating
    /// whether the rounded value is less than, equal to, or greater than the exact value. Although
    /// `NaN`s are not comparable to any [`BigExponentFloat`], whenever this function returns a
    /// `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = (x)_y+\varepsilon.
    /// $$
    /// - If $(x)_y$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_y$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |(x)_y|\rfloor-p+1}$.
    /// - If $(x)_y$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |(x)_y|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::generalized_pochhammer_prec_round`] for the definition of the
    /// generalized Pochhammer symbol and the special cases.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::generalized_pochhammer_prec_ref_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec, self.significant_bits(),
    /// other.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with the specified precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::BigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = BigExponentFloat::from_str("0.75").unwrap();
    /// let y = BigExponentFloat::from_str("-2.3").unwrap();
    ///
    /// let (z, o) = x.generalized_pochhammer_prec_round_ref_ref(&y, 5, Floor);
    /// assert_eq!(z.to_string(), "1.88");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x.generalized_pochhammer_prec_round_ref_ref(&y, 20, Ceiling);
    /// assert_eq!(z.to_string(), "1.880001");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = x.generalized_pochhammer_prec_round_ref_ref(&y, 20, Nearest);
    /// assert_eq!(z.to_string(), "1.880001");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn generalized_pochhammer_prec_round_ref_ref(
        &self,
        other: &Self,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        generalized_pochhammer_prec_round_helper(self, other, prec, rm)
    }

    /// Replaces a [`BigExponentFloat`] with the generalized Pochhammer symbol $(x)_y$ of it and
    /// another [`BigExponentFloat`], rounding the result to the specified precision and with the
    /// specified rounding mode. The [`BigExponentFloat`] on the right-hand side is taken by value.
    /// An [`Ordering`] is returned, indicating whether the rounded value is less than, equal to, or
    /// greater than the exact value. Although `NaN`s are not comparable to any
    /// [`BigExponentFloat`], whenever this function sets the [`BigExponentFloat`] to `NaN` it also
    /// returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets (x)_y+\varepsilon.
    /// $$
    /// - If $(x)_y$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_y$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |(x)_y|\rfloor-p+1}$.
    /// - If $(x)_y$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |(x)_y|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::generalized_pochhammer_prec_round`] for the definition of the
    /// generalized Pochhammer symbol and the special cases.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::generalized_pochhammer_prec_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec, self.significant_bits(),
    /// other.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with the specified precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::BigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = BigExponentFloat::from_str("-2.3").unwrap();
    ///
    /// let mut x = BigExponentFloat::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.generalized_pochhammer_prec_round_assign(y.clone(), 5, Floor),
    ///     Less
    /// );
    /// assert_eq!(x.to_string(), "1.88");
    ///
    /// let mut x = BigExponentFloat::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.generalized_pochhammer_prec_round_assign(y.clone(), 20, Ceiling),
    ///     Greater
    /// );
    /// assert_eq!(x.to_string(), "1.880001");
    ///
    /// let mut x = BigExponentFloat::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.generalized_pochhammer_prec_round_assign(y, 20, Nearest),
    ///     Greater
    /// );
    /// assert_eq!(x.to_string(), "1.880001");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn generalized_pochhammer_prec_round_assign(
        &mut self,
        other: Self,
        prec: u64,
        rm: RoundingMode,
    ) -> Ordering {
        let (z, o) = generalized_pochhammer_prec_round_helper(self, &other, prec, rm);
        *self = z;
        o
    }

    /// Replaces a [`BigExponentFloat`] with the generalized Pochhammer symbol $(x)_y$ of it and
    /// another [`BigExponentFloat`], rounding the result to the specified precision and with the
    /// specified rounding mode. The [`BigExponentFloat`] on the right-hand side is taken by
    /// reference. An [`Ordering`] is returned, indicating whether the rounded value is less than,
    /// equal to, or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`BigExponentFloat`], whenever this function sets the [`BigExponentFloat`] to `NaN` it also
    /// returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets (x)_y+\varepsilon.
    /// $$
    /// - If $(x)_y$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_y$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |(x)_y|\rfloor-p+1}$.
    /// - If $(x)_y$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |(x)_y|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::generalized_pochhammer_prec_round`] for the definition of the
    /// generalized Pochhammer symbol and the special cases.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::generalized_pochhammer_prec_assign_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec, self.significant_bits(),
    /// other.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with the specified precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::BigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = BigExponentFloat::from_str("-2.3").unwrap();
    ///
    /// let mut x = BigExponentFloat::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.generalized_pochhammer_prec_round_assign_ref(&y, 5, Floor),
    ///     Less
    /// );
    /// assert_eq!(x.to_string(), "1.88");
    ///
    /// let mut x = BigExponentFloat::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.generalized_pochhammer_prec_round_assign_ref(&y, 20, Ceiling),
    ///     Greater
    /// );
    /// assert_eq!(x.to_string(), "1.880001");
    ///
    /// let mut x = BigExponentFloat::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.generalized_pochhammer_prec_round_assign_ref(&y, 20, Nearest),
    ///     Greater
    /// );
    /// assert_eq!(x.to_string(), "1.880001");
    /// ```
    #[inline]
    pub fn generalized_pochhammer_prec_round_assign_ref(
        &mut self,
        other: &Self,
        prec: u64,
        rm: RoundingMode,
    ) -> Ordering {
        let (z, o) = generalized_pochhammer_prec_round_helper(self, other, prec, rm);
        *self = z;
        o
    }

    /// Computes the generalized Pochhammer symbol $(x)_y$ of two [`BigExponentFloat`]s, rounding
    /// the result to the nearest value of the specified precision. Both [`BigExponentFloat`]s are
    /// taken by value. An [`Ordering`] is also returned, indicating whether the rounded value is
    /// less than, equal to, or greater than the exact value. Although `NaN`s are not comparable to
    /// any [`BigExponentFloat`], whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p) = (x)_y+\varepsilon.
    /// $$
    /// - If $(x)_y$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_y$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |(x)_y|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::generalized_pochhammer_prec_round`] for the definition of the
    /// generalized Pochhammer symbol and the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::generalized_pochhammer_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec, self.significant_bits(),
    /// other.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::BigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = BigExponentFloat::from_str("0.75").unwrap();
    /// let y = BigExponentFloat::from_str("-2.3").unwrap();
    ///
    /// let (z, o) = x.clone().generalized_pochhammer_prec(y.clone(), 5);
    /// assert_eq!(z.to_string(), "1.88");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x.generalized_pochhammer_prec(y, 20);
    /// assert_eq!(z.to_string(), "1.880001");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn generalized_pochhammer_prec(self, other: Self, prec: u64) -> (Self, Ordering) {
        generalized_pochhammer_prec_round_helper(&self, &other, prec, Nearest)
    }

    /// Computes the generalized Pochhammer symbol $(x)_y$ of two [`BigExponentFloat`]s, rounding
    /// the result to the nearest value of the specified precision. The first [`BigExponentFloat`]
    /// is taken by value and the second by reference. An [`Ordering`] is also returned, indicating
    /// whether the rounded value is less than, equal to, or greater than the exact value. Although
    /// `NaN`s are not comparable to any [`BigExponentFloat`], whenever this function returns a
    /// `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p) = (x)_y+\varepsilon.
    /// $$
    /// - If $(x)_y$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_y$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |(x)_y|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::generalized_pochhammer_prec_round`] for the definition of the
    /// generalized Pochhammer symbol and the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::generalized_pochhammer_prec_round_val_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec, self.significant_bits(),
    /// other.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::BigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = BigExponentFloat::from_str("0.75").unwrap();
    /// let y = BigExponentFloat::from_str("-2.3").unwrap();
    ///
    /// let (z, o) = x.clone().generalized_pochhammer_prec_val_ref(&y, 5);
    /// assert_eq!(z.to_string(), "1.88");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x.generalized_pochhammer_prec_val_ref(&y, 20);
    /// assert_eq!(z.to_string(), "1.880001");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn generalized_pochhammer_prec_val_ref(self, other: &Self, prec: u64) -> (Self, Ordering) {
        generalized_pochhammer_prec_round_helper(&self, other, prec, Nearest)
    }

    /// Computes the generalized Pochhammer symbol $(x)_y$ of two [`BigExponentFloat`]s, rounding
    /// the result to the nearest value of the specified precision. The first [`BigExponentFloat`]
    /// is taken by reference and the second by value. An [`Ordering`] is also returned, indicating
    /// whether the rounded value is less than, equal to, or greater than the exact value. Although
    /// `NaN`s are not comparable to any [`BigExponentFloat`], whenever this function returns a
    /// `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p) = (x)_y+\varepsilon.
    /// $$
    /// - If $(x)_y$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_y$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |(x)_y|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::generalized_pochhammer_prec_round`] for the definition of the
    /// generalized Pochhammer symbol and the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::generalized_pochhammer_prec_round_ref_val`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec, self.significant_bits(),
    /// other.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::BigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = BigExponentFloat::from_str("0.75").unwrap();
    /// let y = BigExponentFloat::from_str("-2.3").unwrap();
    ///
    /// let (z, o) = x.generalized_pochhammer_prec_ref_val(y.clone(), 5);
    /// assert_eq!(z.to_string(), "1.88");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x.generalized_pochhammer_prec_ref_val(y, 20);
    /// assert_eq!(z.to_string(), "1.880001");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn generalized_pochhammer_prec_ref_val(&self, other: Self, prec: u64) -> (Self, Ordering) {
        generalized_pochhammer_prec_round_helper(self, &other, prec, Nearest)
    }

    /// Computes the generalized Pochhammer symbol $(x)_y$ of two [`BigExponentFloat`]s, rounding
    /// the result to the nearest value of the specified precision. Both [`BigExponentFloat`]s are
    /// taken by reference. An [`Ordering`] is also returned, indicating whether the rounded value
    /// is less than, equal to, or greater than the exact value. Although `NaN`s are not comparable
    /// to any [`BigExponentFloat`], whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p) = (x)_y+\varepsilon.
    /// $$
    /// - If $(x)_y$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_y$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |(x)_y|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::generalized_pochhammer_prec_round`] for the definition of the
    /// generalized Pochhammer symbol and the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::generalized_pochhammer_prec_round_ref_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec, self.significant_bits(),
    /// other.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::BigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = BigExponentFloat::from_str("0.75").unwrap();
    /// let y = BigExponentFloat::from_str("-2.3").unwrap();
    ///
    /// let (z, o) = x.generalized_pochhammer_prec_ref_ref(&y, 5);
    /// assert_eq!(z.to_string(), "1.88");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x.generalized_pochhammer_prec_ref_ref(&y, 20);
    /// assert_eq!(z.to_string(), "1.880001");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn generalized_pochhammer_prec_ref_ref(&self, other: &Self, prec: u64) -> (Self, Ordering) {
        generalized_pochhammer_prec_round_helper(self, other, prec, Nearest)
    }

    /// Replaces a [`BigExponentFloat`] with the generalized Pochhammer symbol $(x)_y$ of it and
    /// another [`BigExponentFloat`], rounding the result to the nearest value of the specified
    /// precision. The [`BigExponentFloat`] on the right-hand side is taken by value. An
    /// [`Ordering`] is returned, indicating whether the rounded value is less than, equal to, or
    /// greater than the exact value. Although `NaN`s are not comparable to any
    /// [`BigExponentFloat`], whenever this function sets the [`BigExponentFloat`] to `NaN` it also
    /// returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets (x)_y+\varepsilon.
    /// $$
    /// - If $(x)_y$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_y$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |(x)_y|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::generalized_pochhammer_prec_round`] for the definition of the
    /// generalized Pochhammer symbol and the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::generalized_pochhammer_prec_round_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec, self.significant_bits(),
    /// other.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::BigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = BigExponentFloat::from_str("-2.3").unwrap();
    ///
    /// let mut x = BigExponentFloat::from_str("0.75").unwrap();
    /// assert_eq!(x.generalized_pochhammer_prec_assign(y.clone(), 5), Less);
    /// assert_eq!(x.to_string(), "1.88");
    ///
    /// let mut x = BigExponentFloat::from_str("0.75").unwrap();
    /// assert_eq!(x.generalized_pochhammer_prec_assign(y, 20), Greater);
    /// assert_eq!(x.to_string(), "1.880001");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn generalized_pochhammer_prec_assign(&mut self, other: Self, prec: u64) -> Ordering {
        let (z, o) = generalized_pochhammer_prec_round_helper(self, &other, prec, Nearest);
        *self = z;
        o
    }

    /// Replaces a [`BigExponentFloat`] with the generalized Pochhammer symbol $(x)_y$ of it and
    /// another [`BigExponentFloat`], rounding the result to the nearest value of the specified
    /// precision. The [`BigExponentFloat`] on the right-hand side is taken by reference. An
    /// [`Ordering`] is returned, indicating whether the rounded value is less than, equal to, or
    /// greater than the exact value. Although `NaN`s are not comparable to any
    /// [`BigExponentFloat`], whenever this function sets the [`BigExponentFloat`] to `NaN` it also
    /// returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets (x)_y+\varepsilon.
    /// $$
    /// - If $(x)_y$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_y$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |(x)_y|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::generalized_pochhammer_prec_round`] for the definition of the
    /// generalized Pochhammer symbol and the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::generalized_pochhammer_prec_round_assign_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec, self.significant_bits(),
    /// other.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::BigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = BigExponentFloat::from_str("-2.3").unwrap();
    ///
    /// let mut x = BigExponentFloat::from_str("0.75").unwrap();
    /// assert_eq!(x.generalized_pochhammer_prec_assign_ref(&y, 5), Less);
    /// assert_eq!(x.to_string(), "1.88");
    ///
    /// let mut x = BigExponentFloat::from_str("0.75").unwrap();
    /// assert_eq!(x.generalized_pochhammer_prec_assign_ref(&y, 20), Greater);
    /// assert_eq!(x.to_string(), "1.880001");
    /// ```
    #[inline]
    pub fn generalized_pochhammer_prec_assign_ref(&mut self, other: &Self, prec: u64) -> Ordering {
        let (z, o) = generalized_pochhammer_prec_round_helper(self, other, prec, Nearest);
        *self = z;
        o
    }

    /// Computes the generalized Pochhammer symbol $(x)_y$ of two [`Rational`]s, rounding the result
    /// to the specified precision and with the specified rounding mode, and returning the result as
    /// a [`BigExponentFloat`]. Both [`Rational`]s are taken by value. An [`Ordering`] is also
    /// returned, indicating whether the rounded value is less than, equal to, or greater than the
    /// exact value. Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever this
    /// function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = (x)_y+\varepsilon.
    /// $$
    /// - If $(x)_y$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_y$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |(x)_y|\rfloor-p+1}$.
    /// - If $(x)_y$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |(x)_y|\rfloor-p}$.
    ///
    /// The generalized Pochhammer symbol is
    /// $$
    /// (x)_y = \frac{\Gamma(x+y)}{\Gamma(x)},
    /// $$
    /// where $\Gamma$ is the gamma function. If $y$ is a nonnegative integer, this is Pochhammer's
    /// symbol $x(x+1)\cdots(x+y-1)$, and if $y$ is a negative integer, it is
    /// $1/((x-1)(x-2)\cdots(x+y))$. These formulas also give the value if both $x$ and $x+y$ are
    /// poles of the gamma function. The result is rounded only once.
    ///
    /// Special cases:
    /// - $f(x,0,p,m)=1$
    /// - $f(x,y,p,m)=0$ if $x$ is a nonpositive integer, and $y$ is not an integer or $y>-x$
    /// - $f(x,y,p,m)=\text{NaN}$ if $x+y$ is a nonpositive integer, but $x$ is not
    ///
    /// Warning: if $|y|$ is large, $\ln|(x)_y|$ is usually at least as large, so the working
    /// precision and the exponent of the result have at least as many bits as the exponent of $y$.
    ///
    /// The result is correctly rounded. If $y$ is an integer, this function always terminates: the
    /// cases where the result has few bits are found exactly. Otherwise, finding the result takes
    /// $(x)_y$ not to be a rounding boundary, which is a number with at most `prec + 1` significant
    /// bits. Nothing suggests that this ever fails, but this function would not terminate if it did
    /// fail.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::generalized_pochhammer_rational_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec, x.significant_bits(),
    /// y.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with the specified precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::BigExponentFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("2/3").unwrap();
    /// let y = Rational::from_str("-7/5").unwrap();
    ///
    /// let (z, o) = BigExponentFloat::generalized_pochhammer_rational_prec_round(
    ///     x.clone(),
    ///     y.clone(),
    ///     5,
    ///     Floor,
    /// );
    /// assert_eq!(z.to_string(), "-3.5");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = BigExponentFloat::generalized_pochhammer_rational_prec_round(
    ///     x.clone(),
    ///     y.clone(),
    ///     20,
    ///     Ceiling,
    /// );
    /// assert_eq!(z.to_string(), "-3.4105110");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) =
    ///     BigExponentFloat::generalized_pochhammer_rational_prec_round(x, y, 20, Nearest);
    /// assert_eq!(z.to_string(), "-3.410515");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn generalized_pochhammer_rational_prec_round(
        x: Rational,
        y: Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        generalized_pochhammer_rational_prec_round_helper(&x, &y, prec, rm)
    }

    /// Computes the generalized Pochhammer symbol $(x)_y$ of two [`Rational`]s, rounding the result
    /// to the specified precision and with the specified rounding mode, and returning the result as
    /// a [`BigExponentFloat`]. The first [`Rational`] is taken by value and the second by
    /// reference. An [`Ordering`] is also returned, indicating whether the rounded value is less
    /// than, equal to, or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`BigExponentFloat`], whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = (x)_y+\varepsilon.
    /// $$
    /// - If $(x)_y$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_y$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |(x)_y|\rfloor-p+1}$.
    /// - If $(x)_y$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |(x)_y|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::generalized_pochhammer_rational_prec_round`] for the definition of
    /// the generalized Pochhammer symbol and the special cases.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::generalized_pochhammer_rational_prec_val_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec, x.significant_bits(),
    /// y.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with the specified precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::BigExponentFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("2/3").unwrap();
    /// let y = Rational::from_str("-7/5").unwrap();
    ///
    /// let (z, o) = BigExponentFloat::generalized_pochhammer_rational_prec_round_val_ref(
    ///     x.clone(),
    ///     &y,
    ///     5,
    ///     Floor,
    /// );
    /// assert_eq!(z.to_string(), "-3.5");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = BigExponentFloat::generalized_pochhammer_rational_prec_round_val_ref(
    ///     x.clone(),
    ///     &y,
    ///     20,
    ///     Ceiling,
    /// );
    /// assert_eq!(z.to_string(), "-3.4105110");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = BigExponentFloat::generalized_pochhammer_rational_prec_round_val_ref(
    ///     x, &y, 20, Nearest,
    /// );
    /// assert_eq!(z.to_string(), "-3.410515");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn generalized_pochhammer_rational_prec_round_val_ref(
        x: Rational,
        y: &Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        generalized_pochhammer_rational_prec_round_helper(&x, y, prec, rm)
    }

    /// Computes the generalized Pochhammer symbol $(x)_y$ of two [`Rational`]s, rounding the result
    /// to the specified precision and with the specified rounding mode, and returning the result as
    /// a [`BigExponentFloat`]. The first [`Rational`] is taken by reference and the second by
    /// value. An [`Ordering`] is also returned, indicating whether the rounded value is less than,
    /// equal to, or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`BigExponentFloat`], whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = (x)_y+\varepsilon.
    /// $$
    /// - If $(x)_y$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_y$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |(x)_y|\rfloor-p+1}$.
    /// - If $(x)_y$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |(x)_y|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::generalized_pochhammer_rational_prec_round`] for the definition of
    /// the generalized Pochhammer symbol and the special cases.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::generalized_pochhammer_rational_prec_ref_val`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec, x.significant_bits(),
    /// y.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with the specified precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::BigExponentFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("2/3").unwrap();
    /// let y = Rational::from_str("-7/5").unwrap();
    ///
    /// let (z, o) = BigExponentFloat::generalized_pochhammer_rational_prec_round_ref_val(
    ///     &x,
    ///     y.clone(),
    ///     5,
    ///     Floor,
    /// );
    /// assert_eq!(z.to_string(), "-3.5");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = BigExponentFloat::generalized_pochhammer_rational_prec_round_ref_val(
    ///     &x,
    ///     y.clone(),
    ///     20,
    ///     Ceiling,
    /// );
    /// assert_eq!(z.to_string(), "-3.4105110");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = BigExponentFloat::generalized_pochhammer_rational_prec_round_ref_val(
    ///     &x, y, 20, Nearest,
    /// );
    /// assert_eq!(z.to_string(), "-3.410515");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn generalized_pochhammer_rational_prec_round_ref_val(
        x: &Rational,
        y: Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        generalized_pochhammer_rational_prec_round_helper(x, &y, prec, rm)
    }

    /// Computes the generalized Pochhammer symbol $(x)_y$ of two [`Rational`]s, rounding the result
    /// to the specified precision and with the specified rounding mode, and returning the result as
    /// a [`BigExponentFloat`]. Both [`Rational`]s are taken by reference. An [`Ordering`] is also
    /// returned, indicating whether the rounded value is less than, equal to, or greater than the
    /// exact value. Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever this
    /// function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = (x)_y+\varepsilon.
    /// $$
    /// - If $(x)_y$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_y$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |(x)_y|\rfloor-p+1}$.
    /// - If $(x)_y$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |(x)_y|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::generalized_pochhammer_rational_prec_round`] for the definition of
    /// the generalized Pochhammer symbol and the special cases.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::generalized_pochhammer_rational_prec_ref_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec, x.significant_bits(),
    /// y.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with the specified precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::BigExponentFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("2/3").unwrap();
    /// let y = Rational::from_str("-7/5").unwrap();
    ///
    /// let (z, o) =
    ///     BigExponentFloat::generalized_pochhammer_rational_prec_round_ref_ref(&x, &y, 5, Floor);
    /// assert_eq!(z.to_string(), "-3.5");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = BigExponentFloat::generalized_pochhammer_rational_prec_round_ref_ref(
    ///     &x, &y, 20, Ceiling,
    /// );
    /// assert_eq!(z.to_string(), "-3.4105110");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = BigExponentFloat::generalized_pochhammer_rational_prec_round_ref_ref(
    ///     &x, &y, 20, Nearest,
    /// );
    /// assert_eq!(z.to_string(), "-3.410515");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn generalized_pochhammer_rational_prec_round_ref_ref(
        x: &Rational,
        y: &Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        generalized_pochhammer_rational_prec_round_helper(x, y, prec, rm)
    }

    /// Computes the generalized Pochhammer symbol $(x)_y$ of two [`Rational`]s, rounding the result
    /// to the nearest value of the specified precision, and returning the result as a
    /// [`BigExponentFloat`]. Both [`Rational`]s are taken by value. An [`Ordering`] is also
    /// returned, indicating whether the rounded value is less than, equal to, or greater than the
    /// exact value. Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever this
    /// function returns a `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p) = (x)_y+\varepsilon.
    /// $$
    /// - If $(x)_y$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_y$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |(x)_y|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::generalized_pochhammer_rational_prec_round`] for the definition of
    /// the generalized Pochhammer symbol and the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::generalized_pochhammer_rational_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec, x.significant_bits(),
    /// y.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::BigExponentFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("2/3").unwrap();
    /// let y = Rational::from_str("-7/5").unwrap();
    ///
    /// let (z, o) =
    ///     BigExponentFloat::generalized_pochhammer_rational_prec(x.clone(), y.clone(), 5);
    /// assert_eq!(z.to_string(), "-3.38");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = BigExponentFloat::generalized_pochhammer_rational_prec(x, y, 20);
    /// assert_eq!(z.to_string(), "-3.410515");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn generalized_pochhammer_rational_prec(
        x: Rational,
        y: Rational,
        prec: u64,
    ) -> (Self, Ordering) {
        generalized_pochhammer_rational_prec_round_helper(&x, &y, prec, Nearest)
    }

    /// Computes the generalized Pochhammer symbol $(x)_y$ of two [`Rational`]s, rounding the result
    /// to the nearest value of the specified precision, and returning the result as a
    /// [`BigExponentFloat`]. The first [`Rational`] is taken by value and the second by reference.
    /// An [`Ordering`] is also returned, indicating whether the rounded value is less than, equal
    /// to, or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`BigExponentFloat`], whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p) = (x)_y+\varepsilon.
    /// $$
    /// - If $(x)_y$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_y$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |(x)_y|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::generalized_pochhammer_rational_prec_round`] for the definition of
    /// the generalized Pochhammer symbol and the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::generalized_pochhammer_rational_prec_round_val_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec, x.significant_bits(),
    /// y.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::BigExponentFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("2/3").unwrap();
    /// let y = Rational::from_str("-7/5").unwrap();
    ///
    /// let (z, o) =
    ///     BigExponentFloat::generalized_pochhammer_rational_prec_val_ref(x.clone(), &y, 5);
    /// assert_eq!(z.to_string(), "-3.38");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = BigExponentFloat::generalized_pochhammer_rational_prec_val_ref(x, &y, 20);
    /// assert_eq!(z.to_string(), "-3.410515");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn generalized_pochhammer_rational_prec_val_ref(
        x: Rational,
        y: &Rational,
        prec: u64,
    ) -> (Self, Ordering) {
        generalized_pochhammer_rational_prec_round_helper(&x, y, prec, Nearest)
    }

    /// Computes the generalized Pochhammer symbol $(x)_y$ of two [`Rational`]s, rounding the result
    /// to the nearest value of the specified precision, and returning the result as a
    /// [`BigExponentFloat`]. The first [`Rational`] is taken by reference and the second by value.
    /// An [`Ordering`] is also returned, indicating whether the rounded value is less than, equal
    /// to, or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`BigExponentFloat`], whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p) = (x)_y+\varepsilon.
    /// $$
    /// - If $(x)_y$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_y$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |(x)_y|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::generalized_pochhammer_rational_prec_round`] for the definition of
    /// the generalized Pochhammer symbol and the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::generalized_pochhammer_rational_prec_round_ref_val`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec, x.significant_bits(),
    /// y.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::BigExponentFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("2/3").unwrap();
    /// let y = Rational::from_str("-7/5").unwrap();
    ///
    /// let (z, o) =
    ///     BigExponentFloat::generalized_pochhammer_rational_prec_ref_val(&x, y.clone(), 5);
    /// assert_eq!(z.to_string(), "-3.38");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = BigExponentFloat::generalized_pochhammer_rational_prec_ref_val(&x, y, 20);
    /// assert_eq!(z.to_string(), "-3.410515");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn generalized_pochhammer_rational_prec_ref_val(
        x: &Rational,
        y: Rational,
        prec: u64,
    ) -> (Self, Ordering) {
        generalized_pochhammer_rational_prec_round_helper(x, &y, prec, Nearest)
    }

    /// Computes the generalized Pochhammer symbol $(x)_y$ of two [`Rational`]s, rounding the result
    /// to the nearest value of the specified precision, and returning the result as a
    /// [`BigExponentFloat`]. Both [`Rational`]s are taken by reference. An [`Ordering`] is also
    /// returned, indicating whether the rounded value is less than, equal to, or greater than the
    /// exact value. Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever this
    /// function returns a `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p) = (x)_y+\varepsilon.
    /// $$
    /// - If $(x)_y$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_y$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |(x)_y|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::generalized_pochhammer_rational_prec_round`] for the definition of
    /// the generalized Pochhammer symbol and the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::generalized_pochhammer_rational_prec_round_ref_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec, x.significant_bits(),
    /// y.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::BigExponentFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("2/3").unwrap();
    /// let y = Rational::from_str("-7/5").unwrap();
    ///
    /// let (z, o) = BigExponentFloat::generalized_pochhammer_rational_prec_ref_ref(&x, &y, 5);
    /// assert_eq!(z.to_string(), "-3.38");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = BigExponentFloat::generalized_pochhammer_rational_prec_ref_ref(&x, &y, 20);
    /// assert_eq!(z.to_string(), "-3.410515");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn generalized_pochhammer_rational_prec_ref_ref(
        x: &Rational,
        y: &Rational,
        prec: u64,
    ) -> (Self, Ordering) {
        generalized_pochhammer_rational_prec_round_helper(x, y, prec, Nearest)
    }
}
