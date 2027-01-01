// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::Conjugate;
use malachite_base::num::conversion::traits::{FromStringBase, ToStringBase};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::generators::{
    complex_big_exponent_float_agm_part_precs_and_rms_gen,
    complex_big_exponent_float_pair_part_precs_gen,
};
use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};
use malachite_nz::integer::Integer;
use malachite_q::Rational;
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

// Whether x and y are on the branch cut of the AGM: x and y are finite, and y / x is negative.
fn is_on_cut(x: &ComplexBigExponentFloat, y: &ComplexBigExponentFloat) -> bool {
    if ![&x.real, &x.imaginary, &y.real, &y.imaginary]
        .iter()
        .all(|x| x.is_finite())
        || *x == 0u32
        || *y == 0u32
    {
        return false;
    }
    let have_opposite_signs = |x: &BigExponentFloat, y: &BigExponentFloat| {
        *x > 0u32 && *y < 0u32 || *x < 0u32 && *y > 0u32
    };
    // These products are exact.
    &x.real * &y.imaginary == &x.imaginary * &y.real
        && (have_opposite_signs(&x.real, &y.real)
            || have_opposite_signs(&x.imaginary, &y.imaginary))
}

#[test]
fn test_agm_prec_round() {
    let test = |s,
                t,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        let y = ComplexBigExponentFloat::from_str(t).unwrap();
        let mut z_1 = x.clone();
        let (o_re_1, o_im_1) = z_1.agm_prec_round_assign(y.clone(), prec_re, prec_im, rm_re, rm_im);
        let mut z_2 = x.clone();
        let (o_re_2, o_im_2) = z_2.agm_prec_round_assign_ref(&y, prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.clone()
                .agm_prec_round(y.clone(), prec_re, prec_im, rm_re, rm_im),
            x.clone()
                .agm_prec_round_val_ref(&y, prec_re, prec_im, rm_re, rm_im),
            x.agm_prec_round_ref_val(y.clone(), prec_re, prec_im, rm_re, rm_im),
            x.agm_prec_round_ref_ref(&y, prec_re, prec_im, rm_re, rm_im),
            (z_1, o_re_1, o_im_1),
            (z_2, o_re_2, o_im_2),
        ] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        1,
        1,
        Floor,
        Ceiling,
        "1.0-1.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        1,
        1,
        Ceiling,
        Floor,
        "2.0-2.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        1,
        1,
        Down,
        Up,
        "1.0-2.0i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        1,
        1,
        Up,
        Down,
        "2.0-1.0i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        1,
        1,
        Nearest,
        Nearest,
        "1.0-1.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        1,
        100,
        Floor,
        Ceiling,
        "1.0-1.126929200021556517515975452631i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        1,
        100,
        Ceiling,
        Floor,
        "2.0-1.1269292000215565175159754526327i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        1,
        100,
        Down,
        Up,
        "1.0-1.1269292000215565175159754526327i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        1,
        100,
        Up,
        Down,
        "2.0-1.126929200021556517515975452631i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        1,
        100,
        Nearest,
        Nearest,
        "1.0-1.1269292000215565175159754526327i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        100,
        1,
        Floor,
        Ceiling,
        "1.3184250578790125826342223146626-1.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        100,
        1,
        Ceiling,
        Floor,
        "1.318425057879012582634222314664-2.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        100,
        1,
        Down,
        Up,
        "1.3184250578790125826342223146626-2.0i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        100,
        1,
        Up,
        Down,
        "1.318425057879012582634222314664-1.0i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        100,
        1,
        Nearest,
        Nearest,
        "1.3184250578790125826342223146626-1.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        20,
        53,
        Floor,
        Ceiling,
        "1.318424-1.1269292000215565i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        20,
        53,
        Ceiling,
        Floor,
        "1.3184261-1.1269292000215567i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        20,
        53,
        Down,
        Up,
        "1.318424-1.1269292000215567i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        20,
        53,
        Up,
        Down,
        "1.3184261-1.1269292000215565i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        20,
        53,
        Nearest,
        Nearest,
        "1.318424-1.1269292000215565i",
        Less,
        Greater,
    );
    test(
        "NaN",
        "NaN",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN",
        "Infinity",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN",
        "-Infinity",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN",
        "2.0",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN",
        "-1.5",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN",
        "2.5i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN",
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN",
        "-6.0-8.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN",
        "0.75-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "2.0+NaN*i",
        "NaN",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "2.0+NaN*i",
        "Infinity",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "2.0+NaN*i",
        "-Infinity",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "2.0+NaN*i",
        "2.0",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "2.0+NaN*i",
        "-1.5",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "2.0+NaN*i",
        "2.5i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "2.0+NaN*i",
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "2.0+NaN*i",
        "-6.0-8.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "2.0+NaN*i",
        "0.75-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN+Infinity*i",
        "NaN",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN+Infinity*i",
        "Infinity",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN+Infinity*i",
        "-Infinity",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN+Infinity*i",
        "2.0",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN+Infinity*i",
        "-1.5",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN+Infinity*i",
        "2.5i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN+Infinity*i",
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN+Infinity*i",
        "-6.0-8.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN+Infinity*i",
        "0.75-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "NaN",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity", "Infinity", 10, 5, Nearest, Floor, "Infinity", Equal, Equal,
    );
    test(
        "Infinity",
        "-Infinity",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity", "2.0", 10, 5, Nearest, Floor, "Infinity", Equal, Equal,
    );
    test(
        "Infinity",
        "-1.5",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "2.5i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "-6.0-8.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "0.75-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "NaN",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "Infinity",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "-Infinity",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "2.0",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "-1.5",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "2.5i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "-6.0-8.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "0.75-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity*i",
        "NaN",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity*i",
        "Infinity",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity*i",
        "-Infinity",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity*i",
        "2.0",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity*i",
        "-1.5",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity*i",
        "2.5i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity*i",
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity*i",
        "-6.0-8.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity*i",
        "0.75-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity+2.0i",
        "NaN",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity+2.0i",
        "Infinity",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity+2.0i",
        "-Infinity",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity+2.0i",
        "2.0",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity+2.0i",
        "-1.5",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity+2.0i",
        "2.5i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity+2.0i",
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity+2.0i",
        "-6.0-8.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity+2.0i",
        "0.75-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "0.0",
        "NaN",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "0.0",
        "Infinity",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "0.0",
        "-Infinity",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("0.0", "2.0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("0.0", "-1.5", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("0.0", "2.5i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "0.0", "3.0+4.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal,
    );
    test(
        "0.0",
        "-6.0-8.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "0.0",
        "0.75-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "2.0",
        "NaN",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "2.0", "Infinity", 10, 5, Nearest, Floor, "Infinity", Equal, Equal,
    );
    test(
        "2.0",
        "-Infinity",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("2.0", "2.0", 10, 5, Nearest, Floor, "2.0", Equal, Equal);
    test(
        "2.0",
        "-1.5",
        10,
        5,
        Nearest,
        Floor,
        "0.3174+0.656i",
        Greater,
        Less,
    );
    test(
        "2.0",
        "2.5i",
        10,
        5,
        Nearest,
        Floor,
        "1.2754+1.38i",
        Less,
        Less,
    );
    test(
        "2.0",
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "2.672+1.69i",
        Less,
        Less,
    );
    test(
        "2.0",
        "-6.0-8.0i",
        10,
        5,
        Nearest,
        Floor,
        "-4.25i",
        Equal,
        Less,
    );
    test(
        "2.0",
        "0.75-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "1.3301-0.328i",
        Less,
        Less,
    );
    test(
        "-3.0",
        "NaN",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-3.0",
        "Infinity",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-3.0",
        "-Infinity",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity",
        Equal,
        Equal,
    );
    test(
        "-3.0",
        "2.0",
        10,
        5,
        Nearest,
        Floor,
        "-0.53613-1.06i",
        Greater,
        Less,
    );
    test(
        "-3.0", "-1.5", 10, 5, Nearest, Floor, "-2.1836", Greater, Equal,
    );
    test(
        "-3.0",
        "2.5i",
        10,
        5,
        Nearest,
        Floor,
        "-1.7129+1.56i",
        Greater,
        Less,
    );
    test(
        "-3.0",
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.7520+2.62i",
        Greater,
        Less,
    );
    test(
        "-3.0",
        "-6.0-8.0i",
        10,
        5,
        Nearest,
        Floor,
        "-4.7266-3.25i",
        Greater,
        Less,
    );
    test(
        "-3.0",
        "0.75-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "-0.90332-0.938i",
        Less,
        Less,
    );
    test(
        "3.0i",
        "NaN",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "3.0i",
        "Infinity",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "3.0i",
        "-Infinity",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "3.0i",
        "2.0",
        10,
        5,
        Nearest,
        Floor,
        "1.3496+1.56i",
        Greater,
        Less,
    );
    test(
        "3.0i",
        "-1.5",
        10,
        5,
        Nearest,
        Floor,
        "-1.113+1.5i",
        Greater,
        Less,
    );
    test("3.0i", "2.5i", 10, 5, Nearest, Floor, "2.62i", Equal, Less);
    test(
        "3.0i",
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.363+3.5i",
        Less,
        Less,
    );
    test(
        "3.0i",
        "-6.0-8.0i",
        10,
        5,
        Nearest,
        Floor,
        "-4.3203-0.62i",
        Greater,
        Less,
    );
    test(
        "3.0i",
        "0.75-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "0.9199+1.06i",
        Less,
        Less,
    );
    test(
        "3.0+4.0i",
        "NaN",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "3.0+4.0i",
        "Infinity",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "3.0+4.0i",
        "-Infinity",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "3.0+4.0i",
        "2.0",
        10,
        5,
        Nearest,
        Floor,
        "2.672+1.69i",
        Less,
        Less,
    );
    test(
        "3.0+4.0i",
        "-1.5",
        10,
        5,
        Nearest,
        Floor,
        "-0.18335+2.25i",
        Less,
        Less,
    );
    test(
        "3.0+4.0i",
        "2.5i",
        10,
        5,
        Nearest,
        Floor,
        "1.309+3.25i",
        Less,
        Less,
    );
    test(
        "3.0+4.0i", "3.0+4.0i", 10, 5, Nearest, Floor, "3.0+4.0i", Equal, Equal,
    );
    test(
        "3.0+4.0i",
        "-6.0-8.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.3770-3.75i",
        Greater,
        Less,
    );
    test(
        "3.0+4.0i",
        "0.75-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "2.0352+1.0i",
        Less,
        Less,
    );
    test(
        "-3.0-4.0i",
        "NaN",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-3.0-4.0i",
        "Infinity",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-3.0-4.0i",
        "-Infinity",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-3.0-4.0i",
        "2.0",
        10,
        5,
        Nearest,
        Floor,
        "0.36865-2.5i",
        Less,
        Less,
    );
    test(
        "-3.0-4.0i",
        "-1.5",
        10,
        5,
        Nearest,
        Floor,
        "-2.3633-1.62i",
        Greater,
        Less,
    );
    test(
        "-3.0-4.0i",
        "2.5i",
        10,
        5,
        Nearest,
        Floor,
        "-2.430+0.00562i",
        Greater,
        Less,
    );
    test(
        "-3.0-4.0i",
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-3.0-4.0i",
        "-6.0-8.0i",
        10,
        5,
        Nearest,
        Floor,
        "-4.3672-6.0i",
        Greater,
        Less,
    );
    test(
        "-3.0-4.0i",
        "0.75-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "-0.3613-2.25i",
        Less,
        Less,
    );
    test(
        "3.0-4.0i",
        "NaN",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "3.0-4.0i",
        "Infinity",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "3.0-4.0i",
        "-Infinity",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "3.0-4.0i",
        "2.0",
        10,
        5,
        Nearest,
        Floor,
        "2.672-1.8i",
        Less,
        Less,
    );
    test(
        "3.0-4.0i",
        "-1.5",
        10,
        5,
        Nearest,
        Floor,
        "-0.18335-2.38i",
        Less,
        Less,
    );
    test(
        "3.0-4.0i",
        "2.5i",
        10,
        5,
        Nearest,
        Floor,
        "2.430+0.00562i",
        Less,
        Less,
    );
    test(
        "3.0-4.0i", "3.0+4.0i", 10, 5, Nearest, Floor, "3.94", Greater, Equal,
    );
    test(
        "3.0-4.0i",
        "-6.0-8.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.7793-6.75i",
        Less,
        Less,
    );
    test(
        "3.0-4.0i",
        "0.75-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "1.707-1.88i",
        Less,
        Less,
    );
    test(
        "-3.0+4.0i",
        "NaN",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-3.0+4.0i",
        "Infinity",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-3.0+4.0i",
        "-Infinity",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-3.0+4.0i",
        "2.0",
        10,
        5,
        Nearest,
        Floor,
        "0.36865+2.38i",
        Less,
        Less,
    );
    test(
        "-3.0+4.0i",
        "-1.5",
        10,
        5,
        Nearest,
        Floor,
        "-2.3633+1.56i",
        Greater,
        Less,
    );
    test(
        "-3.0+4.0i",
        "2.5i",
        10,
        5,
        Nearest,
        Floor,
        "-1.309+3.25i",
        Greater,
        Less,
    );
    test(
        "-3.0+4.0i",
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "4.25i",
        Equal,
        Less,
    );
    test(
        "-3.0+4.0i",
        "-6.0-8.0i",
        10,
        5,
        Nearest,
        Floor,
        "-5.781-1.12i",
        Less,
        Less,
    );
    test(
        "-3.0+4.0i",
        "0.75-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "0.18091+1.81i",
        Less,
        Less,
    );
    test(
        "6.0+8.0i",
        "NaN",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "6.0+8.0i",
        "Infinity",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "6.0+8.0i",
        "-Infinity",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "6.0+8.0i",
        "2.0",
        10,
        5,
        Nearest,
        Floor,
        "4.0391+2.88i",
        Less,
        Less,
    );
    test(
        "6.0+8.0i",
        "-1.5",
        10,
        5,
        Nearest,
        Floor,
        "0.18335+3.88i",
        Less,
        Less,
    );
    test(
        "6.0+8.0i",
        "2.5i",
        10,
        5,
        Nearest,
        Floor,
        "2.266+5.0i",
        Less,
        Less,
    );
    test(
        "6.0+8.0i",
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "4.3672+5.75i",
        Less,
        Less,
    );
    test(
        "6.0+8.0i",
        "-6.0-8.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "6.0+8.0i",
        "0.75-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "3.289+2.0i",
        Greater,
        Less,
    );
    test(
        "0.5-0.25i",
        "NaN",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "0.5-0.25i",
        "Infinity",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "0.5-0.25i",
        "-Infinity",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "0.5-0.25i",
        "2.0",
        10,
        5,
        Nearest,
        Floor,
        "1.1387-0.19i",
        Greater,
        Less,
    );
    test(
        "0.5-0.25i",
        "-1.5",
        10,
        5,
        Nearest,
        Floor,
        "-0.41846-0.50i",
        Less,
        Less,
    );
    test(
        "0.5-0.25i",
        "2.5i",
        10,
        5,
        Nearest,
        Floor,
        "0.65137+0.906i",
        Less,
        Less,
    );
    test(
        "0.5-0.25i",
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.7402+1.06i",
        Greater,
        Less,
    );
    test(
        "0.5-0.25i",
        "-6.0-8.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.85645-3.38i",
        Greater,
        Less,
    );
    test(
        "0.5-0.25i",
        "0.75-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "0.6191-0.38i",
        Less,
        Less,
    );
    test(
        "3.0+4.0i", "3.0-4.0i", 10, 5, Nearest, Floor, "3.94", Greater, Equal,
    );
    test(
        "3.0+4.0i",
        "-3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "4.25i",
        Equal,
        Less,
    );
    test(
        "3.0+4.0i",
        "-3.0-4.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-1.0",
        "2.0",
        10,
        5,
        Nearest,
        Floor,
        "0.4229+0.656i",
        Less,
        Less,
    );
    test(
        "-1.0",
        "2.0+1.0e-30i",
        10,
        5,
        Nearest,
        Floor,
        "0.4229+0.656i",
        Less,
        Less,
    );
    test(
        "-1.0",
        "2.0-1.0e-30i",
        10,
        5,
        Nearest,
        Floor,
        "0.4229-0.688i",
        Less,
        Less,
    );
    test(
        "3.0+4.0i", "3.0+4.0i", 20, 20, Exact, Exact, "3.0+4.0i", Equal, Equal,
    );
    test("2.0", "-2.0", 20, 20, Exact, Exact, "0.0", Equal, Equal);
    test(
        "1.0+2.0i", "1.0-2.0i", 20, 20, Nearest, Exact, "1.556087", Greater, Equal,
    );
    test(
        "1.0+2.0i",
        "-1.0+2.0i",
        20,
        20,
        Exact,
        Nearest,
        "2.116386i",
        Equal,
        Less,
    );
    test(
        "Infinity", "2.0", 20, 20, Exact, Exact, "Infinity", Equal, Equal,
    );
    test(
        "3.0",
        "5.0",
        20,
        20,
        Nearest,
        Exact,
        "3.9362373",
        Greater,
        Equal,
    );
}

#[test]
fn test_agm_prec() {
    let test =
        |s, t, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexBigExponentFloat::from_str(s).unwrap();
            let y = ComplexBigExponentFloat::from_str(t).unwrap();
            let mut z_1 = x.clone();
            let (o_re_1, o_im_1) = z_1.agm_prec_assign(y.clone(), prec_re, prec_im);
            let mut z_2 = x.clone();
            let (o_re_2, o_im_2) = z_2.agm_prec_assign_ref(&y, prec_re, prec_im);
            for (z, o_re, o_im) in [
                x.clone().agm_prec(y.clone(), prec_re, prec_im),
                x.clone().agm_prec_val_ref(&y, prec_re, prec_im),
                x.agm_prec_ref_val(y.clone(), prec_re, prec_im),
                x.agm_prec_ref_ref(&y, prec_re, prec_im),
                (z_1, o_re_1, o_im_1),
                (z_2, o_re_2, o_im_2),
            ] {
                assert!(z.is_valid());
                assert_eq!(z.to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        1,
        1,
        "1.0-1.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        1,
        100,
        "1.0-1.1269292000215565175159754526327i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        100,
        1,
        "1.3184250578790125826342223146626-1.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        20,
        53,
        "1.318424-1.1269292000215565i",
        Less,
        Greater,
    );
    test("NaN", "NaN", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN", "-6.0-8.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("2.0+NaN*i", "2.5i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+Infinity*i", "2.0", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity", "Infinity", 10, 5, "Infinity", Equal, Equal);
    test("Infinity", "0.75-0.5i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity", "3.0+4.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity*i", "-1.5", 10, 5, "NaN+NaN*i", Equal, Equal);
    test(
        "Infinity+2.0i",
        "-Infinity",
        10,
        5,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("0.0", "NaN", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("0.0", "-6.0-8.0i", 10, 5, "0.0", Equal, Equal);
    test("2.0", "2.5i", 10, 5, "1.2754+1.44i", Less, Greater);
    test("-3.0", "2.0", 10, 5, "-0.53613-1.0i", Greater, Greater);
    test("3.0i", "Infinity", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("3.0i", "0.75-0.5i", 10, 5, "0.9199+1.06i", Less, Less);
    test("3.0+4.0i", "3.0+4.0i", 10, 5, "3.0+4.0i", Equal, Equal);
    test("-3.0-4.0i", "-1.5", 10, 5, "-2.3633-1.62i", Greater, Less);
    test("3.0-4.0i", "-Infinity", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-3.0+4.0i", "NaN", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-3.0+4.0i", "-6.0-8.0i", 10, 5, "-5.781-1.12i", Less, Less);
    test("6.0+8.0i", "2.5i", 10, 5, "2.266+5.0i", Less, Less);
    test("0.5-0.25i", "2.0", 10, 5, "1.1387-0.19i", Greater, Less);
    test("3.0+4.0i", "-3.0+4.0i", 10, 5, "4.50i", Equal, Greater);
}

#[test]
#[should_panic]
fn agm_prec_round_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    x.agm_prec_round(y, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn agm_prec_round_val_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    x.agm_prec_round_val_ref(&y, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn agm_prec_round_ref_val_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    x.agm_prec_round_ref_val(y, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn agm_prec_round_ref_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    x.agm_prec_round_ref_ref(&y, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn agm_prec_round_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    x.agm_prec_round_assign(y, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn agm_prec_round_assign_ref_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    x.agm_prec_round_assign_ref(&y, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn agm_prec_round_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    x.agm_prec_round(y, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn agm_prec_round_val_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    x.agm_prec_round_val_ref(&y, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn agm_prec_round_ref_val_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    x.agm_prec_round_ref_val(y, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn agm_prec_round_ref_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    x.agm_prec_round_ref_ref(&y, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn agm_prec_round_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    x.agm_prec_round_assign(y, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn agm_prec_round_assign_ref_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    x.agm_prec_round_assign_ref(&y, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn agm_prec_round_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    x.agm_prec_round(y, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn agm_prec_round_val_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    x.agm_prec_round_val_ref(&y, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn agm_prec_round_ref_val_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    x.agm_prec_round_ref_val(y, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn agm_prec_round_ref_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    x.agm_prec_round_ref_ref(&y, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn agm_prec_round_assign_fail_3() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    x.agm_prec_round_assign(y, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn agm_prec_round_assign_ref_fail_3() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    x.agm_prec_round_assign_ref(&y, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn agm_prec_round_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    x.agm_prec_round(y, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn agm_prec_round_val_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    x.agm_prec_round_val_ref(&y, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn agm_prec_round_ref_val_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    x.agm_prec_round_ref_val(y, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn agm_prec_round_ref_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    x.agm_prec_round_ref_ref(&y, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn agm_prec_round_assign_fail_4() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    x.agm_prec_round_assign(y, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn agm_prec_round_assign_ref_fail_4() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    x.agm_prec_round_assign_ref(&y, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn agm_prec_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    x.agm_prec(y, 0, 10);
}

#[test]
#[should_panic]
fn agm_prec_val_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    x.agm_prec_val_ref(&y, 0, 10);
}

#[test]
#[should_panic]
fn agm_prec_ref_val_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    x.agm_prec_ref_val(y, 0, 10);
}

#[test]
#[should_panic]
fn agm_prec_ref_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    x.agm_prec_ref_ref(&y, 0, 10);
}

#[test]
#[should_panic]
fn agm_prec_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    x.agm_prec_assign(y, 0, 10);
}

#[test]
#[should_panic]
fn agm_prec_assign_ref_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    x.agm_prec_assign_ref(&y, 0, 10);
}

#[test]
#[should_panic]
fn agm_prec_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    x.agm_prec(y, 10, 0);
}

#[test]
#[should_panic]
fn agm_prec_val_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    x.agm_prec_val_ref(&y, 10, 0);
}

#[test]
#[should_panic]
fn agm_prec_ref_val_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    x.agm_prec_ref_val(y, 10, 0);
}

#[test]
#[should_panic]
fn agm_prec_ref_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    x.agm_prec_ref_ref(&y, 10, 0);
}

#[test]
#[should_panic]
fn agm_prec_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    x.agm_prec_assign(y, 10, 0);
}

#[test]
#[should_panic]
fn agm_prec_assign_ref_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    x.agm_prec_assign_ref(&y, 10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn agm_prec_round_helper(
    (x, y, prec_re, prec_im, rm_re, rm_im): (
        ComplexBigExponentFloat,
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) = x.agm_prec_round_ref_ref(&y, prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.agm_prec_round_assign(y.clone(), prec_re, prec_im, rm_re, rm_im);
    let mut z_2 = x.clone();
    let (o_re_2, o_im_2) = z_2.agm_prec_round_assign_ref(&y, prec_re, prec_im, rm_re, rm_im);
    for (z_alt, o_re_alt, o_im_alt) in [
        x.clone()
            .agm_prec_round(y.clone(), prec_re, prec_im, rm_re, rm_im),
        x.clone()
            .agm_prec_round_val_ref(&y, prec_re, prec_im, rm_re, rm_im),
        x.agm_prec_round_ref_val(y.clone(), prec_re, prec_im, rm_re, rm_im),
        (z_1, o_re_1, o_im_1),
        (z_2, o_re_2, o_im_2),
    ] {
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - AGM(y, x) = AGM(x, y)
    let (z_alt, o_re_alt, o_im_alt) = y.agm_prec_round_ref_ref(&x, prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    if !z.imaginary.is_nan() && (!is_on_cut(&x, &y)) {
        // - AGM(conj(x), conj(y)) = conj(AGM(x, y))
        let (z_alt, o_re_alt, o_im_alt) =
            (&x).conjugate()
                .agm_prec_round((&y).conjugate(), prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(z_alt, (&z).conjugate());
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    if !z.real.is_nan() && !z.imaginary.is_nan() {
        // - AGM(-x, -y) = -AGM(x, y)
        let (z_alt, o_re_alt, o_im_alt) =
            (-&x).agm_prec_round(-&y, prec_re, prec_im, -rm_re, -rm_im);
        assert_eq!(z_alt, -&z);
        assert_eq!(o_re_alt, o_re.reverse());
        assert_eq!(o_im_alt, o_im.reverse());
    }
    if x.imaginary == 0u32 && y.imaginary == 0u32 && x.real > 0u32 && y.real > 0u32 {
        // - agrees with the real function
        let (w, o) = x.real.agm_prec_round_ref_ref(&y.real, prec_re, rm_re);
        assert_eq!(z.real, w);
        assert_eq!(o_re, o);
        assert_eq!(z.imaginary, 0u32);
        assert_eq!(o_im, Equal);
    }
    let is_moderate = |x: &ComplexBigExponentFloat| {
        x.real.is_finite()
            && x.imaginary.is_finite()
            && [&x.real, &x.imaginary]
                .iter()
                .all(|x| x.get_exponent().is_none_or(|e| e.significant_bits() < 10))
    };
    if is_moderate(&x) && is_moderate(&y) {
        let q = GaussianRational::try_from(&x).unwrap();
        let r = GaussianRational::try_from(&y).unwrap();
        // - AGM(x / 3, y / 3) = AGM(x, y) / 3
        const PREC: u64 = 300;
        let third = GaussianRational::from(Rational::from_unsigneds(1u32, 3));
        let z_alt =
            ComplexBigExponentFloat::agm_gaussian_rational_prec(q * &third, r * third, PREC, PREC)
                .0;
        let w = x.agm_prec_ref_ref(&y, PREC, PREC).0;
        let product = ComplexBigExponentFloat {
            real: z_alt.real.mul_prec(BigExponentFloat::from(3u32), PREC).0,
            imaginary: z_alt
                .imaginary
                .mul_prec(BigExponentFloat::from(3u32), PREC)
                .0,
        };
        for (a, b) in [(product.real, w.real), (product.imaginary, w.imaginary)] {
            if let Some(e) = b.get_exponent() {
                let difference = &a - &b;
                assert!(
                    difference
                        .get_exponent()
                        .is_none_or(|d| *d < e - Integer::from(290))
                );
            } else {
                assert_eq!(a, 0u32);
            }
        }
    }
}

#[test]
fn agm_prec_round_properties() {
    complex_big_exponent_float_agm_part_precs_and_rms_gen().test_properties(agm_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn agm_prec_helper(
    (x, y, prec_re, prec_im): (ComplexBigExponentFloat, ComplexBigExponentFloat, u64, u64),
) {
    let (z, o_re, o_im) = x.agm_prec_ref_ref(&y, prec_re, prec_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.agm_prec_assign(y.clone(), prec_re, prec_im);
    let mut z_2 = x.clone();
    let (o_re_2, o_im_2) = z_2.agm_prec_assign_ref(&y, prec_re, prec_im);
    for (z_alt, o_re_alt, o_im_alt) in [
        x.clone().agm_prec(y.clone(), prec_re, prec_im),
        x.clone().agm_prec_val_ref(&y, prec_re, prec_im),
        x.agm_prec_ref_val(y.clone(), prec_re, prec_im),
        (z_1, o_re_1, o_im_1),
        (z_2, o_re_2, o_im_2),
    ] {
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    let (z_alt, o_re_alt, o_im_alt) =
        x.agm_prec_round_ref_ref(&y, prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn agm_prec_properties() {
    complex_big_exponent_float_pair_part_precs_gen().test_properties(agm_prec_helper);
}

// Inputs whose parts are huge or tiny, or that are close to each other or to a branch cut, so that
// a part of the result may be extremely close to a number with few bits, or extremely small.
#[test]
fn agm_extreme() {
    let test = |s,
                t,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let y = ComplexBigExponentFloat::from_string_base(16, t).unwrap();
        let (z, o_re, o_im) = x.agm_prec_round_ref_ref(&y, prec_re, prec_im, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_big_exponent_float",
            "({x:#x}).agm_prec_round_ref_ref({y:#x}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = \
             ({z:#x}, {o_re:?}, {o_im:?})"
        );
        assert!(z.is_valid());
        assert_eq!(z.to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "1.0",
        "-2.0+1.0E-10000000000000000000000i",
        5,
        10,
        Floor,
        Ceiling,
        "-0.7+0.a98i",
        Less,
        Greater,
    );
    test(
        "1.0",
        "-2.0+1.0E-10000000000000000000000i",
        5,
        10,
        Ceiling,
        Floor,
        "-0.6c+0.a94i",
        Greater,
        Less,
    );
    test(
        "1.0",
        "-2.0+1.0E-10000000000000000000000i",
        5,
        10,
        Down,
        Up,
        "-0.6c+0.a98i",
        Greater,
        Greater,
    );
    test(
        "1.0",
        "-2.0+1.0E-10000000000000000000000i",
        5,
        10,
        Up,
        Down,
        "-0.7+0.a94i",
        Less,
        Less,
    );
    test(
        "1.0",
        "-2.0+1.0E-10000000000000000000000i",
        5,
        10,
        Nearest,
        Nearest,
        "-0.6c+0.a94i",
        Greater,
        Less,
    );
    test(
        "1.0",
        "-2.0-1.0E-10000000000000000000000i",
        5,
        10,
        Floor,
        Ceiling,
        "-0.7-0.a94i",
        Less,
        Greater,
    );
    test(
        "1.0",
        "-2.0-1.0E-10000000000000000000000i",
        5,
        10,
        Ceiling,
        Floor,
        "-0.6c-0.a98i",
        Greater,
        Less,
    );
    test(
        "1.0",
        "-2.0-1.0E-10000000000000000000000i",
        5,
        10,
        Down,
        Up,
        "-0.6c-0.a98i",
        Greater,
        Less,
    );
    test(
        "1.0",
        "-2.0-1.0E-10000000000000000000000i",
        5,
        10,
        Up,
        Down,
        "-0.7-0.a94i",
        Less,
        Greater,
    );
    test(
        "1.0",
        "-2.0-1.0E-10000000000000000000000i",
        5,
        10,
        Nearest,
        Nearest,
        "-0.6c-0.a94i",
        Greater,
        Greater,
    );
    test(
        "2.0+1.0E-10000000000000000000000i",
        "-1.0",
        5,
        10,
        Floor,
        Ceiling,
        "0.6c+0.a98i",
        Less,
        Greater,
    );
    test(
        "2.0+1.0E-10000000000000000000000i",
        "-1.0",
        5,
        10,
        Ceiling,
        Floor,
        "0.7+0.a94i",
        Greater,
        Less,
    );
    test(
        "2.0+1.0E-10000000000000000000000i",
        "-1.0",
        5,
        10,
        Down,
        Up,
        "0.6c+0.a98i",
        Less,
        Greater,
    );
    test(
        "2.0+1.0E-10000000000000000000000i",
        "-1.0",
        5,
        10,
        Up,
        Down,
        "0.7+0.a94i",
        Greater,
        Less,
    );
    test(
        "2.0+1.0E-10000000000000000000000i",
        "-1.0",
        5,
        10,
        Nearest,
        Nearest,
        "0.6c+0.a94i",
        Less,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        "3.0",
        5,
        10,
        Floor,
        Ceiling,
        "1.d+b.1E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        "3.0",
        5,
        10,
        Ceiling,
        Floor,
        "1.e+b.0cE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        "3.0",
        5,
        10,
        Down,
        Up,
        "1.d+b.1E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        "3.0",
        5,
        10,
        Up,
        Down,
        "1.e+b.0cE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        "3.0",
        5,
        10,
        Nearest,
        Nearest,
        "1.e+b.0cE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        "3.0-3.0E-10000000000000000000000i",
        5,
        10,
        Floor,
        Ceiling,
        "1.d-7.b8E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        "3.0-3.0E-10000000000000000000000i",
        5,
        10,
        Ceiling,
        Floor,
        "1.e-7.baE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        "3.0-3.0E-10000000000000000000000i",
        5,
        10,
        Down,
        Up,
        "1.d-7.baE-10000000000000000000001i",
        Less,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        "3.0-3.0E-10000000000000000000000i",
        5,
        10,
        Up,
        Down,
        "1.e-7.b8E-10000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        "3.0-3.0E-10000000000000000000000i",
        5,
        10,
        Nearest,
        Nearest,
        "1.e-7.b8E-10000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        "3.0-1.0E-10000000000000000000000i",
        5,
        10,
        Floor,
        Ceiling,
        "1.d+4.ccE-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        "3.0-1.0E-10000000000000000000000i",
        5,
        10,
        Ceiling,
        Floor,
        "1.e+4.caE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        "3.0-1.0E-10000000000000000000000i",
        5,
        10,
        Down,
        Up,
        "1.d+4.ccE-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        "3.0-1.0E-10000000000000000000000i",
        5,
        10,
        Up,
        Down,
        "1.e+4.caE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        "3.0-1.0E-10000000000000000000000i",
        5,
        10,
        Nearest,
        Nearest,
        "1.e+4.caE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000",
        "1.0",
        5,
        10,
        Floor,
        Ceiling,
        "4.4E-19",
        Less,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000",
        "1.0",
        5,
        10,
        Ceiling,
        Floor,
        "4.8E-19",
        Greater,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000",
        "1.0",
        5,
        10,
        Down,
        Up,
        "4.4E-19",
        Less,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000",
        "1.0",
        5,
        10,
        Up,
        Down,
        "4.8E-19",
        Greater,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000",
        "1.0",
        5,
        10,
        Nearest,
        Nearest,
        "4.4E-19",
        Less,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000",
        "1.0i",
        5,
        10,
        Floor,
        Ceiling,
        "1.2E-37+4.48E-19i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000",
        "1.0i",
        5,
        10,
        Ceiling,
        Floor,
        "1.3E-37+4.46E-19i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000",
        "1.0i",
        5,
        10,
        Down,
        Up,
        "1.2E-37+4.48E-19i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000",
        "1.0i",
        5,
        10,
        Up,
        Down,
        "1.3E-37+4.46E-19i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000",
        "1.0i",
        5,
        10,
        Nearest,
        Nearest,
        "1.2E-37+4.48E-19i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000",
        "-1.0",
        5,
        10,
        Floor,
        Ceiling,
        "-4.8E-19-2.4aE-37i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000",
        "-1.0",
        5,
        10,
        Ceiling,
        Floor,
        "-4.4E-19-2.4bE-37i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000",
        "-1.0",
        5,
        10,
        Down,
        Up,
        "-4.4E-19-2.4bE-37i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000",
        "-1.0",
        5,
        10,
        Up,
        Down,
        "-4.8E-19-2.4aE-37i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000",
        "-1.0",
        5,
        10,
        Nearest,
        Nearest,
        "-4.4E-19-2.4aE-37i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        "2.0",
        5,
        10,
        Floor,
        Ceiling,
        "1.0+0.be4i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        "2.0",
        5,
        10,
        Ceiling,
        Floor,
        "1.1+0.bei",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        "2.0",
        5,
        10,
        Down,
        Up,
        "1.0+0.be4i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        "2.0",
        5,
        10,
        Up,
        Down,
        "1.1+0.bei",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        "2.0",
        5,
        10,
        Nearest,
        Nearest,
        "1.0+0.bei",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        "2.0i",
        5,
        10,
        Floor,
        Ceiling,
        "9.8E-10000000000000000000001+1.75i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        "2.0i",
        5,
        10,
        Ceiling,
        Floor,
        "a.0E-10000000000000000000001+1.748i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        "2.0i",
        5,
        10,
        Down,
        Up,
        "9.8E-10000000000000000000001+1.75i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        "2.0i",
        5,
        10,
        Up,
        Down,
        "a.0E-10000000000000000000001+1.748i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        "2.0i",
        5,
        10,
        Nearest,
        Nearest,
        "9.8E-10000000000000000000001+1.75i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        "-2.0i",
        5,
        10,
        Floor,
        Ceiling,
        "0.a8-0.6c4i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        "-2.0i",
        5,
        10,
        Ceiling,
        Floor,
        "0.b-0.6c6i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        "-2.0i",
        5,
        10,
        Down,
        Up,
        "0.a8-0.6c6i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        "-2.0i",
        5,
        10,
        Up,
        Down,
        "0.b-0.6c4i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        "-2.0i",
        5,
        10,
        Nearest,
        Nearest,
        "0.a8-0.6c4i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        "3.0E-10000000000000000000000-1.0i",
        5,
        10,
        Floor,
        Ceiling,
        "4.4E-19+4.48E-10000000000000000000019i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        "3.0E-10000000000000000000000-1.0i",
        5,
        10,
        Ceiling,
        Floor,
        "4.8E-19+4.46E-10000000000000000000019i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        "3.0E-10000000000000000000000-1.0i",
        5,
        10,
        Down,
        Up,
        "4.4E-19+4.48E-10000000000000000000019i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        "3.0E-10000000000000000000000-1.0i",
        5,
        10,
        Up,
        Down,
        "4.8E-19+4.46E-10000000000000000000019i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        "3.0E-10000000000000000000000-1.0i",
        5,
        10,
        Nearest,
        Nearest,
        "4.4E-19+4.48E-10000000000000000000019i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000",
        "1.0",
        5,
        10,
        Floor,
        Ceiling,
        "4.4E+9999999999999999999981",
        Less,
        Equal,
    );
    test(
        "1.0E+10000000000000000000000",
        "1.0",
        5,
        10,
        Ceiling,
        Floor,
        "4.8E+9999999999999999999981",
        Greater,
        Equal,
    );
    test(
        "1.0E+10000000000000000000000",
        "1.0",
        5,
        10,
        Down,
        Up,
        "4.4E+9999999999999999999981",
        Less,
        Equal,
    );
    test(
        "1.0E+10000000000000000000000",
        "1.0",
        5,
        10,
        Up,
        Down,
        "4.8E+9999999999999999999981",
        Greater,
        Equal,
    );
    test(
        "1.0E+10000000000000000000000",
        "1.0",
        5,
        10,
        Nearest,
        Nearest,
        "4.4E+9999999999999999999981",
        Less,
        Equal,
    );
    test(
        "1.0E+10000000000000000000000",
        "-1.0",
        5,
        10,
        Floor,
        Ceiling,
        "4.4E+9999999999999999999981+2.4bE+9999999999999999999963i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000",
        "-1.0",
        5,
        10,
        Ceiling,
        Floor,
        "4.8E+9999999999999999999981+2.4aE+9999999999999999999963i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000",
        "-1.0",
        5,
        10,
        Down,
        Up,
        "4.4E+9999999999999999999981+2.4bE+9999999999999999999963i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000",
        "-1.0",
        5,
        10,
        Up,
        Down,
        "4.8E+9999999999999999999981+2.4aE+9999999999999999999963i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000",
        "-1.0",
        5,
        10,
        Nearest,
        Nearest,
        "4.4E+9999999999999999999981+2.4aE+9999999999999999999963i",
        Less,
        Less,
    );
    test(
        "1.0E+10000000000000000000000i",
        "1.0E-10000000000000000000000",
        5,
        10,
        Floor,
        Ceiling,
        "4.8E+9999999999999999999962+2.24E+9999999999999999999981i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000i",
        "1.0E-10000000000000000000000",
        5,
        10,
        Ceiling,
        Floor,
        "4.cE+9999999999999999999962+2.23E+9999999999999999999981i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000i",
        "1.0E-10000000000000000000000",
        5,
        10,
        Down,
        Up,
        "4.8E+9999999999999999999962+2.24E+9999999999999999999981i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000i",
        "1.0E-10000000000000000000000",
        5,
        10,
        Up,
        Down,
        "4.cE+9999999999999999999962+2.23E+9999999999999999999981i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000i",
        "1.0E-10000000000000000000000",
        5,
        10,
        Nearest,
        Nearest,
        "4.8E+9999999999999999999962+2.24E+9999999999999999999981i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        "3.0-1.0E-10000000000000000000000i",
        5,
        10,
        Floor,
        Ceiling,
        "4.4E+9999999999999999999981+4.48E-19i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        "3.0-1.0E-10000000000000000000000i",
        5,
        10,
        Ceiling,
        Floor,
        "4.8E+9999999999999999999981+4.46E-19i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        "3.0-1.0E-10000000000000000000000i",
        5,
        10,
        Down,
        Up,
        "4.4E+9999999999999999999981+4.48E-19i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        "3.0-1.0E-10000000000000000000000i",
        5,
        10,
        Up,
        Down,
        "4.8E+9999999999999999999981+4.46E-19i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        "3.0-1.0E-10000000000000000000000i",
        5,
        10,
        Nearest,
        Nearest,
        "4.4E+9999999999999999999981+4.48E-19i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        "-3.0E+10000000000000000000000+1.0i",
        5,
        10,
        Floor,
        Ceiling,
        "-b.8E+9999999999999999999999+e.78E+9999999999999999999999i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        "-3.0E+10000000000000000000000+1.0i",
        5,
        10,
        Ceiling,
        Floor,
        "-b.0E+9999999999999999999999+e.74E+9999999999999999999999i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        "-3.0E+10000000000000000000000+1.0i",
        5,
        10,
        Down,
        Up,
        "-b.0E+9999999999999999999999+e.78E+9999999999999999999999i",
        Greater,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        "-3.0E+10000000000000000000000+1.0i",
        5,
        10,
        Up,
        Down,
        "-b.8E+9999999999999999999999+e.74E+9999999999999999999999i",
        Less,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        "-3.0E+10000000000000000000000+1.0i",
        5,
        10,
        Nearest,
        Nearest,
        "-b.8E+9999999999999999999999+e.78E+9999999999999999999999i",
        Less,
        Greater,
    );
    test(
        "-1.0",
        "1.0+1.0E-10000000000000000000000i",
        5,
        10,
        Floor,
        Ceiling,
        "-2.4E-10000000000000000000019+4.48E-19i",
        Less,
        Greater,
    );
    test(
        "-1.0",
        "1.0+1.0E-10000000000000000000000i",
        5,
        10,
        Ceiling,
        Floor,
        "-2.2E-10000000000000000000019+4.46E-19i",
        Greater,
        Less,
    );
    test(
        "-1.0",
        "1.0+1.0E-10000000000000000000000i",
        5,
        10,
        Down,
        Up,
        "-2.2E-10000000000000000000019+4.48E-19i",
        Greater,
        Greater,
    );
    test(
        "-1.0",
        "1.0+1.0E-10000000000000000000000i",
        5,
        10,
        Up,
        Down,
        "-2.4E-10000000000000000000019+4.46E-19i",
        Less,
        Less,
    );
    test(
        "-1.0",
        "1.0+1.0E-10000000000000000000000i",
        5,
        10,
        Nearest,
        Nearest,
        "-2.2E-10000000000000000000019+4.48E-19i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        "-1.0+1.0E-10000000000000000000000i",
        5,
        10,
        Floor,
        Ceiling,
        "4.48E-19i",
        Equal,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        "-1.0+1.0E-10000000000000000000000i",
        5,
        10,
        Ceiling,
        Floor,
        "4.46E-19i",
        Equal,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        "-1.0+1.0E-10000000000000000000000i",
        5,
        10,
        Down,
        Up,
        "4.48E-19i",
        Equal,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        "-1.0+1.0E-10000000000000000000000i",
        5,
        10,
        Up,
        Down,
        "4.46E-19i",
        Equal,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        "-1.0+1.0E-10000000000000000000000i",
        5,
        10,
        Nearest,
        Nearest,
        "4.48E-19i",
        Equal,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        "-1.0+3.0E-10000000000000000000000i",
        5,
        10,
        Floor,
        Ceiling,
        "4.4E-10000000000000000000019+4.48E-19i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        "-1.0+3.0E-10000000000000000000000i",
        5,
        10,
        Ceiling,
        Floor,
        "4.8E-10000000000000000000019+4.46E-19i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        "-1.0+3.0E-10000000000000000000000i",
        5,
        10,
        Down,
        Up,
        "4.4E-10000000000000000000019+4.48E-19i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        "-1.0+3.0E-10000000000000000000000i",
        5,
        10,
        Up,
        Down,
        "4.8E-10000000000000000000019+4.46E-19i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        "-1.0+3.0E-10000000000000000000000i",
        5,
        10,
        Nearest,
        Nearest,
        "4.4E-10000000000000000000019+4.48E-19i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+3.0i",
        "-3.0E-10000000000000000000000+3.0i",
        5,
        10,
        Floor,
        Ceiling,
        "-1.0E-10000000000000000000000+3.01i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+3.0i",
        "-3.0E-10000000000000000000000+3.0i",
        5,
        10,
        Ceiling,
        Floor,
        "-f.8E-10000000000000000000001+3.0i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+3.0i",
        "-3.0E-10000000000000000000000+3.0i",
        5,
        10,
        Down,
        Up,
        "-f.8E-10000000000000000000001+3.01i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+3.0i",
        "-3.0E-10000000000000000000000+3.0i",
        5,
        10,
        Up,
        Down,
        "-1.0E-10000000000000000000000+3.0i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+3.0i",
        "-3.0E-10000000000000000000000+3.0i",
        5,
        10,
        Nearest,
        Nearest,
        "-1.0E-10000000000000000000000+3.0i",
        Less,
        Less,
    );
    test(
        "1.0+1.0i", "1.0-1.0i", 5, 10, Floor, Ceiling, "1.3", Less, Equal,
    );
    test(
        "1.0+1.0i", "1.0-1.0i", 5, 10, Ceiling, Floor, "1.4", Greater, Equal,
    );
    test("1.0+1.0i", "1.0-1.0i", 5, 10, Down, Up, "1.3", Less, Equal);
    test(
        "1.0+1.0i", "1.0-1.0i", 5, 10, Up, Down, "1.4", Greater, Equal,
    );
    test(
        "1.0+1.0i", "1.0-1.0i", 5, 10, Nearest, Nearest, "1.3", Less, Equal,
    );
    test(
        "1.0E+10000000000000000000000+3.0E+10000000000000000000000i",
        "1.0E-10000000000000000000000-3.0E-10000000000000000000000i",
        5,
        10,
        Floor,
        Ceiling,
        "2.2E+9999999999999999999981+6.6cE+9999999999999999999981i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+3.0E+10000000000000000000000i",
        "1.0E-10000000000000000000000-3.0E-10000000000000000000000i",
        5,
        10,
        Ceiling,
        Floor,
        "2.4E+9999999999999999999981+6.6aE+9999999999999999999981i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+3.0E+10000000000000000000000i",
        "1.0E-10000000000000000000000-3.0E-10000000000000000000000i",
        5,
        10,
        Down,
        Up,
        "2.2E+9999999999999999999981+6.6cE+9999999999999999999981i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+3.0E+10000000000000000000000i",
        "1.0E-10000000000000000000000-3.0E-10000000000000000000000i",
        5,
        10,
        Up,
        Down,
        "2.4E+9999999999999999999981+6.6aE+9999999999999999999981i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+3.0E+10000000000000000000000i",
        "1.0E-10000000000000000000000-3.0E-10000000000000000000000i",
        5,
        10,
        Nearest,
        Nearest,
        "2.2E+9999999999999999999981+6.6cE+9999999999999999999981i",
        Less,
        Greater,
    );
    test(
        "0.fffffffffffffffffffffffffffffff+1.0i",
        "1.0+0.fffffffffffffffffffffffffffffffi",
        5,
        10,
        Floor,
        Ceiling,
        "0.f8+1.0i",
        Less,
        Greater,
    );
    test(
        "0.fffffffffffffffffffffffffffffff+1.0i",
        "1.0+0.fffffffffffffffffffffffffffffffi",
        5,
        10,
        Ceiling,
        Floor,
        "1.0+0.ffci",
        Greater,
        Less,
    );
    test(
        "0.fffffffffffffffffffffffffffffff+1.0i",
        "1.0+0.fffffffffffffffffffffffffffffffi",
        5,
        10,
        Down,
        Up,
        "0.f8+1.0i",
        Less,
        Greater,
    );
    test(
        "0.fffffffffffffffffffffffffffffff+1.0i",
        "1.0+0.fffffffffffffffffffffffffffffffi",
        5,
        10,
        Up,
        Down,
        "1.0+0.ffci",
        Greater,
        Less,
    );
    test(
        "0.fffffffffffffffffffffffffffffff+1.0i",
        "1.0+0.fffffffffffffffffffffffffffffffi",
        5,
        10,
        Nearest,
        Nearest,
        "1.0+1.0i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0i",
        "-1.0000000000000000000000000000001-1.0i",
        5,
        10,
        Floor,
        Ceiling,
        "-0.04c+0.0484i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0i",
        "-1.0000000000000000000000000000001-1.0i",
        5,
        10,
        Ceiling,
        Floor,
        "-0.048+0.0482i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0i",
        "-1.0000000000000000000000000000001-1.0i",
        5,
        10,
        Down,
        Up,
        "-0.048+0.0484i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0i",
        "-1.0000000000000000000000000000001-1.0i",
        5,
        10,
        Up,
        Down,
        "-0.04c+0.0482i",
        Less,
        Less,
    );
    test(
        "1.0+1.0i",
        "-1.0000000000000000000000000000001-1.0i",
        5,
        10,
        Nearest,
        Nearest,
        "-0.048+0.0482i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0i",
        "-1.0000000000000000000000000000001+1.0i",
        5,
        10,
        Floor,
        Ceiling,
        "-7.0E-32+1.33i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0i",
        "-1.0000000000000000000000000000001+1.0i",
        5,
        10,
        Ceiling,
        Floor,
        "-6.cE-32+1.328i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0i",
        "-1.0000000000000000000000000000001+1.0i",
        5,
        10,
        Down,
        Up,
        "-6.cE-32+1.33i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0i",
        "-1.0000000000000000000000000000001+1.0i",
        5,
        10,
        Up,
        Down,
        "-7.0E-32+1.328i",
        Less,
        Less,
    );
    test(
        "1.0+1.0i",
        "-1.0000000000000000000000000000001+1.0i",
        5,
        10,
        Nearest,
        Nearest,
        "-7.0E-32+1.328i",
        Less,
        Less,
    );
    test(
        "1.0+1.0i",
        "2.0000000000000000000000000000001+2.0i",
        5,
        10,
        Floor,
        Ceiling,
        "1.7+1.75i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0i",
        "2.0000000000000000000000000000001+2.0i",
        5,
        10,
        Ceiling,
        Floor,
        "1.8+1.748i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0i",
        "2.0000000000000000000000000000001+2.0i",
        5,
        10,
        Down,
        Up,
        "1.7+1.75i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0i",
        "2.0000000000000000000000000000001+2.0i",
        5,
        10,
        Up,
        Down,
        "1.8+1.748i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0i",
        "2.0000000000000000000000000000001+2.0i",
        5,
        10,
        Nearest,
        Nearest,
        "1.7+1.75i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0i",
        "-2.0000000000000000000000000000001-2.0i",
        5,
        10,
        Floor,
        Ceiling,
        "-1.2+0.3d1i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0i",
        "-2.0000000000000000000000000000001-2.0i",
        5,
        10,
        Ceiling,
        Floor,
        "-1.1+0.3di",
        Greater,
        Less,
    );
    test(
        "1.0+1.0i",
        "-2.0000000000000000000000000000001-2.0i",
        5,
        10,
        Down,
        Up,
        "-1.1+0.3d1i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0i",
        "-2.0000000000000000000000000000001-2.0i",
        5,
        10,
        Up,
        Down,
        "-1.2+0.3di",
        Less,
        Less,
    );
    test(
        "1.0+1.0i",
        "-2.0000000000000000000000000000001-2.0i",
        5,
        10,
        Nearest,
        Nearest,
        "-1.1+0.3di",
        Greater,
        Less,
    );
}

// Inputs that reach each branch of the computation.
#[test]
fn agm_branches() {
    let test = |s,
                t,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let y = ComplexBigExponentFloat::from_string_base(16, t).unwrap();
        let (z, o_re, o_im) = x.agm_prec_round_ref_ref(&y, prec_re, prec_im, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_big_exponent_float",
            "({x:#x}).agm_prec_round_ref_ref({y:#x}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = \
             ({z:#x}, {o_re:?}, {o_im:?})"
        );
        assert!(z.is_valid());
        assert_eq!(z.to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    // - x = 0, y = 0, or x = -y
    test(
        "0.0", "1.0+2.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal,
    );
    test(
        "1.0+2.0i", "0.0", 10, 5, Nearest, Floor, "0.0", Equal, Equal,
    );
    test(
        "1.0+2.0i",
        "-1.0-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    // - y / x is positive, and x and y are not imaginary
    test(
        "1.0+2.0i",
        "3.0+6.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.dd+3.ai",
        Less,
        Less,
    );
    test("-1.0", "-2.0", 10, 5, Nearest, Floor, "-1.75", Less, Equal);
    test(
        "-1.0-2.0i",
        "-1.0-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.0-2.0i",
        Equal,
        Equal,
    );
    // - x and y are imaginary, and y / x is positive
    test("2.0i", "5.0i", 10, 5, Nearest, Floor, "3.4i", Equal, Less);
    test(
        "-2.0i", "-5.0i", 10, 5, Nearest, Floor, "-3.6i", Equal, Less,
    );
    // - y / x is negative and |x| > |y|
    test(
        "3.0",
        "-1.0",
        10,
        5,
        Nearest,
        Floor,
        "0.b5+0.ei",
        Greater,
        Less,
    );
    test(
        "3.0i",
        "-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.e78+0.bi",
        Less,
        Less,
    );
    test(
        "3.0+6.0i",
        "-1.0-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.1a+2.4i",
        Greater,
        Less,
    );
    // - y / x is negative and |x| < |y|
    test(
        "1.0",
        "-3.0",
        10,
        5,
        Nearest,
        Floor,
        "-0.b5-0.e8i",
        Less,
        Less,
    );
    test(
        "1.0i",
        "-3.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.e78-0.b8i",
        Greater,
        Less,
    );
    test(
        "1.0+2.0i",
        "-3.0-6.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.1a-2.6i",
        Less,
        Less,
    );
    // - the first approximation is accurate enough; b_1 is the principal root
    test(
        "1.0+1.0i",
        "3.0-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "2.09+0.3ci",
        Less,
        Less,
    );
    test(
        "1.0",
        "-3.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.7ee+1.3i",
        Less,
        Less,
    );
    // - the first approximation is accurate enough; b_1 is the negative of the principal root
    test(
        "-1.0+1.0i",
        "-3.0-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-2.09+0.3ci",
        Greater,
        Less,
    );
    test(
        "-3.0+1.0i",
        "1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.478+1.3i",
        Greater,
        Less,
    );
    // - y is the conjugate of x
    test(
        "1.0+2.0i", "1.0-2.0i", 10, 5, Nearest, Floor, "1.8e8", Greater, Equal,
    );
    test(
        "-1.0+2.0i",
        "-1.0-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.8e8",
        Less,
        Equal,
    );
    // - y is the negative of the conjugate of x
    test(
        "1.0+2.0i",
        "-1.0+2.0i",
        10,
        5,
        Nearest,
        Floor,
        "2.0i",
        Equal,
        Less,
    );
    test(
        "1.0-2.0i",
        "-1.0-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "-2.2i",
        Equal,
        Less,
    );
    // - a part of the AGM is extremely small
    test(
        "1.0+1.0E-10000000000000000000000i",
        "3.0",
        10,
        5,
        Nearest,
        Floor,
        "1.dd+b.0E-10000000000000000000001i",
        Less,
        Less,
    );
    test(
        "1.0+2.0i",
        "1.0-2.000000000000000000000000000001i",
        10,
        5,
        Nearest,
        Floor,
        "1.8e8-6.8E-31i",
        Greater,
        Less,
    );
    test(
        "1.0",
        "-2.0+1.0E-10000000000000000000000i",
        10,
        5,
        Nearest,
        Floor,
        "-0.6c4+0.a8i",
        Greater,
        Less,
    );
    // - a part of the AGM is extremely close to that of a_1
    test(
        "1.0+1.0i",
        "1.000000000000000000000000000001+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.0+1.0i",
        Less,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        "1.0-1.0E-10000000000000000000000i",
        10,
        5,
        Nearest,
        Floor,
        "1.0",
        Less,
        Equal,
    );
    // - the errors are too large at first
    test(
        "1.0+1.0i",
        "-1.000000000000000000000000000000000000000000000001-1.0i",
        64,
        64,
        Nearest,
        Floor,
        "-0.02fc0d46dafc062808+0.02f33f08cc78a8c674i",
        Greater,
        Less,
    );
}

// A part of the AGM is 0, which only becomes apparent after the first step. These rows are not
// recorded for Azurite, which returns NaN for them.
#[test]
fn agm_zero_part() {
    let test = |s,
                t,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let y = ComplexBigExponentFloat::from_string_base(16, t).unwrap();
        let (z, o_re, o_im) = x.agm_prec_round_ref_ref(&y, prec_re, prec_im, rm_re, rm_im);
        assert!(z.is_valid());
        assert_eq!(z.to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    // - b_1 is the conjugate of a_1
    test(
        "8.0+6.0i", "-2.0i", 10, 5, Nearest, Floor, "4.3c", Greater, Equal,
    );
    test(
        "-8.0-6.0i",
        "2.0i",
        10,
        5,
        Nearest,
        Floor,
        "-4.3c",
        Less,
        Equal,
    );
    // - b_1 is the negative of the conjugate of a_1
    test(
        "2.0",
        "-6.0-8.0i",
        10,
        5,
        Nearest,
        Floor,
        "-4.4i",
        Equal,
        Less,
    );
    test(
        "-2.0", "6.0+8.0i", 10, 5, Nearest, Floor, "4.0i", Equal, Less,
    );
}
