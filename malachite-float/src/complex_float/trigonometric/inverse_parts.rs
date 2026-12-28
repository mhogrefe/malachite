// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::trigonometric::inverse_parts::*;
use crate::complex_float::arithmetic::pow_integer::signed_zero;
use crate::{ComplexFloat, Float};
use core::cmp::Ordering::{self, *};
use malachite_base::rounding_modes::RoundingMode;
use malachite_q::gaussian_rational::GaussianRational;

fn signed_part(
    x: BigExponentFloat,
    is_negative: bool,
    prec: u64,
    rm: RoundingMode,
) -> (Float, Ordering) {
    if x == 0u32 {
        (signed_zero(is_negative), Equal)
    } else {
        Float::from_big_exponent_float_prec_round(if is_negative { -x } else { x }, prec, rm)
    }
}

// An inverse function of z, correctly rounded. The signs of zeros determine the sides of the branch
// cuts. A NaN counts as positive.
pub(crate) fn inverse_helper(
    function: InverseFunction,
    z: &ComplexFloat,
    (prec_re, prec_im): (u64, u64),
    (rm_re, rm_im): (RoundingMode, RoundingMode),
) -> (ComplexFloat, Ordering, Ordering) {
    assert_ne!(prec_re, 0);
    assert_ne!(prec_im, 0);
    let [real, imaginary] = unrounded_inverse_parts(
        function,
        &ComplexBigExponentFloat::from(z),
        z.real.is_sign_negative(),
        [prec_re, prec_im],
    );
    let [real_is_negative, imaginary_is_negative] =
        function.signs(z.real.is_sign_negative(), z.imaginary.is_sign_negative());
    let (real, o_re) = signed_part(real, real_is_negative, prec_re, rm_re);
    let (imaginary, o_im) = signed_part(imaginary, imaginary_is_negative, prec_im, rm_im);
    (ComplexFloat { real, imaginary }, o_re, o_im)
}

// This is `inverse_helper` for a `GaussianRational`. The zero parts of z count as positive, and a
// zero part of the result is positive.
pub(crate) fn inverse_rational_helper(
    function: InverseFunction,
    z: &GaussianRational,
    (prec_re, prec_im): (u64, u64),
    (rm_re, rm_im): (RoundingMode, RoundingMode),
) -> (ComplexFloat, Ordering, Ordering) {
    assert_ne!(prec_re, 0);
    assert_ne!(prec_im, 0);
    let [real, imaginary] = unrounded_inverse_parts_rational(function, z, [prec_re, prec_im]);
    let numerator = z.numerator_ref();
    let [real_is_negative, imaginary_is_negative] =
        function.signs(numerator.real < 0u32, numerator.imaginary < 0u32);
    let real_is_negative = real_is_negative && real != 0u32;
    let imaginary_is_negative = imaginary_is_negative && imaginary != 0u32;
    let (real, o_re) = signed_part(real, real_is_negative, prec_re, rm_re);
    let (imaginary, o_im) = signed_part(imaginary, imaginary_is_negative, prec_im, rm_im);
    (ComplexFloat { real, imaginary }, o_re, o_im)
}
