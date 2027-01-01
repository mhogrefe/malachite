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
    complex_big_exponent_float_cosh_part_precs_and_rms_gen,
    complex_big_exponent_float_part_precs_gen_var_2,
};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_cos_prec_round() {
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
        let (o_re_alt, o_im_alt) = z_alt.cos_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.cos_prec_round_ref(prec_re, prec_im, rm_re, rm_im),
            x.cos_prec_round(prec_re, prec_im, rm_re, rm_im),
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
        "4.0+4.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Ceiling,
        Floor,
        "8.0+2.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Down,
        Up,
        "4.0+4.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Up,
        Down,
        "8.0+2.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Nearest,
        Nearest,
        "8.0+2.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Floor,
        Ceiling,
        "4.0+2.4684015594054684414172608225572i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Ceiling,
        Floor,
        "8.0+2.468401559405468441417260822554i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Down,
        Up,
        "4.0+2.4684015594054684414172608225572i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Up,
        Down,
        "8.0+2.468401559405468441417260822554i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Nearest,
        Nearest,
        "8.0+2.468401559405468441417260822554i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Floor,
        Ceiling,
        "7.191240460907872083252106814951+4.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Ceiling,
        Floor,
        "7.1912404609078720832521068149569+2.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Down,
        Up,
        "7.191240460907872083252106814951+4.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Up,
        Down,
        "7.1912404609078720832521068149569+2.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Nearest,
        Nearest,
        "7.1912404609078720832521068149569+2.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Floor,
        Ceiling,
        "7.191238+2.4684015594054687i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Ceiling,
        Floor,
        "7.1912460+2.4684015594054682i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Down,
        Up,
        "7.191238+2.4684015594054687i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Up,
        Down,
        "7.1912460+2.4684015594054682i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Nearest,
        Nearest,
        "7.191238+2.4684015594054682i",
        Less,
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
        "Infinity-Infinity*i",
        Equal,
        Equal,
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
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test("0.0", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-0.0", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-0.0i", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-0.0-0.0i", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("1.0", 10, 5, Nearest, Floor, "0.54004", Less, Equal);
    test("1.0-0.0i", 10, 5, Nearest, Floor, "0.54004", Less, Equal);
    test("-1.0", 10, 5, Nearest, Floor, "0.54004", Less, Equal);
    test("-1.0-0.0i", 10, 5, Nearest, Floor, "0.54004", Less, Equal);
    test("1.0i", 10, 5, Nearest, Floor, "1.543", Less, Equal);
    test("-1.0i", 10, 5, Nearest, Floor, "1.543", Less, Equal);
    test(
        "-1.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.8340+0.969i",
        Greater,
        Less,
    );
    test(
        "-1.0-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.8340-1.0i",
        Greater,
        Less,
    );
    test("-2.0", 10, 5, Nearest, Floor, "-0.4160", Greater, Equal);
    test(
        "-2.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.4160",
        Greater,
        Equal,
    );
    test("-3.0-0.0i", 10, 5, Nearest, Floor, "-0.9902", Less, Equal);
    test(
        "-2.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.6426+1.06i",
        Less,
        Less,
    );
    test("2.0", 10, 5, Nearest, Floor, "-0.4160", Greater, Equal);
    test(
        "0.5-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "0.98926+0.242i",
        Less,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        Nearest,
        Floor,
        "1.0+9.72e-61i",
        Greater,
        Less,
    );
    test("-0.5", 10, 5, Nearest, Floor, "0.87793", Greater, Equal);
    test(
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "-27.031-3.88i",
        Greater,
        Less,
    );
    test(
        "0.6+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "1.09-0.531i",
        Greater,
        Less,
    );
    test(
        "-0.4+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "1.238+0.344i",
        Less,
        Less,
    );
    test(
        "-0.0+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity",
        Equal,
        Equal,
    );
    test(
        "0.0-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity",
        Equal,
        Equal,
    );
    test("-0.0+NaN*i", 10, 5, Nearest, Floor, "NaN", Equal, Equal);
    test(
        "-1.0-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test("-0.0+2.0i", 10, 5, Nearest, Floor, "3.7617", Less, Equal);
    test("0.0-2.0i", 10, 5, Nearest, Floor, "3.7617", Less, Equal);
    test(
        "NaN+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+NaN*i",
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
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-2.0-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-0.5+0.25i",
        10,
        5,
        Nearest,
        Floor,
        "0.90527+0.121i",
        Greater,
        Less,
    );
    test("0.0", 10, 1, Exact, Exact, "1.0", Equal, Equal);
    test("Infinity", 10, 1, Exact, Exact, "NaN", Equal, Equal);
    test("NaN", 10, 1, Exact, Exact, "NaN", Equal, Equal);
    test(
        "-Infinity+1.0i",
        10,
        1,
        Exact,
        Exact,
        "NaN+NaN*i",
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
    test("2.0", 10, 1, Floor, Exact, "-0.41650", Less, Equal);
    test("2.0i", 10, 1, Floor, Exact, "3.7617", Less, Equal);
}

#[test]
fn test_cos_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexBigExponentFloat::from_str(s).unwrap();
            let mut z_alt = x.clone();
            let (o_re_alt, o_im_alt) = z_alt.cos_prec_assign(prec_re, prec_im);
            for (z, o_re, o_im) in [
                x.cos_prec_ref(prec_re, prec_im),
                x.cos_prec(prec_re, prec_im),
                (z_alt, o_re_alt, o_im_alt),
            ] {
                assert!(z.is_valid());
                assert_eq!(z.to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("0.33333333-2.7182818i", 1, 1, "8.0+2.0i", Greater, Less);
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        "8.0+2.468401559405468441417260822554i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        "7.1912404609078720832521068149569+2.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        "7.191238+2.4684015594054682i",
        Less,
        Less,
    );
    test("NaN", 10, 5, "NaN", Equal, Equal);
    test("NaN-0.0i", 10, 5, "NaN", Equal, Equal);
    test("NaN+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", 10, 5, "Infinity-Infinity*i", Equal, Equal);
    test("NaN-Infinity*i", 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("Infinity", 10, 5, "NaN", Equal, Equal);
    test("Infinity-0.0i", 10, 5, "NaN", Equal, Equal);
    test("Infinity-2.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity+Infinity*i", 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("Infinity+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity", 10, 5, "NaN", Equal, Equal);
    test("-Infinity-0.0i", 10, 5, "NaN", Equal, Equal);
    test("-Infinity+1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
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
    test("1.0", 10, 5, "0.54004", Less, Equal);
    test("1.0-0.0i", 10, 5, "0.54004", Less, Equal);
    test("-1.0", 10, 5, "0.54004", Less, Equal);
    test("-1.0-0.0i", 10, 5, "0.54004", Less, Equal);
    test("1.0i", 10, 5, "1.543", Less, Equal);
    test("-1.0i", 10, 5, "1.543", Less, Equal);
    test("-1.0+1.0i", 10, 5, "0.8340+1.0i", Greater, Greater);
    test("-1.0-1.0i", 10, 5, "0.8340-1.0i", Greater, Less);
    test("-2.0", 10, 5, "-0.4160", Greater, Equal);
    test("-2.0-0.0i", 10, 5, "-0.4160", Greater, Equal);
    test("-3.0-0.0i", 10, 5, "-0.9902", Less, Equal);
    test("-2.0+1.0i", 10, 5, "-0.6426+1.06i", Less, Less);
    test("2.0", 10, 5, "-0.4160", Greater, Equal);
    test("0.5-0.5i", 10, 5, "0.98926+0.25i", Less, Greater);
    test("1.0e-30-1.0e-30i", 10, 5, "1.0+1.01e-60i", Greater, Greater);
    test("-0.5", 10, 5, "0.87793", Greater, Equal);
    test("3.0+4.0i", 10, 5, "-27.031-3.88i", Greater, Less);
    test("0.6+0.8i", 10, 5, "1.09-0.531i", Greater, Less);
    test("-0.4+0.8i", 10, 5, "1.238+0.359i", Less, Greater);
    test("-0.0+Infinity*i", 10, 5, "Infinity", Equal, Equal);
    test("0.0-Infinity*i", 10, 5, "Infinity", Equal, Equal);
    test("-0.0+NaN*i", 10, 5, "NaN", Equal, Equal);
    test(
        "-1.0-Infinity*i",
        10,
        5,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test("-0.0+2.0i", 10, 5, "3.7617", Less, Equal);
    test("0.0-2.0i", 10, 5, "3.7617", Less, Equal);
    test("NaN+Infinity*i", 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("Infinity+2.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity-2.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test(
        "2.0+Infinity*i",
        10,
        5,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-2.0-Infinity*i",
        10,
        5,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test("-0.5+0.25i", 10, 5, "0.90527+0.121i", Greater, Less);
}

#[test]
#[should_panic]
fn cos_prec_round_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cos_prec_round(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn cos_prec_round_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cos_prec_round_ref(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn cos_prec_round_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cos_prec_round_assign(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn cos_prec_round_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cos_prec_round(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn cos_prec_round_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cos_prec_round_ref(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn cos_prec_round_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cos_prec_round_assign(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn cos_prec_round_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cos_prec_round(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn cos_prec_round_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cos_prec_round_ref(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn cos_prec_round_assign_fail_3() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cos_prec_round_assign(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn cos_prec_round_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cos_prec_round(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn cos_prec_round_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cos_prec_round_ref(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn cos_prec_round_assign_fail_4() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cos_prec_round_assign(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn cos_prec_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cos_prec(0, 10);
}

#[test]
#[should_panic]
fn cos_prec_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cos_prec_ref(0, 10);
}

#[test]
#[should_panic]
fn cos_prec_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cos_prec_assign(0, 10);
}

#[test]
#[should_panic]
fn cos_prec_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cos_prec(10, 0);
}

#[test]
#[should_panic]
fn cos_prec_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cos_prec_ref(10, 0);
}

#[test]
#[should_panic]
fn cos_prec_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cos_prec_assign(10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn cos_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) = x.cos_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().cos_prec_round(prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.cos_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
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
            .cos_prec_round(prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
        // - f(-x) = f(x)
        let (z_alt, o_re_alt, o_im_alt) = (-&x).cos_prec_round(prec_re, prec_im, rm_re, rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - cos(x) = cosh(ix)
    let ix = ComplexBigExponentFloat {
        real: -&x.imaginary,
        imaginary: x.real.clone(),
    };
    let (z_alt, o_re_alt, o_im_alt) = ix.cosh_prec_round(prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - agrees with the functions of a `BigExponentFloat` on the axes
    if x.imaginary == 0u32 {
        let (y, o) = x.real.cos_prec_round_ref(prec_re, rm_re);
        assert_eq!(
            ComparableBigExponentFloatRef(&z.real),
            ComparableBigExponentFloatRef(&y)
        );
        assert_eq!(o_re, o);
    }
    if x.real == 0u32 {
        let (y, o) = x.imaginary.cosh_prec_round_ref(prec_re, rm_re);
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
        let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::cos_gaussian_rational_prec_round(
            q, prec_re, prec_im, rm_re, rm_im,
        );
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn cos_prec_round_properties() {
    complex_big_exponent_float_cosh_part_precs_and_rms_gen().test_properties(cos_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn cos_prec_helper((x, prec_re, prec_im): (ComplexBigExponentFloat, u64, u64)) {
    let (z, o_re, o_im) = x.cos_prec_ref(prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().cos_prec(prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.cos_prec_assign(prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = x.cos_prec_round_ref(prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn cos_prec_properties() {
    complex_big_exponent_float_part_precs_gen_var_2().test_properties(cos_prec_helper);
}

// Inputs for which a part of the result is extremely close to a number with few bits, and other
// values that need care.
#[test]
fn cos_extreme() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.cos_prec_round(5, 10, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_big_exponent_float",
            "({:#x}).cos_prec_round(5, 10, {rm_re}, {rm_im}) = ({z:#x}, {o_re:?}, {o_im:?})",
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
        "0.f8-f.fcE-20000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.0-1.0E-20000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "0.f8-1.0E-20000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.0-f.fcE-20000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0-1.0E-20000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.0-2.0E-20000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.1-2.01E-20000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Down,
        Up,
        "1.0-2.01E-20000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Up,
        Down,
        "1.1-2.0E-20000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0-2.0E-20000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "2.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.f8-1.ff8E-20000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "2.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.0-2.0E-20000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "2.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "0.f8-2.0E-20000000000000000000000i",
        Less,
        Less,
    );
    test(
        "2.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.0-1.ff8E-20000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "2.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0-2.0E-20000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "2.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.0-6.0E-20000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "2.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.1-6.02E-20000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "2.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Down,
        Up,
        "1.0-6.02E-20000000000000000000000i",
        Less,
        Less,
    );
    test(
        "2.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Up,
        Down,
        "1.1-6.0E-20000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "2.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0-6.0E-20000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.f8-5.feE-20000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.0-6.0E-20000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "3.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Down,
        Up,
        "0.f8-6.0E-20000000000000000000000i",
        Less,
        Less,
    );
    test(
        "3.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Up,
        Down,
        "1.0-5.feE-20000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0-6.0E-20000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000-1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.f8+1.0E-20000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000-1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.0+f.fcE-20000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000-1.0E-10000000000000000000000i",
        Down,
        Up,
        "0.f8+1.0E-20000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000-1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.0+f.fcE-20000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000-1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0+1.0E-20000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "-1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.0+1.008E-30000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "-1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.1+1.0E-30000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.0+1.008E-30000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "-1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.1+1.0E-30000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0+1.0E-30000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-20000000000000000000000i",
        Floor,
        Ceiling,
        "0.f8-f.fcE-30000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-20000000000000000000000i",
        Ceiling,
        Floor,
        "1.0-1.0E-30000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-20000000000000000000000i",
        Down,
        Up,
        "0.f8-1.0E-30000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-20000000000000000000000i",
        Up,
        Down,
        "1.0-f.fcE-30000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-20000000000000000000000i",
        Nearest,
        Nearest,
        "1.0-1.0E-30000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.88-d.74E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "0.9-d.78E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "0.88-d.78E-10000000000000000000001i",
        Less,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "0.9-d.74E-10000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "0.88-d.78E-10000000000000000000001i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Floor,
        Ceiling,
        "1.8-1.2c8E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Ceiling,
        Floor,
        "1.9-1.2dE-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Down,
        Up,
        "1.8-1.2dE-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Up,
        Down,
        "1.9-1.2c8E-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Nearest,
        Nearest,
        "1.9-1.2dE-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000",
        Floor,
        Ceiling,
        "0.f8",
        Less,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000",
        Ceiling,
        Floor,
        "1.0",
        Greater,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000",
        Down,
        Up,
        "0.f8",
        Less,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000",
        Up,
        Down,
        "1.0",
        Greater,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000",
        Nearest,
        Nearest,
        "1.0",
        Greater,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.0",
        Less,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.1",
        Greater,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.0",
        Less,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.1",
        Greater,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0",
        Less,
        Equal,
    );
    test(
        "-1.0E-10000000000000000000000-0.8i",
        Floor,
        Ceiling,
        "1.2-8.54E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000-0.8i",
        Ceiling,
        Floor,
        "1.3-8.58E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "-1.0E-10000000000000000000000-0.8i",
        Down,
        Up,
        "1.2-8.58E-10000000000000000000001i",
        Less,
        Less,
    );
    test(
        "-1.0E-10000000000000000000000-0.8i",
        Up,
        Down,
        "1.3-8.54E-10000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000-0.8i",
        Nearest,
        Nearest,
        "1.2-8.58E-10000000000000000000001i",
        Less,
        Less,
    );
    test(
        "0.00001+0.00001i",
        Floor,
        Ceiling,
        "0.f8-f.fcE-11i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.00001i",
        Ceiling,
        Floor,
        "1.0-1.0E-10i",
        Greater,
        Less,
    );
    test("0.00001+0.00001i", Down, Up, "0.f8-1.0E-10i", Less, Less);
    test(
        "0.00001+0.00001i",
        Up,
        Down,
        "1.0-f.fcE-11i",
        Greater,
        Greater,
    );
    test(
        "0.00001+0.00001i",
        Nearest,
        Nearest,
        "1.0-1.0E-10i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.000010000000001i",
        Floor,
        Ceiling,
        "1.0-1.0E-10i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.000010000000001i",
        Ceiling,
        Floor,
        "1.1-1.008E-10i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.000010000000001i",
        Down,
        Up,
        "1.0-1.008E-10i",
        Less,
        Less,
    );
    test(
        "0.00001+0.000010000000001i",
        Up,
        Down,
        "1.1-1.0E-10i",
        Greater,
        Greater,
    );
    test(
        "0.00001+0.000010000000001i",
        Nearest,
        Nearest,
        "1.0-1.0E-10i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.0000100000000000000000000001i",
        Floor,
        Ceiling,
        "0.f8-f.fcE-11i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.0000100000000000000000000001i",
        Ceiling,
        Floor,
        "1.0-1.0E-10i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.0000100000000000000000000001i",
        Down,
        Up,
        "0.f8-1.0E-10i",
        Less,
        Less,
    );
    test(
        "0.00001+0.0000100000000000000000000001i",
        Up,
        Down,
        "1.0-f.fcE-11i",
        Greater,
        Greater,
    );
    test(
        "0.00001+0.0000100000000000000000000001i",
        Nearest,
        Nearest,
        "1.0-1.0E-10i",
        Greater,
        Less,
    );
    test(
        "-5.0E-10+3.0E-10i",
        Floor,
        Ceiling,
        "0.f8+f.0E-20i",
        Less,
        Greater,
    );
    test(
        "-5.0E-10+3.0E-10i",
        Ceiling,
        Floor,
        "1.0+e.fcE-20i",
        Greater,
        Less,
    );
    test(
        "-5.0E-10+3.0E-10i",
        Down,
        Up,
        "0.f8+f.0E-20i",
        Less,
        Greater,
    );
    test(
        "-5.0E-10+3.0E-10i",
        Up,
        Down,
        "1.0+e.fcE-20i",
        Greater,
        Less,
    );
    test(
        "-5.0E-10+3.0E-10i",
        Nearest,
        Nearest,
        "1.0+f.0E-20i",
        Greater,
        Greater,
    );
    test(
        "0.00002+0.00001i",
        Floor,
        Ceiling,
        "0.f8-1.ff8E-10i",
        Less,
        Greater,
    );
    test(
        "0.00002+0.00001i",
        Ceiling,
        Floor,
        "1.0-2.0E-10i",
        Greater,
        Less,
    );
    test("0.00002+0.00001i", Down, Up, "0.f8-2.0E-10i", Less, Less);
    test(
        "0.00002+0.00001i",
        Up,
        Down,
        "1.0-1.ff8E-10i",
        Greater,
        Greater,
    );
    test(
        "0.00002+0.00001i",
        Nearest,
        Nearest,
        "1.0-2.0E-10i",
        Greater,
        Less,
    );
    test("1.0+1.0i", Floor, Ceiling, "0.d-0.fdi", Less, Greater);
    test("1.0+1.0i", Ceiling, Floor, "0.d8-0.fd4i", Greater, Less);
    test("1.0+1.0i", Down, Up, "0.d-0.fd4i", Less, Less);
    test("1.0+1.0i", Up, Down, "0.d8-0.fdi", Greater, Greater);
    test("1.0+1.0i", Nearest, Nearest, "0.d8-0.fd4i", Greater, Less);
    test("1.0", Floor, Ceiling, "0.88", Less, Equal);
    test("1.0", Ceiling, Floor, "0.9", Greater, Equal);
    test("1.0", Down, Up, "0.88", Less, Equal);
    test("1.0", Up, Down, "0.9", Greater, Equal);
    test("1.0", Nearest, Nearest, "0.88", Less, Equal);
    test("1.8i", Floor, Ceiling, "2.4", Less, Equal);
    test("1.8i", Ceiling, Floor, "2.6", Greater, Equal);
    test("1.8i", Down, Up, "2.4", Less, Equal);
    test("1.8i", Up, Down, "2.6", Greater, Equal);
    test("1.8i", Nearest, Nearest, "2.6", Greater, Equal);
    test("3.0+4.0i", Floor, Ceiling, "-1c.0-3.d9i", Less, Greater);
    test("3.0+4.0i", Ceiling, Floor, "-1b.0-3.dai", Greater, Less);
    test("3.0+4.0i", Down, Up, "-1b.0-3.dai", Greater, Less);
    test("3.0+4.0i", Up, Down, "-1c.0-3.d9i", Less, Greater);
    test("3.0+4.0i", Nearest, Nearest, "-1b.0-3.dai", Greater, Less);
    test("1.0E+20+1.0i", Floor, Ceiling, "0.c8+1.028i", Less, Greater);
    test("1.0E+20+1.0i", Ceiling, Floor, "0.d+1.02i", Greater, Less);
    test("1.0E+20+1.0i", Down, Up, "0.c8+1.028i", Less, Greater);
    test("1.0E+20+1.0i", Up, Down, "0.d+1.02i", Greater, Less);
    test("1.0E+20+1.0i", Nearest, Nearest, "0.c8+1.02i", Less, Less);
    test(
        "1.0+1.0E+6i",
        Floor,
        Ceiling,
        "1.5E+6051101-2.1aE+6051101i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E+6i",
        Ceiling,
        Floor,
        "1.6E+6051101-2.1bE+6051101i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E+6i",
        Down,
        Up,
        "1.5E+6051101-2.1bE+6051101i",
        Less,
        Less,
    );
    test(
        "1.0+1.0E+6i",
        Up,
        Down,
        "1.6E+6051101-2.1aE+6051101i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0E+6i",
        Nearest,
        Nearest,
        "1.6E+6051101-2.1bE+6051101i",
        Greater,
        Less,
    );
    test(
        "1.0E+30+1.0E+30i",
        Floor,
        Ceiling,
        "-1.0E+479417659432418521236688814732512927-6.58E+479417659432418521236688814732512926i",
        Less,
        Greater,
    );
    test(
        "1.0E+30+1.0E+30i",
        Ceiling,
        Floor,
        "-f.8E+479417659432418521236688814732512926-6.5aE+479417659432418521236688814732512926i",
        Greater,
        Less,
    );
    test(
        "1.0E+30+1.0E+30i",
        Down,
        Up,
        "-f.8E+479417659432418521236688814732512926-6.5aE+479417659432418521236688814732512926i",
        Greater,
        Less,
    );
    test(
        "1.0E+30+1.0E+30i",
        Up,
        Down,
        "-1.0E+479417659432418521236688814732512927-6.58E+479417659432418521236688814732512926i",
        Less,
        Greater,
    );
    test(
        "1.0E+30+1.0E+30i",
        Nearest,
        Nearest,
        "-f.8E+479417659432418521236688814732512926-6.58E+479417659432418521236688814732512926i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000-1.0E+30i",
        Floor,
        Ceiling,
        "1.0E+479417659432418521236688814732512927+1.0dE+479417659432408521236688814732512927i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000-1.0E+30i",
        Ceiling,
        Floor,
        "1.1E+479417659432418521236688814732512927+1.0c8E+479417659432408521236688814732512927i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000-1.0E+30i",
        Down,
        Up,
        "1.0E+479417659432418521236688814732512927+1.0dE+479417659432408521236688814732512927i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000-1.0E+30i",
        Up,
        Down,
        "1.1E+479417659432418521236688814732512927+1.0c8E+479417659432408521236688814732512927i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000-1.0E+30i",
        Nearest,
        Nearest,
        "1.1E+479417659432418521236688814732512927+1.0c8E+479417659432408521236688814732512927i",
        Greater,
        Less,
    );
}
