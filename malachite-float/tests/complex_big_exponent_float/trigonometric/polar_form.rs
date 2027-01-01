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
use malachite_float::test_util::generators::{
    complex_big_exponent_float_part_precs_and_rms_gen_var_3,
    complex_big_exponent_float_part_precs_and_rms_gen_var_4,
    complex_big_exponent_float_part_precs_gen,
    complex_big_exponent_float_period_part_precs_and_rms_gen,
    complex_big_exponent_float_period_part_precs_gen,
};
use std::cmp::Ordering::{self, *};

#[test]
fn test_polar_form_prec_round() {
    let test = |s,
                prec_abs: u64,
                prec_arg: u64,
                rm_abs,
                rm_arg,
                abs_out: &str,
                arg_out: &str,
                o_abs_out: Ordering,
                o_arg_out: Ordering| {
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        for (abs, arg, o_abs, o_arg) in [
            x.clone()
                .polar_form_prec_round(prec_abs, prec_arg, rm_abs, rm_arg),
            x.polar_form_prec_round_ref(prec_abs, prec_arg, rm_abs, rm_arg),
        ] {
            assert!(abs.is_valid());
            assert!(arg.is_valid());
            assert_eq!(abs.to_string(), abs_out);
            assert_eq!(arg.to_string(), arg_out);
            assert_eq!(o_abs, o_abs_out);
            assert_eq!(o_arg, o_arg_out);
        }
    };
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Floor,
        Ceiling,
        "2.0",
        "-1.0",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Ceiling,
        Floor,
        "4.0",
        "-2.0",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Down,
        Up,
        "2.0",
        "-2.0",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Up,
        Down,
        "4.0",
        "-1.0",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Nearest,
        Nearest,
        "2.0",
        "-1.0",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Floor,
        Ceiling,
        "2.0",
        "-1.448779015591469671214726060471",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Ceiling,
        Floor,
        "4.0",
        "-1.4487790155914696712147260604722",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Down,
        Up,
        "2.0",
        "-1.4487790155914696712147260604722",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Up,
        Down,
        "4.0",
        "-1.448779015591469671214726060471",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Nearest,
        Nearest,
        "2.0",
        "-1.4487790155914696712147260604722",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Floor,
        Ceiling,
        "2.738643292215180604089811384024",
        "-1.0",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Ceiling,
        Floor,
        "2.7386432922151806040898113840273",
        "-2.0",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Down,
        Up,
        "2.738643292215180604089811384024",
        "-2.0",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Up,
        Down,
        "2.7386432922151806040898113840273",
        "-1.0",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Nearest,
        Nearest,
        "2.7386432922151806040898113840273",
        "-1.0",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Floor,
        Ceiling,
        "2.738640",
        "-1.44877901559147",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Ceiling,
        Floor,
        "2.7386436",
        "-1.4487790155914697",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Down,
        Up,
        "2.738640",
        "-1.4487790155914697",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Up,
        Down,
        "2.7386436",
        "-1.44877901559147",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Nearest,
        Nearest,
        "2.7386436",
        "-1.4487790155914697",
        Greater,
        Less,
    );
    test(
        "Infinity+NaN*i",
        5,
        10,
        Nearest,
        Nearest,
        "Infinity",
        "NaN",
        Equal,
        Equal,
    );
    test(
        "NaN-Infinity*i",
        5,
        10,
        Nearest,
        Nearest,
        "Infinity",
        "NaN",
        Equal,
        Equal,
    );
    test("NaN", 5, 10, Nearest, Nearest, "NaN", "NaN", Equal, Equal);
    test(
        "1.0+NaN*i",
        5,
        10,
        Nearest,
        Nearest,
        "NaN",
        "NaN",
        Equal,
        Equal,
    );
    test(
        "-Infinity+1.0i",
        5,
        10,
        Nearest,
        Nearest,
        "Infinity",
        "3.141",
        Equal,
        Less,
    );
    test(
        "-Infinity-1.0i",
        5,
        10,
        Nearest,
        Nearest,
        "Infinity",
        "-3.141",
        Equal,
        Greater,
    );
    test(
        "Infinity-1.0i",
        5,
        10,
        Nearest,
        Nearest,
        "Infinity",
        "0.0",
        Equal,
        Equal,
    );
    test(
        "Infinity+Infinity*i",
        5,
        10,
        Nearest,
        Nearest,
        "Infinity",
        "0.7852",
        Equal,
        Less,
    );
    test(
        "-Infinity-Infinity*i",
        5,
        10,
        Nearest,
        Nearest,
        "Infinity",
        "-2.3555",
        Equal,
        Greater,
    );
    test(
        "-Infinity+Infinity*i",
        5,
        10,
        Nearest,
        Nearest,
        "Infinity",
        "2.3555",
        Equal,
        Less,
    );
    test(
        "2.0-Infinity*i",
        5,
        10,
        Nearest,
        Nearest,
        "Infinity",
        "-1.570",
        Equal,
        Greater,
    );
    test("0.0", 5, 10, Nearest, Nearest, "0.0", "0.0", Equal, Equal);
    test("-0.0", 5, 10, Nearest, Nearest, "0.0", "0.0", Equal, Equal);
    test("-0.0i", 5, 10, Nearest, Nearest, "0.0", "0.0", Equal, Equal);
    test(
        "-0.0-0.0i",
        5,
        10,
        Nearest,
        Nearest,
        "0.0",
        "0.0",
        Equal,
        Equal,
    );
    test(
        "1.5-0.0i", 5, 10, Nearest, Nearest, "1.5", "0.0", Equal, Equal,
    );
    test("1.5", 5, 10, Nearest, Nearest, "1.5", "0.0", Equal, Equal);
    test("-1.5", 5, 10, Nearest, Nearest, "1.5", "3.141", Equal, Less);
    test(
        "-1.5-0.0i",
        5,
        10,
        Nearest,
        Nearest,
        "1.5",
        "3.141",
        Equal,
        Less,
    );
    test(
        "-0.0+1.5i",
        5,
        10,
        Nearest,
        Nearest,
        "1.5",
        "1.570",
        Equal,
        Less,
    );
    test(
        "-1.5i", 5, 10, Nearest, Nearest, "1.5", "-1.570", Equal, Greater,
    );
    test(
        "-Infinity",
        5,
        10,
        Nearest,
        Nearest,
        "Infinity",
        "3.141",
        Equal,
        Less,
    );
    test(
        "1.0+1.0i", 5, 10, Nearest, Nearest, "1.44", "0.7852", Greater, Less,
    );
    test(
        "-1.0+1.0i",
        5,
        10,
        Nearest,
        Nearest,
        "1.44",
        "2.3555",
        Greater,
        Less,
    );
    test(
        "3.0+4.0i", 3, 10, Exact, Floor, "5.0", "0.92676", Equal, Less,
    );
    test("3.0+4.0i", 2, 10, Floor, Up, "4.0", "0.9277", Less, Greater);
    test("NaN", 2, 1, Exact, Exact, "NaN", "NaN", Equal, Equal);
    test("1.5", 2, 1, Exact, Exact, "1.5", "0.0", Equal, Equal);
    test("0.0", 2, 1, Exact, Exact, "0.0", "0.0", Equal, Equal);
    test(
        "Infinity", 2, 1, Exact, Exact, "Infinity", "0.0", Equal, Equal,
    );
}

#[test]
fn test_polar_form_prec() {
    let test = |s,
                prec_abs: u64,
                prec_arg: u64,
                abs_out: &str,
                arg_out: &str,
                o_abs_out: Ordering,
                o_arg_out: Ordering| {
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        for (abs, arg, o_abs, o_arg) in [
            x.clone().polar_form_prec(prec_abs, prec_arg),
            x.polar_form_prec_ref(prec_abs, prec_arg),
        ] {
            assert!(abs.is_valid());
            assert!(arg.is_valid());
            assert_eq!(abs.to_string(), abs_out);
            assert_eq!(arg.to_string(), arg_out);
            assert_eq!(o_abs, o_abs_out);
            assert_eq!(o_arg, o_arg_out);
        }
    };
    test("0.33333333-2.7182818i", 1, 1, "2.0", "-1.0", Less, Greater);
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        "2.0",
        "-1.4487790155914696712147260604722",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        "2.7386432922151806040898113840273",
        "-1.0",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        "2.7386436",
        "-1.4487790155914697",
        Greater,
        Less,
    );
    test("Infinity+NaN*i", 5, 10, "Infinity", "NaN", Equal, Equal);
    test("NaN-Infinity*i", 5, 10, "Infinity", "NaN", Equal, Equal);
    test("NaN", 5, 10, "NaN", "NaN", Equal, Equal);
    test("1.0+NaN*i", 5, 10, "NaN", "NaN", Equal, Equal);
    test("-Infinity+1.0i", 5, 10, "Infinity", "3.141", Equal, Less);
    test(
        "-Infinity-1.0i",
        5,
        10,
        "Infinity",
        "-3.141",
        Equal,
        Greater,
    );
    test("Infinity-1.0i", 5, 10, "Infinity", "0.0", Equal, Equal);
    test(
        "Infinity+Infinity*i",
        5,
        10,
        "Infinity",
        "0.7852",
        Equal,
        Less,
    );
    test(
        "-Infinity-Infinity*i",
        5,
        10,
        "Infinity",
        "-2.3555",
        Equal,
        Greater,
    );
    test(
        "-Infinity+Infinity*i",
        5,
        10,
        "Infinity",
        "2.3555",
        Equal,
        Less,
    );
    test(
        "2.0-Infinity*i",
        5,
        10,
        "Infinity",
        "-1.570",
        Equal,
        Greater,
    );
    test("0.0", 5, 10, "0.0", "0.0", Equal, Equal);
    test("-0.0", 5, 10, "0.0", "0.0", Equal, Equal);
    test("-0.0i", 5, 10, "0.0", "0.0", Equal, Equal);
    test("-0.0-0.0i", 5, 10, "0.0", "0.0", Equal, Equal);
    test("1.5-0.0i", 5, 10, "1.5", "0.0", Equal, Equal);
    test("1.5", 5, 10, "1.5", "0.0", Equal, Equal);
    test("-1.5", 5, 10, "1.5", "3.141", Equal, Less);
    test("-1.5-0.0i", 5, 10, "1.5", "3.141", Equal, Less);
    test("-0.0+1.5i", 5, 10, "1.5", "1.570", Equal, Less);
    test("-1.5i", 5, 10, "1.5", "-1.570", Equal, Greater);
    test("-Infinity", 5, 10, "Infinity", "3.141", Equal, Less);
    test("1.0+1.0i", 5, 10, "1.44", "0.7852", Greater, Less);
    test("-1.0+1.0i", 5, 10, "1.44", "2.3555", Greater, Less);
}

#[test]
#[should_panic]
fn polar_form_prec_round_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.polar_form_prec_round(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn polar_form_prec_round_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.polar_form_prec_round_ref(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn polar_form_prec_round_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.polar_form_prec_round(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn polar_form_prec_round_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.polar_form_prec_round_ref(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn polar_form_prec_round_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.polar_form_prec_round(10, 10, Exact, Floor);
}

#[test]
#[should_panic]
fn polar_form_prec_round_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.polar_form_prec_round_ref(10, 10, Exact, Floor);
}

#[test]
#[should_panic]
fn polar_form_prec_round_fail_4() {
    let x = ComplexBigExponentFloat::from_str("3.0+4.0i").unwrap();
    x.polar_form_prec_round(10, 10, Exact, Exact);
}

#[test]
#[should_panic]
fn polar_form_prec_round_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("3.0+4.0i").unwrap();
    x.polar_form_prec_round_ref(10, 10, Exact, Exact);
}

#[test]
#[should_panic]
fn polar_form_prec_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.polar_form_prec(0, 10);
}

#[test]
#[should_panic]
fn polar_form_prec_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.polar_form_prec_ref(0, 10);
}

#[test]
#[should_panic]
fn polar_form_prec_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.polar_form_prec(10, 0);
}

#[test]
#[should_panic]
fn polar_form_prec_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.polar_form_prec_ref(10, 0);
}

fn polar_form_prec_round_helper(
    (x, prec_abs, prec_arg, rm_abs, rm_arg): (
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (abs, arg, o_abs, o_arg) = x.polar_form_prec_round_ref(prec_abs, prec_arg, rm_abs, rm_arg);
    assert!(abs.is_valid());
    assert!(arg.is_valid());
    let (abs_alt, arg_alt, o_abs_alt, o_arg_alt) = x
        .clone()
        .polar_form_prec_round(prec_abs, prec_arg, rm_abs, rm_arg);
    assert_eq!(
        ComparableBigExponentFloatRef(&abs),
        ComparableBigExponentFloatRef(&abs_alt)
    );
    assert_eq!(
        ComparableBigExponentFloatRef(&arg),
        ComparableBigExponentFloatRef(&arg_alt)
    );
    assert_eq!(o_abs, o_abs_alt);
    assert_eq!(o_arg, o_arg_alt);
    // - the same as computing the absolute value and the argument separately
    let (abs_alt, o_abs_alt) = x.abs_prec_round_ref(prec_abs, rm_abs);
    let (arg_alt, o_arg_alt) = x.arg_prec_round_ref(prec_arg, rm_arg);
    assert_eq!(
        ComparableBigExponentFloatRef(&abs),
        ComparableBigExponentFloatRef(&abs_alt)
    );
    assert_eq!(
        ComparableBigExponentFloatRef(&arg),
        ComparableBigExponentFloatRef(&arg_alt)
    );
    assert_eq!(o_abs, o_abs_alt);
    assert_eq!(o_arg, o_arg_alt);
    // - the conjugate has the same absolute value and the opposite argument, except on the real
    //   axis
    if !arg.is_nan() && x.imaginary != 0u32 {
        let (abs_alt, arg_alt, o_abs_alt, o_arg_alt) = (&x)
            .conjugate()
            .polar_form_prec_round(prec_abs, prec_arg, rm_abs, -rm_arg);
        assert_eq!(
            ComparableBigExponentFloatRef(&abs_alt),
            ComparableBigExponentFloatRef(&abs)
        );
        assert_eq!(
            ComparableBigExponentFloatRef(&arg_alt),
            ComparableBigExponentFloatRef(&-arg)
        );
        assert_eq!(o_abs_alt, o_abs);
        assert_eq!(o_arg_alt, o_arg.reverse());
    }
}

#[test]
fn polar_form_prec_round_properties() {
    complex_big_exponent_float_part_precs_and_rms_gen_var_3()
        .test_properties(polar_form_prec_round_helper);
}

fn polar_form_prec_helper((x, prec_abs, prec_arg): (ComplexBigExponentFloat, u64, u64)) {
    let (abs, arg, o_abs, o_arg) = x.polar_form_prec_ref(prec_abs, prec_arg);
    assert!(abs.is_valid());
    assert!(arg.is_valid());
    let (abs_alt, arg_alt, o_abs_alt, o_arg_alt) = x.clone().polar_form_prec(prec_abs, prec_arg);
    assert_eq!(
        ComparableBigExponentFloatRef(&abs),
        ComparableBigExponentFloatRef(&abs_alt)
    );
    assert_eq!(
        ComparableBigExponentFloatRef(&arg),
        ComparableBigExponentFloatRef(&arg_alt)
    );
    assert_eq!(o_abs, o_abs_alt);
    assert_eq!(o_arg, o_arg_alt);
    // - the same as computing the absolute value and the argument separately
    let (abs_alt, o_abs_alt) = x.abs_prec_ref(prec_abs);
    let (arg_alt, o_arg_alt) = x.arg_prec_ref(prec_arg);
    assert_eq!(
        ComparableBigExponentFloatRef(&abs),
        ComparableBigExponentFloatRef(&abs_alt)
    );
    assert_eq!(
        ComparableBigExponentFloatRef(&arg),
        ComparableBigExponentFloatRef(&arg_alt)
    );
    assert_eq!(o_abs, o_abs_alt);
    assert_eq!(o_arg, o_arg_alt);
    let (abs_alt, arg_alt, o_abs_alt, o_arg_alt) =
        x.polar_form_prec_round_ref(prec_abs, prec_arg, Nearest, Nearest);
    assert_eq!(
        ComparableBigExponentFloatRef(&abs),
        ComparableBigExponentFloatRef(&abs_alt)
    );
    assert_eq!(
        ComparableBigExponentFloatRef(&arg),
        ComparableBigExponentFloatRef(&arg_alt)
    );
    assert_eq!(o_abs, o_abs_alt);
    assert_eq!(o_arg, o_arg_alt);
    // - the conjugate has the same absolute value and the opposite argument, except on the real
    //   axis
    if !arg.is_nan() && x.imaginary != 0u32 {
        let (abs_alt, arg_alt, o_abs_alt, o_arg_alt) =
            (&x).conjugate().polar_form_prec(prec_abs, prec_arg);
        assert_eq!(
            ComparableBigExponentFloatRef(&abs_alt),
            ComparableBigExponentFloatRef(&abs)
        );
        assert_eq!(
            ComparableBigExponentFloatRef(&arg_alt),
            ComparableBigExponentFloatRef(&-arg)
        );
        assert_eq!(o_abs_alt, o_abs);
        assert_eq!(o_arg_alt, o_arg.reverse());
    }
}

#[test]
fn polar_form_prec_properties() {
    complex_big_exponent_float_part_precs_gen().test_properties(polar_form_prec_helper);
}

#[test]
fn test_polar_form_with_period_prec_round() {
    let test = |s,
                u: u64,
                prec_abs: u64,
                prec_arg: u64,
                rm_abs,
                rm_arg,
                abs_out: &str,
                arg_out: &str,
                o_abs_out: Ordering,
                o_arg_out: Ordering| {
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        for (abs, arg, o_abs, o_arg) in [
            x.clone()
                .polar_form_with_period_prec_round(u, prec_abs, prec_arg, rm_abs, rm_arg),
            x.polar_form_with_period_prec_round_ref(u, prec_abs, prec_arg, rm_abs, rm_arg),
        ] {
            assert!(abs.is_valid());
            assert!(arg.is_valid());
            assert_eq!(abs.to_string(), abs_out);
            assert_eq!(arg.to_string(), arg_out);
            assert_eq!(o_abs, o_abs_out);
            assert_eq!(o_arg, o_arg_out);
        }
    };
    test(
        "0.33333333-2.7182818i",
        360,
        1,
        1,
        Floor,
        Ceiling,
        "2.0",
        "-64.0",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        360,
        1,
        1,
        Ceiling,
        Floor,
        "4.0",
        "-1.3e2",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        360,
        1,
        1,
        Down,
        Up,
        "2.0",
        "-1.3e2",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        360,
        1,
        1,
        Up,
        Down,
        "4.0",
        "-64.0",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        360,
        1,
        1,
        Nearest,
        Nearest,
        "2.0",
        "-64.0",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        360,
        1,
        100,
        Floor,
        Ceiling,
        "2.0",
        "-83.008923040509300324395804626792",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        360,
        1,
        100,
        Ceiling,
        Floor,
        "4.0",
        "-83.00892304050930032439580462689",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        360,
        1,
        100,
        Down,
        Up,
        "2.0",
        "-83.00892304050930032439580462689",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        360,
        1,
        100,
        Up,
        Down,
        "4.0",
        "-83.008923040509300324395804626792",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        360,
        1,
        100,
        Nearest,
        Nearest,
        "2.0",
        "-83.008923040509300324395804626792",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        360,
        100,
        1,
        Floor,
        Ceiling,
        "2.738643292215180604089811384024",
        "-64.0",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        360,
        100,
        1,
        Ceiling,
        Floor,
        "2.7386432922151806040898113840273",
        "-1.3e2",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        360,
        100,
        1,
        Down,
        Up,
        "2.738643292215180604089811384024",
        "-1.3e2",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        360,
        100,
        1,
        Up,
        Down,
        "2.7386432922151806040898113840273",
        "-64.0",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        360,
        100,
        1,
        Nearest,
        Nearest,
        "2.7386432922151806040898113840273",
        "-64.0",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        360,
        20,
        53,
        Floor,
        Ceiling,
        "2.738640",
        "-83.008923040509288",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        360,
        20,
        53,
        Ceiling,
        Floor,
        "2.7386436",
        "-83.008923040509302",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        360,
        20,
        53,
        Down,
        Up,
        "2.738640",
        "-83.008923040509302",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        360,
        20,
        53,
        Up,
        Down,
        "2.7386436",
        "-83.008923040509288",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        360,
        20,
        53,
        Nearest,
        Nearest,
        "2.7386436",
        "-83.008923040509302",
        Greater,
        Less,
    );
    test(
        "Infinity+NaN*i",
        360,
        5,
        10,
        Nearest,
        Nearest,
        "Infinity",
        "NaN",
        Equal,
        Equal,
    );
    test(
        "NaN-Infinity*i",
        360,
        5,
        10,
        Nearest,
        Nearest,
        "Infinity",
        "NaN",
        Equal,
        Equal,
    );
    test(
        "NaN", 360, 5, 10, Nearest, Nearest, "NaN", "NaN", Equal, Equal,
    );
    test(
        "1.0+NaN*i",
        360,
        5,
        10,
        Nearest,
        Nearest,
        "NaN",
        "NaN",
        Equal,
        Equal,
    );
    test(
        "-Infinity+1.0i",
        360,
        5,
        10,
        Nearest,
        Nearest,
        "Infinity",
        "180.0",
        Equal,
        Equal,
    );
    test(
        "-Infinity-1.0i",
        360,
        5,
        10,
        Nearest,
        Nearest,
        "Infinity",
        "-180.0",
        Equal,
        Equal,
    );
    test(
        "Infinity-1.0i",
        360,
        5,
        10,
        Nearest,
        Nearest,
        "Infinity",
        "0.0",
        Equal,
        Equal,
    );
    test(
        "Infinity+Infinity*i",
        360,
        5,
        10,
        Nearest,
        Nearest,
        "Infinity",
        "45.0",
        Equal,
        Equal,
    );
    test(
        "-Infinity-Infinity*i",
        360,
        5,
        10,
        Nearest,
        Nearest,
        "Infinity",
        "-135.0",
        Equal,
        Equal,
    );
    test(
        "-Infinity+Infinity*i",
        360,
        5,
        10,
        Nearest,
        Nearest,
        "Infinity",
        "135.0",
        Equal,
        Equal,
    );
    test(
        "2.0-Infinity*i",
        360,
        5,
        10,
        Nearest,
        Nearest,
        "Infinity",
        "-90.0",
        Equal,
        Equal,
    );
    test(
        "0.0", 360, 5, 10, Nearest, Nearest, "0.0", "0.0", Equal, Equal,
    );
    test(
        "-0.0", 360, 5, 10, Nearest, Nearest, "0.0", "0.0", Equal, Equal,
    );
    test(
        "-0.0i", 360, 5, 10, Nearest, Nearest, "0.0", "0.0", Equal, Equal,
    );
    test(
        "-0.0-0.0i",
        360,
        5,
        10,
        Nearest,
        Nearest,
        "0.0",
        "0.0",
        Equal,
        Equal,
    );
    test(
        "1.5-0.0i", 360, 5, 10, Nearest, Nearest, "1.5", "0.0", Equal, Equal,
    );
    test(
        "1.5", 360, 5, 10, Nearest, Nearest, "1.5", "0.0", Equal, Equal,
    );
    test(
        "-1.5", 360, 5, 10, Nearest, Nearest, "1.5", "180.0", Equal, Equal,
    );
    test(
        "-1.5-0.0i",
        360,
        5,
        10,
        Nearest,
        Nearest,
        "1.5",
        "180.0",
        Equal,
        Equal,
    );
    test(
        "-0.0+1.5i",
        360,
        5,
        10,
        Nearest,
        Nearest,
        "1.5",
        "90.0",
        Equal,
        Equal,
    );
    test(
        "-1.5i", 360, 5, 10, Nearest, Nearest, "1.5", "-90.0", Equal, Equal,
    );
    test(
        "-Infinity",
        360,
        5,
        10,
        Nearest,
        Nearest,
        "Infinity",
        "180.0",
        Equal,
        Equal,
    );
    test(
        "1.0+1.0i", 360, 5, 10, Nearest, Nearest, "1.44", "45.0", Greater, Equal,
    );
    test(
        "-1.0+1.0i",
        360,
        5,
        10,
        Nearest,
        Nearest,
        "1.44",
        "135.0",
        Greater,
        Equal,
    );
    test(
        "3.0+4.0i", 360, 3, 10, Exact, Floor, "5.0", "53.12", Equal, Less,
    );
    test(
        "3.0+4.0i", 360, 2, 10, Floor, Up, "4.0", "53.188", Less, Greater,
    );
    test("NaN", 360, 2, 1, Exact, Exact, "NaN", "NaN", Equal, Equal);
    test("1.5", 360, 2, 1, Exact, Exact, "1.5", "0.0", Equal, Equal);
    test("0.0", 360, 2, 1, Exact, Exact, "0.0", "0.0", Equal, Equal);
    test(
        "Infinity", 360, 2, 1, Exact, Exact, "Infinity", "0.0", Equal, Equal,
    );
    test(
        "0.33333333-2.7182818i",
        7,
        1,
        1,
        Floor,
        Ceiling,
        "2.0",
        "-1.0",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        7,
        1,
        1,
        Ceiling,
        Floor,
        "4.0",
        "-2.0",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        7,
        1,
        1,
        Down,
        Up,
        "2.0",
        "-2.0",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        7,
        1,
        1,
        Up,
        Down,
        "4.0",
        "-1.0",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        7,
        1,
        1,
        Nearest,
        Nearest,
        "2.0",
        "-2.0",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        7,
        1,
        100,
        Floor,
        Ceiling,
        "2.0",
        "-1.6140623924543475063076962010751",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        7,
        1,
        100,
        Ceiling,
        Floor,
        "4.0",
        "-1.614062392454347506307696201077",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        7,
        1,
        100,
        Down,
        Up,
        "2.0",
        "-1.614062392454347506307696201077",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        7,
        1,
        100,
        Up,
        Down,
        "4.0",
        "-1.6140623924543475063076962010751",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        7,
        1,
        100,
        Nearest,
        Nearest,
        "2.0",
        "-1.614062392454347506307696201077",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        7,
        100,
        1,
        Floor,
        Ceiling,
        "2.738643292215180604089811384024",
        "-1.0",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        7,
        100,
        1,
        Ceiling,
        Floor,
        "2.7386432922151806040898113840273",
        "-2.0",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        7,
        100,
        1,
        Down,
        Up,
        "2.738643292215180604089811384024",
        "-2.0",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        7,
        100,
        1,
        Up,
        Down,
        "2.7386432922151806040898113840273",
        "-1.0",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        7,
        100,
        1,
        Nearest,
        Nearest,
        "2.7386432922151806040898113840273",
        "-2.0",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        7,
        20,
        53,
        Floor,
        Ceiling,
        "2.738640",
        "-1.6140623924543473",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        7,
        20,
        53,
        Ceiling,
        Floor,
        "2.7386436",
        "-1.6140623924543476",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        7,
        20,
        53,
        Down,
        Up,
        "2.738640",
        "-1.6140623924543476",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        7,
        20,
        53,
        Up,
        Down,
        "2.7386436",
        "-1.6140623924543473",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        7,
        20,
        53,
        Nearest,
        Nearest,
        "2.7386436",
        "-1.6140623924543476",
        Greater,
        Less,
    );
    test(
        "Infinity+NaN*i",
        7,
        5,
        10,
        Nearest,
        Nearest,
        "Infinity",
        "NaN",
        Equal,
        Equal,
    );
    test(
        "NaN-Infinity*i",
        7,
        5,
        10,
        Nearest,
        Nearest,
        "Infinity",
        "NaN",
        Equal,
        Equal,
    );
    test(
        "NaN", 7, 5, 10, Nearest, Nearest, "NaN", "NaN", Equal, Equal,
    );
    test(
        "1.0+NaN*i",
        7,
        5,
        10,
        Nearest,
        Nearest,
        "NaN",
        "NaN",
        Equal,
        Equal,
    );
    test(
        "-Infinity+1.0i",
        7,
        5,
        10,
        Nearest,
        Nearest,
        "Infinity",
        "3.5",
        Equal,
        Equal,
    );
    test(
        "-Infinity-1.0i",
        7,
        5,
        10,
        Nearest,
        Nearest,
        "Infinity",
        "-3.5",
        Equal,
        Equal,
    );
    test(
        "Infinity-1.0i",
        7,
        5,
        10,
        Nearest,
        Nearest,
        "Infinity",
        "0.0",
        Equal,
        Equal,
    );
    test(
        "Infinity+Infinity*i",
        7,
        5,
        10,
        Nearest,
        Nearest,
        "Infinity",
        "0.88",
        Equal,
        Equal,
    );
    test(
        "-Infinity-Infinity*i",
        7,
        5,
        10,
        Nearest,
        Nearest,
        "Infinity",
        "-2.62",
        Equal,
        Equal,
    );
    test(
        "-Infinity+Infinity*i",
        7,
        5,
        10,
        Nearest,
        Nearest,
        "Infinity",
        "2.62",
        Equal,
        Equal,
    );
    test(
        "2.0-Infinity*i",
        7,
        5,
        10,
        Nearest,
        Nearest,
        "Infinity",
        "-1.8",
        Equal,
        Equal,
    );
    test(
        "0.0", 7, 5, 10, Nearest, Nearest, "0.0", "0.0", Equal, Equal,
    );
    test(
        "-0.0", 7, 5, 10, Nearest, Nearest, "0.0", "0.0", Equal, Equal,
    );
    test(
        "-0.0i", 7, 5, 10, Nearest, Nearest, "0.0", "0.0", Equal, Equal,
    );
    test(
        "-0.0-0.0i",
        7,
        5,
        10,
        Nearest,
        Nearest,
        "0.0",
        "0.0",
        Equal,
        Equal,
    );
    test(
        "1.5-0.0i", 7, 5, 10, Nearest, Nearest, "1.5", "0.0", Equal, Equal,
    );
    test(
        "1.5", 7, 5, 10, Nearest, Nearest, "1.5", "0.0", Equal, Equal,
    );
    test(
        "-1.5", 7, 5, 10, Nearest, Nearest, "1.5", "3.5", Equal, Equal,
    );
    test(
        "-1.5-0.0i",
        7,
        5,
        10,
        Nearest,
        Nearest,
        "1.5",
        "3.5",
        Equal,
        Equal,
    );
    test(
        "-0.0+1.5i",
        7,
        5,
        10,
        Nearest,
        Nearest,
        "1.5",
        "1.8",
        Equal,
        Equal,
    );
    test(
        "-1.5i", 7, 5, 10, Nearest, Nearest, "1.5", "-1.8", Equal, Equal,
    );
    test(
        "-Infinity",
        7,
        5,
        10,
        Nearest,
        Nearest,
        "Infinity",
        "3.5",
        Equal,
        Equal,
    );
    test(
        "1.0+1.0i", 7, 5, 10, Nearest, Nearest, "1.44", "0.88", Greater, Equal,
    );
    test(
        "-1.0+1.0i",
        7,
        5,
        10,
        Nearest,
        Nearest,
        "1.44",
        "2.62",
        Greater,
        Equal,
    );
    test(
        "3.0+4.0i", 7, 3, 10, Exact, Floor, "5.0", "1.03", Equal, Less,
    );
    test(
        "3.0+4.0i", 7, 2, 10, Floor, Up, "4.0", "1.0332", Less, Greater,
    );
    test("NaN", 7, 2, 1, Exact, Exact, "NaN", "NaN", Equal, Equal);
    test("1.5", 7, 2, 1, Exact, Exact, "1.5", "0.0", Equal, Equal);
    test("0.0", 7, 2, 1, Exact, Exact, "0.0", "0.0", Equal, Equal);
    test(
        "Infinity", 7, 2, 1, Exact, Exact, "Infinity", "0.0", Equal, Equal,
    );
    test(
        "-1.0+1.0i",
        360,
        10,
        8,
        Floor,
        Exact,
        "1.414",
        "135.0",
        Less,
        Equal,
    );
    test(
        "-1.5", 360, 2, 8, Exact, Exact, "1.5", "180.0", Equal, Equal,
    );
    test(
        "0.33333333-2.7182818i",
        0,
        10,
        1,
        Nearest,
        Exact,
        "2.7383",
        "0.0",
        Less,
        Equal,
    );
}

#[test]
fn test_polar_form_with_period_prec() {
    let test = |s,
                u: u64,
                prec_abs: u64,
                prec_arg: u64,
                abs_out: &str,
                arg_out: &str,
                o_abs_out: Ordering,
                o_arg_out: Ordering| {
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        for (abs, arg, o_abs, o_arg) in [
            x.clone().polar_form_with_period_prec(u, prec_abs, prec_arg),
            x.polar_form_with_period_prec_ref(u, prec_abs, prec_arg),
        ] {
            assert!(abs.is_valid());
            assert!(arg.is_valid());
            assert_eq!(abs.to_string(), abs_out);
            assert_eq!(arg.to_string(), arg_out);
            assert_eq!(o_abs, o_abs_out);
            assert_eq!(o_arg, o_arg_out);
        }
    };
    test(
        "0.33333333-2.7182818i",
        360,
        1,
        1,
        "2.0",
        "-64.0",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        360,
        1,
        100,
        "2.0",
        "-83.008923040509300324395804626792",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        360,
        100,
        1,
        "2.7386432922151806040898113840273",
        "-64.0",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        360,
        20,
        53,
        "2.7386436",
        "-83.008923040509302",
        Greater,
        Less,
    );
    test(
        "Infinity+NaN*i",
        360,
        5,
        10,
        "Infinity",
        "NaN",
        Equal,
        Equal,
    );
    test(
        "NaN-Infinity*i",
        360,
        5,
        10,
        "Infinity",
        "NaN",
        Equal,
        Equal,
    );
    test("NaN", 360, 5, 10, "NaN", "NaN", Equal, Equal);
    test("1.0+NaN*i", 360, 5, 10, "NaN", "NaN", Equal, Equal);
    test(
        "-Infinity+1.0i",
        360,
        5,
        10,
        "Infinity",
        "180.0",
        Equal,
        Equal,
    );
    test(
        "-Infinity-1.0i",
        360,
        5,
        10,
        "Infinity",
        "-180.0",
        Equal,
        Equal,
    );
    test("Infinity-1.0i", 360, 5, 10, "Infinity", "0.0", Equal, Equal);
    test(
        "Infinity+Infinity*i",
        360,
        5,
        10,
        "Infinity",
        "45.0",
        Equal,
        Equal,
    );
    test(
        "-Infinity-Infinity*i",
        360,
        5,
        10,
        "Infinity",
        "-135.0",
        Equal,
        Equal,
    );
    test(
        "-Infinity+Infinity*i",
        360,
        5,
        10,
        "Infinity",
        "135.0",
        Equal,
        Equal,
    );
    test(
        "2.0-Infinity*i",
        360,
        5,
        10,
        "Infinity",
        "-90.0",
        Equal,
        Equal,
    );
    test("0.0", 360, 5, 10, "0.0", "0.0", Equal, Equal);
    test("-0.0", 360, 5, 10, "0.0", "0.0", Equal, Equal);
    test("-0.0i", 360, 5, 10, "0.0", "0.0", Equal, Equal);
    test("-0.0-0.0i", 360, 5, 10, "0.0", "0.0", Equal, Equal);
    test("1.5-0.0i", 360, 5, 10, "1.5", "0.0", Equal, Equal);
    test("1.5", 360, 5, 10, "1.5", "0.0", Equal, Equal);
    test("-1.5", 360, 5, 10, "1.5", "180.0", Equal, Equal);
    test("-1.5-0.0i", 360, 5, 10, "1.5", "180.0", Equal, Equal);
    test("-0.0+1.5i", 360, 5, 10, "1.5", "90.0", Equal, Equal);
    test("-1.5i", 360, 5, 10, "1.5", "-90.0", Equal, Equal);
    test("-Infinity", 360, 5, 10, "Infinity", "180.0", Equal, Equal);
    test("1.0+1.0i", 360, 5, 10, "1.44", "45.0", Greater, Equal);
    test("-1.0+1.0i", 360, 5, 10, "1.44", "135.0", Greater, Equal);
    test("0.33333333-2.7182818i", 7, 1, 1, "2.0", "-2.0", Less, Less);
    test(
        "0.33333333-2.7182818i",
        7,
        1,
        100,
        "2.0",
        "-1.614062392454347506307696201077",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        7,
        100,
        1,
        "2.7386432922151806040898113840273",
        "-2.0",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        7,
        20,
        53,
        "2.7386436",
        "-1.6140623924543476",
        Greater,
        Less,
    );
    test("Infinity+NaN*i", 7, 5, 10, "Infinity", "NaN", Equal, Equal);
    test("NaN-Infinity*i", 7, 5, 10, "Infinity", "NaN", Equal, Equal);
    test("NaN", 7, 5, 10, "NaN", "NaN", Equal, Equal);
    test("1.0+NaN*i", 7, 5, 10, "NaN", "NaN", Equal, Equal);
    test("-Infinity+1.0i", 7, 5, 10, "Infinity", "3.5", Equal, Equal);
    test("-Infinity-1.0i", 7, 5, 10, "Infinity", "-3.5", Equal, Equal);
    test("Infinity-1.0i", 7, 5, 10, "Infinity", "0.0", Equal, Equal);
    test(
        "Infinity+Infinity*i",
        7,
        5,
        10,
        "Infinity",
        "0.88",
        Equal,
        Equal,
    );
    test(
        "-Infinity-Infinity*i",
        7,
        5,
        10,
        "Infinity",
        "-2.62",
        Equal,
        Equal,
    );
    test(
        "-Infinity+Infinity*i",
        7,
        5,
        10,
        "Infinity",
        "2.62",
        Equal,
        Equal,
    );
    test("2.0-Infinity*i", 7, 5, 10, "Infinity", "-1.8", Equal, Equal);
    test("0.0", 7, 5, 10, "0.0", "0.0", Equal, Equal);
    test("-0.0", 7, 5, 10, "0.0", "0.0", Equal, Equal);
    test("-0.0i", 7, 5, 10, "0.0", "0.0", Equal, Equal);
    test("-0.0-0.0i", 7, 5, 10, "0.0", "0.0", Equal, Equal);
    test("1.5-0.0i", 7, 5, 10, "1.5", "0.0", Equal, Equal);
    test("1.5", 7, 5, 10, "1.5", "0.0", Equal, Equal);
    test("-1.5", 7, 5, 10, "1.5", "3.5", Equal, Equal);
    test("-1.5-0.0i", 7, 5, 10, "1.5", "3.5", Equal, Equal);
    test("-0.0+1.5i", 7, 5, 10, "1.5", "1.8", Equal, Equal);
    test("-1.5i", 7, 5, 10, "1.5", "-1.8", Equal, Equal);
    test("-Infinity", 7, 5, 10, "Infinity", "3.5", Equal, Equal);
    test("1.0+1.0i", 7, 5, 10, "1.44", "0.88", Greater, Equal);
    test("-1.0+1.0i", 7, 5, 10, "1.44", "2.62", Greater, Equal);
    test("-1.0+1.0i", 360, 1, 8, "1.0", "135.0", Less, Equal);
    test(
        "0.33333333-2.7182818i",
        0,
        10,
        1,
        "2.7383",
        "0.0",
        Less,
        Equal,
    );
}

#[test]
#[should_panic]
fn polar_form_with_period_prec_round_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.polar_form_with_period_prec_round(360, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn polar_form_with_period_prec_round_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.polar_form_with_period_prec_round_ref(360, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn polar_form_with_period_prec_round_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.polar_form_with_period_prec_round(360, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn polar_form_with_period_prec_round_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.polar_form_with_period_prec_round_ref(360, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn polar_form_with_period_prec_round_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.polar_form_with_period_prec_round(360, 10, 10, Exact, Floor);
}

#[test]
#[should_panic]
fn polar_form_with_period_prec_round_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.polar_form_with_period_prec_round_ref(360, 10, 10, Exact, Floor);
}

#[test]
#[should_panic]
fn polar_form_with_period_prec_round_fail_4() {
    let x = ComplexBigExponentFloat::from_str("3.0+4.0i").unwrap();
    x.polar_form_with_period_prec_round(360, 10, 10, Exact, Exact);
}

#[test]
#[should_panic]
fn polar_form_with_period_prec_round_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("3.0+4.0i").unwrap();
    x.polar_form_with_period_prec_round_ref(360, 10, 10, Exact, Exact);
}

#[test]
#[should_panic]
fn polar_form_with_period_prec_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.polar_form_with_period_prec(360, 0, 10);
}

#[test]
#[should_panic]
fn polar_form_with_period_prec_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.polar_form_with_period_prec_ref(360, 0, 10);
}

#[test]
#[should_panic]
fn polar_form_with_period_prec_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.polar_form_with_period_prec(360, 10, 0);
}

#[test]
#[should_panic]
fn polar_form_with_period_prec_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.polar_form_with_period_prec_ref(360, 10, 0);
}

fn polar_form_with_period_prec_round_helper(
    (x, u, prec_abs, prec_arg, rm_abs, rm_arg): (
        ComplexBigExponentFloat,
        u64,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (abs, arg, o_abs, o_arg) =
        x.polar_form_with_period_prec_round_ref(u, prec_abs, prec_arg, rm_abs, rm_arg);
    assert!(abs.is_valid());
    assert!(arg.is_valid());
    let (abs_alt, arg_alt, o_abs_alt, o_arg_alt) = x
        .clone()
        .polar_form_with_period_prec_round(u, prec_abs, prec_arg, rm_abs, rm_arg);
    assert_eq!(
        ComparableBigExponentFloatRef(&abs),
        ComparableBigExponentFloatRef(&abs_alt)
    );
    assert_eq!(
        ComparableBigExponentFloatRef(&arg),
        ComparableBigExponentFloatRef(&arg_alt)
    );
    assert_eq!(o_abs, o_abs_alt);
    assert_eq!(o_arg, o_arg_alt);
    // - the same as computing the absolute value and the argument separately
    let (abs_alt, o_abs_alt) = x.abs_prec_round_ref(prec_abs, rm_abs);
    let (arg_alt, o_arg_alt) = x.arg_with_period_prec_round_ref(u, prec_arg, rm_arg);
    assert_eq!(
        ComparableBigExponentFloatRef(&abs),
        ComparableBigExponentFloatRef(&abs_alt)
    );
    assert_eq!(
        ComparableBigExponentFloatRef(&arg),
        ComparableBigExponentFloatRef(&arg_alt)
    );
    assert_eq!(o_abs, o_abs_alt);
    assert_eq!(o_arg, o_arg_alt);
    // - the conjugate has the same absolute value and the opposite argument, except on the real
    //   axis
    if !arg.is_nan() && x.imaginary != 0u32 {
        let (abs_alt, arg_alt, o_abs_alt, o_arg_alt) = (&x)
            .conjugate()
            .polar_form_with_period_prec_round(u, prec_abs, prec_arg, rm_abs, -rm_arg);
        assert_eq!(
            ComparableBigExponentFloatRef(&abs_alt),
            ComparableBigExponentFloatRef(&abs)
        );
        assert_eq!(
            ComparableBigExponentFloatRef(&arg_alt),
            ComparableBigExponentFloatRef(&-arg)
        );
        assert_eq!(o_abs_alt, o_abs);
        assert_eq!(o_arg_alt, o_arg.reverse());
    }
}

#[test]
fn polar_form_with_period_prec_round_properties() {
    complex_big_exponent_float_period_part_precs_and_rms_gen()
        .test_properties(polar_form_with_period_prec_round_helper);
}

fn polar_form_with_period_prec_helper(
    (x, u, prec_abs, prec_arg): (ComplexBigExponentFloat, u64, u64, u64),
) {
    let (abs, arg, o_abs, o_arg) = x.polar_form_with_period_prec_ref(u, prec_abs, prec_arg);
    assert!(abs.is_valid());
    assert!(arg.is_valid());
    let (abs_alt, arg_alt, o_abs_alt, o_arg_alt) =
        x.clone().polar_form_with_period_prec(u, prec_abs, prec_arg);
    assert_eq!(
        ComparableBigExponentFloatRef(&abs),
        ComparableBigExponentFloatRef(&abs_alt)
    );
    assert_eq!(
        ComparableBigExponentFloatRef(&arg),
        ComparableBigExponentFloatRef(&arg_alt)
    );
    assert_eq!(o_abs, o_abs_alt);
    assert_eq!(o_arg, o_arg_alt);
    // - the same as computing the absolute value and the argument separately
    let (abs_alt, o_abs_alt) = x.abs_prec_ref(prec_abs);
    let (arg_alt, o_arg_alt) = x.arg_with_period_prec_ref(u, prec_arg);
    assert_eq!(
        ComparableBigExponentFloatRef(&abs),
        ComparableBigExponentFloatRef(&abs_alt)
    );
    assert_eq!(
        ComparableBigExponentFloatRef(&arg),
        ComparableBigExponentFloatRef(&arg_alt)
    );
    assert_eq!(o_abs, o_abs_alt);
    assert_eq!(o_arg, o_arg_alt);
    let (abs_alt, arg_alt, o_abs_alt, o_arg_alt) =
        x.polar_form_with_period_prec_round_ref(u, prec_abs, prec_arg, Nearest, Nearest);
    assert_eq!(
        ComparableBigExponentFloatRef(&abs),
        ComparableBigExponentFloatRef(&abs_alt)
    );
    assert_eq!(
        ComparableBigExponentFloatRef(&arg),
        ComparableBigExponentFloatRef(&arg_alt)
    );
    assert_eq!(o_abs, o_abs_alt);
    assert_eq!(o_arg, o_arg_alt);
    // - the conjugate has the same absolute value and the opposite argument, except on the real
    //   axis
    if !arg.is_nan() && x.imaginary != 0u32 {
        let (abs_alt, arg_alt, o_abs_alt, o_arg_alt) = (&x)
            .conjugate()
            .polar_form_with_period_prec(u, prec_abs, prec_arg);
        assert_eq!(
            ComparableBigExponentFloatRef(&abs_alt),
            ComparableBigExponentFloatRef(&abs)
        );
        assert_eq!(
            ComparableBigExponentFloatRef(&arg_alt),
            ComparableBigExponentFloatRef(&-arg)
        );
        assert_eq!(o_abs_alt, o_abs);
        assert_eq!(o_arg_alt, o_arg.reverse());
    }
}

#[test]
fn polar_form_with_period_prec_properties() {
    complex_big_exponent_float_period_part_precs_gen()
        .test_properties(polar_form_with_period_prec_helper);
}

#[test]
fn test_polar_form_pi_prec_round() {
    let test = |s,
                prec_abs: u64,
                prec_arg: u64,
                rm_abs,
                rm_arg,
                abs_out: &str,
                arg_out: &str,
                o_abs_out: Ordering,
                o_arg_out: Ordering| {
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        for (abs, arg, o_abs, o_arg) in [
            x.clone()
                .polar_form_pi_prec_round(prec_abs, prec_arg, rm_abs, rm_arg),
            x.polar_form_pi_prec_round_ref(prec_abs, prec_arg, rm_abs, rm_arg),
        ] {
            assert!(abs.is_valid());
            assert!(arg.is_valid());
            assert_eq!(abs.to_string(), abs_out);
            assert_eq!(arg.to_string(), arg_out);
            assert_eq!(o_abs, o_abs_out);
            assert_eq!(o_arg, o_arg_out);
        }
    };
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Floor,
        Ceiling,
        "2.0",
        "-0.25",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Ceiling,
        Floor,
        "4.0",
        "-0.50",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Down,
        Up,
        "2.0",
        "-0.50",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Up,
        Down,
        "4.0",
        "-0.25",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Nearest,
        Nearest,
        "2.0",
        "-0.50",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Floor,
        Ceiling,
        "2.0",
        "-0.4611606835583850018021989145932",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Ceiling,
        Floor,
        "4.0",
        "-0.46116068355838500180219891459363",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Down,
        Up,
        "2.0",
        "-0.46116068355838500180219891459363",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Up,
        Down,
        "4.0",
        "-0.4611606835583850018021989145932",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Nearest,
        Nearest,
        "2.0",
        "-0.4611606835583850018021989145932",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Floor,
        Ceiling,
        "2.738643292215180604089811384024",
        "-0.25",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Ceiling,
        Floor,
        "2.7386432922151806040898113840273",
        "-0.50",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Down,
        Up,
        "2.738643292215180604089811384024",
        "-0.50",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Up,
        Down,
        "2.7386432922151806040898113840273",
        "-0.25",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Nearest,
        Nearest,
        "2.7386432922151806040898113840273",
        "-0.50",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Floor,
        Ceiling,
        "2.738640",
        "-0.46116068355838497",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Ceiling,
        Floor,
        "2.7386436",
        "-0.46116068355838502",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Down,
        Up,
        "2.738640",
        "-0.46116068355838502",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Up,
        Down,
        "2.7386436",
        "-0.46116068355838497",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Nearest,
        Nearest,
        "2.7386436",
        "-0.46116068355838502",
        Greater,
        Less,
    );
    test(
        "Infinity+NaN*i",
        5,
        10,
        Nearest,
        Nearest,
        "Infinity",
        "NaN",
        Equal,
        Equal,
    );
    test(
        "NaN-Infinity*i",
        5,
        10,
        Nearest,
        Nearest,
        "Infinity",
        "NaN",
        Equal,
        Equal,
    );
    test("NaN", 5, 10, Nearest, Nearest, "NaN", "NaN", Equal, Equal);
    test(
        "1.0+NaN*i",
        5,
        10,
        Nearest,
        Nearest,
        "NaN",
        "NaN",
        Equal,
        Equal,
    );
    test(
        "-Infinity+1.0i",
        5,
        10,
        Nearest,
        Nearest,
        "Infinity",
        "1.0",
        Equal,
        Equal,
    );
    test(
        "-Infinity-1.0i",
        5,
        10,
        Nearest,
        Nearest,
        "Infinity",
        "-1.0",
        Equal,
        Equal,
    );
    test(
        "Infinity-1.0i",
        5,
        10,
        Nearest,
        Nearest,
        "Infinity",
        "0.0",
        Equal,
        Equal,
    );
    test(
        "Infinity+Infinity*i",
        5,
        10,
        Nearest,
        Nearest,
        "Infinity",
        "0.25",
        Equal,
        Equal,
    );
    test(
        "-Infinity-Infinity*i",
        5,
        10,
        Nearest,
        Nearest,
        "Infinity",
        "-0.75",
        Equal,
        Equal,
    );
    test(
        "-Infinity+Infinity*i",
        5,
        10,
        Nearest,
        Nearest,
        "Infinity",
        "0.75",
        Equal,
        Equal,
    );
    test(
        "2.0-Infinity*i",
        5,
        10,
        Nearest,
        Nearest,
        "Infinity",
        "-0.50",
        Equal,
        Equal,
    );
    test("0.0", 5, 10, Nearest, Nearest, "0.0", "0.0", Equal, Equal);
    test("-0.0", 5, 10, Nearest, Nearest, "0.0", "0.0", Equal, Equal);
    test("-0.0i", 5, 10, Nearest, Nearest, "0.0", "0.0", Equal, Equal);
    test(
        "-0.0-0.0i",
        5,
        10,
        Nearest,
        Nearest,
        "0.0",
        "0.0",
        Equal,
        Equal,
    );
    test(
        "1.5-0.0i", 5, 10, Nearest, Nearest, "1.5", "0.0", Equal, Equal,
    );
    test("1.5", 5, 10, Nearest, Nearest, "1.5", "0.0", Equal, Equal);
    test("-1.5", 5, 10, Nearest, Nearest, "1.5", "1.0", Equal, Equal);
    test(
        "-1.5-0.0i",
        5,
        10,
        Nearest,
        Nearest,
        "1.5",
        "1.0",
        Equal,
        Equal,
    );
    test(
        "-0.0+1.5i",
        5,
        10,
        Nearest,
        Nearest,
        "1.5",
        "0.50",
        Equal,
        Equal,
    );
    test(
        "-1.5i", 5, 10, Nearest, Nearest, "1.5", "-0.50", Equal, Equal,
    );
    test(
        "-Infinity",
        5,
        10,
        Nearest,
        Nearest,
        "Infinity",
        "1.0",
        Equal,
        Equal,
    );
    test(
        "1.0+1.0i", 5, 10, Nearest, Nearest, "1.44", "0.25", Greater, Equal,
    );
    test(
        "-1.0+1.0i",
        5,
        10,
        Nearest,
        Nearest,
        "1.44",
        "0.75",
        Greater,
        Equal,
    );
    test(
        "3.0+4.0i", 3, 10, Exact, Floor, "5.0", "0.2949", Equal, Less,
    );
    test(
        "3.0+4.0i", 2, 10, Floor, Up, "4.0", "0.29541", Less, Greater,
    );
    test("NaN", 2, 1, Exact, Exact, "NaN", "NaN", Equal, Equal);
    test("1.5", 2, 1, Exact, Exact, "1.5", "0.0", Equal, Equal);
    test("0.0", 2, 1, Exact, Exact, "0.0", "0.0", Equal, Equal);
    test(
        "Infinity", 2, 1, Exact, Exact, "Infinity", "0.0", Equal, Equal,
    );
    test(
        "-1.0+1.0i",
        10,
        2,
        Floor,
        Exact,
        "1.414",
        "0.75",
        Less,
        Equal,
    );
    test("-1.5", 2, 2, Exact, Exact, "1.5", "1.0", Equal, Equal);
}

#[test]
fn test_polar_form_pi_prec() {
    let test = |s,
                prec_abs: u64,
                prec_arg: u64,
                abs_out: &str,
                arg_out: &str,
                o_abs_out: Ordering,
                o_arg_out: Ordering| {
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        for (abs, arg, o_abs, o_arg) in [
            x.clone().polar_form_pi_prec(prec_abs, prec_arg),
            x.polar_form_pi_prec_ref(prec_abs, prec_arg),
        ] {
            assert!(abs.is_valid());
            assert!(arg.is_valid());
            assert_eq!(abs.to_string(), abs_out);
            assert_eq!(arg.to_string(), arg_out);
            assert_eq!(o_abs, o_abs_out);
            assert_eq!(o_arg, o_arg_out);
        }
    };
    test("0.33333333-2.7182818i", 1, 1, "2.0", "-0.50", Less, Less);
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        "2.0",
        "-0.4611606835583850018021989145932",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        "2.7386432922151806040898113840273",
        "-0.50",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        "2.7386436",
        "-0.46116068355838502",
        Greater,
        Less,
    );
    test("Infinity+NaN*i", 5, 10, "Infinity", "NaN", Equal, Equal);
    test("NaN-Infinity*i", 5, 10, "Infinity", "NaN", Equal, Equal);
    test("NaN", 5, 10, "NaN", "NaN", Equal, Equal);
    test("1.0+NaN*i", 5, 10, "NaN", "NaN", Equal, Equal);
    test("-Infinity+1.0i", 5, 10, "Infinity", "1.0", Equal, Equal);
    test("-Infinity-1.0i", 5, 10, "Infinity", "-1.0", Equal, Equal);
    test("Infinity-1.0i", 5, 10, "Infinity", "0.0", Equal, Equal);
    test(
        "Infinity+Infinity*i",
        5,
        10,
        "Infinity",
        "0.25",
        Equal,
        Equal,
    );
    test(
        "-Infinity-Infinity*i",
        5,
        10,
        "Infinity",
        "-0.75",
        Equal,
        Equal,
    );
    test(
        "-Infinity+Infinity*i",
        5,
        10,
        "Infinity",
        "0.75",
        Equal,
        Equal,
    );
    test("2.0-Infinity*i", 5, 10, "Infinity", "-0.50", Equal, Equal);
    test("0.0", 5, 10, "0.0", "0.0", Equal, Equal);
    test("-0.0", 5, 10, "0.0", "0.0", Equal, Equal);
    test("-0.0i", 5, 10, "0.0", "0.0", Equal, Equal);
    test("-0.0-0.0i", 5, 10, "0.0", "0.0", Equal, Equal);
    test("1.5-0.0i", 5, 10, "1.5", "0.0", Equal, Equal);
    test("1.5", 5, 10, "1.5", "0.0", Equal, Equal);
    test("-1.5", 5, 10, "1.5", "1.0", Equal, Equal);
    test("-1.5-0.0i", 5, 10, "1.5", "1.0", Equal, Equal);
    test("-0.0+1.5i", 5, 10, "1.5", "0.50", Equal, Equal);
    test("-1.5i", 5, 10, "1.5", "-0.50", Equal, Equal);
    test("-Infinity", 5, 10, "Infinity", "1.0", Equal, Equal);
    test("1.0+1.0i", 5, 10, "1.44", "0.25", Greater, Equal);
    test("-1.0+1.0i", 5, 10, "1.44", "0.75", Greater, Equal);
    test("-1.0+1.0i", 1, 2, "1.0", "0.75", Less, Equal);
}

#[test]
#[should_panic]
fn polar_form_pi_prec_round_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.polar_form_pi_prec_round(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn polar_form_pi_prec_round_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.polar_form_pi_prec_round_ref(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn polar_form_pi_prec_round_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.polar_form_pi_prec_round(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn polar_form_pi_prec_round_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.polar_form_pi_prec_round_ref(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn polar_form_pi_prec_round_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.polar_form_pi_prec_round(10, 10, Exact, Floor);
}

#[test]
#[should_panic]
fn polar_form_pi_prec_round_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.polar_form_pi_prec_round_ref(10, 10, Exact, Floor);
}

#[test]
#[should_panic]
fn polar_form_pi_prec_round_fail_4() {
    let x = ComplexBigExponentFloat::from_str("3.0+4.0i").unwrap();
    x.polar_form_pi_prec_round(10, 10, Exact, Exact);
}

#[test]
#[should_panic]
fn polar_form_pi_prec_round_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("3.0+4.0i").unwrap();
    x.polar_form_pi_prec_round_ref(10, 10, Exact, Exact);
}

#[test]
#[should_panic]
fn polar_form_pi_prec_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.polar_form_pi_prec(0, 10);
}

#[test]
#[should_panic]
fn polar_form_pi_prec_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.polar_form_pi_prec_ref(0, 10);
}

#[test]
#[should_panic]
fn polar_form_pi_prec_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.polar_form_pi_prec(10, 0);
}

#[test]
#[should_panic]
fn polar_form_pi_prec_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.polar_form_pi_prec_ref(10, 0);
}

fn polar_form_pi_prec_round_helper(
    (x, prec_abs, prec_arg, rm_abs, rm_arg): (
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (abs, arg, o_abs, o_arg) =
        x.polar_form_pi_prec_round_ref(prec_abs, prec_arg, rm_abs, rm_arg);
    assert!(abs.is_valid());
    assert!(arg.is_valid());
    let (abs_alt, arg_alt, o_abs_alt, o_arg_alt) = x
        .clone()
        .polar_form_pi_prec_round(prec_abs, prec_arg, rm_abs, rm_arg);
    assert_eq!(
        ComparableBigExponentFloatRef(&abs),
        ComparableBigExponentFloatRef(&abs_alt)
    );
    assert_eq!(
        ComparableBigExponentFloatRef(&arg),
        ComparableBigExponentFloatRef(&arg_alt)
    );
    assert_eq!(o_abs, o_abs_alt);
    assert_eq!(o_arg, o_arg_alt);
    // - the same as computing the absolute value and the argument separately
    let (abs_alt, o_abs_alt) = x.abs_prec_round_ref(prec_abs, rm_abs);
    let (arg_alt, o_arg_alt) = x.arg_pi_prec_round_ref(prec_arg, rm_arg);
    assert_eq!(
        ComparableBigExponentFloatRef(&abs),
        ComparableBigExponentFloatRef(&abs_alt)
    );
    assert_eq!(
        ComparableBigExponentFloatRef(&arg),
        ComparableBigExponentFloatRef(&arg_alt)
    );
    assert_eq!(o_abs, o_abs_alt);
    assert_eq!(o_arg, o_arg_alt);
    let (abs_alt, arg_alt, o_abs_alt, o_arg_alt) =
        x.polar_form_with_period_prec_round_ref(2, prec_abs, prec_arg, rm_abs, rm_arg);
    assert_eq!(
        ComparableBigExponentFloatRef(&abs),
        ComparableBigExponentFloatRef(&abs_alt)
    );
    assert_eq!(
        ComparableBigExponentFloatRef(&arg),
        ComparableBigExponentFloatRef(&arg_alt)
    );
    assert_eq!(o_abs, o_abs_alt);
    assert_eq!(o_arg, o_arg_alt);
    // - the conjugate has the same absolute value and the opposite argument, except on the real
    //   axis
    if !arg.is_nan() && x.imaginary != 0u32 {
        let (abs_alt, arg_alt, o_abs_alt, o_arg_alt) = (&x)
            .conjugate()
            .polar_form_pi_prec_round(prec_abs, prec_arg, rm_abs, -rm_arg);
        assert_eq!(
            ComparableBigExponentFloatRef(&abs_alt),
            ComparableBigExponentFloatRef(&abs)
        );
        assert_eq!(
            ComparableBigExponentFloatRef(&arg_alt),
            ComparableBigExponentFloatRef(&-arg)
        );
        assert_eq!(o_abs_alt, o_abs);
        assert_eq!(o_arg_alt, o_arg.reverse());
    }
}

#[test]
fn polar_form_pi_prec_round_properties() {
    complex_big_exponent_float_part_precs_and_rms_gen_var_4()
        .test_properties(polar_form_pi_prec_round_helper);
}

fn polar_form_pi_prec_helper((x, prec_abs, prec_arg): (ComplexBigExponentFloat, u64, u64)) {
    let (abs, arg, o_abs, o_arg) = x.polar_form_pi_prec_ref(prec_abs, prec_arg);
    assert!(abs.is_valid());
    assert!(arg.is_valid());
    let (abs_alt, arg_alt, o_abs_alt, o_arg_alt) = x.clone().polar_form_pi_prec(prec_abs, prec_arg);
    assert_eq!(
        ComparableBigExponentFloatRef(&abs),
        ComparableBigExponentFloatRef(&abs_alt)
    );
    assert_eq!(
        ComparableBigExponentFloatRef(&arg),
        ComparableBigExponentFloatRef(&arg_alt)
    );
    assert_eq!(o_abs, o_abs_alt);
    assert_eq!(o_arg, o_arg_alt);
    // - the same as computing the absolute value and the argument separately
    let (abs_alt, o_abs_alt) = x.abs_prec_ref(prec_abs);
    let (arg_alt, o_arg_alt) = x.arg_pi_prec_ref(prec_arg);
    assert_eq!(
        ComparableBigExponentFloatRef(&abs),
        ComparableBigExponentFloatRef(&abs_alt)
    );
    assert_eq!(
        ComparableBigExponentFloatRef(&arg),
        ComparableBigExponentFloatRef(&arg_alt)
    );
    assert_eq!(o_abs, o_abs_alt);
    assert_eq!(o_arg, o_arg_alt);
    let (abs_alt, arg_alt, o_abs_alt, o_arg_alt) =
        x.polar_form_pi_prec_round_ref(prec_abs, prec_arg, Nearest, Nearest);
    assert_eq!(
        ComparableBigExponentFloatRef(&abs),
        ComparableBigExponentFloatRef(&abs_alt)
    );
    assert_eq!(
        ComparableBigExponentFloatRef(&arg),
        ComparableBigExponentFloatRef(&arg_alt)
    );
    assert_eq!(o_abs, o_abs_alt);
    assert_eq!(o_arg, o_arg_alt);
    let (abs_alt, arg_alt, o_abs_alt, o_arg_alt) =
        x.polar_form_with_period_prec_ref(2, prec_abs, prec_arg);
    assert_eq!(
        ComparableBigExponentFloatRef(&abs),
        ComparableBigExponentFloatRef(&abs_alt)
    );
    assert_eq!(
        ComparableBigExponentFloatRef(&arg),
        ComparableBigExponentFloatRef(&arg_alt)
    );
    assert_eq!(o_abs, o_abs_alt);
    assert_eq!(o_arg, o_arg_alt);
    // - the conjugate has the same absolute value and the opposite argument, except on the real
    //   axis
    if !arg.is_nan() && x.imaginary != 0u32 {
        let (abs_alt, arg_alt, o_abs_alt, o_arg_alt) =
            (&x).conjugate().polar_form_pi_prec(prec_abs, prec_arg);
        assert_eq!(
            ComparableBigExponentFloatRef(&abs_alt),
            ComparableBigExponentFloatRef(&abs)
        );
        assert_eq!(
            ComparableBigExponentFloatRef(&arg_alt),
            ComparableBigExponentFloatRef(&-arg)
        );
        assert_eq!(o_abs_alt, o_abs);
        assert_eq!(o_arg_alt, o_arg.reverse());
    }
}

#[test]
fn polar_form_pi_prec_properties() {
    complex_big_exponent_float_part_precs_gen().test_properties(polar_form_pi_prec_helper);
}

#[test]
fn polar_form_extreme() {
    let test = |s,
                rm_abs,
                rm_arg,
                abs_out: &str,
                arg_out: &str,
                o_abs_out: Ordering,
                o_arg_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let (abs, arg, o_abs, o_arg) = x.polar_form_prec_round_ref(5, 10, rm_abs, rm_arg);
        oracle_row!(
            "azurite",
            "az_complex_big_exponent_float",
            "({:#x}).polar_form_prec_round_ref(5, 10, {rm_abs}, {rm_arg}) = \
             ({abs:#x}, {arg:#x}, {o_abs:?}, {o_arg:?})",
            ComplexBigExponentFloat::from_string_base(16, s).unwrap()
        );
        assert!(abs.is_valid());
        assert!(arg.is_valid());
        assert_eq!(abs.to_string_base(16), abs_out);
        assert_eq!(arg.to_string_base(16), arg_out);
        assert_eq!(o_abs, o_abs_out);
        assert_eq!(o_arg, o_arg_out);
    };
    test(
        "1.0E+10000000000000000000000-1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.0E+10000000000000000000000",
        "-f.fcE-20000000000000000000001",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000-1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.1E+10000000000000000000000",
        "-1.0E-20000000000000000000000",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000-1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.0E+10000000000000000000000",
        "-1.0E-20000000000000000000000",
        Less,
        Less,
    );
    test(
        "1.0E+10000000000000000000000-1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.1E+10000000000000000000000",
        "-f.fcE-20000000000000000000001",
        Greater,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000-1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E+10000000000000000000000",
        "-1.0E-20000000000000000000000",
        Less,
        Less,
    );
    test(
        "-1.0E+10000000000000000000000-1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.0E+10000000000000000000000",
        "-3.24",
        Less,
        Greater,
    );
    test(
        "-1.0E+10000000000000000000000-1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.1E+10000000000000000000000",
        "-3.25",
        Greater,
        Less,
    );
    test(
        "-1.0E+10000000000000000000000-1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.0E+10000000000000000000000",
        "-3.25",
        Less,
        Less,
    );
    test(
        "-1.0E+10000000000000000000000-1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.1E+10000000000000000000000",
        "-3.24",
        Greater,
        Greater,
    );
    test(
        "-1.0E+10000000000000000000000-1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E+10000000000000000000000",
        "-3.24",
        Less,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000+4.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "5.0E-10000000000000000000000",
        "0.ed8",
        Equal,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000+4.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "5.0E-10000000000000000000000",
        "0.ed4",
        Equal,
        Less,
    );
    test(
        "3.0E-10000000000000000000000+4.0E-10000000000000000000000i",
        Down,
        Up,
        "5.0E-10000000000000000000000",
        "0.ed8",
        Equal,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000+4.0E-10000000000000000000000i",
        Up,
        Down,
        "5.0E-10000000000000000000000",
        "0.ed4",
        Equal,
        Less,
    );
    test(
        "3.0E-10000000000000000000000+4.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "5.0E-10000000000000000000000",
        "0.ed8",
        Equal,
        Greater,
    );
}
