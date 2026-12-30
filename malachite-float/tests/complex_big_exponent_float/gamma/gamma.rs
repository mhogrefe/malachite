// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::Conjugate;
use malachite_base::num::conversion::traits::{FromStringBase, ToStringBase};
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::ComplexBigExponentFloat;
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::generators::{
    complex_big_exponent_float_gamma_part_precs_and_rms_gen,
    complex_big_exponent_float_part_precs_gen_var_2,
};
use std::cmp::Ordering::{self, *};

#[test]
fn test_gamma_prec_round() {
    let test = |s,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        let mut z_1 = x.clone();
        let (o_re_1, o_im_1) = z_1.gamma_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.clone().gamma_prec_round(prec_re, prec_im, rm_re, rm_im),
            x.gamma_prec_round_ref(prec_re, prec_im, rm_re, rm_im),
            (z_1, o_re_1, o_im_1),
        ] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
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
        "0.016+0.0078i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Ceiling,
        Floor,
        "0.031+0.0039i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Down,
        Up,
        "0.016+0.0078i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Up,
        Down,
        "0.031+0.0039i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Nearest,
        Nearest,
        "0.031+0.0078i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Floor,
        Ceiling,
        "0.016+0.00739039933591797985170924204245i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Ceiling,
        Floor,
        "0.031+0.0073903993359179798517092420424424i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Down,
        Up,
        "0.016+0.00739039933591797985170924204245i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Up,
        Down,
        "0.031+0.0073903993359179798517092420424424i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Nearest,
        Nearest,
        "0.031+0.00739039933591797985170924204245i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Floor,
        Ceiling,
        "0.02876179171071288075143069771157+0.0078i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Ceiling,
        Floor,
        "0.028761791710712880751430697711591+0.0039i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Down,
        Up,
        "0.02876179171071288075143069771157+0.0078i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Up,
        Down,
        "0.028761791710712880751430697711591+0.0039i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Nearest,
        Nearest,
        "0.02876179171071288075143069771157+0.0078i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Floor,
        Ceiling,
        "0.028761774+0.0073903993359179807i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Ceiling,
        Floor,
        "0.02876180+0.007390399335917980i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Down,
        Up,
        "0.028761774+0.0073903993359179807i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Up,
        Down,
        "0.02876180+0.007390399335917980i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Nearest,
        Nearest,
        "0.02876180+0.007390399335917980i",
        Greater,
        Less,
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
    test("1.0+Infinity*i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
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
    test("Infinity", 10, 5, Nearest, Floor, "Infinity", Equal, Equal);
    test(
        "Infinity-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity",
        Equal,
        Equal,
    );
    test(
        "Infinity-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity+NaN*i",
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
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("-Infinity+1.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "-Infinity-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test("0.0", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-0.0", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-0.0i", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "-0.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("1.0", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("1.0-0.0i", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-1.0", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "-1.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("1.0i", 10, 5, Nearest, Floor, "-0.15503-0.50i", Less, Less);
    test(
        "-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.15503+0.484i",
        Less,
        Less,
    );
    test(
        "-1.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.17163+0.31i",
        Less,
        Less,
    );
    test(
        "-1.0-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.17163-0.328i",
        Less,
        Less,
    );
    test("-2.0", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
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
        "-3.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-2.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.1338-0.0977i",
        Less,
        Less,
    );
    test("2.0", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test(
        "0.5-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "0.8184+0.75i",
        Greater,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        Nearest,
        Floor,
        "5.0075e29+4.95e29i",
        Less,
        Less,
    );
    test("-0.5", 10, 5, Nearest, Floor, "-3.5430", Greater, Equal);
    test(
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.0052261-0.180i",
        Greater,
        Less,
    );
    test(
        "0.6+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "0.4971-0.469i",
        Less,
        Less,
    );
    test(
        "-0.4+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "-0.7090-0.242i",
        Greater,
        Less,
    );
    test(
        "2.0-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.1123-0.328i",
        Greater,
        Less,
    );
    test(
        "-1.5-1.5i",
        10,
        5,
        Nearest,
        Floor,
        "0.027557-0.0664i",
        Greater,
        Less,
    );
    test(
        "2.5i",
        10,
        5,
        Nearest,
        Floor,
        "0.016144-0.027i",
        Greater,
        Less,
    );
    test(
        "-0.0-3.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.01129+0.00635i",
        Less,
        Less,
    );
    test(
        "Infinity+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("-Infinity-1.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("2.0+Infinity*i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "-2.0-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-Infinity+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "2.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.0099030-0.078i",
        Greater,
        Less,
    );
    test(
        "-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.0099030+0.0742i",
        Greater,
        Less,
    );
    test(
        "0.5+3.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.021454+0.0068i",
        Greater,
        Less,
    );
    test(
        "-0.5-3.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.00107+0.00732i",
        Greater,
        Less,
    );
    test("1.0+0.0i", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("1.4375-0.0i", 10, 5, Nearest, Floor, "0.88574", Less, Equal);
    test(
        "1.46875-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.88574",
        Greater,
        Equal,
    );
    test(
        "1.453125+0.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.88574",
        Greater,
        Equal,
    );
    test("2.0-0.0i", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test(
        "3.0+1.0e-10i",
        10,
        5,
        Nearest,
        Floor,
        "2.0+1.82e-10i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0e-10i",
        10,
        5,
        Nearest,
        Floor,
        "-0.4229+9.66e9i",
        Less,
        Less,
    );
    test(
        "-7.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-0.5+0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-3.5430",
        Greater,
        Equal,
    );
    test(
        "-0.5-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-3.5430",
        Greater,
        Equal,
    );
    test("-1.5+0.0i", 10, 5, Nearest, Floor, "2.3633", Greater, Equal);
    test("-1.625+0.0i", 10, 5, Nearest, Floor, "2.3320", Less, Equal);
    test(
        "-2.25-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.742",
        Greater,
        Equal,
    );
    test(
        "-2.75+0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.004",
        Greater,
        Equal,
    );
    test(
        "-10.0+5.0i",
        10,
        5,
        Nearest,
        Floor,
        "-4.849e-13-6.8e-13i",
        Greater,
        Less,
    );
    test(
        "30.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "3.7386e30+5.39e30i",
        Greater,
        Less,
    );
    test(
        "-30.25+0.125i",
        10,
        5,
        Nearest,
        Floor,
        "-4.3755e-33-4.43e-33i",
        Less,
        Less,
    );
    test(
        "4.0+30.0i",
        10,
        5,
        Nearest,
        Floor,
        "-4.5363e-16+1.17e-15i",
        Less,
        Less,
    );
    test(
        "200.0-100.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.117e362+7.32e361i",
        Greater,
        Less,
    );
    test("-Infinity+4.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("4.0-Infinity*i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "Infinity-Infinity*i",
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
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("NaN+0.0i", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("5.0", 20, 20, Exact, Exact, "24.0", Equal, Equal);
    test("NaN", 20, 20, Exact, Exact, "NaN+NaN*i", Equal, Equal);
    test("-1.0", 20, 20, Exact, Exact, "NaN+NaN*i", Equal, Equal);
    test("2.0+Infinity*i", 20, 20, Exact, Exact, "0.0", Equal, Equal);
}

#[test]
fn test_gamma_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexBigExponentFloat::from_str(s).unwrap();
            let mut z_1 = x.clone();
            let (o_re_1, o_im_1) = z_1.gamma_prec_assign(prec_re, prec_im);
            for (z, o_re, o_im) in [
                x.clone().gamma_prec(prec_re, prec_im),
                x.gamma_prec_ref(prec_re, prec_im),
                (z_1, o_re_1, o_im_1),
            ] {
                assert!(z.is_valid());
                assert_eq!(z.to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        "0.031+0.0078i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        "0.031+0.00739039933591797985170924204245i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        "0.02876179171071288075143069771157+0.0078i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        "0.02876180+0.007390399335917980i",
        Greater,
        Less,
    );
    test("NaN", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN-0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", 10, 5, "0.0", Equal, Equal);
    test("NaN-Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity", 10, 5, "Infinity", Equal, Equal);
    test("Infinity-0.0i", 10, 5, "Infinity", Equal, Equal);
    test("Infinity-2.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity+Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity-0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity+1.0i", 10, 5, "0.0", Equal, Equal);
    test("-Infinity-Infinity*i", 10, 5, "0.0", Equal, Equal);
    test("0.0", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-0.0", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-0.0-0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0", 10, 5, "1.0", Equal, Equal);
    test("1.0-0.0i", 10, 5, "1.0", Equal, Equal);
    test("-1.0", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-1.0-0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0i", 10, 5, "-0.15503-0.50i", Less, Less);
    test("-1.0i", 10, 5, "-0.15503+0.50i", Less, Greater);
    test("-1.0+1.0i", 10, 5, "-0.17163+0.328i", Less, Greater);
    test("-1.0-1.0i", 10, 5, "-0.17163-0.328i", Less, Less);
    test("-2.0", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-2.0-0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-3.0-0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-2.0+1.0i", 10, 5, "0.1338-0.0977i", Less, Less);
    test("2.0", 10, 5, "1.0", Equal, Equal);
    test("0.5-0.5i", 10, 5, "0.8184+0.75i", Greater, Less);
    test("1.0e-30-1.0e-30i", 10, 5, "5.0075e29+4.95e29i", Less, Less);
    test("-0.5", 10, 5, "-3.5430", Greater, Equal);
    test("3.0+4.0i", 10, 5, "0.0052261-0.172i", Greater, Greater);
    test("0.6+0.8i", 10, 5, "0.4971-0.453i", Less, Greater);
    test("-0.4+0.8i", 10, 5, "-0.7090-0.234i", Greater, Greater);
    test("2.0-2.0i", 10, 5, "0.1123-0.328i", Greater, Less);
    test("-1.5-1.5i", 10, 5, "0.027557-0.0664i", Greater, Less);
    test("2.5i", 10, 5, "0.016144-0.0264i", Greater, Greater);
    test("-0.0-3.0i", 10, 5, "0.01129+0.00635i", Less, Less);
    test("Infinity+1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity-1.0i", 10, 5, "0.0", Equal, Equal);
    test("2.0+Infinity*i", 10, 5, "0.0", Equal, Equal);
    test("-2.0-Infinity*i", 10, 5, "0.0", Equal, Equal);
    test("-Infinity+Infinity*i", 10, 5, "0.0", Equal, Equal);
    test("2.0i", 10, 5, "0.0099030-0.0742i", Greater, Greater);
    test("-2.0i", 10, 5, "0.0099030+0.0742i", Greater, Less);
    test("0.5+3.0i", 10, 5, "0.021454+0.0068i", Greater, Less);
    test("-0.5-3.0i", 10, 5, "0.00107+0.00732i", Greater, Less);
    test("1.0+0.0i", 10, 5, "1.0", Equal, Equal);
    test("1.4375-0.0i", 10, 5, "0.88574", Less, Equal);
    test("1.46875-0.0i", 10, 5, "0.88574", Greater, Equal);
    test("1.453125+0.0i", 10, 5, "0.88574", Greater, Equal);
    test("2.0-0.0i", 10, 5, "1.0", Equal, Equal);
    test("3.0+1.0e-10i", 10, 5, "2.0+1.82e-10i", Greater, Less);
    test("-1.0+1.0e-10i", 10, 5, "-0.4229+1.02e10i", Less, Greater);
    test("-7.0-0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-0.5+0.0i", 10, 5, "-3.5430", Greater, Equal);
    test("-0.5-0.0i", 10, 5, "-3.5430", Greater, Equal);
    test("-1.5+0.0i", 10, 5, "2.3633", Greater, Equal);
    test("-1.625+0.0i", 10, 5, "2.3320", Less, Equal);
    test("-2.25-0.0i", 10, 5, "-1.742", Greater, Equal);
    test("-2.75+0.0i", 10, 5, "-1.004", Greater, Equal);
    test(
        "-10.0+5.0i",
        10,
        5,
        "-4.849e-13-6.54e-13i",
        Greater,
        Greater,
    );
    test("30.0+4.0i", 10, 5, "3.7386e30+5.70e30i", Greater, Greater);
    test("-30.25+0.125i", 10, 5, "-4.3755e-33-4.43e-33i", Less, Less);
    test("4.0+30.0i", 10, 5, "-4.5363e-16+1.22e-15i", Less, Greater);
    test("200.0-100.0i", 10, 5, "1.117e362+7.32e361i", Greater, Less);
    test("-Infinity+4.0i", 10, 5, "0.0", Equal, Equal);
    test("4.0-Infinity*i", 10, 5, "0.0", Equal, Equal);
    test("Infinity-Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("2.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
}

#[test]
#[should_panic]
fn gamma_prec_round_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gamma_prec_round(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn gamma_prec_round_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gamma_prec_round_ref(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn gamma_prec_round_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gamma_prec_round_assign(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn gamma_prec_round_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gamma_prec_round(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn gamma_prec_round_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gamma_prec_round_ref(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn gamma_prec_round_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gamma_prec_round_assign(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn gamma_prec_round_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gamma_prec_round(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn gamma_prec_round_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gamma_prec_round_ref(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn gamma_prec_round_assign_fail_3() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gamma_prec_round_assign(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn gamma_prec_round_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gamma_prec_round(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn gamma_prec_round_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gamma_prec_round_ref(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn gamma_prec_round_assign_fail_4() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gamma_prec_round_assign(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn gamma_prec_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gamma_prec(0, 10);
}

#[test]
#[should_panic]
fn gamma_prec_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gamma_prec_ref(0, 10);
}

#[test]
#[should_panic]
fn gamma_prec_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gamma_prec_assign(0, 10);
}

#[test]
#[should_panic]
fn gamma_prec_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gamma_prec(10, 0);
}

#[test]
#[should_panic]
fn gamma_prec_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gamma_prec_ref(10, 0);
}

#[test]
#[should_panic]
fn gamma_prec_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gamma_prec_assign(10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn gamma_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) = x.gamma_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.gamma_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
    for (z_alt, o_re_alt, o_im_alt) in
        [x.clone().gamma_prec_round(prec_re, prec_im, rm_re, rm_im), (z_1, o_re_1, o_im_1)]
    {
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    if !z.real.is_nan() {
        // - f(conj(x)) = conj(f(x))
        let (z_alt, o_re_alt, o_im_alt) = (&x)
            .conjugate()
            .gamma_prec_round(prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    if x.imaginary == 0u32 {
        // - agrees with the real function on the real axis
        let (y, o) = x.real.gamma_prec_round_ref(prec_re, rm_re);
        assert_eq!(z.real.is_nan(), y.is_nan());
        assert_eq!(o_re, o);
        if !y.is_nan() {
            assert_eq!(z.real, y);
            assert_eq!(z.imaginary, 0u32);
        }
        assert_eq!(o_im, Equal);
    }
}

#[test]
fn gamma_prec_round_properties() {
    complex_big_exponent_float_gamma_part_precs_and_rms_gen()
        .test_properties(gamma_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn gamma_prec_helper((x, prec_re, prec_im): (ComplexBigExponentFloat, u64, u64)) {
    let (z, o_re, o_im) = x.gamma_prec_ref(prec_re, prec_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.gamma_prec_assign(prec_re, prec_im);
    for (z_alt, o_re_alt, o_im_alt) in
        [x.clone().gamma_prec(prec_re, prec_im), (z_1, o_re_1, o_im_1)]
    {
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    let (z_alt, o_re_alt, o_im_alt) = x.gamma_prec_round_ref(prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn gamma_prec_properties() {
    complex_big_exponent_float_part_precs_gen_var_2().test_properties(gamma_prec_helper);
}

// Inputs whose parts are huge or tiny, or have very different sizes, so that a part of the result
// may be extremely close to a number with few bits.
#[test]
fn gamma_extreme() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.gamma_prec_round(5, 10, rm_re, rm_im);
        // Azurite takes too long for some of the inputs that are very large.
        if !s.contains("E+") {
            oracle_row!(
                "azurite",
                "az_complex_big_exponent_float",
                "({:#x}).gamma_prec_round(5, 10, {rm_re}, {rm_im}) = ({z:#x}, {o_re:?}, {o_im:?})",
                ComplexBigExponentFloat::from_string_base(16, s).unwrap()
            );
        }
        assert!(z.is_valid());
        assert_eq!(z.to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "1.0E-10000000000000000000000",
        Floor,
        Ceiling,
        "f.8E+9999999999999999999999",
        Less,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000",
        Ceiling,
        Floor,
        "1.0E+10000000000000000000000",
        Greater,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000",
        Down,
        Up,
        "f.8E+9999999999999999999999",
        Less,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000",
        Up,
        Down,
        "1.0E+10000000000000000000000",
        Greater,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000",
        Nearest,
        Nearest,
        "1.0E+10000000000000000000000",
        Greater,
        Equal,
    );
    test(
        "-1.0E-10000000000000000000000",
        Floor,
        Ceiling,
        "-1.1E+10000000000000000000000",
        Less,
        Equal,
    );
    test(
        "-1.0E-10000000000000000000000",
        Ceiling,
        Floor,
        "-1.0E+10000000000000000000000",
        Greater,
        Equal,
    );
    test(
        "-1.0E-10000000000000000000000",
        Down,
        Up,
        "-1.0E+10000000000000000000000",
        Greater,
        Equal,
    );
    test(
        "-1.0E-10000000000000000000000",
        Up,
        Down,
        "-1.1E+10000000000000000000000",
        Less,
        Equal,
    );
    test(
        "-1.0E-10000000000000000000000",
        Nearest,
        Nearest,
        "-1.0E+10000000000000000000000",
        Greater,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "-0.98-f.fcE+9999999999999999999999i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "-0.9-1.0E+10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000i",
        Down,
        Up,
        "-0.9-1.0E+10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000i",
        Up,
        Down,
        "-0.98-f.fcE+9999999999999999999999i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "-0.9-1.0E+10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "7.cE+9999999999999999999999-7.feE+9999999999999999999999i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "8.0E+9999999999999999999999-8.0E+9999999999999999999999i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "7.cE+9999999999999999999999-8.0E+9999999999999999999999i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "8.0E+9999999999999999999999-7.feE+9999999999999999999999i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "8.0E+9999999999999999999999-8.0E+9999999999999999999999i",
        Greater,
        Less,
    );
    test(
        "-3.0E-10000000000000000000000+1.0E-10000000000000000000001i",
        Floor,
        Ceiling,
        "-5.8E+9999999999999999999999-1.c68E+9999999999999999999998i",
        Less,
        Greater,
    );
    test(
        "-3.0E-10000000000000000000000+1.0E-10000000000000000000001i",
        Ceiling,
        Floor,
        "-5.4E+9999999999999999999999-1.c7E+9999999999999999999998i",
        Greater,
        Less,
    );
    test(
        "-3.0E-10000000000000000000000+1.0E-10000000000000000000001i",
        Down,
        Up,
        "-5.4E+9999999999999999999999-1.c7E+9999999999999999999998i",
        Greater,
        Less,
    );
    test(
        "-3.0E-10000000000000000000000+1.0E-10000000000000000000001i",
        Up,
        Down,
        "-5.8E+9999999999999999999999-1.c68E+9999999999999999999998i",
        Less,
        Greater,
    );
    test(
        "-3.0E-10000000000000000000000+1.0E-10000000000000000000001i",
        Nearest,
        Nearest,
        "-5.4E+9999999999999999999999-1.c7E+9999999999999999999998i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000001-7.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "5.0E+9999999999999999999997+2.4aE+9999999999999999999999i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000001-7.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "5.4E+9999999999999999999997+2.49E+9999999999999999999999i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000001-7.0E-10000000000000000000000i",
        Down,
        Up,
        "5.0E+9999999999999999999997+2.4aE+9999999999999999999999i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000001-7.0E-10000000000000000000000i",
        Up,
        Down,
        "5.4E+9999999999999999999997+2.49E+9999999999999999999999i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000001-7.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "5.4E+9999999999999999999997+2.49E+9999999999999999999999i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.f8-9.3cE-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.0-9.4E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "0.f8-9.4E-10000000000000000000001i",
        Less,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.0-9.3cE-10000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0-9.3cE-10000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "2.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.f8+6.c4E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "2.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.0+6.c2E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "2.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "0.f8+6.c4E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "2.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.0+6.c2E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "2.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0+6.c4E-10000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "7.0-1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "2.cE+2-5.44E-9999999999999999999998i",
        Less,
        Greater,
    );
    test(
        "7.0-1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "2.eE+2-5.46E-9999999999999999999998i",
        Greater,
        Less,
    );
    test(
        "7.0-1.0E-10000000000000000000000i",
        Down,
        Up,
        "2.cE+2-5.46E-9999999999999999999998i",
        Less,
        Less,
    );
    test(
        "7.0-1.0E-10000000000000000000000i",
        Up,
        Down,
        "2.eE+2-5.44E-9999999999999999999998i",
        Greater,
        Greater,
    );
    test(
        "7.0-1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "2.cE+2-5.44E-9999999999999999999998i",
        Less,
        Greater,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "-0.7+1.0E+10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "-0.6c+f.fcE+9999999999999999999999i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "-0.6c+1.0E+10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "-0.7+f.fcE+9999999999999999999999i",
        Less,
        Less,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "-0.6c+1.0E+10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "-1.0+3.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "-0.7+5.56E+9999999999999999999999i",
        Less,
        Greater,
    );
    test(
        "-1.0+3.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "-0.6c+5.54E+9999999999999999999999i",
        Greater,
        Less,
    );
    test(
        "-1.0+3.0E-10000000000000000000000i",
        Down,
        Up,
        "-0.6c+5.56E+9999999999999999999999i",
        Greater,
        Greater,
    );
    test(
        "-1.0+3.0E-10000000000000000000000i",
        Up,
        Down,
        "-0.7+5.54E+9999999999999999999999i",
        Less,
        Less,
    );
    test(
        "-1.0+3.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "-0.6c+5.56E+9999999999999999999999i",
        Greater,
        Greater,
    );
    test(
        "-2.0-1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.74+8.0E+9999999999999999999999i",
        Less,
        Greater,
    );
    test(
        "-2.0-1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "0.78+7.feE+9999999999999999999999i",
        Greater,
        Less,
    );
    test(
        "-2.0-1.0E-10000000000000000000000i",
        Down,
        Up,
        "0.74+8.0E+9999999999999999999999i",
        Less,
        Greater,
    );
    test(
        "-2.0-1.0E-10000000000000000000000i",
        Up,
        Down,
        "0.78+7.feE+9999999999999999999999i",
        Greater,
        Less,
    );
    test(
        "-2.0-1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "0.78+8.0E+9999999999999999999999i",
        Greater,
        Greater,
    );
    test(
        "-3.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "-0.36+2.abE+9999999999999999999999i",
        Less,
        Greater,
    );
    test(
        "-3.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "-0.34+2.aaE+9999999999999999999999i",
        Greater,
        Less,
    );
    test(
        "-3.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "-0.34+2.abE+9999999999999999999999i",
        Greater,
        Greater,
    );
    test(
        "-3.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "-0.36+2.aaE+9999999999999999999999i",
        Less,
        Less,
    );
    test(
        "-3.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "-0.36+2.abE+9999999999999999999999i",
        Less,
        Greater,
    );
    test(
        "0.8+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.c-3.7aE-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "0.8+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.d-3.7bE-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "0.8+1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.c-3.7bE-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "0.8+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.d-3.7aE-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "0.8+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.c-3.7bE-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "-0.8+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "-3.a-2.11E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "-0.8+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "-3.8-2.12E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "-0.8+1.0E-10000000000000000000000i",
        Down,
        Up,
        "-3.8-2.12E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "-0.8+1.0E-10000000000000000000000i",
        Up,
        Down,
        "-3.a-2.11E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "-0.8+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "-3.8-2.12E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "-7.8-1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.000e8-1.e8E-10000000000000000000003i",
        Less,
        Greater,
    );
    test(
        "-7.8-1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "0.000f-1.e88E-10000000000000000000003i",
        Greater,
        Less,
    );
    test(
        "-7.8-1.0E-10000000000000000000000i",
        Down,
        Up,
        "0.000e8-1.e88E-10000000000000000000003i",
        Less,
        Less,
    );
    test(
        "-7.8-1.0E-10000000000000000000000i",
        Up,
        Down,
        "0.000f-1.e8E-10000000000000000000003i",
        Greater,
        Greater,
    );
    test(
        "-7.8-1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "0.000e8-1.e8E-10000000000000000000003i",
        Less,
        Greater,
    );
    test(
        "1.762d86356be3f-1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.e+5.e6E-10000000000000000000014i",
        Less,
        Greater,
    );
    test(
        "1.762d86356be3f-1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "0.e8+5.e4E-10000000000000000000014i",
        Greater,
        Less,
    );
    test(
        "1.762d86356be3f-1.0E-10000000000000000000000i",
        Down,
        Up,
        "0.e+5.e6E-10000000000000000000014i",
        Less,
        Greater,
    );
    test(
        "1.762d86356be3f-1.0E-10000000000000000000000i",
        Up,
        Down,
        "0.e8+5.e4E-10000000000000000000014i",
        Greater,
        Less,
    );
    test(
        "1.762d86356be3f-1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "0.e+5.e6E-10000000000000000000014i",
        Less,
        Greater,
    );
    test(
        "1.762d86356be4-1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.e-7.dE-10000000000000000000014i",
        Less,
        Greater,
    );
    test(
        "1.762d86356be4-1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "0.e8-7.d2E-10000000000000000000014i",
        Greater,
        Less,
    );
    test(
        "1.762d86356be4-1.0E-10000000000000000000000i",
        Down,
        Up,
        "0.e-7.d2E-10000000000000000000014i",
        Less,
        Less,
    );
    test(
        "1.762d86356be4-1.0E-10000000000000000000000i",
        Up,
        Down,
        "0.e8-7.dE-10000000000000000000014i",
        Greater,
        Greater,
    );
    test(
        "1.762d86356be4-1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "0.e-7.dE-10000000000000000000014i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Floor,
        Ceiling,
        "-0.28-0.7f6i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Ceiling,
        Floor,
        "-0.26-0.7f8i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Down,
        Up,
        "-0.26-0.7f8i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Up,
        Down,
        "-0.28-0.7f6i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Nearest,
        Nearest,
        "-0.28-0.7f8i",
        Less,
        Less,
    );
    test(
        "0.000004+0.000004i",
        Floor,
        Ceiling,
        "1.fE+5-1.ff8E+5i",
        Less,
        Greater,
    );
    test(
        "0.000004+0.000004i",
        Ceiling,
        Floor,
        "2.0E+5-2.0E+5i",
        Greater,
        Less,
    );
    test("0.000004+0.000004i", Down, Up, "1.fE+5-2.0E+5i", Less, Less);
    test(
        "0.000004+0.000004i",
        Up,
        Down,
        "2.0E+5-1.ff8E+5i",
        Greater,
        Greater,
    );
    test(
        "0.000004+0.000004i",
        Nearest,
        Nearest,
        "2.0E+5-2.0E+5i",
        Greater,
        Less,
    );
    test("0.000004i", Floor, Ceiling, "-0.98-3.ffE+5i", Less, Greater);
    test("0.000004i", Ceiling, Floor, "-0.9-4.0E+5i", Greater, Less);
    test("0.000004i", Down, Up, "-0.9-4.0E+5i", Greater, Less);
    test("0.000004i", Up, Down, "-0.98-3.ffE+5i", Less, Greater);
    test("0.000004i", Nearest, Nearest, "-0.9-4.0E+5i", Greater, Less);
    test(
        "1.0E-10+1.0i",
        Floor,
        Ceiling,
        "-0.28-0.7f6i",
        Less,
        Greater,
    );
    test(
        "1.0E-10+1.0i",
        Ceiling,
        Floor,
        "-0.26-0.7f8i",
        Greater,
        Less,
    );
    test("1.0E-10+1.0i", Down, Up, "-0.26-0.7f8i", Greater, Less);
    test("1.0E-10+1.0i", Up, Down, "-0.28-0.7f6i", Less, Greater);
    test("1.0E-10+1.0i", Nearest, Nearest, "-0.28-0.7f8i", Less, Less);
    test(
        "1.0E+20+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "2.8E+23742488571102420734714034+8.cE+23732488571102420734714035i",
        Less,
        Greater,
    );
    test(
        "1.0E+20+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "2.aE+23742488571102420734714034+8.bcE+23732488571102420734714035i",
        Greater,
        Less,
    );
    test(
        "1.0E+20+1.0E-10000000000000000000000i",
        Down,
        Up,
        "2.8E+23742488571102420734714034+8.cE+23732488571102420734714035i",
        Less,
        Greater,
    );
    test(
        "1.0E+20+1.0E-10000000000000000000000i",
        Up,
        Down,
        "2.aE+23742488571102420734714034+8.bcE+23732488571102420734714035i",
        Greater,
        Less,
    );
    test(
        "1.0E+20+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "2.8E+23742488571102420734714034+8.cE+23732488571102420734714035i",
        Less,
        Greater,
    );
    test(
        "1.0E+20+1.0E+16i",
        Floor,
        Ceiling,
        "d.0E+23742488571051660415586653+1.0e8E+23742488571051660415586654i",
        Less,
        Greater,
    );
    test(
        "1.0E+20+1.0E+16i",
        Ceiling,
        Floor,
        "d.8E+23742488571051660415586653+1.0eE+23742488571051660415586654i",
        Greater,
        Less,
    );
    test(
        "1.0E+20+1.0E+16i",
        Down,
        Up,
        "d.0E+23742488571051660415586653+1.0e8E+23742488571051660415586654i",
        Less,
        Greater,
    );
    test(
        "1.0E+20+1.0E+16i",
        Up,
        Down,
        "d.8E+23742488571051660415586653+1.0eE+23742488571051660415586654i",
        Greater,
        Less,
    );
    test(
        "1.0E+20+1.0E+16i",
        Nearest,
        Nearest,
        "d.8E+23742488571051660415586653+1.0eE+23742488571051660415586654i",
        Greater,
        Less,
    );
    test(
        "-1.0E+20+3.0E+16i",
        Floor,
        Ceiling,
        "-e.0E-23742551276111267488837151-7.0E-23742551276111267488837151i",
        Less,
        Greater,
    );
    test(
        "-1.0E+20+3.0E+16i",
        Ceiling,
        Floor,
        "-d.8E-23742551276111267488837151-7.02E-23742551276111267488837151i",
        Greater,
        Less,
    );
    test(
        "-1.0E+20+3.0E+16i",
        Down,
        Up,
        "-d.8E-23742551276111267488837151-7.02E-23742551276111267488837151i",
        Greater,
        Less,
    );
    test(
        "-1.0E+20+3.0E+16i",
        Up,
        Down,
        "-e.0E-23742551276111267488837151-7.0E-23742551276111267488837151i",
        Less,
        Greater,
    );
    test(
        "-1.0E+20+3.0E+16i",
        Nearest,
        Nearest,
        "-e.0E-23742551276111267488837151-7.0E-23742551276111267488837151i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E+20i",
        Floor,
        Ceiling,
        "4.cE-684910899905889650777277+a.48E-684910899905889650777277i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E+20i",
        Ceiling,
        Floor,
        "5.0E-684910899905889650777277+a.44E-684910899905889650777277i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E+20i",
        Down,
        Up,
        "4.cE-684910899905889650777277+a.48E-684910899905889650777277i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E+20i",
        Up,
        Down,
        "5.0E-684910899905889650777277+a.44E-684910899905889650777277i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E+20i",
        Nearest,
        Nearest,
        "5.0E-684910899905889650777277+a.44E-684910899905889650777277i",
        Greater,
        Less,
    );
    test(
        "a.0E+20+3.0i",
        Floor,
        Ceiling,
        "-4.cE+247464797323055627753497349-2.55E+247464797323055627753497349i",
        Less,
        Greater,
    );
    test(
        "a.0E+20+3.0i",
        Ceiling,
        Floor,
        "-4.8E+247464797323055627753497349-2.56E+247464797323055627753497349i",
        Greater,
        Less,
    );
    test(
        "a.0E+20+3.0i",
        Down,
        Up,
        "-4.8E+247464797323055627753497349-2.56E+247464797323055627753497349i",
        Greater,
        Less,
    );
    test(
        "a.0E+20+3.0i",
        Up,
        Down,
        "-4.cE+247464797323055627753497349-2.55E+247464797323055627753497349i",
        Less,
        Greater,
    );
    test(
        "a.0E+20+3.0i",
        Nearest,
        Nearest,
        "-4.8E+247464797323055627753497349-2.56E+247464797323055627753497349i",
        Greater,
        Less,
    );
    test(
        "1.0E+7+1.0E+8i",
        Floor,
        Ceiling,
        "-1.3E-285745720-4.c2E-285745721i",
        Less,
        Greater,
    );
    test(
        "1.0E+7+1.0E+8i",
        Ceiling,
        Floor,
        "-1.2E-285745720-4.c4E-285745721i",
        Greater,
        Less,
    );
    test(
        "1.0E+7+1.0E+8i",
        Down,
        Up,
        "-1.2E-285745720-4.c4E-285745721i",
        Greater,
        Less,
    );
    test(
        "1.0E+7+1.0E+8i",
        Up,
        Down,
        "-1.3E-285745720-4.c2E-285745721i",
        Less,
        Greater,
    );
    test(
        "1.0E+7+1.0E+8i",
        Nearest,
        Nearest,
        "-1.2E-285745720-4.c4E-285745721i",
        Greater,
        Less,
    );
}

// Inputs that reach each branch of the computation.
#[test]
fn gamma_branches() {
    let test = |s,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.gamma_prec_round(prec_re, prec_im, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_big_exponent_float",
            "({:#x}).gamma_prec_round({prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({z:#x}, {o_re:?}, \
            {o_im:?})",
            ComplexBigExponentFloat::from_string_base(16, s).unwrap()
        );
        assert!(z.is_valid());
        assert_eq!(z.to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    // - the real part is extremely close to 0, without reflection
    test(
        "0.8+1e.86655888374c040a0595d138622f48b91i",
        1,
        1,
        Floor,
        Floor,
        "-1.0E-50-2.0E-17i",
        Less,
        Less,
    );
    test(
        "0.8+1e.86655888374c040a0595d138622f48b91i",
        1,
        1,
        Ceiling,
        Ceiling,
        "-8.0E-51-1.0E-17i",
        Greater,
        Greater,
    );
    test(
        "0.8+1e.86655888374c040a0595d138622f48b91i",
        1,
        1,
        Nearest,
        Nearest,
        "-8.0E-51-1.0E-17i",
        Greater,
        Greater,
    );
    // - the imaginary part is extremely close to 0, without reflection
    test(
        "0.8+1e.1080b46687e8c3c50b16b93d07b830ba4i",
        1,
        1,
        Floor,
        Floor,
        "-4.0E-17+1.0E-50i",
        Less,
        Less,
    );
    test(
        "0.8+1e.1080b46687e8c3c50b16b93d07b830ba4i",
        1,
        1,
        Ceiling,
        Ceiling,
        "-2.0E-17+2.0E-50i",
        Greater,
        Greater,
    );
    test(
        "0.8+1e.1080b46687e8c3c50b16b93d07b830ba4i",
        1,
        1,
        Nearest,
        Nearest,
        "-2.0E-17+1.0E-50i",
        Greater,
        Less,
    );
    // - the real part is extremely close to 0, with reflection
    test(
        "0.4+1e.a3dd2b46814a1143ab551acdbd515760ei",
        1,
        1,
        Floor,
        Floor,
        "-2.0E-51-8.0E-18i",
        Less,
        Less,
    );
    test(
        "0.4+1e.a3dd2b46814a1143ab551acdbd515760ei",
        1,
        1,
        Ceiling,
        Ceiling,
        "-1.0E-51-4.0E-18i",
        Greater,
        Greater,
    );
    test(
        "0.4+1e.a3dd2b46814a1143ab551acdbd515760ei",
        1,
        1,
        Nearest,
        Nearest,
        "-2.0E-51-8.0E-18i",
        Less,
        Less,
    );
    test(
        "-3.4-1f.64135673c605ccd7e5090aa4f82e48458i",
        1,
        1,
        Floor,
        Floor,
        "4.0E-56-1.0E-22i",
        Less,
        Less,
    );
    test(
        "-3.4-1f.64135673c605ccd7e5090aa4f82e48458i",
        1,
        1,
        Ceiling,
        Ceiling,
        "8.0E-56-8.0E-23i",
        Greater,
        Greater,
    );
    test(
        "-3.4-1f.64135673c605ccd7e5090aa4f82e48458i",
        1,
        1,
        Nearest,
        Nearest,
        "8.0E-56-8.0E-23i",
        Greater,
        Greater,
    );
    // - the imaginary part is extremely close to 0, with reflection
    test(
        "0.4-1e.2e1a6cb2c69d247be53e356590585a601i",
        1,
        1,
        Floor,
        Floor,
        "-1.0E-17-2.0E-50i",
        Less,
        Less,
    );
    test(
        "0.4-1e.2e1a6cb2c69d247be53e356590585a601i",
        1,
        1,
        Ceiling,
        Ceiling,
        "-8.0E-18-1.0E-50i",
        Greater,
        Greater,
    );
    test(
        "0.4-1e.2e1a6cb2c69d247be53e356590585a601i",
        1,
        1,
        Nearest,
        Nearest,
        "-1.0E-17-1.0E-50i",
        Less,
        Greater,
    );
    test(
        "-3.4+1f.d84630fdd50741d690b6f59a6d906e37ei",
        1,
        1,
        Floor,
        Floor,
        "-8.0E-23+8.0E-57i",
        Less,
        Less,
    );
    test(
        "-3.4+1f.d84630fdd50741d690b6f59a6d906e37ei",
        1,
        1,
        Ceiling,
        Ceiling,
        "-4.0E-23+1.0E-56i",
        Greater,
        Greater,
    );
    test(
        "-3.4+1f.d84630fdd50741d690b6f59a6d906e37ei",
        1,
        1,
        Nearest,
        Nearest,
        "-4.0E-23+8.0E-57i",
        Greater,
        Less,
    );
    // - the argument is close to the pole at -2, but not equal to it
    test(
        "-2.0000001+0.00000008i",
        10,
        10,
        Floor,
        Floor,
        "-6.68E+6-3.34E+6i",
        Less,
        Less,
    );
    test(
        "-2.0000001+0.00000008i",
        10,
        10,
        Ceiling,
        Ceiling,
        "-6.66E+6-3.33E+6i",
        Greater,
        Greater,
    );
    test(
        "-2.0000001+0.00000008i",
        10,
        10,
        Nearest,
        Nearest,
        "-6.66E+6-3.33E+6i",
        Greater,
        Greater,
    );
    // - the argument is close to a pole, but the precision is high
    test(
        "0.000004+0.000002i",
        50,
        50,
        Floor,
        Floor,
        "333332.9f6ecf4-199999.999997ai",
        Less,
        Less,
    );
    test(
        "0.000004+0.000002i",
        50,
        50,
        Ceiling,
        Ceiling,
        "333332.9f6ecf5-199999.99999798i",
        Greater,
        Greater,
    );
    test(
        "0.000004+0.000002i",
        50,
        50,
        Nearest,
        Nearest,
        "333332.9f6ecf4-199999.999997ai",
        Less,
        Less,
    );
    test(
        "0.000004+0.000002i",
        60,
        60,
        Floor,
        Floor,
        "333332.9f6ecf448-199999.9999979f36i",
        Less,
        Less,
    );
    test(
        "0.000004+0.000002i",
        60,
        60,
        Ceiling,
        Ceiling,
        "333332.9f6ecf4484-199999.9999979f34i",
        Greater,
        Greater,
    );
    test(
        "0.000004+0.000002i",
        60,
        60,
        Nearest,
        Nearest,
        "333332.9f6ecf448-199999.9999979f34i",
        Less,
        Greater,
    );
    test(
        "0.000004+0.000002i",
        100,
        100,
        Floor,
        Floor,
        "333332.9f6ecf44808fcf2a8a84-199999.9999979f341bfaf0b348i",
        Less,
        Less,
    );
    test(
        "0.000004+0.000002i",
        100,
        100,
        Ceiling,
        Ceiling,
        "333332.9f6ecf44808fcf2a8a88-199999.9999979f341bfaf0b346i",
        Greater,
        Greater,
    );
    test(
        "0.000004+0.000002i",
        100,
        100,
        Nearest,
        Nearest,
        "333332.9f6ecf44808fcf2a8a88-199999.9999979f341bfaf0b346i",
        Greater,
        Greater,
    );
    test(
        "0.000007-0.000003i",
        50,
        50,
        Floor,
        Floor,
        "1ee583.d629f748+d3dcb.08d3d9b8i",
        Less,
        Less,
    );
    test(
        "0.000007-0.000003i",
        50,
        50,
        Ceiling,
        Ceiling,
        "1ee583.d629f75+d3dcb.08d3d9bci",
        Greater,
        Greater,
    );
    test(
        "0.000007-0.000003i",
        50,
        50,
        Nearest,
        Nearest,
        "1ee583.d629f75+d3dcb.08d3d9b8i",
        Greater,
        Less,
    );
    test(
        "0.000007-0.000003i",
        60,
        60,
        Floor,
        Floor,
        "1ee583.d629f74f84+d3dcb.08d3d9b8f5i",
        Less,
        Less,
    );
    test(
        "0.000007-0.000003i",
        60,
        60,
        Ceiling,
        Ceiling,
        "1ee583.d629f74f86+d3dcb.08d3d9b8f6i",
        Greater,
        Greater,
    );
    test(
        "0.000007-0.000003i",
        60,
        60,
        Nearest,
        Nearest,
        "1ee583.d629f74f84+d3dcb.08d3d9b8f5i",
        Less,
        Less,
    );
    test(
        "0.000007-0.000003i",
        100,
        100,
        Floor,
        Floor,
        "1ee583.d629f74f847aed1c7324+d3dcb.08d3d9b8f511b2b44614i",
        Less,
        Less,
    );
    test(
        "0.000007-0.000003i",
        100,
        100,
        Ceiling,
        Ceiling,
        "1ee583.d629f74f847aed1c7326+d3dcb.08d3d9b8f511b2b44615i",
        Greater,
        Greater,
    );
    test(
        "0.000007-0.000003i",
        100,
        100,
        Nearest,
        Nearest,
        "1ee583.d629f74f847aed1c7324+d3dcb.08d3d9b8f511b2b44614i",
        Less,
        Less,
    );
    test(
        "-0.ffffff+0.0000001i",
        50,
        50,
        Floor,
        Floor,
        "-ff00ff.6d3a9ac+ff00f.f00feff8i",
        Less,
        Less,
    );
    test(
        "-0.ffffff+0.0000001i",
        50,
        50,
        Ceiling,
        Ceiling,
        "-ff00ff.6d3a9a8+ff00f.f00feffci",
        Greater,
        Greater,
    );
    test(
        "-0.ffffff+0.0000001i",
        50,
        50,
        Nearest,
        Nearest,
        "-ff00ff.6d3a9a8+ff00f.f00feff8i",
        Greater,
        Less,
    );
    test(
        "-0.ffffff+0.0000001i",
        60,
        60,
        Floor,
        Floor,
        "-ff00ff.6d3a9a85+ff00f.f00feff959i",
        Less,
        Less,
    );
    test(
        "-0.ffffff+0.0000001i",
        60,
        60,
        Ceiling,
        Ceiling,
        "-ff00ff.6d3a9a84f+ff00f.f00feff95ai",
        Greater,
        Greater,
    );
    test(
        "-0.ffffff+0.0000001i",
        60,
        60,
        Nearest,
        Nearest,
        "-ff00ff.6d3a9a84f+ff00f.f00feff959i",
        Greater,
        Less,
    );
    test(
        "-0.ffffff+0.0000001i",
        100,
        100,
        Floor,
        Floor,
        "-ff00ff.6d3a9a84f1ace851dfa+ff00f.f00feff95929fd0685e2i",
        Less,
        Less,
    );
    test(
        "-0.ffffff+0.0000001i",
        100,
        100,
        Ceiling,
        Ceiling,
        "-ff00ff.6d3a9a84f1ace851df9+ff00f.f00feff95929fd0685e3i",
        Greater,
        Greater,
    );
    test(
        "-0.ffffff+0.0000001i",
        100,
        100,
        Nearest,
        Nearest,
        "-ff00ff.6d3a9a84f1ace851df9+ff00f.f00feff95929fd0685e2i",
        Greater,
        Less,
    );
    test(
        "-2.0000003-0.0000001i",
        50,
        50,
        Floor,
        Floor,
        "-2666665.f0489b+cccccc.cccccc8i",
        Less,
        Less,
    );
    test(
        "-2.0000003-0.0000001i",
        50,
        50,
        Ceiling,
        Ceiling,
        "-2666665.f0489a+cccccc.ccccccci",
        Greater,
        Greater,
    );
    test(
        "-2.0000003-0.0000001i",
        50,
        50,
        Nearest,
        Nearest,
        "-2666665.f0489b+cccccc.ccccccci",
        Less,
        Greater,
    );
    test(
        "-2.0000003-0.0000001i",
        60,
        60,
        Floor,
        Floor,
        "-2666665.f0489a854+cccccc.ccccccbddi",
        Less,
        Less,
    );
    test(
        "-2.0000003-0.0000001i",
        60,
        60,
        Ceiling,
        Ceiling,
        "-2666665.f0489a85+cccccc.ccccccbdei",
        Greater,
        Greater,
    );
    test(
        "-2.0000003-0.0000001i",
        60,
        60,
        Nearest,
        Nearest,
        "-2666665.f0489a85+cccccc.ccccccbddi",
        Greater,
        Less,
    );
    test(
        "-2.0000003-0.0000001i",
        100,
        100,
        Floor,
        Floor,
        "-2666665.f0489a851a62ba23e3+cccccc.ccccccbdd06b7f3a976i",
        Less,
        Less,
    );
    test(
        "-2.0000003-0.0000001i",
        100,
        100,
        Ceiling,
        Ceiling,
        "-2666665.f0489a851a62ba23e2c+cccccc.ccccccbdd06b7f3a977i",
        Greater,
        Greater,
    );
    test(
        "-2.0000003-0.0000001i",
        100,
        100,
        Nearest,
        Nearest,
        "-2666665.f0489a851a62ba23e3+cccccc.ccccccbdd06b7f3a977i",
        Less,
        Greater,
    );
}
