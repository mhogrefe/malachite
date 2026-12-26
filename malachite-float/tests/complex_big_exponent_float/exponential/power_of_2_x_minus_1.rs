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
use malachite_float::ComplexBigExponentFloat;
use malachite_float::big_exponent_float::ComparableBigExponentFloatRef;
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::big_exponent_float::big_exponent_float_exponent_is_small;
use malachite_float::test_util::generators::{
    complex_big_exponent_float_part_precs_and_rms_gen_var_7,
    complex_big_exponent_float_part_precs_gen_var_1,
};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_power_of_2_x_minus_1_prec_round() {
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
        let (o_re_alt, o_im_alt) =
            z_alt.power_of_2_x_minus_1_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.power_of_2_x_minus_1_prec_round_ref(prec_re, prec_im, rm_re, rm_im),
            x.power_of_2_x_minus_1_prec_round(prec_re, prec_im, rm_re, rm_im),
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
        "-2.0-1.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Ceiling,
        Floor,
        "-1.0-2.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Down,
        Up,
        "-1.0-2.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Up,
        Down,
        "-2.0-1.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Nearest,
        Nearest,
        "-1.0-1.0i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Floor,
        Ceiling,
        "-2.0-1.198561855610627195001230468556i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Ceiling,
        Floor,
        "-1.0-1.1985618556106271950012304685576i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Down,
        Up,
        "-1.0-1.1985618556106271950012304685576i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Up,
        Down,
        "-2.0-1.198561855610627195001230468556i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Nearest,
        Nearest,
        "-1.0-1.198561855610627195001230468556i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Floor,
        Ceiling,
        "-1.3883947982567295556336670733207-1.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Ceiling,
        Floor,
        "-1.388394798256729555633667073319-2.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Down,
        Up,
        "-1.388394798256729555633667073319-2.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Up,
        Down,
        "-1.3883947982567295556336670733207-1.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Nearest,
        Nearest,
        "-1.3883947982567295556336670733207-1.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Floor,
        Ceiling,
        "-1.3883953-1.1985618556106270i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Ceiling,
        Floor,
        "-1.388393-1.1985618556106272i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Down,
        Up,
        "-1.388393-1.1985618556106272i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Up,
        Down,
        "-1.3883953-1.1985618556106270i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Nearest,
        Nearest,
        "-1.3883953-1.1985618556106272i",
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
        "Infinity-Infinity*i",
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
    test("1.0", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("1.0-0.0i", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-1.0", 10, 5, Nearest, Floor, "-0.50", Equal, Equal);
    test("-1.0-0.0i", 10, 5, Nearest, Floor, "-0.50", Equal, Equal);
    test(
        "1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.23071+0.62i",
        Greater,
        Less,
    );
    test(
        "-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.23071-0.656i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.6152+0.31i",
        Greater,
        Less,
    );
    test(
        "-1.0-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.6152-0.328i",
        Greater,
        Less,
    );
    test("-2.0", 10, 5, Nearest, Floor, "-0.75", Equal, Equal);
    test("-2.0-0.0i", 10, 5, Nearest, Floor, "-0.75", Equal, Equal);
    test("-3.0-0.0i", 10, 5, Nearest, Floor, "-0.88", Equal, Equal);
    test(
        "-2.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.80762+0.16i",
        Greater,
        Less,
    );
    test("2.0", 10, 5, Nearest, Floor, "3.0", Equal, Equal);
    test(
        "0.5-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "0.3301-0.484i",
        Less,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        Nearest,
        Floor,
        "6.918e-31-7.15e-31i",
        Less,
        Less,
    );
    test("-0.5", 10, 5, Nearest, Floor, "-0.2930", Less, Equal);
    test(
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "-8.469+2.88i",
        Less,
        Less,
    );
    test(
        "0.6+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "0.30420+0.812i",
        Greater,
        Less,
    );
    test(
        "-0.4+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "-0.36182+0.391i",
        Greater,
        Less,
    );
    test("5.0", 10, 5, Nearest, Floor, "31.0", Equal, Equal);
    test("-3.0", 10, 5, Nearest, Floor, "-0.88", Equal, Equal);
    test("0.5", 10, 5, Nearest, Floor, "0.414", Less, Equal);
    test(
        "1.0e6+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "3.080e300856+2.5e300856i",
        Greater,
        Less,
    );
    test(
        "-1.0e6-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.0-2.5e-300857i",
        Less,
        Less,
    );
    test("0.0", 10, 1, Exact, Exact, "0.0", Equal, Equal);
    test("3.0", 10, 1, Exact, Exact, "7.0", Equal, Equal);
    test("Infinity", 10, 1, Exact, Exact, "Infinity", Equal, Equal);
    test("-Infinity+1.0i", 10, 1, Exact, Exact, "-1.0", Equal, Equal);
    test("NaN", 10, 1, Exact, Exact, "NaN", Equal, Equal);
    test("-7.0", 7, 1, Exact, Exact, "-0.9922", Equal, Equal);
}

#[test]
fn test_power_of_2_x_minus_1_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexBigExponentFloat::from_str(s).unwrap();
            let mut z_alt = x.clone();
            let (o_re_alt, o_im_alt) = z_alt.power_of_2_x_minus_1_prec_assign(prec_re, prec_im);
            for (z, o_re, o_im) in [
                x.power_of_2_x_minus_1_prec_ref(prec_re, prec_im),
                x.power_of_2_x_minus_1_prec(prec_re, prec_im),
                (z_alt, o_re_alt, o_im_alt),
            ] {
                assert!(z.is_valid());
                assert_eq!(z.to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("0.33333333-2.7182818i", 1, 1, "-1.0-1.0i", Greater, Greater);
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        "-1.0-1.198561855610627195001230468556i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        "-1.3883947982567295556336670733207-1.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        "-1.3883953-1.1985618556106272i",
        Less,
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
    test("Infinity-2.0i", 10, 5, "Infinity-Infinity*i", Equal, Equal);
    test("Infinity+Infinity*i", 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("Infinity+NaN*i", 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("-Infinity", 10, 5, "-1.0", Equal, Equal);
    test("-Infinity-0.0i", 10, 5, "-1.0", Equal, Equal);
    test("-Infinity+1.0i", 10, 5, "-1.0", Equal, Equal);
    test("-Infinity-Infinity*i", 10, 5, "-1.0", Equal, Equal);
    test("0.0", 10, 5, "0.0", Equal, Equal);
    test("-0.0", 10, 5, "0.0", Equal, Equal);
    test("-0.0i", 10, 5, "0.0", Equal, Equal);
    test("-0.0-0.0i", 10, 5, "0.0", Equal, Equal);
    test("1.0", 10, 5, "1.0", Equal, Equal);
    test("1.0-0.0i", 10, 5, "1.0", Equal, Equal);
    test("-1.0", 10, 5, "-0.50", Equal, Equal);
    test("-1.0-0.0i", 10, 5, "-0.50", Equal, Equal);
    test("1.0i", 10, 5, "-0.23071+0.62i", Greater, Less);
    test("-1.0i", 10, 5, "-0.23071-0.62i", Greater, Greater);
    test("-1.0+1.0i", 10, 5, "-0.6152+0.31i", Greater, Less);
    test("-1.0-1.0i", 10, 5, "-0.6152-0.31i", Greater, Greater);
    test("-2.0", 10, 5, "-0.75", Equal, Equal);
    test("-2.0-0.0i", 10, 5, "-0.75", Equal, Equal);
    test("-3.0-0.0i", 10, 5, "-0.88", Equal, Equal);
    test("-2.0+1.0i", 10, 5, "-0.80762+0.16i", Greater, Less);
    test("2.0", 10, 5, "3.0", Equal, Equal);
    test("0.5-0.5i", 10, 5, "0.3301-0.484i", Less, Less);
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        "6.918e-31-6.9e-31i",
        Less,
        Greater,
    );
    test("-0.5", 10, 5, "-0.2930", Less, Equal);
    test("3.0+4.0i", 10, 5, "-8.469+2.88i", Less, Less);
    test("0.6+0.8i", 10, 5, "0.30420+0.812i", Greater, Less);
    test("-0.4+0.8i", 10, 5, "-0.36182+0.406i", Greater, Greater);
    test("5.0", 10, 5, "31.0", Equal, Equal);
    test("-3.0", 10, 5, "-0.88", Equal, Equal);
    test("0.5", 10, 5, "0.414", Less, Equal);
    test(
        "1.0e6+1.0i",
        10,
        5,
        "3.080e300856+2.5e300856i",
        Greater,
        Less,
    );
    test("-1.0e6-2.0i", 10, 5, "-1.0-2.42e-300857i", Less, Greater);
}

#[test]
#[should_panic]
fn power_of_2_x_minus_1_prec_round_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.power_of_2_x_minus_1_prec_round(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn power_of_2_x_minus_1_prec_round_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.power_of_2_x_minus_1_prec_round_ref(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn power_of_2_x_minus_1_prec_round_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.power_of_2_x_minus_1_prec_round_assign(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn power_of_2_x_minus_1_prec_round_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.power_of_2_x_minus_1_prec_round(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn power_of_2_x_minus_1_prec_round_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.power_of_2_x_minus_1_prec_round_ref(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn power_of_2_x_minus_1_prec_round_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.power_of_2_x_minus_1_prec_round_assign(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn power_of_2_x_minus_1_prec_round_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.power_of_2_x_minus_1_prec_round(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn power_of_2_x_minus_1_prec_round_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.power_of_2_x_minus_1_prec_round_ref(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn power_of_2_x_minus_1_prec_round_assign_fail_3() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.power_of_2_x_minus_1_prec_round_assign(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn power_of_2_x_minus_1_prec_round_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.power_of_2_x_minus_1_prec_round(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn power_of_2_x_minus_1_prec_round_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.power_of_2_x_minus_1_prec_round_ref(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn power_of_2_x_minus_1_prec_round_assign_fail_4() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.power_of_2_x_minus_1_prec_round_assign(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn power_of_2_x_minus_1_prec_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.power_of_2_x_minus_1_prec(0, 10);
}

#[test]
#[should_panic]
fn power_of_2_x_minus_1_prec_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.power_of_2_x_minus_1_prec_ref(0, 10);
}

#[test]
#[should_panic]
fn power_of_2_x_minus_1_prec_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.power_of_2_x_minus_1_prec_assign(0, 10);
}

#[test]
#[should_panic]
fn power_of_2_x_minus_1_prec_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.power_of_2_x_minus_1_prec(10, 0);
}

#[test]
#[should_panic]
fn power_of_2_x_minus_1_prec_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.power_of_2_x_minus_1_prec_ref(10, 0);
}

#[test]
#[should_panic]
fn power_of_2_x_minus_1_prec_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.power_of_2_x_minus_1_prec_assign(10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn power_of_2_x_minus_1_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) = x.power_of_2_x_minus_1_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x
        .clone()
        .power_of_2_x_minus_1_prec_round(prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) =
        z_alt.power_of_2_x_minus_1_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the result for the conjugate is the conjugate of the result
    if x.imaginary.is_finite() && !x.real.is_nan() && x.imaginary != 0u32 {
        let (z_alt, o_re_alt, o_im_alt) = (&x)
            .conjugate()
            .power_of_2_x_minus_1_prec_round(prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - the imaginary part is that of the power
    let (power, _, o_im_alt) =
        ComplexBigExponentFloat::power_of_2_of_complex_big_exponent_float_prec_round_ref(
            &x,
            prec_re,
            prec_im,
            if rm_re == Exact { Nearest } else { rm_re },
            rm_im,
        );
    assert_eq!(
        ComparableBigExponentFloatRef(&z.imaginary),
        ComparableBigExponentFloatRef(&power.imaginary)
    );
    assert_eq!(o_im, o_im_alt);
    // - agrees with the function of a `BigExponentFloat`, if the input is real
    if x.imaginary == 0u32 {
        let (real, o) = x.real.power_of_2_x_minus_1_prec_round_ref(prec_re, rm_re);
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
            ComplexBigExponentFloat::power_of_2_x_minus_1_gaussian_rational_prec_round(
                q, prec_re, prec_im, rm_re, rm_im,
            );
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn power_of_2_x_minus_1_prec_round_properties() {
    complex_big_exponent_float_part_precs_and_rms_gen_var_7()
        .test_properties(power_of_2_x_minus_1_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn power_of_2_x_minus_1_prec_helper((x, prec_re, prec_im): (ComplexBigExponentFloat, u64, u64)) {
    let (z, o_re, o_im) = x.power_of_2_x_minus_1_prec_ref(prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().power_of_2_x_minus_1_prec(prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.power_of_2_x_minus_1_prec_assign(prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        x.power_of_2_x_minus_1_prec_round_ref(prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the result for the conjugate is the conjugate of the result
    if x.imaginary.is_finite() && !x.real.is_nan() && x.imaginary != 0u32 {
        let (z_alt, o_re_alt, o_im_alt) =
            (&x).conjugate().power_of_2_x_minus_1_prec(prec_re, prec_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
}

#[test]
fn power_of_2_x_minus_1_prec_properties() {
    complex_big_exponent_float_part_precs_gen_var_1()
        .test_properties(power_of_2_x_minus_1_prec_helper);
}

// Inputs for which a part of the result is extremely close to a number with few bits, and other
// values that need care.
#[test]
fn power_of_2_x_minus_1_extreme() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.power_of_2_x_minus_1_prec_round(5, 10, rm_re, rm_im);
        assert!(z.is_valid());
        assert_eq!(z.to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "-3.eE-20000000000000000000001+b.18E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "-3.cE-20000000000000000000001+b.14E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000i",
        Down,
        Up,
        "-3.cE-20000000000000000000001+b.18E-10000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000i",
        Up,
        Down,
        "-3.eE-20000000000000000000001+b.14E-10000000000000000000001i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "-3.eE-20000000000000000000001+b.18E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "3.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "6.c+5.8cE-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "3.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "7.0+5.8aE-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "3.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "6.c+5.8cE-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "3.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "7.0+5.8aE-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "3.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "7.0+5.8cE-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "-1.0-1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "-0.88-5.8aE-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "-1.0-1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "-0.8-5.8cE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "-1.0-1.0E-10000000000000000000000i",
        Down,
        Up,
        "-0.8-5.8cE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "-1.0-1.0E-10000000000000000000000i",
        Up,
        Down,
        "-0.88-5.8aE-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "-1.0-1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "-0.8-5.8cE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "2.0-1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "2.e-2.c5E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "2.0-1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "3.0-2.c6E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "2.0-1.0E-10000000000000000000000i",
        Down,
        Up,
        "2.e-2.c6E-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "2.0-1.0E-10000000000000000000000i",
        Up,
        Down,
        "3.0-2.c5E-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "2.0-1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "3.0-2.c6E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "14.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "f.8E+4+b.18E-9999999999999999999996i",
        Less,
        Greater,
    );
    test(
        "14.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.0E+5+b.14E-9999999999999999999996i",
        Greater,
        Less,
    );
    test(
        "14.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "f.8E+4+b.18E-9999999999999999999996i",
        Less,
        Greater,
    );
    test(
        "14.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.0E+5+b.14E-9999999999999999999996i",
        Greater,
        Less,
    );
    test(
        "14.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E+5+b.18E-9999999999999999999996i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "b.0E-10000000000000000000001+b.18E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "b.8E-10000000000000000000001+b.14E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "b.0E-10000000000000000000001+b.18E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "b.8E-10000000000000000000001+b.14E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "b.0E-10000000000000000000001+b.18E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "-b.8E-10000000000000000000001+b.18E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "-b.0E-10000000000000000000001+b.14E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "-1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "-b.0E-10000000000000000000001+b.18E-10000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "-b.8E-10000000000000000000001+b.14E-10000000000000000000001i",
        Less,
        Less,
    );
    test(
        "-1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "-b.0E-10000000000000000000001+b.18E-10000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "5.8b9E-19999999999999999999999+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "3.cE-19999999999999999999999+b.18E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "5.8b9E-19999999999999999999999+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "3.eE-19999999999999999999999+b.14E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "5.8b9E-19999999999999999999999+1.0E-10000000000000000000000i",
        Down,
        Up,
        "3.cE-19999999999999999999999+b.18E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "5.8b9E-19999999999999999999999+1.0E-10000000000000000000000i",
        Up,
        Down,
        "3.eE-19999999999999999999999+b.14E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "5.8b9E-19999999999999999999999+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "3.eE-19999999999999999999999+b.18E-10000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "5.8b8E-19999999999999999999999+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "3.cE-19999999999999999999999+b.18E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "5.8b8E-19999999999999999999999+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "3.eE-19999999999999999999999+b.14E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "5.8b8E-19999999999999999999999+1.0E-10000000000000000000000i",
        Down,
        Up,
        "3.cE-19999999999999999999999+b.18E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "5.8b8E-19999999999999999999999+1.0E-10000000000000000000000i",
        Up,
        Down,
        "3.eE-19999999999999999999999+b.14E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "5.8b8E-19999999999999999999999+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "3.eE-19999999999999999999999+b.18E-10000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "7.0E-20000000000000000000001+b.18E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "7.4E-20000000000000000000001+b.14E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "7.0E-20000000000000000000001+b.18E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "7.4E-20000000000000000000001+b.14E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "7.4E-20000000000000000000001+b.18E-10000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Floor,
        Ceiling,
        "-0.3c+0.a3ci",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Ceiling,
        Floor,
        "-0.3a+0.a38i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Down,
        Up,
        "-0.3a+0.a3ci",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Up,
        Down,
        "-0.3c+0.a38i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Nearest,
        Nearest,
        "-0.3c+0.a38i",
        Less,
        Less,
    );
    test(
        "0.8+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.68+f.bE-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "0.8+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "0.6c+f.acE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "0.8+1.0E-10000000000000000000000i",
        Down,
        Up,
        "0.68+f.bE-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "0.8+1.0E-10000000000000000000000i",
        Up,
        Down,
        "0.6c+f.acE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "0.8+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "0.6c+f.bE-10000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "1.0E+20+1.0i",
        Floor,
        Ceiling,
        "c.0E+302231454903657293676543+a.3cE+302231454903657293676543i",
        Less,
        Greater,
    );
    test(
        "1.0E+20+1.0i",
        Ceiling,
        Floor,
        "c.8E+302231454903657293676543+a.38E+302231454903657293676543i",
        Greater,
        Less,
    );
    test(
        "1.0E+20+1.0i",
        Down,
        Up,
        "c.0E+302231454903657293676543+a.3cE+302231454903657293676543i",
        Less,
        Greater,
    );
    test(
        "1.0E+20+1.0i",
        Up,
        Down,
        "c.8E+302231454903657293676543+a.38E+302231454903657293676543i",
        Greater,
        Less,
    );
    test(
        "1.0E+20+1.0i",
        Nearest,
        Nearest,
        "c.8E+302231454903657293676543+a.38E+302231454903657293676543i",
        Greater,
        Less,
    );
    test(
        "-1.0E+20+1.0i",
        Floor,
        Ceiling,
        "-1.0+a.3cE-302231454903657293676545i",
        Less,
        Greater,
    );
    test(
        "-1.0E+20+1.0i",
        Ceiling,
        Floor,
        "-0.f8+a.38E-302231454903657293676545i",
        Greater,
        Less,
    );
    test(
        "-1.0E+20+1.0i",
        Down,
        Up,
        "-0.f8+a.3cE-302231454903657293676545i",
        Greater,
        Greater,
    );
    test(
        "-1.0E+20+1.0i",
        Up,
        Down,
        "-1.0+a.38E-302231454903657293676545i",
        Less,
        Less,
    );
    test(
        "-1.0E+20+1.0i",
        Nearest,
        Nearest,
        "-1.0+a.38E-302231454903657293676545i",
        Less,
        Less,
    );
    test("1.0E+6i", Floor, Ceiling, "-1.f-0.5fi", Less, Greater);
    test("1.0E+6i", Ceiling, Floor, "-1.e-0.5f2i", Greater, Less);
    test("1.0E+6i", Down, Up, "-1.e-0.5f2i", Greater, Less);
    test("1.0E+6i", Up, Down, "-1.f-0.5fi", Less, Greater);
    test("1.0E+6i", Nearest, Nearest, "-1.f-0.5fi", Less, Greater);
    test("0.8+1.0E+6i", Floor, Ceiling, "-2.6-0.864i", Less, Greater);
    test("0.8+1.0E+6i", Ceiling, Floor, "-2.4-0.868i", Greater, Less);
    test("0.8+1.0E+6i", Down, Up, "-2.4-0.868i", Greater, Less);
    test("0.8+1.0E+6i", Up, Down, "-2.6-0.864i", Less, Greater);
    test("0.8+1.0E+6i", Nearest, Nearest, "-2.6-0.868i", Less, Less);
    test("1.0+1.0i", Floor, Ceiling, "0.88+1.478i", Less, Greater);
    test("1.0+1.0i", Ceiling, Floor, "0.9+1.47i", Greater, Less);
    test("1.0+1.0i", Down, Up, "0.88+1.478i", Less, Greater);
    test("1.0+1.0i", Up, Down, "0.9+1.47i", Greater, Less);
    test("1.0+1.0i", Nearest, Nearest, "0.88+1.47i", Less, Less);
    test("1.8", Floor, Ceiling, "1.d", Less, Equal);
    test("1.8", Ceiling, Floor, "1.e", Greater, Equal);
    test("1.8", Down, Up, "1.d", Less, Equal);
    test("1.8", Up, Down, "1.e", Greater, Equal);
    test("1.8", Nearest, Nearest, "1.d", Less, Equal);
}

// Inputs that reach each branch of the computation.
#[test]
fn power_of_2_x_minus_1_branches() {
    let test = |s,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.power_of_2_x_minus_1_prec_round(prec_re, prec_im, rm_re, rm_im);
        assert!(z.is_valid());
        assert_eq!(z.to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    // - beside integer power
    test(
        "5.0-4.0E-28i",
        1,
        20,
        Up,
        Up,
        "2.0E+1-5.8b91E-27i",
        Greater,
        Less,
    );
    test(
        "-4.0+4.0E-28i",
        5,
        20,
        Up,
        Up,
        "-0.f8+2.c5c88E-29i",
        Less,
        Greater,
    );
    // - difference from power
    test(
        "-4.0+4.0E-28i",
        5,
        20,
        Up,
        Up,
        "-0.f8+2.c5c88E-29i",
        Less,
        Greater,
    );
    test(
        "-1.0-38.0E-2i",
        53,
        20,
        Up,
        Up,
        "-0.8177f43cfad4-0.135578i",
        Less,
        Less,
    );
    // - imaginary: not good enough at first
    test(
        "-60.0+24424608b6bbd738f.0E-16i",
        20,
        10,
        Down,
        Floor,
        "-1.0+f.fcE-25i",
        Greater,
        Less,
    );
    test(
        "-60.0-24424608b6bbd738f.0E-16i",
        20,
        10,
        Down,
        Floor,
        "-1.0-1.0E-24i",
        Greater,
        Less,
    );
    // - integer: b is not tiny
    test(
        "4.0-18.0E-2i",
        2,
        20,
        Up,
        Up,
        "1.0E+1-1.09fb4i",
        Greater,
        Less,
    );
    test(
        "40.0-18.0E-2i",
        1,
        20,
        Up,
        Up,
        "1.0E+16-1.09fb4E+15i",
        Greater,
        Less,
    );
    // - integer: large, base 2
    test(
        "5.0-4.0E-28i",
        1,
        20,
        Up,
        Up,
        "2.0E+1-5.8b91E-27i",
        Greater,
        Less,
    );
    test(
        "42.0+4.0E-28i",
        62,
        20,
        Up,
        Up,
        "4.0E+16+b.1722E-12i",
        Greater,
        Greater,
    );
    // - integer: large, base 2, not close enough
    test(
        "8.0+4.0E-2i",
        5,
        10,
        Up,
        Floor,
        "1.0E+2+2.c5i",
        Greater,
        Less,
    );
    test(
        "8.0+5.0E-2i",
        5,
        10,
        Up,
        Floor,
        "1.0E+2+3.77i",
        Greater,
        Less,
    );
    // - integer: small negative
    test(
        "-4.0+4.0E-28i",
        5,
        20,
        Up,
        Up,
        "-0.f8+2.c5c88E-29i",
        Less,
        Greater,
    );
    test(
        "-2.0+1.0E-7i",
        5,
        20,
        Up,
        Down,
        "-0.c8+2.c5c84E-8i",
        Less,
        Less,
    );
    // - integer: small positive
    test(
        "1.0+5.0E-15i",
        53,
        20,
        Up,
        Up,
        "1.0+6.ee75E-15i",
        Greater,
        Greater,
    );
    test(
        "35.0+1.0E-15i",
        54,
        20,
        Up,
        Up,
        "1fffffffffffff.0+0.0162e44i",
        Greater,
        Greater,
    );
    // - integer: small, not close enough
    test(
        "4.0+38.0E-3i",
        5,
        5,
        Nearest,
        Ceiling,
        "f.0+0.28i",
        Greater,
        Greater,
    );
    test(
        "-14.0+38.0E-9i",
        53,
        20,
        Floor,
        Nearest,
        "-0.fffff000000008+2.6d0f4E-13i",
        Less,
        Less,
    );
    // - power from difference
    test(
        "4.0-18.0E-2i",
        2,
        20,
        Up,
        Up,
        "1.0E+1-1.09fb4i",
        Greater,
        Less,
    );
    test(
        "5.0-4.0E-28i",
        1,
        20,
        Up,
        Up,
        "2.0E+1-5.8b91E-27i",
        Greater,
        Less,
    );
    // - real part, a = 0
    test("1.0E+6i", 5, 10, Nearest, Floor, "-1.f-0.5f2i", Less, Less);
    test(
        "1.0E-10000000000000000000000i",
        5,
        10,
        Floor,
        Up,
        "-3.eE-20000000000000000000001+b.18E-10000000000000000000001i",
        Less,
        Greater,
    );
    // - real part, cos < 0
    test(
        "-3.0E-1-4.0i",
        53,
        64,
        Up,
        Down,
        "-1.d1ab168bfa1ba-0.51151b230e4665d2i",
        Less,
        Greater,
    );
    test("1.0E+6i", 5, 10, Nearest, Floor, "-1.f-0.5f2i", Less, Less);
    // - real part, cos > 0
    test(
        "4.0-18.0E-2i",
        2,
        20,
        Up,
        Up,
        "1.0E+1-1.09fb4i",
        Greater,
        Less,
    );
    test(
        "40.0-18.0E-2i",
        1,
        20,
        Up,
        Up,
        "1.0E+16-1.09fb4E+15i",
        Greater,
        Less,
    );
    // - real part, first approximation 0
    test(
        "27b3cfe2ea3015a458d101ebb28c.0E-83-2ad.0E-30i",
        1,
        1,
        Up,
        Down,
        "-1.0E-83-1.0E-28i",
        Less,
        Greater,
    );
    test(
        "16a3b6955498cc11a64d153188478.0E-29-8.0E-1i",
        5,
        20,
        Ceiling,
        Up,
        "-1.eE-29-0.5c746i",
        Greater,
        Less,
    );
    // - real: not good enough at first
    test(
        "-c8.0+8.0E-9i",
        202,
        20,
        Down,
        Down,
        "-0.ffffffffffffffffffffffffffffffffffffffffffffffffff+5.8b908E-59i",
        Greater,
        Less,
    );
    test(
        "31e818.0E-65+3.0E-30i",
        100,
        110,
        Up,
        Floor,
        "d.f66dfd57e1bc2202b90b98a1E-66+2.145647e7756e6d035dab1ac80bdE-30i",
        Greater,
        Less,
    );
    // - very negative, cos < 0
    test(
        "-7.0+3c.0E-1i",
        5,
        20,
        Down,
        Down,
        "-1.0+0.01083e2i",
        Greater,
        Less,
    );
    test(
        "-42.0+2c.0E-1i",
        1,
        20,
        Nearest,
        Up,
        "-1.0+3.c6f4cE-17i",
        Greater,
        Greater,
    );
    // - very negative, cos > 0
    test(
        "-6.0-8.0E-1i",
        2,
        20,
        Up,
        Down,
        "-1.0-0.015bd44i",
        Less,
        Greater,
    );
    test(
        "-6.0-8.0E-9i",
        1,
        20,
        Up,
        Down,
        "-1.0-1.62e42E-10i",
        Less,
        Greater,
    );
    // - very negative: the sign of cos is unclear at first
    test(
        "-60.0+24424608b6bbd738f.0E-16i",
        20,
        10,
        Down,
        Floor,
        "-1.0+f.fcE-25i",
        Greater,
        Less,
    );
    test(
        "-60.0-24424608b6bbd738f.0E-16i",
        20,
        10,
        Down,
        Floor,
        "-1.0-1.0E-24i",
        Greater,
        Less,
    );
}
