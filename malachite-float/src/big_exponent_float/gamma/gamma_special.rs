// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

// The gamma function at the rational numbers whose denominators are 2, 3, 4, or 6, by means of pi,
// Gamma(1/4), and Gamma(1/3)

use crate::big_exponent_float::BigExponentFloat;
use crate::big_exponent_float::bracket::{
    Bracket, encl_div, encl_mul, encl_neg, floor_bracket, natural_encl, pi_encl, strict_bracket,
    ziv_loop_certified_from,
};
use core::cmp::{Ordering, max};
use core::iter::Product;
use core::mem::swap;
use malachite_base::num::arithmetic::traits::{Abs, DivRem, Parity, Pow};
use malachite_base::num::conversion::traits::{ExactFrom, IsInteger, RoundingFrom};
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::natural::Natural;
use malachite_q::Rational;

// Gamma(r/d), where 0 < r < d, d is 2, 3, 4, or 6, and r/d is in lowest terms. The formulas follow
// from the reflection formula and the duplication formula.
//
// This is equivalent to `gammaBaseEncl` and `gammaOneSixthEncl` from
// `AzBigExpFloat/GammaSpecial.lean`, Azurite, with correctly rounded constants.
fn gamma_base_encl(r: u64, d: u64, prec: u64) -> Bracket {
    let constant = |f: fn(u64, RoundingMode) -> (BigExponentFloat, Ordering)| {
        floor_bracket(f(prec, Floor).0, prec)
    };
    let double = |(lo, hi): Bracket| (lo << 1u32, hi << 1u32);
    let mul = |x: &Bracket, y: &Bracket| encl_mul(prec, x, y);
    let div = |x: &Bracket, y: &Bracket| encl_div(prec, x, y);
    match d {
        2 => constant(BigExponentFloat::sqrt_pi_prec_round),
        4 => {
            let g = constant(BigExponentFloat::gamma_one_quarter_prec_round);
            if r == 1 {
                g
            } else {
                let sqrt_2 = constant(BigExponentFloat::sqrt_2_prec_round);
                div(&mul(&pi_encl(prec), &sqrt_2), &g)
            }
        }
        _ => {
            let g = constant(BigExponentFloat::gamma_one_third_prec_round);
            if d == 3 && r == 1 {
                return g;
            }
            let sqrt_3 = constant(BigExponentFloat::sqrt_3_prec_round);
            if d == 3 {
                return div(&double(pi_encl(prec)), &mul(&sqrt_3, &g));
            }
            // Gamma(1/6)
            let g = div(
                &mul(&sqrt_3, &mul(&g, &g)),
                &mul(
                    &constant(BigExponentFloat::cbrt_2_prec_round),
                    &constant(BigExponentFloat::sqrt_pi_prec_round),
                ),
            );
            if r == 1 {
                g
            } else {
                div(&double(pi_encl(prec)), &g)
            }
        }
    }
}

// The greatest integer part of an argument for which the constants are used at precision `prec`.
// Beyond it, the product of the factors of the recurrence makes this method slower than the general
// one. This is based on rough timings (2027-01-01) at 53, 200, 1000, and 5000 bits.
//
// This replaces `gammaIntBound` from `AzBigExpFloat/GammaBracket.lean`, Azurite.
const fn gamma_special_bound(prec: u64) -> u64 {
    prec.saturating_mul(3).saturating_add(500)
}

// Gamma(x), or 1 / Gamma(x) if `recip` is set, where |x| = n/d is in lowest terms, d is 2, 3, 4, or
// 6, and x is positive if `pos` is set, rounded to `prec` bits with `rm`, which isn't `Exact`.
// `None` if |x| is so large that the general method is used instead. By the recurrence, if 0 < r <
// d,
//
// Gamma(q + r/d) = Gamma(r/d) * r(r + d)...(r + (q - 1)d) / d^q and
//
// Gamma(-q - r/d) = (-1)^(q + 1) * Gamma(1 - r/d) * d^(q + 1) / (r(r + d)...(r + qd)).
//
// These numbers are irrational, so Ziv's loop terminates.
//
// This is equivalent to `gammaSpecialFast?`, `gammaSpecialApprox`, `gammaSpecialEncl`, and
// `gammaAP` from `AzBigExpFloat/GammaSpecial.lean`, Azurite.
fn gamma_special(
    recip: bool,
    pos: bool,
    n: Natural,
    d: u64,
    prec: u64,
    rm: RoundingMode,
) -> Option<(BigExponentFloat, Ordering)> {
    let (q, r) = n.div_rem(Natural::from(d));
    if q > gamma_special_bound(prec) {
        return None;
    }
    let q = u64::exact_from(&q);
    let r = u64::exact_from(&r);
    let rising = |count| Natural::product((0..count).map(|i| r + i * d));
    let power = |exp| Natural::from(d).pow(exp);
    let (base_r, mut numerator, mut denominator) = if pos {
        (r, rising(q), power(q))
    } else {
        (d - r, power(q + 1), rising(q + 1))
    };
    let negative = !pos && q.even();
    if recip {
        swap(&mut numerator, &mut denominator);
    }
    Some(ziv_loop_certified_from(
        &|w| {
            let wp = w + 16;
            let base = gamma_base_encl(base_r, d, wp);
            let numerator = natural_encl(&numerator, wp);
            let denominator = natural_encl(&denominator, wp);
            let g = if recip {
                encl_div(wp, &numerator, &encl_mul(wp, &denominator, &base))
            } else {
                encl_div(wp, &encl_mul(wp, &numerator, &base), &denominator)
            };
            strict_bracket(Some(if negative { encl_neg(&g) } else { g }), w)
        },
        prec,
        rm,
        max(64, prec + 32),
    ))
}

// `gamma_special` for a finite nonzero `BigExponentFloat`. `None` if x isn't an odd multiple of 1/2
// or 1/4, or is too large.
pub(crate) fn gamma_special_float(
    recip: bool,
    x: &BigExponentFloat,
    prec: u64,
    rm: RoundingMode,
) -> Option<(BigExponentFloat, Ordering)> {
    if *x.get_exponent().unwrap() > 64u32 || x.is_integer() {
        return None;
    }
    let y = x.abs() << 2u32;
    if !y.is_integer() {
        return None;
    }
    let n = Natural::rounding_from(&y, Exact).0;
    let (n, d) = if n.even() { (n >> 1u32, 2) } else { (n, 4) };
    gamma_special(recip, *x > 0u32, n, d, prec, rm)
}

// `gamma_special` for a `Rational`. `None` if its denominator isn't 2, 3, 4, or 6, or it is too
// large.
pub(crate) fn gamma_special_rational(
    recip: bool,
    x: &Rational,
    prec: u64,
    rm: RoundingMode,
) -> Option<(BigExponentFloat, Ordering)> {
    let d = u64::try_from(x.denominator_ref()).ok()?;
    if matches!(d, 2 | 3 | 4 | 6) {
        gamma_special(recip, *x > 0u32, x.to_numerator(), d, prec, rm)
    } else {
        None
    }
}
