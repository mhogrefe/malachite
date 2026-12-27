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
use malachite_float::big_exponent_float::ComparableBigExponentFloatRef;
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::big_exponent_float::big_exponent_float_exponent_is_small;
use malachite_float::test_util::generators::{
    complex_big_exponent_float_cosh_part_precs_and_rms_gen,
    complex_big_exponent_float_part_precs_gen_var_2,
};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_cosh_prec_round() {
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
        let (o_re_alt, o_im_alt) = z_alt.cosh_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.cosh_prec_round_ref(prec_re, prec_im, rm_re, rm_im),
            x.cosh_prec_round(prec_re, prec_im, rm_re, rm_im),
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
        "-1.0-0.12i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Ceiling,
        Floor,
        "-0.50-0.25i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Down,
        Up,
        "-0.50-0.25i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Up,
        Down,
        "-1.0-0.12i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Nearest,
        Nearest,
        "-1.0-0.12i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Floor,
        Ceiling,
        "-1.0-0.1394769132356909573156234834836i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Ceiling,
        Floor,
        "-0.50-0.13947691323569095731562348348383i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Down,
        Up,
        "-0.50-0.13947691323569095731562348348383i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Up,
        Down,
        "-1.0-0.1394769132356909573156234834836i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Nearest,
        Nearest,
        "-1.0-0.13947691323569095731562348348383i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Floor,
        Ceiling,
        "-0.96285652686198329973644265790952-0.12i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Ceiling,
        Floor,
        "-0.962856526861983299736442657909-0.25i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Down,
        Up,
        "-0.962856526861983299736442657909-0.25i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Up,
        Down,
        "-0.96285652686198329973644265790952-0.12i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Nearest,
        Nearest,
        "-0.96285652686198329973644265790952-0.12i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Floor,
        Ceiling,
        "-0.96285725-0.13947691323569095i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Ceiling,
        Floor,
        "-0.9628563-0.13947691323569097i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Down,
        Up,
        "-0.9628563-0.13947691323569097i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Up,
        Down,
        "-0.96285725-0.13947691323569095i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Nearest,
        Nearest,
        "-0.9628563-0.13947691323569095i",
        Greater,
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
        "-Infinity-Infinity*i",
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
    test("-Infinity", 10, 5, Nearest, Floor, "Infinity", Equal, Equal);
    test(
        "-Infinity-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity",
        Equal,
        Equal,
    );
    test(
        "-Infinity+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test("0.0", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-0.0", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-0.0i", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-0.0-0.0i", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("1.0", 10, 5, Nearest, Floor, "1.543", Less, Equal);
    test("1.0-0.0i", 10, 5, Nearest, Floor, "1.543", Less, Equal);
    test("-1.0", 10, 5, Nearest, Floor, "1.543", Less, Equal);
    test("-1.0-0.0i", 10, 5, Nearest, Floor, "1.543", Less, Equal);
    test("1.0i", 10, 5, Nearest, Floor, "0.54004", Less, Equal);
    test("-1.0i", 10, 5, Nearest, Floor, "0.54004", Less, Equal);
    test(
        "-1.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.8340-1.0i",
        Greater,
        Less,
    );
    test(
        "-1.0-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.8340+0.969i",
        Greater,
        Less,
    );
    test("-2.0", 10, 5, Nearest, Floor, "3.7617", Less, Equal);
    test("-2.0-0.0i", 10, 5, Nearest, Floor, "3.7617", Less, Equal);
    test("-3.0-0.0i", 10, 5, Nearest, Floor, "10.06", Less, Equal);
    test(
        "-2.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "2.031-3.12i",
        Less,
        Less,
    );
    test("2.0", 10, 5, Nearest, Floor, "3.7617", Less, Equal);
    test(
        "0.5-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "0.98926-0.25i",
        Less,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        Nearest,
        Floor,
        "1.0-1.01e-60i",
        Greater,
        Less,
    );
    test("-0.5", 10, 5, Nearest, Floor, "1.1270", Less, Equal);
    test(
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "-6.578-7.75i",
        Greater,
        Less,
    );
    test(
        "0.6+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "0.8262+0.469i",
        Less,
        Less,
    );
    test(
        "-0.4+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "0.74512-0.31i",
        Less,
        Less,
    );
    test(
        "-0.0+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN",
        Equal,
        Equal,
    );
    test("0.0-Infinity*i", 10, 5, Nearest, Floor, "NaN", Equal, Equal);
    test("-0.0+NaN*i", 10, 5, Nearest, Floor, "NaN", Equal, Equal);
    test(
        "-1.0-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-0.0+2.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.4160",
        Greater,
        Equal,
    );
    test("0.0-2.0i", 10, 5, Nearest, Floor, "-0.4160", Greater, Equal);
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
        "Infinity+2.0i",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity+Infinity*i",
        Equal,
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
        "-0.5+0.25i",
        10,
        5,
        Nearest,
        Floor,
        "1.0918-0.133i",
        Less,
        Less,
    );
    test("0.0", 10, 1, Exact, Exact, "1.0", Equal, Equal);
    test("Infinity", 10, 1, Exact, Exact, "Infinity", Equal, Equal);
    test("NaN", 10, 1, Exact, Exact, "NaN", Equal, Equal);
    test(
        "-Infinity+1.0i",
        10,
        1,
        Exact,
        Exact,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity-Infinity*i",
        10,
        1,
        Exact,
        Exact,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test("2.0+NaN*i", 10, 1, Exact, Exact, "NaN+NaN*i", Equal, Equal);
    test("2.0", 10, 1, Floor, Exact, "3.7617", Less, Equal);
    test("2.0i", 10, 1, Floor, Exact, "-0.41650", Less, Equal);
}

#[test]
fn test_cosh_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexBigExponentFloat::from_str(s).unwrap();
            let mut z_alt = x.clone();
            let (o_re_alt, o_im_alt) = z_alt.cosh_prec_assign(prec_re, prec_im);
            for (z, o_re, o_im) in [
                x.cosh_prec_ref(prec_re, prec_im),
                x.cosh_prec(prec_re, prec_im),
                (z_alt, o_re_alt, o_im_alt),
            ] {
                assert!(z.is_valid());
                assert_eq!(z.to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("0.33333333-2.7182818i", 1, 1, "-1.0-0.12i", Less, Greater);
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        "-1.0-0.13947691323569095731562348348383i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        "-0.96285652686198329973644265790952-0.12i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        "-0.9628563-0.13947691323569095i",
        Greater,
        Greater,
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
    test("Infinity-2.0i", 10, 5, "-Infinity-Infinity*i", Equal, Equal);
    test("Infinity+Infinity*i", 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("Infinity+NaN*i", 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("-Infinity", 10, 5, "Infinity", Equal, Equal);
    test("-Infinity-0.0i", 10, 5, "Infinity", Equal, Equal);
    test("-Infinity+1.0i", 10, 5, "Infinity-Infinity*i", Equal, Equal);
    test(
        "-Infinity-Infinity*i",
        10,
        5,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test("0.0", 10, 5, "1.0", Equal, Equal);
    test("-0.0", 10, 5, "1.0", Equal, Equal);
    test("-0.0i", 10, 5, "1.0", Equal, Equal);
    test("-0.0-0.0i", 10, 5, "1.0", Equal, Equal);
    test("1.0", 10, 5, "1.543", Less, Equal);
    test("1.0-0.0i", 10, 5, "1.543", Less, Equal);
    test("-1.0", 10, 5, "1.543", Less, Equal);
    test("-1.0-0.0i", 10, 5, "1.543", Less, Equal);
    test("1.0i", 10, 5, "0.54004", Less, Equal);
    test("-1.0i", 10, 5, "0.54004", Less, Equal);
    test("-1.0+1.0i", 10, 5, "0.8340-1.0i", Greater, Less);
    test("-1.0-1.0i", 10, 5, "0.8340+1.0i", Greater, Greater);
    test("-2.0", 10, 5, "3.7617", Less, Equal);
    test("-2.0-0.0i", 10, 5, "3.7617", Less, Equal);
    test("-3.0-0.0i", 10, 5, "10.06", Less, Equal);
    test("-2.0+1.0i", 10, 5, "2.031-3.0i", Less, Greater);
    test("2.0", 10, 5, "3.7617", Less, Equal);
    test("0.5-0.5i", 10, 5, "0.98926-0.25i", Less, Less);
    test("1.0e-30-1.0e-30i", 10, 5, "1.0-1.01e-60i", Greater, Less);
    test("-0.5", 10, 5, "1.1270", Less, Equal);
    test("3.0+4.0i", 10, 5, "-6.578-7.50i", Greater, Greater);
    test("0.6+0.8i", 10, 5, "0.8262+0.484i", Less, Greater);
    test("-0.4+0.8i", 10, 5, "0.74512-0.297i", Less, Greater);
    test("-0.0+Infinity*i", 10, 5, "NaN", Equal, Equal);
    test("0.0-Infinity*i", 10, 5, "NaN", Equal, Equal);
    test("-0.0+NaN*i", 10, 5, "NaN", Equal, Equal);
    test("-1.0-Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-0.0+2.0i", 10, 5, "-0.4160", Greater, Equal);
    test("0.0-2.0i", 10, 5, "-0.4160", Greater, Equal);
    test("NaN+Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity+2.0i", 10, 5, "-Infinity+Infinity*i", Equal, Equal);
    test(
        "-Infinity-2.0i",
        10,
        5,
        "-Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test("2.0+Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-2.0-Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-0.5+0.25i", 10, 5, "1.0918-0.133i", Less, Less);
}

#[test]
#[should_panic]
fn cosh_prec_round_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cosh_prec_round(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn cosh_prec_round_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cosh_prec_round_ref(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn cosh_prec_round_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cosh_prec_round_assign(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn cosh_prec_round_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cosh_prec_round(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn cosh_prec_round_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cosh_prec_round_ref(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn cosh_prec_round_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cosh_prec_round_assign(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn cosh_prec_round_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cosh_prec_round(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn cosh_prec_round_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cosh_prec_round_ref(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn cosh_prec_round_assign_fail_3() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cosh_prec_round_assign(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn cosh_prec_round_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cosh_prec_round(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn cosh_prec_round_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cosh_prec_round_ref(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn cosh_prec_round_assign_fail_4() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cosh_prec_round_assign(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn cosh_prec_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cosh_prec(0, 10);
}

#[test]
#[should_panic]
fn cosh_prec_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cosh_prec_ref(0, 10);
}

#[test]
#[should_panic]
fn cosh_prec_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cosh_prec_assign(0, 10);
}

#[test]
#[should_panic]
fn cosh_prec_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cosh_prec(10, 0);
}

#[test]
#[should_panic]
fn cosh_prec_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cosh_prec_ref(10, 0);
}

#[test]
#[should_panic]
fn cosh_prec_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cosh_prec_assign(10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn cosh_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) = x.cosh_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().cosh_prec_round(prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.cosh_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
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
            .cosh_prec_round(prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
        // - f(-x) = f(x)
        let (z_alt, o_re_alt, o_im_alt) = (-&x).cosh_prec_round(prec_re, prec_im, rm_re, rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - agrees with the functions of a `BigExponentFloat` on the axes
    if x.imaginary == 0u32 {
        let (y, o) = x.real.cosh_prec_round_ref(prec_re, rm_re);
        assert_eq!(
            ComparableBigExponentFloatRef(&z.real),
            ComparableBigExponentFloatRef(&y)
        );
        assert_eq!(o_re, o);
    }
    if x.real == 0u32 {
        let (y, o) = x.imaginary.cos_prec_round_ref(prec_re, rm_re);
        assert_eq!(
            ComparableBigExponentFloatRef(&z.real),
            ComparableBigExponentFloatRef(&y)
        );
        assert_eq!(o_re, o);
    }
    if x.real.is_finite()
        && x.imaginary.is_finite()
        && big_exponent_float_exponent_is_small(&x.real)
        && big_exponent_float_exponent_is_small(&x.imaginary)
    {
        // - agrees with the function of a `GaussianRational`, except for the signs of zeros
        let q = GaussianRational::try_from(&x).unwrap();
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::cosh_gaussian_rational_prec_round(
                q, prec_re, prec_im, rm_re, rm_im,
            );
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn cosh_prec_round_properties() {
    complex_big_exponent_float_cosh_part_precs_and_rms_gen()
        .test_properties(cosh_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn cosh_prec_helper((x, prec_re, prec_im): (ComplexBigExponentFloat, u64, u64)) {
    let (z, o_re, o_im) = x.cosh_prec_ref(prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().cosh_prec(prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.cosh_prec_assign(prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = x.cosh_prec_round_ref(prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn cosh_prec_properties() {
    complex_big_exponent_float_part_precs_gen_var_2().test_properties(cosh_prec_helper);
}

// Inputs for which a part of the result is extremely close to a number with few bits, and other
// values that need care.
#[test]
fn cosh_extreme() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.cosh_prec_round(5, 10, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_big_exponent_float",
            "({:#x}).cosh_prec_round(5, 10, {rm_re}, {rm_im}) = ({z:#x}, {o_re:?}, {o_im:?})",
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
        "0.f8+1.0E-20000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.0+f.fcE-20000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "0.f8+1.0E-20000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.0+f.fcE-20000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0+1.0E-20000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "2.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.0+2.01E-20000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "2.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.1+2.0E-20000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "2.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.0+2.01E-20000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "2.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.1+2.0E-20000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "2.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0+2.0E-20000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.f8+2.0E-20000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.0+1.ff8E-20000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Down,
        Up,
        "0.f8+2.0E-20000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Up,
        Down,
        "1.0+1.ff8E-20000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0+2.0E-20000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.0+6.02E-20000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.1+6.0E-20000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "3.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Down,
        Up,
        "1.0+6.02E-20000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Up,
        Down,
        "1.1+6.0E-20000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "3.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0+6.0E-20000000000000000000000i",
        Less,
        Less,
    );
    test(
        "2.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.f8+6.0E-20000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "2.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.0+5.feE-20000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "2.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Down,
        Up,
        "0.f8+6.0E-20000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "2.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Up,
        Down,
        "1.0+5.feE-20000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "2.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0+6.0E-20000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.f8-f.fcE-20000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.0-1.0E-20000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "0.f8-1.0E-20000000000000000000000i",
        Less,
        Less,
    );
    test(
        "-1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.0-f.fcE-20000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0-1.0E-20000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000-1.0E-20000000000000000000000i",
        Floor,
        Ceiling,
        "1.0-1.0E-30000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000-1.0E-20000000000000000000000i",
        Ceiling,
        Floor,
        "1.1-1.008E-30000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000-1.0E-20000000000000000000000i",
        Down,
        Up,
        "1.0-1.008E-30000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000-1.0E-20000000000000000000000i",
        Up,
        Down,
        "1.1-1.0E-30000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000-1.0E-20000000000000000000000i",
        Nearest,
        Nearest,
        "1.0-1.0E-30000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.f8+1.0E-30000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.0+f.fcE-30000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "0.f8+1.0E-30000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.0+f.fcE-30000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0+1.0E-30000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Floor,
        Ceiling,
        "0.88+d.78E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Ceiling,
        Floor,
        "0.9+d.74E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Down,
        Up,
        "0.88+d.78E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Up,
        Down,
        "0.9+d.74E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Nearest,
        Nearest,
        "0.88+d.78E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.8+1.2dE-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.9+1.2c8E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.8+1.2dE-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.9+1.2c8E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.9+1.2dE-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.f8",
        Less,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.0",
        Greater,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000i",
        Down,
        Up,
        "0.f8",
        Less,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.0",
        Greater,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0",
        Greater,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000",
        Floor,
        Ceiling,
        "1.0",
        Less,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000",
        Ceiling,
        Floor,
        "1.1",
        Greater,
        Equal,
    );
    test("1.0E-10000000000000000000000", Down, Up, "1.0", Less, Equal);
    test(
        "1.0E-10000000000000000000000",
        Up,
        Down,
        "1.1",
        Greater,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000",
        Nearest,
        Nearest,
        "1.0",
        Less,
        Equal,
    );
    test(
        "-0.8-1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.2+8.58E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "-0.8-1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.3+8.54E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "-0.8-1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.2+8.58E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "-0.8-1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.3+8.54E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "-0.8-1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.2+8.58E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.00001i",
        Floor,
        Ceiling,
        "0.f8+1.0E-10i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.00001i",
        Ceiling,
        Floor,
        "1.0+f.fcE-11i",
        Greater,
        Less,
    );
    test("0.00001+0.00001i", Down, Up, "0.f8+1.0E-10i", Less, Greater);
    test("0.00001+0.00001i", Up, Down, "1.0+f.fcE-11i", Greater, Less);
    test(
        "0.00001+0.00001i",
        Nearest,
        Nearest,
        "1.0+1.0E-10i",
        Greater,
        Greater,
    );
    test(
        "0.000010000000001+0.00001i",
        Floor,
        Ceiling,
        "1.0+1.008E-10i",
        Less,
        Greater,
    );
    test(
        "0.000010000000001+0.00001i",
        Ceiling,
        Floor,
        "1.1+1.0E-10i",
        Greater,
        Less,
    );
    test(
        "0.000010000000001+0.00001i",
        Down,
        Up,
        "1.0+1.008E-10i",
        Less,
        Greater,
    );
    test(
        "0.000010000000001+0.00001i",
        Up,
        Down,
        "1.1+1.0E-10i",
        Greater,
        Less,
    );
    test(
        "0.000010000000001+0.00001i",
        Nearest,
        Nearest,
        "1.0+1.0E-10i",
        Less,
        Less,
    );
    test(
        "0.0000100000000000000000000001+0.00001i",
        Floor,
        Ceiling,
        "0.f8+1.0E-10i",
        Less,
        Greater,
    );
    test(
        "0.0000100000000000000000000001+0.00001i",
        Ceiling,
        Floor,
        "1.0+f.fcE-11i",
        Greater,
        Less,
    );
    test(
        "0.0000100000000000000000000001+0.00001i",
        Down,
        Up,
        "0.f8+1.0E-10i",
        Less,
        Greater,
    );
    test(
        "0.0000100000000000000000000001+0.00001i",
        Up,
        Down,
        "1.0+f.fcE-11i",
        Greater,
        Less,
    );
    test(
        "0.0000100000000000000000000001+0.00001i",
        Nearest,
        Nearest,
        "1.0+1.0E-10i",
        Greater,
        Greater,
    );
    test(
        "3.0E-10-5.0E-10i",
        Floor,
        Ceiling,
        "0.f8-e.fcE-20i",
        Less,
        Greater,
    );
    test(
        "3.0E-10-5.0E-10i",
        Ceiling,
        Floor,
        "1.0-f.0E-20i",
        Greater,
        Less,
    );
    test("3.0E-10-5.0E-10i", Down, Up, "0.f8-f.0E-20i", Less, Less);
    test(
        "3.0E-10-5.0E-10i",
        Up,
        Down,
        "1.0-e.fcE-20i",
        Greater,
        Greater,
    );
    test(
        "3.0E-10-5.0E-10i",
        Nearest,
        Nearest,
        "1.0-f.0E-20i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.00002i",
        Floor,
        Ceiling,
        "0.f8+2.0E-10i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.00002i",
        Ceiling,
        Floor,
        "1.0+1.ff8E-10i",
        Greater,
        Less,
    );
    test("0.00001+0.00002i", Down, Up, "0.f8+2.0E-10i", Less, Greater);
    test(
        "0.00001+0.00002i",
        Up,
        Down,
        "1.0+1.ff8E-10i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.00002i",
        Nearest,
        Nearest,
        "1.0+2.0E-10i",
        Greater,
        Greater,
    );
    test("1.0+1.0i", Floor, Ceiling, "0.d+0.fd4i", Less, Greater);
    test("1.0+1.0i", Ceiling, Floor, "0.d8+0.fdi", Greater, Less);
    test("1.0+1.0i", Down, Up, "0.d+0.fd4i", Less, Greater);
    test("1.0+1.0i", Up, Down, "0.d8+0.fdi", Greater, Less);
    test(
        "1.0+1.0i",
        Nearest,
        Nearest,
        "0.d8+0.fd4i",
        Greater,
        Greater,
    );
    test("1.0i", Floor, Ceiling, "0.88", Less, Equal);
    test("1.0i", Ceiling, Floor, "0.9", Greater, Equal);
    test("1.0i", Down, Up, "0.88", Less, Equal);
    test("1.0i", Up, Down, "0.9", Greater, Equal);
    test("1.0i", Nearest, Nearest, "0.88", Less, Equal);
    test("1.8", Floor, Ceiling, "2.4", Less, Equal);
    test("1.8", Ceiling, Floor, "2.6", Greater, Equal);
    test("1.8", Down, Up, "2.4", Less, Equal);
    test("1.8", Up, Down, "2.6", Greater, Equal);
    test("1.8", Nearest, Nearest, "2.6", Greater, Equal);
    test("4.0+3.0i", Floor, Ceiling, "-1c.0+3.dai", Less, Greater);
    test("4.0+3.0i", Ceiling, Floor, "-1b.0+3.d9i", Greater, Less);
    test("4.0+3.0i", Down, Up, "-1b.0+3.dai", Greater, Greater);
    test("4.0+3.0i", Up, Down, "-1c.0+3.d9i", Less, Less);
    test(
        "4.0+3.0i",
        Nearest,
        Nearest,
        "-1b.0+3.dai",
        Greater,
        Greater,
    );
    test("1.0+1.0E+20i", Floor, Ceiling, "0.c8-1.02i", Less, Greater);
    test("1.0+1.0E+20i", Ceiling, Floor, "0.d-1.028i", Greater, Less);
    test("1.0+1.0E+20i", Down, Up, "0.c8-1.028i", Less, Less);
    test("1.0+1.0E+20i", Up, Down, "0.d-1.02i", Greater, Greater);
    test(
        "1.0+1.0E+20i",
        Nearest,
        Nearest,
        "0.c8-1.02i",
        Less,
        Greater,
    );
    test(
        "1.0E+6+1.0i",
        Floor,
        Ceiling,
        "1.5E+6051101+2.1bE+6051101i",
        Less,
        Greater,
    );
    test(
        "1.0E+6+1.0i",
        Ceiling,
        Floor,
        "1.6E+6051101+2.1aE+6051101i",
        Greater,
        Less,
    );
    test(
        "1.0E+6+1.0i",
        Down,
        Up,
        "1.5E+6051101+2.1bE+6051101i",
        Less,
        Greater,
    );
    test(
        "1.0E+6+1.0i",
        Up,
        Down,
        "1.6E+6051101+2.1aE+6051101i",
        Greater,
        Less,
    );
    test(
        "1.0E+6+1.0i",
        Nearest,
        Nearest,
        "1.6E+6051101+2.1bE+6051101i",
        Greater,
        Greater,
    );
    test(
        "1.0E+30+1.0E+30i",
        Floor,
        Ceiling,
        "-1.0E+479417659432418521236688814732512927+6.5aE+479417659432418521236688814732512926i",
        Less,
        Greater,
    );
    test(
        "1.0E+30+1.0E+30i",
        Ceiling,
        Floor,
        "-f.8E+479417659432418521236688814732512926+6.58E+479417659432418521236688814732512926i",
        Greater,
        Less,
    );
    test(
        "1.0E+30+1.0E+30i",
        Down,
        Up,
        "-f.8E+479417659432418521236688814732512926+6.5aE+479417659432418521236688814732512926i",
        Greater,
        Greater,
    );
    test(
        "1.0E+30+1.0E+30i",
        Up,
        Down,
        "-1.0E+479417659432418521236688814732512927+6.58E+479417659432418521236688814732512926i",
        Less,
        Less,
    );
    test(
        "1.0E+30+1.0E+30i",
        Nearest,
        Nearest,
        "-f.8E+479417659432418521236688814732512926+6.58E+479417659432418521236688814732512926i",
        Greater,
        Less,
    );
    test(
        "-1.0E+30+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.0E+479417659432418521236688814732512927-1.0c8E+479417659432408521236688814732512927i",
        Less,
        Greater,
    );
    test(
        "-1.0E+30+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.1E+479417659432418521236688814732512927-1.0dE+479417659432408521236688814732512927i",
        Greater,
        Less,
    );
    test(
        "-1.0E+30+1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.0E+479417659432418521236688814732512927-1.0dE+479417659432408521236688814732512927i",
        Less,
        Less,
    );
    test(
        "-1.0E+30+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.1E+479417659432418521236688814732512927-1.0c8E+479417659432408521236688814732512927i",
        Greater,
        Greater,
    );
    test(
        "-1.0E+30+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.1E+479417659432418521236688814732512927-1.0c8E+479417659432408521236688814732512927i",
        Greater,
        Greater,
    );
}

// Inputs that reach each branch of the computation.
#[test]
fn cosh_branches() {
    let test = |s,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.cosh_prec_round(prec_re, prec_im, rm_re, rm_im);
        assert!(z.is_valid());
        assert_eq!(z.to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    // - a is 0
    test("1.0i", 5, 10, Up, Up, "0.9", Greater, Equal);
    test("1.0i", 40, 64, Down, Up, "0.8a51407da8", Less, Equal);
    test("1.0i", 1, 1, Nearest, Up, "0.8", Less, Equal);
    // - b is 0
    test("1.0", 1, 1, Nearest, Up, "2.0", Greater, Equal);
    test("1.8", 20, 5, Down, Floor, "2.5a378", Less, Equal);
    test("1.0", 40, 64, Down, Floor, "1.8b07551d9e", Less, Equal);
    // - more bits are needed
    test(
        "0.00008000000001+0.00008i",
        1,
        1,
        Down,
        Up,
        "0.8+8.0E-9i",
        Less,
        Greater,
    );
    test(
        "0.000010000000001+0.00001i",
        5,
        10,
        Down,
        Up,
        "1.0+1.008E-10i",
        Less,
        Greater,
    );
    test(
        "0.000010000000001+0.00001i",
        20,
        5,
        Nearest,
        Up,
        "1.0+1.1E-10i",
        Less,
        Greater,
    );
    // - not tiny
    test("1.0+1.0i", 1, 1, Down, Up, "0.8+1.0i", Less, Greater);
    test("1.0+1.0i", 20, 5, Down, Up, "0.d56f5+1.0i", Less, Greater);
    test("4.0+3.0i", 20, 5, Up, Down, "-1b.08f4+3.ci", Less, Less);
    // - the real part exceeds the simple number: None
    test(
        "0.00008000000001+0.00008i",
        1,
        1,
        Down,
        Up,
        "0.8+8.0E-9i",
        Less,
        Greater,
    );
    test(
        "0.000010000000001+0.00001i",
        5,
        10,
        Down,
        Up,
        "1.0+1.008E-10i",
        Less,
        Greater,
    );
    test(
        "0.000010000000001+0.00001i",
        20,
        5,
        Nearest,
        Up,
        "1.0+1.1E-10i",
        Less,
        Greater,
    );
    // - the real part exceeds the simple number: Some(false)
    test("0.08+0.08i", 5, 10, Up, Down, "1.0+0.003ffi", Greater, Less);
    test("0.08+0.08i", 1, 1, Floor, Floor, "0.8+0.002i", Less, Less);
    test(
        "0.0001+0.0001i",
        5,
        10,
        Up,
        Down,
        "1.0+f.fcE-9i",
        Greater,
        Less,
    );
    // - the real part exceeds the simple number: Some(true)
    test(
        "0.0002+0.0001i",
        1,
        1,
        Ceiling,
        Down,
        "2.0+2.0E-8i",
        Greater,
        Less,
    );
    test(
        "0.00002+0.00001i",
        20,
        5,
        Down,
        Floor,
        "1.0+2.0E-10i",
        Less,
        Less,
    );
    test(
        "0.0000ddb4+0.00008i",
        20,
        5,
        Down,
        Up,
        "1.0+7.0E-9i",
        Less,
        Greater,
    );
    // - the real part is not close enough to a simple number
    test(
        "0.48+0.4i",
        40,
        64,
        Up,
        Up,
        "1.01eaa9f8fc+0.120c81d57577fcd26i",
        Greater,
        Greater,
    );
    test(
        "0.48+0.4i",
        5,
        10,
        Up,
        Nearest,
        "1.1+0.121i",
        Greater,
        Greater,
    );
    test("0.48+0.4i", 1, 1, Down, Ceiling, "1.0+0.2i", Less, Greater);
    // - the real part is replaced: false
    test("0.08+0.08i", 5, 10, Up, Down, "1.0+0.003ffi", Greater, Less);
    test(
        "0.00008000000001+0.00008i",
        1,
        1,
        Down,
        Up,
        "0.8+8.0E-9i",
        Less,
        Greater,
    );
    test(
        "0.000010000000001+0.00001i",
        5,
        10,
        Down,
        Up,
        "1.0+1.008E-10i",
        Less,
        Greater,
    );
    // - the real part is replaced: true
    test("0.08+0.08i", 1, 1, Floor, Floor, "0.8+0.002i", Less, Less);
    test(
        "0.0001+0.0001i",
        5,
        10,
        Up,
        Down,
        "1.0+f.fcE-9i",
        Greater,
        Less,
    );
    test(
        "3.0E-10-5.0E-10i",
        40,
        64,
        Up,
        Up,
        "1.0-f.0E-20i",
        Greater,
        Less,
    );
    // - the imaginary part exceeds the simple number: None
    test(
        "0.00008000000001+0.00008i",
        1,
        1,
        Down,
        Up,
        "0.8+8.0E-9i",
        Less,
        Greater,
    );
    test(
        "0.000010000000001+0.00001i",
        5,
        10,
        Down,
        Up,
        "1.0+1.008E-10i",
        Less,
        Greater,
    );
    test(
        "0.000010000000001+0.00001i",
        20,
        5,
        Nearest,
        Up,
        "1.0+1.1E-10i",
        Less,
        Greater,
    );
    // - the imaginary part exceeds the simple number: Some(false)
    test("0.08+0.08i", 1, 1, Floor, Floor, "0.8+0.002i", Less, Less);
    test(
        "0.0001+0.0001i",
        5,
        10,
        Up,
        Down,
        "1.0+f.fcE-9i",
        Greater,
        Less,
    );
    test(
        "3.0E-10-5.0E-10i",
        40,
        64,
        Up,
        Up,
        "1.0-f.0E-20i",
        Greater,
        Less,
    );
    // - the imaginary part exceeds the simple number: Some(true)
    test(
        "0.0002+0.0001i",
        1,
        1,
        Ceiling,
        Down,
        "2.0+2.0E-8i",
        Greater,
        Less,
    );
    test(
        "0.00002+0.00001i",
        20,
        5,
        Down,
        Floor,
        "1.0+2.0E-10i",
        Less,
        Less,
    );
    test(
        "0.0000ddb4+0.00008i",
        20,
        5,
        Down,
        Up,
        "1.0+7.0E-9i",
        Less,
        Greater,
    );
    // - the imaginary part is not close enough to a simple number
    test(
        "0.48+0.4i",
        40,
        64,
        Up,
        Up,
        "1.01eaa9f8fc+0.120c81d57577fcd26i",
        Greater,
        Greater,
    );
    test("0.08+0.08i", 5, 10, Up, Down, "1.0+0.003ffi", Greater, Less);
    test(
        "0.48+0.4i",
        5,
        10,
        Up,
        Nearest,
        "1.1+0.121i",
        Greater,
        Greater,
    );
    // - the imaginary part is replaced: false
    test(
        "0.08+0.08i",
        20,
        5,
        Ceiling,
        Ceiling,
        "1.0+0.004i",
        Greater,
        Greater,
    );
    test(
        "0.0000ddb3d742d+0.00008i",
        1,
        1,
        Down,
        Up,
        "1.0+8.0E-9i",
        Less,
        Greater,
    );
    test(
        "0.00008000000001+0.00008i",
        1,
        1,
        Down,
        Up,
        "0.8+8.0E-9i",
        Less,
        Greater,
    );
    // - the imaginary part is replaced: true
    test("0.08+0.08i", 1, 1, Floor, Floor, "0.8+0.002i", Less, Less);
    test(
        "0.0001+0.0001i",
        5,
        10,
        Up,
        Down,
        "1.0+f.fcE-9i",
        Greater,
        Less,
    );
    test(
        "3.0E-10-5.0E-10i",
        40,
        64,
        Up,
        Up,
        "1.0-f.0E-20i",
        Greater,
        Less,
    );
}
