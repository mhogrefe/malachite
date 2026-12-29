// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::Conjugate;
use malachite_base::num::comparison::traits::PartialOrdAbs;
use malachite_base::num::conversion::traits::{FromStringBase, ToStringBase};
use malachite_base::num::hyperbolic::traits::{Gudermannian, GudermannianAssign};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::test_util::generators::{
    complex_float_gen, complex_float_gudermannian_part_precs_and_rms_gen,
    complex_float_gudermannian_rms_gen, complex_float_part_precs_gen,
};
use malachite_float::{ComparableComplexFloatRef, ComplexBigExponentFloat, ComplexFloat};
use std::cmp::Ordering::{self, *};
use std::cmp::max;

#[test]
fn test_gudermannian_prec_round() {
    let test = |s,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_1 = x.clone();
        let (o_re_1, o_im_1) = z_1.gudermannian_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.clone()
                .gudermannian_prec_round(prec_re, prec_im, rm_re, rm_im),
            x.gudermannian_prec_round_ref(prec_re, prec_im, rm_re, rm_im),
            (z_1, o_re_1, o_im_1),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Floor,
        Ceiling,
        "2.0#1-0.25#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Ceiling,
        Floor,
        "4.0#1-0.50#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Down,
        Up,
        "2.0#1-0.50#1i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Up,
        Down,
        "4.0#1-0.25#1i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Nearest,
        Nearest,
        "2.0#1-0.50#1i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Floor,
        Ceiling,
        "2.0#1-0.41058700093710493300928297239079#100i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Ceiling,
        Floor,
        "4.0#1-0.41058700093710493300928297239118#100i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Down,
        Up,
        "2.0#1-0.41058700093710493300928297239118#100i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Up,
        Down,
        "4.0#1-0.41058700093710493300928297239079#100i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Nearest,
        Nearest,
        "2.0#1-0.41058700093710493300928297239118#100i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Floor,
        Ceiling,
        "2.7850929347389303724355608986541#100-0.25#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Ceiling,
        Floor,
        "2.7850929347389303724355608986573#100-0.50#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Down,
        Up,
        "2.7850929347389303724355608986541#100-0.50#1i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Up,
        Down,
        "2.7850929347389303724355608986573#100-0.25#1i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Nearest,
        Nearest,
        "2.7850929347389303724355608986573#100-0.50#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Floor,
        Ceiling,
        "2.7850914#20-0.41058700093710493#53i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Ceiling,
        Floor,
        "2.7850952#20-0.41058700093710498#53i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Down,
        Up,
        "2.7850914#20-0.41058700093710498#53i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Up,
        Down,
        "2.7850952#20-0.41058700093710493#53i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Nearest,
        Nearest,
        "2.7850914#20-0.41058700093710493#53i",
        Less,
        Greater,
    );
    test("NaN", 10, 5, Nearest, Floor, "NaN", Equal, Equal);
    test("NaN-0.0i", 10, 5, Nearest, Floor, "NaN-0.0i", Equal, Equal);
    test(
        "NaN+NaN*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "1.0+NaN*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("NaN+1.0i", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "1.0+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("Infinity", 10, 5, Nearest, Floor, "1.5703#10", Less, Equal);
    test(
        "Infinity-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.5703#10-0.0i",
        Less,
        Equal,
    );
    test(
        "Infinity-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.5703#10-0.0i",
        Less,
        Equal,
    );
    test(
        "Infinity+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "1.5703#10",
        Less,
        Equal,
    );
    test(
        "Infinity+NaN*i",
        10,
        5,
        Nearest,
        Floor,
        "1.5703#10",
        Less,
        Equal,
    );
    test(
        "-Infinity",
        10,
        5,
        Nearest,
        Floor,
        "-1.5703#10",
        Greater,
        Equal,
    );
    test(
        "-Infinity-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.5703#10-0.0i",
        Greater,
        Equal,
    );
    test(
        "-Infinity+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.5703#10",
        Greater,
        Equal,
    );
    test(
        "-Infinity-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-1.5703#10-0.0i",
        Greater,
        Equal,
    );
    test("0.0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0", 10, 5, Nearest, Floor, "-0.0", Equal, Equal);
    test("-0.0i", 10, 5, Nearest, Floor, "-0.0i", Equal, Equal);
    test(
        "-0.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test("1.0", 10, 5, Nearest, Floor, "0.86621#10", Greater, Equal);
    test(
        "1.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.86621#10-0.0i",
        Greater,
        Equal,
    );
    test("-1.0", 10, 5, Nearest, Floor, "-0.86621#10", Less, Equal);
    test(
        "-1.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.86621#10-0.0i",
        Less,
        Equal,
    );
    test("1.0i", 10, 5, Nearest, Floor, "1.19#5i", Equal, Less);
    test("-1.0i", 10, 5, Nearest, Floor, "-1.25#5i", Equal, Less);
    test(
        "-1.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.1406#10+0.594#5i",
        Less,
        Less,
    );
    test(
        "-1.0-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.1406#10-0.625#5i",
        Less,
        Less,
    );
    test("-2.0", 10, 5, Nearest, Floor, "-1.3027#10", Less, Equal);
    test(
        "-2.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.3027#10-0.0i",
        Less,
        Equal,
    );
    test(
        "-3.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.4707#10-0.0i",
        Greater,
        Equal,
    );
    test(
        "-2.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.4238#10+0.227#5i",
        Less,
        Less,
    );
    test("2.0", 10, 5, Nearest, Floor, "1.3027#10", Greater, Equal);
    test(
        "0.5-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "0.53613#10-0.469#5i",
        Greater,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        Nearest,
        Floor,
        "9.9840e-31#10-1.04e-30#5i",
        Less,
        Less,
    );
    test("-0.5", 10, 5, Nearest, Floor, "-0.48047#10", Less, Equal);
    test(
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.6367#10-0.0781#5i",
        Greater,
        Less,
    );
    test(
        "0.6+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "0.76953#10+0.688#5i",
        Less,
        Less,
    );
    test(
        "-0.4+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "-0.54590#10+0.781#5i",
        Less,
        Less,
    );
    test(
        "2.0-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.6855#10-0.250#5i",
        Greater,
        Less,
    );
    test(
        "-1.5-1.5i",
        10,
        5,
        Nearest,
        Floor,
        "-1.5371#10-0.453#5i",
        Greater,
        Less,
    );
    test(
        "2.5i",
        10,
        5,
        Nearest,
        Floor,
        "3.1406#10+0.688#5i",
        Less,
        Less,
    );
    test(
        "-0.0-3.0i",
        10,
        5,
        Nearest,
        Floor,
        "-3.1406#10-0.148#5i",
        Greater,
        Less,
    );
    test(
        "Infinity+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.5703#10",
        Less,
        Equal,
    );
    test(
        "-Infinity-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.5703#10-0.0i",
        Greater,
        Equal,
    );
    test(
        "2.0+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-2.0-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-1.5703#10",
        Greater,
        Equal,
    );
    test(
        "2.0i",
        10,
        5,
        Nearest,
        Floor,
        "3.1406#10+1.50#5i",
        Less,
        Less,
    );
    test(
        "-0.0+2.0i",
        10,
        5,
        Nearest,
        Floor,
        "-3.1406#10+1.50#5i",
        Greater,
        Less,
    );
    test(
        "2.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.3027#10-0.0i",
        Greater,
        Equal,
    );
    test(
        "-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "3.1406#10-1.56#5i",
        Less,
        Less,
    );
    test(
        "-0.0-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "-3.1406#10-1.56#5i",
        Greater,
        Less,
    );
    test("4.75i", 10, 5, Nearest, Floor, "-4.00#5i", Equal, Less);
    test("1.5i", 10, 5, Nearest, Floor, "3.25#5i", Equal, Less);
    test(
        "100.0+5.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.5703#10-7.29e-44#5i",
        Less,
        Less,
    );
    test(
        "5.0-100.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.5586#10+0.00659#5i",
        Less,
        Less,
    );
    test(
        "-Infinity+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.5703#10-0.0i",
        Greater,
        Equal,
    );
    test(
        "4.0-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "1.5703#10-0.0i",
        Less,
        Equal,
    );
    test(
        "2.0+NaN*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("NaN+0.0i", 10, 5, Nearest, Floor, "NaN", Equal, Equal);
    test(
        "-0.0+NaN*i",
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
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+NaN*i",
        10,
        5,
        Nearest,
        Floor,
        "-1.5703#10",
        Greater,
        Equal,
    );
    test("0.0", 20, 20, Exact, Exact, "0.0", Equal, Equal);
    test("NaN", 20, 20, Exact, Exact, "NaN", Equal, Equal);
}

#[test]
fn test_gudermannian_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexFloat::from_str(s).unwrap();
            let mut z_1 = x.clone();
            let (o_re_1, o_im_1) = z_1.gudermannian_prec_assign(prec_re, prec_im);
            for (z, o_re, o_im) in [
                x.clone().gudermannian_prec(prec_re, prec_im),
                x.gudermannian_prec_ref(prec_re, prec_im),
                (z_1, o_re_1, o_im_1),
            ] {
                assert!(z.is_valid());
                assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("0.33333333-2.7182818i", 1, 1, "2.0#1-0.50#1i", Less, Less);
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        "2.0#1-0.41058700093710493300928297239118#100i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        "2.7850929347389303724355608986573#100-0.50#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        "2.7850914#20-0.41058700093710493#53i",
        Less,
        Greater,
    );
    test("NaN", 10, 5, "NaN", Equal, Equal);
    test("NaN-0.0i", 10, 5, "NaN-0.0i", Equal, Equal);
    test("NaN+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN-Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity", 10, 5, "1.5703#10", Less, Equal);
    test("Infinity-0.0i", 10, 5, "1.5703#10-0.0i", Less, Equal);
    test("Infinity-2.0i", 10, 5, "1.5703#10-0.0i", Less, Equal);
    test("Infinity+Infinity*i", 10, 5, "1.5703#10", Less, Equal);
    test("Infinity+NaN*i", 10, 5, "1.5703#10", Less, Equal);
    test("-Infinity", 10, 5, "-1.5703#10", Greater, Equal);
    test("-Infinity-0.0i", 10, 5, "-1.5703#10-0.0i", Greater, Equal);
    test("-Infinity+1.0i", 10, 5, "-1.5703#10", Greater, Equal);
    test(
        "-Infinity-Infinity*i",
        10,
        5,
        "-1.5703#10-0.0i",
        Greater,
        Equal,
    );
    test("0.0", 10, 5, "0.0", Equal, Equal);
    test("-0.0", 10, 5, "-0.0", Equal, Equal);
    test("-0.0i", 10, 5, "-0.0i", Equal, Equal);
    test("-0.0-0.0i", 10, 5, "-0.0-0.0i", Equal, Equal);
    test("1.0", 10, 5, "0.86621#10", Greater, Equal);
    test("1.0-0.0i", 10, 5, "0.86621#10-0.0i", Greater, Equal);
    test("-1.0", 10, 5, "-0.86621#10", Less, Equal);
    test("-1.0-0.0i", 10, 5, "-0.86621#10-0.0i", Less, Equal);
    test("1.0i", 10, 5, "1.25#5i", Equal, Greater);
    test("-1.0i", 10, 5, "-1.25#5i", Equal, Less);
    test("-1.0+1.0i", 10, 5, "-1.1406#10+0.625#5i", Less, Greater);
    test("-1.0-1.0i", 10, 5, "-1.1406#10-0.625#5i", Less, Less);
    test("-2.0", 10, 5, "-1.3027#10", Less, Equal);
    test("-2.0-0.0i", 10, 5, "-1.3027#10-0.0i", Less, Equal);
    test("-3.0-0.0i", 10, 5, "-1.4707#10-0.0i", Greater, Equal);
    test("-2.0+1.0i", 10, 5, "-1.4238#10+0.227#5i", Less, Less);
    test("2.0", 10, 5, "1.3027#10", Greater, Equal);
    test("0.5-0.5i", 10, 5, "0.53613#10-0.453#5i", Greater, Greater);
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        "9.9840e-31#10-9.86e-31#5i",
        Less,
        Greater,
    );
    test("-0.5", 10, 5, "-0.48047#10", Less, Equal);
    test("3.0+4.0i", 10, 5, "1.6367#10-0.0742#5i", Greater, Greater);
    test("0.6+0.8i", 10, 5, "0.76953#10+0.688#5i", Less, Less);
    test("-0.4+0.8i", 10, 5, "-0.54590#10+0.812#5i", Less, Greater);
    test("2.0-2.0i", 10, 5, "1.6855#10-0.250#5i", Greater, Less);
    test("-1.5-1.5i", 10, 5, "-1.5371#10-0.453#5i", Greater, Less);
    test("2.5i", 10, 5, "3.1406#10+0.688#5i", Less, Less);
    test("-0.0-3.0i", 10, 5, "-3.1406#10-0.141#5i", Greater, Greater);
    test("Infinity+1.0i", 10, 5, "1.5703#10", Less, Equal);
    test("-Infinity-1.0i", 10, 5, "-1.5703#10-0.0i", Greater, Equal);
    test("2.0+Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-2.0-Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity+Infinity*i", 10, 5, "-1.5703#10", Greater, Equal);
    test("2.0i", 10, 5, "3.1406#10+1.50#5i", Less, Less);
    test("-0.0+2.0i", 10, 5, "-3.1406#10+1.50#5i", Greater, Less);
    test("2.0-0.0i", 10, 5, "1.3027#10-0.0i", Greater, Equal);
    test("-2.0i", 10, 5, "3.1406#10-1.50#5i", Less, Greater);
    test("-0.0-2.0i", 10, 5, "-3.1406#10-1.50#5i", Greater, Greater);
    test("4.75i", 10, 5, "-4.00#5i", Equal, Less);
    test("1.5i", 10, 5, "3.38#5i", Equal, Greater);
    test("100.0+5.0i", 10, 5, "1.5703#10-7.01e-44#5i", Less, Greater);
    test("5.0-100.0i", 10, 5, "1.5586#10+0.00684#5i", Less, Greater);
    test("-Infinity+4.0i", 10, 5, "-1.5703#10-0.0i", Greater, Equal);
    test("4.0-Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity-Infinity*i", 10, 5, "1.5703#10-0.0i", Less, Equal);
    test("2.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+0.0i", 10, 5, "NaN", Equal, Equal);
    test("-0.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity+NaN*i", 10, 5, "-1.5703#10", Greater, Equal);
}

#[test]
fn test_gudermannian_round() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_1 = x.clone();
        let (o_re_1, o_im_1) = z_1.gudermannian_round_assign(rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.clone().gudermannian_round(rm_re, rm_im),
            x.gudermannian_round_ref(rm_re, rm_im),
            (z_1, o_re_1, o_im_1),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test(
        "0.33333333-2.7182818i",
        Floor,
        Ceiling,
        "2.785092920#27-0.4105869979#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        Ceiling,
        Floor,
        "2.785092950#27-0.4105870016#27i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        Down,
        Up,
        "2.785092920#27-0.4105870016#27i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        Up,
        Down,
        "2.785092950#27-0.4105869979#27i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        Nearest,
        Nearest,
        "2.785092920#27-0.4105870016#27i",
        Less,
        Less,
    );
    test("NaN", Nearest, Floor, "NaN", Equal, Equal);
    test("NaN-0.0i", Nearest, Floor, "NaN-0.0i", Equal, Equal);
    test("NaN+NaN*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN-Infinity*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("Infinity", Nearest, Floor, "2.0#1", Greater, Equal);
    test(
        "Infinity-0.0i",
        Nearest,
        Floor,
        "2.0#1-0.0i",
        Greater,
        Equal,
    );
    test(
        "Infinity-2.0i",
        Nearest,
        Floor,
        "2.0#1-0.0i",
        Greater,
        Equal,
    );
    test(
        "Infinity+Infinity*i",
        Nearest,
        Floor,
        "2.0#1",
        Greater,
        Equal,
    );
    test("Infinity+NaN*i", Nearest, Floor, "2.0#1", Greater, Equal);
    test("-Infinity", Nearest, Floor, "-2.0#1", Less, Equal);
    test("-Infinity-0.0i", Nearest, Floor, "-2.0#1-0.0i", Less, Equal);
    test("-Infinity+1.0i", Nearest, Floor, "-2.0#1", Less, Equal);
    test(
        "-Infinity-Infinity*i",
        Nearest,
        Floor,
        "-2.0#1-0.0i",
        Less,
        Equal,
    );
    test("0.0", Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0", Nearest, Floor, "-0.0", Equal, Equal);
    test("-0.0i", Nearest, Floor, "-0.0i", Equal, Equal);
    test("-0.0-0.0i", Nearest, Floor, "-0.0-0.0i", Equal, Equal);
    test("1.0", Nearest, Floor, "1.0#1", Greater, Equal);
    test("1.0-0.0i", Nearest, Floor, "1.0#1-0.0i", Greater, Equal);
    test("-1.0", Nearest, Floor, "-1.0#1", Less, Equal);
    test("-1.0-0.0i", Nearest, Floor, "-1.0#1-0.0i", Less, Equal);
    test("1.0i", Nearest, Floor, "1.0#1i", Equal, Less);
    test("-1.0i", Nearest, Floor, "-2.0#1i", Equal, Less);
    test("-1.0+1.0i", Nearest, Floor, "-1.0#1+0.50#1i", Greater, Less);
    test("-1.0-1.0i", Nearest, Floor, "-1.0#1-1.0#1i", Greater, Less);
    test("-2.0", Nearest, Floor, "-1.0#1", Greater, Equal);
    test("-2.0-0.0i", Nearest, Floor, "-1.0#1-0.0i", Greater, Equal);
    test("-3.0-0.0i", Nearest, Floor, "-1.5#2-0.0i", Less, Equal);
    test("-2.0+1.0i", Nearest, Floor, "-1.0#1+0.12#1i", Greater, Less);
    test("2.0", Nearest, Floor, "1.0#1", Less, Equal);
    test("0.5-0.5i", Nearest, Floor, "0.50#1-0.50#1i", Less, Less);
    test(
        "1.0e-30-1.0e-30i",
        Nearest,
        Floor,
        "9.984e-31#7-9.984e-31#7i",
        Less,
        Less,
    );
    test("-0.5", Nearest, Floor, "-0.50#1", Less, Equal);
    test("3.0+4.0i", Nearest, Floor, "1.5#2-0.094#2i", Less, Less);
    test("0.6+0.8i", Nearest, Floor, "0.750#4+0.688#4i", Less, Less);
    test("-0.4+0.8i", Nearest, Floor, "-0.562#4+0.750#4i", Less, Less);
    test("2.0-2.0i", Nearest, Floor, "2.0#1-0.25#1i", Greater, Less);
    test("-1.5-1.5i", Nearest, Floor, "-1.5#2-0.50#2i", Greater, Less);
    test("2.5i", Nearest, Floor, "3.0#3+0.62#3i", Less, Less);
    test("-0.0-3.0i", Nearest, Floor, "-3.0#2-0.19#2i", Greater, Less);
    test("Infinity+1.0i", Nearest, Floor, "2.0#1", Greater, Equal);
    test("-Infinity-1.0i", Nearest, Floor, "-2.0#1-0.0i", Less, Equal);
    test("2.0+Infinity*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-2.0-Infinity*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "-Infinity+Infinity*i",
        Nearest,
        Floor,
        "-2.0#1",
        Less,
        Equal,
    );
    test("2.0i", Nearest, Floor, "4.0#1+1.0#1i", Greater, Less);
    test("-0.0+2.0i", Nearest, Floor, "-4.0#1+1.0#1i", Less, Less);
    test("2.0-0.0i", Nearest, Floor, "1.0#1-0.0i", Less, Equal);
    test("-2.0i", Nearest, Floor, "4.0#1-2.0#1i", Greater, Less);
    test("-0.0-2.0i", Nearest, Floor, "-4.0#1-2.0#1i", Less, Less);
    test("4.75i", Nearest, Floor, "-4.00#5i", Equal, Less);
    test("1.5i", Nearest, Floor, "3.0#2i", Equal, Less);
    test(
        "100.0+5.0i",
        Nearest,
        Floor,
        "1.56#5-7.29e-44#5i",
        Less,
        Less,
    );
    test(
        "5.0-100.0i",
        Nearest,
        Floor,
        "1.56#5+0.00659#5i",
        Greater,
        Less,
    );
    test("-Infinity+4.0i", Nearest, Floor, "-2.0#1-0.0i", Less, Equal);
    test("4.0-Infinity*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "Infinity-Infinity*i",
        Nearest,
        Floor,
        "2.0#1-0.0i",
        Greater,
        Equal,
    );
    test("2.0+NaN*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN+0.0i", Nearest, Floor, "NaN", Equal, Equal);
    test("-0.0+NaN*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN+Infinity*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-Infinity+NaN*i", Nearest, Floor, "-2.0#1", Less, Equal);
}

#[test]
#[should_panic]
fn gudermannian_prec_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gudermannian_prec_round(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn gudermannian_prec_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gudermannian_prec_round_ref(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn gudermannian_prec_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gudermannian_prec_round_assign(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn gudermannian_prec_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gudermannian_prec_round(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn gudermannian_prec_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gudermannian_prec_round_ref(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn gudermannian_prec_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gudermannian_prec_round_assign(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn gudermannian_prec_round_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gudermannian_prec_round(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn gudermannian_prec_round_ref_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gudermannian_prec_round_ref(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn gudermannian_prec_round_assign_fail_3() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gudermannian_prec_round_assign(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn gudermannian_prec_round_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gudermannian_prec_round(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn gudermannian_prec_round_ref_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gudermannian_prec_round_ref(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn gudermannian_prec_round_assign_fail_4() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gudermannian_prec_round_assign(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn gudermannian_prec_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gudermannian_prec(0, 10);
}

#[test]
#[should_panic]
fn gudermannian_prec_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gudermannian_prec_ref(0, 10);
}

#[test]
#[should_panic]
fn gudermannian_prec_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gudermannian_prec_assign(0, 10);
}

#[test]
#[should_panic]
fn gudermannian_prec_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gudermannian_prec(10, 0);
}

#[test]
#[should_panic]
fn gudermannian_prec_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gudermannian_prec_ref(10, 0);
}

#[test]
#[should_panic]
fn gudermannian_prec_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gudermannian_prec_assign(10, 0);
}

#[test]
#[should_panic]
fn gudermannian_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gudermannian_round(Exact, Floor);
}

#[test]
#[should_panic]
fn gudermannian_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gudermannian_round_ref(Exact, Floor);
}

#[test]
#[should_panic]
fn gudermannian_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gudermannian_round_assign(Exact, Floor);
}

#[test]
#[should_panic]
fn gudermannian_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gudermannian_round(Floor, Exact);
}

#[test]
#[should_panic]
fn gudermannian_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gudermannian_round_ref(Floor, Exact);
}

#[test]
#[should_panic]
fn gudermannian_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gudermannian_round_assign(Floor, Exact);
}

#[allow(clippy::needless_pass_by_value)]
fn gudermannian_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (ComplexFloat, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = x.gudermannian_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.gudermannian_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
    for (z_alt, o_re_alt, o_im_alt) in [
        x.clone()
            .gudermannian_prec_round(prec_re, prec_im, rm_re, rm_im),
        (z_1, o_re_1, o_im_1),
    ] {
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    if !x.real.is_nan() && !x.imaginary.is_nan() {
        // - f(conj(x)) = conj(f(x))
        let (z_alt, o_re_alt, o_im_alt) = (&x)
            .conjugate()
            .gudermannian_prec_round(prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    if !x.real.is_nan() && !x.imaginary.is_nan() {
        // - f(-x) = -f(x)
        let (z_alt, o_re_alt, o_im_alt) =
            (-&x).gudermannian_prec_round(prec_re, prec_im, -rm_re, -rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&-&z)
        );
        assert_eq!(o_re_alt, o_re.reverse());
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - the parts of the inverse function are exchanged, if those of x are
    let y = ComplexFloat {
        real: x.imaginary.clone(),
        imaginary: x.real.clone(),
    };
    let (y, o_im_alt, o_re_alt) =
        y.inverse_gudermannian_prec_round_ref(prec_im, prec_re, rm_im, rm_re);
    let z_alt = ComplexFloat {
        real: y.imaginary,
        imaginary: y.real,
    };
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    if x.imaginary == 0u32 && !x.real.is_nan() {
        // - agrees with the real function on the real axis
        let (y, o) = x.real.gudermannian_prec_round_ref(prec_re, rm_re);
        assert_eq!(z.real, y);
        assert_eq!(o_re, o);
        assert_eq!(z.imaginary, 0u32);
        assert_eq!(o_im, Equal);
    }
    if x.real.lt_abs(&1000000u32)
        && x.imaginary.lt_abs(&1000000u32)
        && !(x.real == 0u32 && x.real.is_sign_negative())
    {
        // - agrees with `ComplexBigExponentFloat`
        let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::from(&x)
            .gudermannian_prec_round(prec_re, prec_im, rm_re, rm_im);
        assert_eq!(z_alt, ComplexBigExponentFloat::from(&z));
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn gudermannian_prec_round_properties() {
    complex_float_gudermannian_part_precs_and_rms_gen()
        .test_properties(gudermannian_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn gudermannian_prec_helper((x, prec_re, prec_im): (ComplexFloat, u64, u64)) {
    let (z, o_re, o_im) = x.gudermannian_prec_ref(prec_re, prec_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.gudermannian_prec_assign(prec_re, prec_im);
    for (z_alt, o_re_alt, o_im_alt) in
        [x.clone().gudermannian_prec(prec_re, prec_im), (z_1, o_re_1, o_im_1)]
    {
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    let (z_alt, o_re_alt, o_im_alt) =
        x.gudermannian_prec_round_ref(prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn gudermannian_prec_properties() {
    complex_float_part_precs_gen().test_properties(gudermannian_prec_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn gudermannian_round_helper((x, rm_re, rm_im): (ComplexFloat, RoundingMode, RoundingMode)) {
    let (z, o_re, o_im) = x.gudermannian_round_ref(rm_re, rm_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.gudermannian_round_assign(rm_re, rm_im);
    for (z_alt, o_re_alt, o_im_alt) in
        [x.clone().gudermannian_round(rm_re, rm_im), (z_1, o_re_1, o_im_1)]
    {
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    let prec = max(x.real.significant_bits(), x.imaginary.significant_bits());
    let (z_alt, o_re_alt, o_im_alt) = x.gudermannian_prec_round_ref(prec, prec, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn gudermannian_round_properties() {
    complex_float_gudermannian_rms_gen().test_properties(gudermannian_round_helper);
}

// Inputs whose parts are huge or tiny, or have very different sizes, so that a part of the result
// may be extremely close to a number with few bits.
#[test]
fn gudermannian_extreme() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.gudermannian_prec_round(5, 10, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_float",
            "({:#x}).gudermannian_prec_round(5, 10, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, \
            {o_im:?})",
            ComparableComplexFloatRef(&ComplexFloat::from_string_base(16, s).unwrap()),
            ComparableComplexFloatRef(&z)
        );
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test("1.0E-8000000", Floor, Ceiling, "f.8E-8000001", Less, Equal);
    test(
        "1.0E-8000000",
        Ceiling,
        Floor,
        "1.0E-8000000",
        Greater,
        Equal,
    );
    test("1.0E-8000000", Down, Up, "f.8E-8000001", Less, Equal);
    test("1.0E-8000000", Up, Down, "1.0E-8000000", Greater, Equal);
    test(
        "1.0E-8000000",
        Nearest,
        Nearest,
        "1.0E-8000000",
        Greater,
        Equal,
    );
    test(
        "1.0E-8000000i",
        Floor,
        Ceiling,
        "1.008E-8000000i",
        Equal,
        Greater,
    );
    test(
        "1.0E-8000000i",
        Ceiling,
        Floor,
        "1.000E-8000000i",
        Equal,
        Less,
    );
    test("1.0E-8000000i", Down, Up, "1.008E-8000000i", Equal, Greater);
    test("1.0E-8000000i", Up, Down, "1.000E-8000000i", Equal, Less);
    test(
        "1.0E-8000000i",
        Nearest,
        Nearest,
        "1.000E-8000000i",
        Equal,
        Less,
    );
    test(
        "1.0E-8000000+1.0E-8000000i",
        Floor,
        Ceiling,
        "1.0E-8000000+1.000E-8000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-8000000+1.0E-8000000i",
        Ceiling,
        Floor,
        "1.1E-8000000+f.fcE-8000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-8000000+1.0E-8000000i",
        Down,
        Up,
        "1.0E-8000000+1.000E-8000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-8000000+1.0E-8000000i",
        Up,
        Down,
        "1.1E-8000000+f.fcE-8000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-8000000+1.0E-8000000i",
        Nearest,
        Nearest,
        "1.0E-8000000+1.000E-8000000i",
        Less,
        Greater,
    );
    test(
        "7.0E-8000000+5.0E-8000000i",
        Floor,
        Ceiling,
        "7.0E-8000000+5.00E-8000000i",
        Less,
        Greater,
    );
    test(
        "7.0E-8000000+5.0E-8000000i",
        Ceiling,
        Floor,
        "7.4E-8000000+4.feE-8000000i",
        Greater,
        Less,
    );
    test(
        "7.0E-8000000+5.0E-8000000i",
        Down,
        Up,
        "7.0E-8000000+5.00E-8000000i",
        Less,
        Greater,
    );
    test(
        "7.0E-8000000+5.0E-8000000i",
        Up,
        Down,
        "7.4E-8000000+4.feE-8000000i",
        Greater,
        Less,
    );
    test(
        "7.0E-8000000+5.0E-8000000i",
        Nearest,
        Nearest,
        "7.0E-8000000+5.00E-8000000i",
        Less,
        Greater,
    );
    test(
        "7.0E-8000000+4.0E-8000000i",
        Floor,
        Ceiling,
        "6.cE-8000000+4.00E-8000000i",
        Less,
        Greater,
    );
    test(
        "7.0E-8000000+4.0E-8000000i",
        Ceiling,
        Floor,
        "7.0E-8000000+3.ffE-8000000i",
        Greater,
        Less,
    );
    test(
        "7.0E-8000000+4.0E-8000000i",
        Down,
        Up,
        "6.cE-8000000+4.00E-8000000i",
        Less,
        Greater,
    );
    test(
        "7.0E-8000000+4.0E-8000000i",
        Up,
        Down,
        "7.0E-8000000+3.ffE-8000000i",
        Greater,
        Less,
    );
    test(
        "7.0E-8000000+4.0E-8000000i",
        Nearest,
        Nearest,
        "7.0E-8000000+4.00E-8000000i",
        Greater,
        Greater,
    );
    test(
        "-3.0E-8000000+1.0E-8000001i",
        Floor,
        Ceiling,
        "-3.0E-8000000+1.000E-8000001i",
        Less,
        Greater,
    );
    test(
        "-3.0E-8000000+1.0E-8000001i",
        Ceiling,
        Floor,
        "-2.eE-8000000+f.fcE-8000002i",
        Greater,
        Less,
    );
    test(
        "-3.0E-8000000+1.0E-8000001i",
        Down,
        Up,
        "-2.eE-8000000+1.000E-8000001i",
        Greater,
        Greater,
    );
    test(
        "-3.0E-8000000+1.0E-8000001i",
        Up,
        Down,
        "-3.0E-8000000+f.fcE-8000002i",
        Less,
        Less,
    );
    test(
        "-3.0E-8000000+1.0E-8000001i",
        Nearest,
        Nearest,
        "-3.0E-8000000+1.000E-8000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-8000001+3.0E-8000000i",
        Floor,
        Ceiling,
        "1.0E-8000001+3.01E-8000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-8000001+3.0E-8000000i",
        Ceiling,
        Floor,
        "1.1E-8000001+3.00E-8000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-8000001+3.0E-8000000i",
        Down,
        Up,
        "1.0E-8000001+3.01E-8000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-8000001+3.0E-8000000i",
        Up,
        Down,
        "1.1E-8000001+3.00E-8000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-8000001+3.0E-8000000i",
        Nearest,
        Nearest,
        "1.0E-8000001+3.00E-8000000i",
        Less,
        Less,
    );
    test(
        "1.0E-8000000+1.0i",
        Floor,
        Ceiling,
        "1.dE-8000000+1.3a0i",
        Less,
        Greater,
    );
    test(
        "1.0E-8000000+1.0i",
        Ceiling,
        Floor,
        "1.eE-8000000+1.398i",
        Greater,
        Less,
    );
    test(
        "1.0E-8000000+1.0i",
        Down,
        Up,
        "1.dE-8000000+1.3a0i",
        Less,
        Greater,
    );
    test(
        "1.0E-8000000+1.0i",
        Up,
        Down,
        "1.eE-8000000+1.398i",
        Greater,
        Less,
    );
    test(
        "1.0E-8000000+1.0i",
        Nearest,
        Nearest,
        "1.eE-8000000+1.3a0i",
        Greater,
        Greater,
    );
    test(
        "1.0E-8000000+2.0i",
        Floor,
        Ceiling,
        "3.2+1.868i",
        Less,
        Greater,
    );
    test(
        "1.0E-8000000+2.0i",
        Ceiling,
        Floor,
        "3.4+1.860i",
        Greater,
        Less,
    );
    test("1.0E-8000000+2.0i", Down, Up, "3.2+1.868i", Less, Greater);
    test("1.0E-8000000+2.0i", Up, Down, "3.4+1.860i", Greater, Less);
    test(
        "1.0E-8000000+2.0i",
        Nearest,
        Nearest,
        "3.2+1.860i",
        Less,
        Less,
    );
    test(
        "-1.0E-8000000+2.0i",
        Floor,
        Ceiling,
        "-3.4+1.868i",
        Less,
        Greater,
    );
    test(
        "-1.0E-8000000+2.0i",
        Ceiling,
        Floor,
        "-3.2+1.860i",
        Greater,
        Less,
    );
    test(
        "-1.0E-8000000+2.0i",
        Down,
        Up,
        "-3.2+1.868i",
        Greater,
        Greater,
    );
    test("-1.0E-8000000+2.0i", Up, Down, "-3.4+1.860i", Less, Less);
    test(
        "-1.0E-8000000+2.0i",
        Nearest,
        Nearest,
        "-3.2+1.860i",
        Greater,
        Less,
    );
    test(
        "2.0+1.0E-8000000i",
        Floor,
        Ceiling,
        "1.4+4.42E-8000001i",
        Less,
        Greater,
    );
    test(
        "2.0+1.0E-8000000i",
        Ceiling,
        Floor,
        "1.5+4.40E-8000001i",
        Greater,
        Less,
    );
    test(
        "2.0+1.0E-8000000i",
        Down,
        Up,
        "1.4+4.42E-8000001i",
        Less,
        Greater,
    );
    test(
        "2.0+1.0E-8000000i",
        Up,
        Down,
        "1.5+4.40E-8000001i",
        Greater,
        Less,
    );
    test(
        "2.0+1.0E-8000000i",
        Nearest,
        Nearest,
        "1.5+4.40E-8000001i",
        Greater,
        Less,
    );
    test("1.0E+8000000", Floor, Ceiling, "1.9", Less, Equal);
    test("1.0E+8000000", Ceiling, Floor, "1.a", Greater, Equal);
    test("1.0E+8000000", Down, Up, "1.9", Less, Equal);
    test("1.0E+8000000", Up, Down, "1.a", Greater, Equal);
    test("1.0E+8000000", Nearest, Nearest, "1.9", Less, Equal);
    test("1.921fb54442d18i", Floor, Ceiling, "26.1i", Equal, Greater);
    test("1.921fb54442d18i", Ceiling, Floor, "26.0i", Equal, Less);
    test("1.921fb54442d18i", Down, Up, "26.1i", Equal, Greater);
    test("1.921fb54442d18i", Up, Down, "26.0i", Equal, Less);
    test("1.921fb54442d18i", Nearest, Nearest, "26.0i", Equal, Less);
    test(
        "1.921fb54442d19i",
        Floor,
        Ceiling,
        "3.2+25.1i",
        Less,
        Greater,
    );
    test(
        "1.921fb54442d19i",
        Ceiling,
        Floor,
        "3.4+25.0i",
        Greater,
        Less,
    );
    test("1.921fb54442d19i", Down, Up, "3.2+25.1i", Less, Greater);
    test("1.921fb54442d19i", Up, Down, "3.4+25.0i", Greater, Less);
    test(
        "1.921fb54442d19i",
        Nearest,
        Nearest,
        "3.2+25.1i",
        Less,
        Greater,
    );
    test(
        "1.0E-10+1.921fb54442d18i",
        Floor,
        Ceiling,
        "1.9+1c.70i",
        Less,
        Greater,
    );
    test(
        "1.0E-10+1.921fb54442d18i",
        Ceiling,
        Floor,
        "1.a+1c.68i",
        Greater,
        Less,
    );
    test(
        "1.0E-10+1.921fb54442d18i",
        Down,
        Up,
        "1.9+1c.70i",
        Less,
        Greater,
    );
    test(
        "1.0E-10+1.921fb54442d18i",
        Up,
        Down,
        "1.a+1c.68i",
        Greater,
        Less,
    );
    test(
        "1.0E-10+1.921fb54442d18i",
        Nearest,
        Nearest,
        "1.9+1c.68i",
        Less,
        Less,
    );
    test(
        "0.0000001+0.0000001bb67ae8584cai",
        Floor,
        Ceiling,
        "1.0E-7+1.bb8E-7i",
        Less,
        Greater,
    );
    test(
        "0.0000001+0.0000001bb67ae8584cai",
        Ceiling,
        Floor,
        "1.1E-7+1.bb0E-7i",
        Greater,
        Less,
    );
    test(
        "0.0000001+0.0000001bb67ae8584cai",
        Down,
        Up,
        "1.0E-7+1.bb8E-7i",
        Less,
        Greater,
    );
    test(
        "0.0000001+0.0000001bb67ae8584cai",
        Up,
        Down,
        "1.1E-7+1.bb0E-7i",
        Greater,
        Less,
    );
    test(
        "0.0000001+0.0000001bb67ae8584cai",
        Nearest,
        Nearest,
        "1.0E-7+1.bb8E-7i",
        Less,
        Greater,
    );
    test(
        "3.0+3.243f6a8885a3i",
        Floor,
        Ceiling,
        "1.a+e.08E-15i",
        Less,
        Greater,
    );
    test(
        "3.0+3.243f6a8885a3i",
        Ceiling,
        Floor,
        "1.b+e.04E-15i",
        Greater,
        Less,
    );
    test(
        "3.0+3.243f6a8885a3i",
        Down,
        Up,
        "1.a+e.08E-15i",
        Less,
        Greater,
    );
    test(
        "3.0+3.243f6a8885a3i",
        Up,
        Down,
        "1.b+e.04E-15i",
        Greater,
        Less,
    );
    test(
        "3.0+3.243f6a8885a3i",
        Nearest,
        Nearest,
        "1.b+e.08E-15i",
        Greater,
        Greater,
    );
    test(
        "1.0E+8000000+2.0i",
        Floor,
        Ceiling,
        "1.9+1.000E-268435456i",
        Less,
        Greater,
    );
    test("1.0E+8000000+2.0i", Ceiling, Floor, "1.a", Greater, Less);
    test(
        "1.0E+8000000+2.0i",
        Down,
        Up,
        "1.9+1.000E-268435456i",
        Less,
        Greater,
    );
    test("1.0E+8000000+2.0i", Up, Down, "1.a", Greater, Less);
    test("1.0E+8000000+2.0i", Nearest, Nearest, "1.9", Less, Less);
    test(
        "-1.0E+8000000-4.0i",
        Floor,
        Ceiling,
        "-1.a+1.000E-268435456i",
        Less,
        Greater,
    );
    test("-1.0E+8000000-4.0i", Ceiling, Floor, "-1.9", Greater, Less);
    test(
        "-1.0E+8000000-4.0i",
        Down,
        Up,
        "-1.9+1.000E-268435456i",
        Greater,
        Greater,
    );
    test("-1.0E+8000000-4.0i", Up, Down, "-1.a", Less, Less);
    test(
        "-1.0E+8000000-4.0i",
        Nearest,
        Nearest,
        "-1.9",
        Greater,
        Less,
    );
    test(
        "1.0E+8000000+3.0E-8000000i",
        Floor,
        Ceiling,
        "1.9+1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0E+8000000+3.0E-8000000i",
        Ceiling,
        Floor,
        "1.a",
        Greater,
        Less,
    );
    test(
        "1.0E+8000000+3.0E-8000000i",
        Down,
        Up,
        "1.9+1.000E-268435456i",
        Less,
        Greater,
    );
    test("1.0E+8000000+3.0E-8000000i", Up, Down, "1.a", Greater, Less);
    test(
        "1.0E+8000000+3.0E-8000000i",
        Nearest,
        Nearest,
        "1.9",
        Less,
        Less,
    );
}

#[test]
fn test_gudermannian() {
    let test = |s, out: &str| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_1 = x.clone();
        z_1.gudermannian_assign();
        for z in [x.clone().gudermannian(), (&x).gudermannian(), z_1] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        }
    };
    test("0.33333333-2.7182818i", "2.785092920#27-0.4105870016#27i");
    test("NaN", "NaN");
    test("NaN-0.0i", "NaN-0.0i");
    test("NaN+NaN*i", "NaN+NaN*i");
    test("1.0+NaN*i", "NaN+NaN*i");
    test("NaN+1.0i", "NaN+NaN*i");
    test("1.0+Infinity*i", "NaN+NaN*i");
    test("NaN-Infinity*i", "NaN+NaN*i");
    test("Infinity", "2.0#1");
    test("Infinity-0.0i", "2.0#1-0.0i");
    test("Infinity-2.0i", "2.0#1-0.0i");
    test("Infinity+Infinity*i", "2.0#1");
    test("Infinity+NaN*i", "2.0#1");
    test("-Infinity", "-2.0#1");
    test("-Infinity-0.0i", "-2.0#1-0.0i");
    test("-Infinity+1.0i", "-2.0#1");
    test("-Infinity-Infinity*i", "-2.0#1-0.0i");
    test("0.0", "0.0");
    test("-0.0", "-0.0");
    test("-0.0i", "-0.0i");
    test("-0.0-0.0i", "-0.0-0.0i");
    test("1.0", "1.0#1");
    test("1.0-0.0i", "1.0#1-0.0i");
    test("-1.0", "-1.0#1");
    test("-1.0-0.0i", "-1.0#1-0.0i");
    test("1.0i", "1.0#1i");
    test("-1.0i", "-1.0#1i");
    test("-1.0+1.0i", "-1.0#1+0.50#1i");
    test("-1.0-1.0i", "-1.0#1-0.50#1i");
    test("-2.0", "-1.0#1");
    test("-2.0-0.0i", "-1.0#1-0.0i");
    test("-3.0-0.0i", "-1.5#2-0.0i");
    test("-2.0+1.0i", "-1.0#1+0.25#1i");
    test("2.0", "1.0#1");
    test("0.5-0.5i", "0.50#1-0.50#1i");
    test("-0.5", "-0.50#1");
    test("3.0+4.0i", "1.5#2-0.062#2i");
    test("0.6+0.8i", "0.750#4+0.688#4i");
    test("-0.4+0.8i", "-0.562#4+0.812#4i");
    test("2.0-2.0i", "2.0#1-0.25#1i");
    test("-1.5-1.5i", "-1.5#2-0.50#2i");
    test("2.5i", "3.0#3+0.75#3i");
    test("-0.0-3.0i", "-3.0#2-0.12#2i");
    test("Infinity+1.0i", "2.0#1");
    test("-Infinity-1.0i", "-2.0#1-0.0i");
    test("2.0+Infinity*i", "NaN+NaN*i");
    test("-2.0-Infinity*i", "NaN+NaN*i");
    test("-Infinity+Infinity*i", "-2.0#1");
    test("2.0i", "4.0#1+2.0#1i");
    test("-0.0+2.0i", "-4.0#1+2.0#1i");
    test("2.0-0.0i", "1.0#1-0.0i");
    test("-2.0i", "4.0#1-2.0#1i");
    test("-0.0-2.0i", "-4.0#1-2.0#1i");
    test("4.75i", "-4.00#5i");
    test("1.5i", "3.0#2i");
    test("100.0+5.0i", "1.56#5-7.01e-44#5i");
    test("5.0-100.0i", "1.56#5+0.00684#5i");
    test("-Infinity+4.0i", "-2.0#1-0.0i");
    test("4.0-Infinity*i", "NaN+NaN*i");
    test("Infinity-Infinity*i", "2.0#1-0.0i");
    test("2.0+NaN*i", "NaN+NaN*i");
    test("NaN+0.0i", "NaN");
    test("-0.0+NaN*i", "NaN+NaN*i");
    test("NaN+Infinity*i", "NaN+NaN*i");
    test("-Infinity+NaN*i", "-2.0#1");
}

#[allow(clippy::needless_pass_by_value)]
fn gudermannian_helper(x: ComplexFloat) {
    let z = (&x).gudermannian();
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    z_1.gudermannian_assign();
    for z_alt in [x.clone().gudermannian(), z_1] {
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
    }
    assert_eq!(
        ComparableComplexFloatRef(&x.gudermannian_round_ref(Nearest, Nearest).0),
        ComparableComplexFloatRef(&z)
    );
}

#[test]
fn gudermannian_properties() {
    complex_float_gen().test_properties(gudermannian_helper);
}
