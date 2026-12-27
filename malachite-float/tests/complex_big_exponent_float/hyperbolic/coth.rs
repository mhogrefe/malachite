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
fn test_coth_prec_round() {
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
        let (o_re_alt, o_im_alt) = z_alt.coth_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.coth_prec_round_ref(prec_re, prec_im, rm_re, rm_im),
            x.coth_prec_round(prec_re, prec_im, rm_re, rm_im),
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
        "1.0-1.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Ceiling,
        Floor,
        "2.0-2.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Down,
        Up,
        "1.0-2.0i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Up,
        Down,
        "2.0-1.0i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Nearest,
        Nearest,
        "1.0-1.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Floor,
        Ceiling,
        "1.0-1.3186088533653512167376530419310i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Ceiling,
        Floor,
        "2.0-1.318608853365351216737653041933i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Down,
        Up,
        "1.0-1.318608853365351216737653041933i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Up,
        Down,
        "2.0-1.3186088533653512167376530419310i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Nearest,
        Nearest,
        "1.0-1.318608853365351216737653041933i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Floor,
        Ceiling,
        "1.2624736669517719421963438009592-1.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Ceiling,
        Floor,
        "1.262473666951771942196343800961-2.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Down,
        Up,
        "1.2624736669517719421963438009592-2.0i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Up,
        Down,
        "1.262473666951771942196343800961-1.0i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Nearest,
        Nearest,
        "1.2624736669517719421963438009592-1.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Floor,
        Ceiling,
        "1.2624722-1.318608853365351i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Ceiling,
        Floor,
        "1.262474-1.3186088533653513i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Down,
        Up,
        "1.2624722-1.3186088533653513i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Up,
        Down,
        "1.262474-1.318608853365351i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Nearest,
        Nearest,
        "1.262474-1.3186088533653513i",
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
    test("1.0", 10, 5, Nearest, Floor, "1.31", Less, Equal);
    test("1.0-0.0i", 10, 5, Nearest, Floor, "1.31", Less, Equal);
    test("-1.0", 10, 5, Nearest, Floor, "-1.31", Greater, Equal);
    test("-1.0-0.0i", 10, 5, Nearest, Floor, "-1.31", Greater, Equal);
    test("1.0i", 10, 5, Nearest, Floor, "-0.656i", Equal, Less);
    test("-1.0i", 10, 5, Nearest, Floor, "0.62i", Equal, Less);
    test(
        "-1.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.86816-0.22i",
        Less,
        Less,
    );
    test(
        "-1.0-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.86816+0.211i",
        Less,
        Less,
    );
    test("-2.0", 10, 5, Nearest, Floor, "-1.0371", Greater, Equal);
    test(
        "-2.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.0371",
        Greater,
        Equal,
    );
    test("-3.0-0.0i", 10, 5, Nearest, Floor, "-1.0059", Less, Equal);
    test(
        "-2.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.984-0.0332i",
        Less,
        Less,
    );
    test("2.0", 10, 5, Nearest, Floor, "1.0371", Less, Equal);
    test(
        "0.5-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "1.172+0.812i",
        Less,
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
    test("-0.5", 10, 5, Nearest, Floor, "-2.164", Less, Equal);
    test(
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.99902-0.00513i",
        Less,
        Less,
    );
    test(
        "0.6+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "0.8242-0.531i",
        Less,
        Less,
    );
    test(
        "-0.4+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "-0.64551-0.719i",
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
    test("-0.0+2.0i", 10, 5, Nearest, Floor, "0.453i", Equal, Less);
    test("0.0-2.0i", 10, 5, Nearest, Floor, "-0.469i", Equal, Less);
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
        "-1.766-0.75i",
        Greater,
        Less,
    );
    test("0.0", 10, 1, Exact, Exact, "NaN+NaN*i", Equal, Equal);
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
    test("2.0i", 10, 1, Exact, Floor, "0.25i", Equal, Less);
    test("2.0", 10, 1, Floor, Exact, "1.0371", Less, Equal);
}

#[test]
fn test_coth_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexBigExponentFloat::from_str(s).unwrap();
            let mut z_alt = x.clone();
            let (o_re_alt, o_im_alt) = z_alt.coth_prec_assign(prec_re, prec_im);
            for (z, o_re, o_im) in [
                x.coth_prec_ref(prec_re, prec_im),
                x.coth_prec(prec_re, prec_im),
                (z_alt, o_re_alt, o_im_alt),
            ] {
                assert!(z.is_valid());
                assert_eq!(z.to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("0.33333333-2.7182818i", 1, 1, "1.0-1.0i", Less, Greater);
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        "1.0-1.318608853365351216737653041933i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        "1.2624736669517719421963438009592-1.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        "1.262474-1.3186088533653513i",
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
    test("0.0", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-0.0", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-0.0-0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0", 10, 5, "1.31", Less, Equal);
    test("1.0-0.0i", 10, 5, "1.31", Less, Equal);
    test("-1.0", 10, 5, "-1.31", Greater, Equal);
    test("-1.0-0.0i", 10, 5, "-1.31", Greater, Equal);
    test("1.0i", 10, 5, "-0.656i", Equal, Less);
    test("-1.0i", 10, 5, "0.656i", Equal, Greater);
    test("-1.0+1.0i", 10, 5, "-0.86816-0.22i", Less, Less);
    test("-1.0-1.0i", 10, 5, "-0.86816+0.22i", Less, Greater);
    test("-2.0", 10, 5, "-1.0371", Greater, Equal);
    test("-2.0-0.0i", 10, 5, "-1.0371", Greater, Equal);
    test("-3.0-0.0i", 10, 5, "-1.0059", Less, Equal);
    test("-2.0+1.0i", 10, 5, "-0.984-0.0332i", Less, Less);
    test("2.0", 10, 5, "1.0371", Less, Equal);
    test("0.5-0.5i", 10, 5, "1.172+0.844i", Less, Greater);
    test("1.0e-30-1.0e-30i", 10, 5, "5.0075e29+4.95e29i", Less, Less);
    test("-0.5", 10, 5, "-2.164", Less, Equal);
    test("3.0+4.0i", 10, 5, "0.99902-0.0049i", Less, Greater);
    test("0.6+0.8i", 10, 5, "0.8242-0.50i", Less, Greater);
    test("-0.4+0.8i", 10, 5, "-0.64551-0.719i", Less, Less);
    test("-0.0+Infinity*i", 10, 5, "NaN*i", Equal, Equal);
    test("0.0-Infinity*i", 10, 5, "NaN*i", Equal, Equal);
    test("-0.0+NaN*i", 10, 5, "NaN*i", Equal, Equal);
    test("-1.0-Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-0.0+2.0i", 10, 5, "0.453i", Equal, Less);
    test("0.0-2.0i", 10, 5, "-0.453i", Equal, Greater);
    test("NaN+Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity+2.0i", 10, 5, "1.0", Equal, Equal);
    test("-Infinity-2.0i", 10, 5, "-1.0", Equal, Equal);
    test("2.0+Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-2.0-Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-0.5+0.25i", 10, 5, "-1.766-0.719i", Greater, Greater);
}

#[test]
#[should_panic]
fn coth_prec_round_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.coth_prec_round(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn coth_prec_round_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.coth_prec_round_ref(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn coth_prec_round_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.coth_prec_round_assign(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn coth_prec_round_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.coth_prec_round(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn coth_prec_round_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.coth_prec_round_ref(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn coth_prec_round_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.coth_prec_round_assign(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn coth_prec_round_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.coth_prec_round(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn coth_prec_round_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.coth_prec_round_ref(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn coth_prec_round_assign_fail_3() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.coth_prec_round_assign(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn coth_prec_round_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.coth_prec_round(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn coth_prec_round_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.coth_prec_round_ref(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn coth_prec_round_assign_fail_4() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.coth_prec_round_assign(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn coth_prec_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.coth_prec(0, 10);
}

#[test]
#[should_panic]
fn coth_prec_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.coth_prec_ref(0, 10);
}

#[test]
#[should_panic]
fn coth_prec_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.coth_prec_assign(0, 10);
}

#[test]
#[should_panic]
fn coth_prec_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.coth_prec(10, 0);
}

#[test]
#[should_panic]
fn coth_prec_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.coth_prec_ref(10, 0);
}

#[test]
#[should_panic]
fn coth_prec_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.coth_prec_assign(10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn coth_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) = x.coth_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().coth_prec_round(prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.coth_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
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
            .coth_prec_round(prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
        // - f(-x) = -f(x)
        let (z_alt, o_re_alt, o_im_alt) = (-&x).coth_prec_round(prec_re, prec_im, -rm_re, -rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&-&z)
        );
        assert_eq!(o_re_alt, o_re.reverse());
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - agrees with the functions of a `BigExponentFloat` on the axes
    if x.imaginary == 0u32 && x.real != 0u32 {
        let (y, o) = x.real.coth_prec_round_ref(prec_re, rm_re);
        assert_eq!(
            ComparableBigExponentFloatRef(&z.real),
            ComparableBigExponentFloatRef(&y)
        );
        assert_eq!(o_re, o);
    }
    if x.real == 0u32 && x.imaginary != 0u32 {
        let (y, o) = x.imaginary.cot_prec_round_ref(prec_im, -rm_im);
        assert_eq!(
            ComparableBigExponentFloatRef(&z.imaginary),
            ComparableBigExponentFloatRef(&-y)
        );
        assert_eq!(o_im, o.reverse());
    }
    if x.real.is_finite()
        && x.imaginary.is_finite()
        && big_exponent_float_exponent_is_small(&x.real)
        && big_exponent_float_exponent_is_small(&x.imaginary)
        && (x.real != 0u32 || x.imaginary != 0u32)
    {
        // - agrees with the function of a `GaussianRational`, except for the signs of zeros
        let q = GaussianRational::try_from(&x).unwrap();
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::coth_gaussian_rational_prec_round(
                q, prec_re, prec_im, rm_re, rm_im,
            );
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn coth_prec_round_properties() {
    complex_big_exponent_float_tanh_part_precs_and_rms_gen()
        .test_properties(coth_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn coth_prec_helper((x, prec_re, prec_im): (ComplexBigExponentFloat, u64, u64)) {
    let (z, o_re, o_im) = x.coth_prec_ref(prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().coth_prec(prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.coth_prec_assign(prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = x.coth_prec_round_ref(prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn coth_prec_properties() {
    complex_big_exponent_float_part_precs_gen_var_2().test_properties(coth_prec_helper);
}

// Inputs for which a part of the result is extremely close to a number with few bits, and other
// values that need care.
#[test]
fn coth_extreme() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.coth_prec_round(5, 10, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_big_exponent_float",
            "({:#x}).coth_prec_round(5, 10, {rm_re}, {rm_im}) = ({z:#x}, {o_re:?}, {o_im:?})",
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
        "8.0E+9999999999999999999999-7.feE+9999999999999999999999i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "8.8E+9999999999999999999999-8.0E+9999999999999999999999i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "8.0E+9999999999999999999999-8.0E+9999999999999999999999i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "8.8E+9999999999999999999999-7.feE+9999999999999999999999i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "8.0E+9999999999999999999999-8.0E+9999999999999999999999i",
        Less,
        Less,
    );
    test(
        "2.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "6.4E+9999999999999999999999-3.33E+9999999999999999999999i",
        Less,
        Greater,
    );
    test(
        "2.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "6.8E+9999999999999999999999-3.34E+9999999999999999999999i",
        Greater,
        Less,
    );
    test(
        "2.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "6.4E+9999999999999999999999-3.34E+9999999999999999999999i",
        Less,
        Less,
    );
    test(
        "2.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "6.8E+9999999999999999999999-3.33E+9999999999999999999999i",
        Greater,
        Greater,
    );
    test(
        "2.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "6.8E+9999999999999999999999-3.33E+9999999999999999999999i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "3.2E+9999999999999999999999-6.66E+9999999999999999999999i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "3.4E+9999999999999999999999-6.68E+9999999999999999999999i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Down,
        Up,
        "3.2E+9999999999999999999999-6.68E+9999999999999999999999i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Up,
        Down,
        "3.4E+9999999999999999999999-6.66E+9999999999999999999999i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "3.4E+9999999999999999999999-6.66E+9999999999999999999999i",
        Greater,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "3.aE+9999999999999999999999-2.76E+9999999999999999999999i",
        Less,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "3.cE+9999999999999999999999-2.77E+9999999999999999999999i",
        Greater,
        Less,
    );
    test(
        "3.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Down,
        Up,
        "3.aE+9999999999999999999999-2.77E+9999999999999999999999i",
        Less,
        Less,
    );
    test(
        "3.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Up,
        Down,
        "3.cE+9999999999999999999999-2.76E+9999999999999999999999i",
        Greater,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "3.cE+9999999999999999999999-2.76E+9999999999999999999999i",
        Greater,
        Greater,
    );
    test(
        "2.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "2.6E+9999999999999999999999-3.b1E+9999999999999999999999i",
        Less,
        Greater,
    );
    test(
        "2.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "2.8E+9999999999999999999999-3.b2E+9999999999999999999999i",
        Greater,
        Less,
    );
    test(
        "2.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Down,
        Up,
        "2.6E+9999999999999999999999-3.b2E+9999999999999999999999i",
        Less,
        Less,
    );
    test(
        "2.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Up,
        Down,
        "2.8E+9999999999999999999999-3.b1E+9999999999999999999999i",
        Greater,
        Greater,
    );
    test(
        "2.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "2.8E+9999999999999999999999-3.b1E+9999999999999999999999i",
        Greater,
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "-8.8E+9999999999999999999999-7.feE+9999999999999999999999i",
        Less,
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "-8.0E+9999999999999999999999-8.0E+9999999999999999999999i",
        Greater,
        Less,
    );
    test(
        "-1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "-8.0E+9999999999999999999999-8.0E+9999999999999999999999i",
        Greater,
        Less,
    );
    test(
        "-1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "-8.8E+9999999999999999999999-7.feE+9999999999999999999999i",
        Less,
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "-8.0E+9999999999999999999999-8.0E+9999999999999999999999i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000-1.0E-20000000000000000000000i",
        Floor,
        Ceiling,
        "f.8E+9999999999999999999999+1.0i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000-1.0E-20000000000000000000000i",
        Ceiling,
        Floor,
        "1.0E+10000000000000000000000+0.ffci",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000-1.0E-20000000000000000000000i",
        Down,
        Up,
        "f.8E+9999999999999999999999+1.0i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000-1.0E-20000000000000000000000i",
        Up,
        Down,
        "1.0E+10000000000000000000000+0.ffci",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000-1.0E-20000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E+10000000000000000000000+1.0i",
        Greater,
        Greater,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.f8-f.fcE+9999999999999999999999i",
        Less,
        Greater,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.0-1.0E+10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "0.f8-1.0E+10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.0-f.fcE+9999999999999999999999i",
        Greater,
        Greater,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0-1.0E+10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Floor,
        Ceiling,
        "1.6E-10000000000000000000000-0.a44i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Ceiling,
        Floor,
        "1.7E-10000000000000000000000-0.a48i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Down,
        Up,
        "1.6E-10000000000000000000000-0.a48i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Up,
        Down,
        "1.7E-10000000000000000000000-0.a44i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Nearest,
        Nearest,
        "1.7E-10000000000000000000000-0.a48i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.5-b.94E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.6-b.98E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.5-b.98E-10000000000000000000001i",
        Less,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.6-b.94E-10000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.5-b.94E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "-f.fcE+9999999999999999999999i",
        Equal,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "-1.0E+10000000000000000000000i",
        Equal,
        Less,
    );
    test(
        "1.0E-10000000000000000000000i",
        Down,
        Up,
        "-1.0E+10000000000000000000000i",
        Equal,
        Less,
    );
    test(
        "1.0E-10000000000000000000000i",
        Up,
        Down,
        "-f.fcE+9999999999999999999999i",
        Equal,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "-1.0E+10000000000000000000000i",
        Equal,
        Less,
    );
    test(
        "1.0E-10000000000000000000000",
        Floor,
        Ceiling,
        "1.0E+10000000000000000000000",
        Less,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000",
        Ceiling,
        Floor,
        "1.1E+10000000000000000000000",
        Greater,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000",
        Down,
        Up,
        "1.0E+10000000000000000000000",
        Less,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000",
        Up,
        Down,
        "1.1E+10000000000000000000000",
        Greater,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000",
        Nearest,
        Nearest,
        "1.0E+10000000000000000000000",
        Less,
        Equal,
    );
    test(
        "-0.8-1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "-2.4+3.afE-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "-0.8-1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "-2.2+3.aeE-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-0.8-1.0E-10000000000000000000000i",
        Down,
        Up,
        "-2.2+3.afE-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "-0.8-1.0E-10000000000000000000000i",
        Up,
        Down,
        "-2.4+3.aeE-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "-0.8-1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "-2.2+3.afE-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "0.00001+0.00001i",
        Floor,
        Ceiling,
        "8.0E+4-7.feE+4i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.00001i",
        Ceiling,
        Floor,
        "8.8E+4-8.0E+4i",
        Greater,
        Less,
    );
    test("0.00001+0.00001i", Down, Up, "8.0E+4-8.0E+4i", Less, Less);
    test(
        "0.00001+0.00001i",
        Up,
        Down,
        "8.8E+4-7.feE+4i",
        Greater,
        Greater,
    );
    test(
        "0.00001+0.00001i",
        Nearest,
        Nearest,
        "8.0E+4-8.0E+4i",
        Less,
        Less,
    );
    test(
        "0.000010000000001+0.00001i",
        Floor,
        Ceiling,
        "8.0E+4-7.feE+4i",
        Less,
        Greater,
    );
    test(
        "0.000010000000001+0.00001i",
        Ceiling,
        Floor,
        "8.8E+4-8.0E+4i",
        Greater,
        Less,
    );
    test(
        "0.000010000000001+0.00001i",
        Down,
        Up,
        "8.0E+4-8.0E+4i",
        Less,
        Less,
    );
    test(
        "0.000010000000001+0.00001i",
        Up,
        Down,
        "8.8E+4-7.feE+4i",
        Greater,
        Greater,
    );
    test(
        "0.000010000000001+0.00001i",
        Nearest,
        Nearest,
        "8.0E+4-8.0E+4i",
        Less,
        Less,
    );
    test(
        "0.0000100000000000000000000001+0.00001i",
        Floor,
        Ceiling,
        "8.0E+4-7.feE+4i",
        Less,
        Greater,
    );
    test(
        "0.0000100000000000000000000001+0.00001i",
        Ceiling,
        Floor,
        "8.8E+4-8.0E+4i",
        Greater,
        Less,
    );
    test(
        "0.0000100000000000000000000001+0.00001i",
        Down,
        Up,
        "8.0E+4-8.0E+4i",
        Less,
        Less,
    );
    test(
        "0.0000100000000000000000000001+0.00001i",
        Up,
        Down,
        "8.8E+4-7.feE+4i",
        Greater,
        Greater,
    );
    test(
        "0.0000100000000000000000000001+0.00001i",
        Nearest,
        Nearest,
        "8.0E+4-8.0E+4i",
        Less,
        Less,
    );
    test(
        "3.0E-10-5.0E-10i",
        Floor,
        Ceiling,
        "1.6E+9+2.5bE+9i",
        Less,
        Greater,
    );
    test(
        "3.0E-10-5.0E-10i",
        Ceiling,
        Floor,
        "1.7E+9+2.5aE+9i",
        Greater,
        Less,
    );
    test(
        "3.0E-10-5.0E-10i",
        Down,
        Up,
        "1.6E+9+2.5bE+9i",
        Less,
        Greater,
    );
    test(
        "3.0E-10-5.0E-10i",
        Up,
        Down,
        "1.7E+9+2.5aE+9i",
        Greater,
        Less,
    );
    test(
        "3.0E-10-5.0E-10i",
        Nearest,
        Nearest,
        "1.7E+9+2.5aE+9i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.00002i",
        Floor,
        Ceiling,
        "3.2E+4-6.66E+4i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.00002i",
        Ceiling,
        Floor,
        "3.4E+4-6.68E+4i",
        Greater,
        Less,
    );
    test("0.00001+0.00002i", Down, Up, "3.2E+4-6.68E+4i", Less, Less);
    test(
        "0.00001+0.00002i",
        Up,
        Down,
        "3.4E+4-6.66E+4i",
        Greater,
        Greater,
    );
    test(
        "0.00001+0.00002i",
        Nearest,
        Nearest,
        "3.4E+4-6.66E+4i",
        Greater,
        Greater,
    );
    test("1.0+1.0i", Floor, Ceiling, "0.d8-0.37bi", Less, Greater);
    test("1.0+1.0i", Ceiling, Floor, "0.e-0.37ci", Greater, Less);
    test("1.0+1.0i", Down, Up, "0.d8-0.37ci", Less, Less);
    test("1.0+1.0i", Up, Down, "0.e-0.37bi", Greater, Greater);
    test("1.0+1.0i", Nearest, Nearest, "0.e-0.37bi", Greater, Greater);
    test("1.0i", Floor, Ceiling, "-0.a44i", Equal, Greater);
    test("1.0i", Ceiling, Floor, "-0.a48i", Equal, Less);
    test("1.0i", Down, Up, "-0.a48i", Equal, Less);
    test("1.0i", Up, Down, "-0.a44i", Equal, Greater);
    test("1.0i", Nearest, Nearest, "-0.a48i", Equal, Less);
    test("1.8", Floor, Ceiling, "1.1", Less, Equal);
    test("1.8", Ceiling, Floor, "1.2", Greater, Equal);
    test("1.8", Down, Up, "1.1", Less, Equal);
    test("1.8", Up, Down, "1.2", Greater, Equal);
    test("1.8", Nearest, Nearest, "1.2", Greater, Equal);
    test("4.0+3.0i", Floor, Ceiling, "1.0+0.000c4ci", Less, Greater);
    test("4.0+3.0i", Ceiling, Floor, "1.1+0.000c48i", Greater, Less);
    test("4.0+3.0i", Down, Up, "1.0+0.000c4ci", Less, Greater);
    test("4.0+3.0i", Up, Down, "1.1+0.000c48i", Greater, Less);
    test("4.0+3.0i", Nearest, Nearest, "1.0+0.000c4ci", Less, Greater);
    test(
        "1.0E+6+1.0i",
        Floor,
        Ceiling,
        "0.f8-1.29E-12102203i",
        Less,
        Greater,
    );
    test(
        "1.0E+6+1.0i",
        Ceiling,
        Floor,
        "1.0-1.298E-12102203i",
        Greater,
        Less,
    );
    test("1.0E+6+1.0i", Down, Up, "0.f8-1.298E-12102203i", Less, Less);
    test(
        "1.0E+6+1.0i",
        Up,
        Down,
        "1.0-1.29E-12102203i",
        Greater,
        Greater,
    );
    test(
        "1.0E+6+1.0i",
        Nearest,
        Nearest,
        "1.0-1.298E-12102203i",
        Greater,
        Less,
    );
    test(
        "-1.0E+30+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "-1.1-e.84E-958835318864847042473377629465025855i",
        Less,
        Greater,
    );
    test(
        "-1.0E+30+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "-1.0-e.88E-958835318864847042473377629465025855i",
        Greater,
        Less,
    );
    test(
        "-1.0E+30+1.0E-10000000000000000000000i",
        Down,
        Up,
        "-1.0-e.88E-958835318864847042473377629465025855i",
        Greater,
        Less,
    );
    test(
        "-1.0E+30+1.0E-10000000000000000000000i",
        Up,
        Down,
        "-1.1-e.84E-958835318864847042473377629465025855i",
        Less,
        Greater,
    );
    test(
        "-1.0E+30+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "-1.0-e.88E-958835318864847042473377629465025855i",
        Greater,
        Less,
    );
    test(
        "0.8-1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "2.2+3.afE-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "0.8-1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "2.4+3.aeE-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "0.8-1.0E-10000000000000000000000i",
        Down,
        Up,
        "2.2+3.afE-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "0.8-1.0E-10000000000000000000000i",
        Up,
        Down,
        "2.4+3.aeE-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "0.8-1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "2.2+3.afE-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "100.0+1.0i",
        Floor,
        Ceiling,
        "0.f8-4.9aE-185i",
        Less,
        Greater,
    );
    test(
        "100.0+1.0i",
        Ceiling,
        Floor,
        "1.0-4.9cE-185i",
        Greater,
        Less,
    );
    test("100.0+1.0i", Down, Up, "0.f8-4.9cE-185i", Less, Less);
    test("100.0+1.0i", Up, Down, "1.0-4.9aE-185i", Greater, Greater);
    test(
        "100.0+1.0i",
        Nearest,
        Nearest,
        "1.0-4.9aE-185i",
        Greater,
        Greater,
    );
    test(
        "100.0+0.8i",
        Floor,
        Ceiling,
        "1.0-4.42E-185i",
        Less,
        Greater,
    );
    test(
        "100.0+0.8i",
        Ceiling,
        Floor,
        "1.1-4.44E-185i",
        Greater,
        Less,
    );
    test("100.0+0.8i", Down, Up, "1.0-4.44E-185i", Less, Less);
    test("100.0+0.8i", Up, Down, "1.1-4.42E-185i", Greater, Greater);
    test(
        "100.0+0.8i",
        Nearest,
        Nearest,
        "1.0-4.42E-185i",
        Less,
        Greater,
    );
    test(
        "100.0+2.0i",
        Floor,
        Ceiling,
        "0.f8+3.d6E-185i",
        Less,
        Greater,
    );
    test(
        "100.0+2.0i",
        Ceiling,
        Floor,
        "1.0+3.d5E-185i",
        Greater,
        Less,
    );
    test("100.0+2.0i", Down, Up, "0.f8+3.d6E-185i", Less, Greater);
    test("100.0+2.0i", Up, Down, "1.0+3.d5E-185i", Greater, Less);
    test(
        "100.0+2.0i",
        Nearest,
        Nearest,
        "1.0+3.d5E-185i",
        Greater,
        Less,
    );
    test(
        "100.0+3.0i",
        Floor,
        Ceiling,
        "1.0+1.6a8E-185i",
        Less,
        Greater,
    );
    test(
        "100.0+3.0i",
        Ceiling,
        Floor,
        "1.1+1.6aE-185i",
        Greater,
        Less,
    );
    test("100.0+3.0i", Down, Up, "1.0+1.6a8E-185i", Less, Greater);
    test("100.0+3.0i", Up, Down, "1.1+1.6aE-185i", Greater, Less);
    test("100.0+3.0i", Nearest, Nearest, "1.0+1.6aE-185i", Less, Less);
    test(
        "-100.0+1.0i",
        Floor,
        Ceiling,
        "-1.0-4.9aE-185i",
        Less,
        Greater,
    );
    test(
        "-100.0+1.0i",
        Ceiling,
        Floor,
        "-0.f8-4.9cE-185i",
        Greater,
        Less,
    );
    test("-100.0+1.0i", Down, Up, "-0.f8-4.9cE-185i", Greater, Less);
    test("-100.0+1.0i", Up, Down, "-1.0-4.9aE-185i", Less, Greater);
    test(
        "-100.0+1.0i",
        Nearest,
        Nearest,
        "-1.0-4.9aE-185i",
        Less,
        Greater,
    );
    test(
        "100.0+c.90fdaa22i",
        Floor,
        Ceiling,
        "1.0+e.48E-194i",
        Less,
        Greater,
    );
    test(
        "100.0+c.90fdaa22i",
        Ceiling,
        Floor,
        "1.1+e.44E-194i",
        Greater,
        Less,
    );
    test(
        "100.0+c.90fdaa22i",
        Down,
        Up,
        "1.0+e.48E-194i",
        Less,
        Greater,
    );
    test(
        "100.0+c.90fdaa22i",
        Up,
        Down,
        "1.1+e.44E-194i",
        Greater,
        Less,
    );
    test(
        "100.0+c.90fdaa22i",
        Nearest,
        Nearest,
        "1.0+e.44E-194i",
        Less,
        Less,
    );
    test(
        "1.0+1.921fb54442d18469898cc517i",
        Floor,
        Ceiling,
        "0.c-b.8cE-27i",
        Less,
        Greater,
    );
    test(
        "1.0+1.921fb54442d18469898cc517i",
        Ceiling,
        Floor,
        "0.c8-b.9E-27i",
        Greater,
        Less,
    );
    test(
        "1.0+1.921fb54442d18469898cc517i",
        Down,
        Up,
        "0.c-b.9E-27i",
        Less,
        Less,
    );
    test(
        "1.0+1.921fb54442d18469898cc517i",
        Up,
        Down,
        "0.c8-b.8cE-27i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.921fb54442d18469898cc517i",
        Nearest,
        Nearest,
        "0.c-b.9E-27i",
        Less,
        Less,
    );
    test(
        "0.01+1.921fb54442d18469898cc517i",
        Floor,
        Ceiling,
        "0.00f8-1.b8E-26i",
        Less,
        Greater,
    );
    test(
        "0.01+1.921fb54442d18469898cc517i",
        Ceiling,
        Floor,
        "0.01-1.b88E-26i",
        Greater,
        Less,
    );
    test(
        "0.01+1.921fb54442d18469898cc517i",
        Down,
        Up,
        "0.00f8-1.b88E-26i",
        Less,
        Less,
    );
    test(
        "0.01+1.921fb54442d18469898cc517i",
        Up,
        Down,
        "0.01-1.b8E-26i",
        Greater,
        Greater,
    );
    test(
        "0.01+1.921fb54442d18469898cc517i",
        Nearest,
        Nearest,
        "0.01-1.b8E-26i",
        Greater,
        Greater,
    );
    test(
        "0.0000000001-1.921fb54442d18469898cc517i",
        Floor,
        Ceiling,
        "f.8E-11+1.b88E-26i",
        Less,
        Greater,
    );
    test(
        "0.0000000001-1.921fb54442d18469898cc517i",
        Ceiling,
        Floor,
        "1.0E-10+1.b8E-26i",
        Greater,
        Less,
    );
    test(
        "0.0000000001-1.921fb54442d18469898cc517i",
        Down,
        Up,
        "f.8E-11+1.b88E-26i",
        Less,
        Greater,
    );
    test(
        "0.0000000001-1.921fb54442d18469898cc517i",
        Up,
        Down,
        "1.0E-10+1.b8E-26i",
        Greater,
        Less,
    );
    test(
        "0.0000000001-1.921fb54442d18469898cc517i",
        Nearest,
        Nearest,
        "1.0E-10+1.b8E-26i",
        Greater,
        Less,
    );
    test(
        "0.0000000001+c.90fdaa22168c234c4c6628b8i",
        Floor,
        Ceiling,
        "1.0E+10+d.c4E-6i",
        Less,
        Greater,
    );
    test(
        "0.0000000001+c.90fdaa22168c234c4c6628b8i",
        Ceiling,
        Floor,
        "1.1E+10+d.cE-6i",
        Greater,
        Less,
    );
    test(
        "0.0000000001+c.90fdaa22168c234c4c6628b8i",
        Down,
        Up,
        "1.0E+10+d.c4E-6i",
        Less,
        Greater,
    );
    test(
        "0.0000000001+c.90fdaa22168c234c4c6628b8i",
        Up,
        Down,
        "1.1E+10+d.cE-6i",
        Greater,
        Less,
    );
    test(
        "0.0000000001+c.90fdaa22168c234c4c6628b8i",
        Nearest,
        Nearest,
        "1.0E+10+d.cE-6i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+6.8E-20000000000000000000001i",
        Floor,
        Ceiling,
        "1.0E+10000000000000000000000-0.67ei",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+6.8E-20000000000000000000001i",
        Ceiling,
        Floor,
        "1.1E+10000000000000000000000-0.68i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+6.8E-20000000000000000000001i",
        Down,
        Up,
        "1.0E+10000000000000000000000-0.68i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+6.8E-20000000000000000000001i",
        Up,
        Down,
        "1.1E+10000000000000000000000-0.67ei",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+6.8E-20000000000000000000001i",
        Nearest,
        Nearest,
        "1.0E+10000000000000000000000-0.68i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+6.9E-20000000000000000000001i",
        Floor,
        Ceiling,
        "1.0E+10000000000000000000000-0.68ei",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+6.9E-20000000000000000000001i",
        Ceiling,
        Floor,
        "1.1E+10000000000000000000000-0.69i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+6.9E-20000000000000000000001i",
        Down,
        Up,
        "1.0E+10000000000000000000000-0.69i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+6.9E-20000000000000000000001i",
        Up,
        Down,
        "1.1E+10000000000000000000000-0.68ei",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+6.9E-20000000000000000000001i",
        Nearest,
        Nearest,
        "1.0E+10000000000000000000000-0.69i",
        Less,
        Less,
    );
    test(
        "9.3E-20000000000000000000001+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.9-f.fcE+9999999999999999999999i",
        Less,
        Greater,
    );
    test(
        "9.3E-20000000000000000000001+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "0.98-1.0E+10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "9.3E-20000000000000000000001+1.0E-10000000000000000000000i",
        Down,
        Up,
        "0.9-1.0E+10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "9.3E-20000000000000000000001+1.0E-10000000000000000000000i",
        Up,
        Down,
        "0.98-f.fcE+9999999999999999999999i",
        Greater,
        Greater,
    );
    test(
        "9.3E-20000000000000000000001+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "0.9-1.0E+10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "9.4E-20000000000000000000001+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.9-f.fcE+9999999999999999999999i",
        Less,
        Greater,
    );
    test(
        "9.4E-20000000000000000000001+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "0.98-1.0E+10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "9.4E-20000000000000000000001+1.0E-10000000000000000000000i",
        Down,
        Up,
        "0.9-1.0E+10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "9.4E-20000000000000000000001+1.0E-10000000000000000000000i",
        Up,
        Down,
        "0.98-f.fcE+9999999999999999999999i",
        Greater,
        Greater,
    );
    test(
        "9.4E-20000000000000000000001+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "0.9-1.0E+10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000-6.8E-20000000000000000000001i",
        Floor,
        Ceiling,
        "1.0E+10000000000000000000000+0.68i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000-6.8E-20000000000000000000001i",
        Ceiling,
        Floor,
        "1.1E+10000000000000000000000+0.67ei",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000-6.8E-20000000000000000000001i",
        Down,
        Up,
        "1.0E+10000000000000000000000+0.68i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000-6.8E-20000000000000000000001i",
        Up,
        Down,
        "1.1E+10000000000000000000000+0.67ei",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000-6.8E-20000000000000000000001i",
        Nearest,
        Nearest,
        "1.0E+10000000000000000000000+0.68i",
        Less,
        Greater,
    );
    test("0.0", Floor, Ceiling, "NaN+NaN*i", Equal, Equal);
    test("0.0", Ceiling, Floor, "NaN+NaN*i", Equal, Equal);
    test("0.0", Down, Up, "NaN+NaN*i", Equal, Equal);
    test("0.0", Up, Down, "NaN+NaN*i", Equal, Equal);
    test("0.0", Nearest, Nearest, "NaN+NaN*i", Equal, Equal);
}

// Inputs that reach each branch of the computation.
#[test]
fn coth_branches() {
    let test = |s,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.coth_prec_round(prec_re, prec_im, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_big_exponent_float",
            "({:#x}).coth_prec_round({prec_re}, {prec_im}, {rm_re}, {rm_im}) = \
             ({z:#x}, {o_re:?}, {o_im:?})",
            ComplexBigExponentFloat::from_string_base(16, s).unwrap()
        );
        assert!(z.is_valid());
        assert_eq!(z.to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    // - a is 0
    test("1.0i", 5, 10, Ceiling, Up, "-0.a48i", Equal, Less);
    // - b is 0
    test("1.0", 5, 10, Nearest, Nearest, "1.5", Less, Equal);
    // - a and b are 0
    test("0.0", 5, 10, Floor, Exact, "NaN+NaN*i", Equal, Equal);
    // - a and b are tiny, and a number with few bits separates the real part from a / (a^2 + b^2),
    //   or is equal to the latter
    test(
        "0.00001+0.00001i",
        1,
        1,
        Ceiling,
        Up,
        "1.0E+5-8.0E+4i",
        Greater,
        Less,
    );
    test(
        "0.000000000093+0.00001i",
        20,
        5,
        Floor,
        Floor,
        "0.93-1.0E+5i",
        Less,
        Less,
    );
    test(
        "0.08+0.08i",
        1,
        1,
        Ceiling,
        Up,
        "2.0E+1-1.0E+1i",
        Greater,
        Less,
    );
    // - a and b are tiny, and a number with few bits separates the imaginary part from -b / (a^2 +
    //   b^2), or is equal to the latter
    test(
        "0.00001+0.00001i",
        5,
        10,
        Nearest,
        Nearest,
        "8.0E+4-8.0E+4i",
        Less,
        Less,
    );
    test(
        "0.00000fffffffffff+0.000000000000001i",
        1,
        1,
        Ceiling,
        Up,
        "2.0E+5-0.00001i",
        Greater,
        Less,
    );
    test(
        "0.08+0.08i",
        20,
        5,
        Floor,
        Floor,
        "10.02aa-1.0E+1i",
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
        "80000.00001-7ffff.fffffaaaaabi",
        Greater,
        Less,
    );
    test(
        "0.00003+0.00002i",
        40,
        64,
        Ceiling,
        Up,
        "3b13b.13b14c-27627.62761cb7cb8i",
        Greater,
        Less,
    );
    test(
        "0.000000000093+0.00001i",
        40,
        64,
        Ceiling,
        Up,
        "0.9300000001-fffff.fffff5641abi",
        Greater,
        Less,
    );
    // - a and b are tiny enough for one of the precisions only
    test(
        "0.00001+0.00001i",
        200,
        3,
        Nearest,
        Nearest,
        "80000.00000555555555560b60b60b60935e8b3e092ef955fbc-8.0E+4i",
        Less,
        Less,
    );
    test(
        "0.00003+0.00002i",
        200,
        3,
        Nearest,
        Nearest,
        "3b13b.13b14b13b13b13b46e46e46e32ad2ad2ad39e36b037d18-2.8E+4i",
        Greater,
        Less,
    );
    test(
        "0.000000000093+0.00001i",
        200,
        3,
        Nearest,
        Nearest,
        "0.93000000000087b5000019c826bf8fc80240ae68123ce8b744-1.0E+5i",
        Less,
        Less,
    );
    // - a and b are tiny, and the real part is slightly farther from 0 than a / (a^2 + b^2)
    test(
        "0.00003+0.00002i",
        1,
        1,
        Ceiling,
        Up,
        "4.0E+4-4.0E+4i",
        Greater,
        Less,
    );
    test(
        "0.000000000093+0.00001i",
        1,
        1,
        Ceiling,
        Up,
        "1.0-1.0E+5i",
        Greater,
        Less,
    );
    test(
        "0.000000000094+0.00001i",
        1,
        1,
        Ceiling,
        Up,
        "1.0-1.0E+5i",
        Greater,
        Less,
    );
    // - a and b are tiny, and the imaginary part is slightly closer to 0 than -b / (a^2 + b^2)
    test(
        "0.00003+0.00002i",
        5,
        10,
        Nearest,
        Nearest,
        "3.cE+4-2.76E+4i",
        Greater,
        Greater,
    );
    test(
        "0.000000000093+0.00001i",
        5,
        10,
        Nearest,
        Nearest,
        "0.9-1.0E+5i",
        Less,
        Less,
    );
    test(
        "0.000000000094+0.00001i",
        5,
        10,
        Nearest,
        Nearest,
        "0.9-1.0E+5i",
        Less,
        Less,
    );
    // - a and b are tiny, and the real part is extremely close to a number with few bits, but on
    //   the same side as a / (a^2 + b^2)
    test(
        "0.000000000094+0.00001i",
        20,
        5,
        Floor,
        Floor,
        "0.93fff-1.0E+5i",
        Less,
        Less,
    );
    // - a and b are tiny, and the imaginary part is extremely close to a number with few bits, but
    //   on the same side as -b / (a^2 + b^2)
    test(
        "0.00000ffffffffff+0.000000000000001i",
        1,
        1,
        Ceiling,
        Up,
        "2.0E+5-0.00002i",
        Greater,
        Less,
    );
    test(
        "0.00000ffffffffff+0.000000000000001i",
        5,
        10,
        Nearest,
        Nearest,
        "1.0E+5-0.00001i",
        Less,
        Greater,
    );
    test(
        "0.00000ffffffffff+0.000000000000001i",
        20,
        5,
        Floor,
        Floor,
        "1.0E+5-0.000011i",
        Less,
        Less,
    );
    // - a and b are tiny, and a part is too close to a number with few bits
    test(
        "0.00000000007ffffffffff55555555548e38e38e38f+0.00001i",
        1,
        1,
        Ceiling,
        Up,
        "1.0-1.0E+5i",
        Greater,
        Less,
    );
    test(
        "0.00000000007ffffffffff55555555548e38e38e38f+0.00001i",
        5,
        10,
        Nearest,
        Nearest,
        "0.8-1.0E+5i",
        Less,
        Less,
    );
    test(
        "0.00000000007ffffffffff55555555548e38e38e38f+0.00001i",
        20,
        5,
        Floor,
        Floor,
        "0.8-1.0E+5i",
        Less,
        Less,
    );
    // - |a| >= 2, and the absolute value of the real part is slightly less than 1
    test("4.0+1.0i", 1, 1, Ceiling, Up, "1.0-0.004i", Greater, Less);
    test("8.0+1.0i", 1, 1, Ceiling, Up, "1.0-4.0E-6i", Greater, Less);
    test(
        "-8.0+1.0i",
        1,
        1,
        Ceiling,
        Up,
        "-0.8-4.0E-6i",
        Greater,
        Less,
    );
    // - |a| >= 2, but the real part is not close enough to 1 or -1, or too close to call
    test(
        "4.0+1.0i",
        5,
        10,
        Nearest,
        Nearest,
        "1.0-0.0028i",
        Greater,
        Less,
    );
    test(
        "8.0+1.0i",
        20,
        5,
        Floor,
        Floor,
        "0.fffff-3.8E-6i",
        Less,
        Less,
    );
    test("-8.0+1.0i", 20, 5, Floor, Floor, "-1.0-3.8E-6i", Less, Less);
    // - |a| >= 2, and the absolute value of the real part is slightly greater than 1
    test(
        "8.0+3.0i",
        1,
        1,
        Ceiling,
        Up,
        "2.0+2.0E-6i",
        Greater,
        Greater,
    );
    test(
        "-8.0+3.0i",
        1,
        1,
        Ceiling,
        Up,
        "-1.0+2.0E-6i",
        Greater,
        Greater,
    );
    test(
        "8.0+3.0i",
        5,
        10,
        Nearest,
        Nearest,
        "1.0+1.0eE-6i",
        Less,
        Less,
    );
    // - neither a nor b is small
    test("1.0+1.0i", 1, 1, Ceiling, Up, "1.0-0.4i", Greater, Less);
    test(
        "1.0+1.0i",
        5,
        10,
        Nearest,
        Nearest,
        "0.e-0.37bi",
        Greater,
        Greater,
    );
    test("1.0+1.0i", 20, 5, Floor, Floor, "0.de362-0.38i", Less, Less);
}
