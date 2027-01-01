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
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::ComplexBigExponentFloat;
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::generators::{
    complex_big_exponent_float_gudermannian_part_precs_and_rms_gen,
    complex_big_exponent_float_part_precs_gen_var_2,
};
use std::cmp::Ordering::{self, *};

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
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        let mut z_1 = x.clone();
        let (o_re_1, o_im_1) = z_1.gudermannian_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.clone()
                .gudermannian_prec_round(prec_re, prec_im, rm_re, rm_im),
            x.gudermannian_prec_round_ref(prec_re, prec_im, rm_re, rm_im),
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
        "2.0-0.25i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Ceiling,
        Floor,
        "4.0-0.50i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Down,
        Up,
        "2.0-0.50i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Up,
        Down,
        "4.0-0.25i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Nearest,
        Nearest,
        "2.0-0.50i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Floor,
        Ceiling,
        "2.0-0.4105870009371049330092829723908i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Ceiling,
        Floor,
        "4.0-0.41058700093710493300928297239118i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Down,
        Up,
        "2.0-0.41058700093710493300928297239118i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Up,
        Down,
        "4.0-0.4105870009371049330092829723908i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Nearest,
        Nearest,
        "2.0-0.41058700093710493300928297239118i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Floor,
        Ceiling,
        "2.785092934738930372435560898654-0.25i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Ceiling,
        Floor,
        "2.7850929347389303724355608986573-0.50i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Down,
        Up,
        "2.785092934738930372435560898654-0.50i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Up,
        Down,
        "2.7850929347389303724355608986573-0.25i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Nearest,
        Nearest,
        "2.7850929347389303724355608986573-0.50i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Floor,
        Ceiling,
        "2.7850914-0.41058700093710493i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Ceiling,
        Floor,
        "2.78510-0.41058700093710498i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Down,
        Up,
        "2.7850914-0.41058700093710498i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Up,
        Down,
        "2.78510-0.41058700093710493i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Nearest,
        Nearest,
        "2.7850914-0.41058700093710493i",
        Less,
        Greater,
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
    test("Infinity", 10, 5, Nearest, Floor, "1.570", Less, Equal);
    test("Infinity-0.0i", 10, 5, Nearest, Floor, "1.570", Less, Equal);
    test("Infinity-2.0i", 10, 5, Nearest, Floor, "1.570", Less, Equal);
    test(
        "Infinity+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "1.570",
        Less,
        Equal,
    );
    test(
        "Infinity+NaN*i",
        10,
        5,
        Nearest,
        Floor,
        "1.570",
        Less,
        Equal,
    );
    test("-Infinity", 10, 5, Nearest, Floor, "-1.570", Greater, Equal);
    test(
        "-Infinity-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.570",
        Greater,
        Equal,
    );
    test(
        "-Infinity+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.570",
        Greater,
        Equal,
    );
    test(
        "-Infinity-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-1.570",
        Greater,
        Equal,
    );
    test("0.0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0-0.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("1.0", 10, 5, Nearest, Floor, "0.86621", Greater, Equal);
    test("1.0-0.0i", 10, 5, Nearest, Floor, "0.86621", Greater, Equal);
    test("-1.0", 10, 5, Nearest, Floor, "-0.86621", Less, Equal);
    test("-1.0-0.0i", 10, 5, Nearest, Floor, "-0.86621", Less, Equal);
    test("1.0i", 10, 5, Nearest, Floor, "1.19i", Equal, Less);
    test("-1.0i", 10, 5, Nearest, Floor, "-1.2i", Equal, Less);
    test(
        "-1.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.141+0.594i",
        Less,
        Less,
    );
    test(
        "-1.0-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.141-0.62i",
        Less,
        Less,
    );
    test("-2.0", 10, 5, Nearest, Floor, "-1.3027", Less, Equal);
    test("-2.0-0.0i", 10, 5, Nearest, Floor, "-1.3027", Less, Equal);
    test(
        "-3.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.4707",
        Greater,
        Equal,
    );
    test(
        "-2.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.4238+0.227i",
        Less,
        Less,
    );
    test("2.0", 10, 5, Nearest, Floor, "1.3027", Greater, Equal);
    test(
        "0.5-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "0.53613-0.469i",
        Greater,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        Nearest,
        Floor,
        "9.984e-31-1.04e-30i",
        Less,
        Less,
    );
    test("-0.5", 10, 5, Nearest, Floor, "-0.4805", Less, Equal);
    test(
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.637-0.078i",
        Greater,
        Less,
    );
    test(
        "0.6+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "0.7695+0.688i",
        Less,
        Less,
    );
    test(
        "-0.4+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "-0.54590+0.781i",
        Less,
        Less,
    );
    test(
        "2.0-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.6855-0.25i",
        Greater,
        Less,
    );
    test(
        "-1.5-1.5i",
        10,
        5,
        Nearest,
        Floor,
        "-1.5371-0.453i",
        Greater,
        Less,
    );
    test("2.5i", 10, 5, Nearest, Floor, "3.141+0.688i", Less, Less);
    test(
        "-0.0-3.0i",
        10,
        5,
        Nearest,
        Floor,
        "3.141-0.148i",
        Less,
        Less,
    );
    test("Infinity+1.0i", 10, 5, Nearest, Floor, "1.570", Less, Equal);
    test(
        "-Infinity-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.570",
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
        "-1.570",
        Greater,
        Equal,
    );
    test("2.0i", 10, 5, Nearest, Floor, "3.141+1.5i", Less, Less);
    test("-0.0+2.0i", 10, 5, Nearest, Floor, "3.141+1.5i", Less, Less);
    test("2.0-0.0i", 10, 5, Nearest, Floor, "1.3027", Greater, Equal);
    test("-2.0i", 10, 5, Nearest, Floor, "3.141-1.56i", Less, Less);
    test(
        "-0.0-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "3.141-1.56i",
        Less,
        Less,
    );
    test("4.75i", 10, 5, Nearest, Floor, "-4.0i", Equal, Less);
    test("1.5i", 10, 5, Nearest, Floor, "3.25i", Equal, Less);
    test(
        "100.0+5.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.570-7.29e-44i",
        Less,
        Less,
    );
    test(
        "5.0-100.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.559+0.00659i",
        Less,
        Less,
    );
    test(
        "-Infinity+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.570",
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
        "1.570",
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
        "-1.570",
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
            let x = ComplexBigExponentFloat::from_str(s).unwrap();
            let mut z_1 = x.clone();
            let (o_re_1, o_im_1) = z_1.gudermannian_prec_assign(prec_re, prec_im);
            for (z, o_re, o_im) in [
                x.clone().gudermannian_prec(prec_re, prec_im),
                x.gudermannian_prec_ref(prec_re, prec_im),
                (z_1, o_re_1, o_im_1),
            ] {
                assert!(z.is_valid());
                assert_eq!(z.to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("0.33333333-2.7182818i", 1, 1, "2.0-0.50i", Less, Less);
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        "2.0-0.41058700093710493300928297239118i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        "2.7850929347389303724355608986573-0.50i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        "2.7850914-0.41058700093710493i",
        Less,
        Greater,
    );
    test("NaN", 10, 5, "NaN", Equal, Equal);
    test("NaN-0.0i", 10, 5, "NaN", Equal, Equal);
    test("NaN+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN-Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity", 10, 5, "1.570", Less, Equal);
    test("Infinity-0.0i", 10, 5, "1.570", Less, Equal);
    test("Infinity-2.0i", 10, 5, "1.570", Less, Equal);
    test("Infinity+Infinity*i", 10, 5, "1.570", Less, Equal);
    test("Infinity+NaN*i", 10, 5, "1.570", Less, Equal);
    test("-Infinity", 10, 5, "-1.570", Greater, Equal);
    test("-Infinity-0.0i", 10, 5, "-1.570", Greater, Equal);
    test("-Infinity+1.0i", 10, 5, "-1.570", Greater, Equal);
    test("-Infinity-Infinity*i", 10, 5, "-1.570", Greater, Equal);
    test("0.0", 10, 5, "0.0", Equal, Equal);
    test("-0.0", 10, 5, "0.0", Equal, Equal);
    test("-0.0i", 10, 5, "0.0", Equal, Equal);
    test("-0.0-0.0i", 10, 5, "0.0", Equal, Equal);
    test("1.0", 10, 5, "0.86621", Greater, Equal);
    test("1.0-0.0i", 10, 5, "0.86621", Greater, Equal);
    test("-1.0", 10, 5, "-0.86621", Less, Equal);
    test("-1.0-0.0i", 10, 5, "-0.86621", Less, Equal);
    test("1.0i", 10, 5, "1.2i", Equal, Greater);
    test("-1.0i", 10, 5, "-1.2i", Equal, Less);
    test("-1.0+1.0i", 10, 5, "-1.141+0.62i", Less, Greater);
    test("-1.0-1.0i", 10, 5, "-1.141-0.62i", Less, Less);
    test("-2.0", 10, 5, "-1.3027", Less, Equal);
    test("-2.0-0.0i", 10, 5, "-1.3027", Less, Equal);
    test("-3.0-0.0i", 10, 5, "-1.4707", Greater, Equal);
    test("-2.0+1.0i", 10, 5, "-1.4238+0.227i", Less, Less);
    test("2.0", 10, 5, "1.3027", Greater, Equal);
    test("0.5-0.5i", 10, 5, "0.53613-0.453i", Greater, Greater);
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        "9.984e-31-9.9e-31i",
        Less,
        Greater,
    );
    test("-0.5", 10, 5, "-0.4805", Less, Equal);
    test("3.0+4.0i", 10, 5, "1.637-0.0742i", Greater, Greater);
    test("0.6+0.8i", 10, 5, "0.7695+0.688i", Less, Less);
    test("-0.4+0.8i", 10, 5, "-0.54590+0.812i", Less, Greater);
    test("2.0-2.0i", 10, 5, "1.6855-0.25i", Greater, Less);
    test("-1.5-1.5i", 10, 5, "-1.5371-0.453i", Greater, Less);
    test("2.5i", 10, 5, "3.141+0.688i", Less, Less);
    test("-0.0-3.0i", 10, 5, "3.141-0.141i", Less, Greater);
    test("Infinity+1.0i", 10, 5, "1.570", Less, Equal);
    test("-Infinity-1.0i", 10, 5, "-1.570", Greater, Equal);
    test("2.0+Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-2.0-Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity+Infinity*i", 10, 5, "-1.570", Greater, Equal);
    test("2.0i", 10, 5, "3.141+1.5i", Less, Less);
    test("-0.0+2.0i", 10, 5, "3.141+1.5i", Less, Less);
    test("2.0-0.0i", 10, 5, "1.3027", Greater, Equal);
    test("-2.0i", 10, 5, "3.141-1.5i", Less, Greater);
    test("-0.0-2.0i", 10, 5, "3.141-1.5i", Less, Greater);
    test("4.75i", 10, 5, "-4.0i", Equal, Less);
    test("1.5i", 10, 5, "3.38i", Equal, Greater);
    test("100.0+5.0i", 10, 5, "1.570-7.01e-44i", Less, Greater);
    test("5.0-100.0i", 10, 5, "1.559+0.0068i", Less, Greater);
    test("-Infinity+4.0i", 10, 5, "-1.570", Greater, Equal);
    test("4.0-Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity-Infinity*i", 10, 5, "1.570", Less, Equal);
    test("2.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+0.0i", 10, 5, "NaN", Equal, Equal);
    test("-0.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity+NaN*i", 10, 5, "-1.570", Greater, Equal);
}

#[test]
#[should_panic]
fn gudermannian_prec_round_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gudermannian_prec_round(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn gudermannian_prec_round_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gudermannian_prec_round_ref(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn gudermannian_prec_round_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gudermannian_prec_round_assign(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn gudermannian_prec_round_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gudermannian_prec_round(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn gudermannian_prec_round_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gudermannian_prec_round_ref(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn gudermannian_prec_round_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gudermannian_prec_round_assign(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn gudermannian_prec_round_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gudermannian_prec_round(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn gudermannian_prec_round_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gudermannian_prec_round_ref(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn gudermannian_prec_round_assign_fail_3() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gudermannian_prec_round_assign(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn gudermannian_prec_round_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gudermannian_prec_round(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn gudermannian_prec_round_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gudermannian_prec_round_ref(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn gudermannian_prec_round_assign_fail_4() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gudermannian_prec_round_assign(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn gudermannian_prec_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gudermannian_prec(0, 10);
}

#[test]
#[should_panic]
fn gudermannian_prec_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gudermannian_prec_ref(0, 10);
}

#[test]
#[should_panic]
fn gudermannian_prec_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gudermannian_prec_assign(0, 10);
}

#[test]
#[should_panic]
fn gudermannian_prec_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gudermannian_prec(10, 0);
}

#[test]
#[should_panic]
fn gudermannian_prec_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gudermannian_prec_ref(10, 0);
}

#[test]
#[should_panic]
fn gudermannian_prec_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gudermannian_prec_assign(10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn gudermannian_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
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
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&z)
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
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    if !x.real.is_nan() && !x.imaginary.is_nan() && x.real != 0u32 {
        // - f(-x) = -f(x)
        let (z_alt, o_re_alt, o_im_alt) =
            (-&x).gudermannian_prec_round(prec_re, prec_im, -rm_re, -rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&-&z)
        );
        assert_eq!(o_re_alt, o_re.reverse());
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - the parts of the inverse function are exchanged, if those of x are
    let y = ComplexBigExponentFloat {
        real: x.imaginary.clone(),
        imaginary: x.real.clone(),
    };
    let (y, o_im_alt, o_re_alt) =
        y.inverse_gudermannian_prec_round_ref(prec_im, prec_re, rm_im, rm_re);
    let z_alt = ComplexBigExponentFloat {
        real: y.imaginary,
        imaginary: y.real,
    };
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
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
}

#[test]
fn gudermannian_prec_round_properties() {
    complex_big_exponent_float_gudermannian_part_precs_and_rms_gen()
        .test_properties(gudermannian_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn gudermannian_prec_helper((x, prec_re, prec_im): (ComplexBigExponentFloat, u64, u64)) {
    let (z, o_re, o_im) = x.gudermannian_prec_ref(prec_re, prec_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.gudermannian_prec_assign(prec_re, prec_im);
    for (z_alt, o_re_alt, o_im_alt) in
        [x.clone().gudermannian_prec(prec_re, prec_im), (z_1, o_re_1, o_im_1)]
    {
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    let (z_alt, o_re_alt, o_im_alt) =
        x.gudermannian_prec_round_ref(prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn gudermannian_prec_properties() {
    complex_big_exponent_float_part_precs_gen_var_2().test_properties(gudermannian_prec_helper);
}

// Inputs whose parts are huge or tiny, or have very different sizes, so that a part of the result
// may be extremely close to a number with few bits.
#[test]
fn gudermannian_extreme() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.gudermannian_prec_round(5, 10, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_big_exponent_float",
            "({:#x}).gudermannian_prec_round(5, 10, {rm_re}, {rm_im}) = ({z:#x}, {o_re:?}, \
            {o_im:?})",
            ComplexBigExponentFloat::from_string_base(16, s).unwrap()
        );
        assert!(z.is_valid());
        assert_eq!(z.to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "1.0E-10000000000000000000000",
        Floor,
        Ceiling,
        "f.8E-10000000000000000000001",
        Less,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000",
        Ceiling,
        Floor,
        "1.0E-10000000000000000000000",
        Greater,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000",
        Down,
        Up,
        "f.8E-10000000000000000000001",
        Less,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000",
        Up,
        Down,
        "1.0E-10000000000000000000000",
        Greater,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000",
        Nearest,
        Nearest,
        "1.0E-10000000000000000000000",
        Greater,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.008E-10000000000000000000000i",
        Equal,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.0E-10000000000000000000000i",
        Equal,
        Less,
    );
    test(
        "1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.008E-10000000000000000000000i",
        Equal,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.0E-10000000000000000000000i",
        Equal,
        Less,
    );
    test(
        "1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-10000000000000000000000i",
        Equal,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.1E-10000000000000000000000+f.fcE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.1E-10000000000000000000000+f.fcE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "7.0E-10000000000000000000000+5.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "7.0E-10000000000000000000000+5.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "7.0E-10000000000000000000000+5.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "7.4E-10000000000000000000000+4.feE-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "7.0E-10000000000000000000000+5.0E-10000000000000000000000i",
        Down,
        Up,
        "7.0E-10000000000000000000000+5.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "7.0E-10000000000000000000000+5.0E-10000000000000000000000i",
        Up,
        Down,
        "7.4E-10000000000000000000000+4.feE-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "7.0E-10000000000000000000000+5.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "7.0E-10000000000000000000000+5.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "7.0E-10000000000000000000000+4.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "6.cE-10000000000000000000000+4.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "7.0E-10000000000000000000000+4.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "7.0E-10000000000000000000000+3.ffE-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "7.0E-10000000000000000000000+4.0E-10000000000000000000000i",
        Down,
        Up,
        "6.cE-10000000000000000000000+4.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "7.0E-10000000000000000000000+4.0E-10000000000000000000000i",
        Up,
        Down,
        "7.0E-10000000000000000000000+3.ffE-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "7.0E-10000000000000000000000+4.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "7.0E-10000000000000000000000+4.0E-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "-3.0E-10000000000000000000000+1.0E-10000000000000000000001i",
        Floor,
        Ceiling,
        "-3.0E-10000000000000000000000+1.0E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "-3.0E-10000000000000000000000+1.0E-10000000000000000000001i",
        Ceiling,
        Floor,
        "-2.eE-10000000000000000000000+f.fcE-10000000000000000000002i",
        Greater,
        Less,
    );
    test(
        "-3.0E-10000000000000000000000+1.0E-10000000000000000000001i",
        Down,
        Up,
        "-2.eE-10000000000000000000000+1.0E-10000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "-3.0E-10000000000000000000000+1.0E-10000000000000000000001i",
        Up,
        Down,
        "-3.0E-10000000000000000000000+f.fcE-10000000000000000000002i",
        Less,
        Less,
    );
    test(
        "-3.0E-10000000000000000000000+1.0E-10000000000000000000001i",
        Nearest,
        Nearest,
        "-3.0E-10000000000000000000000+1.0E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000001+3.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.0E-10000000000000000000001+3.01E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000001+3.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.1E-10000000000000000000001+3.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000001+3.0E-10000000000000000000000i",
        Down,
        Up,
        "1.0E-10000000000000000000001+3.01E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000001+3.0E-10000000000000000000000i",
        Up,
        Down,
        "1.1E-10000000000000000000001+3.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000001+3.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-10000000000000000000001+3.0E-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Floor,
        Ceiling,
        "1.dE-10000000000000000000000+1.3ai",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Ceiling,
        Floor,
        "1.eE-10000000000000000000000+1.398i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Down,
        Up,
        "1.dE-10000000000000000000000+1.3ai",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Up,
        Down,
        "1.eE-10000000000000000000000+1.398i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Nearest,
        Nearest,
        "1.eE-10000000000000000000000+1.3ai",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+2.0i",
        Floor,
        Ceiling,
        "3.2+1.868i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+2.0i",
        Ceiling,
        Floor,
        "3.4+1.86i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+2.0i",
        Down,
        Up,
        "3.2+1.868i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+2.0i",
        Up,
        Down,
        "3.4+1.86i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+2.0i",
        Nearest,
        Nearest,
        "3.2+1.86i",
        Less,
        Less,
    );
    test(
        "-1.0E-10000000000000000000000+2.0i",
        Floor,
        Ceiling,
        "-3.4+1.868i",
        Less,
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000+2.0i",
        Ceiling,
        Floor,
        "-3.2+1.86i",
        Greater,
        Less,
    );
    test(
        "-1.0E-10000000000000000000000+2.0i",
        Down,
        Up,
        "-3.2+1.868i",
        Greater,
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000+2.0i",
        Up,
        Down,
        "-3.4+1.86i",
        Less,
        Less,
    );
    test(
        "-1.0E-10000000000000000000000+2.0i",
        Nearest,
        Nearest,
        "-3.2+1.86i",
        Greater,
        Less,
    );
    test(
        "2.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.4+4.42E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "2.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.5+4.4E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "2.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.4+4.42E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "2.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.5+4.4E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "2.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.5+4.4E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000",
        Floor,
        Ceiling,
        "1.9",
        Less,
        Equal,
    );
    test(
        "1.0E+10000000000000000000000",
        Ceiling,
        Floor,
        "1.a",
        Greater,
        Equal,
    );
    test("1.0E+10000000000000000000000", Down, Up, "1.9", Less, Equal);
    test(
        "1.0E+10000000000000000000000",
        Up,
        Down,
        "1.a",
        Greater,
        Equal,
    );
    test(
        "1.0E+10000000000000000000000",
        Nearest,
        Nearest,
        "1.9",
        Less,
        Equal,
    );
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
        "1.9+1c.7i",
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
        "1.9+1c.7i",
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
        "1.1E-7+1.bbE-7i",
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
        "1.1E-7+1.bbE-7i",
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
        "1.0E+3+2.0i",
        Floor,
        Ceiling,
        "1.9+c.0E-1478i",
        Less,
        Greater,
    );
    test(
        "1.0E+3+2.0i",
        Ceiling,
        Floor,
        "1.a+b.fcE-1478i",
        Greater,
        Less,
    );
    test("1.0E+3+2.0i", Down, Up, "1.9+c.0E-1478i", Less, Greater);
    test("1.0E+3+2.0i", Up, Down, "1.a+b.fcE-1478i", Greater, Less);
    test(
        "1.0E+3+2.0i",
        Nearest,
        Nearest,
        "1.9+b.fcE-1478i",
        Less,
        Less,
    );
    test(
        "-1.0E+4-4.0i",
        Floor,
        Ceiling,
        "-1.a+1.198E-23637i",
        Less,
        Greater,
    );
    test(
        "-1.0E+4-4.0i",
        Ceiling,
        Floor,
        "-1.9+1.19E-23637i",
        Greater,
        Less,
    );
    test(
        "-1.0E+4-4.0i",
        Down,
        Up,
        "-1.9+1.198E-23637i",
        Greater,
        Greater,
    );
    test("-1.0E+4-4.0i", Up, Down, "-1.a+1.19E-23637i", Less, Less);
    test(
        "-1.0E+4-4.0i",
        Nearest,
        Nearest,
        "-1.9+1.198E-23637i",
        Greater,
        Greater,
    );
}
