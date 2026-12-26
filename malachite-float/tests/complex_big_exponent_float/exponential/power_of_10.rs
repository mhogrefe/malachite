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
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::big_exponent_float::ComparableBigExponentFloatRef;
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::big_exponent_float::big_exponent_float_exponent_is_small;
use malachite_float::test_util::generators::{
    complex_big_exponent_float_part_precs_and_rms_gen_var_7,
    complex_big_exponent_float_part_precs_gen_var_1,
};
use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_power_of_10_of_complex_big_exponent_float_prec_round() {
    let test = |s,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        let mut z_alt = x.clone();
        let (o_re_alt, o_im_alt) = z_alt
            .power_of_10_of_complex_big_exponent_float_prec_round_assign(
                prec_re, prec_im, rm_re, rm_im,
            );
        for (z, o_re, o_im) in [
            ComplexBigExponentFloat::power_of_10_of_complex_big_exponent_float_prec_round_ref(
                &x, prec_re, prec_im, rm_re, rm_im,
            ),
            ComplexBigExponentFloat::power_of_10_of_complex_big_exponent_float_prec_round(
                x, prec_re, prec_im, rm_re, rm_im,
            ),
            (z_alt, o_re_alt, o_im_alt),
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
        "2.0+0.062i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Ceiling,
        Floor,
        "4.0+0.031i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Down,
        Up,
        "2.0+0.062i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Up,
        Down,
        "4.0+0.031i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Nearest,
        Nearest,
        "2.0+0.062i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Floor,
        Ceiling,
        "2.0+0.05193869606388766761783259044128i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Ceiling,
        Floor,
        "4.0+0.051938696063887667617832590441226i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Down,
        Up,
        "2.0+0.05193869606388766761783259044128i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Up,
        Down,
        "4.0+0.051938696063887667617832590441226i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Nearest,
        Nearest,
        "2.0+0.05193869606388766761783259044128i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Floor,
        Ceiling,
        "2.1538085103582600613151875883676+0.062i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Ceiling,
        Floor,
        "2.153808510358260061315187588371+0.031i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Down,
        Up,
        "2.1538085103582600613151875883676+0.062i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Up,
        Down,
        "2.153808510358260061315187588371+0.031i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Nearest,
        Nearest,
        "2.153808510358260061315187588371+0.062i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Floor,
        Ceiling,
        "2.1538048+0.051938696063887672i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Ceiling,
        Floor,
        "2.1538+0.051938696063887665i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Down,
        Up,
        "2.1538048+0.051938696063887672i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Up,
        Down,
        "2.1538+0.051938696063887665i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Nearest,
        Nearest,
        "2.1538+0.051938696063887665i",
        Greater,
        Less,
    );
    test("NaN", 10, 5, Nearest, Floor, "NaN", Equal, Equal);
    test("NaN-0.0i", 10, 5, Nearest, Floor, "NaN", Equal, Equal);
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
        "-Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+NaN*i",
        Equal,
        Equal,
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
    test("-Infinity", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-Infinity-0.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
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
    test("0.0", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-0.0", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-0.0i", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-0.0-0.0i", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("1.0", 10, 5, Nearest, Floor, "10.0", Equal, Equal);
    test("1.0-0.0i", 10, 5, Nearest, Floor, "10.0", Equal, Equal);
    test("-1.0", 10, 5, Nearest, Floor, "0.099976", Less, Equal);
    test("-1.0-0.0i", 10, 5, Nearest, Floor, "0.099976", Less, Equal);
    test(
        "1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.6680+0.719i",
        Greater,
        Less,
    );
    test(
        "-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.6680-0.75i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.066772+0.0742i",
        Greater,
        Less,
    );
    test(
        "-1.0-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.066772-0.078i",
        Greater,
        Less,
    );
    test("-2.0", 10, 5, Nearest, Floor, "0.0099945", Less, Equal);
    test("-2.0-0.0i", 10, 5, Nearest, Floor, "0.0099945", Less, Equal);
    test("-3.0-0.0i", 10, 5, Nearest, Floor, "0.0009995", Less, Equal);
    test(
        "-2.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.006683+0.00732i",
        Less,
        Less,
    );
    test("2.0", 10, 5, Nearest, Floor, "100.0", Equal, Equal);
    test("0.5-0.5i", 10, 5, Nearest, Floor, "1.2871-3.0i", Less, Less);
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        Nearest,
        Floor,
        "1.0-2.4e-30i",
        Less,
        Less,
    );
    test("-0.5", 10, 5, Nearest, Floor, "0.3164", Greater, Equal);
    test(
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "-977.00+208.0i",
        Greater,
        Less,
    );
    test(
        "0.6+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "-1.246+4.0i",
        Greater,
        Less,
    );
    test(
        "-0.4+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "-0.1160+0.359i",
        Greater,
        Less,
    );
    test("5.0", 10, 5, Nearest, Floor, "99968.0", Less, Equal);
    test("-3.0", 10, 5, Nearest, Floor, "0.0009995", Less, Equal);
    test("0.5", 10, 5, Nearest, Floor, "3.164", Greater, Equal);
    test(
        "1.0e6+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-6.680e999423+7.10e999423i",
        Greater,
        Less,
    );
    test(
        "-1.0e6-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.0698e-999425+9.9e-999425i",
        Greater,
        Less,
    );
    test("0.0", 10, 1, Exact, Exact, "1.0", Equal, Equal);
    test("3.0", 10, 1, Exact, Exact, "1000.0", Equal, Equal);
    test("Infinity", 10, 1, Exact, Exact, "Infinity", Equal, Equal);
    test("-Infinity+1.0i", 10, 1, Exact, Exact, "0.0", Equal, Equal);
    test("NaN", 10, 1, Exact, Exact, "NaN", Equal, Equal);
}

#[test]
fn test_power_of_10_of_complex_big_exponent_float_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexBigExponentFloat::from_str(s).unwrap();
            let mut z_alt = x.clone();
            let (o_re_alt, o_im_alt) =
                z_alt.power_of_10_of_complex_big_exponent_float_prec_assign(prec_re, prec_im);
            for (z, o_re, o_im) in [
                ComplexBigExponentFloat::power_of_10_of_complex_big_exponent_float_prec_ref(
                    &x, prec_re, prec_im,
                ),
                ComplexBigExponentFloat::power_of_10_of_complex_big_exponent_float_prec(
                    x, prec_re, prec_im,
                ),
                (z_alt, o_re_alt, o_im_alt),
            ] {
                assert!(z.is_valid());
                assert_eq!(z.to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("0.33333333-2.7182818i", 1, 1, "2.0+0.062i", Less, Greater);
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        "2.0+0.05193869606388766761783259044128i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        "2.153808510358260061315187588371+0.062i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        "2.1538+0.051938696063887665i",
        Greater,
        Less,
    );
    test("NaN", 10, 5, "NaN", Equal, Equal);
    test("NaN-0.0i", 10, 5, "NaN", Equal, Equal);
    test("NaN+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN-Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity", 10, 5, "Infinity", Equal, Equal);
    test("Infinity-0.0i", 10, 5, "Infinity", Equal, Equal);
    test("Infinity-2.0i", 10, 5, "-Infinity+Infinity*i", Equal, Equal);
    test("Infinity+Infinity*i", 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("Infinity+NaN*i", 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("-Infinity", 10, 5, "0.0", Equal, Equal);
    test("-Infinity-0.0i", 10, 5, "0.0", Equal, Equal);
    test("-Infinity+1.0i", 10, 5, "0.0", Equal, Equal);
    test("-Infinity-Infinity*i", 10, 5, "0.0", Equal, Equal);
    test("0.0", 10, 5, "1.0", Equal, Equal);
    test("-0.0", 10, 5, "1.0", Equal, Equal);
    test("-0.0i", 10, 5, "1.0", Equal, Equal);
    test("-0.0-0.0i", 10, 5, "1.0", Equal, Equal);
    test("1.0", 10, 5, "10.0", Equal, Equal);
    test("1.0-0.0i", 10, 5, "10.0", Equal, Equal);
    test("-1.0", 10, 5, "0.099976", Less, Equal);
    test("-1.0-0.0i", 10, 5, "0.099976", Less, Equal);
    test("1.0i", 10, 5, "-0.6680+0.75i", Greater, Greater);
    test("-1.0i", 10, 5, "-0.6680-0.75i", Greater, Less);
    test("-1.0+1.0i", 10, 5, "-0.066772+0.0742i", Greater, Less);
    test("-1.0-1.0i", 10, 5, "-0.066772-0.0742i", Greater, Greater);
    test("-2.0", 10, 5, "0.0099945", Less, Equal);
    test("-2.0-0.0i", 10, 5, "0.0099945", Less, Equal);
    test("-3.0-0.0i", 10, 5, "0.0009995", Less, Equal);
    test("-2.0+1.0i", 10, 5, "-0.006683+0.00732i", Less, Less);
    test("2.0", 10, 5, "100.0", Equal, Equal);
    test("0.5-0.5i", 10, 5, "1.2871-2.88i", Less, Greater);
    test("1.0e-30-1.0e-30i", 10, 5, "1.0-2.27e-30i", Less, Greater);
    test("-0.5", 10, 5, "0.3164", Greater, Equal);
    test("3.0+4.0i", 10, 5, "-977.00+216.0i", Greater, Greater);
    test("0.6+0.8i", 10, 5, "-1.246+4.0i", Greater, Less);
    test("-0.4+0.8i", 10, 5, "-0.1160+0.38i", Greater, Greater);
    test("5.0", 10, 5, "99968.0", Less, Equal);
    test("-3.0", 10, 5, "0.0009995", Less, Equal);
    test("0.5", 10, 5, "3.164", Greater, Equal);
    test(
        "1.0e6+1.0i",
        10,
        5,
        "-6.680e999423+7.49e999423i",
        Greater,
        Greater,
    );
    test(
        "-1.0e6-2.0i",
        10,
        5,
        "-1.0698e-999425+9.9e-999425i",
        Greater,
        Less,
    );
}

#[test]
#[should_panic]
fn power_of_10_of_complex_big_exponent_float_prec_round_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexBigExponentFloat::power_of_10_of_complex_big_exponent_float_prec_round(
        x, 0, 10, Floor, Floor,
    );
}

#[test]
#[should_panic]
fn power_of_10_of_complex_big_exponent_float_prec_round_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexBigExponentFloat::power_of_10_of_complex_big_exponent_float_prec_round_ref(
        &x, 0, 10, Floor, Floor,
    );
}

#[test]
#[should_panic]
fn power_of_10_of_complex_big_exponent_float_prec_round_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.power_of_10_of_complex_big_exponent_float_prec_round_assign(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn power_of_10_of_complex_big_exponent_float_prec_round_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexBigExponentFloat::power_of_10_of_complex_big_exponent_float_prec_round(
        x, 10, 0, Floor, Floor,
    );
}

#[test]
#[should_panic]
fn power_of_10_of_complex_big_exponent_float_prec_round_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexBigExponentFloat::power_of_10_of_complex_big_exponent_float_prec_round_ref(
        &x, 10, 0, Floor, Floor,
    );
}

#[test]
#[should_panic]
fn power_of_10_of_complex_big_exponent_float_prec_round_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.power_of_10_of_complex_big_exponent_float_prec_round_assign(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn power_of_10_of_complex_big_exponent_float_prec_round_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexBigExponentFloat::power_of_10_of_complex_big_exponent_float_prec_round(
        x, 5, 5, Exact, Floor,
    );
}

#[test]
#[should_panic]
fn power_of_10_of_complex_big_exponent_float_prec_round_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexBigExponentFloat::power_of_10_of_complex_big_exponent_float_prec_round_ref(
        &x, 5, 5, Exact, Floor,
    );
}

#[test]
#[should_panic]
fn power_of_10_of_complex_big_exponent_float_prec_round_assign_fail_3() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.power_of_10_of_complex_big_exponent_float_prec_round_assign(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn power_of_10_of_complex_big_exponent_float_prec_round_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexBigExponentFloat::power_of_10_of_complex_big_exponent_float_prec_round(
        x, 5, 5, Floor, Exact,
    );
}

#[test]
#[should_panic]
fn power_of_10_of_complex_big_exponent_float_prec_round_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexBigExponentFloat::power_of_10_of_complex_big_exponent_float_prec_round_ref(
        &x, 5, 5, Floor, Exact,
    );
}

#[test]
#[should_panic]
fn power_of_10_of_complex_big_exponent_float_prec_round_assign_fail_4() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.power_of_10_of_complex_big_exponent_float_prec_round_assign(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn power_of_10_of_complex_big_exponent_float_prec_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexBigExponentFloat::power_of_10_of_complex_big_exponent_float_prec(x, 0, 10);
}

#[test]
#[should_panic]
fn power_of_10_of_complex_big_exponent_float_prec_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexBigExponentFloat::power_of_10_of_complex_big_exponent_float_prec_ref(&x, 0, 10);
}

#[test]
#[should_panic]
fn power_of_10_of_complex_big_exponent_float_prec_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.power_of_10_of_complex_big_exponent_float_prec_assign(0, 10);
}

#[test]
#[should_panic]
fn power_of_10_of_complex_big_exponent_float_prec_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexBigExponentFloat::power_of_10_of_complex_big_exponent_float_prec(x, 10, 0);
}

#[test]
#[should_panic]
fn power_of_10_of_complex_big_exponent_float_prec_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexBigExponentFloat::power_of_10_of_complex_big_exponent_float_prec_ref(&x, 10, 0);
}

#[test]
#[should_panic]
fn power_of_10_of_complex_big_exponent_float_prec_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.power_of_10_of_complex_big_exponent_float_prec_assign(10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn power_of_10_of_complex_big_exponent_float_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) =
        ComplexBigExponentFloat::power_of_10_of_complex_big_exponent_float_prec_round_ref(
            &x, prec_re, prec_im, rm_re, rm_im,
        );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::power_of_10_of_complex_big_exponent_float_prec_round(
            x.clone(),
            prec_re,
            prec_im,
            rm_re,
            rm_im,
        );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.power_of_10_of_complex_big_exponent_float_prec_round_assign(
        prec_re, prec_im, rm_re, rm_im,
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the result for the conjugate is the conjugate of the result
    if x.imaginary.is_finite() && !x.real.is_nan() && x.imaginary != 0u32 {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::power_of_10_of_complex_big_exponent_float_prec_round(
                (&x).conjugate(),
                prec_re,
                prec_im,
                rm_re,
                -rm_im,
            );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - agrees with the function of a `BigExponentFloat`, if the input is real
    if x.imaginary == 0u32 {
        let (real, o) = BigExponentFloat::power_of_10_of_big_exponent_float_prec_round_ref(
            &x.real, prec_re, rm_re,
        );
        assert_eq!(
            ComparableBigExponentFloatRef(&z.real),
            ComparableBigExponentFloatRef(&real)
        );
        assert_eq!(o_re, o);
        assert_eq!(z.imaginary, 0u32);
    }
    if x.real.is_finite()
        && x.imaginary.is_finite()
        && big_exponent_float_exponent_is_small(&x.real)
        && big_exponent_float_exponent_is_small(&x.imaginary)
    {
        // - agrees with the function of a `GaussianRational`, except for the signs of zeros
        let q = GaussianRational::try_from(&x).unwrap();
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::power_of_10_gaussian_rational_prec_round(
                q, prec_re, prec_im, rm_re, rm_im,
            );
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn power_of_10_of_complex_big_exponent_float_prec_round_properties() {
    complex_big_exponent_float_part_precs_and_rms_gen_var_7()
        .test_properties(power_of_10_of_complex_big_exponent_float_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn power_of_10_of_complex_big_exponent_float_prec_helper(
    (x, prec_re, prec_im): (ComplexBigExponentFloat, u64, u64),
) {
    let (z, o_re, o_im) =
        ComplexBigExponentFloat::power_of_10_of_complex_big_exponent_float_prec_ref(
            &x, prec_re, prec_im,
        );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::power_of_10_of_complex_big_exponent_float_prec(
            x.clone(),
            prec_re,
            prec_im,
        );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) =
        z_alt.power_of_10_of_complex_big_exponent_float_prec_assign(prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::power_of_10_of_complex_big_exponent_float_prec_round_ref(
            &x, prec_re, prec_im, Nearest, Nearest,
        );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the result for the conjugate is the conjugate of the result
    if x.imaginary.is_finite() && !x.real.is_nan() && x.imaginary != 0u32 {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::power_of_10_of_complex_big_exponent_float_prec(
                (&x).conjugate(),
                prec_re,
                prec_im,
            );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
}

#[test]
fn power_of_10_of_complex_big_exponent_float_prec_properties() {
    complex_big_exponent_float_part_precs_gen_var_1()
        .test_properties(power_of_10_of_complex_big_exponent_float_prec_helper);
}

// Inputs for which a part of the result is extremely close to a number with few bits, and other
// values that need care.
#[test]
fn power_of_10_of_complex_big_exponent_float_extreme() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) =
            ComplexBigExponentFloat::power_of_10_of_complex_big_exponent_float_prec_round(
                x, 5, 10, rm_re, rm_im,
            );
        assert!(z.is_valid());
        assert_eq!(z.to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.f8+2.4eE-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.0+2.4dE-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000i",
        Down,
        Up,
        "0.f8+2.4eE-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.0+2.4dE-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0+2.4dE-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "3.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "3.eE+2+9.0E-9999999999999999999998i",
        Less,
        Greater,
    );
    test(
        "3.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "4.0E+2+8.fcE-9999999999999999999998i",
        Greater,
        Less,
    );
    test(
        "3.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "3.eE+2+9.0E-9999999999999999999998i",
        Less,
        Greater,
    );
    test(
        "3.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "4.0E+2+8.fcE-9999999999999999999998i",
        Greater,
        Less,
    );
    test(
        "3.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "3.eE+2+9.0E-9999999999999999999998i",
        Less,
        Greater,
    );
    test(
        "-1.0-1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.19-3.afE-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "-1.0-1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "0.1a-3.bE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "-1.0-1.0E-10000000000000000000000i",
        Down,
        Up,
        "0.19-3.bE-10000000000000000000001i",
        Less,
        Less,
    );
    test(
        "-1.0-1.0E-10000000000000000000000i",
        Up,
        Down,
        "0.1a-3.afE-10000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "-1.0-1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "0.1a-3.afE-10000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "2.0-1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "6.0E+1-e.64E-9999999999999999999999i",
        Less,
        Greater,
    );
    test(
        "2.0-1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "64.0-e.68E-9999999999999999999999i",
        Greater,
        Less,
    );
    test(
        "2.0-1.0E-10000000000000000000000i",
        Down,
        Up,
        "6.0E+1-e.68E-9999999999999999999999i",
        Less,
        Less,
    );
    test(
        "2.0-1.0E-10000000000000000000000i",
        Up,
        Down,
        "64.0-e.64E-9999999999999999999999i",
        Greater,
        Greater,
    );
    test(
        "2.0-1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "64.0-e.64E-9999999999999999999999i",
        Greater,
        Greater,
    );
    test(
        "14.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "5.4E+16+c.7cE-9999999999999999999984i",
        Less,
        Greater,
    );
    test(
        "14.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "5.8E+16+c.78E-9999999999999999999984i",
        Greater,
        Less,
    );
    test(
        "14.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "5.4E+16+c.7cE-9999999999999999999984i",
        Less,
        Greater,
    );
    test(
        "14.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "5.8E+16+c.78E-9999999999999999999984i",
        Greater,
        Less,
    );
    test(
        "14.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "5.8E+16+c.7cE-9999999999999999999984i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.0+2.4eE-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.1+2.4dE-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.0+2.4eE-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.1+2.4dE-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0+2.4dE-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "-1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.f8+2.4eE-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.0+2.4dE-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "0.f8+2.4eE-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.0+2.4dE-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0+2.4dE-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.26cE-20000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.0+2.4eE-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.26cE-20000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.1+2.4dE-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.26cE-20000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.0+2.4eE-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.26cE-20000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.1+2.4dE-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.26cE-20000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0+2.4dE-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.26bE-20000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.f8+2.4eE-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.26bE-20000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.0+2.4dE-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.26bE-20000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "0.f8+2.4eE-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.26bE-20000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.0+2.4dE-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.26bE-20000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0+2.4dE-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.f8+2.4eE-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.0+2.4dE-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "0.f8+2.4eE-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.0+2.4dE-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0+2.4dE-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Floor,
        Ceiling,
        "-0.b+0.be8i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Ceiling,
        Floor,
        "-0.a8+0.be4i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Down,
        Up,
        "-0.a8+0.be8i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Up,
        Down,
        "-0.b+0.be4i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Nearest,
        Nearest,
        "-0.a8+0.be8i",
        Greater,
        Greater,
    );
    test(
        "0.8+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "3.2+7.4aE-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "0.8+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "3.4+7.48E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "0.8+1.0E-10000000000000000000000i",
        Down,
        Up,
        "3.2+7.4aE-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "0.8+1.0E-10000000000000000000000i",
        Up,
        Down,
        "3.4+7.48E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "0.8+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "3.2+7.48E-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0E+20+1.0i",
        Floor,
        Ceiling,
        "-a.0E+1003991161203142040635691+a.dE+1003991161203142040635691i",
        Less,
        Greater,
    );
    test(
        "1.0E+20+1.0i",
        Ceiling,
        Floor,
        "-9.8E+1003991161203142040635691+a.ccE+1003991161203142040635691i",
        Greater,
        Less,
    );
    test(
        "1.0E+20+1.0i",
        Down,
        Up,
        "-9.8E+1003991161203142040635691+a.dE+1003991161203142040635691i",
        Greater,
        Greater,
    );
    test(
        "1.0E+20+1.0i",
        Up,
        Down,
        "-a.0E+1003991161203142040635691+a.ccE+1003991161203142040635691i",
        Less,
        Less,
    );
    test(
        "1.0E+20+1.0i",
        Nearest,
        Nearest,
        "-9.8E+1003991161203142040635691+a.ccE+1003991161203142040635691i",
        Greater,
        Less,
    );
    test(
        "-1.0E+20+1.0i",
        Floor,
        Ceiling,
        "-c.0E-1003991161203142040635693+d.2E-1003991161203142040635693i",
        Less,
        Greater,
    );
    test(
        "-1.0E+20+1.0i",
        Ceiling,
        Floor,
        "-b.8E-1003991161203142040635693+d.1cE-1003991161203142040635693i",
        Greater,
        Less,
    );
    test(
        "-1.0E+20+1.0i",
        Down,
        Up,
        "-b.8E-1003991161203142040635693+d.2E-1003991161203142040635693i",
        Greater,
        Greater,
    );
    test(
        "-1.0E+20+1.0i",
        Up,
        Down,
        "-c.0E-1003991161203142040635693+d.1cE-1003991161203142040635693i",
        Less,
        Less,
    );
    test(
        "-1.0E+20+1.0i",
        Nearest,
        Nearest,
        "-c.0E-1003991161203142040635693+d.2E-1003991161203142040635693i",
        Less,
        Greater,
    );
    test("1.0E+6i", Floor, Ceiling, "-0.e8+0.6fai", Less, Greater);
    test("1.0E+6i", Ceiling, Floor, "-0.e+0.6f8i", Greater, Less);
    test("1.0E+6i", Down, Up, "-0.e+0.6fai", Greater, Greater);
    test("1.0E+6i", Up, Down, "-0.e8+0.6f8i", Less, Less);
    test("1.0E+6i", Nearest, Nearest, "-0.e8+0.6f8i", Less, Less);
    test("0.8+1.0E+6i", Floor, Ceiling, "-2.e+1.61i", Less, Greater);
    test("0.8+1.0E+6i", Ceiling, Floor, "-2.c+1.608i", Greater, Less);
    test("0.8+1.0E+6i", Down, Up, "-2.c+1.61i", Greater, Greater);
    test("0.8+1.0E+6i", Up, Down, "-2.e+1.608i", Less, Less);
    test("0.8+1.0E+6i", Nearest, Nearest, "-2.e+1.608i", Less, Less);
    test("1.0+1.0i", Floor, Ceiling, "-6.c+7.72i", Less, Greater);
    test("1.0+1.0i", Ceiling, Floor, "-6.8+7.7i", Greater, Less);
    test("1.0+1.0i", Down, Up, "-6.8+7.72i", Greater, Greater);
    test("1.0+1.0i", Up, Down, "-6.c+7.7i", Less, Less);
    test("1.0+1.0i", Nearest, Nearest, "-6.c+7.7i", Less, Less);
    test("1.8", Floor, Ceiling, "1f.0", Less, Equal);
    test("1.8", Ceiling, Floor, "2.0E+1", Greater, Equal);
    test("1.8", Down, Up, "1f.0", Less, Equal);
    test("1.8", Up, Down, "2.0E+1", Greater, Equal);
    test("1.8", Nearest, Nearest, "2.0E+1", Greater, Equal);
}

// Inputs that reach each branch of the computation of a real part that is close to B^n.
#[test]
fn power_of_10_of_complex_big_exponent_float_branches() {
    let test = |s,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) =
            ComplexBigExponentFloat::power_of_10_of_complex_big_exponent_float_prec_round(
                x, prec_re, prec_im, rm_re, rm_im,
            );
        assert!(z.is_valid());
        assert_eq!(z.to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    // - the side of 10^n isn't clear at first; the real part is less than 10^n
    test(
        "1.26bb1bbb5551582dd4adE-8+1.0E-4i",
        5,
        10,
        Floor,
        Up,
        "0.f8+0.00024ei",
        Less,
        Greater,
    );
    // - the side of 10^n isn't clear at first; the real part is greater than 10^n
    test(
        "1.26bb1bbb5551582dd4adac5705a6148E-56+1.0E-28i",
        5,
        10,
        Floor,
        Up,
        "1.0+2.4eE-28i",
        Less,
        Greater,
    );
    // - the side of 10^n is never determined
    test(
        "1.26bb1bbb55E-8+1.0E-4i",
        5,
        10,
        Floor,
        Up,
        "0.f8+0.00024ei",
        Less,
        Greater,
    );
    // - the real part isn't close enough to 10^n
    test(
        "2.0-1.0E-9i",
        64,
        64,
        Up,
        Up,
        "64.0-e.6422daa5aa78ce4E-8i",
        Greater,
        Less,
    );
    // - 10^n has too many bits
    test(
        "2.0+1.0E-60i",
        2,
        3,
        Up,
        Up,
        "8.0E+1+1.0E-58i",
        Greater,
        Greater,
    );
    test(
        "8.0+1.8E-9i",
        2,
        3,
        Up,
        Up,
        "6.0E+6+0.018i",
        Greater,
        Greater,
    );
    // - n < 0
    test("-1.0-1.0E-60i", 2, 3, Up, Up, "0.2-4.0E-61i", Greater, Less);
}
