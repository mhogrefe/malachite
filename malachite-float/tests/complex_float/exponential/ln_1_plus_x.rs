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
use malachite_base::num::exponential::traits::{Ln1PlusX, Ln1PlusXAssign};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::generators::{
    complex_float_gen, complex_float_part_precs_and_rms_gen_var_11, complex_float_part_precs_gen,
    complex_float_rms_gen_var_10,
};
use malachite_float::{ComparableComplexFloatRef, ComplexBigExponentFloat, ComplexFloat};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};
use std::cmp::max;

#[test]
fn test_ln_1_plus_x_prec_round() {
    let test = |s,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_alt = x.clone();
        let (o_re_alt, o_im_alt) =
            z_alt.ln_1_plus_x_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.ln_1_plus_x_prec_round_ref(prec_re, prec_im, rm_re, rm_im),
            x.ln_1_plus_x_prec_round(prec_re, prec_im, rm_re, rm_im),
            (z_alt, o_re_alt, o_im_alt),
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
        "1.0#1-1.0#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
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
        1,
        100,
        Floor,
        Ceiling,
        "1.0#1-1.1147727849214500388595984663181#100i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Ceiling,
        Floor,
        "2.0#1-1.1147727849214500388595984663197#100i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Down,
        Up,
        "1.0#1-1.1147727849214500388595984663197#100i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Up,
        Down,
        "2.0#1-1.1147727849214500388595984663181#100i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Nearest,
        Nearest,
        "1.0#1-1.1147727849214500388595984663181#100i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Floor,
        Ceiling,
        "1.1077959709406761143663520524238#100-1.0#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Ceiling,
        Floor,
        "1.1077959709406761143663520524254#100-2.0#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Down,
        Up,
        "1.1077959709406761143663520524238#100-2.0#1i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Up,
        Down,
        "1.1077959709406761143663520524254#100-1.0#1i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Nearest,
        Nearest,
        "1.1077959709406761143663520524254#100-1.0#1i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Floor,
        Ceiling,
        "1.1077957#20-1.1147727849214499#53i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Ceiling,
        Floor,
        "1.1077976#20-1.1147727849214502#53i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Down,
        Up,
        "1.1077957#20-1.1147727849214502#53i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Up,
        Down,
        "1.1077976#20-1.1147727849214499#53i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Nearest,
        Nearest,
        "1.1077957#20-1.1147727849214499#53i",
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
        "Infinity+1.56#5i",
        Equal,
        Less,
    );
    test(
        "NaN-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test("Infinity", 10, 5, Nearest, Floor, "Infinity", Equal, Equal);
    test(
        "Infinity-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "Infinity-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "Infinity+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+0.781#5i",
        Equal,
        Less,
    );
    test(
        "Infinity+NaN*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+3.12#5i",
        Equal,
        Less,
    );
    test(
        "-Infinity-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity-3.25#5i",
        Equal,
        Less,
    );
    test(
        "-Infinity+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+3.12#5i",
        Equal,
        Less,
    );
    test(
        "-Infinity-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity-2.38#5i",
        Equal,
        Less,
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
    test("1.0", 10, 5, Nearest, Floor, "0.69336#10", Greater, Equal);
    test(
        "1.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.69336#10-0.0i",
        Greater,
        Equal,
    );
    test("-1.0", 10, 5, Nearest, Floor, "-Infinity", Equal, Equal);
    test(
        "-1.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.34668#10+0.781#5i",
        Greater,
        Less,
    );
    test(
        "-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.34668#10-0.812#5i",
        Greater,
        Less,
    );
    test("-1.0+1.0i", 10, 5, Nearest, Floor, "1.56#5i", Equal, Less);
    test("-1.0-1.0i", 10, 5, Nearest, Floor, "-1.62#5i", Equal, Less);
    test("-2.0", 10, 5, Nearest, Floor, "3.12#5i", Equal, Less);
    test("-2.0-0.0i", 10, 5, Nearest, Floor, "-3.25#5i", Equal, Less);
    test(
        "-3.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.69336#10-3.25#5i",
        Greater,
        Less,
    );
    test(
        "-2.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.34668#10+2.25#5i",
        Greater,
        Less,
    );
    test("2.0", 10, 5, Nearest, Floor, "1.0977#10", Less, Equal);
    test(
        "0.5-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "0.45801#10-0.328#5i",
        Less,
        Less,
    );
    test(
        "1.0e30-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "69.125#10-1.04e-30#5i",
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
        Greater,
        Less,
    );
    test("-0.5", 10, 5, Nearest, Floor, "-0.69336#10", Less, Equal);
    test(
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.7324#10+0.781#5i",
        Less,
        Less,
    );
    test(
        "0.6+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "0.59668#10+0.453#5i",
        Less,
        Less,
    );
    test(
        "-0.4+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "0.0063095#10+0.938#5i",
        Greater,
        Less,
    );
    test("0.0", 1, 1, Exact, Exact, "0.0", Equal, Equal);
    test("-1.0", 1, 1, Exact, Exact, "-Infinity", Equal, Equal);
    test("Infinity", 1, 1, Exact, Exact, "Infinity", Equal, Equal);
    test("NaN", 1, 1, Exact, Exact, "NaN+NaN*i", Equal, Equal);
}

#[test]
fn test_ln_1_plus_x_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexFloat::from_str(s).unwrap();
            let mut z_alt = x.clone();
            let (o_re_alt, o_im_alt) = z_alt.ln_1_plus_x_prec_assign(prec_re, prec_im);
            for (z, o_re, o_im) in [
                x.ln_1_plus_x_prec_ref(prec_re, prec_im),
                x.ln_1_plus_x_prec(prec_re, prec_im),
                (z_alt, o_re_alt, o_im_alt),
            ] {
                assert!(z.is_valid());
                assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("0.33333333-2.7182818i", 1, 1, "1.0#1-1.0#1i", Less, Greater);
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        "1.0#1-1.1147727849214500388595984663181#100i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        "1.1077959709406761143663520524254#100-1.0#1i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        "1.1077957#20-1.1147727849214499#53i",
        Less,
        Greater,
    );
    test("NaN", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN-0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", 10, 5, "Infinity+1.56#5i", Equal, Less);
    test("NaN-Infinity*i", 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("Infinity", 10, 5, "Infinity", Equal, Equal);
    test("Infinity-0.0i", 10, 5, "Infinity-0.0i", Equal, Equal);
    test("Infinity-2.0i", 10, 5, "Infinity-0.0i", Equal, Equal);
    test(
        "Infinity+Infinity*i",
        10,
        5,
        "Infinity+0.781#5i",
        Equal,
        Less,
    );
    test("Infinity+NaN*i", 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("-Infinity", 10, 5, "Infinity+3.12#5i", Equal, Less);
    test("-Infinity-0.0i", 10, 5, "Infinity-3.12#5i", Equal, Greater);
    test("-Infinity+1.0i", 10, 5, "Infinity+3.12#5i", Equal, Less);
    test(
        "-Infinity-Infinity*i",
        10,
        5,
        "Infinity-2.38#5i",
        Equal,
        Less,
    );
    test("0.0", 10, 5, "0.0", Equal, Equal);
    test("-0.0", 10, 5, "-0.0", Equal, Equal);
    test("-0.0i", 10, 5, "-0.0i", Equal, Equal);
    test("-0.0-0.0i", 10, 5, "-0.0-0.0i", Equal, Equal);
    test("1.0", 10, 5, "0.69336#10", Greater, Equal);
    test("1.0-0.0i", 10, 5, "0.69336#10-0.0i", Greater, Equal);
    test("-1.0", 10, 5, "-Infinity", Equal, Equal);
    test("-1.0-0.0i", 10, 5, "-Infinity-0.0i", Equal, Equal);
    test("1.0i", 10, 5, "0.34668#10+0.781#5i", Greater, Less);
    test("-1.0i", 10, 5, "0.34668#10-0.781#5i", Greater, Greater);
    test("-1.0+1.0i", 10, 5, "1.56#5i", Equal, Less);
    test("-1.0-1.0i", 10, 5, "-1.56#5i", Equal, Greater);
    test("-2.0", 10, 5, "3.12#5i", Equal, Less);
    test("-2.0-0.0i", 10, 5, "-3.12#5i", Equal, Greater);
    test("-3.0-0.0i", 10, 5, "0.69336#10-3.12#5i", Greater, Greater);
    test("-2.0+1.0i", 10, 5, "0.34668#10+2.38#5i", Greater, Greater);
    test("2.0", 10, 5, "1.0977#10", Less, Equal);
    test("0.5-0.5i", 10, 5, "0.45801#10-0.328#5i", Less, Less);
    test(
        "1.0e30-1.0i",
        10,
        5,
        "69.125#10-9.86e-31#5i",
        Greater,
        Greater,
    );
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        "9.9840e-31#10-9.86e-31#5i",
        Greater,
        Greater,
    );
    test("-0.5", 10, 5, "-0.69336#10", Less, Equal);
    test("3.0+4.0i", 10, 5, "1.7324#10+0.781#5i", Less, Less);
    test("0.6+0.8i", 10, 5, "0.59668#10+0.469#5i", Less, Greater);
    test("-0.4+0.8i", 10, 5, "0.0063095#10+0.938#5i", Greater, Less);
}

#[test]
fn test_ln_1_plus_x_round() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_alt = x.clone();
        let (o_re_alt, o_im_alt) = z_alt.ln_1_plus_x_round_assign(rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.ln_1_plus_x_round_ref(rm_re, rm_im),
            x.ln_1_plus_x_round(rm_re, rm_im),
            (z_alt, o_re_alt, o_im_alt),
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
        "1.107795969#27-1.114772782#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        Ceiling,
        Floor,
        "1.107795984#27-1.114772797#27i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        Down,
        Up,
        "1.107795969#27-1.114772797#27i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        Up,
        Down,
        "1.107795984#27-1.114772782#27i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        Nearest,
        Nearest,
        "1.107795969#27-1.114772782#27i",
        Less,
        Greater,
    );
    test("NaN", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN-0.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN+NaN*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "1.0+Infinity*i",
        Nearest,
        Floor,
        "Infinity+1.0#1i",
        Equal,
        Less,
    );
    test(
        "NaN-Infinity*i",
        Nearest,
        Floor,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test("Infinity", Nearest, Floor, "Infinity", Equal, Equal);
    test(
        "Infinity-0.0i",
        Nearest,
        Floor,
        "Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "Infinity-2.0i",
        Nearest,
        Floor,
        "Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "Infinity+Infinity*i",
        Nearest,
        Floor,
        "Infinity+0.50#1i",
        Equal,
        Less,
    );
    test(
        "Infinity+NaN*i",
        Nearest,
        Floor,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test("-Infinity", Nearest, Floor, "Infinity+2.0#1i", Equal, Less);
    test(
        "-Infinity-0.0i",
        Nearest,
        Floor,
        "Infinity-4.0#1i",
        Equal,
        Less,
    );
    test(
        "-Infinity+1.0i",
        Nearest,
        Floor,
        "Infinity+2.0#1i",
        Equal,
        Less,
    );
    test(
        "-Infinity-Infinity*i",
        Nearest,
        Floor,
        "Infinity-4.0#1i",
        Equal,
        Less,
    );
    test("0.0", Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0", Nearest, Floor, "-0.0", Equal, Equal);
    test("-0.0i", Nearest, Floor, "-0.0i", Equal, Equal);
    test("-0.0-0.0i", Nearest, Floor, "-0.0-0.0i", Equal, Equal);
    test("1.0", Nearest, Floor, "0.50#1", Less, Equal);
    test("1.0-0.0i", Nearest, Floor, "0.50#1-0.0i", Less, Equal);
    test("-1.0", Nearest, Floor, "-Infinity", Equal, Equal);
    test("-1.0-0.0i", Nearest, Floor, "-Infinity-0.0i", Equal, Equal);
    test("1.0i", Nearest, Floor, "0.25#1+0.50#1i", Less, Less);
    test("-1.0i", Nearest, Floor, "0.25#1-1.0#1i", Less, Less);
    test("-1.0+1.0i", Nearest, Floor, "1.0#1i", Equal, Less);
    test("-1.0-1.0i", Nearest, Floor, "-2.0#1i", Equal, Less);
    test("-2.0", Nearest, Floor, "2.0#1i", Equal, Less);
    test("-2.0-0.0i", Nearest, Floor, "-4.0#1i", Equal, Less);
    test("-3.0-0.0i", Nearest, Floor, "0.75#2-4.0#2i", Greater, Less);
    test("-2.0+1.0i", Nearest, Floor, "0.25#1+2.0#1i", Less, Less);
    test("2.0", Nearest, Floor, "1.0#1", Less, Equal);
    test("0.5-0.5i", Nearest, Floor, "0.50#1-0.50#1i", Greater, Less);
    test(
        "1.0e30-1.0i",
        Nearest,
        Floor,
        "69.00#7-1.011e-30#7i",
        Less,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        Nearest,
        Floor,
        "9.984e-31#7-9.984e-31#7i",
        Greater,
        Less,
    );
    test("-0.5", Nearest, Floor, "-0.50#1", Greater, Equal);
    test("3.0+4.0i", Nearest, Floor, "1.5#2+0.75#2i", Less, Less);
    test(
        "0.6+0.8i",
        Nearest,
        Floor,
        "0.625#4+0.438#4i",
        Greater,
        Less,
    );
    test(
        "-0.4+0.8i",
        Nearest,
        Floor,
        "0.00635#4+0.938#4i",
        Greater,
        Less,
    );
}

#[test]
#[should_panic]
fn ln_1_plus_x_prec_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_1_plus_x_prec_round(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn ln_1_plus_x_prec_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_1_plus_x_prec_round_ref(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn ln_1_plus_x_prec_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_1_plus_x_prec_round_assign(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn ln_1_plus_x_prec_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_1_plus_x_prec_round(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn ln_1_plus_x_prec_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_1_plus_x_prec_round_ref(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn ln_1_plus_x_prec_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_1_plus_x_prec_round_assign(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn ln_1_plus_x_prec_round_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_1_plus_x_prec_round(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn ln_1_plus_x_prec_round_ref_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_1_plus_x_prec_round_ref(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn ln_1_plus_x_prec_round_assign_fail_3() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_1_plus_x_prec_round_assign(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn ln_1_plus_x_prec_round_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_1_plus_x_prec_round(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn ln_1_plus_x_prec_round_ref_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_1_plus_x_prec_round_ref(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn ln_1_plus_x_prec_round_assign_fail_4() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_1_plus_x_prec_round_assign(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn ln_1_plus_x_prec_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_1_plus_x_prec(0, 10);
}

#[test]
#[should_panic]
fn ln_1_plus_x_prec_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_1_plus_x_prec_ref(0, 10);
}

#[test]
#[should_panic]
fn ln_1_plus_x_prec_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_1_plus_x_prec_assign(0, 10);
}

#[test]
#[should_panic]
fn ln_1_plus_x_prec_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_1_plus_x_prec(10, 0);
}

#[test]
#[should_panic]
fn ln_1_plus_x_prec_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_1_plus_x_prec_ref(10, 0);
}

#[test]
#[should_panic]
fn ln_1_plus_x_prec_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_1_plus_x_prec_assign(10, 0);
}

#[test]
#[should_panic]
fn ln_1_plus_x_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_1_plus_x_round(Exact, Floor);
}

#[test]
#[should_panic]
fn ln_1_plus_x_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_1_plus_x_round_ref(Exact, Floor);
}

#[test]
#[should_panic]
fn ln_1_plus_x_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_1_plus_x_round_assign(Exact, Floor);
}

#[test]
#[should_panic]
fn ln_1_plus_x_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_1_plus_x_round(Floor, Exact);
}

#[test]
#[should_panic]
fn ln_1_plus_x_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_1_plus_x_round_ref(Floor, Exact);
}

#[test]
#[should_panic]
fn ln_1_plus_x_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_1_plus_x_round_assign(Floor, Exact);
}

#[allow(clippy::needless_pass_by_value)]
fn ln_1_plus_x_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (ComplexFloat, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = x.ln_1_plus_x_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x
        .clone()
        .ln_1_plus_x_prec_round(prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.ln_1_plus_x_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the result for the conjugate is the conjugate of the result
    if !x.imaginary.is_nan() {
        let (z_alt, o_re_alt, o_im_alt) = (&x)
            .conjugate()
            .ln_1_plus_x_prec_round(prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    if x.real.is_finite() && x.imaginary.is_finite() {
        // - agrees with the function of a `GaussianRational`, except for the signs of zeros
        let q = GaussianRational::try_from(&x).unwrap();
        if x.imaginary != 0u32 || q.real() >= -1i32 {
            let (z_alt, o_re_alt, o_im_alt) =
                ComplexFloat::ln_1_plus_x_gaussian_rational_prec_round(
                    q, prec_re, prec_im, rm_re, rm_im,
                );
            assert_eq!(z_alt, z);
            assert_eq!(o_re_alt, o_re);
            assert_eq!(o_im_alt, o_im);
        }
        // - agrees with `ComplexBigExponentFloat`
        if x.imaginary != 0u32 {
            let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::from(&x)
                .ln_1_plus_x_prec_round(prec_re, prec_im, rm_re, rm_im);
            assert_eq!(
                ComparableComplexBigExponentFloatRef(&z_alt),
                ComparableComplexBigExponentFloatRef(&ComplexBigExponentFloat::from(&z))
            );
            assert_eq!(o_re_alt, o_re);
            assert_eq!(o_im_alt, o_im);
        }
    }
}

#[test]
fn ln_1_plus_x_prec_round_properties() {
    complex_float_part_precs_and_rms_gen_var_11().test_properties(ln_1_plus_x_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn ln_1_plus_x_prec_helper((x, prec_re, prec_im): (ComplexFloat, u64, u64)) {
    let (z, o_re, o_im) = x.ln_1_plus_x_prec_ref(prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().ln_1_plus_x_prec(prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.ln_1_plus_x_prec_assign(prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        x.ln_1_plus_x_prec_round_ref(prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the result for the conjugate is the conjugate of the result
    if !x.imaginary.is_nan() {
        let (z_alt, o_re_alt, o_im_alt) = (&x).conjugate().ln_1_plus_x_prec(prec_re, prec_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
}

#[test]
fn ln_1_plus_x_prec_properties() {
    complex_float_part_precs_gen().test_properties(ln_1_plus_x_prec_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn ln_1_plus_x_round_helper((x, rm_re, rm_im): (ComplexFloat, RoundingMode, RoundingMode)) {
    let (z, o_re, o_im) = x.ln_1_plus_x_round_ref(rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().ln_1_plus_x_round(rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.ln_1_plus_x_round_assign(rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let prec = max(x.real.significant_bits(), x.imaginary.significant_bits());
    let (z_alt, o_re_alt, o_im_alt) = x.ln_1_plus_x_prec_round_ref(prec, prec, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the result for the conjugate is the conjugate of the result
    if !x.imaginary.is_nan() {
        let (z_alt, o_re_alt, o_im_alt) = (&x).conjugate().ln_1_plus_x_round(rm_re, -rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
}

#[test]
fn ln_1_plus_x_round_properties() {
    complex_float_rms_gen_var_10().test_properties(ln_1_plus_x_round_helper);
}

// Inputs for which the result is extremely close to a number with few bits, and other values that
// need care.
#[test]
fn ln_1_plus_x_extreme() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.ln_1_plus_x_prec_round(5, 10, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_float",
            "({:#x}).ln_1_plus_x_prec_round(5, 10, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&ComplexFloat::from_string_base(16, s).unwrap()),
            ComparableComplexFloatRef(&z)
        );
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "1.0+1.0E-100000000i",
        Floor,
        Ceiling,
        "0.b0+8.00E-100000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        Ceiling,
        Floor,
        "0.b8+7.feE-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        Down,
        Up,
        "0.b0+8.00E-100000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        Up,
        Down,
        "0.b8+7.feE-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        Nearest,
        Nearest,
        "0.b0+8.00E-100000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0i",
        Floor,
        Ceiling,
        "0.58+0.c94i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0i",
        Ceiling,
        Floor,
        "0.5c+0.c90i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0i",
        Down,
        Up,
        "0.58+0.c94i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0i",
        Up,
        Down,
        "0.5c+0.c90i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0i",
        Nearest,
        Nearest,
        "0.58+0.c90i",
        Less,
        Less,
    );
    test(
        "-1.0-1.0E-100000000i",
        Floor,
        Ceiling,
        "-1.1E+7-1.920i",
        Less,
        Greater,
    );
    test(
        "-1.0-1.0E-100000000i",
        Ceiling,
        Floor,
        "-1.0E+7-1.928i",
        Greater,
        Less,
    );
    test(
        "-1.0-1.0E-100000000i",
        Down,
        Up,
        "-1.0E+7-1.928i",
        Greater,
        Less,
    );
    test(
        "-1.0-1.0E-100000000i",
        Up,
        Down,
        "-1.1E+7-1.920i",
        Less,
        Greater,
    );
    test(
        "-1.0-1.0E-100000000i",
        Nearest,
        Nearest,
        "-1.1E+7-1.920i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000-1.0i",
        Floor,
        Ceiling,
        "0.58-0.c90i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000-1.0i",
        Ceiling,
        Floor,
        "0.5c-0.c94i",
        Greater,
        Less,
    );
    test("1.0E-100000000-1.0i", Down, Up, "0.58-0.c94i", Less, Less);
    test(
        "1.0E-100000000-1.0i",
        Up,
        Down,
        "0.5c-0.c90i",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000-1.0i",
        Nearest,
        Nearest,
        "0.58-0.c90i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Floor,
        Ceiling,
        "f.8E-100000001+1.000E-100000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Ceiling,
        Floor,
        "1.0E-100000000+f.fcE-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Down,
        Up,
        "f.8E-100000001+1.000E-100000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Up,
        Down,
        "1.0E-100000000+f.fcE-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Nearest,
        Nearest,
        "1.0E-100000000+1.000E-100000000i",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000i",
        Floor,
        Ceiling,
        "7.cE-200000001+1.000E-100000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000i",
        Ceiling,
        Floor,
        "8.0E-200000001+f.fcE-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000i",
        Down,
        Up,
        "7.cE-200000001+1.000E-100000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000i",
        Up,
        Down,
        "8.0E-200000001+f.fcE-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000i",
        Nearest,
        Nearest,
        "8.0E-200000001+1.000E-100000000i",
        Greater,
        Greater,
    );
    test(
        "-8.0E-200000001+1.0E-100000000i",
        Floor,
        Ceiling,
        "1.008E-100000000i",
        Less,
        Greater,
    );
    test(
        "-8.0E-200000001+1.0E-100000000i",
        Ceiling,
        Floor,
        "1.0E-268435456+1.000E-100000000i",
        Greater,
        Less,
    );
    test(
        "-8.0E-200000001+1.0E-100000000i",
        Down,
        Up,
        "1.008E-100000000i",
        Less,
        Greater,
    );
    test(
        "-8.0E-200000001+1.0E-100000000i",
        Up,
        Down,
        "1.0E-268435456+1.000E-100000000i",
        Greater,
        Less,
    );
    test(
        "-8.0E-200000001+1.0E-100000000i",
        Nearest,
        Nearest,
        "1.000E-100000000i",
        Less,
        Less,
    );
    test(
        "1.0E+100000000+1.0i",
        Floor,
        Ceiling,
        "1.0E+7+1.000E-100000000i",
        Less,
        Greater,
    );
    test(
        "1.0E+100000000+1.0i",
        Ceiling,
        Floor,
        "1.1E+7+f.fcE-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0E+100000000+1.0i",
        Down,
        Up,
        "1.0E+7+1.000E-100000000i",
        Less,
        Greater,
    );
    test(
        "1.0E+100000000+1.0i",
        Up,
        Down,
        "1.1E+7+f.fcE-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0E+100000000+1.0i",
        Nearest,
        Nearest,
        "1.1E+7+1.000E-100000000i",
        Greater,
        Greater,
    );
    test(
        "-2.0+1.0E-100000000i",
        Floor,
        Ceiling,
        "7.cE-200000001+3.25i",
        Less,
        Greater,
    );
    test(
        "-2.0+1.0E-100000000i",
        Ceiling,
        Floor,
        "8.0E-200000001+3.24i",
        Greater,
        Less,
    );
    test(
        "-2.0+1.0E-100000000i",
        Down,
        Up,
        "7.cE-200000001+3.25i",
        Less,
        Greater,
    );
    test(
        "-2.0+1.0E-100000000i",
        Up,
        Down,
        "8.0E-200000001+3.24i",
        Greater,
        Less,
    );
    test(
        "-2.0+1.0E-100000000i",
        Nearest,
        Nearest,
        "8.0E-200000001+3.24i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0E-100000000i",
        Floor,
        Ceiling,
        "-1.1E+7+1.928i",
        Less,
        Greater,
    );
    test(
        "-1.0+1.0E-100000000i",
        Ceiling,
        Floor,
        "-1.0E+7+1.920i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0E-100000000i",
        Down,
        Up,
        "-1.0E+7+1.928i",
        Greater,
        Greater,
    );
    test(
        "-1.0+1.0E-100000000i",
        Up,
        Down,
        "-1.1E+7+1.920i",
        Less,
        Less,
    );
    test(
        "-1.0+1.0E-100000000i",
        Nearest,
        Nearest,
        "-1.1E+7+1.920i",
        Less,
        Less,
    );
    test("-1.0+1.0i", Floor, Ceiling, "1.928i", Equal, Greater);
    test("-1.0+1.0i", Ceiling, Floor, "1.920i", Equal, Less);
    test("-1.0+1.0i", Down, Up, "1.928i", Equal, Greater);
    test("-1.0+1.0i", Up, Down, "1.920i", Equal, Less);
    test("-1.0+1.0i", Nearest, Nearest, "1.920i", Equal, Less);
    test(
        "1.0E-268435456+1.0E-268435456i",
        Floor,
        Ceiling,
        "1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Ceiling,
        Floor,
        "1.0E-268435456",
        Greater,
        Less,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Down,
        Up,
        "1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Up,
        Down,
        "1.0E-268435456",
        Greater,
        Less,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Nearest,
        Nearest,
        "1.0E-268435456+1.000E-268435456i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0E-268435456i",
        Floor,
        Ceiling,
        "0.b0+1.000E-268435456i",
        Less,
        Greater,
    );
    test("1.0+1.0E-268435456i", Ceiling, Floor, "0.b8", Greater, Less);
    test(
        "1.0+1.0E-268435456i",
        Down,
        Up,
        "0.b0+1.000E-268435456i",
        Less,
        Greater,
    );
    test("1.0+1.0E-268435456i", Up, Down, "0.b8", Greater, Less);
    test("1.0+1.0E-268435456i", Nearest, Nearest, "0.b0", Less, Less);
    test(
        "1.0E-268435456i",
        Floor,
        Ceiling,
        "1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0E-268435456i",
        Ceiling,
        Floor,
        "1.0E-268435456",
        Greater,
        Less,
    );
    test(
        "1.0E-268435456i",
        Down,
        Up,
        "1.000E-268435456i",
        Less,
        Greater,
    );
    test("1.0E-268435456i", Up, Down, "1.0E-268435456", Greater, Less);
    test(
        "1.0E-268435456i",
        Nearest,
        Nearest,
        "1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "7.0E+268435455-7.0E+268435455i",
        Floor,
        Ceiling,
        "2.cE+7-0.c90i",
        Less,
        Greater,
    );
    test(
        "7.0E+268435455-7.0E+268435455i",
        Ceiling,
        Floor,
        "2.eE+7-0.c94i",
        Greater,
        Less,
    );
    test(
        "7.0E+268435455-7.0E+268435455i",
        Down,
        Up,
        "2.cE+7-0.c94i",
        Less,
        Less,
    );
    test(
        "7.0E+268435455-7.0E+268435455i",
        Up,
        Down,
        "2.eE+7-0.c90i",
        Greater,
        Greater,
    );
    test(
        "7.0E+268435455-7.0E+268435455i",
        Nearest,
        Nearest,
        "2.cE+7-0.c90i",
        Less,
        Greater,
    );
    test(
        "-7.0E+268435455+1.0E-268435456i",
        Floor,
        Ceiling,
        "2.cE+7+3.25i",
        Less,
        Greater,
    );
    test(
        "-7.0E+268435455+1.0E-268435456i",
        Ceiling,
        Floor,
        "2.eE+7+3.24i",
        Greater,
        Less,
    );
    test(
        "-7.0E+268435455+1.0E-268435456i",
        Down,
        Up,
        "2.cE+7+3.25i",
        Less,
        Greater,
    );
    test(
        "-7.0E+268435455+1.0E-268435456i",
        Up,
        Down,
        "2.eE+7+3.24i",
        Greater,
        Less,
    );
    test(
        "-7.0E+268435455+1.0E-268435456i",
        Nearest,
        Nearest,
        "2.cE+7+3.24i",
        Less,
        Less,
    );
    test(
        "1.0E+268435455+1.0E-268435456i",
        Floor,
        Ceiling,
        "2.cE+7+1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0E+268435455+1.0E-268435456i",
        Ceiling,
        Floor,
        "2.eE+7",
        Greater,
        Less,
    );
    test(
        "1.0E+268435455+1.0E-268435456i",
        Down,
        Up,
        "2.cE+7+1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0E+268435455+1.0E-268435456i",
        Up,
        Down,
        "2.eE+7",
        Greater,
        Less,
    );
    test(
        "1.0E+268435455+1.0E-268435456i",
        Nearest,
        Nearest,
        "2.cE+7",
        Less,
        Less,
    );
    test(
        "1.0000001-0.0000001i",
        Floor,
        Ceiling,
        "0.b0-7.feE-8i",
        Less,
        Greater,
    );
    test(
        "1.0000001-0.0000001i",
        Ceiling,
        Floor,
        "0.b8-8.00E-8i",
        Greater,
        Less,
    );
    test(
        "1.0000001-0.0000001i",
        Down,
        Up,
        "0.b0-8.00E-8i",
        Less,
        Less,
    );
    test(
        "1.0000001-0.0000001i",
        Up,
        Down,
        "0.b8-7.feE-8i",
        Greater,
        Greater,
    );
    test(
        "1.0000001-0.0000001i",
        Nearest,
        Nearest,
        "0.b0-8.00E-8i",
        Less,
        Less,
    );
    test(
        "-0.ffffffe-1.0000002i",
        Floor,
        Ceiling,
        "1.fE-7-1.920i",
        Less,
        Greater,
    );
    test(
        "-0.ffffffe-1.0000002i",
        Ceiling,
        Floor,
        "2.0E-7-1.928i",
        Greater,
        Less,
    );
    test(
        "-0.ffffffe-1.0000002i",
        Down,
        Up,
        "1.fE-7-1.928i",
        Less,
        Less,
    );
    test(
        "-0.ffffffe-1.0000002i",
        Up,
        Down,
        "2.0E-7-1.920i",
        Greater,
        Greater,
    );
    test(
        "-0.ffffffe-1.0000002i",
        Nearest,
        Nearest,
        "2.0E-7-1.920i",
        Greater,
        Greater,
    );
    test(
        "-1.fffffff-0.0000001i",
        Floor,
        Ceiling,
        "-1.0E-7-3.24i",
        Less,
        Greater,
    );
    test(
        "-1.fffffff-0.0000001i",
        Ceiling,
        Floor,
        "-f.8E-8-3.25i",
        Greater,
        Less,
    );
    test(
        "-1.fffffff-0.0000001i",
        Down,
        Up,
        "-f.8E-8-3.25i",
        Greater,
        Less,
    );
    test(
        "-1.fffffff-0.0000001i",
        Up,
        Down,
        "-1.0E-7-3.24i",
        Less,
        Greater,
    );
    test(
        "-1.fffffff-0.0000001i",
        Nearest,
        Nearest,
        "-1.0E-7-3.24i",
        Less,
        Greater,
    );
    // - the argument is so close to a number with few bits that it is not clear at first which is
    //   greater
    test(
        "1.00000000000000000000000000000000000000000000000000555555555555555555E-25i",
        Floor,
        Ceiling,
        "8.0E-51+1.000E-25i",
        Less,
        Greater,
    );
    test(
        "1.00000000000000000000000000000000000000000000000000555555555555555555E-25i",
        Ceiling,
        Floor,
        "8.8E-51+f.fcE-26i",
        Greater,
        Less,
    );
    test(
        "1.00000000000000000000000000000000000000000000000000555555555555555555E-25i",
        Down,
        Up,
        "8.0E-51+1.000E-25i",
        Less,
        Greater,
    );
    test(
        "1.00000000000000000000000000000000000000000000000000555555555555555555E-25i",
        Up,
        Down,
        "8.8E-51+f.fcE-26i",
        Greater,
        Less,
    );
    test(
        "1.00000000000000000000000000000000000000000000000000555555555555555555E-25i",
        Nearest,
        Nearest,
        "8.0E-51+1.000E-25i",
        Less,
        Greater,
    );
    // - the same, but the argument itself is then computed
    test(
        "1.00000000000000000000555555555555555554E-10i",
        Floor,
        Ceiling,
        "8.0E-21+1.000E-10i",
        Less,
        Greater,
    );
    test(
        "1.00000000000000000000555555555555555554E-10i",
        Ceiling,
        Floor,
        "8.8E-21+f.fcE-11i",
        Greater,
        Less,
    );
    test(
        "1.00000000000000000000555555555555555554E-10i",
        Down,
        Up,
        "8.0E-21+1.000E-10i",
        Less,
        Greater,
    );
    test(
        "1.00000000000000000000555555555555555554E-10i",
        Up,
        Down,
        "8.8E-21+f.fcE-11i",
        Greater,
        Less,
    );
    test(
        "1.00000000000000000000555555555555555554E-10i",
        Nearest,
        Nearest,
        "8.0E-21+1.000E-10i",
        Less,
        Greater,
    );
}

#[test]
fn test_ln_1_plus_x() {
    let test = |s, out: &str| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_alt = x.clone();
        z_alt.ln_1_plus_x_assign();
        for z in [(&x).ln_1_plus_x(), x.ln_1_plus_x(), z_alt] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        }
    };
    test("0.33333333-2.7182818i", "1.107795969#27-1.114772782#27i");
    test("NaN", "NaN+NaN*i");
    test("NaN-0.0i", "NaN+NaN*i");
    test("NaN+NaN*i", "NaN+NaN*i");
    test("1.0+NaN*i", "NaN+NaN*i");
    test("NaN+1.0i", "NaN+NaN*i");
    test("1.0+Infinity*i", "Infinity+2.0#1i");
    test("NaN-Infinity*i", "Infinity+NaN*i");
    test("Infinity", "Infinity");
    test("Infinity-0.0i", "Infinity-0.0i");
    test("Infinity-2.0i", "Infinity-0.0i");
    test("Infinity+Infinity*i", "Infinity+1.0#1i");
    test("Infinity+NaN*i", "Infinity+NaN*i");
    test("-Infinity", "Infinity+4.0#1i");
    test("-Infinity-0.0i", "Infinity-4.0#1i");
    test("-Infinity+1.0i", "Infinity+4.0#1i");
    test("-Infinity-Infinity*i", "Infinity-2.0#1i");
    test("0.0", "0.0");
    test("-0.0", "-0.0");
    test("-0.0i", "-0.0i");
    test("-0.0-0.0i", "-0.0-0.0i");
    test("1.0", "0.50#1");
    test("1.0-0.0i", "0.50#1-0.0i");
    test("-1.0", "-Infinity");
    test("-1.0-0.0i", "-Infinity-0.0i");
    test("1.0i", "0.25#1+1.0#1i");
    test("-1.0i", "0.25#1-1.0#1i");
    test("-1.0+1.0i", "2.0#1i");
    test("-1.0-1.0i", "-2.0#1i");
    test("-2.0", "4.0#1i");
    test("-2.0-0.0i", "-4.0#1i");
    test("-3.0-0.0i", "0.75#2-3.0#2i");
    test("-2.0+1.0i", "0.25#1+2.0#1i");
    test("2.0", "1.0#1");
    test("0.5-0.5i", "0.50#1-0.25#1i");
    test("1.0e30-1.0i", "69.00#7-9.984e-31#7i");
    test("1.0e-30-1.0e-30i", "9.984e-31#7-9.984e-31#7i");
    test("-0.5", "-0.50#1");
    test("3.0+4.0i", "1.5#2+0.75#2i");
    test("0.6+0.8i", "0.625#4+0.469#4i");
    test("-0.4+0.8i", "0.00635#4+0.938#4i");
}

#[test]
fn ln_1_plus_x_properties() {
    complex_float_gen().test_properties(|x| {
        let z = (&x).ln_1_plus_x();
        assert!(z.is_valid());
        assert_eq!(
            ComparableComplexFloatRef(&x.clone().ln_1_plus_x()),
            ComparableComplexFloatRef(&z)
        );
        let mut z_alt = x.clone();
        z_alt.ln_1_plus_x_assign();
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(
            ComparableComplexFloatRef(&x.ln_1_plus_x_round_ref(Nearest, Nearest).0),
            ComparableComplexFloatRef(&z)
        );
    });
}
