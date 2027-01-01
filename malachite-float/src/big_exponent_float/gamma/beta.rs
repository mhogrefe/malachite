// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::big_exponent_float::arithmetic::sum::sum_helper;
use crate::big_exponent_float::bracket::{
    BOUND_PREC, Bracket, cos_sin_encl, encl_add, encl_div, encl_exact, encl_mul, encl_neg,
    encl_sub, encl_widths, floor_bracket, lesser, pi_encl, rounding_possible, strict_bracket,
};
use crate::big_exponent_float::exponential::exp::power_of_2_integer;
use crate::big_exponent_float::gamma::digamma::digamma_helper;
use crate::big_exponent_float::gamma::gamma::{
    LnGammaState, gamma_argument_prec, gamma_exp_encl, gamma_ln_bits, ln_gamma_terms, ln_of_encl,
    stirling_mu_encl,
};
use crate::complex_big_exponent_float::arithmetic::sparse::{
    EXACT, SparseReal, common_value, lowest_bit,
};
use core::cmp::Ordering::{self, *};
use core::cmp::max;
use core::mem::swap;
use malachite_base::num::arithmetic::traits::{Parity, Pow, PowerOf2, Square};
use malachite_base::num::basic::traits::{Infinity, NaN, NegativeOne, One, OneHalf, Zero};
use malachite_base::num::conversion::traits::{ExactFrom, IsInteger, RoundingFrom, SaturatingFrom};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::num::number_theory::traits::{Factorial, Lcm};
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::integer::Integer;
use malachite_nz::natural::Natural;
use malachite_q::Rational;

// The beta function is B(a, b) = Gamma(a)Gamma(b) / Gamma(a + b). It is computed by Ziv's loop. The
// special values, and the bounds that Stirling's series needs, are those of Azurite's
// `AzBigExpFloat/Beta.lean` and the files that it is based on. The rest is different:
//
// - Both arguments are written with a common denominator, a = A / d and b = B / d, where A, B, and
//   d are `BigExponentFloat`s. This covers any combination of `BigExponentFloat`s and `Rational`s.
// - If an argument is negative, B(a, b) is written in terms of the beta function of two positive
//   numbers and the sines of pi * a, pi * b, and pi * (a + b). So nothing cancels close to the
//   zeros and the poles.
// - For large arguments, the logarithms of the gamma functions are combined, so that the working
//   precision depends on the size of ln B(a, b), and not on that of ln Gamma(a).
// - If an argument is tiny, or if one is huge and the other a positive integer, B(a, b) may be
//   extremely close to a number with few bits. In these cases it is rounded by means of its leading
//   term and a bound for the rest.
//
// Ziv's loop always ends, because B(a, b) is never a number with few bits, except for values that
// are found exactly:
//
// - If neither a nor b is an integer, B(a, b) is 0 if a + b is a nonpositive integer. If a + b is a
//   positive integer, it is a nonzero rational multiple of pi / sin(pi * a), and sin(pi * a) is
//   algebraic. Otherwise it is transcendental by Schneider's theorem.
// - If b is a positive integer n, B(a, n) = (n - 1)! / (a(a + 1)...(a + n - 1)). If n = 1, this is
//   a quotient. Let n > 1 and a = N / D in lowest terms. If B(a, n) is a dyadic rational M / 2^k,
//   then D = N = 1, or a = -1/2 and n = 2, or D >= 3 is odd, n <= 6, D^n divides M, and |N| <= 120
//   + 5D. This is `beta_int_dyadic_cases` from `Theory/Transcendental/BetaIntDyadic.lean`, Azurite.
//   So if B(a, n) has at most `prec` + 1 bits, N and D have at most about `prec` bits together, and
//   the value is covered by `BetaArguments::rational_value`.

// If n is at most this, B(a, n) is computed as a quotient, if a doesn't have too many bits.
const MAX_RATIONAL_N: u64 = 64;

// If the greater of two positive arguments has a larger exponent than this, the logarithms of the
// gamma functions are combined.
pub(crate) const LARGE_EXPONENT: u32 = 64;

// The arguments a / d and b / d. d is positive, and a and b are finite, not zero, and such that
// neither a / d nor b / d is a negative integer. `d` is `None` if it is 1.
pub(crate) struct BetaArguments {
    pub(crate) a: BigExponentFloat,
    pub(crate) b: BigExponentFloat,
    pub(crate) d: Option<BigExponentFloat>,
    pub(crate) a_is_integer: bool,
    pub(crate) b_is_integer: bool,
    // Whether a / d + b / d is a nonpositive integer
    pub(crate) is_zero: bool,
}

// ln|B|, given by B = (-1)^`is_negative` * `factor` * e^(+-`ln`), where the sign is negative if
// `is_reciprocal`.
pub(crate) struct BetaParts {
    pub(crate) is_negative: bool,
    pub(crate) is_reciprocal: bool,
    pub(crate) factor: Bracket,
    pub(crate) ln: Bracket,
}

// The sum of the terms, divided by d, or by 1 if there is no d. d is positive.
pub(crate) fn quotient_encl(
    terms: &[&BigExponentFloat],
    d: Option<&BigExponentFloat>,
    prec: u64,
) -> Bracket {
    let mut lo = sum_helper(terms.iter().copied(), prec, Floor).0;
    let mut hi = sum_helper(terms.iter().copied(), prec, Ceiling).0;
    if let Some(d) = d {
        lo.div_prec_round_assign_ref(d, prec, Floor);
        hi.div_prec_round_assign_ref(d, prec, Ceiling);
    }
    (lo, hi)
}

// mu(x), the rest of Stirling's formula (see `stirling_mu_encl`), with an error of about 2^-w, for
// an x that is so large that it needn't be shifted, where x < 2^e.
pub(crate) fn large_stirling_mu_encl(x: &Bracket, e: &Integer, w: u64, prec: u64) -> Bracket {
    let tolerance = power_of_2_integer(-Integer::from(w + 16));
    let terms = ln_gamma_terms(w, u64::saturating_from(e));
    stirling_mu_encl(prec, terms, x, &tolerance)
}

// ln(1 + x / y). If q is at most q_0 + d and at most q_0(1 + r), ln(1 + q) is at most ln(1 + q_0)
// plus the lesser of d and r.
pub(crate) fn ln_1_plus_quotient_encl(prec: u64, x: &Bracket, y: &Bracket) -> Bracket {
    let q = encl_div(prec, x, y);
    let (d, r) = encl_widths(&q);
    let (lo, mut hi) = floor_bracket(q.0.ln_1_plus_x_prec_round_ref(prec, Floor).0, prec);
    hi.add_prec_round_assign(lesser(d, r), prec, Ceiling);
    (lo, hi)
}

// Whether a + b is a nonpositive integer, where a and b are finite. The sum might have too many
// bits to be computed exactly. But if neither number is an integer, and the sum is, both have their
// lowest bits after the point at the same position, and the sum doesn't have more bits than both of
// them together.
//
// This is equivalent to `sumIsNonposInt` from `AzBigExpFloat/BetaBracket.lean`, Azurite.
fn sum_is_nonpositive_integer(a: &BigExponentFloat, b: &BigExponentFloat) -> bool {
    match (a.is_integer(), b.is_integer()) {
        (true, true) => *a <= -b,
        (true, false) | (false, true) => false,
        (false, false) => {
            let prec = a.get_prec().unwrap() + b.get_prec().unwrap() + 2;
            let (sum, o) = a.add_prec_ref_ref(b, prec);
            o == Equal && sum <= 0u32 && sum.is_integer()
        }
    }
}

impl BetaArguments {
    pub(crate) fn from_floats(a: BigExponentFloat, b: BigExponentFloat) -> Self {
        Self {
            a_is_integer: a.is_integer(),
            b_is_integer: b.is_integer(),
            is_zero: sum_is_nonpositive_integer(&a, &b),
            a,
            b,
            d: None,
        }
    }

    pub(crate) fn from_float_and_rational(a: BigExponentFloat, b: &Rational) -> Self {
        if let Ok(b) = BigExponentFloat::try_from(b) {
            return Self::from_floats(a, b);
        }
        // Now b is not a dyadic rational, so neither b nor the sum is an integer.
        let d = BigExponentFloat::from(b.denominator_ref());
        Self {
            a_is_integer: a.is_integer(),
            b_is_integer: false,
            is_zero: false,
            a: a * &d,
            b: BigExponentFloat::from(Integer::from_sign_and_abs_ref(*b > 0u32, b.numerator_ref())),
            d: Some(d),
        }
    }

    pub(crate) fn from_rationals(a: &Rational, b: &Rational) -> Self {
        let d = a.denominator_ref().lcm(b.denominator_ref());
        let d_rational = Rational::from(&d);
        let sum = a + b;
        Self {
            a: BigExponentFloat::from(Integer::exact_from(a * &d_rational)),
            b: BigExponentFloat::from(Integer::exact_from(b * d_rational)),
            d: (d != 1u32).then(|| BigExponentFloat::from(d)),
            a_is_integer: a.is_integer(),
            b_is_integer: b.is_integer(),
            is_zero: sum <= 0u32 && sum.is_integer(),
        }
    }

    pub(crate) fn d(&self) -> BigExponentFloat {
        self.d.clone().unwrap_or(BigExponentFloat::ONE)
    }

    // The sum of the terms divided by d
    pub(crate) fn quotient(&self, terms: &[&BigExponentFloat], prec: u64) -> Bracket {
        quotient_encl(terms, self.d.as_ref(), prec)
    }

    // An e such that |x / d| < 2^e, where x is not 0. |x / d| is at least 2^(e - 2).
    pub(crate) fn exponent(&self, x: &BigExponentFloat) -> Integer {
        let e = x.get_exponent().unwrap();
        if let Some(d) = &self.d {
            e - d.get_exponent().unwrap() + Integer::ONE
        } else {
            e.clone()
        }
    }

    // The arguments x and y, in both orders, and whether y / d is an integer
    const fn orders(&self) -> [(&BigExponentFloat, &BigExponentFloat, bool); 2] {
        [(&self.a, &self.b, self.b_is_integer), (&self.b, &self.a, self.a_is_integer)]
    }

    // If y / d is a positive integer that is at most `max`, that integer
    pub(crate) fn small_integer(
        &self,
        y: &BigExponentFloat,
        is_integer: bool,
        max: u64,
    ) -> Option<u64> {
        if !is_integer || *y < 0u32 || self.exponent(y) > 64u32 {
            return None;
        }
        let n = u64::exact_from(&Integer::exact_from(&if let Some(d) = &self.d {
            // The quotient is exact.
            y.div_prec_ref_ref(d, 64).0
        } else {
            y.clone()
        }));
        (n <= max).then_some(n)
    }

    // B(x, n), if one of the arguments is a small positive integer n, and the other one, x, doesn't
    // have too many bits:
    //
    // B(x, n) = (n - 1)! / (x(x + 1)...(x + n - 1)).
    //
    // This is equivalent to `betaSmallInt?` and `betaIntQuot` from `AzBigExpFloat/Beta.lean` and
    // `betaRatSmallInt?` from `AzBigExpFloat/BetaRat.lean`, Azurite.
    fn rational_value(&self, prec: u64, rm: RoundingMode) -> Option<(BigExponentFloat, Ordering)> {
        for (x, y, y_is_integer) in self.orders() {
            let Some(n) = self.small_integer(y, y_is_integer, MAX_RATIONAL_N) else {
                continue;
            };
            let d = self.d();
            if n == 1 {
                return Some(d.div_prec_round_val_ref(x, prec, rm));
            }
            let bits = max(self.exponent(x), Integer::ONE) - lowest_bit(x).min(Integer::ZERO)
                + Integer::from(d.get_prec().unwrap());
            if bits > (prec << 1) + 1024 {
                continue;
            }
            let numerator = (&d).pow(n) * BigExponentFloat::from(Natural::factorial(n - 1));
            let mut factor = x.clone();
            let mut denominator = x.clone();
            for _ in 1..n {
                factor += &d;
                denominator *= &factor;
            }
            return Some(numerator.div_prec_round(denominator, prec, rm));
        }
        None
    }

    // B(x, y), not yet rounded, if x and y are both so small that the first of these terms
    // determines how the result is rounded:
    //
    // B(x, y) = (x + y) / (xy) * (1 - qxy), where 1/2 < q < 4 if |x| and |y| are at most 1/16.
    //
    // For Gamma(1 + x)Gamma(1 + y) / Gamma(1 + x + y) = e^(-rxy), where r is the mean of the
    // trigamma function at the numbers 1 + s + t for s between 0 and x and t between 0 and y. It is
    // between 1 and 3.
    fn unrounded_if_both_tiny(&self, prec: u64) -> Option<BigExponentFloat> {
        let (e_a, e_b) = (self.exponent(&self.a), self.exponent(&self.b));
        if e_a > -4i32 || e_b > -4i32 || e_a + e_b > -Integer::from(prec + 8) {
            return None;
        }
        // With numerators, this is (a + b)(d^2 - qab) / (abd).
        let sparse = SparseReal::new;
        let d = self.d();
        let mut product = sparse(&self.a).mul(&sparse(&self.b), EXACT);
        let d_squared = sparse(&(&d).square());
        let mut sum = sparse(&self.a).add(&sparse(&self.b), EXACT);
        let q = [BigExponentFloat::ONE_HALF, const { BigExponentFloat::const_from_unsigned(4) }]
            .map(|q| d_squared.sub(&product.mul(&sparse(&q), EXACT), EXACT));
        if product.sign() == Some(Less) {
            product = product.neg();
            sum = sum.neg();
        }
        let denominator = product.mul(&sparse(&d), EXACT);
        common_value(q.map(|q| {
            sum.mul(&q, EXACT)
                .unrounded_quotient(&denominator, prec, EXACT)
        }))
    }

    // B(x, y), not yet rounded, if x is so small that the first of these terms determines how the
    // result is rounded:
    //
    // B(x, y) = 1 / x + c, where c is about psi(1) - psi(y).
    //
    // xB(x, y) = Gamma(1 + x)Gamma(y) / Gamma(x + y) = e^(xs), where s = psi(1 + t) - psi(y + t)
    // for a t between 0 and x, if there is no pole of psi between y and x + y. psi is increasing,
    // which gives an enclosure of s. And if |xs| <= 1, xs <= e^(xs) - 1 <= xs + (xs)^2, so c is
    // between s and s + xs^2.
    fn unrounded_if_tiny(
        &self,
        x: &BigExponentFloat,
        y: &BigExponentFloat,
        prec: u64,
    ) -> Option<BigExponentFloat> {
        let e = self.exponent(x);
        if e > -Integer::from(prec + 16) {
            return None;
        }
        // psi(1 + t) differs from psi(1) by at most 2t.
        let margin = power_of_2_integer(&e + Integer::ONE);
        let one = BigExponentFloat::ONE;
        let mut w = prec + 32;
        let s = loop {
            // Enclose the numbers between y and x + y. If they are not positive, no integer may be
            // between them. y / d has at most this many bits before the point, and is at least 1 /
            // d away from an integer (or its lowest bit is).
            let y_prec = w + if *y > 0u32 {
                BOUND_PREC
            } else {
                u64::saturating_from(&self.exponent(y))
                    + y.get_prec().unwrap()
                    + self.d.as_ref().map_or(0, |d| d.get_prec().unwrap() << 1)
            };
            let [y_0, y_1] = [self.quotient(&[y], y_prec), self.quotient(&[x, y], y_prec)];
            let (y_lo, y_hi) = if *x > 0u32 {
                (y_0.0, y_1.1)
            } else {
                (y_1.0, y_0.1)
            };
            if y_lo <= 0u32
                && (y_lo.is_integer()
                    || y_hi.is_integer()
                    || Integer::rounding_from(&y_lo, Floor).0
                        != Integer::rounding_from(&y_hi, Floor).0)
            {
                return None;
            }
            let s = encl_sub(
                w,
                &(
                    digamma_helper(&one, w, Floor)
                        .0
                        .sub_prec_round_val_ref(&margin, w, Floor)
                        .0,
                    digamma_helper(&one, w, Ceiling)
                        .0
                        .add_prec_round_val_ref(&margin, w, Ceiling)
                        .0,
                ),
                &(
                    digamma_helper(&y_lo, w, Floor).0,
                    digamma_helper(&y_hi, w, Ceiling).0,
                ),
            );
            // If y is close to 1, s is close to 0. Its sign is needed if 1 / x has few bits.
            if s.0 > 0u32 || s.1 < 0u32 {
                break s;
            }
            w <<= 1;
            if e > -Integer::from(w) {
                return None;
            }
        };
        let e_s = max(
            s.0.get_exponent().cloned().unwrap_or(Integer::ZERO),
            s.1.get_exponent().cloned().unwrap_or(Integer::ZERO),
        );
        if &e + &e_s > 0u32 {
            return None;
        }
        // |xs^2| < 2^(e + 2e_s)
        let error = power_of_2_integer(e + (e_s << 1u32));
        let c = if *x > 0u32 {
            (s.0, s.1.add_prec_round(error, w, Ceiling).0)
        } else {
            (s.0.sub_prec_round(error, w, Floor).0, s.1)
        };
        // With numerators, this is (d + xc) / x.
        let sparse = SparseReal::new;
        let d = sparse(&self.d());
        let x_sparse = sparse(x);
        let is_negative = *x < 0u32;
        let denominator = if is_negative {
            x_sparse.neg()
        } else {
            x_sparse.clone()
        };
        common_value([c.0, c.1].map(|c| {
            let numerator = d.add(&x_sparse.mul(&sparse(&c), EXACT), EXACT);
            if is_negative {
                numerator.neg()
            } else {
                numerator
            }
            .unrounded_quotient(&denominator, prec, EXACT)
        }))
    }

    // B(x, n), not yet rounded, where n is an integer and x is so large that the first of these
    // factors determines how the result is rounded:
    //
    // B(x, n) = (n - 1)! / x^n * (1 - c), where S / (2x) <= c <= S / x and S = n(n - 1) / 2.
    //
    // For if P is the product of the 1 + j / x for j < n, 1 + S / x <= P and 1 / P >= 1 - S / x.
    // And if S <= x, 1 / P <= 1 / (1 + S / x) <= 1 - S / (2x).
    //
    // A `Rational` can only be this large if it has many bits, so this is only for
    // `BigExponentFloat`s.
    fn unrounded_if_huge(
        &self,
        x: &BigExponentFloat,
        y: &BigExponentFloat,
        y_is_integer: bool,
        prec: u64,
    ) -> Option<BigExponentFloat> {
        if self.d.is_some() || *x < 0u32 || self.exponent(x) <= prec << 1 {
            return None;
        }
        // Otherwise (n - 1)! has more than `prec` + 1 bits, not counting trailing zeros, or x^n has
        // many bits, and the result is only close to a number with few bits by accident.
        let n = self.small_integer(y, y_is_integer, prec + 64)?;
        if n * x.get_prec().unwrap() > (prec << 2) + 1024 {
            return None;
        }
        let sparse = SparseReal::new;
        let factorial = sparse(&BigExponentFloat::from(Natural::factorial(n - 1)));
        let denominator = sparse(&x.pow(n + 1));
        // S / 2 and S
        let s = BigExponentFloat::from(Natural::from(n) * Natural::from(n - 1));
        common_value([&s >> 2u32, s >> 1u32].map(|s| {
            factorial
                .mul(&sparse(x).sub(&sparse(&s), EXACT), EXACT)
                .unrounded_quotient(&denominator, prec, EXACT)
        }))
    }

    // An enclosure of ln B(x, y) = ln Gamma(x) + ln Gamma(y) - ln Gamma(x + y), where x, y, and x +
    // y are given by the sums of the terms, divided by d, and x and y are positive. The error is
    // about 2^-w, or, if `is_estimate` is set and x or y is large, relative to the greatest term.
    //
    // If x >= y is large, let s = x + y. By Stirling's formula, with u = y / x,
    //
    // ln Gamma(x) - ln Gamma(s) = -y ln s - (x - 1/2) ln(1 + u) + y + mu(x) - mu(s),
    //
    // and if y is large too, ln Gamma(y) + y - y ln s = -y ln(1 + 1 / u) - ln(y) / 2 + ln(2 pi) / 2
    // + mu(y).
    fn ln_positive_encl<'a>(
        &self,
        x: &'a [&'a BigExponentFloat],
        y: &'a [&'a BigExponentFloat],
        s: &[&BigExponentFloat],
        w: u64,
        is_estimate: bool,
        state: &LnGammaState,
    ) -> Option<Bracket> {
        let (x, y) = if self.quotient(x, BOUND_PREC).0 >= self.quotient(y, BOUND_PREC).0 {
            (x, y)
        } else {
            (y, x)
        };
        let exponent = |x: &Bracket| x.1.get_exponent().unwrap().clone();
        let bounds = [x, y, s].map(|x| self.quotient(x, BOUND_PREC));
        let [e_x, e_y, e_s] = bounds.each_ref().map(exponent);
        let ln_gamma = |x: &[&BigExponentFloat], e: &Integer, w: u64| {
            let w = w + gamma_ln_bits(e) + 4;
            let prec = gamma_argument_prec(w) + if *e > 0u32 { u64::exact_from(e) } else { 0 };
            state.ln_gamma_bracket(&self.quotient(x, prec), e, w)
        };
        if e_x <= LARGE_EXPONENT {
            let ln_gamma_x = ln_gamma(x, &e_x, w)?;
            let ln_gamma_y = ln_gamma(y, &e_y, w)?;
            let ln_gamma_s = ln_gamma(s, &e_s, w)?;
            // The sums are not less precise than their terms.
            let prec = w + const { (LARGE_EXPONENT as u64) << 1 };
            return Some(encl_sub(
                prec,
                &encl_add(prec, &ln_gamma_x, &ln_gamma_y),
                &ln_gamma_s,
            ));
        }
        let mut prec = w + 32;
        if !is_estimate {
            // No term is much greater than y ln s.
            let size = &e_y + Integer::from(e_s.significant_bits());
            prec += u64::saturating_from(&size);
        }
        let [x, y_encl, s] = [x, y, s].map(|x| self.quotient(x, prec));
        let mu = |x: &Bracket, e: &Integer| large_stirling_mu_encl(x, e, w, prec);
        let half = encl_exact(BigExponentFloat::ONE_HALF);
        // (x - 1/2) ln(1 + u) + mu(s)
        let minus_sum = encl_add(
            prec,
            &encl_mul(
                prec,
                &encl_sub(prec, &x, &half),
                &ln_1_plus_quotient_encl(prec, &y_encl, &x),
            ),
            &mu(&s, &e_s),
        );
        let sum = mu(&x, &e_x);
        let (sum, minus_sum) = if e_y <= LARGE_EXPONENT {
            (
                encl_add(prec, &encl_add(prec, &sum, &y_encl), &ln_gamma(y, &e_y, w)?),
                encl_add(
                    prec,
                    &minus_sum,
                    &encl_mul(prec, &y_encl, &ln_of_encl(&s, prec)),
                ),
            )
        } else {
            // ln(2 pi / y) / 2
            let two_pi = floor_bracket(BigExponentFloat::tau_prec_round(prec, Floor).0, prec);
            let (lo, hi) = ln_of_encl(&encl_div(prec, &two_pi, &y_encl), prec);
            (
                encl_add(
                    prec,
                    &encl_add(prec, &sum, &(lo >> 1u32, hi >> 1u32)),
                    &mu(&y_encl, &e_y),
                ),
                encl_add(
                    prec,
                    &minus_sum,
                    &encl_mul(prec, &y_encl, &ln_1_plus_quotient_encl(prec, &x, &y_encl)),
                ),
            )
        };
        Some(encl_sub(prec, &sum, &minus_sum))
    }

    // |sin(pi * r / d)|, where |r / d| <= 3/4, and r is the sum of the terms and not 0. The error
    // is relative.
    pub(crate) fn abs_sin_pi(&self, terms: &[&BigExponentFloat], prec: u64) -> Option<Bracket> {
        let mut r = self.quotient(terms, prec);
        if r.1 <= 0u32 {
            r = encl_neg(&r);
        }
        let pi = pi_encl(prec);
        if r.1 <= 0.25f64 {
            let [_, s] = cos_sin_encl(prec, &encl_mul(prec, &r, &pi))?;
            Some(s)
        } else {
            // cos(pi * |1/2 - |r / d||)
            let half = encl_exact(BigExponentFloat::ONE_HALF);
            let mut r = encl_sub(prec, &half, &r);
            if r.1 <= 0u32 {
                r = encl_neg(&r);
            }
            if r.0 < 0u32 {
                r.0 = BigExponentFloat::ZERO;
            }
            let [c, _] = cos_sin_encl(prec, &encl_mul(prec, &r, &pi))?;
            Some(c)
        }
    }

    // An integer k nearest to x / d, and x - kd
    pub(crate) fn nearest_integer(&self, x: &BigExponentFloat) -> (Integer, BigExponentFloat) {
        let k = if let Some(d) = &self.d {
            // x and d are integers, except that a may be a `BigExponentFloat` times d.
            let q = x.div_prec_round_ref_ref(d, self.integer_prec(x), Floor).0;
            Integer::rounding_from(&q, Nearest).0
        } else {
            Integer::rounding_from(x, Nearest).0
        };
        let r = x - BigExponentFloat::from(&k) * self.d();
        (k, r)
    }

    // If r and s are the remainders of `nearest_integer`, a k that is -1, 0, or 1, and -kd, such
    // that |(r + s) / d - k| is not much greater than 1/2.
    pub(crate) fn sum_correction(
        &self,
        r: &BigExponentFloat,
        s: &BigExponentFloat,
    ) -> (Integer, BigExponentFloat) {
        let q = self.quotient(&[r, s], BOUND_PREC).0;
        if q > 0.5f64 {
            (Integer::ONE, -self.d())
        } else if q < -0.5f64 {
            (Integer::NEGATIVE_ONE, self.d())
        } else {
            (Integer::ZERO, BigExponentFloat::ZERO)
        }
    }

    // The parts of B(a, b) at the Ziv level `w`, or `None` if the enclosures are too wide.
    // `is_estimate` is as in `ln_positive_encl`. Let s = a + b.
    //
    // - If a < 0 < b and s > 0, B(a, b) = pi / (sin(pi * a) * b * B(1 - a, s)).
    // - If a < 0 < b and s < 0, B(a, b) = sin(pi * s) / sin(pi * a) * B(b, 1 - s).
    // - If a, b < 0, B(a, b) = pi * sin(pi * s) / (sin(pi * a) * sin(pi * b) * (1 - s) * B(1 - a, 1
    //   - b)).
    //
    // These follow from Gamma(x)Gamma(1 - x) = pi / sin(pi * x).
    pub(crate) fn parts(
        &self,
        w: u64,
        is_estimate: bool,
        state: &LnGammaState,
    ) -> Option<BetaParts> {
        let d = self.d();
        let (mut a, mut b) = (&self.a, &self.b);
        if *a > 0u32 {
            swap(&mut a, &mut b);
        }
        if *a > 0u32 {
            return Some(BetaParts {
                is_negative: false,
                is_reciprocal: false,
                factor: encl_exact(BigExponentFloat::ONE),
                ln: self.ln_positive_encl(&[a], &[b], &[a, b], w, is_estimate, state)?,
            });
        }
        // Now a is negative.
        let (minus_a, minus_b) = (-a, -b);
        let prec = w + 16;
        // The sign of sin(pi * x), given k and r
        let is_negative_sin = |k: &Integer, r: &BigExponentFloat| k.odd() != (*r < 0u32);
        let (k_a, r_a) = self.nearest_integer(a);
        let mut is_negative = is_negative_sin(&k_a, &r_a);
        let sin_a = self.abs_sin_pi(&[&r_a], prec)?;
        if *a > minus_b {
            // a + b > 0
            let b_encl = self.quotient(&[b], prec);
            return Some(BetaParts {
                is_negative,
                is_reciprocal: true,
                factor: encl_div(prec, &pi_encl(prec), &encl_mul(prec, &sin_a, &b_encl)),
                ln: self.ln_positive_encl(
                    &[&d, &minus_a],
                    &[a, b],
                    &[&d, b],
                    w,
                    is_estimate,
                    state,
                )?,
            });
        }
        // Now a + b is negative, and not an integer. The sum of the remainders is computed without
        // cancellation.
        let (k_b, r_b) = self.nearest_integer(b);
        let (shift, correction) = self.sum_correction(&r_a, &r_b);
        let k_s = &k_a + &k_b + shift;
        let r_s = [&r_a, &r_b, &correction];
        // The sign is correct because the sum is not 0.
        let sign = sum_helper(r_s.into_iter(), 1, Nearest).0;
        is_negative ^= is_negative_sin(&k_s, &sign);
        let sin_s = self.abs_sin_pi(&r_s, prec)?;
        if *b > 0u32 {
            return Some(BetaParts {
                is_negative,
                is_reciprocal: false,
                factor: encl_div(prec, &sin_s, &sin_a),
                ln: self.ln_positive_encl(
                    &[b],
                    &[&d, &minus_a, &minus_b],
                    &[&d, &minus_a],
                    w,
                    is_estimate,
                    state,
                )?,
            });
        }
        is_negative ^= is_negative_sin(&k_b, &r_b);
        let sin_b = self.abs_sin_pi(&[&r_b], prec)?;
        let one_minus_s = self.quotient(&[&d, &minus_a, &minus_b], prec);
        let two_d = &d << 1u32;
        Some(BetaParts {
            is_negative,
            is_reciprocal: true,
            factor: encl_div(
                prec,
                &encl_mul(prec, &pi_encl(prec), &sin_s),
                &encl_mul(prec, &encl_mul(prec, &sin_a, &sin_b), &one_minus_s),
            ),
            ln: self.ln_positive_encl(
                &[&d, &minus_a],
                &[&d, &minus_b],
                &[&two_d, &minus_a, &minus_b],
                w,
                is_estimate,
                state,
            )?,
        })
    }

    // Enough precision to find an integer nearest to x / d
    fn integer_prec(&self, x: &BigExponentFloat) -> u64 {
        u64::saturating_from(&self.exponent(x)) + BOUND_PREC
    }

    // A number that rounds to 0 or to the least positive `Float`, or that is too large for a
    // `Float`, like B(a, b), and has the same sign, if ln|B(a, b)| is so large that finding it
    // would take much time.
    fn out_of_float_range(&self, state: &LnGammaState) -> Option<BigExponentFloat> {
        if max(self.exponent(&self.a), self.exponent(&self.b)) <= 20u32 {
            return None;
        }
        let BetaParts {
            is_negative,
            is_reciprocal,
            factor,
            ln,
        } = self.parts(64, true, state)?;
        // For positive x and y, B(x, y) < 1 / x + 1 / y, so `ln` is not large unless it is
        // negative. e^(2^33) is about 2^(1.44 * 2^33), and the exponents of the factors of `factor`
        // are about 2^30 in absolute value.
        let e_factor = factor.0.get_exponent()?;
        if ln.1 >= -BigExponentFloat::power_of_2(33i64)
            || e_factor.unsigned_abs_ref().significant_bits() > 32
        {
            return None;
        }
        let x = BigExponentFloat::power_of_2(if is_reciprocal {
            1i64 << 31
        } else {
            -1i64 << 31
        });
        Some(if is_negative { -x } else { x })
    }

    fn encl(&self, w: u64, state: &LnGammaState) -> Option<Bracket> {
        let BetaParts {
            is_negative,
            is_reciprocal,
            factor,
            ln,
        } = self.parts(w, false, state)?;
        let y = encl_mul(w + 16, &factor, &gamma_exp_encl(is_reciprocal, ln, w)?);
        Some(if is_negative { encl_neg(&y) } else { y })
    }

    // B(a / d, b / d), rounded to `prec` bits with `rm`. If `for_float` is set, and the result is
    // far out of the range of `Float`, it is replaced by another number that is also out of range,
    // on the same side.
    pub(crate) fn beta(
        &self,
        prec: u64,
        rm: RoundingMode,
        for_float: bool,
    ) -> (BigExponentFloat, Ordering) {
        if self.is_zero {
            return (BigExponentFloat::ZERO, Equal);
        }
        if let Some(result) = self.rational_value(prec, rm) {
            return result;
        }
        assert_ne!(rm, Exact, "Inexact beta function");
        let unrounded = self.unrounded_if_both_tiny(prec).or_else(|| {
            self.orders().into_iter().find_map(|(x, y, y_is_integer)| {
                self.unrounded_if_tiny(x, y, prec)
                    .or_else(|| self.unrounded_if_huge(x, y, y_is_integer, prec))
            })
        });
        if let Some(y) = unrounded {
            return y.round_to_prec_round(prec, rm);
        }
        let state = LnGammaState::new(false);
        if for_float && let Some(y) = self.out_of_float_range(&state) {
            return y.round_to_prec_round(prec, rm);
        }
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
    // An enclosure of B(a, b) at the Ziv level `w`
    beta_bracket(a: &Rational, b: &Rational, w: u64) -> Option<Bracket> {
        BetaArguments::from_rationals(a, b).encl(w, &LnGammaState::new(false))
    }
}

// B(x, y), where NaN is the value at 0, at the negative integers, and at negative infinity. 0 has
// no sign that could tell on which side of the pole it is.
//
// This is equivalent to `betaPrecRound` from `AzBigExpFloat/Beta.lean`, Azurite, except that it has
// no fuel.
fn beta_prec_round_helper(
    x: &BigExponentFloat,
    y: &BigExponentFloat,
    prec: u64,
    rm: RoundingMode,
) -> (BigExponentFloat, Ordering) {
    assert_ne!(prec, 0);
    let is_pole = |x: &BigExponentFloat| {
        !x.is_finite() && *x != BigExponentFloat::INFINITY || *x <= 0u32 && x.is_integer()
    };
    if is_pole(x) || is_pole(y) {
        (BigExponentFloat::NAN, Equal)
    } else if !x.is_finite() || !y.is_finite() {
        // One of them is infinity, and the other one is infinity or not a nonpositive integer.
        (
            if *x > 0u32 && *y > 0u32 {
                BigExponentFloat::ZERO
            } else {
                BigExponentFloat::NAN
            },
            Equal,
        )
    } else {
        BetaArguments::from_floats(x.clone(), y.clone()).beta(prec, rm, false)
    }
}

// This is equivalent to `betaFloatRatPrecRound` from `AzBigExpFloat/BetaFloatRat.lean`, Azurite,
// except that it has no fuel.
fn beta_big_exponent_float_rational_prec_round_helper(
    x: &BigExponentFloat,
    y: &Rational,
    prec: u64,
    rm: RoundingMode,
) -> (BigExponentFloat, Ordering) {
    assert_ne!(prec, 0);
    if *x == BigExponentFloat::INFINITY && *y > 0u32 {
        (BigExponentFloat::ZERO, Equal)
    } else if !x.is_finite() || *x <= 0u32 && x.is_integer() || *y <= 0u32 && y.is_integer() {
        (BigExponentFloat::NAN, Equal)
    } else {
        BetaArguments::from_float_and_rational(x.clone(), y).beta(prec, rm, false)
    }
}

// This is equivalent to `betaRatPrecRound` from `AzBigExpFloat/BetaRat.lean`, Azurite, except that
// it has no fuel.
fn beta_rational_prec_round_helper(
    x: &Rational,
    y: &Rational,
    prec: u64,
    rm: RoundingMode,
) -> (BigExponentFloat, Ordering) {
    assert_ne!(prec, 0);
    if *x <= 0u32 && x.is_integer() || *y <= 0u32 && y.is_integer() {
        (BigExponentFloat::NAN, Equal)
    } else {
        BetaArguments::from_rationals(x, y).beta(prec, rm, false)
    }
}

impl BigExponentFloat {
    /// Computes the beta function $\mathrm{B}(x,y)$ of two [`BigExponentFloat`]s, rounding the
    /// result to the specified precision and with the specified rounding mode. Both
    /// [`BigExponentFloat`]s are taken by value. An [`Ordering`] is also returned, indicating
    /// whether the rounded value is less than, equal to, or greater than the exact value. Although
    /// `NaN`s are not comparable to any [`BigExponentFloat`], whenever this function returns a
    /// `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon|
    ///   < 2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p+1}$.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// The beta function is
    /// $$
    /// \mathrm{B}(x,y) = \frac{\Gamma(x)\Gamma(y)}{\Gamma(x+y)},
    /// $$
    /// where $\Gamma$ is the gamma function. It is symmetric, and if $x$ and $y$ are positive it is
    /// $\int_0^1 t^{x-1}(1-t)^{y-1}\,\mathrm{d}t$. The result is rounded only once.
    ///
    /// Special cases:
    /// - $f(\text{NaN},x,p,m)=f(x,\text{NaN},p,m)=f(-\infty,x,p,m)=f(x,-\infty,p,m)=\text{NaN}$
    /// - $f(\infty,x,p,m)=f(x,\infty,p,m)=0$ if $x>0$, and $\text{NaN}$ if $x\leq 0$
    /// - $f(0,x,p,m)=f(x,0,p,m)=\text{NaN}$
    /// - $f(x,y,p,m)=\text{NaN}$ if $x$ or $y$ is a negative integer
    /// - $f(x,y,p,m)=0$ if $x+y$ is a nonpositive integer and neither $x$ nor $y$ is an integer
    ///
    /// Warning: if both arguments are large, $\ln\mathrm{B}(x,y)$ is at least as large as the
    /// smaller one, so the working precision and the exponent of the result have at least as many
    /// bits as its exponent.
    ///
    /// The result is correctly rounded, and this function always terminates. If neither argument is
    /// an integer, the result is 0 or irrational; and if one is a positive integer, the cases where
    /// the result has few bits are found exactly.
    ///
    /// If you know you'll be using `Nearest`, consider using [`BigExponentFloat::beta_prec`]
    /// instead.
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
    /// let (z, o) = x.clone().beta_prec_round(y.clone(), 5, Floor);
    /// assert_eq!(z.to_string(), "-0.75");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x.clone().beta_prec_round(y.clone(), 20, Ceiling);
    /// assert_eq!(z.to_string(), "-0.7393055");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = x.beta_prec_round(y, 20, Nearest);
    /// assert_eq!(z.to_string(), "-0.73930645");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn beta_prec_round(self, other: Self, prec: u64, rm: RoundingMode) -> (Self, Ordering) {
        beta_prec_round_helper(&self, &other, prec, rm)
    }

    /// Computes the beta function $\mathrm{B}(x,y)$ of two [`BigExponentFloat`]s, rounding the
    /// result to the specified precision and with the specified rounding mode. The first
    /// [`BigExponentFloat`] is taken by value and the second by reference. An [`Ordering`] is also
    /// returned, indicating whether the rounded value is less than, equal to, or greater than the
    /// exact value. Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever this
    /// function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon|
    ///   < 2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p+1}$.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::beta_prec_round`] for the definition of the beta function and the
    /// special cases.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::beta_prec_val_ref`] instead.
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
    /// let (z, o) = x.clone().beta_prec_round_val_ref(&y, 5, Floor);
    /// assert_eq!(z.to_string(), "-0.75");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x.clone().beta_prec_round_val_ref(&y, 20, Ceiling);
    /// assert_eq!(z.to_string(), "-0.7393055");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = x.beta_prec_round_val_ref(&y, 20, Nearest);
    /// assert_eq!(z.to_string(), "-0.73930645");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn beta_prec_round_val_ref(
        self,
        other: &Self,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        beta_prec_round_helper(&self, other, prec, rm)
    }

    /// Computes the beta function $\mathrm{B}(x,y)$ of two [`BigExponentFloat`]s, rounding the
    /// result to the specified precision and with the specified rounding mode. The first
    /// [`BigExponentFloat`] is taken by reference and the second by value. An [`Ordering`] is also
    /// returned, indicating whether the rounded value is less than, equal to, or greater than the
    /// exact value. Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever this
    /// function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon|
    ///   < 2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p+1}$.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::beta_prec_round`] for the definition of the beta function and the
    /// special cases.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::beta_prec_ref_val`] instead.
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
    /// let (z, o) = x.beta_prec_round_ref_val(y.clone(), 5, Floor);
    /// assert_eq!(z.to_string(), "-0.75");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x.beta_prec_round_ref_val(y.clone(), 20, Ceiling);
    /// assert_eq!(z.to_string(), "-0.7393055");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = x.beta_prec_round_ref_val(y, 20, Nearest);
    /// assert_eq!(z.to_string(), "-0.73930645");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn beta_prec_round_ref_val(
        &self,
        other: Self,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        beta_prec_round_helper(self, &other, prec, rm)
    }

    /// Computes the beta function $\mathrm{B}(x,y)$ of two [`BigExponentFloat`]s, rounding the
    /// result to the specified precision and with the specified rounding mode. Both
    /// [`BigExponentFloat`]s are taken by reference. An [`Ordering`] is also returned, indicating
    /// whether the rounded value is less than, equal to, or greater than the exact value. Although
    /// `NaN`s are not comparable to any [`BigExponentFloat`], whenever this function returns a
    /// `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon|
    ///   < 2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p+1}$.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::beta_prec_round`] for the definition of the beta function and the
    /// special cases.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::beta_prec_ref_ref`] instead.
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
    /// let (z, o) = x.beta_prec_round_ref_ref(&y, 5, Floor);
    /// assert_eq!(z.to_string(), "-0.75");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x.beta_prec_round_ref_ref(&y, 20, Ceiling);
    /// assert_eq!(z.to_string(), "-0.7393055");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = x.beta_prec_round_ref_ref(&y, 20, Nearest);
    /// assert_eq!(z.to_string(), "-0.73930645");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn beta_prec_round_ref_ref(
        &self,
        other: &Self,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        beta_prec_round_helper(self, other, prec, rm)
    }

    /// Replaces a [`BigExponentFloat`] with the beta function $\mathrm{B}(x,y)$ of it and another
    /// [`BigExponentFloat`], rounding the result to the specified precision and with the specified
    /// rounding mode. The [`BigExponentFloat`] on the right-hand side is taken by value. An
    /// [`Ordering`] is returned, indicating whether the rounded value is less than, equal to, or
    /// greater than the exact value. Although `NaN`s are not comparable to any
    /// [`BigExponentFloat`], whenever this function sets the [`BigExponentFloat`] to `NaN` it also
    /// returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon|
    ///   < 2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p+1}$.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::beta_prec_round`] for the definition of the beta function and the
    /// special cases.
    ///
    /// If you know you'll be using `Nearest`, consider using [`BigExponentFloat::beta_prec_assign`]
    /// instead.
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
    /// assert_eq!(x.beta_prec_round_assign(y.clone(), 5, Floor), Less);
    /// assert_eq!(x.to_string(), "-0.75");
    ///
    /// let mut x = BigExponentFloat::from_str("0.75").unwrap();
    /// assert_eq!(x.beta_prec_round_assign(y.clone(), 20, Ceiling), Greater);
    /// assert_eq!(x.to_string(), "-0.7393055");
    ///
    /// let mut x = BigExponentFloat::from_str("0.75").unwrap();
    /// assert_eq!(x.beta_prec_round_assign(y, 20, Nearest), Less);
    /// assert_eq!(x.to_string(), "-0.73930645");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn beta_prec_round_assign(&mut self, other: Self, prec: u64, rm: RoundingMode) -> Ordering {
        let (z, o) = beta_prec_round_helper(self, &other, prec, rm);
        *self = z;
        o
    }

    /// Replaces a [`BigExponentFloat`] with the beta function $\mathrm{B}(x,y)$ of it and another
    /// [`BigExponentFloat`], rounding the result to the specified precision and with the specified
    /// rounding mode. The [`BigExponentFloat`] on the right-hand side is taken by reference. An
    /// [`Ordering`] is returned, indicating whether the rounded value is less than, equal to, or
    /// greater than the exact value. Although `NaN`s are not comparable to any
    /// [`BigExponentFloat`], whenever this function sets the [`BigExponentFloat`] to `NaN` it also
    /// returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon|
    ///   < 2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p+1}$.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::beta_prec_round`] for the definition of the beta function and the
    /// special cases.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::beta_prec_assign_ref`] instead.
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
    /// assert_eq!(x.beta_prec_round_assign_ref(&y, 5, Floor), Less);
    /// assert_eq!(x.to_string(), "-0.75");
    ///
    /// let mut x = BigExponentFloat::from_str("0.75").unwrap();
    /// assert_eq!(x.beta_prec_round_assign_ref(&y, 20, Ceiling), Greater);
    /// assert_eq!(x.to_string(), "-0.7393055");
    ///
    /// let mut x = BigExponentFloat::from_str("0.75").unwrap();
    /// assert_eq!(x.beta_prec_round_assign_ref(&y, 20, Nearest), Less);
    /// assert_eq!(x.to_string(), "-0.73930645");
    /// ```
    #[inline]
    pub fn beta_prec_round_assign_ref(
        &mut self,
        other: &Self,
        prec: u64,
        rm: RoundingMode,
    ) -> Ordering {
        let (z, o) = beta_prec_round_helper(self, other, prec, rm);
        *self = z;
        o
    }

    /// Computes the beta function $\mathrm{B}(x,y)$ of two [`BigExponentFloat`]s, rounding the
    /// result to the nearest value of the specified precision. Both [`BigExponentFloat`]s are taken
    /// by value. An [`Ordering`] is also returned, indicating whether the rounded value is less
    /// than, equal to, or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`BigExponentFloat`], whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p) = \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::beta_prec_round`] for the definition of the beta function and the
    /// special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::beta_prec_round`] instead.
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
    /// let (z, o) = x.clone().beta_prec(y.clone(), 5);
    /// assert_eq!(z.to_string(), "-0.75");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x.beta_prec(y, 20);
    /// assert_eq!(z.to_string(), "-0.73930645");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn beta_prec(self, other: Self, prec: u64) -> (Self, Ordering) {
        beta_prec_round_helper(&self, &other, prec, Nearest)
    }

    /// Computes the beta function $\mathrm{B}(x,y)$ of two [`BigExponentFloat`]s, rounding the
    /// result to the nearest value of the specified precision. The first [`BigExponentFloat`] is
    /// taken by value and the second by reference. An [`Ordering`] is also returned, indicating
    /// whether the rounded value is less than, equal to, or greater than the exact value. Although
    /// `NaN`s are not comparable to any [`BigExponentFloat`], whenever this function returns a
    /// `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p) = \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::beta_prec_round`] for the definition of the beta function and the
    /// special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::beta_prec_round_val_ref`] instead.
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
    /// let (z, o) = x.clone().beta_prec_val_ref(&y, 5);
    /// assert_eq!(z.to_string(), "-0.75");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x.beta_prec_val_ref(&y, 20);
    /// assert_eq!(z.to_string(), "-0.73930645");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn beta_prec_val_ref(self, other: &Self, prec: u64) -> (Self, Ordering) {
        beta_prec_round_helper(&self, other, prec, Nearest)
    }

    /// Computes the beta function $\mathrm{B}(x,y)$ of two [`BigExponentFloat`]s, rounding the
    /// result to the nearest value of the specified precision. The first [`BigExponentFloat`] is
    /// taken by reference and the second by value. An [`Ordering`] is also returned, indicating
    /// whether the rounded value is less than, equal to, or greater than the exact value. Although
    /// `NaN`s are not comparable to any [`BigExponentFloat`], whenever this function returns a
    /// `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p) = \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::beta_prec_round`] for the definition of the beta function and the
    /// special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::beta_prec_round_ref_val`] instead.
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
    /// let (z, o) = x.beta_prec_ref_val(y.clone(), 5);
    /// assert_eq!(z.to_string(), "-0.75");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x.beta_prec_ref_val(y, 20);
    /// assert_eq!(z.to_string(), "-0.73930645");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn beta_prec_ref_val(&self, other: Self, prec: u64) -> (Self, Ordering) {
        beta_prec_round_helper(self, &other, prec, Nearest)
    }

    /// Computes the beta function $\mathrm{B}(x,y)$ of two [`BigExponentFloat`]s, rounding the
    /// result to the nearest value of the specified precision. Both [`BigExponentFloat`]s are taken
    /// by reference. An [`Ordering`] is also returned, indicating whether the rounded value is less
    /// than, equal to, or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`BigExponentFloat`], whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p) = \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::beta_prec_round`] for the definition of the beta function and the
    /// special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::beta_prec_round_ref_ref`] instead.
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
    /// let (z, o) = x.beta_prec_ref_ref(&y, 5);
    /// assert_eq!(z.to_string(), "-0.75");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x.beta_prec_ref_ref(&y, 20);
    /// assert_eq!(z.to_string(), "-0.73930645");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn beta_prec_ref_ref(&self, other: &Self, prec: u64) -> (Self, Ordering) {
        beta_prec_round_helper(self, other, prec, Nearest)
    }

    /// Replaces a [`BigExponentFloat`] with the beta function $\mathrm{B}(x,y)$ of it and another
    /// [`BigExponentFloat`], rounding the result to the nearest value of the specified precision.
    /// The [`BigExponentFloat`] on the right-hand side is taken by value. An [`Ordering`] is
    /// returned, indicating whether the rounded value is less than, equal to, or greater than the
    /// exact value. Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever this
    /// function sets the [`BigExponentFloat`] to `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::beta_prec_round`] for the definition of the beta function and the
    /// special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::beta_prec_round_assign`] instead.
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
    /// assert_eq!(x.beta_prec_assign(y.clone(), 5), Less);
    /// assert_eq!(x.to_string(), "-0.75");
    ///
    /// let mut x = BigExponentFloat::from_str("0.75").unwrap();
    /// assert_eq!(x.beta_prec_assign(y, 20), Less);
    /// assert_eq!(x.to_string(), "-0.73930645");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn beta_prec_assign(&mut self, other: Self, prec: u64) -> Ordering {
        let (z, o) = beta_prec_round_helper(self, &other, prec, Nearest);
        *self = z;
        o
    }

    /// Replaces a [`BigExponentFloat`] with the beta function $\mathrm{B}(x,y)$ of it and another
    /// [`BigExponentFloat`], rounding the result to the nearest value of the specified precision.
    /// The [`BigExponentFloat`] on the right-hand side is taken by reference. An [`Ordering`] is
    /// returned, indicating whether the rounded value is less than, equal to, or greater than the
    /// exact value. Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever this
    /// function sets the [`BigExponentFloat`] to `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::beta_prec_round`] for the definition of the beta function and the
    /// special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::beta_prec_round_assign_ref`] instead.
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
    /// assert_eq!(x.beta_prec_assign_ref(&y, 5), Less);
    /// assert_eq!(x.to_string(), "-0.75");
    ///
    /// let mut x = BigExponentFloat::from_str("0.75").unwrap();
    /// assert_eq!(x.beta_prec_assign_ref(&y, 20), Less);
    /// assert_eq!(x.to_string(), "-0.73930645");
    /// ```
    #[inline]
    pub fn beta_prec_assign_ref(&mut self, other: &Self, prec: u64) -> Ordering {
        let (z, o) = beta_prec_round_helper(self, other, prec, Nearest);
        *self = z;
        o
    }

    /// Computes the beta function $\mathrm{B}(x,y)$ of two [`Rational`]s, rounding the result to
    /// the specified precision and with the specified rounding mode, and returning the result as a
    /// [`BigExponentFloat`]. Both [`Rational`]s are taken by value. An [`Ordering`] is also
    /// returned, indicating whether the rounded value is less than, equal to, or greater than the
    /// exact value. Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever this
    /// function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon|
    ///   < 2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p+1}$.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// The beta function is
    /// $$
    /// \mathrm{B}(x,y) = \frac{\Gamma(x)\Gamma(y)}{\Gamma(x+y)},
    /// $$
    /// where $\Gamma$ is the gamma function. It is symmetric, and if $x$ and $y$ are positive it is
    /// $\int_0^1 t^{x-1}(1-t)^{y-1}\,\mathrm{d}t$. The result is rounded only once.
    ///
    /// Special cases:
    /// - $f(0,x,p,m)=f(x,0,p,m)=\text{NaN}$
    /// - $f(x,y,p,m)=\text{NaN}$ if $x$ or $y$ is a negative integer
    /// - $f(x,y,p,m)=0$ if $x+y$ is a nonpositive integer and neither $x$ nor $y$ is an integer
    ///
    /// Warning: if both arguments are large, $\ln\mathrm{B}(x,y)$ is at least as large as the
    /// smaller one, so the working precision and the exponent of the result have at least as many
    /// bits as its exponent.
    ///
    /// The result is correctly rounded, and this function always terminates. If neither argument is
    /// an integer, the result is 0 or irrational; and if one is a positive integer, the cases where
    /// the result has few bits are found exactly.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::beta_rational_prec`] instead.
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
    /// let (z, o) = BigExponentFloat::beta_rational_prec_round(x.clone(), y.clone(), 5, Floor);
    /// assert_eq!(z.to_string(), "-0.781");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = BigExponentFloat::beta_rational_prec_round(x.clone(), y.clone(), 20, Ceiling);
    /// assert_eq!(z.to_string(), "-0.77972698");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = BigExponentFloat::beta_rational_prec_round(x, y, 20, Nearest);
    /// assert_eq!(z.to_string(), "-0.7797279");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn beta_rational_prec_round(
        x: Rational,
        y: Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        beta_rational_prec_round_helper(&x, &y, prec, rm)
    }

    /// Computes the beta function $\mathrm{B}(x,y)$ of two [`Rational`]s, rounding the result to
    /// the specified precision and with the specified rounding mode, and returning the result as a
    /// [`BigExponentFloat`]. The first [`Rational`] is taken by value and the second by reference.
    /// An [`Ordering`] is also returned, indicating whether the rounded value is less than, equal
    /// to, or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`BigExponentFloat`], whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon|
    ///   < 2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p+1}$.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::beta_rational_prec_round`] for the definition of the beta function
    /// and the special cases.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::beta_rational_prec_val_ref`] instead.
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
    /// let (z, o) = BigExponentFloat::beta_rational_prec_round_val_ref(x.clone(), &y, 5, Floor);
    /// assert_eq!(z.to_string(), "-0.781");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = BigExponentFloat::beta_rational_prec_round_val_ref(x.clone(), &y, 20, Ceiling);
    /// assert_eq!(z.to_string(), "-0.77972698");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = BigExponentFloat::beta_rational_prec_round_val_ref(x, &y, 20, Nearest);
    /// assert_eq!(z.to_string(), "-0.7797279");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn beta_rational_prec_round_val_ref(
        x: Rational,
        y: &Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        beta_rational_prec_round_helper(&x, y, prec, rm)
    }

    /// Computes the beta function $\mathrm{B}(x,y)$ of two [`Rational`]s, rounding the result to
    /// the specified precision and with the specified rounding mode, and returning the result as a
    /// [`BigExponentFloat`]. The first [`Rational`] is taken by reference and the second by value.
    /// An [`Ordering`] is also returned, indicating whether the rounded value is less than, equal
    /// to, or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`BigExponentFloat`], whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon|
    ///   < 2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p+1}$.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::beta_rational_prec_round`] for the definition of the beta function
    /// and the special cases.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::beta_rational_prec_ref_val`] instead.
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
    /// let (z, o) = BigExponentFloat::beta_rational_prec_round_ref_val(&x, y.clone(), 5, Floor);
    /// assert_eq!(z.to_string(), "-0.781");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = BigExponentFloat::beta_rational_prec_round_ref_val(&x, y.clone(), 20, Ceiling);
    /// assert_eq!(z.to_string(), "-0.77972698");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = BigExponentFloat::beta_rational_prec_round_ref_val(&x, y, 20, Nearest);
    /// assert_eq!(z.to_string(), "-0.7797279");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn beta_rational_prec_round_ref_val(
        x: &Rational,
        y: Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        beta_rational_prec_round_helper(x, &y, prec, rm)
    }

    /// Computes the beta function $\mathrm{B}(x,y)$ of two [`Rational`]s, rounding the result to
    /// the specified precision and with the specified rounding mode, and returning the result as a
    /// [`BigExponentFloat`]. Both [`Rational`]s are taken by reference. An [`Ordering`] is also
    /// returned, indicating whether the rounded value is less than, equal to, or greater than the
    /// exact value. Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever this
    /// function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon|
    ///   < 2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p+1}$.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::beta_rational_prec_round`] for the definition of the beta function
    /// and the special cases.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::beta_rational_prec_ref_ref`] instead.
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
    /// let (z, o) = BigExponentFloat::beta_rational_prec_round_ref_ref(&x, &y, 5, Floor);
    /// assert_eq!(z.to_string(), "-0.781");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = BigExponentFloat::beta_rational_prec_round_ref_ref(&x, &y, 20, Ceiling);
    /// assert_eq!(z.to_string(), "-0.77972698");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = BigExponentFloat::beta_rational_prec_round_ref_ref(&x, &y, 20, Nearest);
    /// assert_eq!(z.to_string(), "-0.7797279");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn beta_rational_prec_round_ref_ref(
        x: &Rational,
        y: &Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        beta_rational_prec_round_helper(x, y, prec, rm)
    }

    /// Computes the beta function $\mathrm{B}(x,y)$ of two [`Rational`]s, rounding the result to
    /// the nearest value of the specified precision, and returning the result as a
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
    /// f(x,y,p) = \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::beta_rational_prec_round`] for the definition of the beta function
    /// and the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::beta_rational_prec_round`] instead.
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
    /// let (z, o) = BigExponentFloat::beta_rational_prec(x.clone(), y.clone(), 5);
    /// assert_eq!(z.to_string(), "-0.781");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = BigExponentFloat::beta_rational_prec(x, y, 20);
    /// assert_eq!(z.to_string(), "-0.7797279");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn beta_rational_prec(x: Rational, y: Rational, prec: u64) -> (Self, Ordering) {
        beta_rational_prec_round_helper(&x, &y, prec, Nearest)
    }

    /// Computes the beta function $\mathrm{B}(x,y)$ of two [`Rational`]s, rounding the result to
    /// the nearest value of the specified precision, and returning the result as a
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
    /// f(x,y,p) = \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::beta_rational_prec_round`] for the definition of the beta function
    /// and the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::beta_rational_prec_round_val_ref`] instead.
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
    /// let (z, o) = BigExponentFloat::beta_rational_prec_val_ref(x.clone(), &y, 5);
    /// assert_eq!(z.to_string(), "-0.781");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = BigExponentFloat::beta_rational_prec_val_ref(x, &y, 20);
    /// assert_eq!(z.to_string(), "-0.7797279");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn beta_rational_prec_val_ref(x: Rational, y: &Rational, prec: u64) -> (Self, Ordering) {
        beta_rational_prec_round_helper(&x, y, prec, Nearest)
    }

    /// Computes the beta function $\mathrm{B}(x,y)$ of two [`Rational`]s, rounding the result to
    /// the nearest value of the specified precision, and returning the result as a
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
    /// f(x,y,p) = \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::beta_rational_prec_round`] for the definition of the beta function
    /// and the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::beta_rational_prec_round_ref_val`] instead.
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
    /// let (z, o) = BigExponentFloat::beta_rational_prec_ref_val(&x, y.clone(), 5);
    /// assert_eq!(z.to_string(), "-0.781");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = BigExponentFloat::beta_rational_prec_ref_val(&x, y, 20);
    /// assert_eq!(z.to_string(), "-0.7797279");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn beta_rational_prec_ref_val(x: &Rational, y: Rational, prec: u64) -> (Self, Ordering) {
        beta_rational_prec_round_helper(x, &y, prec, Nearest)
    }

    /// Computes the beta function $\mathrm{B}(x,y)$ of two [`Rational`]s, rounding the result to
    /// the nearest value of the specified precision, and returning the result as a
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
    /// f(x,y,p) = \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::beta_rational_prec_round`] for the definition of the beta function
    /// and the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::beta_rational_prec_round_ref_ref`] instead.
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
    /// let (z, o) = BigExponentFloat::beta_rational_prec_ref_ref(&x, &y, 5);
    /// assert_eq!(z.to_string(), "-0.781");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = BigExponentFloat::beta_rational_prec_ref_ref(&x, &y, 20);
    /// assert_eq!(z.to_string(), "-0.7797279");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn beta_rational_prec_ref_ref(x: &Rational, y: &Rational, prec: u64) -> (Self, Ordering) {
        beta_rational_prec_round_helper(x, y, prec, Nearest)
    }

    /// Computes the beta function $\mathrm{B}(x,y)$ of a [`BigExponentFloat`] and a [`Rational`],
    /// rounding the result to the specified precision and with the specified rounding mode. Both
    /// the [`BigExponentFloat`] and the [`Rational`] are taken by value. An [`Ordering`] is also
    /// returned, indicating whether the rounded value is less than, equal to, or greater than the
    /// exact value. Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever this
    /// function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon|
    ///   < 2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p+1}$.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// The beta function is
    /// $$
    /// \mathrm{B}(x,y) = \frac{\Gamma(x)\Gamma(y)}{\Gamma(x+y)},
    /// $$
    /// where $\Gamma$ is the gamma function. It is symmetric, and if $x$ and $y$ are positive it is
    /// $\int_0^1 t^{x-1}(1-t)^{y-1}\,\mathrm{d}t$. The result is rounded only once.
    ///
    /// Special cases:
    /// - $f(\text{NaN},x,p,m)=f(-\infty,x,p,m)=\text{NaN}$
    /// - $f(\infty,x,p,m)=0$ if $x>0$, and $\text{NaN}$ if $x\leq 0$
    /// - $f(0,x,p,m)=f(x,0,p,m)=\text{NaN}$
    /// - $f(x,y,p,m)=\text{NaN}$ if $x$ or $y$ is a negative integer
    /// - $f(x,y,p,m)=0$ if $x+y$ is a nonpositive integer and neither $x$ nor $y$ is an integer
    ///
    /// Warning: if both arguments are large, $\ln\mathrm{B}(x,y)$ is at least as large as the
    /// smaller one, so the working precision and the exponent of the result have at least as many
    /// bits as its exponent.
    ///
    /// The result is correctly rounded, and this function always terminates. If neither argument is
    /// an integer, the result is 0 or irrational; and if one is a positive integer, the cases where
    /// the result has few bits are found exactly.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::beta_big_exponent_float_rational_prec`] instead.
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
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = BigExponentFloat::from_str("0.75").unwrap();
    /// let y = Rational::from_str("-7/3").unwrap();
    ///
    /// let (z, o) = x
    ///     .clone()
    ///     .beta_big_exponent_float_rational_prec_round(y.clone(), 5, Floor);
    /// assert_eq!(z.to_string(), "-0.719");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x
    ///     .clone()
    ///     .beta_big_exponent_float_rational_prec_round(y.clone(), 20, Ceiling);
    /// assert_eq!(z.to_string(), "-0.69463062");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = x.beta_big_exponent_float_rational_prec_round(y, 20, Nearest);
    /// assert_eq!(z.to_string(), "-0.69463062");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn beta_big_exponent_float_rational_prec_round(
        self,
        other: Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        beta_big_exponent_float_rational_prec_round_helper(&self, &other, prec, rm)
    }

    /// Computes the beta function $\mathrm{B}(x,y)$ of a [`BigExponentFloat`] and a [`Rational`],
    /// rounding the result to the specified precision and with the specified rounding mode. The
    /// [`BigExponentFloat`] is taken by value and the [`Rational`] by reference. An [`Ordering`] is
    /// also returned, indicating whether the rounded value is less than, equal to, or greater than
    /// the exact value. Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever
    /// this function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon|
    ///   < 2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p+1}$.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::beta_big_exponent_float_rational_prec_round`] for the definition of
    /// the beta function and the special cases.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::beta_big_exponent_float_rational_prec_val_ref`] instead.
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
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = BigExponentFloat::from_str("0.75").unwrap();
    /// let y = Rational::from_str("-7/3").unwrap();
    ///
    /// let (z, o) = x
    ///     .clone()
    ///     .beta_big_exponent_float_rational_prec_round_val_ref(&y, 5, Floor);
    /// assert_eq!(z.to_string(), "-0.719");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x
    ///     .clone()
    ///     .beta_big_exponent_float_rational_prec_round_val_ref(&y, 20, Ceiling);
    /// assert_eq!(z.to_string(), "-0.69463062");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = x.beta_big_exponent_float_rational_prec_round_val_ref(&y, 20, Nearest);
    /// assert_eq!(z.to_string(), "-0.69463062");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn beta_big_exponent_float_rational_prec_round_val_ref(
        self,
        other: &Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        beta_big_exponent_float_rational_prec_round_helper(&self, other, prec, rm)
    }

    /// Computes the beta function $\mathrm{B}(x,y)$ of a [`BigExponentFloat`] and a [`Rational`],
    /// rounding the result to the specified precision and with the specified rounding mode. The
    /// [`BigExponentFloat`] is taken by reference and the [`Rational`] by value. An [`Ordering`] is
    /// also returned, indicating whether the rounded value is less than, equal to, or greater than
    /// the exact value. Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever
    /// this function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon|
    ///   < 2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p+1}$.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::beta_big_exponent_float_rational_prec_round`] for the definition of
    /// the beta function and the special cases.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::beta_big_exponent_float_rational_prec_ref_val`] instead.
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
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = BigExponentFloat::from_str("0.75").unwrap();
    /// let y = Rational::from_str("-7/3").unwrap();
    ///
    /// let (z, o) = x.beta_big_exponent_float_rational_prec_round_ref_val(y.clone(), 5, Floor);
    /// assert_eq!(z.to_string(), "-0.719");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x.beta_big_exponent_float_rational_prec_round_ref_val(y.clone(), 20, Ceiling);
    /// assert_eq!(z.to_string(), "-0.69463062");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = x.beta_big_exponent_float_rational_prec_round_ref_val(y, 20, Nearest);
    /// assert_eq!(z.to_string(), "-0.69463062");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn beta_big_exponent_float_rational_prec_round_ref_val(
        &self,
        other: Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        beta_big_exponent_float_rational_prec_round_helper(self, &other, prec, rm)
    }

    /// Computes the beta function $\mathrm{B}(x,y)$ of a [`BigExponentFloat`] and a [`Rational`],
    /// rounding the result to the specified precision and with the specified rounding mode. Both
    /// the [`BigExponentFloat`] and the [`Rational`] are taken by reference. An [`Ordering`] is
    /// also returned, indicating whether the rounded value is less than, equal to, or greater than
    /// the exact value. Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever
    /// this function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p,m) = \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon|
    ///   < 2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p+1}$.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::beta_big_exponent_float_rational_prec_round`] for the definition of
    /// the beta function and the special cases.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::beta_big_exponent_float_rational_prec_ref_ref`] instead.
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
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = BigExponentFloat::from_str("0.75").unwrap();
    /// let y = Rational::from_str("-7/3").unwrap();
    ///
    /// let (z, o) = x.beta_big_exponent_float_rational_prec_round_ref_ref(&y, 5, Floor);
    /// assert_eq!(z.to_string(), "-0.719");
    /// assert_eq!(o, Less);
    ///
    /// let (z, o) = x.beta_big_exponent_float_rational_prec_round_ref_ref(&y, 20, Ceiling);
    /// assert_eq!(z.to_string(), "-0.69463062");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = x.beta_big_exponent_float_rational_prec_round_ref_ref(&y, 20, Nearest);
    /// assert_eq!(z.to_string(), "-0.69463062");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn beta_big_exponent_float_rational_prec_round_ref_ref(
        &self,
        other: &Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        beta_big_exponent_float_rational_prec_round_helper(self, other, prec, rm)
    }

    /// Replaces a [`BigExponentFloat`] with the beta function $\mathrm{B}(x,y)$ of it and a
    /// [`Rational`], rounding the result to the specified precision and with the specified rounding
    /// mode. The [`Rational`] is taken by value. An [`Ordering`] is returned, indicating whether
    /// the rounded value is less than, equal to, or greater than the exact value. Although `NaN`s
    /// are not comparable to any [`BigExponentFloat`], whenever this function sets the
    /// [`BigExponentFloat`] to `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon|
    ///   < 2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p+1}$.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::beta_big_exponent_float_rational_prec_round`] for the definition of
    /// the beta function and the special cases.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::beta_big_exponent_float_rational_prec_assign`] instead.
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
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = Rational::from_str("-7/3").unwrap();
    ///
    /// let mut x = BigExponentFloat::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.beta_big_exponent_float_rational_prec_round_assign(y.clone(), 5, Floor),
    ///     Less
    /// );
    /// assert_eq!(x.to_string(), "-0.719");
    ///
    /// let mut x = BigExponentFloat::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.beta_big_exponent_float_rational_prec_round_assign(y.clone(), 20, Ceiling),
    ///     Greater
    /// );
    /// assert_eq!(x.to_string(), "-0.69463062");
    ///
    /// let mut x = BigExponentFloat::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.beta_big_exponent_float_rational_prec_round_assign(y, 20, Nearest),
    ///     Greater
    /// );
    /// assert_eq!(x.to_string(), "-0.69463062");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn beta_big_exponent_float_rational_prec_round_assign(
        &mut self,
        other: Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> Ordering {
        let (z, o) = beta_big_exponent_float_rational_prec_round_helper(self, &other, prec, rm);
        *self = z;
        o
    }

    /// Replaces a [`BigExponentFloat`] with the beta function $\mathrm{B}(x,y)$ of it and a
    /// [`Rational`], rounding the result to the specified precision and with the specified rounding
    /// mode. The [`Rational`] is taken by reference. An [`Ordering`] is returned, indicating
    /// whether the rounded value is less than, equal to, or greater than the exact value. Although
    /// `NaN`s are not comparable to any [`BigExponentFloat`], whenever this function sets the
    /// [`BigExponentFloat`] to `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon|
    ///   < 2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p+1}$.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::beta_big_exponent_float_rational_prec_round`] for the definition of
    /// the beta function and the special cases.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::beta_big_exponent_float_rational_prec_assign_ref`] instead.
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
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = Rational::from_str("-7/3").unwrap();
    ///
    /// let mut x = BigExponentFloat::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.beta_big_exponent_float_rational_prec_round_assign_ref(&y, 5, Floor),
    ///     Less
    /// );
    /// assert_eq!(x.to_string(), "-0.719");
    ///
    /// let mut x = BigExponentFloat::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.beta_big_exponent_float_rational_prec_round_assign_ref(&y, 20, Ceiling),
    ///     Greater
    /// );
    /// assert_eq!(x.to_string(), "-0.69463062");
    ///
    /// let mut x = BigExponentFloat::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.beta_big_exponent_float_rational_prec_round_assign_ref(&y, 20, Nearest),
    ///     Greater
    /// );
    /// assert_eq!(x.to_string(), "-0.69463062");
    /// ```
    #[inline]
    pub fn beta_big_exponent_float_rational_prec_round_assign_ref(
        &mut self,
        other: &Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> Ordering {
        let (z, o) = beta_big_exponent_float_rational_prec_round_helper(self, other, prec, rm);
        *self = z;
        o
    }

    /// Computes the beta function $\mathrm{B}(x,y)$ of a [`BigExponentFloat`] and a [`Rational`],
    /// rounding the result to the nearest value of the specified precision. Both the
    /// [`BigExponentFloat`] and the [`Rational`] are taken by value. An [`Ordering`] is also
    /// returned, indicating whether the rounded value is less than, equal to, or greater than the
    /// exact value. Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever this
    /// function returns a `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p) = \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::beta_big_exponent_float_rational_prec_round`] for the definition of
    /// the beta function and the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::beta_big_exponent_float_rational_prec_round`] instead.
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
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = BigExponentFloat::from_str("0.75").unwrap();
    /// let y = Rational::from_str("-7/3").unwrap();
    ///
    /// let (z, o) = x
    ///     .clone()
    ///     .beta_big_exponent_float_rational_prec(y.clone(), 5);
    /// assert_eq!(z.to_string(), "-0.688");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = x.beta_big_exponent_float_rational_prec(y, 20);
    /// assert_eq!(z.to_string(), "-0.69463062");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn beta_big_exponent_float_rational_prec(
        self,
        other: Rational,
        prec: u64,
    ) -> (Self, Ordering) {
        beta_big_exponent_float_rational_prec_round_helper(&self, &other, prec, Nearest)
    }

    /// Computes the beta function $\mathrm{B}(x,y)$ of a [`BigExponentFloat`] and a [`Rational`],
    /// rounding the result to the nearest value of the specified precision. The
    /// [`BigExponentFloat`] is taken by value and the [`Rational`] by reference. An [`Ordering`] is
    /// also returned, indicating whether the rounded value is less than, equal to, or greater than
    /// the exact value. Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever
    /// this function returns a `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p) = \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::beta_big_exponent_float_rational_prec_round`] for the definition of
    /// the beta function and the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::beta_big_exponent_float_rational_prec_round_val_ref`] instead.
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
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = BigExponentFloat::from_str("0.75").unwrap();
    /// let y = Rational::from_str("-7/3").unwrap();
    ///
    /// let (z, o) = x
    ///     .clone()
    ///     .beta_big_exponent_float_rational_prec_val_ref(&y, 5);
    /// assert_eq!(z.to_string(), "-0.688");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = x.beta_big_exponent_float_rational_prec_val_ref(&y, 20);
    /// assert_eq!(z.to_string(), "-0.69463062");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn beta_big_exponent_float_rational_prec_val_ref(
        self,
        other: &Rational,
        prec: u64,
    ) -> (Self, Ordering) {
        beta_big_exponent_float_rational_prec_round_helper(&self, other, prec, Nearest)
    }

    /// Computes the beta function $\mathrm{B}(x,y)$ of a [`BigExponentFloat`] and a [`Rational`],
    /// rounding the result to the nearest value of the specified precision. The
    /// [`BigExponentFloat`] is taken by reference and the [`Rational`] by value. An [`Ordering`] is
    /// also returned, indicating whether the rounded value is less than, equal to, or greater than
    /// the exact value. Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever
    /// this function returns a `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p) = \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::beta_big_exponent_float_rational_prec_round`] for the definition of
    /// the beta function and the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::beta_big_exponent_float_rational_prec_round_ref_val`] instead.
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
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = BigExponentFloat::from_str("0.75").unwrap();
    /// let y = Rational::from_str("-7/3").unwrap();
    ///
    /// let (z, o) = x.beta_big_exponent_float_rational_prec_ref_val(y.clone(), 5);
    /// assert_eq!(z.to_string(), "-0.688");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = x.beta_big_exponent_float_rational_prec_ref_val(y, 20);
    /// assert_eq!(z.to_string(), "-0.69463062");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn beta_big_exponent_float_rational_prec_ref_val(
        &self,
        other: Rational,
        prec: u64,
    ) -> (Self, Ordering) {
        beta_big_exponent_float_rational_prec_round_helper(self, &other, prec, Nearest)
    }

    /// Computes the beta function $\mathrm{B}(x,y)$ of a [`BigExponentFloat`] and a [`Rational`],
    /// rounding the result to the nearest value of the specified precision. Both the
    /// [`BigExponentFloat`] and the [`Rational`] are taken by reference. An [`Ordering`] is also
    /// returned, indicating whether the rounded value is less than, equal to, or greater than the
    /// exact value. Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever this
    /// function returns a `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p) = \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::beta_big_exponent_float_rational_prec_round`] for the definition of
    /// the beta function and the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::beta_big_exponent_float_rational_prec_round_ref_ref`] instead.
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
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = BigExponentFloat::from_str("0.75").unwrap();
    /// let y = Rational::from_str("-7/3").unwrap();
    ///
    /// let (z, o) = x.beta_big_exponent_float_rational_prec_ref_ref(&y, 5);
    /// assert_eq!(z.to_string(), "-0.688");
    /// assert_eq!(o, Greater);
    ///
    /// let (z, o) = x.beta_big_exponent_float_rational_prec_ref_ref(&y, 20);
    /// assert_eq!(z.to_string(), "-0.69463062");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn beta_big_exponent_float_rational_prec_ref_ref(
        &self,
        other: &Rational,
        prec: u64,
    ) -> (Self, Ordering) {
        beta_big_exponent_float_rational_prec_round_helper(self, other, prec, Nearest)
    }

    /// Replaces a [`BigExponentFloat`] with the beta function $\mathrm{B}(x,y)$ of it and a
    /// [`Rational`], rounding the result to the nearest value of the specified precision. The
    /// [`Rational`] is taken by value. An [`Ordering`] is returned, indicating whether the rounded
    /// value is less than, equal to, or greater than the exact value. Although `NaN`s are not
    /// comparable to any [`BigExponentFloat`], whenever this function sets the [`BigExponentFloat`]
    /// to `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::beta_big_exponent_float_rational_prec_round`] for the definition of
    /// the beta function and the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::beta_big_exponent_float_rational_prec_round_assign`] instead.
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
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = Rational::from_str("-7/3").unwrap();
    ///
    /// let mut x = BigExponentFloat::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.beta_big_exponent_float_rational_prec_assign(y.clone(), 5),
    ///     Greater
    /// );
    /// assert_eq!(x.to_string(), "-0.688");
    ///
    /// let mut x = BigExponentFloat::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.beta_big_exponent_float_rational_prec_assign(y, 20),
    ///     Greater
    /// );
    /// assert_eq!(x.to_string(), "-0.69463062");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn beta_big_exponent_float_rational_prec_assign(
        &mut self,
        other: Rational,
        prec: u64,
    ) -> Ordering {
        let (z, o) =
            beta_big_exponent_float_rational_prec_round_helper(self, &other, prec, Nearest);
        *self = z;
        o
    }

    /// Replaces a [`BigExponentFloat`] with the beta function $\mathrm{B}(x,y)$ of it and a
    /// [`Rational`], rounding the result to the nearest value of the specified precision. The
    /// [`Rational`] is taken by reference. An [`Ordering`] is returned, indicating whether the
    /// rounded value is less than, equal to, or greater than the exact value. Although `NaN`s are
    /// not comparable to any [`BigExponentFloat`], whenever this function sets the
    /// [`BigExponentFloat`] to `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets \mathrm{B}(x,y)+\varepsilon.
    /// $$
    /// - If $\mathrm{B}(x,y)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed
    ///   to be 0.
    /// - If $\mathrm{B}(x,y)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\mathrm{B}(x,y)|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::beta_big_exponent_float_rational_prec_round`] for the definition of
    /// the beta function and the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::beta_big_exponent_float_rational_prec_round_assign_ref`] instead.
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
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = Rational::from_str("-7/3").unwrap();
    ///
    /// let mut x = BigExponentFloat::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.beta_big_exponent_float_rational_prec_assign_ref(&y, 5),
    ///     Greater
    /// );
    /// assert_eq!(x.to_string(), "-0.688");
    ///
    /// let mut x = BigExponentFloat::from_str("0.75").unwrap();
    /// assert_eq!(
    ///     x.beta_big_exponent_float_rational_prec_assign_ref(&y, 20),
    ///     Greater
    /// );
    /// assert_eq!(x.to_string(), "-0.69463062");
    /// ```
    #[inline]
    pub fn beta_big_exponent_float_rational_prec_assign_ref(
        &mut self,
        other: &Rational,
        prec: u64,
    ) -> Ordering {
        let (z, o) = beta_big_exponent_float_rational_prec_round_helper(self, other, prec, Nearest);
        *self = z;
        o
    }
}
