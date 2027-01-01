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
use malachite_float::big_exponent_float::ComparableBigExponentFloatRef;
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::big_exponent_float::big_exponent_float_exponent_is_small;
use malachite_float::test_util::generators::{
    complex_big_exponent_float_part_precs_gen_var_2,
    complex_big_exponent_float_tanh_part_precs_and_rms_gen,
};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_tan_prec_round() {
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
        let (o_re_alt, o_im_alt) = z_alt.tan_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.tan_prec_round_ref(prec_re, prec_im, rm_re, rm_im),
            x.tan_prec_round(prec_re, prec_im, rm_re, rm_im),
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
        "0.0039-0.50i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Ceiling,
        Floor,
        "0.0078-1.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Down,
        Up,
        "0.0039-1.0i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Up,
        Down,
        "0.0078-0.50i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Nearest,
        Nearest,
        "0.0039-1.0i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Floor,
        Ceiling,
        "0.0039-0.99316482059855046367267977515155i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Ceiling,
        Floor,
        "0.0078-0.9931648205985504636726797751523i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Down,
        Up,
        "0.0039-0.9931648205985504636726797751523i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Up,
        Down,
        "0.0078-0.99316482059855046367267977515155i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Nearest,
        Nearest,
        "0.0039-0.9931648205985504636726797751523i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Floor,
        Ceiling,
        "0.005348576962302173941068156102439-0.50i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Ceiling,
        Floor,
        "0.0053485769623021739410681561024450-1.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Down,
        Up,
        "0.005348576962302173941068156102439-1.0i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Up,
        Down,
        "0.0053485769623021739410681561024450-0.50i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Nearest,
        Nearest,
        "0.005348576962302173941068156102439-1.0i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Floor,
        Ceiling,
        "0.0053485706-0.99316482059855038i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Ceiling,
        Floor,
        "0.005348578-0.99316482059855049i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Down,
        Up,
        "0.0053485706-0.99316482059855049i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Up,
        Down,
        "0.005348578-0.99316482059855038i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Nearest,
        Nearest,
        "0.005348578-0.99316482059855049i",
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
        "1.0i",
        Equal,
        Equal,
    );
    test(
        "NaN-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-1.0i",
        Equal,
        Equal,
    );
    test("Infinity", 10, 5, Nearest, Floor, "NaN", Equal, Equal);
    test("Infinity-0.0i", 10, 5, Nearest, Floor, "NaN", Equal, Equal);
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
        "1.0i",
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
    test("-Infinity", 10, 5, Nearest, Floor, "NaN", Equal, Equal);
    test("-Infinity-0.0i", 10, 5, Nearest, Floor, "NaN", Equal, Equal);
    test(
        "-Infinity+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-1.0i",
        Equal,
        Equal,
    );
    test("0.0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0-0.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("1.0", 10, 5, Nearest, Floor, "1.5566", Less, Equal);
    test("1.0-0.0i", 10, 5, Nearest, Floor, "1.5566", Less, Equal);
    test("-1.0", 10, 5, Nearest, Floor, "-1.5566", Greater, Equal);
    test(
        "-1.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.5566",
        Greater,
        Equal,
    );
    test("1.0i", 10, 5, Nearest, Floor, "0.75i", Equal, Less);
    test("-1.0i", 10, 5, Nearest, Floor, "-0.781i", Equal, Less);
    test(
        "-1.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.27197+1.06i",
        Less,
        Less,
    );
    test(
        "-1.0-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.27197-1.12i",
        Less,
        Less,
    );
    test("-2.0", 10, 5, Nearest, Floor, "2.1836", Less, Equal);
    test("-2.0-0.0i", 10, 5, Nearest, Floor, "2.1836", Less, Equal);
    test("-3.0-0.0i", 10, 5, Nearest, Floor, "0.1426", Greater, Equal);
    test(
        "-2.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.24341+1.12i",
        Less,
        Less,
    );
    test("2.0", 10, 5, Nearest, Floor, "-2.1836", Greater, Equal);
    test(
        "0.5-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "0.40381-0.594i",
        Less,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        Nearest,
        Floor,
        "9.984e-31-1.04e-30i",
        Greater,
        Less,
    );
    test("-0.5", 10, 5, Nearest, Floor, "-0.54590", Greater, Equal);
    test(
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0001874+0.969i",
        Less,
        Less,
    );
    test(
        "0.6+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "0.3213+0.812i",
        Less,
        Less,
    );
    test(
        "-0.4+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "-0.2183+0.719i",
        Greater,
        Less,
    );
    test(
        "-0.0+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "1.0i",
        Equal,
        Equal,
    );
    test(
        "0.0-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-1.0i",
        Equal,
        Equal,
    );
    test("-0.0+NaN*i", 10, 5, Nearest, Floor, "NaN*i", Equal, Equal);
    test(
        "-1.0-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-1.0i",
        Equal,
        Equal,
    );
    test("-0.0+2.0i", 10, 5, Nearest, Floor, "0.938i", Equal, Less);
    test("0.0-2.0i", 10, 5, Nearest, Floor, "-0.969i", Equal, Less);
    test(
        "NaN+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "1.0i",
        Equal,
        Equal,
    );
    test(
        "Infinity+2.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "2.0+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "1.0i",
        Equal,
        Equal,
    );
    test(
        "-2.0-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-1.0i",
        Equal,
        Equal,
    );
    test(
        "-0.5+0.25i",
        10,
        5,
        Nearest,
        Floor,
        "-0.50488+0.297i",
        Less,
        Less,
    );
    test("0.0", 10, 1, Exact, Exact, "0.0", Equal, Equal);
    test("NaN", 10, 1, Exact, Exact, "NaN", Equal, Equal);
    test(
        "Infinity-Infinity*i",
        10,
        1,
        Exact,
        Exact,
        "-1.0i",
        Equal,
        Equal,
    );
    test("-Infinity*i", 10, 1, Exact, Exact, "-1.0i", Equal, Equal);
    test("1.0+Infinity*i", 10, 1, Exact, Exact, "1.0i", Equal, Equal);
    test("NaN+2.0i", 10, 1, Exact, Exact, "NaN+NaN*i", Equal, Equal);
    test("2.0i", 10, 1, Exact, Floor, "0.50i", Equal, Less);
    test("2.0", 10, 1, Floor, Exact, "-2.19", Less, Equal);
}

#[test]
fn test_tan_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexBigExponentFloat::from_str(s).unwrap();
            let mut z_alt = x.clone();
            let (o_re_alt, o_im_alt) = z_alt.tan_prec_assign(prec_re, prec_im);
            for (z, o_re, o_im) in [
                x.tan_prec_ref(prec_re, prec_im),
                x.tan_prec(prec_re, prec_im),
                (z_alt, o_re_alt, o_im_alt),
            ] {
                assert!(z.is_valid());
                assert_eq!(z.to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("0.33333333-2.7182818i", 1, 1, "0.0039-1.0i", Less, Less);
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        "0.0039-0.9931648205985504636726797751523i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        "0.005348576962302173941068156102439-1.0i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        "0.005348578-0.99316482059855049i",
        Greater,
        Less,
    );
    test("NaN", 10, 5, "NaN", Equal, Equal);
    test("NaN-0.0i", 10, 5, "NaN", Equal, Equal);
    test("NaN+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", 10, 5, "1.0i", Equal, Equal);
    test("NaN-Infinity*i", 10, 5, "-1.0i", Equal, Equal);
    test("Infinity", 10, 5, "NaN", Equal, Equal);
    test("Infinity-0.0i", 10, 5, "NaN", Equal, Equal);
    test("Infinity-2.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity+Infinity*i", 10, 5, "1.0i", Equal, Equal);
    test("Infinity+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity", 10, 5, "NaN", Equal, Equal);
    test("-Infinity-0.0i", 10, 5, "NaN", Equal, Equal);
    test("-Infinity+1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity-Infinity*i", 10, 5, "-1.0i", Equal, Equal);
    test("0.0", 10, 5, "0.0", Equal, Equal);
    test("-0.0", 10, 5, "0.0", Equal, Equal);
    test("-0.0i", 10, 5, "0.0", Equal, Equal);
    test("-0.0-0.0i", 10, 5, "0.0", Equal, Equal);
    test("1.0", 10, 5, "1.5566", Less, Equal);
    test("1.0-0.0i", 10, 5, "1.5566", Less, Equal);
    test("-1.0", 10, 5, "-1.5566", Greater, Equal);
    test("-1.0-0.0i", 10, 5, "-1.5566", Greater, Equal);
    test("1.0i", 10, 5, "0.75i", Equal, Less);
    test("-1.0i", 10, 5, "-0.75i", Equal, Greater);
    test("-1.0+1.0i", 10, 5, "-0.27197+1.06i", Less, Less);
    test("-1.0-1.0i", 10, 5, "-0.27197-1.06i", Less, Greater);
    test("-2.0", 10, 5, "2.1836", Less, Equal);
    test("-2.0-0.0i", 10, 5, "2.1836", Less, Equal);
    test("-3.0-0.0i", 10, 5, "0.1426", Greater, Equal);
    test("-2.0+1.0i", 10, 5, "0.24341+1.19i", Less, Greater);
    test("2.0", 10, 5, "-2.1836", Greater, Equal);
    test("0.5-0.5i", 10, 5, "0.40381-0.562i", Less, Greater);
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        "9.984e-31-9.9e-31i",
        Greater,
        Greater,
    );
    test("-0.5", 10, 5, "-0.54590", Greater, Equal);
    test("3.0+4.0i", 10, 5, "-0.0001874+1.0i", Less, Greater);
    test("0.6+0.8i", 10, 5, "0.3213+0.812i", Less, Less);
    test("-0.4+0.8i", 10, 5, "-0.2183+0.719i", Greater, Less);
    test("-0.0+Infinity*i", 10, 5, "1.0i", Equal, Equal);
    test("0.0-Infinity*i", 10, 5, "-1.0i", Equal, Equal);
    test("-0.0+NaN*i", 10, 5, "NaN*i", Equal, Equal);
    test("-1.0-Infinity*i", 10, 5, "-1.0i", Equal, Equal);
    test("-0.0+2.0i", 10, 5, "0.969i", Equal, Greater);
    test("0.0-2.0i", 10, 5, "-0.969i", Equal, Less);
    test("NaN+Infinity*i", 10, 5, "1.0i", Equal, Equal);
    test("Infinity+2.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity-2.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("2.0+Infinity*i", 10, 5, "1.0i", Equal, Equal);
    test("-2.0-Infinity*i", 10, 5, "-1.0i", Equal, Equal);
    test("-0.5+0.25i", 10, 5, "-0.50488+0.31i", Less, Greater);
}

#[test]
#[should_panic]
fn tan_prec_round_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.tan_prec_round(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn tan_prec_round_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.tan_prec_round_ref(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn tan_prec_round_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.tan_prec_round_assign(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn tan_prec_round_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.tan_prec_round(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn tan_prec_round_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.tan_prec_round_ref(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn tan_prec_round_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.tan_prec_round_assign(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn tan_prec_round_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.tan_prec_round(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn tan_prec_round_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.tan_prec_round_ref(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn tan_prec_round_assign_fail_3() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.tan_prec_round_assign(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn tan_prec_round_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.tan_prec_round(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn tan_prec_round_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.tan_prec_round_ref(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn tan_prec_round_assign_fail_4() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.tan_prec_round_assign(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn tan_prec_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.tan_prec(0, 10);
}

#[test]
#[should_panic]
fn tan_prec_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.tan_prec_ref(0, 10);
}

#[test]
#[should_panic]
fn tan_prec_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.tan_prec_assign(0, 10);
}

#[test]
#[should_panic]
fn tan_prec_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.tan_prec(10, 0);
}

#[test]
#[should_panic]
fn tan_prec_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.tan_prec_ref(10, 0);
}

#[test]
#[should_panic]
fn tan_prec_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.tan_prec_assign(10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn tan_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) = x.tan_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().tan_prec_round(prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.tan_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    if !x.real.is_nan() && !x.imaginary.is_nan() {
        // - f(conj(x)) = conj(f(x))
        let (z_alt, o_re_alt, o_im_alt) = (&x)
            .conjugate()
            .tan_prec_round(prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
        // - f(-x) = -f(x)
        let (z_alt, o_re_alt, o_im_alt) = (-&x).tan_prec_round(prec_re, prec_im, -rm_re, -rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&-&z)
        );
        assert_eq!(o_re_alt, o_re.reverse());
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - tan(x) = -i tanh(ix)
    let ix = ComplexBigExponentFloat {
        real: -&x.imaginary,
        imaginary: x.real.clone(),
    };
    let (y, o_re_alt, o_im_alt) = ix.tanh_prec_round(prec_im, prec_re, -rm_im, rm_re);
    let z_alt = ComplexBigExponentFloat {
        real: y.imaginary,
        imaginary: -y.real,
    };
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_im_alt, o_re);
    assert_eq!(o_re_alt.reverse(), o_im);
    // - agrees with the functions of a `BigExponentFloat` on the axes
    if x.imaginary == 0u32 {
        let (y, o) = x.real.tan_prec_round_ref(prec_re, rm_re);
        assert_eq!(
            ComparableBigExponentFloatRef(&z.real),
            ComparableBigExponentFloatRef(&y)
        );
        assert_eq!(o_re, o);
    }
    if x.real == 0u32 {
        let (y, o) = x.imaginary.tanh_prec_round_ref(prec_im, rm_im);
        assert_eq!(
            ComparableBigExponentFloatRef(&z.imaginary),
            ComparableBigExponentFloatRef(&y)
        );
        assert_eq!(o_im, o);
    }
    if x.real.is_finite()
        && x.imaginary.is_finite()
        && big_exponent_float_exponent_is_small(&x.real)
        && big_exponent_float_exponent_is_small(&x.imaginary)
    {
        // - agrees with the function of a `GaussianRational`, except for the signs of zeros
        let q = GaussianRational::try_from(&x).unwrap();
        let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::tan_gaussian_rational_prec_round(
            q, prec_re, prec_im, rm_re, rm_im,
        );
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn tan_prec_round_properties() {
    complex_big_exponent_float_tanh_part_precs_and_rms_gen().test_properties(tan_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn tan_prec_helper((x, prec_re, prec_im): (ComplexBigExponentFloat, u64, u64)) {
    let (z, o_re, o_im) = x.tan_prec_ref(prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().tan_prec(prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.tan_prec_assign(prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = x.tan_prec_round_ref(prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn tan_prec_properties() {
    complex_big_exponent_float_part_precs_gen_var_2().test_properties(tan_prec_helper);
}

// Inputs for which a part of the result is extremely close to a number with few bits, and other
// values that need care.
#[test]
fn tan_extreme() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.tan_prec_round(5, 10, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_big_exponent_float",
            "({:#x}).tan_prec_round(5, 10, {rm_re}, {rm_im}) = ({z:#x}, {o_re:?}, {o_im:?})",
            ComplexBigExponentFloat::from_string_base(16, s).unwrap()
        );
        assert!(z.is_valid());
        assert_eq!(z.to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "f.8E-10000000000000000000001+1.008E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "f.8E-10000000000000000000001+1.008E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "f.8E-10000000000000000000001+2.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.0E-10000000000000000000000+1.ff8E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Down,
        Up,
        "f.8E-10000000000000000000001+2.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Up,
        Down,
        "1.0E-10000000000000000000000+1.ff8E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "2.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "2.0E-10000000000000000000000+1.008E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "2.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "2.2E-10000000000000000000000+1.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "2.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "2.0E-10000000000000000000000+1.008E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "2.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "2.2E-10000000000000000000000+1.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "2.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "2.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "2.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.fE-10000000000000000000000+3.01E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "2.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "2.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "2.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Down,
        Up,
        "1.fE-10000000000000000000000+3.01E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "2.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Up,
        Down,
        "2.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "2.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "2.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "3.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "2.eE-10000000000000000000000+2.01E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "3.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "3.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Down,
        Up,
        "2.eE-10000000000000000000000+2.01E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Up,
        Down,
        "3.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "3.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "3.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000-1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "f.8E-10000000000000000000001-1.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000-1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.0E-10000000000000000000000-1.008E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000-1.0E-10000000000000000000000i",
        Down,
        Up,
        "f.8E-10000000000000000000001-1.008E-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000-1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.0E-10000000000000000000000-1.0E-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000-1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-10000000000000000000000-1.0E-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "-1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "-1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "-1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "-f.8E-20000000000000000000001+f.fcE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "-1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "-f.8E-20000000000000000000001+1.0E-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "-1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "-1.0E-20000000000000000000000+f.fcE-10000000000000000000001i",
        Less,
        Less,
    );
    test(
        "-1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "-1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-20000000000000000000000i",
        Floor,
        Ceiling,
        "1.0E-10000000000000000000000+1.008E-20000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-20000000000000000000000i",
        Ceiling,
        Floor,
        "1.1E-10000000000000000000000+1.0E-20000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-20000000000000000000000i",
        Down,
        Up,
        "1.0E-10000000000000000000000+1.008E-20000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-20000000000000000000000i",
        Up,
        Down,
        "1.1E-10000000000000000000000+1.0E-20000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-20000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-10000000000000000000000+1.0E-20000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.8+3.6dE-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.9+3.6cE-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.8+3.6dE-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.9+3.6cE-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.9+3.6dE-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Floor,
        Ceiling,
        "6.8E-10000000000000000000001+0.c3i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Ceiling,
        Floor,
        "6.cE-10000000000000000000001+0.c2ci",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Down,
        Up,
        "6.8E-10000000000000000000001+0.c3i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Up,
        Down,
        "6.cE-10000000000000000000001+0.c2ci",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Nearest,
        Nearest,
        "6.cE-10000000000000000000001+0.c3i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000",
        Floor,
        Ceiling,
        "1.0E-10000000000000000000000",
        Less,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000",
        Ceiling,
        Floor,
        "1.1E-10000000000000000000000",
        Greater,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000",
        Down,
        Up,
        "1.0E-10000000000000000000000",
        Less,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000",
        Up,
        Down,
        "1.1E-10000000000000000000000",
        Greater,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000",
        Nearest,
        Nearest,
        "1.0E-10000000000000000000000",
        Less,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.0E-10000000000000000000000i",
        Equal,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "f.fcE-10000000000000000000001i",
        Equal,
        Less,
    );
    test(
        "1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.0E-10000000000000000000000i",
        Equal,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000i",
        Up,
        Down,
        "f.fcE-10000000000000000000001i",
        Equal,
        Less,
    );
    test(
        "1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-10000000000000000000000i",
        Equal,
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000-0.8i",
        Floor,
        Ceiling,
        "-d.0E-10000000000000000000001-0.764i",
        Less,
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000-0.8i",
        Ceiling,
        Floor,
        "-c.8E-10000000000000000000001-0.766i",
        Greater,
        Less,
    );
    test(
        "-1.0E-10000000000000000000000-0.8i",
        Down,
        Up,
        "-c.8E-10000000000000000000001-0.766i",
        Greater,
        Less,
    );
    test(
        "-1.0E-10000000000000000000000-0.8i",
        Up,
        Down,
        "-d.0E-10000000000000000000001-0.764i",
        Less,
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000-0.8i",
        Nearest,
        Nearest,
        "-c.8E-10000000000000000000001-0.764i",
        Greater,
        Greater,
    );
    test(
        "0.00001+0.00001i",
        Floor,
        Ceiling,
        "f.8E-6+0.00001008i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.00001i",
        Ceiling,
        Floor,
        "0.00001+0.00001i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.00001i",
        Down,
        Up,
        "f.8E-6+0.00001008i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.00001i",
        Up,
        Down,
        "0.00001+0.00001i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.00001i",
        Nearest,
        Nearest,
        "0.00001+0.00001i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.000010000000001i",
        Floor,
        Ceiling,
        "f.8E-6+0.00001008i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.000010000000001i",
        Ceiling,
        Floor,
        "0.00001+0.00001i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.000010000000001i",
        Down,
        Up,
        "f.8E-6+0.00001008i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.000010000000001i",
        Up,
        Down,
        "0.00001+0.00001i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.000010000000001i",
        Nearest,
        Nearest,
        "0.00001+0.00001i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.0000100000000000000000000001i",
        Floor,
        Ceiling,
        "f.8E-6+0.00001008i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.0000100000000000000000000001i",
        Ceiling,
        Floor,
        "0.00001+0.00001i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.0000100000000000000000000001i",
        Down,
        Up,
        "f.8E-6+0.00001008i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.0000100000000000000000000001i",
        Up,
        Down,
        "0.00001+0.00001i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.0000100000000000000000000001i",
        Nearest,
        Nearest,
        "0.00001+0.00001i",
        Greater,
        Less,
    );
    test(
        "-5.0E-10+3.0E-10i",
        Floor,
        Ceiling,
        "-5.0E-10+3.01E-10i",
        Less,
        Greater,
    );
    test(
        "-5.0E-10+3.0E-10i",
        Ceiling,
        Floor,
        "-4.cE-10+3.0E-10i",
        Greater,
        Less,
    );
    test(
        "-5.0E-10+3.0E-10i",
        Down,
        Up,
        "-4.cE-10+3.01E-10i",
        Greater,
        Greater,
    );
    test(
        "-5.0E-10+3.0E-10i",
        Up,
        Down,
        "-5.0E-10+3.0E-10i",
        Less,
        Less,
    );
    test(
        "-5.0E-10+3.0E-10i",
        Nearest,
        Nearest,
        "-5.0E-10+3.0E-10i",
        Less,
        Less,
    );
    test(
        "0.00002+0.00001i",
        Floor,
        Ceiling,
        "0.00002+0.00001008i",
        Less,
        Greater,
    );
    test(
        "0.00002+0.00001i",
        Ceiling,
        Floor,
        "0.000022+0.00001i",
        Greater,
        Less,
    );
    test(
        "0.00002+0.00001i",
        Down,
        Up,
        "0.00002+0.00001008i",
        Less,
        Greater,
    );
    test(
        "0.00002+0.00001i",
        Up,
        Down,
        "0.000022+0.00001i",
        Greater,
        Less,
    );
    test(
        "0.00002+0.00001i",
        Nearest,
        Nearest,
        "0.00002+0.00001i",
        Less,
        Less,
    );
    test("1.0+1.0i", Floor, Ceiling, "0.44+1.158i", Less, Greater);
    test("1.0+1.0i", Ceiling, Floor, "0.48+1.15i", Greater, Less);
    test("1.0+1.0i", Down, Up, "0.44+1.158i", Less, Greater);
    test("1.0+1.0i", Up, Down, "0.48+1.15i", Greater, Less);
    test("1.0+1.0i", Nearest, Nearest, "0.44+1.158i", Less, Greater);
    test("1.0", Floor, Ceiling, "1.8", Less, Equal);
    test("1.0", Ceiling, Floor, "1.9", Greater, Equal);
    test("1.0", Down, Up, "1.8", Less, Equal);
    test("1.0", Up, Down, "1.9", Greater, Equal);
    test("1.0", Nearest, Nearest, "1.9", Greater, Equal);
    test("1.8i", Floor, Ceiling, "0.e7ci", Equal, Greater);
    test("1.8i", Ceiling, Floor, "0.e78i", Equal, Less);
    test("1.8i", Down, Up, "0.e7ci", Equal, Greater);
    test("1.8i", Up, Down, "0.e78i", Equal, Less);
    test("1.8i", Nearest, Nearest, "0.e7ci", Equal, Greater);
    test("3.0+4.0i", Floor, Ceiling, "-0.000c8+1.0i", Less, Greater);
    test("3.0+4.0i", Ceiling, Floor, "-0.000c+0.ffci", Greater, Less);
    test("3.0+4.0i", Down, Up, "-0.000c+1.0i", Greater, Greater);
    test("3.0+4.0i", Up, Down, "-0.000c8+0.ffci", Less, Less);
    test("3.0+4.0i", Nearest, Nearest, "-0.000c8+0.ffci", Less, Less);
    test(
        "1.0+1.0E+6i",
        Floor,
        Ceiling,
        "1.2E-12102203+1.008i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E+6i",
        Ceiling,
        Floor,
        "1.3E-12102203+1.0i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E+6i",
        Down,
        Up,
        "1.2E-12102203+1.008i",
        Less,
        Greater,
    );
    test("1.0+1.0E+6i", Up, Down, "1.3E-12102203+1.0i", Greater, Less);
    test(
        "1.0+1.0E+6i",
        Nearest,
        Nearest,
        "1.3E-12102203+1.0i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000-1.0E+30i",
        Floor,
        Ceiling,
        "e.8E-958835318864847042473377629465025855-0.ffci",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000-1.0E+30i",
        Ceiling,
        Floor,
        "f.0E-958835318864847042473377629465025855-1.0i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000-1.0E+30i",
        Down,
        Up,
        "e.8E-958835318864847042473377629465025855-1.0i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000-1.0E+30i",
        Up,
        Down,
        "f.0E-958835318864847042473377629465025855-0.ffci",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000-1.0E+30i",
        Nearest,
        Nearest,
        "e.8E-958835318864847042473377629465025855-1.0i",
        Less,
        Less,
    );
    test(
        "-1.0E-10000000000000000000000+0.8i",
        Floor,
        Ceiling,
        "-d.0E-10000000000000000000001+0.766i",
        Less,
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000+0.8i",
        Ceiling,
        Floor,
        "-c.8E-10000000000000000000001+0.764i",
        Greater,
        Less,
    );
    test(
        "-1.0E-10000000000000000000000+0.8i",
        Down,
        Up,
        "-c.8E-10000000000000000000001+0.766i",
        Greater,
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000+0.8i",
        Up,
        Down,
        "-d.0E-10000000000000000000001+0.764i",
        Less,
        Less,
    );
    test(
        "-1.0E-10000000000000000000000+0.8i",
        Nearest,
        Nearest,
        "-c.8E-10000000000000000000001+0.764i",
        Greater,
        Less,
    );
    test(
        "1.0+100.0i",
        Floor,
        Ceiling,
        "4.8E-185+1.008i",
        Less,
        Greater,
    );
    test("1.0+100.0i", Ceiling, Floor, "4.cE-185+1.0i", Greater, Less);
    test("1.0+100.0i", Down, Up, "4.8E-185+1.008i", Less, Greater);
    test("1.0+100.0i", Up, Down, "4.cE-185+1.0i", Greater, Less);
    test("1.0+100.0i", Nearest, Nearest, "4.8E-185+1.0i", Less, Less);
    test("0.8+100.0i", Floor, Ceiling, "4.4E-185+1.0i", Less, Greater);
    test(
        "0.8+100.0i",
        Ceiling,
        Floor,
        "4.8E-185+0.ffci",
        Greater,
        Less,
    );
    test("0.8+100.0i", Down, Up, "4.4E-185+1.0i", Less, Greater);
    test("0.8+100.0i", Up, Down, "4.8E-185+0.ffci", Greater, Less);
    test(
        "0.8+100.0i",
        Nearest,
        Nearest,
        "4.4E-185+1.0i",
        Less,
        Greater,
    );
    test(
        "2.0+100.0i",
        Floor,
        Ceiling,
        "-3.eE-185+1.008i",
        Less,
        Greater,
    );
    test(
        "2.0+100.0i",
        Ceiling,
        Floor,
        "-3.cE-185+1.0i",
        Greater,
        Less,
    );
    test("2.0+100.0i", Down, Up, "-3.cE-185+1.008i", Greater, Greater);
    test("2.0+100.0i", Up, Down, "-3.eE-185+1.0i", Less, Less);
    test("2.0+100.0i", Nearest, Nearest, "-3.eE-185+1.0i", Less, Less);
    test(
        "3.0+100.0i",
        Floor,
        Ceiling,
        "-1.7E-185+1.0i",
        Less,
        Greater,
    );
    test(
        "3.0+100.0i",
        Ceiling,
        Floor,
        "-1.6E-185+0.ffci",
        Greater,
        Less,
    );
    test("3.0+100.0i", Down, Up, "-1.6E-185+1.0i", Greater, Greater);
    test("3.0+100.0i", Up, Down, "-1.7E-185+0.ffci", Less, Less);
    test(
        "3.0+100.0i",
        Nearest,
        Nearest,
        "-1.7E-185+1.0i",
        Less,
        Greater,
    );
    test("1.0-100.0i", Floor, Ceiling, "4.8E-185-1.0i", Less, Greater);
    test(
        "1.0-100.0i",
        Ceiling,
        Floor,
        "4.cE-185-1.008i",
        Greater,
        Less,
    );
    test("1.0-100.0i", Down, Up, "4.8E-185-1.008i", Less, Less);
    test("1.0-100.0i", Up, Down, "4.cE-185-1.0i", Greater, Greater);
    test(
        "1.0-100.0i",
        Nearest,
        Nearest,
        "4.8E-185-1.0i",
        Less,
        Greater,
    );
    test(
        "c.90fdaa22+100.0i",
        Floor,
        Ceiling,
        "-e.8E-194+1.0i",
        Less,
        Greater,
    );
    test(
        "c.90fdaa22+100.0i",
        Ceiling,
        Floor,
        "-e.0E-194+0.ffci",
        Greater,
        Less,
    );
    test(
        "c.90fdaa22+100.0i",
        Down,
        Up,
        "-e.0E-194+1.0i",
        Greater,
        Greater,
    );
    test(
        "c.90fdaa22+100.0i",
        Up,
        Down,
        "-e.8E-194+0.ffci",
        Less,
        Less,
    );
    test(
        "c.90fdaa22+100.0i",
        Nearest,
        Nearest,
        "-e.8E-194+1.0i",
        Less,
        Greater,
    );
    test(
        "1.921fb54442d18469898cc517+1.0i",
        Floor,
        Ceiling,
        "1.3E-26+1.508i",
        Less,
        Greater,
    );
    test(
        "1.921fb54442d18469898cc517+1.0i",
        Ceiling,
        Floor,
        "1.4E-26+1.5i",
        Greater,
        Less,
    );
    test(
        "1.921fb54442d18469898cc517+1.0i",
        Down,
        Up,
        "1.3E-26+1.508i",
        Less,
        Greater,
    );
    test(
        "1.921fb54442d18469898cc517+1.0i",
        Up,
        Down,
        "1.4E-26+1.5i",
        Greater,
        Less,
    );
    test(
        "1.921fb54442d18469898cc517+1.0i",
        Nearest,
        Nearest,
        "1.4E-26+1.5i",
        Greater,
        Less,
    );
    test(
        "1.921fb54442d18469898cc517+0.01i",
        Floor,
        Ceiling,
        "1.bE-22+100.8i",
        Less,
        Greater,
    );
    test(
        "1.921fb54442d18469898cc517+0.01i",
        Ceiling,
        Floor,
        "1.cE-22+1.0E+2i",
        Greater,
        Less,
    );
    test(
        "1.921fb54442d18469898cc517+0.01i",
        Down,
        Up,
        "1.bE-22+100.8i",
        Less,
        Greater,
    );
    test(
        "1.921fb54442d18469898cc517+0.01i",
        Up,
        Down,
        "1.cE-22+1.0E+2i",
        Greater,
        Less,
    );
    test(
        "1.921fb54442d18469898cc517+0.01i",
        Nearest,
        Nearest,
        "1.cE-22+1.0E+2i",
        Greater,
        Less,
    );
    test(
        "-1.921fb54442d18469898cc517+0.0000000001i",
        Floor,
        Ceiling,
        "-1.cE-6+1.008E+10i",
        Less,
        Greater,
    );
    test(
        "-1.921fb54442d18469898cc517+0.0000000001i",
        Ceiling,
        Floor,
        "-1.bE-6+1.0E+10i",
        Greater,
        Less,
    );
    test(
        "-1.921fb54442d18469898cc517+0.0000000001i",
        Down,
        Up,
        "-1.bE-6+1.008E+10i",
        Greater,
        Greater,
    );
    test(
        "-1.921fb54442d18469898cc517+0.0000000001i",
        Up,
        Down,
        "-1.cE-6+1.0E+10i",
        Less,
        Less,
    );
    test(
        "-1.921fb54442d18469898cc517+0.0000000001i",
        Nearest,
        Nearest,
        "-1.cE-6+1.0E+10i",
        Less,
        Less,
    );
    test(
        "c.90fdaa22168c234c4c6628b8+0.0000000001i",
        Floor,
        Ceiling,
        "-e.0E-26+1.0E-10i",
        Less,
        Greater,
    );
    test(
        "c.90fdaa22168c234c4c6628b8+0.0000000001i",
        Ceiling,
        Floor,
        "-d.8E-26+f.fcE-11i",
        Greater,
        Less,
    );
    test(
        "c.90fdaa22168c234c4c6628b8+0.0000000001i",
        Down,
        Up,
        "-d.8E-26+1.0E-10i",
        Greater,
        Greater,
    );
    test(
        "c.90fdaa22168c234c4c6628b8+0.0000000001i",
        Up,
        Down,
        "-e.0E-26+f.fcE-11i",
        Less,
        Less,
    );
    test(
        "c.90fdaa22168c234c4c6628b8+0.0000000001i",
        Nearest,
        Nearest,
        "-e.0E-26+1.0E-10i",
        Less,
        Greater,
    );
}
