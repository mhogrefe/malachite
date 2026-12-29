// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::cmp::Ordering::{self, *};
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_q::Rational;
use rug::float::{Round, Special};

// Computes u^x - 1 for u > 1, if it is irrational, rounded to `prec` with mode `rm`. `product`
// multiplies x by a number, rounding with a given mode.
//
// u^x - 1 = e^(x ln(u)) - 1 is bracketed between two numbers, whose precision is increased until
// they round in the same way.
fn rug_unsigned_pow_x_minus_1_helper<F: Fn(&rug::Float, Round) -> rug::Float>(
    u: u64,
    positive: bool,
    prec: u64,
    rm: Round,
    product: F,
) -> (rug::Float, Ordering) {
    let prec = u32::exact_from(prec);
    let mut max_finite = rug::Float::with_val(prec, Special::Infinity);
    max_finite.next_down();
    let mut working_prec = prec + 64;
    loop {
        let ln = |rm| {
            rug::Float::with_val_round(working_prec, rug::Float::with_val(64, u).ln_ref(), rm).0
        };
        let (mut ln_lo, mut ln_hi) = (ln(Round::Down), ln(Round::Up));
        if !positive {
            core::mem::swap(&mut ln_lo, &mut ln_hi);
        }
        let bound = |ln: &rug::Float, bound_rm| {
            let t = product(ln, bound_rm);
            rug::Float::with_val_round(working_prec, t.exp_m1_ref(), bound_rm).0
        };
        let (lo, hi) = (bound(&ln_lo, Round::Down), bound(&ln_hi, Round::Up));
        let (y_lo, o_lo) = rug::Float::with_val_round(prec, &lo, rm);
        let (y_hi, o_hi) = rug::Float::with_val_round(prec, &hi, rm);
        if hi.is_infinite() {
            // The upper bound may overflow at any precision.
            if y_lo.is_infinite() {
                return (y_lo, Greater);
            } else if y_lo == max_finite {
                return (y_lo, Less);
            }
        } else if y_lo == y_hi && o_lo == o_hi {
            return (y_lo, o_lo);
        }
        working_prec <<= 1;
    }
}

// Computes u^x - 1 for u > 1, if it is irrational, rounded to `prec` with mode `rm`.
pub fn rug_unsigned_pow_x_minus_1_prec_round(
    u: u64,
    x: &rug::Float,
    prec: u64,
    rm: Round,
) -> (rug::Float, Ordering) {
    rug_unsigned_pow_x_minus_1_helper(u, x.is_sign_positive(), prec, rm, |ln, rm| {
        rug::Float::with_val_round(ln.prec(), ln * x, rm).0
    })
}

// Computes u^x - 1 for u > 1, if it is irrational, rounded to `prec` with mode `rm`. This is not
// valid if |x| < 2^MIN_EXPONENT.
pub fn rug_unsigned_pow_x_minus_1_rational_prec_round(
    u: u64,
    x: &Rational,
    prec: u64,
    rm: Round,
) -> (rug::Float, Ordering) {
    let rug_x = rug::Rational::exact_from(x);
    rug_unsigned_pow_x_minus_1_helper(u, *x > 0u32, prec, rm, |ln, rm| {
        rug::Float::with_val_round(ln.prec(), ln * &rug_x, rm).0
    })
}
