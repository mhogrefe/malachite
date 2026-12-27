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
    complex_big_exponent_float_part_precs_gen_var_2,
    complex_big_exponent_float_tanh_part_precs_and_rms_gen,
};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_tanh_prec_round() {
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
        let (o_re_alt, o_im_alt) = z_alt.tanh_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.tanh_prec_round_ref(prec_re, prec_im, rm_re, rm_im),
            x.tanh_prec_round(prec_re, prec_im, rm_re, rm_im),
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
        "0.25+0.50i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Ceiling,
        Floor,
        "0.50+0.25i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Down,
        Up,
        "0.25+0.50i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Up,
        Down,
        "0.50+0.25i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Nearest,
        Nearest,
        "0.50+0.50i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Floor,
        Ceiling,
        "0.25+0.39567337585243101587738466589543i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Ceiling,
        Floor,
        "0.50+0.395673375852431015877384665895i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Down,
        Up,
        "0.25+0.39567337585243101587738466589543i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Up,
        Down,
        "0.50+0.395673375852431015877384665895i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Nearest,
        Nearest,
        "0.50+0.395673375852431015877384665895i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Floor,
        Ceiling,
        "0.37882895784653104884970085999723+0.50i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Ceiling,
        Floor,
        "0.3788289578465310488497008599976+0.25i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Down,
        Up,
        "0.37882895784653104884970085999723+0.50i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Up,
        Down,
        "0.3788289578465310488497008599976+0.25i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Nearest,
        Nearest,
        "0.37882895784653104884970085999723+0.50i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Floor,
        Ceiling,
        "0.37882853+0.39567337585243106i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Ceiling,
        Floor,
        "0.3788290+0.39567337585243101i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Down,
        Up,
        "0.37882853+0.39567337585243106i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Up,
        Down,
        "0.3788290+0.39567337585243101i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Nearest,
        Nearest,
        "0.3788290+0.39567337585243101i",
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
    test("Infinity", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("Infinity-0.0i", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("Infinity-2.0i", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test(
        "Infinity+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "1.0",
        Equal,
        Equal,
    );
    test("Infinity+NaN*i", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-Infinity", 10, 5, Nearest, Floor, "-1.0", Equal, Equal);
    test(
        "-Infinity-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.0",
        Equal,
        Equal,
    );
    test(
        "-Infinity+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.0",
        Equal,
        Equal,
    );
    test(
        "-Infinity-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-1.0",
        Equal,
        Equal,
    );
    test("0.0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0-0.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("1.0", 10, 5, Nearest, Floor, "0.7617", Greater, Equal);
    test("1.0-0.0i", 10, 5, Nearest, Floor, "0.7617", Greater, Equal);
    test("-1.0", 10, 5, Nearest, Floor, "-0.7617", Less, Equal);
    test("-1.0-0.0i", 10, 5, Nearest, Floor, "-0.7617", Less, Equal);
    test("1.0i", 10, 5, Nearest, Floor, "1.5i", Equal, Less);
    test("-1.0i", 10, 5, Nearest, Floor, "-1.56i", Equal, Less);
    test(
        "-1.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.0840+0.266i",
        Less,
        Less,
    );
    test(
        "-1.0-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.0840-0.281i",
        Less,
        Less,
    );
    test("-2.0", 10, 5, Nearest, Floor, "-0.96387", Greater, Equal);
    test(
        "-2.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.96387",
        Greater,
        Equal,
    );
    test("-3.0-0.0i", 10, 5, Nearest, Floor, "-0.99512", Less, Equal);
    test(
        "-2.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.016+0.0332i",
        Less,
        Less,
    );
    test("2.0", 10, 5, Nearest, Floor, "0.96387", Less, Equal);
    test(
        "0.5-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "0.5645-0.406i",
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
    test("-0.5", 10, 5, Nearest, Floor, "-0.4619", Greater, Equal);
    test("3.0+4.0i", 10, 5, Nearest, Floor, "1.0+0.0049i", Less, Less);
    test(
        "0.6+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "0.8730+0.531i",
        Less,
        Less,
    );
    test(
        "-0.4+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "-0.6992+0.75i",
        Less,
        Less,
    );
    test(
        "-0.0+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN*i",
        Equal,
        Equal,
    );
    test(
        "0.0-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN*i",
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
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("-0.0+2.0i", 10, 5, Nearest, Floor, "-2.25i", Equal, Less);
    test("0.0-2.0i", 10, 5, Nearest, Floor, "2.12i", Equal, Less);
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
    test("Infinity+2.0i", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test(
        "-Infinity-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.0",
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
        "-0.4854+0.195i",
        Greater,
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
        "1.0",
        Equal,
        Equal,
    );
    test("Infinity", 10, 1, Exact, Exact, "1.0", Equal, Equal);
    test("-Infinity+1.0i", 10, 1, Exact, Exact, "-1.0", Equal, Equal);
    test("2.0+NaN*i", 10, 1, Exact, Exact, "NaN+NaN*i", Equal, Equal);
    test("2.0i", 10, 1, Exact, Floor, "-4.0i", Equal, Less);
    test("2.0", 10, 1, Floor, Exact, "0.96387", Less, Equal);
}

#[test]
fn test_tanh_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexBigExponentFloat::from_str(s).unwrap();
            let mut z_alt = x.clone();
            let (o_re_alt, o_im_alt) = z_alt.tanh_prec_assign(prec_re, prec_im);
            for (z, o_re, o_im) in [
                x.tanh_prec_ref(prec_re, prec_im),
                x.tanh_prec(prec_re, prec_im),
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
        "0.50+0.50i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        "0.50+0.395673375852431015877384665895i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        "0.37882895784653104884970085999723+0.50i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        "0.3788290+0.39567337585243101i",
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
    test("Infinity", 10, 5, "1.0", Equal, Equal);
    test("Infinity-0.0i", 10, 5, "1.0", Equal, Equal);
    test("Infinity-2.0i", 10, 5, "1.0", Equal, Equal);
    test("Infinity+Infinity*i", 10, 5, "1.0", Equal, Equal);
    test("Infinity+NaN*i", 10, 5, "1.0", Equal, Equal);
    test("-Infinity", 10, 5, "-1.0", Equal, Equal);
    test("-Infinity-0.0i", 10, 5, "-1.0", Equal, Equal);
    test("-Infinity+1.0i", 10, 5, "-1.0", Equal, Equal);
    test("-Infinity-Infinity*i", 10, 5, "-1.0", Equal, Equal);
    test("0.0", 10, 5, "0.0", Equal, Equal);
    test("-0.0", 10, 5, "0.0", Equal, Equal);
    test("-0.0i", 10, 5, "0.0", Equal, Equal);
    test("-0.0-0.0i", 10, 5, "0.0", Equal, Equal);
    test("1.0", 10, 5, "0.7617", Greater, Equal);
    test("1.0-0.0i", 10, 5, "0.7617", Greater, Equal);
    test("-1.0", 10, 5, "-0.7617", Less, Equal);
    test("-1.0-0.0i", 10, 5, "-0.7617", Less, Equal);
    test("1.0i", 10, 5, "1.56i", Equal, Greater);
    test("-1.0i", 10, 5, "-1.56i", Equal, Less);
    test("-1.0+1.0i", 10, 5, "-1.0840+0.266i", Less, Less);
    test("-1.0-1.0i", 10, 5, "-1.0840-0.266i", Less, Greater);
    test("-2.0", 10, 5, "-0.96387", Greater, Equal);
    test("-2.0-0.0i", 10, 5, "-0.96387", Greater, Equal);
    test("-3.0-0.0i", 10, 5, "-0.99512", Less, Equal);
    test("-2.0+1.0i", 10, 5, "-1.016+0.0332i", Less, Less);
    test("2.0", 10, 5, "0.96387", Less, Equal);
    test("0.5-0.5i", 10, 5, "0.5645-0.406i", Greater, Less);
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        "9.984e-31-9.9e-31i",
        Less,
        Greater,
    );
    test("-0.5", 10, 5, "-0.4619", Greater, Equal);
    test("3.0+4.0i", 10, 5, "1.0+0.0049i", Less, Less);
    test("0.6+0.8i", 10, 5, "0.8730+0.531i", Less, Less);
    test("-0.4+0.8i", 10, 5, "-0.6992+0.781i", Less, Greater);
    test("-0.0+Infinity*i", 10, 5, "NaN*i", Equal, Equal);
    test("0.0-Infinity*i", 10, 5, "NaN*i", Equal, Equal);
    test("-0.0+NaN*i", 10, 5, "NaN*i", Equal, Equal);
    test("-1.0-Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-0.0+2.0i", 10, 5, "-2.12i", Equal, Greater);
    test("0.0-2.0i", 10, 5, "2.12i", Equal, Less);
    test("NaN+Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity+2.0i", 10, 5, "1.0", Equal, Equal);
    test("-Infinity-2.0i", 10, 5, "-1.0", Equal, Equal);
    test("2.0+Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-2.0-Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-0.5+0.25i", 10, 5, "-0.4854+0.195i", Greater, Less);
}

#[test]
#[should_panic]
fn tanh_prec_round_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.tanh_prec_round(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn tanh_prec_round_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.tanh_prec_round_ref(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn tanh_prec_round_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.tanh_prec_round_assign(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn tanh_prec_round_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.tanh_prec_round(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn tanh_prec_round_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.tanh_prec_round_ref(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn tanh_prec_round_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.tanh_prec_round_assign(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn tanh_prec_round_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.tanh_prec_round(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn tanh_prec_round_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.tanh_prec_round_ref(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn tanh_prec_round_assign_fail_3() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.tanh_prec_round_assign(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn tanh_prec_round_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.tanh_prec_round(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn tanh_prec_round_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.tanh_prec_round_ref(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn tanh_prec_round_assign_fail_4() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.tanh_prec_round_assign(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn tanh_prec_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.tanh_prec(0, 10);
}

#[test]
#[should_panic]
fn tanh_prec_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.tanh_prec_ref(0, 10);
}

#[test]
#[should_panic]
fn tanh_prec_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.tanh_prec_assign(0, 10);
}

#[test]
#[should_panic]
fn tanh_prec_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.tanh_prec(10, 0);
}

#[test]
#[should_panic]
fn tanh_prec_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.tanh_prec_ref(10, 0);
}

#[test]
#[should_panic]
fn tanh_prec_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.tanh_prec_assign(10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn tanh_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) = x.tanh_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().tanh_prec_round(prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.tanh_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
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
            .tanh_prec_round(prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
        // - f(-x) = -f(x)
        let (z_alt, o_re_alt, o_im_alt) = (-&x).tanh_prec_round(prec_re, prec_im, -rm_re, -rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&-&z)
        );
        assert_eq!(o_re_alt, o_re.reverse());
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - agrees with the functions of a `BigExponentFloat` on the axes
    if x.imaginary == 0u32 {
        let (y, o) = x.real.tanh_prec_round_ref(prec_re, rm_re);
        assert_eq!(
            ComparableBigExponentFloatRef(&z.real),
            ComparableBigExponentFloatRef(&y)
        );
        assert_eq!(o_re, o);
    }
    if x.real == 0u32 {
        let (y, o) = x.imaginary.tan_prec_round_ref(prec_im, rm_im);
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
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::tanh_gaussian_rational_prec_round(
                q, prec_re, prec_im, rm_re, rm_im,
            );
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn tanh_prec_round_properties() {
    complex_big_exponent_float_tanh_part_precs_and_rms_gen()
        .test_properties(tanh_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn tanh_prec_helper((x, prec_re, prec_im): (ComplexBigExponentFloat, u64, u64)) {
    let (z, o_re, o_im) = x.tanh_prec_ref(prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().tanh_prec(prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.tanh_prec_assign(prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = x.tanh_prec_round_ref(prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn tanh_prec_properties() {
    complex_big_exponent_float_part_precs_gen_var_2().test_properties(tanh_prec_helper);
}

// Inputs for which a part of the result is extremely close to a number with few bits, and other
// values that need care.
#[test]
fn tanh_extreme() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.tanh_prec_round(5, 10, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_big_exponent_float",
            "({:#x}).tanh_prec_round(5, 10, {rm_re}, {rm_im}) = ({z:#x}, {o_re:?}, {o_im:?})",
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
        "2.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.fE-10000000000000000000000+1.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "2.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "2.0E-10000000000000000000000+f.fcE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "2.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.fE-10000000000000000000000+1.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "2.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "2.0E-10000000000000000000000+f.fcE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "2.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "2.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.0E-10000000000000000000000+2.01E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.1E-10000000000000000000000+2.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Down,
        Up,
        "1.0E-10000000000000000000000+2.01E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Up,
        Down,
        "1.1E-10000000000000000000000+2.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "3.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "3.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "3.2E-10000000000000000000000+1.ff8E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "3.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Down,
        Up,
        "3.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Up,
        Down,
        "3.2E-10000000000000000000000+1.ff8E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "3.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "3.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "2.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "2.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "2.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "2.2E-10000000000000000000000+2.ffE-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "2.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Down,
        Up,
        "2.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "2.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Up,
        Down,
        "2.2E-10000000000000000000000+2.ffE-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "2.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "2.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "-1.1E-10000000000000000000000+1.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "-1.0E-10000000000000000000000+f.fcE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "-1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "-1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "-1.1E-10000000000000000000000+f.fcE-10000000000000000000001i",
        Less,
        Less,
    );
    test(
        "-1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "-1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000-1.0E-20000000000000000000000i",
        Floor,
        Ceiling,
        "f.8E-10000000000000000000001-f.fcE-20000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000-1.0E-20000000000000000000000i",
        Ceiling,
        Floor,
        "1.0E-10000000000000000000000-1.0E-20000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000-1.0E-20000000000000000000000i",
        Down,
        Up,
        "f.8E-10000000000000000000001-1.0E-20000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000-1.0E-20000000000000000000000i",
        Up,
        Down,
        "1.0E-10000000000000000000000-f.fcE-20000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000-1.0E-20000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-10000000000000000000000-1.0E-20000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.0E-20000000000000000000000+1.008E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.1E-20000000000000000000000+1.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.0E-20000000000000000000000+1.008E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.1E-20000000000000000000000+1.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Floor,
        Ceiling,
        "3.6E-10000000000000000000000+1.8fi",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Ceiling,
        Floor,
        "3.8E-10000000000000000000000+1.8e8i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Down,
        Up,
        "3.6E-10000000000000000000000+1.8fi",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Up,
        Down,
        "3.8E-10000000000000000000000+1.8e8i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Nearest,
        Nearest,
        "3.6E-10000000000000000000000+1.8e8i",
        Less,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.c+6.baE-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "0.c8+6.b8E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "0.c+6.baE-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "0.c8+6.b8E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "0.c+6.b8E-10000000000000000000001i",
        Less,
        Less,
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
        "-0.8-1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "-0.78-c.94E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "-0.8-1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "-0.74-c.98E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "-0.8-1.0E-10000000000000000000000i",
        Down,
        Up,
        "-0.74-c.98E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "-0.8-1.0E-10000000000000000000000i",
        Up,
        Down,
        "-0.78-c.94E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "-0.8-1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "-0.78-c.94E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.00001i",
        Floor,
        Ceiling,
        "0.00001+0.00001i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.00001i",
        Ceiling,
        Floor,
        "0.000011+f.fcE-6i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.00001i",
        Down,
        Up,
        "0.00001+0.00001i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.00001i",
        Up,
        Down,
        "0.000011+f.fcE-6i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.00001i",
        Nearest,
        Nearest,
        "0.00001+0.00001i",
        Less,
        Greater,
    );
    test(
        "0.000010000000001+0.00001i",
        Floor,
        Ceiling,
        "0.00001+0.00001i",
        Less,
        Greater,
    );
    test(
        "0.000010000000001+0.00001i",
        Ceiling,
        Floor,
        "0.000011+f.fcE-6i",
        Greater,
        Less,
    );
    test(
        "0.000010000000001+0.00001i",
        Down,
        Up,
        "0.00001+0.00001i",
        Less,
        Greater,
    );
    test(
        "0.000010000000001+0.00001i",
        Up,
        Down,
        "0.000011+f.fcE-6i",
        Greater,
        Less,
    );
    test(
        "0.000010000000001+0.00001i",
        Nearest,
        Nearest,
        "0.00001+0.00001i",
        Less,
        Greater,
    );
    test(
        "0.0000100000000000000000000001+0.00001i",
        Floor,
        Ceiling,
        "0.00001+0.00001i",
        Less,
        Greater,
    );
    test(
        "0.0000100000000000000000000001+0.00001i",
        Ceiling,
        Floor,
        "0.000011+f.fcE-6i",
        Greater,
        Less,
    );
    test(
        "0.0000100000000000000000000001+0.00001i",
        Down,
        Up,
        "0.00001+0.00001i",
        Less,
        Greater,
    );
    test(
        "0.0000100000000000000000000001+0.00001i",
        Up,
        Down,
        "0.000011+f.fcE-6i",
        Greater,
        Less,
    );
    test(
        "0.0000100000000000000000000001+0.00001i",
        Nearest,
        Nearest,
        "0.00001+0.00001i",
        Less,
        Greater,
    );
    test(
        "3.0E-10-5.0E-10i",
        Floor,
        Ceiling,
        "3.0E-10-4.feE-10i",
        Less,
        Greater,
    );
    test(
        "3.0E-10-5.0E-10i",
        Ceiling,
        Floor,
        "3.2E-10-5.0E-10i",
        Greater,
        Less,
    );
    test("3.0E-10-5.0E-10i", Down, Up, "3.0E-10-5.0E-10i", Less, Less);
    test(
        "3.0E-10-5.0E-10i",
        Up,
        Down,
        "3.2E-10-4.feE-10i",
        Greater,
        Greater,
    );
    test(
        "3.0E-10-5.0E-10i",
        Nearest,
        Nearest,
        "3.0E-10-5.0E-10i",
        Less,
        Less,
    );
    test(
        "0.00001+0.00002i",
        Floor,
        Ceiling,
        "0.00001+0.0000201i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.00002i",
        Ceiling,
        Floor,
        "0.000011+0.00002i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.00002i",
        Down,
        Up,
        "0.00001+0.0000201i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.00002i",
        Up,
        Down,
        "0.000011+0.00002i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.00002i",
        Nearest,
        Nearest,
        "0.00001+0.00002i",
        Less,
        Less,
    );
    test("1.0+1.0i", Floor, Ceiling, "1.1+0.45ai", Less, Greater);
    test("1.0+1.0i", Ceiling, Floor, "1.2+0.458i", Greater, Less);
    test("1.0+1.0i", Down, Up, "1.1+0.45ai", Less, Greater);
    test("1.0+1.0i", Up, Down, "1.2+0.458i", Greater, Less);
    test("1.0+1.0i", Nearest, Nearest, "1.1+0.45ai", Less, Greater);
    test("1.0i", Floor, Ceiling, "1.8fi", Equal, Greater);
    test("1.0i", Ceiling, Floor, "1.8e8i", Equal, Less);
    test("1.0i", Down, Up, "1.8fi", Equal, Greater);
    test("1.0i", Up, Down, "1.8e8i", Equal, Less);
    test("1.0i", Nearest, Nearest, "1.8e8i", Equal, Less);
    test("1.8", Floor, Ceiling, "0.e", Less, Equal);
    test("1.8", Ceiling, Floor, "0.e8", Greater, Equal);
    test("1.8", Down, Up, "0.e", Less, Equal);
    test("1.8", Up, Down, "0.e8", Greater, Equal);
    test("1.8", Nearest, Nearest, "0.e8", Greater, Equal);
    test("4.0+3.0i", Floor, Ceiling, "0.f8-0.000c44i", Less, Greater);
    test("4.0+3.0i", Ceiling, Floor, "1.0-0.000c48i", Greater, Less);
    test("4.0+3.0i", Down, Up, "0.f8-0.000c48i", Less, Less);
    test("4.0+3.0i", Up, Down, "1.0-0.000c44i", Greater, Greater);
    test("4.0+3.0i", Nearest, Nearest, "1.0-0.000c48i", Greater, Less);
    test(
        "1.0E+6+1.0i",
        Floor,
        Ceiling,
        "1.0+1.298E-12102203i",
        Less,
        Greater,
    );
    test(
        "1.0E+6+1.0i",
        Ceiling,
        Floor,
        "1.1+1.29E-12102203i",
        Greater,
        Less,
    );
    test(
        "1.0E+6+1.0i",
        Down,
        Up,
        "1.0+1.298E-12102203i",
        Less,
        Greater,
    );
    test(
        "1.0E+6+1.0i",
        Up,
        Down,
        "1.1+1.29E-12102203i",
        Greater,
        Less,
    );
    test(
        "1.0E+6+1.0i",
        Nearest,
        Nearest,
        "1.0+1.298E-12102203i",
        Less,
        Greater,
    );
    test(
        "-1.0E+30+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "-1.0+e.88E-958835318864847042473377629465025855i",
        Less,
        Greater,
    );
    test(
        "-1.0E+30+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "-0.f8+e.84E-958835318864847042473377629465025855i",
        Greater,
        Less,
    );
    test(
        "-1.0E+30+1.0E-10000000000000000000000i",
        Down,
        Up,
        "-0.f8+e.88E-958835318864847042473377629465025855i",
        Greater,
        Greater,
    );
    test(
        "-1.0E+30+1.0E-10000000000000000000000i",
        Up,
        Down,
        "-1.0+e.84E-958835318864847042473377629465025855i",
        Less,
        Less,
    );
    test(
        "-1.0E+30+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "-1.0+e.88E-958835318864847042473377629465025855i",
        Less,
        Greater,
    );
    test(
        "0.8-1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.74-c.94E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "0.8-1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "0.78-c.98E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "0.8-1.0E-10000000000000000000000i",
        Down,
        Up,
        "0.74-c.98E-10000000000000000000001i",
        Less,
        Less,
    );
    test(
        "0.8-1.0E-10000000000000000000000i",
        Up,
        Down,
        "0.78-c.94E-10000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "0.8-1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "0.78-c.94E-10000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "100.0+1.0i",
        Floor,
        Ceiling,
        "1.0+4.9cE-185i",
        Less,
        Greater,
    );
    test(
        "100.0+1.0i",
        Ceiling,
        Floor,
        "1.1+4.9aE-185i",
        Greater,
        Less,
    );
    test("100.0+1.0i", Down, Up, "1.0+4.9cE-185i", Less, Greater);
    test("100.0+1.0i", Up, Down, "1.1+4.9aE-185i", Greater, Less);
    test("100.0+1.0i", Nearest, Nearest, "1.0+4.9aE-185i", Less, Less);
    test(
        "100.0+0.8i",
        Floor,
        Ceiling,
        "0.f8+4.44E-185i",
        Less,
        Greater,
    );
    test(
        "100.0+0.8i",
        Ceiling,
        Floor,
        "1.0+4.42E-185i",
        Greater,
        Less,
    );
    test("100.0+0.8i", Down, Up, "0.f8+4.44E-185i", Less, Greater);
    test("100.0+0.8i", Up, Down, "1.0+4.42E-185i", Greater, Less);
    test(
        "100.0+0.8i",
        Nearest,
        Nearest,
        "1.0+4.42E-185i",
        Greater,
        Less,
    );
    test(
        "100.0+2.0i",
        Floor,
        Ceiling,
        "1.0-3.d5E-185i",
        Less,
        Greater,
    );
    test(
        "100.0+2.0i",
        Ceiling,
        Floor,
        "1.1-3.d6E-185i",
        Greater,
        Less,
    );
    test("100.0+2.0i", Down, Up, "1.0-3.d6E-185i", Less, Less);
    test("100.0+2.0i", Up, Down, "1.1-3.d5E-185i", Greater, Greater);
    test(
        "100.0+2.0i",
        Nearest,
        Nearest,
        "1.0-3.d5E-185i",
        Less,
        Greater,
    );
    test(
        "100.0+3.0i",
        Floor,
        Ceiling,
        "0.f8-1.6aE-185i",
        Less,
        Greater,
    );
    test(
        "100.0+3.0i",
        Ceiling,
        Floor,
        "1.0-1.6a8E-185i",
        Greater,
        Less,
    );
    test("100.0+3.0i", Down, Up, "0.f8-1.6a8E-185i", Less, Less);
    test("100.0+3.0i", Up, Down, "1.0-1.6aE-185i", Greater, Greater);
    test(
        "100.0+3.0i",
        Nearest,
        Nearest,
        "1.0-1.6aE-185i",
        Greater,
        Greater,
    );
    test(
        "-100.0+1.0i",
        Floor,
        Ceiling,
        "-1.1+4.9cE-185i",
        Less,
        Greater,
    );
    test(
        "-100.0+1.0i",
        Ceiling,
        Floor,
        "-1.0+4.9aE-185i",
        Greater,
        Less,
    );
    test("-100.0+1.0i", Down, Up, "-1.0+4.9cE-185i", Greater, Greater);
    test("-100.0+1.0i", Up, Down, "-1.1+4.9aE-185i", Less, Less);
    test(
        "-100.0+1.0i",
        Nearest,
        Nearest,
        "-1.0+4.9aE-185i",
        Greater,
        Less,
    );
    test(
        "100.0+c.90fdaa22i",
        Floor,
        Ceiling,
        "0.f8-e.44E-194i",
        Less,
        Greater,
    );
    test(
        "100.0+c.90fdaa22i",
        Ceiling,
        Floor,
        "1.0-e.48E-194i",
        Greater,
        Less,
    );
    test("100.0+c.90fdaa22i", Down, Up, "0.f8-e.48E-194i", Less, Less);
    test(
        "100.0+c.90fdaa22i",
        Up,
        Down,
        "1.0-e.44E-194i",
        Greater,
        Greater,
    );
    test(
        "100.0+c.90fdaa22i",
        Nearest,
        Nearest,
        "1.0-e.44E-194i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.921fb54442d18469898cc517i",
        Floor,
        Ceiling,
        "1.5+1.3fE-26i",
        Less,
        Greater,
    );
    test(
        "1.0+1.921fb54442d18469898cc517i",
        Ceiling,
        Floor,
        "1.6+1.3e8E-26i",
        Greater,
        Less,
    );
    test(
        "1.0+1.921fb54442d18469898cc517i",
        Down,
        Up,
        "1.5+1.3fE-26i",
        Less,
        Greater,
    );
    test(
        "1.0+1.921fb54442d18469898cc517i",
        Up,
        Down,
        "1.6+1.3e8E-26i",
        Greater,
        Less,
    );
    test(
        "1.0+1.921fb54442d18469898cc517i",
        Nearest,
        Nearest,
        "1.5+1.3fE-26i",
        Less,
        Greater,
    );
    test(
        "0.01+1.921fb54442d18469898cc517i",
        Floor,
        Ceiling,
        "1.0E+2+1.b88E-22i",
        Less,
        Greater,
    );
    test(
        "0.01+1.921fb54442d18469898cc517i",
        Ceiling,
        Floor,
        "1.1E+2+1.b8E-22i",
        Greater,
        Less,
    );
    test(
        "0.01+1.921fb54442d18469898cc517i",
        Down,
        Up,
        "1.0E+2+1.b88E-22i",
        Less,
        Greater,
    );
    test(
        "0.01+1.921fb54442d18469898cc517i",
        Up,
        Down,
        "1.1E+2+1.b8E-22i",
        Greater,
        Less,
    );
    test(
        "0.01+1.921fb54442d18469898cc517i",
        Nearest,
        Nearest,
        "1.0E+2+1.b8E-22i",
        Less,
        Less,
    );
    test(
        "0.0000000001-1.921fb54442d18469898cc517i",
        Floor,
        Ceiling,
        "1.0E+10-1.b8E-6i",
        Less,
        Greater,
    );
    test(
        "0.0000000001-1.921fb54442d18469898cc517i",
        Ceiling,
        Floor,
        "1.1E+10-1.b88E-6i",
        Greater,
        Less,
    );
    test(
        "0.0000000001-1.921fb54442d18469898cc517i",
        Down,
        Up,
        "1.0E+10-1.b88E-6i",
        Less,
        Less,
    );
    test(
        "0.0000000001-1.921fb54442d18469898cc517i",
        Up,
        Down,
        "1.1E+10-1.b8E-6i",
        Greater,
        Greater,
    );
    test(
        "0.0000000001-1.921fb54442d18469898cc517i",
        Nearest,
        Nearest,
        "1.0E+10-1.b8E-6i",
        Less,
        Greater,
    );
    test(
        "0.0000000001+c.90fdaa22168c234c4c6628b8i",
        Floor,
        Ceiling,
        "f.8E-11-d.cE-26i",
        Less,
        Greater,
    );
    test(
        "0.0000000001+c.90fdaa22168c234c4c6628b8i",
        Ceiling,
        Floor,
        "1.0E-10-d.c4E-26i",
        Greater,
        Less,
    );
    test(
        "0.0000000001+c.90fdaa22168c234c4c6628b8i",
        Down,
        Up,
        "f.8E-11-d.c4E-26i",
        Less,
        Less,
    );
    test(
        "0.0000000001+c.90fdaa22168c234c4c6628b8i",
        Up,
        Down,
        "1.0E-10-d.cE-26i",
        Greater,
        Greater,
    );
    test(
        "0.0000000001+c.90fdaa22168c234c4c6628b8i",
        Nearest,
        Nearest,
        "1.0E-10-d.cE-26i",
        Greater,
        Greater,
    );
}

// Inputs that reach each branch of the computation.
#[test]
fn tanh_branches() {
    let test = |s,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.tanh_prec_round(prec_re, prec_im, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_big_exponent_float",
            "({:#x}).tanh_prec_round({prec_re}, {prec_im}, {rm_re}, {rm_im}) = \
             ({z:#x}, {o_re:?}, {o_im:?})",
            ComplexBigExponentFloat::from_string_base(16, s).unwrap()
        );
        assert!(z.is_valid());
        assert_eq!(z.to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    // - a is 0
    test("1.0i", 5, 10, Floor, Up, "1.8fi", Equal, Greater);
    // - b is 0
    test("1.0", 5, 10, Ceiling, Down, "0.c8", Greater, Equal);
    // - a and b are tiny, and a part is farther from 0 than a or b
    test(
        "0.00001+0.00001i",
        1,
        1,
        Ceiling,
        Up,
        "0.00002+0.00001i",
        Greater,
        Greater,
    );
    test(
        "0.00001+0.00001i",
        5,
        10,
        Nearest,
        Nearest,
        "0.00001+0.00001i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.00001i",
        20,
        5,
        Floor,
        Floor,
        "0.00001+f.8E-6i",
        Less,
        Less,
    );
    // - a and b are tiny, and a part is closer to 0 than a or b
    test(
        "0.00001+0.00001i",
        200,
        3,
        Nearest,
        Nearest,
        "0.000010000000000aaaaaaaaaa2222222221b39b39b39b93476d5a64+0.00001i",
        Less,
        Greater,
    );
    test(
        "0.00002+0.00001i",
        1,
        1,
        Ceiling,
        Up,
        "0.00002+0.00001i",
        Greater,
        Greater,
    );
    test(
        "0.00002+0.00001i",
        5,
        10,
        Nearest,
        Nearest,
        "0.00002+0.00001i",
        Greater,
        Greater,
    );
    // - ... farther, but a or b has too many bits
    test(
        "0.00001+0.00002i",
        200,
        3,
        Nearest,
        Nearest,
        "0.000010000000003aaaaaaaab02222222220917917915ededc26a5c+0.00002i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.00002i",
        3,
        200,
        Floor,
        Floor,
        "0.00001+0.000020000000000aaaaaaaaa5999999998a98c98c98b9d8cf5411c8i",
        Less,
        Less,
    );
    test(
        "0.00003+0.00002i",
        200,
        3,
        Nearest,
        Nearest,
        "0.000030000000002ffffffffb06666666756813813860994b94b672c+0.00002i",
        Greater,
        Greater,
    );
    // - ... closer, but a or b has too many bits
    test(
        "0.00001+0.00001i",
        3,
        200,
        Floor,
        Floor,
        "0.00001+f.fffffffff5555555554cccccccccd3b53b53b540ecf25d5ebE-6i",
        Less,
        Less,
    );
    test(
        "0.00002+0.00001i",
        200,
        3,
        Nearest,
        Nearest,
        "0.00001ffffffffff5555555550444444445345145145049d7b9ed648+0.00001i",
        Greater,
        Greater,
    );
    test(
        "0.00002+0.00001i",
        3,
        200,
        Floor,
        Floor,
        "0.00001c+f.ffffffffc555555555accccccccce5d75d75d5b9ea82365fdE-6i",
        Less,
        Less,
    );
    // - ... but the squares nearly cancel
    test(
        "0.00001bb67ae8584caa73b+0.00001i",
        1,
        1,
        Ceiling,
        Up,
        "0.00002+0.00001i",
        Greater,
        Greater,
    );
    test(
        "0.00001bb67ae8584caa73b+0.00001i",
        5,
        10,
        Nearest,
        Nearest,
        "0.00001c+0.00001i",
        Greater,
        Greater,
    );
    test(
        "0.00001bb67ae8584caa73b+0.00001i",
        20,
        5,
        Floor,
        Floor,
        "0.00001bb67a+f.8E-6i",
        Less,
        Less,
    );
    // - a and b are small, but not small enough for the precisions
    test(
        "0.00001+0.00001i",
        40,
        64,
        Ceiling,
        Up,
        "0.000010000000002+f.fffffffff555556E-6i",
        Greater,
        Greater,
    );
    test(
        "0.00002+0.00001i",
        40,
        64,
        Ceiling,
        Up,
        "0.00002+f.ffffffffc555556E-6i",
        Greater,
        Greater,
    );
    test(
        "0.00001+0.00002i",
        40,
        64,
        Ceiling,
        Up,
        "0.000010000000004+0.000020000000000aaaaaci",
        Greater,
        Greater,
    );
    // - |a| < 2
    test("1.0+1.0i", 1, 1, Ceiling, Up, "2.0+0.8i", Greater, Greater);
    test(
        "1.0+1.0i",
        5,
        10,
        Nearest,
        Nearest,
        "1.1+0.45ai",
        Less,
        Greater,
    );
    test("1.0+1.0i", 20, 5, Floor, Floor, "1.157be+0.44i", Less, Less);
    // - |a| >= 2, but the real part is not close enough to 1 or -1
    test(
        "4.0+1.0i",
        20,
        5,
        Floor,
        Floor,
        "1.00124+0.0026i",
        Less,
        Less,
    );
    test(
        "4.0+1.0i",
        40,
        64,
        Ceiling,
        Up,
        "1.001249c968+0.0027fe24cccc45a0a18i",
        Greater,
        Greater,
    );
    test(
        "4.0+1.0i",
        200,
        3,
        Nearest,
        Nearest,
        "1.001249c9669928c240b76bbe7c40cf4252def9dd52159b6f86+0.0028i",
        Less,
        Greater,
    );
    // - the real part is close to 1 or -1, but cos(2b) is too close to 0
    test(
        "40.0+0.c90fdaa22168c234c4c6628b80dc1cd129024e088a67cc74020bbea64i",
        1,
        1,
        Ceiling,
        Up,
        "1.0+2.0E-46i",
        Greater,
        Greater,
    );
    test(
        "40.0+0.c90fdaa22168c234c4c6628b80dc1cd129024e088a67cc74020bbea64i",
        5,
        10,
        Nearest,
        Nearest,
        "1.0+1.43E-46i",
        Greater,
        Greater,
    );
    test(
        "40.0+0.c90fdaa22168c234c4c6628b80dc1cd129024e088a67cc74020bbea64i",
        20,
        5,
        Floor,
        Floor,
        "0.fffff+1.4E-46i",
        Less,
        Less,
    );
    // - the real part is greater than 1
    test(
        "4.0+1.0i",
        1,
        1,
        Ceiling,
        Up,
        "2.0+0.004i",
        Greater,
        Greater,
    );
    test(
        "4.0+1.0i",
        3,
        200,
        Floor,
        Floor,
        "1.0+0.0027fe24cccc45a0a159abfb39dec9868fade785080cd586b6938i",
        Less,
        Less,
    );
    test(
        "8.0+1.0i",
        1,
        1,
        Ceiling,
        Up,
        "2.0+4.0E-6i",
        Greater,
        Greater,
    );
    // - the real part is less than 1
    test("8.0+3.0i", 1, 1, Ceiling, Up, "1.0-2.0E-6i", Greater, Less);
    test(
        "8.0+3.0i",
        5,
        10,
        Nearest,
        Nearest,
        "1.0-1.0eE-6i",
        Greater,
        Greater,
    );
    test(
        "8.0+3.0i",
        3,
        200,
        Floor,
        Floor,
        "0.e-1.0e1a3afdc00c46b16ac33cc5a7d36caca33aca10ad0a8f0b5cE-6i",
        Less,
        Less,
    );
    // - the real part is less than -1
    test(
        "-8.0+1.0i",
        1,
        1,
        Ceiling,
        Up,
        "-1.0+4.0E-6i",
        Greater,
        Greater,
    );
    test(
        "-8.0+1.0i",
        5,
        10,
        Nearest,
        Nearest,
        "-1.0+3.6fE-6i",
        Greater,
        Greater,
    );
    test(
        "-8.0+1.0i",
        3,
        200,
        Floor,
        Floor,
        "-1.4+3.6efd8d27730b0886d361621ed2008b05c979ab0c51b8f1e744E-6i",
        Less,
        Less,
    );
    // - the real part is greater than -1
    test(
        "-8.0+3.0i",
        1,
        1,
        Ceiling,
        Up,
        "-0.8-2.0E-6i",
        Greater,
        Less,
    );
    test(
        "-8.0+3.0i",
        5,
        10,
        Nearest,
        Nearest,
        "-1.0-1.0eE-6i",
        Less,
        Greater,
    );
    test(
        "-8.0+3.0i",
        3,
        200,
        Floor,
        Floor,
        "-1.0-1.0e1a3afdc00c46b16ac33cc5a7d36caca33aca10ad0a8f0b5cE-6i",
        Less,
        Less,
    );
    // - the real part is slightly too far from 1
    test(
        "4.0+1.0i",
        5,
        10,
        Nearest,
        Nearest,
        "1.0+0.0028i",
        Less,
        Greater,
    );
    // - more bits are needed, and neither part is known yet
    test(
        "40.0+0.c90fdaa22168c234c4c6628b80dc1cd129024e088a67cc74020bbea64i",
        40,
        64,
        Ceiling,
        Up,
        "1.0+1.42eb9f39afb0b08aE-46i",
        Greater,
        Greater,
    );
    test(
        "40.0+0.c90fdaa22168c234c4c6628b80dc1cd129024e088a67cc74020bbea64i",
        200,
        3,
        Nearest,
        Nearest,
        "1.0+1.4E-46i",
        Greater,
        Less,
    );
    test(
        "40.0+0.c90fdaa22168c234c4c6628b80dc1cd129024e088a67cc74020bbea64i",
        3,
        200,
        Floor,
        Floor,
        "0.e+1.42eb9f39afb0b088ed6eb4f43cc9ec7b0f6f9739fa3015e862E-46i",
        Less,
        Less,
    );
    // - more bits are needed, and one part is already known
    test(
        "-40.0+0.c90fdaa22168c234c4c6628b80dc1cd129024e088a67cc74020bbea64i",
        1,
        1,
        Ceiling,
        Up,
        "-0.8+2.0E-46i",
        Greater,
        Greater,
    );
    test(
        "-40.0+0.c90fdaa22168c234c4c6628b80dc1cd129024e088a67cc74020bbea64i",
        5,
        10,
        Nearest,
        Nearest,
        "-1.0+1.43E-46i",
        Less,
        Greater,
    );
    test(
        "-40.0+0.c90fdaa22168c234c4c6628b80dc1cd129024e088a67cc74020bbea64i",
        20,
        5,
        Floor,
        Floor,
        "-1.0+1.4E-46i",
        Less,
        Less,
    );
}
