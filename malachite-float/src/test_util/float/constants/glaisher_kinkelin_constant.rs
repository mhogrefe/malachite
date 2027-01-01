// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::{BigExponentFloat, Float};
use malachite_base::num::arithmetic::traits::Square;
use malachite_base::num::basic::integers::PrimitiveInt;
use malachite_base::num::basic::traits::{One, Zero};
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::natural::Natural;
use malachite_nz::platform::Limb;
use malachite_q::Rational;
use malachite_q::rational::number_theory::bernoulli_number::bernoulli_numbers_prefix;
use std::cmp::Ordering::{self, *};

// A bound for the logarithm of the Glaisher-Kinkelin constant: a lower one if `rm` is `Floor`, and
// an upper one if it is `Ceiling`. It uses the formula
//
// ln(A) = ln(1^1 * 2^2 * ... * n^n) - (n^2 / 2 + n / 2 + 1/12) * ln(n) + n^2 / 4 + t_1 + t_2 + ...,
//
// where t_k = B_(2k + 2) / (2k(2k + 1)(2k + 2) * n^(2k)). `sum` is a bound for the sum of the t_k.
fn ln_bound(n: u64, sum: &Rational, prec: u64, rm: RoundingMode) -> BigExponentFloat {
    // n!, and the product of k! for k < n
    let bound = |rm| {
        let mut factorial = BigExponentFloat::ONE;
        let mut product = BigExponentFloat::ONE;
        for k in 1..=n {
            product.mul_prec_round_assign_ref(&factorial, prec, rm);
            factorial.mul_prec_round_assign(BigExponentFloat::from(k), prec, rm);
        }
        (factorial, product)
    };
    let ln_product = bound(rm)
        .0
        .pow_u_prec_round(n, prec, rm)
        .0
        .div_prec_round(bound(-rm).1, prec, rm)
        .0
        .ln_prec_round(prec, rm)
        .0;
    let coefficient = Rational::from_unsigneds(6 * n * n + 6 * n + 1, 12);
    let ln_n = BigExponentFloat::from(n).ln_prec_round(prec, -rm).0;
    let rest = Rational::from_unsigneds(n * n, 4) + sum;
    ln_product
        .sub_prec_round(
            BigExponentFloat::from_rational_prec_round(coefficient, prec, -rm)
                .0
                .mul_prec_round(ln_n, prec, -rm)
                .0,
            prec,
            rm,
        )
        .0
        .add_prec_round(
            BigExponentFloat::from_rational_prec_round(rest, prec, rm).0,
            prec,
            rm,
        )
        .0
}

pub fn glaisher_kinkelin_constant_prec_round_simple(
    prec: u64,
    rm: RoundingMode,
) -> (Float, Ordering) {
    let mut working_prec = prec + 10;
    let mut increment = Limb::WIDTH;
    loop {
        let terms = working_prec / 12 + 3;
        let n = terms << 3;
        let bernoulli_numbers = bernoulli_numbers_prefix((terms << 1) + 3);
        let n_squared = Natural::from(n).square();
        let mut power = Natural::ONE;
        let mut sum = Rational::ZERO;
        // The whole sum is between the last two partial sums.
        let mut bounds = [Rational::ZERO, Rational::ZERO];
        for k in 1..=terms {
            power *= &n_squared;
            let two_k = k << 1;
            let b = &bernoulli_numbers[usize::exact_from(two_k + 2)];
            let term =
                b / Rational::from(Natural::from(two_k * (two_k + 1) * (two_k + 2)) * &power);
            bounds[0] = sum.clone();
            sum += term;
            bounds[1] = sum.clone();
        }
        bounds.sort();
        let [lo, hi] = bounds;
        let bits = working_prec + (u64::from(n.ilog2()) << 2) + 16;
        let lo = ln_bound(n, &lo, bits, Floor)
            .exp_prec_round(working_prec, Floor)
            .0;
        let hi = ln_bound(n, &hi, bits, Ceiling)
            .exp_prec_round(working_prec, Ceiling)
            .0;
        let (lo, mut o_lo) = Float::from_big_exponent_float_prec_round(lo, prec, rm);
        let (hi, mut o_hi) = Float::from_big_exponent_float_prec_round(hi, prec, rm);
        if o_lo == Equal {
            o_lo = o_hi;
        }
        if o_hi == Equal {
            o_hi = o_lo;
        }
        if o_lo == o_hi && lo == hi {
            return (lo, o_lo);
        }
        working_prec += increment;
        increment = working_prec >> 1;
    }
}
