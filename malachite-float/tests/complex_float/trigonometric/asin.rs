// Copyright © 2027 Mikhail Hogrefe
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
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::num::trigonometric::traits::{Asin, AsinAssign};
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::test_util::generators::{
    complex_float_asin_part_precs_and_rms_gen, complex_float_asin_rms_gen, complex_float_gen,
    complex_float_part_precs_gen,
};
use malachite_float::{ComparableComplexFloatRef, ComplexBigExponentFloat, ComplexFloat};
use std::cmp::Ordering::{self, *};
use std::cmp::max;

#[test]
fn test_asin_prec_round() {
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
        let (o_re_1, o_im_1) = z_1.asin_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.clone().asin_prec_round(prec_re, prec_im, rm_re, rm_im),
            x.asin_prec_round_ref(prec_re, prec_im, rm_re, rm_im),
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
        "0.062#1-1.0#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Ceiling,
        Floor,
        "0.12#1-2.0#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Down,
        Up,
        "0.062#1-2.0#1i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Up,
        Down,
        "0.12#1-1.0#1i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Nearest,
        Nearest,
        "0.12#1-2.0#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Floor,
        Ceiling,
        "0.062#1-1.7315689188985570568161542170691#100i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Ceiling,
        Floor,
        "0.12#1-1.7315689188985570568161542170707#100i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Down,
        Up,
        "0.062#1-1.7315689188985570568161542170707#100i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Up,
        Down,
        "0.12#1-1.7315689188985570568161542170691#100i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Nearest,
        Nearest,
        "0.12#1-1.7315689188985570568161542170707#100i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Floor,
        Ceiling,
        "0.11467055376928729066855398518328#100-1.0#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Ceiling,
        Floor,
        "0.11467055376928729066855398518338#100-2.0#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Down,
        Up,
        "0.11467055376928729066855398518328#100-2.0#1i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Up,
        Down,
        "0.11467055376928729066855398518338#100-1.0#1i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Nearest,
        Nearest,
        "0.11467055376928729066855398518328#100-2.0#1i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Floor,
        Ceiling,
        "0.11467052#20-1.7315689188985570#53i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Ceiling,
        Floor,
        "0.11467063#20-1.7315689188985572#53i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Down,
        Up,
        "0.11467052#20-1.7315689188985572#53i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Up,
        Down,
        "0.11467063#20-1.7315689188985570#53i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Nearest,
        Nearest,
        "0.11467052#20-1.7315689188985570#53i",
        Less,
        Greater,
    );
    test("NaN", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN-0.0i", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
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
        "Infinity*i",
        Equal,
        Equal,
    );
    test(
        "NaN-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        10,
        5,
        Nearest,
        Floor,
        "1.5703#10+Infinity*i",
        Less,
        Equal,
    );
    test(
        "Infinity-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.5703#10-Infinity*i",
        Less,
        Equal,
    );
    test(
        "Infinity-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.5703#10-Infinity*i",
        Less,
        Equal,
    );
    test(
        "Infinity+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "0.78516#10+Infinity*i",
        Less,
        Equal,
    );
    test(
        "Infinity+NaN*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        10,
        5,
        Nearest,
        Floor,
        "-1.5703#10+Infinity*i",
        Greater,
        Equal,
    );
    test(
        "-Infinity-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.5703#10-Infinity*i",
        Greater,
        Equal,
    );
    test(
        "-Infinity+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.5703#10+Infinity*i",
        Greater,
        Equal,
    );
    test(
        "-Infinity-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-0.78516#10-Infinity*i",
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
    test("1.0", 10, 5, Nearest, Floor, "1.5703#10", Less, Equal);
    test(
        "1.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.5703#10-0.0i",
        Less,
        Equal,
    );
    test("-1.0", 10, 5, Nearest, Floor, "-1.5703#10", Greater, Equal);
    test(
        "-1.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.5703#10-0.0i",
        Greater,
        Equal,
    );
    test("1.0i", 10, 5, Nearest, Floor, "0.875#5i", Equal, Less);
    test("-1.0i", 10, 5, Nearest, Floor, "-0.906#5i", Equal, Less);
    test(
        "-1.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.66602#10+1.00#5i",
        Greater,
        Less,
    );
    test(
        "-1.0-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.66602#10-1.06#5i",
        Greater,
        Less,
    );
    test(
        "-2.0",
        10,
        5,
        Nearest,
        Floor,
        "-1.5703#10+1.31#5i",
        Greater,
        Less,
    );
    test(
        "-2.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.5703#10-1.38#5i",
        Greater,
        Less,
    );
    test(
        "-3.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.5703#10-1.81#5i",
        Greater,
        Less,
    );
    test(
        "-2.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.0625#10+1.44#5i",
        Greater,
        Less,
    );
    test(
        "2.0",
        10,
        5,
        Nearest,
        Floor,
        "1.5703#10+1.31#5i",
        Less,
        Less,
    );
    test(
        "0.5-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "0.45215#10-0.531#5i",
        Less,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        Nearest,
        Floor,
        "9.9840e-31#10-1.04e-30#5i",
        Greater,
        Less,
    );
    test("-0.5", 10, 5, Nearest, Floor, "-0.52344#10", Greater, Equal);
    test(
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.63379#10+2.25#5i",
        Less,
        Less,
    );
    test(
        "0.6+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "0.47900#10+0.812#5i",
        Less,
        Less,
    );
    test(
        "-0.4+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "-0.31396#10+0.750#5i",
        Greater,
        Less,
    );
    test(
        "2.0-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.75391#10-1.75#5i",
        Less,
        Less,
    );
    test(
        "-1.5-1.5i",
        10,
        5,
        Nearest,
        Floor,
        "-0.73047#10-1.50#5i",
        Less,
        Less,
    );
    test("2.5i", 10, 5, Nearest, Floor, "1.62#5i", Equal, Less);
    test(
        "-0.0-3.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0-1.88#5i",
        Equal,
        Less,
    );
    test(
        "Infinity+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.5703#10+Infinity*i",
        Less,
        Equal,
    );
    test(
        "-Infinity-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.5703#10-Infinity*i",
        Greater,
        Equal,
    );
    test(
        "2.0+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-2.0-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-0.78516#10+Infinity*i",
        Greater,
        Equal,
    );
    test("8.0i", 10, 5, Nearest, Floor, "2.75#5i", Equal, Less);
    test(
        "-0.0+2.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0+1.44#5i",
        Equal,
        Less,
    );
    test(
        "2.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.5703#10-1.38#5i",
        Less,
        Less,
    );
    test("0.5", 10, 5, Nearest, Floor, "0.52344#10", Less, Equal);
    test(
        "-0.5-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.52344#10-0.0i",
        Greater,
        Equal,
    );
    test("0.5i", 10, 5, Nearest, Floor, "0.469#5i", Equal, Less);
    test(
        "-0.0-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0-0.484#5i",
        Equal,
        Less,
    );
    test(
        "1.25+0.75i",
        10,
        5,
        Nearest,
        Floor,
        "0.91211#10+1.00#5i",
        Greater,
        Less,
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
    test("NaN+0.0i", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "-0.0+NaN*i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+NaN*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-0.0-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0-0.906#5i",
        Equal,
        Less,
    );
    test("0.0", 20, 20, Exact, Exact, "0.0", Equal, Equal);
    test("NaN", 20, 20, Exact, Exact, "NaN+NaN*i", Equal, Equal);
    test(
        "1.0+Infinity*i",
        20,
        20,
        Exact,
        Exact,
        "Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity*i",
        20,
        20,
        Exact,
        Exact,
        "Infinity*i",
        Equal,
        Equal,
    );
}

#[test]
fn test_asin_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexFloat::from_str(s).unwrap();
            let mut z_1 = x.clone();
            let (o_re_1, o_im_1) = z_1.asin_prec_assign(prec_re, prec_im);
            for (z, o_re, o_im) in [
                x.clone().asin_prec(prec_re, prec_im),
                x.asin_prec_ref(prec_re, prec_im),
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
        "0.12#1-2.0#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        "0.12#1-1.7315689188985570568161542170707#100i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        "0.11467055376928729066855398518328#100-2.0#1i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        "0.11467052#20-1.7315689188985570#53i",
        Less,
        Greater,
    );
    test("NaN", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN-0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", 10, 5, "Infinity*i", Equal, Equal);
    test("NaN-Infinity*i", 10, 5, "NaN-Infinity*i", Equal, Equal);
    test("Infinity", 10, 5, "1.5703#10+Infinity*i", Less, Equal);
    test("Infinity-0.0i", 10, 5, "1.5703#10-Infinity*i", Less, Equal);
    test("Infinity-2.0i", 10, 5, "1.5703#10-Infinity*i", Less, Equal);
    test(
        "Infinity+Infinity*i",
        10,
        5,
        "0.78516#10+Infinity*i",
        Less,
        Equal,
    );
    test("Infinity+NaN*i", 10, 5, "NaN+Infinity*i", Equal, Equal);
    test("-Infinity", 10, 5, "-1.5703#10+Infinity*i", Greater, Equal);
    test(
        "-Infinity-0.0i",
        10,
        5,
        "-1.5703#10-Infinity*i",
        Greater,
        Equal,
    );
    test(
        "-Infinity+1.0i",
        10,
        5,
        "-1.5703#10+Infinity*i",
        Greater,
        Equal,
    );
    test(
        "-Infinity-Infinity*i",
        10,
        5,
        "-0.78516#10-Infinity*i",
        Greater,
        Equal,
    );
    test("0.0", 10, 5, "0.0", Equal, Equal);
    test("-0.0", 10, 5, "-0.0", Equal, Equal);
    test("-0.0i", 10, 5, "-0.0i", Equal, Equal);
    test("-0.0-0.0i", 10, 5, "-0.0-0.0i", Equal, Equal);
    test("1.0", 10, 5, "1.5703#10", Less, Equal);
    test("1.0-0.0i", 10, 5, "1.5703#10-0.0i", Less, Equal);
    test("-1.0", 10, 5, "-1.5703#10", Greater, Equal);
    test("-1.0-0.0i", 10, 5, "-1.5703#10-0.0i", Greater, Equal);
    test("1.0i", 10, 5, "0.875#5i", Equal, Less);
    test("-1.0i", 10, 5, "-0.875#5i", Equal, Greater);
    test("-1.0+1.0i", 10, 5, "-0.66602#10+1.06#5i", Greater, Greater);
    test("-1.0-1.0i", 10, 5, "-0.66602#10-1.06#5i", Greater, Less);
    test("-2.0", 10, 5, "-1.5703#10+1.31#5i", Greater, Less);
    test("-2.0-0.0i", 10, 5, "-1.5703#10-1.31#5i", Greater, Greater);
    test("-3.0-0.0i", 10, 5, "-1.5703#10-1.75#5i", Greater, Greater);
    test("-2.0+1.0i", 10, 5, "-1.0625#10+1.50#5i", Greater, Greater);
    test("2.0", 10, 5, "1.5703#10+1.31#5i", Less, Less);
    test("0.5-0.5i", 10, 5, "0.45215#10-0.531#5i", Less, Less);
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        "9.9840e-31#10-9.86e-31#5i",
        Greater,
        Greater,
    );
    test("-0.5", 10, 5, "-0.52344#10", Greater, Equal);
    test("3.0+4.0i", 10, 5, "0.63379#10+2.25#5i", Less, Less);
    test("0.6+0.8i", 10, 5, "0.47900#10+0.812#5i", Less, Less);
    test("-0.4+0.8i", 10, 5, "-0.31396#10+0.781#5i", Greater, Greater);
    test("2.0-2.0i", 10, 5, "0.75391#10-1.75#5i", Less, Less);
    test("-1.5-1.5i", 10, 5, "-0.73047#10-1.44#5i", Less, Greater);
    test("2.5i", 10, 5, "1.62#5i", Equal, Less);
    test("-0.0-3.0i", 10, 5, "-0.0-1.81#5i", Equal, Greater);
    test("Infinity+1.0i", 10, 5, "1.5703#10+Infinity*i", Less, Equal);
    test(
        "-Infinity-1.0i",
        10,
        5,
        "-1.5703#10-Infinity*i",
        Greater,
        Equal,
    );
    test("2.0+Infinity*i", 10, 5, "Infinity*i", Equal, Equal);
    test("-2.0-Infinity*i", 10, 5, "-0.0-Infinity*i", Equal, Equal);
    test(
        "-Infinity+Infinity*i",
        10,
        5,
        "-0.78516#10+Infinity*i",
        Greater,
        Equal,
    );
    test("8.0i", 10, 5, "2.75#5i", Equal, Less);
    test("-0.0+2.0i", 10, 5, "-0.0+1.44#5i", Equal, Less);
    test("2.0-0.0i", 10, 5, "1.5703#10-1.31#5i", Less, Greater);
    test("0.5", 10, 5, "0.52344#10", Less, Equal);
    test("-0.5-0.0i", 10, 5, "-0.52344#10-0.0i", Greater, Equal);
    test("0.5i", 10, 5, "0.484#5i", Equal, Greater);
    test("-0.0-0.5i", 10, 5, "-0.0-0.484#5i", Equal, Less);
    test("1.25+0.75i", 10, 5, "0.91211#10+1.06#5i", Greater, Greater);
    test("2.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-0.0+NaN*i", 10, 5, "-0.0+NaN*i", Equal, Equal);
    test("NaN+Infinity*i", 10, 5, "NaN+Infinity*i", Equal, Equal);
    test("-Infinity+NaN*i", 10, 5, "NaN+Infinity*i", Equal, Equal);
    test("-0.0-1.0i", 10, 5, "-0.0-0.875#5i", Equal, Greater);
}

#[test]
fn test_asin_round() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_1 = x.clone();
        let (o_re_1, o_im_1) = z_1.asin_round_assign(rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.clone().asin_round(rm_re, rm_im),
            x.asin_round_ref(rm_re, rm_im),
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
        "0.1146705532#27-1.731568918#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        Ceiling,
        Floor,
        "0.1146705542#27-1.731568933#27i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        Down,
        Up,
        "0.1146705532#27-1.731568933#27i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        Up,
        Down,
        "0.1146705542#27-1.731568918#27i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        Nearest,
        Nearest,
        "0.1146705542#27-1.731568918#27i",
        Greater,
        Greater,
    );
    test("NaN", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN-0.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN+NaN*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", Nearest, Floor, "Infinity*i", Equal, Equal);
    test(
        "NaN-Infinity*i",
        Nearest,
        Floor,
        "NaN-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        Nearest,
        Floor,
        "2.0#1+Infinity*i",
        Greater,
        Equal,
    );
    test(
        "Infinity-0.0i",
        Nearest,
        Floor,
        "2.0#1-Infinity*i",
        Greater,
        Equal,
    );
    test(
        "Infinity-2.0i",
        Nearest,
        Floor,
        "2.0#1-Infinity*i",
        Greater,
        Equal,
    );
    test(
        "Infinity+Infinity*i",
        Nearest,
        Floor,
        "1.0#1+Infinity*i",
        Greater,
        Equal,
    );
    test(
        "Infinity+NaN*i",
        Nearest,
        Floor,
        "NaN+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        Nearest,
        Floor,
        "-2.0#1+Infinity*i",
        Less,
        Equal,
    );
    test(
        "-Infinity-0.0i",
        Nearest,
        Floor,
        "-2.0#1-Infinity*i",
        Less,
        Equal,
    );
    test(
        "-Infinity+1.0i",
        Nearest,
        Floor,
        "-2.0#1+Infinity*i",
        Less,
        Equal,
    );
    test(
        "-Infinity-Infinity*i",
        Nearest,
        Floor,
        "-1.0#1-Infinity*i",
        Less,
        Equal,
    );
    test("0.0", Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0", Nearest, Floor, "-0.0", Equal, Equal);
    test("-0.0i", Nearest, Floor, "-0.0i", Equal, Equal);
    test("-0.0-0.0i", Nearest, Floor, "-0.0-0.0i", Equal, Equal);
    test("1.0", Nearest, Floor, "2.0#1", Greater, Equal);
    test("1.0-0.0i", Nearest, Floor, "2.0#1-0.0i", Greater, Equal);
    test("-1.0", Nearest, Floor, "-2.0#1", Less, Equal);
    test("-1.0-0.0i", Nearest, Floor, "-2.0#1-0.0i", Less, Equal);
    test("1.0i", Nearest, Floor, "0.50#1i", Equal, Less);
    test("-1.0i", Nearest, Floor, "-1.0#1i", Equal, Less);
    test("-1.0+1.0i", Nearest, Floor, "-0.50#1+1.0#1i", Greater, Less);
    test("-1.0-1.0i", Nearest, Floor, "-0.50#1-2.0#1i", Greater, Less);
    test("-2.0", Nearest, Floor, "-2.0#1+1.0#1i", Less, Less);
    test("-2.0-0.0i", Nearest, Floor, "-2.0#1-2.0#1i", Less, Less);
    test("-3.0-0.0i", Nearest, Floor, "-1.5#2-2.0#2i", Greater, Less);
    test("-2.0+1.0i", Nearest, Floor, "-1.0#1+1.0#1i", Greater, Less);
    test("2.0", Nearest, Floor, "2.0#1+1.0#1i", Greater, Less);
    test("0.5-0.5i", Nearest, Floor, "0.50#1-1.0#1i", Greater, Less);
    test(
        "1.0e-30-1.0e-30i",
        Nearest,
        Floor,
        "9.984e-31#7-1.011e-30#7i",
        Greater,
        Less,
    );
    test("-0.5", Nearest, Floor, "-0.50#1", Greater, Equal);
    test("3.0+4.0i", Nearest, Floor, "0.75#2+2.0#2i", Greater, Less);
    test("0.6+0.8i", Nearest, Floor, "0.469#4+0.812#4i", Less, Less);
    test(
        "-0.4+0.8i",
        Nearest,
        Floor,
        "-0.312#4+0.750#4i",
        Greater,
        Less,
    );
    test("2.0-2.0i", Nearest, Floor, "1.0#1-2.0#1i", Greater, Less);
    test("-1.5-1.5i", Nearest, Floor, "-0.75#2-1.5#2i", Less, Less);
    test("2.5i", Nearest, Floor, "1.5#3i", Equal, Less);
    test("-0.0-3.0i", Nearest, Floor, "-0.0-2.0#2i", Equal, Less);
    test(
        "Infinity+1.0i",
        Nearest,
        Floor,
        "2.0#1+Infinity*i",
        Greater,
        Equal,
    );
    test(
        "-Infinity-1.0i",
        Nearest,
        Floor,
        "-2.0#1-Infinity*i",
        Less,
        Equal,
    );
    test("2.0+Infinity*i", Nearest, Floor, "Infinity*i", Equal, Equal);
    test(
        "-2.0-Infinity*i",
        Nearest,
        Floor,
        "-0.0-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+Infinity*i",
        Nearest,
        Floor,
        "-1.0#1+Infinity*i",
        Less,
        Equal,
    );
    test("8.0i", Nearest, Floor, "2.0#1i", Equal, Less);
    test("-0.0+2.0i", Nearest, Floor, "-0.0+1.0#1i", Equal, Less);
    test("2.0-0.0i", Nearest, Floor, "2.0#1-2.0#1i", Greater, Less);
    test("0.5", Nearest, Floor, "0.50#1", Less, Equal);
    test("-0.5-0.0i", Nearest, Floor, "-0.50#1-0.0i", Greater, Equal);
    test("0.5i", Nearest, Floor, "0.25#1i", Equal, Less);
    test("-0.0-0.5i", Nearest, Floor, "-0.0-0.50#1i", Equal, Less);
    test("1.25+0.75i", Nearest, Floor, "0.88#3+1.0#3i", Less, Less);
    test("2.0+NaN*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN+0.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-0.0+NaN*i", Nearest, Floor, "-0.0+NaN*i", Equal, Equal);
    test(
        "NaN+Infinity*i",
        Nearest,
        Floor,
        "NaN+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+NaN*i",
        Nearest,
        Floor,
        "NaN+Infinity*i",
        Equal,
        Equal,
    );
    test("-0.0-1.0i", Nearest, Floor, "-0.0-1.0#1i", Equal, Less);
}

#[test]
#[should_panic]
fn asin_prec_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asin_prec_round(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn asin_prec_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asin_prec_round_ref(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn asin_prec_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asin_prec_round_assign(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn asin_prec_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asin_prec_round(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn asin_prec_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asin_prec_round_ref(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn asin_prec_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asin_prec_round_assign(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn asin_prec_round_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asin_prec_round(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn asin_prec_round_ref_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asin_prec_round_ref(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn asin_prec_round_assign_fail_3() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asin_prec_round_assign(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn asin_prec_round_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asin_prec_round(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn asin_prec_round_ref_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asin_prec_round_ref(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn asin_prec_round_assign_fail_4() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asin_prec_round_assign(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn asin_prec_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asin_prec(0, 10);
}

#[test]
#[should_panic]
fn asin_prec_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asin_prec_ref(0, 10);
}

#[test]
#[should_panic]
fn asin_prec_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asin_prec_assign(0, 10);
}

#[test]
#[should_panic]
fn asin_prec_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asin_prec(10, 0);
}

#[test]
#[should_panic]
fn asin_prec_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asin_prec_ref(10, 0);
}

#[test]
#[should_panic]
fn asin_prec_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asin_prec_assign(10, 0);
}

#[test]
#[should_panic]
fn asin_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asin_round(Exact, Floor);
}

#[test]
#[should_panic]
fn asin_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asin_round_ref(Exact, Floor);
}

#[test]
#[should_panic]
fn asin_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asin_round_assign(Exact, Floor);
}

#[test]
#[should_panic]
fn asin_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asin_round(Floor, Exact);
}

#[test]
#[should_panic]
fn asin_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asin_round_ref(Floor, Exact);
}

#[test]
#[should_panic]
fn asin_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asin_round_assign(Floor, Exact);
}

#[allow(clippy::needless_pass_by_value)]
fn asin_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (ComplexFloat, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = x.asin_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.asin_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
    for (z_alt, o_re_alt, o_im_alt) in
        [x.clone().asin_prec_round(prec_re, prec_im, rm_re, rm_im), (z_1, o_re_1, o_im_1)]
    {
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    if !x.imaginary.is_nan() {
        // - f(conj(x)) = conj(f(x))
        let (z_alt, o_re_alt, o_im_alt) = (&x)
            .conjugate()
            .asin_prec_round(prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    if !x.real.is_nan() && !x.imaginary.is_nan() {
        // - f(-x) = -f(x)
        let (z_alt, o_re_alt, o_im_alt) = (-&x).asin_prec_round(prec_re, prec_im, -rm_re, -rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&-&z)
        );
        assert_eq!(o_re_alt, o_re.reverse());
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - agrees with the functions of a `Float` on the axes
    if x.imaginary == 0u32 && x.real.le_abs(&1u32) {
        let (y, o) = x.real.asin_prec_round_ref(prec_re, rm_re);
        assert_eq!(z.real, y);
        assert_eq!(o_re, o);
        assert_eq!(z.imaginary, 0u32);
        assert_eq!(o_im, Equal);
    }
    if x.real == 0u32 && !x.imaginary.is_nan() {
        let (y, o) = x.imaginary.asinh_prec_round_ref(prec_im, rm_im);
        assert_eq!(z.imaginary, y);
        assert_eq!(o_im, o);
    }
    if !(x.real == 0u32 && x.real.is_sign_negative()
        || x.imaginary == 0u32 && x.imaginary.is_sign_negative())
        && !x.real.is_nan()
        && !x.imaginary.is_nan()
    {
        // - agrees with `ComplexBigExponentFloat`
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::from(&x).asin_prec_round(prec_re, prec_im, rm_re, rm_im);
        assert_eq!(z_alt, ComplexBigExponentFloat::from(&z));
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn asin_prec_round_properties() {
    complex_float_asin_part_precs_and_rms_gen().test_properties(asin_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn asin_prec_helper((x, prec_re, prec_im): (ComplexFloat, u64, u64)) {
    let (z, o_re, o_im) = x.asin_prec_ref(prec_re, prec_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.asin_prec_assign(prec_re, prec_im);
    for (z_alt, o_re_alt, o_im_alt) in
        [x.clone().asin_prec(prec_re, prec_im), (z_1, o_re_1, o_im_1)]
    {
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    let (z_alt, o_re_alt, o_im_alt) = x.asin_prec_round_ref(prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn asin_prec_properties() {
    complex_float_part_precs_gen().test_properties(asin_prec_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn asin_round_helper((x, rm_re, rm_im): (ComplexFloat, RoundingMode, RoundingMode)) {
    let (z, o_re, o_im) = x.asin_round_ref(rm_re, rm_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.asin_round_assign(rm_re, rm_im);
    for (z_alt, o_re_alt, o_im_alt) in [x.clone().asin_round(rm_re, rm_im), (z_1, o_re_1, o_im_1)] {
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    let prec = max(x.real.significant_bits(), x.imaginary.significant_bits());
    let (z_alt, o_re_alt, o_im_alt) = x.asin_prec_round_ref(prec, prec, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn asin_round_properties() {
    complex_float_asin_rms_gen().test_properties(asin_round_helper);
}

// Inputs whose parts are huge or tiny, or have very different sizes, so that a part of the result
// may be extremely close to a number with few bits.
#[test]
fn asin_extreme() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.asin_prec_round(5, 10, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_float",
            "({:#x}).asin_prec_round(5, 10, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&ComplexFloat::from_string_base(16, s).unwrap()),
            ComparableComplexFloatRef(&z)
        );
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "1.0E-100000000",
        Floor,
        Ceiling,
        "1.0E-100000000",
        Less,
        Equal,
    );
    test(
        "1.0E-100000000",
        Ceiling,
        Floor,
        "1.1E-100000000",
        Greater,
        Equal,
    );
    test("1.0E-100000000", Down, Up, "1.0E-100000000", Less, Equal);
    test("1.0E-100000000", Up, Down, "1.1E-100000000", Greater, Equal);
    test(
        "1.0E-100000000",
        Nearest,
        Nearest,
        "1.0E-100000000",
        Less,
        Equal,
    );
    test(
        "1.0E-100000000i",
        Floor,
        Ceiling,
        "1.000E-100000000i",
        Equal,
        Greater,
    );
    test(
        "1.0E-100000000i",
        Ceiling,
        Floor,
        "f.fcE-100000001i",
        Equal,
        Less,
    );
    test(
        "1.0E-100000000i",
        Down,
        Up,
        "1.000E-100000000i",
        Equal,
        Greater,
    );
    test("1.0E-100000000i", Up, Down, "f.fcE-100000001i", Equal, Less);
    test(
        "1.0E-100000000i",
        Nearest,
        Nearest,
        "1.000E-100000000i",
        Equal,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Floor,
        Ceiling,
        "f.8E-100000001+1.008E-100000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Ceiling,
        Floor,
        "1.0E-100000000+1.000E-100000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Down,
        Up,
        "f.8E-100000001+1.008E-100000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Up,
        Down,
        "1.0E-100000000+1.000E-100000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Nearest,
        Nearest,
        "1.0E-100000000+1.000E-100000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-200000000i",
        Floor,
        Ceiling,
        "1.0E-100000000+1.008E-200000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-200000000i",
        Ceiling,
        Floor,
        "1.1E-100000000+1.000E-200000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-200000000i",
        Down,
        Up,
        "1.0E-100000000+1.008E-200000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-200000000i",
        Up,
        Down,
        "1.1E-100000000+1.000E-200000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-200000000i",
        Nearest,
        Nearest,
        "1.0E-100000000+1.000E-200000000i",
        Less,
        Less,
    );
    test(
        "1.0E-200000000+1.0E-100000000i",
        Floor,
        Ceiling,
        "f.8E-200000001+1.000E-100000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-200000000+1.0E-100000000i",
        Ceiling,
        Floor,
        "1.0E-200000000+f.fcE-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-200000000+1.0E-100000000i",
        Down,
        Up,
        "f.8E-200000001+1.000E-100000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-200000000+1.0E-100000000i",
        Up,
        Down,
        "1.0E-200000000+f.fcE-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-200000000+1.0E-100000000i",
        Nearest,
        Nearest,
        "1.0E-200000000+1.000E-100000000i",
        Greater,
        Greater,
    );
    test(
        "3.0E-100000000-5.0E-100000000i",
        Floor,
        Ceiling,
        "2.eE-100000000-5.00E-100000000i",
        Less,
        Greater,
    );
    test(
        "3.0E-100000000-5.0E-100000000i",
        Ceiling,
        Floor,
        "3.0E-100000000-5.02E-100000000i",
        Greater,
        Less,
    );
    test(
        "3.0E-100000000-5.0E-100000000i",
        Down,
        Up,
        "2.eE-100000000-5.02E-100000000i",
        Less,
        Less,
    );
    test(
        "3.0E-100000000-5.0E-100000000i",
        Up,
        Down,
        "3.0E-100000000-5.00E-100000000i",
        Greater,
        Greater,
    );
    test(
        "3.0E-100000000-5.0E-100000000i",
        Nearest,
        Nearest,
        "3.0E-100000000-5.00E-100000000i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        Floor,
        Ceiling,
        "1.9+1.008E-50000000i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        Ceiling,
        Floor,
        "1.a+1.000E-50000000i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        Down,
        Up,
        "1.9+1.008E-50000000i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        Up,
        Down,
        "1.a+1.000E-50000000i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        Nearest,
        Nearest,
        "1.9+1.000E-50000000i",
        Less,
        Less,
    );
    test(
        "-1.0+1.0E-100000000i",
        Floor,
        Ceiling,
        "-1.a+1.008E-50000000i",
        Less,
        Greater,
    );
    test(
        "-1.0+1.0E-100000000i",
        Ceiling,
        Floor,
        "-1.9+1.000E-50000000i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0E-100000000i",
        Down,
        Up,
        "-1.9+1.008E-50000000i",
        Greater,
        Greater,
    );
    test(
        "-1.0+1.0E-100000000i",
        Up,
        Down,
        "-1.a+1.000E-50000000i",
        Less,
        Less,
    );
    test(
        "-1.0+1.0E-100000000i",
        Nearest,
        Nearest,
        "-1.9+1.000E-50000000i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-200000000i",
        Floor,
        Ceiling,
        "1.9+1.008E-100000000i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-200000000i",
        Ceiling,
        Floor,
        "1.a+1.000E-100000000i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-200000000i",
        Down,
        Up,
        "1.9+1.008E-100000000i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-200000000i",
        Up,
        Down,
        "1.a+1.000E-100000000i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-200000000i",
        Nearest,
        Nearest,
        "1.9+1.000E-100000000i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000+1.0i",
        Floor,
        Ceiling,
        "b.0E-100000001+0.e1ci",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0i",
        Ceiling,
        Floor,
        "b.8E-100000001+0.e18i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0i",
        Down,
        Up,
        "b.0E-100000001+0.e1ci",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0i",
        Up,
        Down,
        "b.8E-100000001+0.e18i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0i",
        Nearest,
        Nearest,
        "b.8E-100000001+0.e1ci",
        Greater,
        Greater,
    );
    test(
        "-1.0E-100000000-1.0i",
        Floor,
        Ceiling,
        "-b.8E-100000001-0.e18i",
        Less,
        Greater,
    );
    test(
        "-1.0E-100000000-1.0i",
        Ceiling,
        Floor,
        "-b.0E-100000001-0.e1ci",
        Greater,
        Less,
    );
    test(
        "-1.0E-100000000-1.0i",
        Down,
        Up,
        "-b.0E-100000001-0.e1ci",
        Greater,
        Less,
    );
    test(
        "-1.0E-100000000-1.0i",
        Up,
        Down,
        "-b.8E-100000001-0.e18i",
        Less,
        Greater,
    );
    test(
        "-1.0E-100000000-1.0i",
        Nearest,
        Nearest,
        "-b.8E-100000001-0.e1ci",
        Less,
        Less,
    );
    test(
        "1.0E-200000000+1.0i",
        Floor,
        Ceiling,
        "b.0E-200000001+0.e1ci",
        Less,
        Greater,
    );
    test(
        "1.0E-200000000+1.0i",
        Ceiling,
        Floor,
        "b.8E-200000001+0.e18i",
        Greater,
        Less,
    );
    test(
        "1.0E-200000000+1.0i",
        Down,
        Up,
        "b.0E-200000001+0.e1ci",
        Less,
        Greater,
    );
    test(
        "1.0E-200000000+1.0i",
        Up,
        Down,
        "b.8E-200000001+0.e18i",
        Greater,
        Less,
    );
    test(
        "1.0E-200000000+1.0i",
        Nearest,
        Nearest,
        "b.8E-200000001+0.e1ci",
        Greater,
        Greater,
    );
    test(
        "1.4+3.0E-100000000i",
        Floor,
        Ceiling,
        "1.9+0.b18i",
        Less,
        Greater,
    );
    test(
        "1.4+3.0E-100000000i",
        Ceiling,
        Floor,
        "1.a+0.b14i",
        Greater,
        Less,
    );
    test("1.4+3.0E-100000000i", Down, Up, "1.9+0.b18i", Less, Greater);
    test("1.4+3.0E-100000000i", Up, Down, "1.a+0.b14i", Greater, Less);
    test(
        "1.4+3.0E-100000000i",
        Nearest,
        Nearest,
        "1.9+0.b18i",
        Less,
        Greater,
    );
    test(
        "-1.4+3.0E-100000000i",
        Floor,
        Ceiling,
        "-1.a+0.b18i",
        Less,
        Greater,
    );
    test(
        "-1.4+3.0E-100000000i",
        Ceiling,
        Floor,
        "-1.9+0.b14i",
        Greater,
        Less,
    );
    test(
        "-1.4+3.0E-100000000i",
        Down,
        Up,
        "-1.9+0.b18i",
        Greater,
        Greater,
    );
    test("-1.4+3.0E-100000000i", Up, Down, "-1.a+0.b14i", Less, Less);
    test(
        "-1.4+3.0E-100000000i",
        Nearest,
        Nearest,
        "-1.9+0.b18i",
        Greater,
        Greater,
    );
    test(
        "2.0+1.0E-100000000i",
        Floor,
        Ceiling,
        "1.9+1.518i",
        Less,
        Greater,
    );
    test(
        "2.0+1.0E-100000000i",
        Ceiling,
        Floor,
        "1.a+1.510i",
        Greater,
        Less,
    );
    test("2.0+1.0E-100000000i", Down, Up, "1.9+1.518i", Less, Greater);
    test("2.0+1.0E-100000000i", Up, Down, "1.a+1.510i", Greater, Less);
    test(
        "2.0+1.0E-100000000i",
        Nearest,
        Nearest,
        "1.9+1.510i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000+2.0i",
        Floor,
        Ceiling,
        "7.0E-100000001+1.720i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+2.0i",
        Ceiling,
        Floor,
        "7.4E-100000001+1.718i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+2.0i",
        Down,
        Up,
        "7.0E-100000001+1.720i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+2.0i",
        Up,
        Down,
        "7.4E-100000001+1.718i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+2.0i",
        Nearest,
        Nearest,
        "7.4E-100000001+1.718i",
        Greater,
        Less,
    );
    test(
        "0.8+1.0E-100000000i",
        Floor,
        Ceiling,
        "0.80+1.280E-100000000i",
        Less,
        Greater,
    );
    test(
        "0.8+1.0E-100000000i",
        Ceiling,
        Floor,
        "0.88+1.278E-100000000i",
        Greater,
        Less,
    );
    test(
        "0.8+1.0E-100000000i",
        Down,
        Up,
        "0.80+1.280E-100000000i",
        Less,
        Greater,
    );
    test(
        "0.8+1.0E-100000000i",
        Up,
        Down,
        "0.88+1.278E-100000000i",
        Greater,
        Less,
    );
    test(
        "0.8+1.0E-100000000i",
        Nearest,
        Nearest,
        "0.88+1.278E-100000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+0.8i",
        Floor,
        Ceiling,
        "e.0E-100000001+0.7b4i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+0.8i",
        Ceiling,
        Floor,
        "e.8E-100000001+0.7b2i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+0.8i",
        Down,
        Up,
        "e.0E-100000001+0.7b4i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+0.8i",
        Up,
        Down,
        "e.8E-100000001+0.7b2i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+0.8i",
        Nearest,
        Nearest,
        "e.8E-100000001+0.7b4i",
        Greater,
        Greater,
    );
    test(
        "1.0E+100000000",
        Floor,
        Ceiling,
        "1.9+1.088E+7i",
        Less,
        Greater,
    );
    test(
        "1.0E+100000000",
        Ceiling,
        Floor,
        "1.a+1.080E+7i",
        Greater,
        Less,
    );
    test("1.0E+100000000", Down, Up, "1.9+1.088E+7i", Less, Greater);
    test("1.0E+100000000", Up, Down, "1.a+1.080E+7i", Greater, Less);
    test(
        "1.0E+100000000",
        Nearest,
        Nearest,
        "1.9+1.088E+7i",
        Less,
        Greater,
    );
    test(
        "-1.0E+100000000i",
        Floor,
        Ceiling,
        "-1.080E+7i",
        Equal,
        Greater,
    );
    test(
        "-1.0E+100000000i",
        Ceiling,
        Floor,
        "-1.088E+7i",
        Equal,
        Less,
    );
    test("-1.0E+100000000i", Down, Up, "-1.088E+7i", Equal, Less);
    test("-1.0E+100000000i", Up, Down, "-1.080E+7i", Equal, Greater);
    test(
        "-1.0E+100000000i",
        Nearest,
        Nearest,
        "-1.088E+7i",
        Equal,
        Less,
    );
    test(
        "1.0E+100000000+1.0i",
        Floor,
        Ceiling,
        "1.9+1.088E+7i",
        Less,
        Greater,
    );
    test(
        "1.0E+100000000+1.0i",
        Ceiling,
        Floor,
        "1.a+1.080E+7i",
        Greater,
        Less,
    );
    test(
        "1.0E+100000000+1.0i",
        Down,
        Up,
        "1.9+1.088E+7i",
        Less,
        Greater,
    );
    test(
        "1.0E+100000000+1.0i",
        Up,
        Down,
        "1.a+1.080E+7i",
        Greater,
        Less,
    );
    test(
        "1.0E+100000000+1.0i",
        Nearest,
        Nearest,
        "1.9+1.088E+7i",
        Less,
        Greater,
    );
    test(
        "1.0-1.0E+100000000i",
        Floor,
        Ceiling,
        "f.8E-100000001-1.080E+7i",
        Less,
        Greater,
    );
    test(
        "1.0-1.0E+100000000i",
        Ceiling,
        Floor,
        "1.0E-100000000-1.088E+7i",
        Greater,
        Less,
    );
    test(
        "1.0-1.0E+100000000i",
        Down,
        Up,
        "f.8E-100000001-1.088E+7i",
        Less,
        Less,
    );
    test(
        "1.0-1.0E+100000000i",
        Up,
        Down,
        "1.0E-100000000-1.080E+7i",
        Greater,
        Greater,
    );
    test(
        "1.0-1.0E+100000000i",
        Nearest,
        Nearest,
        "1.0E-100000000-1.088E+7i",
        Greater,
        Less,
    );
    test(
        "1.0E+100000000+1.0E+100000000i",
        Floor,
        Ceiling,
        "0.c8+1.088E+7i",
        Less,
        Greater,
    );
    test(
        "1.0E+100000000+1.0E+100000000i",
        Ceiling,
        Floor,
        "0.d0+1.080E+7i",
        Greater,
        Less,
    );
    test(
        "1.0E+100000000+1.0E+100000000i",
        Down,
        Up,
        "0.c8+1.088E+7i",
        Less,
        Greater,
    );
    test(
        "1.0E+100000000+1.0E+100000000i",
        Up,
        Down,
        "0.d0+1.080E+7i",
        Greater,
        Less,
    );
    test(
        "1.0E+100000000+1.0E+100000000i",
        Nearest,
        Nearest,
        "0.c8+1.088E+7i",
        Less,
        Greater,
    );
    test(
        "1.0E+100000000+1.0E-100000000i",
        Floor,
        Ceiling,
        "1.9+1.088E+7i",
        Less,
        Greater,
    );
    test(
        "1.0E+100000000+1.0E-100000000i",
        Ceiling,
        Floor,
        "1.a+1.080E+7i",
        Greater,
        Less,
    );
    test(
        "1.0E+100000000+1.0E-100000000i",
        Down,
        Up,
        "1.9+1.088E+7i",
        Less,
        Greater,
    );
    test(
        "1.0E+100000000+1.0E-100000000i",
        Up,
        Down,
        "1.a+1.080E+7i",
        Greater,
        Less,
    );
    test(
        "1.0E+100000000+1.0E-100000000i",
        Nearest,
        Nearest,
        "1.9+1.088E+7i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E+100000000i",
        Floor,
        Ceiling,
        "f.8E-200000001+1.088E+7i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E+100000000i",
        Ceiling,
        Floor,
        "1.0E-200000000+1.080E+7i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E+100000000i",
        Down,
        Up,
        "f.8E-200000001+1.088E+7i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E+100000000i",
        Up,
        Down,
        "1.0E-200000000+1.080E+7i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E+100000000i",
        Nearest,
        Nearest,
        "1.0E-200000000+1.088E+7i",
        Greater,
        Greater,
    );
    test(
        "3.0E+100000000-5.0E+100000000i",
        Floor,
        Ceiling,
        "0.88-1.080E+7i",
        Less,
        Greater,
    );
    test(
        "3.0E+100000000-5.0E+100000000i",
        Ceiling,
        Floor,
        "0.90-1.088E+7i",
        Greater,
        Less,
    );
    test(
        "3.0E+100000000-5.0E+100000000i",
        Down,
        Up,
        "0.88-1.088E+7i",
        Less,
        Less,
    );
    test(
        "3.0E+100000000-5.0E+100000000i",
        Up,
        Down,
        "0.90-1.080E+7i",
        Greater,
        Greater,
    );
    test(
        "3.0E+100000000-5.0E+100000000i",
        Nearest,
        Nearest,
        "0.88-1.088E+7i",
        Less,
        Less,
    );
    test("1.4+0.ci", Floor, Ceiling, "0.e8+1.088i", Less, Greater);
    test("1.4+0.ci", Ceiling, Floor, "0.f0+1.080i", Greater, Less);
    test("1.4+0.ci", Down, Up, "0.e8+1.088i", Less, Greater);
    test("1.4+0.ci", Up, Down, "0.f0+1.080i", Greater, Less);
    test("1.4+0.ci", Nearest, Nearest, "0.e8+1.080i", Less, Less);
    test("-2.2+1.ei", Floor, Ceiling, "-0.d8+1.bb8i", Less, Greater);
    test("-2.2+1.ei", Ceiling, Floor, "-0.d0+1.bb0i", Greater, Less);
    test("-2.2+1.ei", Down, Up, "-0.d0+1.bb8i", Greater, Greater);
    test("-2.2+1.ei", Up, Down, "-0.d8+1.bb0i", Less, Less);
    test(
        "-2.2+1.ei",
        Nearest,
        Nearest,
        "-0.d0+1.bb8i",
        Greater,
        Greater,
    );
    test(
        "0.ffffffffffffffffffffffff+0.000000000001i",
        Floor,
        Ceiling,
        "1.9+1.000E-6i",
        Less,
        Greater,
    );
    test(
        "0.ffffffffffffffffffffffff+0.000000000001i",
        Ceiling,
        Floor,
        "1.a+f.fcE-7i",
        Greater,
        Less,
    );
    test(
        "0.ffffffffffffffffffffffff+0.000000000001i",
        Down,
        Up,
        "1.9+1.000E-6i",
        Less,
        Greater,
    );
    test(
        "0.ffffffffffffffffffffffff+0.000000000001i",
        Up,
        Down,
        "1.a+f.fcE-7i",
        Greater,
        Less,
    );
    test(
        "0.ffffffffffffffffffffffff+0.000000000001i",
        Nearest,
        Nearest,
        "1.9+1.000E-6i",
        Less,
        Greater,
    );
    test(
        "0.b504f333f9de6484+0.b504f333f9de6484i",
        Floor,
        Ceiling,
        "0.90+0.c3ci",
        Less,
        Greater,
    );
    test(
        "0.b504f333f9de6484+0.b504f333f9de6484i",
        Ceiling,
        Floor,
        "0.98+0.c38i",
        Greater,
        Less,
    );
    test(
        "0.b504f333f9de6484+0.b504f333f9de6484i",
        Down,
        Up,
        "0.90+0.c3ci",
        Less,
        Greater,
    );
    test(
        "0.b504f333f9de6484+0.b504f333f9de6484i",
        Up,
        Down,
        "0.98+0.c38i",
        Greater,
        Less,
    );
    test(
        "0.b504f333f9de6484+0.b504f333f9de6484i",
        Nearest,
        Nearest,
        "0.90+0.c3ci",
        Less,
        Greater,
    );
}

#[test]
fn test_asin() {
    let test = |s, out: &str| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_1 = x.clone();
        z_1.asin_assign();
        for z in [x.clone().asin(), (&x).asin(), z_1] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        }
    };
    test("0.33333333-2.7182818i", "0.1146705542#27-1.731568918#27i");
    test("NaN", "NaN+NaN*i");
    test("NaN-0.0i", "NaN+NaN*i");
    test("NaN+NaN*i", "NaN+NaN*i");
    test("1.0+NaN*i", "NaN+NaN*i");
    test("NaN+1.0i", "NaN+NaN*i");
    test("1.0+Infinity*i", "Infinity*i");
    test("NaN-Infinity*i", "NaN-Infinity*i");
    test("Infinity", "2.0#1+Infinity*i");
    test("Infinity-0.0i", "2.0#1-Infinity*i");
    test("Infinity-2.0i", "2.0#1-Infinity*i");
    test("Infinity+Infinity*i", "1.0#1+Infinity*i");
    test("Infinity+NaN*i", "NaN+Infinity*i");
    test("-Infinity", "-2.0#1+Infinity*i");
    test("-Infinity-0.0i", "-2.0#1-Infinity*i");
    test("-Infinity+1.0i", "-2.0#1+Infinity*i");
    test("-Infinity-Infinity*i", "-1.0#1-Infinity*i");
    test("0.0", "0.0");
    test("-0.0", "-0.0");
    test("-0.0i", "-0.0i");
    test("-0.0-0.0i", "-0.0-0.0i");
    test("1.0", "2.0#1");
    test("1.0-0.0i", "2.0#1-0.0i");
    test("-1.0", "-2.0#1");
    test("-1.0-0.0i", "-2.0#1-0.0i");
    test("1.0i", "1.0#1i");
    test("-1.0i", "-1.0#1i");
    test("-1.0+1.0i", "-0.50#1+1.0#1i");
    test("-1.0-1.0i", "-0.50#1-1.0#1i");
    test("-2.0", "-2.0#1+1.0#1i");
    test("-2.0-0.0i", "-2.0#1-1.0#1i");
    test("-3.0-0.0i", "-1.5#2-2.0#2i");
    test("-2.0+1.0i", "-1.0#1+1.0#1i");
    test("2.0", "2.0#1+1.0#1i");
    test("0.5-0.5i", "0.50#1-0.50#1i");
    test("-0.5", "-0.50#1");
    test("3.0+4.0i", "0.75#2+2.0#2i");
    test("0.6+0.8i", "0.469#4+0.812#4i");
    test("-0.4+0.8i", "-0.312#4+0.750#4i");
    test("2.0-2.0i", "1.0#1-2.0#1i");
    test("-1.5-1.5i", "-0.75#2-1.5#2i");
    test("2.5i", "1.8#3i");
    test("-0.0-3.0i", "-0.0-2.0#2i");
    test("Infinity+1.0i", "2.0#1+Infinity*i");
    test("-Infinity-1.0i", "-2.0#1-Infinity*i");
    test("2.0+Infinity*i", "Infinity*i");
    test("-2.0-Infinity*i", "-0.0-Infinity*i");
    test("-Infinity+Infinity*i", "-1.0#1+Infinity*i");
    test("8.0i", "2.0#1i");
    test("-0.0+2.0i", "-0.0+1.0#1i");
    test("2.0-0.0i", "2.0#1-1.0#1i");
    test("0.5", "0.50#1");
    test("-0.5-0.0i", "-0.50#1-0.0i");
    test("0.5i", "0.50#1i");
    test("-0.0-0.5i", "-0.0-0.50#1i");
    test("1.25+0.75i", "0.88#3+1.0#3i");
    test("2.0+NaN*i", "NaN+NaN*i");
    test("NaN+0.0i", "NaN+NaN*i");
    test("-0.0+NaN*i", "-0.0+NaN*i");
    test("NaN+Infinity*i", "NaN+Infinity*i");
    test("-Infinity+NaN*i", "NaN+Infinity*i");
    test("-0.0-1.0i", "-0.0-1.0#1i");
}

#[allow(clippy::needless_pass_by_value)]
fn asin_helper(x: ComplexFloat) {
    let z = (&x).asin();
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    z_1.asin_assign();
    for z_alt in [x.clone().asin(), z_1] {
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
    }
    assert_eq!(
        ComparableComplexFloatRef(&x.asin_round_ref(Nearest, Nearest).0),
        ComparableComplexFloatRef(&z)
    );
}

#[test]
fn asin_properties() {
    complex_float_gen().test_properties(asin_helper);
}
