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
use malachite_base::num::elliptic::traits::{Agm, AgmAssign};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::test_util::generators::{
    complex_float_agm_part_precs_and_rms_gen, complex_float_agm_rms_gen, complex_float_pair_gen,
    complex_float_pair_part_precs_gen,
};
use malachite_float::{
    BigExponentFloat, ComparableComplexFloatRef, ComplexBigExponentFloat, ComplexFloat,
};
use std::cmp::Ordering::{self, *};
use std::cmp::max;

// Whether x and y are on the branch cut of the AGM: x and y are finite, and y / x is negative.
fn is_on_cut(x: &ComplexFloat, y: &ComplexFloat) -> bool {
    if ![&x.real, &x.imaginary, &y.real, &y.imaginary]
        .iter()
        .all(|x| x.is_finite())
        || *x == 0u32
        || *y == 0u32
    {
        return false;
    }
    let (x, y) = (
        ComplexBigExponentFloat::from(x),
        ComplexBigExponentFloat::from(y),
    );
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
        let x = ComplexFloat::from_str(s).unwrap();
        let y = ComplexFloat::from_str(t).unwrap();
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
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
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
        "1.0#1-1.0#1i",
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
        "2.0#1-2.0#1i",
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
        "1.0#1-2.0#1i",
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
        "2.0#1-1.0#1i",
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
        "1.0#1-1.0#1i",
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
        "1.0#1-1.1269292000215565175159754526312#100i",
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
        "2.0#1-1.1269292000215565175159754526327#100i",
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
        "1.0#1-1.1269292000215565175159754526327#100i",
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
        "2.0#1-1.1269292000215565175159754526312#100i",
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
        "1.0#1-1.1269292000215565175159754526327#100i",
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
        "1.3184250578790125826342223146626#100-1.0#1i",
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
        "1.3184250578790125826342223146641#100-2.0#1i",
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
        "1.3184250578790125826342223146626#100-2.0#1i",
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
        "1.3184250578790125826342223146641#100-1.0#1i",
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
        "1.3184250578790125826342223146626#100-1.0#1i",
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
        "1.3184242#20-1.1269292000215565#53i",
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
        "1.3184261#20-1.1269292000215567#53i",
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
        "1.3184242#20-1.1269292000215567#53i",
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
        "1.3184261#20-1.1269292000215565#53i",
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
        "1.3184242#20-1.1269292000215565#53i",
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
        "-0.0",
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
        "-0.0-0.0i",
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
        "-2.0-0.0i",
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
        "-0.0-5.0i",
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
        "-0.0",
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
        "-0.0-0.0i",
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
        "-2.0-0.0i",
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
        "-0.0-5.0i",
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
        "-0.0",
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
        "-0.0-0.0i",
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
        "-2.0-0.0i",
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
        "-0.0-5.0i",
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
        "Infinity",
        "-0.0",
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
        "-0.0-0.0i",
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
        "-2.0-0.0i",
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
        "-0.0-5.0i",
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
        "Infinity-0.0i",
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
        "Infinity-0.0i",
        "Infinity",
        10,
        5,
        Nearest,
        Floor,
        "Infinity",
        Equal,
        Equal,
    );
    test(
        "Infinity-0.0i",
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
        "Infinity-0.0i",
        "-0.0",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity-0.0i",
        "-0.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity-0.0i",
        "2.0",
        10,
        5,
        Nearest,
        Floor,
        "Infinity",
        Equal,
        Equal,
    );
    test(
        "Infinity-0.0i",
        "-2.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity-0.0i",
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
        "Infinity-0.0i",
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
        "Infinity-0.0i",
        "-0.0-5.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity-0.0i",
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
        "Infinity-0.0i",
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
        "Infinity-0.0i",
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
        "-0.0",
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
        "-0.0-0.0i",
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
        "-2.0-0.0i",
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
        "-0.0-5.0i",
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
        "-0.0",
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
        "-0.0-0.0i",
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
        "-2.0-0.0i",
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
        "-0.0-5.0i",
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
        "-0.0-Infinity*i",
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
        "-0.0-Infinity*i",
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
        "-0.0-Infinity*i",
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
        "-0.0-Infinity*i",
        "-0.0",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-0.0-Infinity*i",
        "-0.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-0.0-Infinity*i",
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
        "-0.0-Infinity*i",
        "-2.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-0.0-Infinity*i",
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
        "-0.0-Infinity*i",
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
        "-0.0-Infinity*i",
        "-0.0-5.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-0.0-Infinity*i",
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
        "-0.0-Infinity*i",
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
        "-0.0-Infinity*i",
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
        "-0.0",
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
        "-0.0-0.0i",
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
        "-2.0-0.0i",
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
        "-0.0-5.0i",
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
    test("0.0", "-0.0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "0.0",
        "-0.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test("0.0", "2.0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "0.0",
        "-2.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test("0.0", "-1.5", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("0.0", "2.5i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "0.0",
        "-0.0-5.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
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
        "-0.0-0.0i",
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
        "-0.0-0.0i",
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
        "-0.0-0.0i",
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
        "-0.0-0.0i",
        "-0.0",
        10,
        5,
        Nearest,
        Floor,
        "-0.0",
        Equal,
        Equal,
    );
    test(
        "-0.0-0.0i",
        "-0.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "-0.0-0.0i",
        "2.0",
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-0.0-0.0i",
        "-2.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "-0.0-0.0i",
        "-1.5",
        10,
        5,
        Nearest,
        Floor,
        "-0.0",
        Equal,
        Equal,
    );
    test(
        "-0.0-0.0i",
        "2.5i",
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-0.0-0.0i",
        "-0.0-5.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "-0.0-0.0i",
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
        "-0.0-0.0i",
        "-6.0-8.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "-0.0-0.0i",
        "0.75-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0i",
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
    test("2.0", "-0.0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "2.0",
        "-0.0-0.0i",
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
        "2.0",
        10,
        5,
        Nearest,
        Floor,
        "2.0000#10",
        Equal,
        Equal,
    );
    test(
        "2.0",
        "-2.0-0.0i",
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
        "-1.5",
        10,
        5,
        Nearest,
        Floor,
        "0.31738#10+0.656#5i",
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
        "1.2754#10+1.38#5i",
        Less,
        Less,
    );
    test(
        "2.0",
        "-0.0-5.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.6113#10-2.50#5i",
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
        "2.6719#10+1.69#5i",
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
        "-4.25#5i",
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
        "1.3301#10-0.328#5i",
        Less,
        Less,
    );
    test(
        "2.0-0.0i",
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
        "2.0-0.0i", "Infinity", 10, 5, Nearest, Floor, "Infinity", Equal, Equal,
    );
    test(
        "2.0-0.0i",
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
        "2.0-0.0i", "-0.0", 10, 5, Nearest, Floor, "0.0", Equal, Equal,
    );
    test(
        "2.0-0.0i",
        "-0.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0i",
        Equal,
        Equal,
    );
    test(
        "2.0-0.0i",
        "2.0",
        10,
        5,
        Nearest,
        Floor,
        "2.0000#10",
        Equal,
        Equal,
    );
    test(
        "2.0-0.0i",
        "-2.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0i",
        Equal,
        Equal,
    );
    test(
        "2.0-0.0i",
        "-1.5",
        10,
        5,
        Nearest,
        Floor,
        "0.31738#10+0.656#5i",
        Greater,
        Less,
    );
    test(
        "2.0-0.0i",
        "2.5i",
        10,
        5,
        Nearest,
        Floor,
        "1.2754#10+1.38#5i",
        Less,
        Less,
    );
    test(
        "2.0-0.0i",
        "-0.0-5.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.6113#10-2.50#5i",
        Less,
        Less,
    );
    test(
        "2.0-0.0i",
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "2.6719#10+1.69#5i",
        Less,
        Less,
    );
    test(
        "2.0-0.0i",
        "-6.0-8.0i",
        10,
        5,
        Nearest,
        Floor,
        "-4.25#5i",
        Equal,
        Less,
    );
    test(
        "2.0-0.0i",
        "0.75-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "1.3301#10-0.328#5i",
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
    test("-3.0", "-0.0", 10, 5, Nearest, Floor, "-0.0", Equal, Equal);
    test(
        "-3.0",
        "-0.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0",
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
        "-0.53613#10-1.06#5i",
        Greater,
        Less,
    );
    test(
        "-3.0",
        "-2.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-2.4766#10",
        Less,
        Equal,
    );
    test(
        "-3.0",
        "-1.5",
        10,
        5,
        Nearest,
        Floor,
        "-2.1836#10",
        Greater,
        Equal,
    );
    test(
        "-3.0",
        "2.5i",
        10,
        5,
        Nearest,
        Floor,
        "-1.7129#10+1.56#5i",
        Greater,
        Less,
    );
    test(
        "-3.0",
        "-0.0-5.0i",
        10,
        5,
        Nearest,
        Floor,
        "-2.0938#10-2.75#5i",
        Less,
        Less,
    );
    test(
        "-3.0",
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.75195#10+2.62#5i",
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
        "-4.7266#10-3.25#5i",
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
        "-0.90332#10-0.938#5i",
        Less,
        Less,
    );
    test(
        "-3.0-0.0i",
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
        "-3.0-0.0i",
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
        "-3.0-0.0i",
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
        "-3.0-0.0i",
        "-0.0",
        10,
        5,
        Nearest,
        Floor,
        "-0.0",
        Equal,
        Equal,
    );
    test(
        "-3.0-0.0i",
        "-0.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "-3.0-0.0i",
        "2.0",
        10,
        5,
        Nearest,
        Floor,
        "-0.53613#10-1.06#5i",
        Greater,
        Less,
    );
    test(
        "-3.0-0.0i",
        "-2.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-2.4766#10-0.0i",
        Less,
        Equal,
    );
    test(
        "-3.0-0.0i",
        "-1.5",
        10,
        5,
        Nearest,
        Floor,
        "-2.1836#10",
        Greater,
        Equal,
    );
    test(
        "-3.0-0.0i",
        "2.5i",
        10,
        5,
        Nearest,
        Floor,
        "-1.7129#10+1.56#5i",
        Greater,
        Less,
    );
    test(
        "-3.0-0.0i",
        "-0.0-5.0i",
        10,
        5,
        Nearest,
        Floor,
        "-2.0938#10-2.75#5i",
        Less,
        Less,
    );
    test(
        "-3.0-0.0i",
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.75195#10+2.62#5i",
        Greater,
        Less,
    );
    test(
        "-3.0-0.0i",
        "-6.0-8.0i",
        10,
        5,
        Nearest,
        Floor,
        "-4.7266#10-3.25#5i",
        Greater,
        Less,
    );
    test(
        "-3.0-0.0i",
        "0.75-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "-0.90332#10-0.938#5i",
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
    test("3.0i", "-0.0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "3.0i",
        "-0.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.0",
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
        "1.3496#10+1.56#5i",
        Greater,
        Less,
    );
    test(
        "3.0i",
        "-2.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.3496#10+1.56#5i",
        Less,
        Less,
    );
    test(
        "3.0i",
        "-1.5",
        10,
        5,
        Nearest,
        Floor,
        "-1.1133#10+1.50#5i",
        Greater,
        Less,
    );
    test(
        "3.0i", "2.5i", 10, 5, Nearest, Floor, "2.62#5i", Equal, Less,
    );
    test(
        "3.0i",
        "-0.0-5.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.6934#10-0.969#5i",
        Greater,
        Less,
    );
    test(
        "3.0i",
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.3633#10+3.50#5i",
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
        "-4.3203#10-0.625#5i",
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
        "0.91992#10+1.06#5i",
        Less,
        Less,
    );
    test(
        "-0.0-3.0i",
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
        "-0.0-3.0i",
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
        "-0.0-3.0i",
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
        "-0.0-3.0i",
        "-0.0",
        10,
        5,
        Nearest,
        Floor,
        "-0.0",
        Equal,
        Equal,
    );
    test(
        "-0.0-3.0i",
        "-0.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "-0.0-3.0i",
        "2.0",
        10,
        5,
        Nearest,
        Floor,
        "1.3496#10-1.62#5i",
        Greater,
        Less,
    );
    test(
        "-0.0-3.0i",
        "-2.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.3496#10-1.62#5i",
        Less,
        Less,
    );
    test(
        "-0.0-3.0i",
        "-1.5",
        10,
        5,
        Nearest,
        Floor,
        "-1.1133#10-1.56#5i",
        Greater,
        Less,
    );
    test(
        "-0.0-3.0i",
        "2.5i",
        10,
        5,
        Nearest,
        Floor,
        "0.97168#10-0.406#5i",
        Less,
        Less,
    );
    test(
        "-0.0-3.0i",
        "-0.0-5.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0-4.00#5i",
        Equal,
        Less,
    );
    test(
        "-0.0-3.0i",
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "2.5352#10-0.180#5i",
        Greater,
        Less,
    );
    test(
        "-0.0-3.0i",
        "-6.0-8.0i",
        10,
        5,
        Nearest,
        Floor,
        "-2.3516#10-5.50#5i",
        Greater,
        Less,
    );
    test(
        "-0.0-3.0i",
        "0.75-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "0.58301#10-1.62#5i",
        Greater,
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
        "3.0+4.0i", "-0.0", 10, 5, Nearest, Floor, "0.0", Equal, Equal,
    );
    test(
        "3.0+4.0i",
        "-0.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.0",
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
        "2.6719#10+1.69#5i",
        Less,
        Less,
    );
    test(
        "3.0+4.0i",
        "-2.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.36865#10+2.38#5i",
        Greater,
        Less,
    );
    test(
        "3.0+4.0i",
        "-1.5",
        10,
        5,
        Nearest,
        Floor,
        "-0.18335#10+2.25#5i",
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
        "1.3086#10+3.25#5i",
        Less,
        Less,
    );
    test(
        "3.0+4.0i",
        "-0.0-5.0i",
        10,
        5,
        Nearest,
        Floor,
        "2.8906#10-0.969#5i",
        Greater,
        Less,
    );
    test(
        "3.0+4.0i",
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "3.0000#10+4.00#5i",
        Equal,
        Equal,
    );
    test(
        "3.0+4.0i",
        "-6.0-8.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.3770#10-3.75#5i",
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
        "2.0352#10+1.00#5i",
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
        "-0.0",
        10,
        5,
        Nearest,
        Floor,
        "-0.0",
        Equal,
        Equal,
    );
    test(
        "-3.0-4.0i",
        "-0.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0-0.0i",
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
        "0.36865#10-2.50#5i",
        Less,
        Less,
    );
    test(
        "-3.0-4.0i",
        "-2.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-2.6719#10-1.75#5i",
        Greater,
        Less,
    );
    test(
        "-3.0-4.0i",
        "-1.5",
        10,
        5,
        Nearest,
        Floor,
        "-2.3633#10-1.62#5i",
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
        "-2.4297#10+0.00562#5i",
        Greater,
        Less,
    );
    test(
        "-3.0-4.0i",
        "-0.0-5.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.5410#10-4.75#5i",
        Less,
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
        "-4.3672#10-6.00#5i",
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
        "-0.36133#10-2.25#5i",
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
        "3.0-4.0i", "-0.0", 10, 5, Nearest, Floor, "0.0", Equal, Equal,
    );
    test(
        "3.0-4.0i",
        "-0.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0i",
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
        "2.6719#10-1.75#5i",
        Less,
        Less,
    );
    test(
        "3.0-4.0i",
        "-2.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.36865#10-2.50#5i",
        Greater,
        Less,
    );
    test(
        "3.0-4.0i",
        "-1.5",
        10,
        5,
        Nearest,
        Floor,
        "-0.18335#10-2.38#5i",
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
        "2.4297#10+0.00562#5i",
        Less,
        Less,
    );
    test(
        "3.0-4.0i",
        "-0.0-5.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.5410#10-4.75#5i",
        Greater,
        Less,
    );
    test(
        "3.0-4.0i",
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "3.9375#10",
        Greater,
        Equal,
    );
    test(
        "3.0-4.0i",
        "-6.0-8.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.77930#10-6.75#5i",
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
        "1.7070#10-1.88#5i",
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
        "-0.0",
        10,
        5,
        Nearest,
        Floor,
        "-0.0",
        Equal,
        Equal,
    );
    test(
        "-3.0+4.0i",
        "-0.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0",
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
        "0.36865#10+2.38#5i",
        Less,
        Less,
    );
    test(
        "-3.0+4.0i",
        "-2.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-2.6719#10+1.69#5i",
        Greater,
        Less,
    );
    test(
        "-3.0+4.0i",
        "-1.5",
        10,
        5,
        Nearest,
        Floor,
        "-2.3633#10+1.56#5i",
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
        "-1.3086#10+3.25#5i",
        Greater,
        Less,
    );
    test(
        "-3.0+4.0i",
        "-0.0-5.0i",
        10,
        5,
        Nearest,
        Floor,
        "-2.8906#10-0.969#5i",
        Less,
        Less,
    );
    test(
        "-3.0+4.0i",
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "4.25#5i",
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
        "-5.7812#10-1.12#5i",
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
        "0.18091#10+1.81#5i",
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
        "6.0+8.0i", "-0.0", 10, 5, Nearest, Floor, "0.0", Equal, Equal,
    );
    test(
        "6.0+8.0i",
        "-0.0-0.0i",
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
        "2.0",
        10,
        5,
        Nearest,
        Floor,
        "4.0391#10+2.88#5i",
        Less,
        Less,
    );
    test(
        "6.0+8.0i",
        "-2.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "4.00#5i",
        Equal,
        Less,
    );
    test(
        "6.0+8.0i",
        "-1.5",
        10,
        5,
        Nearest,
        Floor,
        "0.18335#10+3.88#5i",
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
        "2.2656#10+5.00#5i",
        Less,
        Less,
    );
    test(
        "6.0+8.0i",
        "-0.0-5.0i",
        10,
        5,
        Nearest,
        Floor,
        "4.8594#10-0.0117#5i",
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
        "4.3672#10+5.75#5i",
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
        "3.2891#10+2.00#5i",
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
        "-0.0",
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "0.5-0.25i",
        "-0.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0i",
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
        "1.1387#10-0.188#5i",
        Greater,
        Less,
    );
    test(
        "0.5-0.25i",
        "-2.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.57422#10-0.625#5i",
        Less,
        Less,
    );
    test(
        "0.5-0.25i",
        "-1.5",
        10,
        5,
        Nearest,
        Floor,
        "-0.41846#10-0.500#5i",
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
        "0.65137#10+0.906#5i",
        Less,
        Less,
    );
    test(
        "0.5-0.25i",
        "-0.0-5.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.61719#10-2.12#5i",
        Greater,
        Less,
    );
    test(
        "0.5-0.25i",
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.7402#10+1.06#5i",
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
        "-0.85645#10-3.38#5i",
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
        "0.61914#10-0.375#5i",
        Less,
        Less,
    );
    test(
        "3.0+4.0i",
        "3.0-4.0i",
        10,
        5,
        Nearest,
        Floor,
        "3.9375#10",
        Greater,
        Equal,
    );
    test(
        "3.0+4.0i",
        "-3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "4.25#5i",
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
        "0.42285#10+0.656#5i",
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
        "0.42285#10+0.656#5i",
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
        "0.42285#10-0.688#5i",
        Less,
        Less,
    );
    test(
        "3.0+4.0i",
        "3.0+4.0i",
        20,
        20,
        Exact,
        Exact,
        "3.0000000#20+4.0000000#20i",
        Equal,
        Equal,
    );
    test("2.0", "-2.0", 20, 20, Exact, Exact, "0.0", Equal, Equal);
    test(
        "1.0+2.0i",
        "1.0-2.0i",
        20,
        20,
        Nearest,
        Exact,
        "1.5560875#20",
        Greater,
        Equal,
    );
    test(
        "1.0+2.0i",
        "-1.0+2.0i",
        20,
        20,
        Exact,
        Nearest,
        "2.1163864#20i",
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
        "3.9362373#20",
        Greater,
        Equal,
    );
}

#[test]
fn test_agm_prec() {
    let test =
        |s, t, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexFloat::from_str(s).unwrap();
            let y = ComplexFloat::from_str(t).unwrap();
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
                assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        1,
        1,
        "1.0#1-1.0#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        1,
        100,
        "1.0#1-1.1269292000215565175159754526327#100i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        100,
        1,
        "1.3184250578790125826342223146626#100-1.0#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        20,
        53,
        "1.3184242#20-1.1269292000215565#53i",
        Less,
        Greater,
    );
    test("NaN", "NaN", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN", "-1.5", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("2.0+NaN*i", "Infinity", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("2.0+NaN*i", "2.5i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test(
        "NaN+Infinity*i",
        "-Infinity",
        10,
        5,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN+Infinity*i",
        "-0.0-5.0i",
        10,
        5,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("Infinity", "-0.0", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity", "3.0+4.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test(
        "Infinity-0.0i",
        "-0.0-0.0i",
        10,
        5,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity-0.0i",
        "-6.0-8.0i",
        10,
        5,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("-Infinity", "2.0", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity", "0.75-0.5i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity*i", "-2.0-0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-0.0-Infinity*i", "NaN", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-0.0-Infinity*i", "-1.5", 10, 5, "NaN+NaN*i", Equal, Equal);
    test(
        "Infinity+2.0i",
        "Infinity",
        10,
        5,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("Infinity+2.0i", "2.5i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("0.0", "-Infinity", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("0.0", "-0.0-5.0i", 10, 5, "0.0", Equal, Equal);
    test("-0.0-0.0i", "-0.0", 10, 5, "-0.0", Equal, Equal);
    test("-0.0-0.0i", "3.0+4.0i", 10, 5, "0.0", Equal, Equal);
    test("2.0", "-0.0-0.0i", 10, 5, "0.0", Equal, Equal);
    test("2.0", "-6.0-8.0i", 10, 5, "-4.25#5i", Equal, Less);
    test("2.0-0.0i", "2.0", 10, 5, "2.0000#10", Equal, Equal);
    test(
        "2.0-0.0i",
        "0.75-0.5i",
        10,
        5,
        "1.3301#10-0.328#5i",
        Less,
        Less,
    );
    test("-3.0", "-2.0-0.0i", 10, 5, "-2.4766#10", Less, Equal);
    test("-3.0-0.0i", "NaN", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-3.0-0.0i", "-1.5", 10, 5, "-2.1836#10", Greater, Equal);
    test("3.0i", "Infinity", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("3.0i", "2.5i", 10, 5, "2.75#5i", Equal, Greater);
    test("-0.0-3.0i", "-Infinity", 10, 5, "NaN+NaN*i", Equal, Equal);
    test(
        "-0.0-3.0i",
        "-0.0-5.0i",
        10,
        5,
        "-0.0-3.88#5i",
        Equal,
        Greater,
    );
    test("3.0+4.0i", "-0.0", 10, 5, "0.0", Equal, Equal);
    test(
        "3.0+4.0i",
        "3.0+4.0i",
        10,
        5,
        "3.0000#10+4.00#5i",
        Equal,
        Equal,
    );
    test("-3.0-4.0i", "-0.0-0.0i", 10, 5, "-0.0-0.0i", Equal, Equal);
    test(
        "-3.0-4.0i",
        "-6.0-8.0i",
        10,
        5,
        "-4.3672#10-5.75#5i",
        Greater,
        Greater,
    );
    test("3.0-4.0i", "2.0", 10, 5, "2.6719#10-1.69#5i", Less, Greater);
    test(
        "3.0-4.0i",
        "0.75-0.5i",
        10,
        5,
        "1.7070#10-1.81#5i",
        Less,
        Greater,
    );
    test(
        "-3.0+4.0i",
        "-2.0-0.0i",
        10,
        5,
        "-2.6719#10+1.69#5i",
        Greater,
        Less,
    );
    test("6.0+8.0i", "NaN", 10, 5, "NaN+NaN*i", Equal, Equal);
    test(
        "6.0+8.0i",
        "-1.5",
        10,
        5,
        "0.18335#10+4.00#5i",
        Less,
        Greater,
    );
    test("0.5-0.25i", "Infinity", 10, 5, "NaN+NaN*i", Equal, Equal);
    test(
        "0.5-0.25i",
        "2.5i",
        10,
        5,
        "0.65137#10+0.906#5i",
        Less,
        Less,
    );
    test("3.0+4.0i", "-3.0-4.0i", 10, 5, "0.0", Equal, Equal);
}

#[test]
fn test_agm_round() {
    let test = |s, t, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        let y = ComplexFloat::from_str(t).unwrap();
        let mut z_1 = x.clone();
        let (o_re_1, o_im_1) = z_1.agm_round_assign(y.clone(), rm_re, rm_im);
        let mut z_2 = x.clone();
        let (o_re_2, o_im_2) = z_2.agm_round_assign_ref(&y, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.clone().agm_round(y.clone(), rm_re, rm_im),
            x.clone().agm_round_val_ref(&y, rm_re, rm_im),
            x.agm_round_ref_val(y.clone(), rm_re, rm_im),
            x.agm_round_ref_ref(&y, rm_re, rm_im),
            (z_1, o_re_1, o_im_1),
            (z_2, o_re_2, o_im_2),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        Floor,
        Ceiling,
        "1.318425044#27-1.126929194#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        Ceiling,
        Floor,
        "1.318425059#27-1.126929209#27i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        Down,
        Up,
        "1.318425044#27-1.126929209#27i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        Up,
        Down,
        "1.318425059#27-1.126929194#27i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        Nearest,
        Nearest,
        "1.318425059#27-1.126929194#27i",
        Greater,
        Greater,
    );
    test("NaN", "NaN", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN", "-1.5", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "2.0+NaN*i",
        "Infinity",
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "2.0+NaN*i",
        "2.5i",
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN+Infinity*i",
        "-Infinity",
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN+Infinity*i",
        "-0.0-5.0i",
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "-0.0",
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "3.0+4.0i",
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity-0.0i",
        "-0.0-0.0i",
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity-0.0i",
        "-6.0-8.0i",
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "2.0",
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "0.75-0.5i",
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity*i",
        "-2.0-0.0i",
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-0.0-Infinity*i",
        "NaN",
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-0.0-Infinity*i",
        "-1.5",
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity+2.0i",
        "Infinity",
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity+2.0i",
        "2.5i",
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "0.0",
        "-Infinity",
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("0.0", "-0.0-5.0i", Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0-0.0i", "-0.0", Nearest, Floor, "-0.0", Equal, Equal);
    test("-0.0-0.0i", "3.0+4.0i", Nearest, Floor, "0.0", Equal, Equal);
    test("2.0", "-0.0-0.0i", Nearest, Floor, "0.0", Equal, Equal);
    test("2.0", "-6.0-8.0i", Nearest, Floor, "-6.0#2i", Equal, Less);
    test("2.0-0.0i", "2.0", Nearest, Floor, "2.0#1", Equal, Equal);
    test(
        "2.0-0.0i",
        "0.75-0.5i",
        Nearest,
        Floor,
        "1.5#2-0.38#2i",
        Greater,
        Less,
    );
    test(
        "-3.0",
        "-2.0-0.0i",
        Nearest,
        Floor,
        "-2.0#2",
        Greater,
        Equal,
    );
    test(
        "-3.0-0.0i",
        "NaN",
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-3.0-0.0i",
        "-1.5",
        Nearest,
        Floor,
        "-2.0#2",
        Greater,
        Equal,
    );
    test(
        "3.0i",
        "Infinity",
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("3.0i", "2.5i", Nearest, Floor, "2.5#3i", Equal, Less);
    test(
        "-0.0-3.0i",
        "-Infinity",
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-0.0-3.0i",
        "-0.0-5.0i",
        Nearest,
        Floor,
        "-0.0-4.0#3i",
        Equal,
        Less,
    );
    test("3.0+4.0i", "-0.0", Nearest, Floor, "0.0", Equal, Equal);
    test(
        "3.0+4.0i",
        "3.0+4.0i",
        Nearest,
        Floor,
        "3.0#2+4.0#2i",
        Equal,
        Equal,
    );
    test(
        "-3.0-4.0i",
        "-0.0-0.0i",
        Nearest,
        Floor,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "-3.0-4.0i",
        "-6.0-8.0i",
        Nearest,
        Floor,
        "-4.0#2-6.0#2i",
        Greater,
        Less,
    );
    test(
        "3.0-4.0i",
        "2.0",
        Nearest,
        Floor,
        "3.0#2-2.0#2i",
        Greater,
        Less,
    );
    test(
        "3.0-4.0i",
        "0.75-0.5i",
        Nearest,
        Floor,
        "1.5#2-2.0#2i",
        Less,
        Less,
    );
    test(
        "-3.0+4.0i",
        "-2.0-0.0i",
        Nearest,
        Floor,
        "-3.0#2+1.5#2i",
        Less,
        Less,
    );
    test("6.0+8.0i", "NaN", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "6.0+8.0i",
        "-1.5",
        Nearest,
        Floor,
        "0.19#2+3.0#2i",
        Greater,
        Less,
    );
    test(
        "0.5-0.25i",
        "Infinity",
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "0.5-0.25i",
        "2.5i",
        Nearest,
        Floor,
        "0.62#3+0.88#3i",
        Less,
        Less,
    );
    test("3.0+4.0i", "-3.0-4.0i", Nearest, Floor, "0.0", Equal, Equal);
}

#[test]
#[should_panic]
fn agm_prec_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.agm_prec_round(y, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn agm_prec_round_val_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.agm_prec_round_val_ref(&y, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn agm_prec_round_ref_val_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.agm_prec_round_ref_val(y, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn agm_prec_round_ref_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.agm_prec_round_ref_ref(&y, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn agm_prec_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.agm_prec_round_assign(y, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn agm_prec_round_assign_ref_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.agm_prec_round_assign_ref(&y, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn agm_prec_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.agm_prec_round(y, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn agm_prec_round_val_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.agm_prec_round_val_ref(&y, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn agm_prec_round_ref_val_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.agm_prec_round_ref_val(y, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn agm_prec_round_ref_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.agm_prec_round_ref_ref(&y, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn agm_prec_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.agm_prec_round_assign(y, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn agm_prec_round_assign_ref_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.agm_prec_round_assign_ref(&y, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn agm_prec_round_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.agm_prec_round(y, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn agm_prec_round_val_ref_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.agm_prec_round_val_ref(&y, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn agm_prec_round_ref_val_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.agm_prec_round_ref_val(y, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn agm_prec_round_ref_ref_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.agm_prec_round_ref_ref(&y, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn agm_prec_round_assign_fail_3() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.agm_prec_round_assign(y, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn agm_prec_round_assign_ref_fail_3() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.agm_prec_round_assign_ref(&y, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn agm_prec_round_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.agm_prec_round(y, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn agm_prec_round_val_ref_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.agm_prec_round_val_ref(&y, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn agm_prec_round_ref_val_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.agm_prec_round_ref_val(y, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn agm_prec_round_ref_ref_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.agm_prec_round_ref_ref(&y, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn agm_prec_round_assign_fail_4() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.agm_prec_round_assign(y, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn agm_prec_round_assign_ref_fail_4() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.agm_prec_round_assign_ref(&y, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn agm_prec_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.agm_prec(y, 0, 10);
}

#[test]
#[should_panic]
fn agm_prec_val_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.agm_prec_val_ref(&y, 0, 10);
}

#[test]
#[should_panic]
fn agm_prec_ref_val_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.agm_prec_ref_val(y, 0, 10);
}

#[test]
#[should_panic]
fn agm_prec_ref_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.agm_prec_ref_ref(&y, 0, 10);
}

#[test]
#[should_panic]
fn agm_prec_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.agm_prec_assign(y, 0, 10);
}

#[test]
#[should_panic]
fn agm_prec_assign_ref_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.agm_prec_assign_ref(&y, 0, 10);
}

#[test]
#[should_panic]
fn agm_prec_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.agm_prec(y, 10, 0);
}

#[test]
#[should_panic]
fn agm_prec_val_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.agm_prec_val_ref(&y, 10, 0);
}

#[test]
#[should_panic]
fn agm_prec_ref_val_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.agm_prec_ref_val(y, 10, 0);
}

#[test]
#[should_panic]
fn agm_prec_ref_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.agm_prec_ref_ref(&y, 10, 0);
}

#[test]
#[should_panic]
fn agm_prec_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.agm_prec_assign(y, 10, 0);
}

#[test]
#[should_panic]
fn agm_prec_assign_ref_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.agm_prec_assign_ref(&y, 10, 0);
}

#[test]
#[should_panic]
fn agm_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.agm_round(y, Exact, Floor);
}

#[test]
#[should_panic]
fn agm_round_val_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.agm_round_val_ref(&y, Exact, Floor);
}

#[test]
#[should_panic]
fn agm_round_ref_val_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.agm_round_ref_val(y, Exact, Floor);
}

#[test]
#[should_panic]
fn agm_round_ref_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.agm_round_ref_ref(&y, Exact, Floor);
}

#[test]
#[should_panic]
fn agm_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.agm_round_assign(y, Exact, Floor);
}

#[test]
#[should_panic]
fn agm_round_assign_ref_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.agm_round_assign_ref(&y, Exact, Floor);
}

#[test]
#[should_panic]
fn agm_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.agm_round(y, Floor, Exact);
}

#[test]
#[should_panic]
fn agm_round_val_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.agm_round_val_ref(&y, Floor, Exact);
}

#[test]
#[should_panic]
fn agm_round_ref_val_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.agm_round_ref_val(y, Floor, Exact);
}

#[test]
#[should_panic]
fn agm_round_ref_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.agm_round_ref_ref(&y, Floor, Exact);
}

#[test]
#[should_panic]
fn agm_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.agm_round_assign(y, Floor, Exact);
}

#[test]
#[should_panic]
fn agm_round_assign_ref_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.agm_round_assign_ref(&y, Floor, Exact);
}

#[allow(clippy::needless_pass_by_value)]
fn agm_prec_round_helper(
    (x, y, prec_re, prec_im, rm_re, rm_im): (
        ComplexFloat,
        ComplexFloat,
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
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - AGM(y, x) = AGM(x, y)
    let (z_alt, o_re_alt, o_im_alt) = y.agm_prec_round_ref_ref(&x, prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    if !z.imaginary.is_nan()
        && (!is_on_cut(&x, &y)
            || x.imaginary == 0u32
                && y.imaginary == 0u32
                && x.imaginary.is_sign_negative() == y.imaginary.is_sign_negative())
    {
        // - AGM(conj(x), conj(y)) = conj(AGM(x, y))
        let (z_alt, o_re_alt, o_im_alt) =
            (&x).conjugate()
                .agm_prec_round((&y).conjugate(), prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(z_alt, (&z).conjugate());
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    if !z.real.is_nan()
        && !z.imaginary.is_nan()
        && !(x.imaginary == 0u32
            && y.imaginary == 0u32
            && x.imaginary.is_sign_negative() == y.imaginary.is_sign_negative()
            && is_on_cut(&x, &y))
    {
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
    if !(x.imaginary == 0u32
        && x.imaginary.is_sign_negative()
        && y.imaginary == 0u32
        && y.imaginary.is_sign_negative())
    {
        // - agrees with `ComplexBigExponentFloat`, which never overflows or underflows
        let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::from(&x).agm_prec_round(
            ComplexBigExponentFloat::from(&y),
            prec_re,
            prec_im,
            rm_re,
            rm_im,
        );
        if z.real.is_nan() {
            assert!(z_alt.real.is_nan());
        } else if z.real.is_finite() && z.imaginary.is_finite() {
            assert_eq!(z_alt, ComplexBigExponentFloat::from(&z));
            assert_eq!(o_re_alt, o_re);
            assert_eq!(o_im_alt, o_im);
        }
    }
}

#[test]
fn agm_prec_round_properties() {
    complex_float_agm_part_precs_and_rms_gen().test_properties(agm_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn agm_prec_helper((x, y, prec_re, prec_im): (ComplexFloat, ComplexFloat, u64, u64)) {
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
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    let (z_alt, o_re_alt, o_im_alt) =
        x.agm_prec_round_ref_ref(&y, prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn agm_prec_properties() {
    complex_float_pair_part_precs_gen().test_properties(agm_prec_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn agm_round_helper(
    (x, y, rm_re, rm_im): (ComplexFloat, ComplexFloat, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = x.agm_round_ref_ref(&y, rm_re, rm_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.agm_round_assign(y.clone(), rm_re, rm_im);
    let mut z_2 = x.clone();
    let (o_re_2, o_im_2) = z_2.agm_round_assign_ref(&y, rm_re, rm_im);
    for (z_alt, o_re_alt, o_im_alt) in [
        x.clone().agm_round(y.clone(), rm_re, rm_im),
        x.clone().agm_round_val_ref(&y, rm_re, rm_im),
        x.agm_round_ref_val(y.clone(), rm_re, rm_im),
        (z_1, o_re_1, o_im_1),
        (z_2, o_re_2, o_im_2),
    ] {
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    let prec = [&x, &y]
        .iter()
        .map(|z| max(z.real.significant_bits(), z.imaginary.significant_bits()))
        .max()
        .unwrap();
    let (z_alt, o_re_alt, o_im_alt) = x.agm_prec_round_ref_ref(&y, prec, prec, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn agm_round_properties() {
    complex_float_agm_rms_gen().test_properties(agm_round_helper);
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
        let x = ComplexFloat::from_string_base(16, s).unwrap();
        let y = ComplexFloat::from_string_base(16, t).unwrap();
        let (z, o_re, o_im) = x.agm_prec_round_ref_ref(&y, prec_re, prec_im, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_float",
            "({:#x}).agm_prec_round_ref_ref({:#x}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = \
             ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&z)
        );
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "1.0",
        "-2.0+1.0E-100000000i",
        5,
        10,
        Floor,
        Ceiling,
        "-0.70+0.a98i",
        Less,
        Greater,
    );
    test(
        "1.0",
        "-2.0+1.0E-100000000i",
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
        "-2.0+1.0E-100000000i",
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
        "-2.0+1.0E-100000000i",
        5,
        10,
        Up,
        Down,
        "-0.70+0.a94i",
        Less,
        Less,
    );
    test(
        "1.0",
        "-2.0+1.0E-100000000i",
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
        "-2.0-1.0E-100000000i",
        5,
        10,
        Floor,
        Ceiling,
        "-0.70-0.a94i",
        Less,
        Greater,
    );
    test(
        "1.0",
        "-2.0-1.0E-100000000i",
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
        "-2.0-1.0E-100000000i",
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
        "-2.0-1.0E-100000000i",
        5,
        10,
        Up,
        Down,
        "-0.70-0.a94i",
        Less,
        Greater,
    );
    test(
        "1.0",
        "-2.0-1.0E-100000000i",
        5,
        10,
        Nearest,
        Nearest,
        "-0.6c-0.a94i",
        Greater,
        Greater,
    );
    test(
        "2.0+1.0E-100000000i",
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
        "2.0+1.0E-100000000i",
        "-1.0",
        5,
        10,
        Ceiling,
        Floor,
        "0.70+0.a94i",
        Greater,
        Less,
    );
    test(
        "2.0+1.0E-100000000i",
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
        "2.0+1.0E-100000000i",
        "-1.0",
        5,
        10,
        Up,
        Down,
        "0.70+0.a94i",
        Greater,
        Less,
    );
    test(
        "2.0+1.0E-100000000i",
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
        "1.0+1.0E-100000000i",
        "3.0",
        5,
        10,
        Floor,
        Ceiling,
        "1.d+b.10E-100000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        "3.0",
        5,
        10,
        Ceiling,
        Floor,
        "1.e+b.0cE-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        "3.0",
        5,
        10,
        Down,
        Up,
        "1.d+b.10E-100000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        "3.0",
        5,
        10,
        Up,
        Down,
        "1.e+b.0cE-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        "3.0",
        5,
        10,
        Nearest,
        Nearest,
        "1.e+b.0cE-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        "3.0-3.0E-100000000i",
        5,
        10,
        Floor,
        Ceiling,
        "1.d-7.b8E-100000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        "3.0-3.0E-100000000i",
        5,
        10,
        Ceiling,
        Floor,
        "1.e-7.baE-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        "3.0-3.0E-100000000i",
        5,
        10,
        Down,
        Up,
        "1.d-7.baE-100000001i",
        Less,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        "3.0-3.0E-100000000i",
        5,
        10,
        Up,
        Down,
        "1.e-7.b8E-100000001i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        "3.0-3.0E-100000000i",
        5,
        10,
        Nearest,
        Nearest,
        "1.e-7.b8E-100000001i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        "3.0-1.0E-100000000i",
        5,
        10,
        Floor,
        Ceiling,
        "1.d+4.ccE-100000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        "3.0-1.0E-100000000i",
        5,
        10,
        Ceiling,
        Floor,
        "1.e+4.caE-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        "3.0-1.0E-100000000i",
        5,
        10,
        Down,
        Up,
        "1.d+4.ccE-100000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        "3.0-1.0E-100000000i",
        5,
        10,
        Up,
        Down,
        "1.e+4.caE-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        "3.0-1.0E-100000000i",
        5,
        10,
        Nearest,
        Nearest,
        "1.e+4.caE-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000",
        "1.0",
        5,
        10,
        Floor,
        Ceiling,
        "1.8E-7",
        Less,
        Equal,
    );
    test(
        "1.0E-100000000",
        "1.0",
        5,
        10,
        Ceiling,
        Floor,
        "1.9E-7",
        Greater,
        Equal,
    );
    test(
        "1.0E-100000000",
        "1.0",
        5,
        10,
        Down,
        Up,
        "1.8E-7",
        Less,
        Equal,
    );
    test(
        "1.0E-100000000",
        "1.0",
        5,
        10,
        Up,
        Down,
        "1.9E-7",
        Greater,
        Equal,
    );
    test(
        "1.0E-100000000",
        "1.0",
        5,
        10,
        Nearest,
        Nearest,
        "1.8E-7",
        Less,
        Equal,
    );
    test(
        "1.0E-100000000",
        "1.0i",
        5,
        10,
        Floor,
        Ceiling,
        "2.4E-14+1.858E-7i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000",
        "1.0i",
        5,
        10,
        Ceiling,
        Floor,
        "2.6E-14+1.850E-7i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000",
        "1.0i",
        5,
        10,
        Down,
        Up,
        "2.4E-14+1.858E-7i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000",
        "1.0i",
        5,
        10,
        Up,
        Down,
        "2.6E-14+1.850E-7i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000",
        "1.0i",
        5,
        10,
        Nearest,
        Nearest,
        "2.6E-14+1.858E-7i",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000",
        "-1.0",
        5,
        10,
        Floor,
        Ceiling,
        "-1.9E-7-4.a0E-14i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000",
        "-1.0",
        5,
        10,
        Ceiling,
        Floor,
        "-1.8E-7-4.a2E-14i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000",
        "-1.0",
        5,
        10,
        Down,
        Up,
        "-1.8E-7-4.a2E-14i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000",
        "-1.0",
        5,
        10,
        Up,
        Down,
        "-1.9E-7-4.a0E-14i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000",
        "-1.0",
        5,
        10,
        Nearest,
        Nearest,
        "-1.8E-7-4.a0E-14i",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000+1.0i",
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
        "1.0E-100000000+1.0i",
        "2.0",
        5,
        10,
        Ceiling,
        Floor,
        "1.1+0.be0i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0i",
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
        "1.0E-100000000+1.0i",
        "2.0",
        5,
        10,
        Up,
        Down,
        "1.1+0.be0i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0i",
        "2.0",
        5,
        10,
        Nearest,
        Nearest,
        "1.0+0.be0i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000+1.0i",
        "2.0i",
        5,
        10,
        Floor,
        Ceiling,
        "9.8E-100000001+1.750i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0i",
        "2.0i",
        5,
        10,
        Ceiling,
        Floor,
        "a.0E-100000001+1.748i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0i",
        "2.0i",
        5,
        10,
        Down,
        Up,
        "9.8E-100000001+1.750i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0i",
        "2.0i",
        5,
        10,
        Up,
        Down,
        "a.0E-100000001+1.748i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0i",
        "2.0i",
        5,
        10,
        Nearest,
        Nearest,
        "9.8E-100000001+1.750i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0i",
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
        "1.0E-100000000+1.0i",
        "-2.0i",
        5,
        10,
        Ceiling,
        Floor,
        "0.b0-0.6c6i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0i",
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
        "1.0E-100000000+1.0i",
        "-2.0i",
        5,
        10,
        Up,
        Down,
        "0.b0-0.6c4i",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000+1.0i",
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
        "1.0E-100000000+1.0i",
        "3.0E-100000000-1.0i",
        5,
        10,
        Floor,
        Ceiling,
        "1.8E-7+1.858E-100000007i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0i",
        "3.0E-100000000-1.0i",
        5,
        10,
        Ceiling,
        Floor,
        "1.9E-7+1.850E-100000007i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0i",
        "3.0E-100000000-1.0i",
        5,
        10,
        Down,
        Up,
        "1.8E-7+1.858E-100000007i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0i",
        "3.0E-100000000-1.0i",
        5,
        10,
        Up,
        Down,
        "1.9E-7+1.850E-100000007i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0i",
        "3.0E-100000000-1.0i",
        5,
        10,
        Nearest,
        Nearest,
        "1.8E-7+1.858E-100000007i",
        Less,
        Greater,
    );
    test(
        "1.0E+100000000",
        "1.0",
        5,
        10,
        Floor,
        Ceiling,
        "1.8E+99999993",
        Less,
        Equal,
    );
    test(
        "1.0E+100000000",
        "1.0",
        5,
        10,
        Ceiling,
        Floor,
        "1.9E+99999993",
        Greater,
        Equal,
    );
    test(
        "1.0E+100000000",
        "1.0",
        5,
        10,
        Down,
        Up,
        "1.8E+99999993",
        Less,
        Equal,
    );
    test(
        "1.0E+100000000",
        "1.0",
        5,
        10,
        Up,
        Down,
        "1.9E+99999993",
        Greater,
        Equal,
    );
    test(
        "1.0E+100000000",
        "1.0",
        5,
        10,
        Nearest,
        Nearest,
        "1.8E+99999993",
        Less,
        Equal,
    );
    test(
        "1.0E+100000000",
        "-1.0",
        5,
        10,
        Floor,
        Ceiling,
        "1.8E+99999993+4.a2E+99999986i",
        Less,
        Greater,
    );
    test(
        "1.0E+100000000",
        "-1.0",
        5,
        10,
        Ceiling,
        Floor,
        "1.9E+99999993+4.a0E+99999986i",
        Greater,
        Less,
    );
    test(
        "1.0E+100000000",
        "-1.0",
        5,
        10,
        Down,
        Up,
        "1.8E+99999993+4.a2E+99999986i",
        Less,
        Greater,
    );
    test(
        "1.0E+100000000",
        "-1.0",
        5,
        10,
        Up,
        Down,
        "1.9E+99999993+4.a0E+99999986i",
        Greater,
        Less,
    );
    test(
        "1.0E+100000000",
        "-1.0",
        5,
        10,
        Nearest,
        Nearest,
        "1.8E+99999993+4.a0E+99999986i",
        Less,
        Less,
    );
    test(
        "1.0E+100000000i",
        "1.0E-100000000",
        5,
        10,
        Floor,
        Ceiling,
        "9.0E+99999985+c.2cE+99999992i",
        Less,
        Greater,
    );
    test(
        "1.0E+100000000i",
        "1.0E-100000000",
        5,
        10,
        Ceiling,
        Floor,
        "9.8E+99999985+c.28E+99999992i",
        Greater,
        Less,
    );
    test(
        "1.0E+100000000i",
        "1.0E-100000000",
        5,
        10,
        Down,
        Up,
        "9.0E+99999985+c.2cE+99999992i",
        Less,
        Greater,
    );
    test(
        "1.0E+100000000i",
        "1.0E-100000000",
        5,
        10,
        Up,
        Down,
        "9.8E+99999985+c.28E+99999992i",
        Greater,
        Less,
    );
    test(
        "1.0E+100000000i",
        "1.0E-100000000",
        5,
        10,
        Nearest,
        Nearest,
        "9.8E+99999985+c.2cE+99999992i",
        Greater,
        Greater,
    );
    test(
        "1.0E+100000000+1.0i",
        "3.0-1.0E-100000000i",
        5,
        10,
        Floor,
        Ceiling,
        "1.8E+99999993+1.858E-7i",
        Less,
        Greater,
    );
    test(
        "1.0E+100000000+1.0i",
        "3.0-1.0E-100000000i",
        5,
        10,
        Ceiling,
        Floor,
        "1.9E+99999993+1.850E-7i",
        Greater,
        Less,
    );
    test(
        "1.0E+100000000+1.0i",
        "3.0-1.0E-100000000i",
        5,
        10,
        Down,
        Up,
        "1.8E+99999993+1.858E-7i",
        Less,
        Greater,
    );
    test(
        "1.0E+100000000+1.0i",
        "3.0-1.0E-100000000i",
        5,
        10,
        Up,
        Down,
        "1.9E+99999993+1.850E-7i",
        Greater,
        Less,
    );
    test(
        "1.0E+100000000+1.0i",
        "3.0-1.0E-100000000i",
        5,
        10,
        Nearest,
        Nearest,
        "1.8E+99999993+1.858E-7i",
        Less,
        Greater,
    );
    test(
        "1.0E+100000000+1.0i",
        "-3.0E+100000000+1.0i",
        5,
        10,
        Floor,
        Ceiling,
        "-b.8E+99999999+e.78E+99999999i",
        Less,
        Greater,
    );
    test(
        "1.0E+100000000+1.0i",
        "-3.0E+100000000+1.0i",
        5,
        10,
        Ceiling,
        Floor,
        "-b.0E+99999999+e.74E+99999999i",
        Greater,
        Less,
    );
    test(
        "1.0E+100000000+1.0i",
        "-3.0E+100000000+1.0i",
        5,
        10,
        Down,
        Up,
        "-b.0E+99999999+e.78E+99999999i",
        Greater,
        Greater,
    );
    test(
        "1.0E+100000000+1.0i",
        "-3.0E+100000000+1.0i",
        5,
        10,
        Up,
        Down,
        "-b.8E+99999999+e.74E+99999999i",
        Less,
        Less,
    );
    test(
        "1.0E+100000000+1.0i",
        "-3.0E+100000000+1.0i",
        5,
        10,
        Nearest,
        Nearest,
        "-b.8E+99999999+e.78E+99999999i",
        Less,
        Greater,
    );
    test(
        "-1.0",
        "1.0+1.0E-100000000i",
        5,
        10,
        Floor,
        Ceiling,
        "-c.8E-100000008+1.858E-7i",
        Less,
        Greater,
    );
    test(
        "-1.0",
        "1.0+1.0E-100000000i",
        5,
        10,
        Ceiling,
        Floor,
        "-c.0E-100000008+1.850E-7i",
        Greater,
        Less,
    );
    test(
        "-1.0",
        "1.0+1.0E-100000000i",
        5,
        10,
        Down,
        Up,
        "-c.0E-100000008+1.858E-7i",
        Greater,
        Greater,
    );
    test(
        "-1.0",
        "1.0+1.0E-100000000i",
        5,
        10,
        Up,
        Down,
        "-c.8E-100000008+1.850E-7i",
        Less,
        Less,
    );
    test(
        "-1.0",
        "1.0+1.0E-100000000i",
        5,
        10,
        Nearest,
        Nearest,
        "-c.0E-100000008+1.858E-7i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        "-1.0+1.0E-100000000i",
        5,
        10,
        Floor,
        Ceiling,
        "1.858E-7i",
        Equal,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        "-1.0+1.0E-100000000i",
        5,
        10,
        Ceiling,
        Floor,
        "1.850E-7i",
        Equal,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        "-1.0+1.0E-100000000i",
        5,
        10,
        Down,
        Up,
        "1.858E-7i",
        Equal,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        "-1.0+1.0E-100000000i",
        5,
        10,
        Up,
        Down,
        "1.850E-7i",
        Equal,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        "-1.0+1.0E-100000000i",
        5,
        10,
        Nearest,
        Nearest,
        "1.858E-7i",
        Equal,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        "-1.0+3.0E-100000000i",
        5,
        10,
        Floor,
        Ceiling,
        "1.8E-100000007+1.858E-7i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        "-1.0+3.0E-100000000i",
        5,
        10,
        Ceiling,
        Floor,
        "1.9E-100000007+1.850E-7i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        "-1.0+3.0E-100000000i",
        5,
        10,
        Down,
        Up,
        "1.8E-100000007+1.858E-7i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        "-1.0+3.0E-100000000i",
        5,
        10,
        Up,
        Down,
        "1.9E-100000007+1.850E-7i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        "-1.0+3.0E-100000000i",
        5,
        10,
        Nearest,
        Nearest,
        "1.8E-100000007+1.858E-7i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+3.0i",
        "-3.0E-100000000+3.0i",
        5,
        10,
        Floor,
        Ceiling,
        "-1.0E-100000000+3.01i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+3.0i",
        "-3.0E-100000000+3.0i",
        5,
        10,
        Ceiling,
        Floor,
        "-f.8E-100000001+3.00i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+3.0i",
        "-3.0E-100000000+3.0i",
        5,
        10,
        Down,
        Up,
        "-f.8E-100000001+3.01i",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000+3.0i",
        "-3.0E-100000000+3.0i",
        5,
        10,
        Up,
        Down,
        "-1.0E-100000000+3.00i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000+3.0i",
        "-3.0E-100000000+3.0i",
        5,
        10,
        Nearest,
        Nearest,
        "-1.0E-100000000+3.00i",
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
        "1.0E+100000000+3.0E+100000000i",
        "1.0E-100000000-3.0E-100000000i",
        5,
        10,
        Floor,
        Ceiling,
        "c.0E+99999992+2.48E+99999993i",
        Less,
        Greater,
    );
    test(
        "1.0E+100000000+3.0E+100000000i",
        "1.0E-100000000-3.0E-100000000i",
        5,
        10,
        Ceiling,
        Floor,
        "c.8E+99999992+2.47E+99999993i",
        Greater,
        Less,
    );
    test(
        "1.0E+100000000+3.0E+100000000i",
        "1.0E-100000000-3.0E-100000000i",
        5,
        10,
        Down,
        Up,
        "c.0E+99999992+2.48E+99999993i",
        Less,
        Greater,
    );
    test(
        "1.0E+100000000+3.0E+100000000i",
        "1.0E-100000000-3.0E-100000000i",
        5,
        10,
        Up,
        Down,
        "c.8E+99999992+2.47E+99999993i",
        Greater,
        Less,
    );
    test(
        "1.0E+100000000+3.0E+100000000i",
        "1.0E-100000000-3.0E-100000000i",
        5,
        10,
        Nearest,
        Nearest,
        "c.0E+99999992+2.48E+99999993i",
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
        "0.f8+1.000i",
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
        "0.f8+1.000i",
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
        "1.0+1.000i",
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
        "-7.0E-32+1.330i",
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
        "-6.cE-32+1.330i",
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
        "1.7+1.750i",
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
        "1.7+1.750i",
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
        "1.7+1.750i",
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
        "-1.1+0.3d0i",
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
        "-1.2+0.3d0i",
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
        "-1.1+0.3d0i",
        Greater,
        Less,
    );
}

#[test]
fn test_agm() {
    let test = |s, t, out: &str| {
        let x = ComplexFloat::from_str(s).unwrap();
        let y = ComplexFloat::from_str(t).unwrap();
        let mut z_1 = x.clone();
        z_1.agm_assign(y.clone());
        let mut z_2 = x.clone();
        z_2.agm_assign(&y);
        for z in [
            (&x).agm(&y),
            (&x).agm(y.clone()),
            x.clone().agm(&y),
            x.clone().agm(y.clone()),
            z_1,
            z_2,
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        }
    };
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        "1.318425059#27-1.126929194#27i",
    );
    test("NaN", "NaN", "NaN+NaN*i");
    test("NaN", "-0.0", "NaN+NaN*i");
    test("NaN", "-2.0-0.0i", "NaN+NaN*i");
    test("NaN", "-0.0-5.0i", "NaN+NaN*i");
    test("NaN", "0.75-0.5i", "NaN+NaN*i");
    test("2.0+NaN*i", "-Infinity", "NaN+NaN*i");
    test("2.0+NaN*i", "2.0", "NaN+NaN*i");
    test("2.0+NaN*i", "2.5i", "NaN+NaN*i");
    test("2.0+NaN*i", "-6.0-8.0i", "NaN+NaN*i");
    test("NaN+Infinity*i", "Infinity", "NaN+NaN*i");
    test("NaN+Infinity*i", "-0.0-0.0i", "NaN+NaN*i");
    test("NaN+Infinity*i", "-1.5", "NaN+NaN*i");
    test("NaN+Infinity*i", "3.0+4.0i", "NaN+NaN*i");
    test("Infinity", "NaN", "NaN+NaN*i");
    test("Infinity", "-0.0", "NaN+NaN*i");
    test("Infinity", "-2.0-0.0i", "NaN+NaN*i");
    test("Infinity", "-0.0-5.0i", "NaN+NaN*i");
    test("Infinity", "0.75-0.5i", "NaN+NaN*i");
    test("Infinity-0.0i", "-Infinity", "NaN+NaN*i");
    test("Infinity-0.0i", "2.0", "Infinity");
    test("Infinity-0.0i", "2.5i", "NaN+NaN*i");
    test("Infinity-0.0i", "-6.0-8.0i", "NaN+NaN*i");
    test("-Infinity", "Infinity", "NaN+NaN*i");
    test("-Infinity", "-0.0-0.0i", "NaN+NaN*i");
    test("-Infinity", "-1.5", "-Infinity");
    test("-Infinity", "3.0+4.0i", "NaN+NaN*i");
    test("Infinity*i", "NaN", "NaN+NaN*i");
    test("Infinity*i", "-0.0", "NaN+NaN*i");
    test("Infinity*i", "-2.0-0.0i", "NaN+NaN*i");
    test("Infinity*i", "-0.0-5.0i", "NaN+NaN*i");
    test("Infinity*i", "0.75-0.5i", "NaN+NaN*i");
    test("-0.0-Infinity*i", "-Infinity", "NaN+NaN*i");
    test("-0.0-Infinity*i", "2.0", "NaN+NaN*i");
    test("-0.0-Infinity*i", "2.5i", "NaN+NaN*i");
    test("-0.0-Infinity*i", "-6.0-8.0i", "NaN+NaN*i");
    test("Infinity+2.0i", "Infinity", "NaN+NaN*i");
    test("Infinity+2.0i", "-0.0-0.0i", "NaN+NaN*i");
    test("Infinity+2.0i", "-1.5", "NaN+NaN*i");
    test("Infinity+2.0i", "3.0+4.0i", "NaN+NaN*i");
    test("0.0", "NaN", "NaN+NaN*i");
    test("0.0", "-0.0", "0.0");
    test("0.0", "-2.0-0.0i", "0.0");
    test("0.0", "-0.0-5.0i", "0.0");
    test("0.0", "0.75-0.5i", "0.0");
    test("-0.0-0.0i", "-Infinity", "NaN+NaN*i");
    test("-0.0-0.0i", "2.0", "0.0");
    test("-0.0-0.0i", "2.5i", "0.0");
    test("-0.0-0.0i", "-6.0-8.0i", "-0.0-0.0i");
    test("2.0", "Infinity", "Infinity");
    test("2.0", "-0.0-0.0i", "0.0");
    test("2.0", "-1.5", "0.38#2+0.75#2i");
    test("2.0", "3.0+4.0i", "3.0#2+1.5#2i");
    test("2.0-0.0i", "NaN", "NaN+NaN*i");
    test("2.0-0.0i", "-0.0", "0.0");
    test("2.0-0.0i", "-2.0-0.0i", "-0.0i");
    test("2.0-0.0i", "-0.0-5.0i", "1.5#3-2.5#3i");
    test("2.0-0.0i", "0.75-0.5i", "1.5#2-0.38#2i");
    test("-3.0", "-Infinity", "-Infinity");
    test("-3.0", "2.0", "-0.50#2-1.0#2i");
    test("-3.0", "2.5i", "-1.8#3+1.5#3i");
    test("-3.0", "-6.0-8.0i", "-4.0#2-3.0#2i");
    test("-3.0-0.0i", "Infinity", "NaN+NaN*i");
    test("-3.0-0.0i", "-0.0-0.0i", "-0.0-0.0i");
    test("-3.0-0.0i", "-1.5", "-2.0#2");
    test("-3.0-0.0i", "3.0+4.0i", "-0.75#2+3.0#2i");
    test("3.0i", "NaN", "NaN+NaN*i");
    test("3.0i", "-0.0", "0.0");
    test("3.0i", "-2.0-0.0i", "-1.5#2+1.5#2i");
    test("3.0i", "-0.0-5.0i", "1.8#3-1.0#3i");
    test("3.0i", "0.75-0.5i", "1.0#2+1.0#2i");
    test("-0.0-3.0i", "-Infinity", "NaN+NaN*i");
    test("-0.0-3.0i", "2.0", "1.5#2-1.5#2i");
    test("-0.0-3.0i", "2.5i", "1.0#3-0.38#3i");
    test("-0.0-3.0i", "-6.0-8.0i", "-2.0#2-6.0#2i");
    test("3.0+4.0i", "Infinity", "NaN+NaN*i");
    test("3.0+4.0i", "-0.0-0.0i", "0.0");
    test("3.0+4.0i", "-1.5", "-0.19#2+2.0#2i");
    test("3.0+4.0i", "3.0+4.0i", "3.0#2+4.0#2i");
    test("-3.0-4.0i", "NaN", "NaN+NaN*i");
    test("-3.0-4.0i", "-0.0", "-0.0");
    test("-3.0-4.0i", "-2.0-0.0i", "-3.0#2-1.5#2i");
    test("-3.0-4.0i", "-0.0-5.0i", "-1.5#3-5.0#3i");
    test("-3.0-4.0i", "0.75-0.5i", "-0.38#2-2.0#2i");
    test("3.0-4.0i", "-Infinity", "NaN+NaN*i");
    test("3.0-4.0i", "2.0", "3.0#2-1.5#2i");
    test("3.0-4.0i", "2.5i", "2.5#3+0.0059#3i");
    test("3.0-4.0i", "-6.0-8.0i", "-0.75#2-6.0#2i");
    test("-3.0+4.0i", "Infinity", "NaN+NaN*i");
    test("-3.0+4.0i", "-0.0-0.0i", "-0.0");
    test("-3.0+4.0i", "-1.5", "-2.0#2+1.5#2i");
    test("-3.0+4.0i", "3.0+4.0i", "4.0#2i");
    test("6.0+8.0i", "NaN", "NaN+NaN*i");
    test("6.0+8.0i", "-0.0", "0.0");
    test("6.0+8.0i", "-2.0-0.0i", "4.0#2i");
    test("6.0+8.0i", "-0.0-5.0i", "5.0#3-0.012#3i");
    test("6.0+8.0i", "0.75-0.5i", "3.0#2+2.0#2i");
    test("0.5-0.25i", "-Infinity", "NaN+NaN*i");
    test("0.5-0.25i", "2.0", "1.0#1-0.12#1i");
    test("0.5-0.25i", "2.5i", "0.62#3+0.88#3i");
    test("0.5-0.25i", "-6.0-8.0i", "-0.75#2-3.0#2i");
    test("3.0+4.0i", "-3.0+4.0i", "4.0#2i");
    test("-1.0", "2.0+1.0e-30i", "0.4219#7+0.6641#7i");
}

#[allow(clippy::needless_pass_by_value)]
fn agm_helper((x, y): (ComplexFloat, ComplexFloat)) {
    let z = (&x).agm(&y);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    z_1.agm_assign(y.clone());
    let mut z_2 = x.clone();
    z_2.agm_assign(&y);
    for z_alt in [(&x).agm(y.clone()), x.clone().agm(&y), x.clone().agm(y.clone()), z_1, z_2] {
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
    }
    assert_eq!(
        ComparableComplexFloatRef(&x.agm_round_ref_ref(&y, Nearest, Nearest).0),
        ComparableComplexFloatRef(&z)
    );
}

#[test]
fn agm_properties() {
    complex_float_pair_gen().test_properties(agm_helper);
}
