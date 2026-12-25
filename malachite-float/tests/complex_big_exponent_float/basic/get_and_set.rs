// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::ComplexBigExponentFloat;
use malachite_float::big_exponent_float::ComparableBigExponentFloatRef;
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::generators::{
    complex_big_exponent_float_part_precs_and_rms_gen_var_5,
    complex_big_exponent_float_part_precs_gen,
};
use std::cmp::Ordering::{self, *};

#[test]
fn test_round_to_prec_round() {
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
        let (o_re_alt, o_im_alt) = z_alt.round_to_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.clone()
                .round_to_prec_round(prec_re, prec_im, rm_re, rm_im),
            x.round_to_prec_round_ref(prec_re, prec_im, rm_re, rm_im),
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
        "0.25-2.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Ceiling,
        Floor,
        "0.50-4.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Down,
        Up,
        "0.25-4.0i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Up,
        Down,
        "0.50-2.0i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Nearest,
        Nearest,
        "0.25-2.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Floor,
        Ceiling,
        "0.25-2.71828181i",
        Less,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Ceiling,
        Floor,
        "0.50-2.71828181i",
        Greater,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Down,
        Up,
        "0.25-2.71828181i",
        Less,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Up,
        Down,
        "0.50-2.71828181i",
        Greater,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Nearest,
        Nearest,
        "0.25-2.71828181i",
        Less,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Floor,
        Ceiling,
        "0.333333328-2.0i",
        Equal,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Ceiling,
        Floor,
        "0.333333328-4.0i",
        Equal,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Down,
        Up,
        "0.333333328-4.0i",
        Equal,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Up,
        Down,
        "0.333333328-2.0i",
        Equal,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Nearest,
        Nearest,
        "0.333333328-2.0i",
        Equal,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Floor,
        Ceiling,
        "0.3333330-2.71828181i",
        Less,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Ceiling,
        Floor,
        "0.33333349-2.71828181i",
        Greater,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Down,
        Up,
        "0.3333330-2.71828181i",
        Less,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Up,
        Down,
        "0.33333349-2.71828181i",
        Greater,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Nearest,
        Nearest,
        "0.33333349-2.71828181i",
        Greater,
        Equal,
    );
    test("NaN+1.0i", 2, 3, Floor, Ceiling, "NaN+1.0i", Equal, Equal);
    test("NaN+1.0i", 2, 3, Ceiling, Floor, "NaN+1.0i", Equal, Equal);
    test("NaN+1.0i", 2, 3, Down, Up, "NaN+1.0i", Equal, Equal);
    test(
        "-Infinity+0.1i",
        2,
        3,
        Floor,
        Ceiling,
        "-Infinity+0.11i",
        Equal,
        Greater,
    );
    test(
        "-Infinity+0.1i",
        2,
        3,
        Ceiling,
        Floor,
        "-Infinity+0.094i",
        Equal,
        Less,
    );
    test(
        "-Infinity+0.1i",
        2,
        3,
        Down,
        Up,
        "-Infinity+0.11i",
        Equal,
        Greater,
    );
    test("0.0", 2, 3, Floor, Ceiling, "0.0", Equal, Equal);
    test("0.0", 2, 3, Ceiling, Floor, "0.0", Equal, Equal);
    test("0.0", 2, 3, Down, Up, "0.0", Equal, Equal);
    test("-0.0-0.0i", 2, 3, Floor, Ceiling, "0.0", Equal, Equal);
    test("-0.0-0.0i", 2, 3, Ceiling, Floor, "0.0", Equal, Equal);
    test("-0.0-0.0i", 2, 3, Down, Up, "0.0", Equal, Equal);
    test("0.1", 2, 3, Floor, Ceiling, "0.094", Less, Equal);
    test("0.1", 2, 3, Ceiling, Floor, "0.12", Greater, Equal);
    test("0.1", 2, 3, Down, Up, "0.094", Less, Equal);
    test("-2.5i", 2, 3, Floor, Ceiling, "-2.5i", Equal, Equal);
    test("-2.5i", 2, 3, Ceiling, Floor, "-2.5i", Equal, Equal);
    test("-2.5i", 2, 3, Down, Up, "-2.5i", Equal, Equal);
    test("7.0+3.0i", 2, 3, Floor, Ceiling, "6.0+3.0i", Less, Equal);
    test("7.0+3.0i", 2, 3, Ceiling, Floor, "8.0+3.0i", Greater, Equal);
    test("7.0+3.0i", 2, 3, Down, Up, "6.0+3.0i", Less, Equal);
    test("7.0+3.0i", 3, 2, Exact, Exact, "7.0+3.0i", Equal, Equal);
    test("NaN", 1, 1, Exact, Exact, "NaN", Equal, Equal);
}

#[test]
#[should_panic]
fn round_to_prec_round_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.round_to_prec_round_assign(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn round_to_prec_round_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.round_to_prec_round(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn round_to_prec_round_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.round_to_prec_round_ref(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn round_to_prec_round_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.round_to_prec_round_assign(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn round_to_prec_round_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.round_to_prec_round(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn round_to_prec_round_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.round_to_prec_round_ref(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn round_to_prec_round_assign_fail_3() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.round_to_prec_round_assign(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn round_to_prec_round_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.round_to_prec_round(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn round_to_prec_round_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.round_to_prec_round_ref(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn round_to_prec_round_assign_fail_4() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.round_to_prec_round_assign(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn round_to_prec_round_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.round_to_prec_round(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn round_to_prec_round_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.round_to_prec_round_ref(5, 5, Floor, Exact);
}

#[allow(clippy::needless_pass_by_value)]
fn round_to_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) = x.round_to_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x
        .clone()
        .round_to_prec_round(prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.round_to_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (real, o) = x.real.round_to_prec_round_ref(prec_re, rm_re);
    assert_eq!(
        ComparableBigExponentFloatRef(&z.real),
        ComparableBigExponentFloatRef(&real)
    );
    assert_eq!(o_re, o);
    let (imaginary, o) = x.imaginary.round_to_prec_round_ref(prec_im, rm_im);
    assert_eq!(
        ComparableBigExponentFloatRef(&z.imaginary),
        ComparableBigExponentFloatRef(&imaginary)
    );
    assert_eq!(o_im, o);
    // - idempotent
    let (z_alt, o_re_alt, o_im_alt) = z.round_to_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, Equal);
    assert_eq!(o_im_alt, Equal);
}

#[test]
fn round_to_prec_round_properties() {
    complex_big_exponent_float_part_precs_and_rms_gen_var_5()
        .test_properties(round_to_prec_round_helper);
}

#[test]
fn test_round_to_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexBigExponentFloat::from_str(s).unwrap();
            let mut z_alt = x.clone();
            let (o_re_alt, o_im_alt) = z_alt.round_to_prec_assign(prec_re, prec_im);
            for (z, o_re, o_im) in [
                x.clone().round_to_prec(prec_re, prec_im),
                x.round_to_prec_ref(prec_re, prec_im),
                (z_alt, o_re_alt, o_im_alt),
            ] {
                assert!(z.is_valid());
                assert_eq!(z.to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("0.33333333-2.7182818i", 1, 1, "0.25-2.0i", Less, Greater);
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        "0.25-2.71828181i",
        Less,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        "0.333333328-2.0i",
        Equal,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        "0.33333349-2.71828181i",
        Greater,
        Equal,
    );
    test("NaN+1.0i", 2, 3, "NaN+1.0i", Equal, Equal);
    test("-Infinity+0.1i", 2, 3, "-Infinity+0.094i", Equal, Less);
    test("0.0", 2, 3, "0.0", Equal, Equal);
    test("-0.0-0.0i", 2, 3, "0.0", Equal, Equal);
    test("0.1", 2, 3, "0.094", Less, Equal);
    test("-2.5i", 2, 3, "-2.5i", Equal, Equal);
    test("7.0+3.0i", 2, 3, "8.0+3.0i", Greater, Equal);
}

#[test]
#[should_panic]
fn round_to_prec_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.round_to_prec_assign(0, 10);
}

#[test]
#[should_panic]
fn round_to_prec_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.round_to_prec(0, 10);
}

#[test]
#[should_panic]
fn round_to_prec_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.round_to_prec_ref(0, 10);
}

#[test]
#[should_panic]
fn round_to_prec_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.round_to_prec_assign(10, 0);
}

#[test]
#[should_panic]
fn round_to_prec_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.round_to_prec(10, 0);
}

#[test]
#[should_panic]
fn round_to_prec_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.round_to_prec_ref(10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn round_to_prec_helper((x, prec_re, prec_im): (ComplexBigExponentFloat, u64, u64)) {
    let (z, o_re, o_im) = x.round_to_prec_ref(prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().round_to_prec(prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.round_to_prec_assign(prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (real, o) = x.real.round_to_prec_ref(prec_re);
    assert_eq!(
        ComparableBigExponentFloatRef(&z.real),
        ComparableBigExponentFloatRef(&real)
    );
    assert_eq!(o_re, o);
    let (imaginary, o) = x.imaginary.round_to_prec_ref(prec_im);
    assert_eq!(
        ComparableBigExponentFloatRef(&z.imaginary),
        ComparableBigExponentFloatRef(&imaginary)
    );
    assert_eq!(o_im, o);
    let (z_alt, o_re_alt, o_im_alt) = x.round_to_prec_round_ref(prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - idempotent
    let (z_alt, o_re_alt, o_im_alt) = z.round_to_prec_ref(prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, Equal);
    assert_eq!(o_im_alt, Equal);
}

#[test]
fn round_to_prec_properties() {
    complex_big_exponent_float_part_precs_gen().test_properties(round_to_prec_helper);
}
