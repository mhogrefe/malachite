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
    complex_big_exponent_float_part_precs_and_rms_gen_var_10,
    complex_big_exponent_float_part_precs_gen,
};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_log_base_2_prec_round() {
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
            z_alt.log_base_2_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.log_base_2_prec_round_ref(prec_re, prec_im, rm_re, rm_im),
            x.log_base_2_prec_round(prec_re, prec_im, rm_re, rm_im),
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
        "1.0-2.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Ceiling,
        Floor,
        "2.0-4.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Down,
        Up,
        "1.0-4.0i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Up,
        Down,
        "2.0-2.0i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Nearest,
        Nearest,
        "1.0-2.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Floor,
        Ceiling,
        "1.0-2.090146301137807491183666386490i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Ceiling,
        Floor,
        "2.0-2.0901463011378074911836663864932i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Down,
        Up,
        "1.0-2.0901463011378074911836663864932i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Up,
        Down,
        "2.0-2.090146301137807491183666386490i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Nearest,
        Nearest,
        "1.0-2.090146301137807491183666386490i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Floor,
        Ceiling,
        "1.453461367516322715392356830404-2.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Ceiling,
        Floor,
        "1.4534613675163227153923568304056-4.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Down,
        Up,
        "1.453461367516322715392356830404-4.0i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Up,
        Down,
        "1.4534613675163227153923568304056-2.0i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Nearest,
        Nearest,
        "1.4534613675163227153923568304056-2.0i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Floor,
        Ceiling,
        "1.45346-2.0901463011378074i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Ceiling,
        Floor,
        "1.4534626-2.0901463011378079i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Down,
        Up,
        "1.45346-2.0901463011378079i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Up,
        Down,
        "1.4534626-2.0901463011378074i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Nearest,
        Nearest,
        "1.45346-2.0901463011378074i",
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
        "Infinity+2.25i",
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
        "Infinity",
        Equal,
        Equal,
    );
    test(
        "Infinity+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+1.12i",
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
        "Infinity+4.50i",
        Equal,
        Less,
    );
    test(
        "-Infinity-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+4.50i",
        Equal,
        Less,
    );
    test(
        "-Infinity+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+4.50i",
        Equal,
        Less,
    );
    test(
        "-Infinity-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity-3.5i",
        Equal,
        Less,
    );
    test("0.0", 10, 5, Nearest, Floor, "-Infinity", Equal, Equal);
    test("-0.0", 10, 5, Nearest, Floor, "-Infinity", Equal, Equal);
    test("-0.0i", 10, 5, Nearest, Floor, "-Infinity", Equal, Equal);
    test(
        "-0.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity",
        Equal,
        Equal,
    );
    test("1.0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("1.0-0.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-1.0", 10, 5, Nearest, Floor, "4.50i", Equal, Less);
    test("-1.0-0.0i", 10, 5, Nearest, Floor, "4.50i", Equal, Less);
    test("1.0i", 10, 5, Nearest, Floor, "2.25i", Equal, Less);
    test("-1.0i", 10, 5, Nearest, Floor, "-2.38i", Equal, Less);
    test(
        "-1.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.50+3.38i",
        Equal,
        Less,
    );
    test("-1.0-1.0i", 10, 5, Nearest, Floor, "0.50-3.5i", Equal, Less);
    test("-2.0", 10, 5, Nearest, Floor, "1.0+4.50i", Equal, Less);
    test("-2.0-0.0i", 10, 5, Nearest, Floor, "1.0+4.50i", Equal, Less);
    test(
        "-3.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.586+4.50i",
        Greater,
        Less,
    );
    test(
        "-2.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.160+3.75i",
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
        "-0.50-1.19i",
        Equal,
        Less,
    );
    test(
        "1.0e30-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "99.625-1.48e-30i",
        Less,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        Nearest,
        Floor,
        "-99.125-1.19i",
        Greater,
        Less,
    );
    test("-0.5", 10, 5, Nearest, Floor, "-1.0+4.50i", Equal, Less);
    test("3.0+4.0i", 10, 5, Nearest, Floor, "2.320+1.31i", Less, Less);
    test(
        "0.6+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "0.035706+1.31i",
        Less,
        Less,
    );
    test(
        "-0.4+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "-0.1387+2.88i",
        Less,
        Less,
    );
    test("1.0+1.0i", 10, 5, Nearest, Floor, "0.50+1.12i", Equal, Less);
    test("8.0i", 10, 5, Nearest, Floor, "3.0+2.25i", Equal, Less);
    test("32.0", 10, 5, Nearest, Floor, "5.0", Equal, Equal);
    test("-4.0-4.0i", 10, 5, Nearest, Floor, "2.5-3.5i", Equal, Less);
    test("1.0", 1, 1, Exact, Exact, "0.0", Equal, Equal);
    test("0.0", 1, 1, Exact, Exact, "-Infinity", Equal, Equal);
    test("Infinity", 1, 1, Exact, Exact, "Infinity", Equal, Equal);
    test("NaN", 1, 1, Exact, Exact, "NaN+NaN*i", Equal, Equal);
    test("8.0", 2, 1, Exact, Exact, "3.0", Equal, Equal);
}

#[test]
fn test_log_base_2_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexBigExponentFloat::from_str(s).unwrap();
            let mut z_alt = x.clone();
            let (o_re_alt, o_im_alt) = z_alt.log_base_2_prec_assign(prec_re, prec_im);
            for (z, o_re, o_im) in [
                x.log_base_2_prec_ref(prec_re, prec_im),
                x.log_base_2_prec(prec_re, prec_im),
                (z_alt, o_re_alt, o_im_alt),
            ] {
                assert!(z.is_valid());
                assert_eq!(z.to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("0.33333333-2.7182818i", 1, 1, "1.0-2.0i", Less, Greater);
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        "1.0-2.090146301137807491183666386490i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        "1.4534613675163227153923568304056-2.0i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        "1.45346-2.0901463011378074i",
        Less,
        Greater,
    );
    test("NaN", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN-0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", 10, 5, "Infinity+2.25i", Equal, Less);
    test("NaN-Infinity*i", 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("Infinity", 10, 5, "Infinity", Equal, Equal);
    test("Infinity-0.0i", 10, 5, "Infinity", Equal, Equal);
    test("Infinity-2.0i", 10, 5, "Infinity", Equal, Equal);
    test("Infinity+Infinity*i", 10, 5, "Infinity+1.12i", Equal, Less);
    test("Infinity+NaN*i", 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("-Infinity", 10, 5, "Infinity+4.50i", Equal, Less);
    test("-Infinity-0.0i", 10, 5, "Infinity+4.50i", Equal, Less);
    test("-Infinity+1.0i", 10, 5, "Infinity+4.50i", Equal, Less);
    test(
        "-Infinity-Infinity*i",
        10,
        5,
        "Infinity-3.38i",
        Equal,
        Greater,
    );
    test("0.0", 10, 5, "-Infinity", Equal, Equal);
    test("-0.0", 10, 5, "-Infinity", Equal, Equal);
    test("-0.0i", 10, 5, "-Infinity", Equal, Equal);
    test("-0.0-0.0i", 10, 5, "-Infinity", Equal, Equal);
    test("1.0", 10, 5, "0.0", Equal, Equal);
    test("1.0-0.0i", 10, 5, "0.0", Equal, Equal);
    test("-1.0", 10, 5, "4.50i", Equal, Less);
    test("-1.0-0.0i", 10, 5, "4.50i", Equal, Less);
    test("1.0i", 10, 5, "2.25i", Equal, Less);
    test("-1.0i", 10, 5, "-2.25i", Equal, Greater);
    test("-1.0+1.0i", 10, 5, "0.50+3.38i", Equal, Less);
    test("-1.0-1.0i", 10, 5, "0.50-3.38i", Equal, Greater);
    test("-2.0", 10, 5, "1.0+4.50i", Equal, Less);
    test("-2.0-0.0i", 10, 5, "1.0+4.50i", Equal, Less);
    test("-3.0-0.0i", 10, 5, "1.586+4.50i", Greater, Less);
    test("-2.0+1.0i", 10, 5, "1.160+3.88i", Less, Greater);
    test("2.0", 10, 5, "1.0", Equal, Equal);
    test("0.5-0.5i", 10, 5, "-0.50-1.12i", Equal, Greater);
    test("1.0e30-1.0i", 10, 5, "99.625-1.43e-30i", Less, Greater);
    test("1.0e-30-1.0e-30i", 10, 5, "-99.125-1.12i", Greater, Greater);
    test("-0.5", 10, 5, "-1.0+4.50i", Equal, Less);
    test("3.0+4.0i", 10, 5, "2.320+1.31i", Less, Less);
    test("0.6+0.8i", 10, 5, "0.035706+1.31i", Less, Less);
    test("-0.4+0.8i", 10, 5, "-0.1387+2.88i", Less, Less);
    test("1.0+1.0i", 10, 5, "0.50+1.12i", Equal, Less);
    test("8.0i", 10, 5, "3.0+2.25i", Equal, Less);
    test("32.0", 10, 5, "5.0", Equal, Equal);
    test("-4.0-4.0i", 10, 5, "2.5-3.38i", Equal, Greater);
}

#[test]
#[should_panic]
fn log_base_2_prec_round_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_2_prec_round(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_2_prec_round_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_2_prec_round_ref(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_2_prec_round_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_2_prec_round_assign(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_2_prec_round_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_2_prec_round(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_2_prec_round_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_2_prec_round_ref(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_2_prec_round_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_2_prec_round_assign(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_2_prec_round_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_2_prec_round(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn log_base_2_prec_round_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_2_prec_round_ref(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn log_base_2_prec_round_assign_fail_3() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_2_prec_round_assign(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn log_base_2_prec_round_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_2_prec_round(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn log_base_2_prec_round_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_2_prec_round_ref(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn log_base_2_prec_round_assign_fail_4() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_2_prec_round_assign(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn log_base_2_prec_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_2_prec(0, 10);
}

#[test]
#[should_panic]
fn log_base_2_prec_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_2_prec_ref(0, 10);
}

#[test]
#[should_panic]
fn log_base_2_prec_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_2_prec_assign(0, 10);
}

#[test]
#[should_panic]
fn log_base_2_prec_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_2_prec(10, 0);
}

#[test]
#[should_panic]
fn log_base_2_prec_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_2_prec_ref(10, 0);
}

#[test]
#[should_panic]
fn log_base_2_prec_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_2_prec_assign(10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn log_base_2_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) = x.log_base_2_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x
        .clone()
        .log_base_2_prec_round(prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.log_base_2_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the result for the conjugate is the conjugate of the result
    if x.imaginary != 0u32 && !x.imaginary.is_nan() {
        let (z_alt, o_re_alt, o_im_alt) = (&x)
            .conjugate()
            .log_base_2_prec_round(prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - agrees with `log_base`
    let (z_alt, o_re_alt, o_im_alt) = x.log_base_prec_round_ref(2, prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - agrees with `log_base_power_of_2`
    let (z_alt, o_re_alt, o_im_alt) =
        x.log_base_power_of_2_prec_round_ref(1, prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - agrees with the logarithm of a `BigExponentFloat`, if the input is real and has a real
    //   logarithm
    if x.imaginary == 0u32 && x.real > 0u32 {
        let (real, o) = x.real.log_base_2_prec_round_ref(prec_re, rm_re);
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
        {
            let (z_alt, o_re_alt, o_im_alt) =
                ComplexBigExponentFloat::log_base_2_gaussian_rational_prec_round(
                    q, prec_re, prec_im, rm_re, rm_im,
                );
            assert_eq!(z_alt, z);
            assert_eq!(o_re_alt, o_re);
            assert_eq!(o_im_alt, o_im);
        }
    }
}

#[test]
fn log_base_2_prec_round_properties() {
    complex_big_exponent_float_part_precs_and_rms_gen_var_10()
        .test_properties(log_base_2_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn log_base_2_prec_helper((x, prec_re, prec_im): (ComplexBigExponentFloat, u64, u64)) {
    let (z, o_re, o_im) = x.log_base_2_prec_ref(prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().log_base_2_prec(prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.log_base_2_prec_assign(prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        x.log_base_2_prec_round_ref(prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the result for the conjugate is the conjugate of the result
    if x.imaginary != 0u32 && !x.imaginary.is_nan() {
        let (z_alt, o_re_alt, o_im_alt) = (&x).conjugate().log_base_2_prec(prec_re, prec_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
}

#[test]
fn log_base_2_prec_properties() {
    complex_big_exponent_float_part_precs_gen().test_properties(log_base_2_prec_helper);
}

// Inputs for which the result is rational or extremely close to a number with few bits, and other
// values that need care.
#[test]
fn log_base_2_extreme() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.log_base_2_prec_round(5, 10, rm_re, rm_im);
        assert!(z.is_valid());
        assert_eq!(z.to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "8.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "3.0+2.e3E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "8.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "3.2+2.e2E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "8.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "3.0+2.e3E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "8.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "3.2+2.e2E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "8.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "3.0+2.e3E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000-8.0i",
        Floor,
        Ceiling,
        "3.0-2.44i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000-8.0i",
        Ceiling,
        Floor,
        "3.2-2.45i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000-8.0i",
        Down,
        Up,
        "3.0-2.45i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000-8.0i",
        Up,
        Down,
        "3.2-2.44i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000-8.0i",
        Nearest,
        Nearest,
        "3.0-2.44i",
        Less,
        Greater,
    );
    test(
        "a.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "3.4+2.4fE-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "a.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "3.6+2.4eE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "a.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "3.4+2.4fE-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "a.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "3.6+2.4eE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "a.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "3.6+2.4fE-10000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "b.8E-20000000000000000000001+1.718E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "c.0E-20000000000000000000001+1.71E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "b.8E-20000000000000000000001+1.718E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "c.0E-20000000000000000000001+1.71E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "b.8E-20000000000000000000001+1.718E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Floor,
        Ceiling,
        "b.8E-20000000000000000000001+2.45i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Ceiling,
        Floor,
        "c.0E-20000000000000000000001+2.44i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Down,
        Up,
        "b.8E-20000000000000000000001+2.45i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Up,
        Down,
        "c.0E-20000000000000000000001+2.44i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Nearest,
        Nearest,
        "b.8E-20000000000000000000001+2.44i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "-8.8E+18+1.228i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "-8.0E+18+1.22i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "-8.0E+18+1.228i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "-8.8E+18+1.22i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "-8.8E+18+1.22i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "-8.8E+18+2.45i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "-8.0E+18+2.44i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000i",
        Down,
        Up,
        "-8.0E+18+2.45i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000i",
        Up,
        Down,
        "-8.8E+18+2.44i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "-8.8E+18+2.44i",
        Less,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Floor,
        Ceiling,
        "8.0E+18+1.718E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Ceiling,
        Floor,
        "8.8E+18+1.71E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Down,
        Up,
        "8.0E+18+1.718E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Up,
        Down,
        "8.8E+18+1.71E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Nearest,
        Nearest,
        "8.8E+18+1.718E-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "-8.0E-20000000000000000000001+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "-8.8E+18+2.45i",
        Less,
        Greater,
    );
    test(
        "-8.0E-20000000000000000000001+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "-8.0E+18+2.44i",
        Greater,
        Less,
    );
    test(
        "-8.0E-20000000000000000000001+1.0E-10000000000000000000000i",
        Down,
        Up,
        "-8.0E+18+2.45i",
        Greater,
        Greater,
    );
    test(
        "-8.0E-20000000000000000000001+1.0E-10000000000000000000000i",
        Up,
        Down,
        "-8.8E+18+2.44i",
        Less,
        Less,
    );
    test(
        "-8.0E-20000000000000000000001+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "-8.8E+18+2.44i",
        Less,
        Less,
    );
    test("3.0+1.0i", Floor, Ceiling, "1.a+0.76ei", Less, Greater);
    test("3.0+1.0i", Ceiling, Floor, "1.b+0.76ci", Greater, Less);
    test("3.0+1.0i", Down, Up, "1.a+0.76ei", Less, Greater);
    test("3.0+1.0i", Up, Down, "1.b+0.76ci", Greater, Less);
    test("3.0+1.0i", Nearest, Nearest, "1.b+0.76ei", Greater, Greater);
    test("2.0+1.0i", Floor, Ceiling, "1.2+0.ab4i", Less, Greater);
    test("2.0+1.0i", Ceiling, Floor, "1.3+0.abi", Greater, Less);
    test("2.0+1.0i", Down, Up, "1.2+0.ab4i", Less, Greater);
    test("2.0+1.0i", Up, Down, "1.3+0.abi", Greater, Less);
    test("2.0+1.0i", Nearest, Nearest, "1.3+0.ab4i", Greater, Greater);
}
