// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::big_exponent_float::bracket::{
    Bracket, cos_sin_encl, encl_add, encl_div, encl_exact, encl_mul, encl_sub, encl_widen, greater,
    pi_encl,
};
use crate::big_exponent_float::exponential::exp::power_of_2_integer;
use crate::big_exponent_float::gamma::gamma::{
    LnGammaState, ln_gamma_shift_threshold, ln_gamma_terms, ln_of_encl,
};
use core::cmp::Ordering::*;
use malachite_base::num::arithmetic::traits::Parity;
use malachite_base::num::basic::traits::{One, Zero};
use malachite_base::num::conversion::traits::RoundingFrom;
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::rounding_modes::RoundingMode::*;
use malachite_nz::integer::Integer;

// Whether the derivative of the gamma function at x, which is finite, nonzero, and not a negative
// integer, is negative.
//
// The derivative is Gamma(x)psi(x), where psi is the digamma function, which has a single positive
// zero, close to 1.46. If y > 0,
//
// psi(y) = ln y - 1 / (2y) - a_1 / y^2 + 3a_2 / y^4 - 5a_3 / y^6 + ...,
//
// where the a_k are the coefficients of Stirling's series, and the remainder is between 0 and the
// first term that is left out. This is the derivative of Stirling's series for ln Gamma(y). The
// argument is increased by psi(y) = psi(y + 1) - 1 / y, and if x < 0, psi(x) = psi(1 - x) - pi
// cot(pi x).
//
// It isn't known whether psi(x) can be 0 if x is a `BigExponentFloat`. If there were such an x,
// this would not terminate.
pub(crate) fn is_gamma_decreasing(x: &BigExponentFloat) -> bool {
    let is_positive = *x > 0u32;
    if is_positive {
        if *x < 1.4375f64 {
            return true;
        } else if *x > 1.5f64 {
            return false;
        }
    }
    let state = LnGammaState::new(false);
    let gamma_is_negative = !is_positive && Integer::rounding_from(x, Floor).0.odd();
    let mut w = 32;
    loop {
        let sign = digamma_encl(x, w, &state).and_then(|(lo, hi)| {
            if lo > 0u32 {
                Some(Greater)
            } else if hi < 0u32 {
                Some(Less)
            } else {
                None
            }
        });
        if let Some(o) = sign {
            return (o == Less) != gamma_is_negative;
        }
        w <<= 1;
    }
}

fn digamma_encl(x: &BigExponentFloat, w: u64, state: &LnGammaState) -> Option<Bracket> {
    let threshold = ln_gamma_shift_threshold(w, w);
    let prec = w + 32;
    let is_positive = *x > 0u32;
    let one = encl_exact(BigExponentFloat::ONE);
    let y = if is_positive {
        encl_exact(x.clone())
    } else {
        encl_sub(prec, &one, &encl_exact(x.clone()))
    };
    let shift = if y.0 >= threshold {
        0
    } else {
        threshold - u64::rounding_from(&y.0, Floor).0
    };
    let mut sum = (BigExponentFloat::ZERO, BigExponentFloat::ZERO);
    for i in 0..shift {
        let y = encl_add(prec, &y, &encl_exact(BigExponentFloat::from(i)));
        sum = encl_sub(prec, &sum, &encl_div(prec, &one, &y));
    }
    let y = encl_add(prec, &y, &encl_exact(BigExponentFloat::from(shift)));
    let inverse = encl_div(prec, &one, &y);
    sum = encl_add(prec, &sum, &ln_of_encl(&y, prec));
    sum = encl_sub(prec, &sum, &(&inverse.0 >> 1u32, &inverse.1 >> 1u32));
    let inverse_square = encl_mul(prec, &inverse, &inverse);
    let tolerance = power_of_2_integer(-Integer::from(w));
    let mut p = inverse_square.clone();
    let terms = ln_gamma_terms(w, threshold.significant_bits());
    let mut k = 1u64;
    loop {
        let odd = encl_exact(BigExponentFloat::from((k << 1) - 1));
        let term = encl_mul(
            prec,
            &encl_mul(prec, &state.stirling_coefficient(k, prec), &odd),
            &p,
        );
        if k >= terms || term.1 <= tolerance {
            sum = encl_widen(prec, &sum, &term.1);
            break;
        }
        sum = if k.odd() {
            encl_sub(prec, &sum, &term)
        } else {
            encl_add(prec, &sum, &term)
        };
        p = encl_mul(prec, &p, &inverse_square);
        k += 1;
    }
    if !is_positive {
        // With an integer k nearest to x and r = x - k, cot(pi x) = cot(pi r).
        let r = x - BigExponentFloat::from(Integer::rounding_from(x, Nearest).0);
        let is_negative = r < 0u32;
        let r = if is_negative { -r } else { r };
        let pi = pi_encl(prec);
        let y = encl_mul(prec, &encl_exact(r), &pi);
        let [mut c, s] = if y.1 <= 1u32 {
            cos_sin_encl(prec, &y)?
        } else {
            // cos y = sin(pi / 2 - y)
            let half_pi = (&pi.0 >> 1u32, &pi.1 >> 1u32);
            let [s, c] = cos_sin_encl(prec, &encl_sub(prec, &half_pi, &y))?;
            [c, s]
        };
        c = encl_mul(prec, &(greater(c.0, BigExponentFloat::ZERO), c.1), &pi);
        let cot = encl_div(prec, &c, &s);
        sum = if is_negative {
            encl_add(prec, &sum, &cot)
        } else {
            encl_sub(prec, &sum, &cot)
        };
    }
    Some(sum)
}
