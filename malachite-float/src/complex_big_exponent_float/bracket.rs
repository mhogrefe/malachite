// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

// Enclosures of complex numbers by pairs of enclosures of real numbers

use crate::big_exponent_float::BigExponentFloat;
use crate::big_exponent_float::bracket::{
    Bracket, encl_add, encl_div_signed, encl_mul_signed, encl_neg, encl_square_signed, encl_sub,
};
use crate::complex_big_exponent_float::rounding::beside;
use core::cmp::Ordering::*;
use malachite_base::fail_on_untested_path;
use malachite_base::rounding_modes::RoundingMode::*;

// The enclosures of the real and imaginary parts
pub(crate) type ComplexBracket = [Bracket; 2];

pub(crate) fn complex_encl_mul(
    prec: u64,
    [a, b]: &ComplexBracket,
    [c, d]: &ComplexBracket,
) -> ComplexBracket {
    [
        encl_sub(
            prec,
            &encl_mul_signed(prec, a, c),
            &encl_mul_signed(prec, b, d),
        ),
        encl_add(
            prec,
            &encl_mul_signed(prec, a, d),
            &encl_mul_signed(prec, b, c),
        ),
    ]
}

pub(crate) fn complex_encl_conjugate([a, b]: ComplexBracket) -> ComplexBracket {
    let b = encl_neg(&b);
    [a, b]
}

pub(crate) fn complex_encl_abs_squared(prec: u64, [a, b]: &ComplexBracket) -> Bracket {
    encl_add(
        prec,
        &encl_square_signed(prec, a),
        &encl_square_signed(prec, b),
    )
}

// The quotient, or `None` if the divisor isn't known to be nonzero.
pub(crate) fn complex_encl_div(
    prec: u64,
    x: &ComplexBracket,
    y: ComplexBracket,
) -> Option<ComplexBracket> {
    let d = complex_encl_abs_squared(prec, &y);
    if d.0 == 0u32 {
        // The enclosures of the divisors have relative widths that are far smaller than 1.
        fail_on_untested_path("complex_encl_div, divisor may be zero");
        return None;
    }
    Some(
        complex_encl_mul(prec, x, &complex_encl_conjugate(y))
            .map(|q| encl_div_signed(prec, &q, &d)),
    )
}

// A number that rounds to `prec` bits, with any rounding mode, in the same way as every number in
// the enclosure, or `None` if they don't all round in the same way.
pub(crate) fn unrounded_from_bracket((lo, hi): &Bracket, prec: u64) -> Option<BigExponentFloat> {
    let (t, o) = lo.round_to_prec_round_ref(prec + 1, Floor);
    // No number with `prec` + 1 bits is strictly between t and hi.
    if o == Less && hi.round_to_prec_round_ref(prec + 1, Floor).0 == t {
        Some(beside(t, true, prec))
    } else {
        None
    }
}
