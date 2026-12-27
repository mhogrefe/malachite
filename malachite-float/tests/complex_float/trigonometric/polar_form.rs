// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::{Abs, Conjugate};
use malachite_base::num::conversion::traits::{FromStringBase, ToStringBase};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::num::trigonometric::traits::{Arg, PolarForm};
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::test_util::generators::{
    complex_float_gen, complex_float_part_precs_and_rms_gen_var_3,
    complex_float_part_precs_and_rms_gen_var_4, complex_float_part_precs_gen,
    complex_float_period_part_precs_and_rms_gen, complex_float_period_part_precs_gen,
    complex_float_period_rms_gen, complex_float_rms_gen_var_3, complex_float_rms_gen_var_4,
};
use malachite_float::{ComparableFloatRef, ComplexFloat};
use std::cmp::Ordering::{self, *};
use std::cmp::max;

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
        let x = ComplexFloat::from_str(s).unwrap();
        for (abs, arg, o_abs, o_arg) in [
            x.clone()
                .polar_form_prec_round(prec_abs, prec_arg, rm_abs, rm_arg),
            x.polar_form_prec_round_ref(prec_abs, prec_arg, rm_abs, rm_arg),
        ] {
            assert!(abs.is_valid());
            assert!(arg.is_valid());
            assert_eq!(ComparableFloatRef(&abs).to_string(), abs_out);
            assert_eq!(ComparableFloatRef(&arg).to_string(), arg_out);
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
        "2.0#1",
        "-1.0#1",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Ceiling,
        Floor,
        "4.0#1",
        "-2.0#1",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Down,
        Up,
        "2.0#1",
        "-2.0#1",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Up,
        Down,
        "4.0#1",
        "-1.0#1",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Nearest,
        Nearest,
        "2.0#1",
        "-1.0#1",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Floor,
        Ceiling,
        "2.0#1",
        "-1.4487790155914696712147260604706#100",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Ceiling,
        Floor,
        "4.0#1",
        "-1.4487790155914696712147260604722#100",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Down,
        Up,
        "2.0#1",
        "-1.4487790155914696712147260604722#100",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Up,
        Down,
        "4.0#1",
        "-1.4487790155914696712147260604706#100",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Nearest,
        Nearest,
        "2.0#1",
        "-1.4487790155914696712147260604722#100",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Floor,
        Ceiling,
        "2.7386432922151806040898113840241#100",
        "-1.0#1",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Ceiling,
        Floor,
        "2.7386432922151806040898113840273#100",
        "-2.0#1",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Down,
        Up,
        "2.7386432922151806040898113840241#100",
        "-2.0#1",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Up,
        Down,
        "2.7386432922151806040898113840273#100",
        "-1.0#1",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Nearest,
        Nearest,
        "2.7386432922151806040898113840273#100",
        "-1.0#1",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Floor,
        Ceiling,
        "2.7386398#20",
        "-1.4487790155914695#53",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Ceiling,
        Floor,
        "2.7386436#20",
        "-1.4487790155914697#53",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Down,
        Up,
        "2.7386398#20",
        "-1.4487790155914697#53",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Up,
        Down,
        "2.7386436#20",
        "-1.4487790155914695#53",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Nearest,
        Nearest,
        "2.7386436#20",
        "-1.4487790155914697#53",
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
        "3.1406#10",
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
        "-3.1406#10",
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
        "-0.0",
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
        "0.78516#10",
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
        "-2.3555#10",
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
        "2.3555#10",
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
        "-1.5703#10",
        Equal,
        Greater,
    );
    test("0.0", 5, 10, Nearest, Nearest, "0.0", "0.0", Equal, Equal);
    test(
        "-0.0",
        5,
        10,
        Nearest,
        Nearest,
        "0.0",
        "3.1406#10",
        Equal,
        Less,
    );
    test(
        "-0.0i", 5, 10, Nearest, Nearest, "0.0", "-0.0", Equal, Equal,
    );
    test(
        "-0.0-0.0i",
        5,
        10,
        Nearest,
        Nearest,
        "0.0",
        "-3.1406#10",
        Equal,
        Greater,
    );
    test(
        "1.5-0.0i", 5, 10, Nearest, Nearest, "1.50#5", "-0.0", Equal, Equal,
    );
    test(
        "1.5", 5, 10, Nearest, Nearest, "1.50#5", "0.0", Equal, Equal,
    );
    test(
        "-1.5",
        5,
        10,
        Nearest,
        Nearest,
        "1.50#5",
        "3.1406#10",
        Equal,
        Less,
    );
    test(
        "-1.5-0.0i",
        5,
        10,
        Nearest,
        Nearest,
        "1.50#5",
        "-3.1406#10",
        Equal,
        Greater,
    );
    test(
        "-0.0+1.5i",
        5,
        10,
        Nearest,
        Nearest,
        "1.50#5",
        "1.5703#10",
        Equal,
        Less,
    );
    test(
        "-1.5i",
        5,
        10,
        Nearest,
        Nearest,
        "1.50#5",
        "-1.5703#10",
        Equal,
        Greater,
    );
    test(
        "-Infinity",
        5,
        10,
        Nearest,
        Nearest,
        "Infinity",
        "3.1406#10",
        Equal,
        Less,
    );
    test(
        "1.0+1.0i",
        5,
        10,
        Nearest,
        Nearest,
        "1.44#5",
        "0.78516#10",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0i",
        5,
        10,
        Nearest,
        Nearest,
        "1.44#5",
        "2.3555#10",
        Greater,
        Less,
    );
    test(
        "3.0+4.0i",
        3,
        10,
        Exact,
        Floor,
        "5.0#3",
        "0.92676#10",
        Equal,
        Less,
    );
    test(
        "3.0+4.0i",
        2,
        10,
        Floor,
        Up,
        "4.0#2",
        "0.92773#10",
        Less,
        Greater,
    );
    test("NaN", 2, 1, Exact, Exact, "NaN", "NaN", Equal, Equal);
    test("1.5", 2, 1, Exact, Exact, "1.5#2", "0.0", Equal, Equal);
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
        let x = ComplexFloat::from_str(s).unwrap();
        for (abs, arg, o_abs, o_arg) in [
            x.clone().polar_form_prec(prec_abs, prec_arg),
            x.polar_form_prec_ref(prec_abs, prec_arg),
        ] {
            assert!(abs.is_valid());
            assert!(arg.is_valid());
            assert_eq!(ComparableFloatRef(&abs).to_string(), abs_out);
            assert_eq!(ComparableFloatRef(&arg).to_string(), arg_out);
            assert_eq!(o_abs, o_abs_out);
            assert_eq!(o_arg, o_arg_out);
        }
    };
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        "2.0#1",
        "-1.0#1",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        "2.0#1",
        "-1.4487790155914696712147260604722#100",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        "2.7386432922151806040898113840273#100",
        "-1.0#1",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        "2.7386436#20",
        "-1.4487790155914697#53",
        Greater,
        Less,
    );
    test("Infinity+NaN*i", 5, 10, "Infinity", "NaN", Equal, Equal);
    test("NaN-Infinity*i", 5, 10, "Infinity", "NaN", Equal, Equal);
    test("NaN", 5, 10, "NaN", "NaN", Equal, Equal);
    test("1.0+NaN*i", 5, 10, "NaN", "NaN", Equal, Equal);
    test(
        "-Infinity+1.0i",
        5,
        10,
        "Infinity",
        "3.1406#10",
        Equal,
        Less,
    );
    test(
        "-Infinity-1.0i",
        5,
        10,
        "Infinity",
        "-3.1406#10",
        Equal,
        Greater,
    );
    test("Infinity-1.0i", 5, 10, "Infinity", "-0.0", Equal, Equal);
    test(
        "Infinity+Infinity*i",
        5,
        10,
        "Infinity",
        "0.78516#10",
        Equal,
        Less,
    );
    test(
        "-Infinity-Infinity*i",
        5,
        10,
        "Infinity",
        "-2.3555#10",
        Equal,
        Greater,
    );
    test(
        "-Infinity+Infinity*i",
        5,
        10,
        "Infinity",
        "2.3555#10",
        Equal,
        Less,
    );
    test(
        "2.0-Infinity*i",
        5,
        10,
        "Infinity",
        "-1.5703#10",
        Equal,
        Greater,
    );
    test("0.0", 5, 10, "0.0", "0.0", Equal, Equal);
    test("-0.0", 5, 10, "0.0", "3.1406#10", Equal, Less);
    test("-0.0i", 5, 10, "0.0", "-0.0", Equal, Equal);
    test("-0.0-0.0i", 5, 10, "0.0", "-3.1406#10", Equal, Greater);
    test("1.5-0.0i", 5, 10, "1.50#5", "-0.0", Equal, Equal);
    test("1.5", 5, 10, "1.50#5", "0.0", Equal, Equal);
    test("-1.5", 5, 10, "1.50#5", "3.1406#10", Equal, Less);
    test("-1.5-0.0i", 5, 10, "1.50#5", "-3.1406#10", Equal, Greater);
    test("-0.0+1.5i", 5, 10, "1.50#5", "1.5703#10", Equal, Less);
    test("-1.5i", 5, 10, "1.50#5", "-1.5703#10", Equal, Greater);
    test("-Infinity", 5, 10, "Infinity", "3.1406#10", Equal, Less);
    test("1.0+1.0i", 5, 10, "1.44#5", "0.78516#10", Greater, Less);
    test("-1.0+1.0i", 5, 10, "1.44#5", "2.3555#10", Greater, Less);
}

#[test]
fn test_polar_form_round() {
    let test = |s,
                rm_abs,
                rm_arg,
                abs_out: &str,
                arg_out: &str,
                o_abs_out: Ordering,
                o_arg_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        for (abs, arg, o_abs, o_arg) in
            [x.clone().polar_form_round(rm_abs, rm_arg), x.polar_form_round_ref(rm_abs, rm_arg)]
        {
            assert!(abs.is_valid());
            assert!(arg.is_valid());
            assert_eq!(ComparableFloatRef(&abs).to_string(), abs_out);
            assert_eq!(ComparableFloatRef(&arg).to_string(), arg_out);
            assert_eq!(o_abs, o_abs_out);
            assert_eq!(o_arg, o_arg_out);
        }
    };
    test(
        "0.33333333-2.7182818i",
        Floor,
        Ceiling,
        "2.738643289#27",
        "-1.448779002#27",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        Ceiling,
        Floor,
        "2.738643318#27",
        "-1.448779017#27",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        Down,
        Up,
        "2.738643289#27",
        "-1.448779017#27",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        Up,
        Down,
        "2.738643318#27",
        "-1.448779002#27",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        Nearest,
        Nearest,
        "2.738643289#27",
        "-1.448779017#27",
        Less,
        Less,
    );
    test("Infinity+NaN*i", Down, Up, "Infinity", "NaN", Equal, Equal);
    test("NaN-Infinity*i", Down, Up, "Infinity", "NaN", Equal, Equal);
    test("NaN", Down, Up, "NaN", "NaN", Equal, Equal);
    test("1.0+NaN*i", Down, Up, "NaN", "NaN", Equal, Equal);
    test(
        "-Infinity+1.0i",
        Down,
        Up,
        "Infinity",
        "4.0#1",
        Equal,
        Greater,
    );
    test(
        "-Infinity-1.0i",
        Down,
        Up,
        "Infinity",
        "-4.0#1",
        Equal,
        Less,
    );
    test("Infinity-1.0i", Down, Up, "Infinity", "-0.0", Equal, Equal);
    test(
        "Infinity+Infinity*i",
        Down,
        Up,
        "Infinity",
        "1.0#1",
        Equal,
        Greater,
    );
    test(
        "-Infinity-Infinity*i",
        Down,
        Up,
        "Infinity",
        "-4.0#1",
        Equal,
        Less,
    );
    test(
        "-Infinity+Infinity*i",
        Down,
        Up,
        "Infinity",
        "4.0#1",
        Equal,
        Greater,
    );
    test(
        "2.0-Infinity*i",
        Down,
        Up,
        "Infinity",
        "-2.0#1",
        Equal,
        Less,
    );
    test("0.0", Down, Up, "0.0", "0.0", Equal, Equal);
    test("-0.0", Down, Up, "0.0", "4.0#1", Equal, Greater);
    test("-0.0i", Down, Up, "0.0", "-0.0", Equal, Equal);
    test("-0.0-0.0i", Down, Up, "0.0", "-4.0#1", Equal, Less);
    test("1.5-0.0i", Down, Up, "1.5#2", "-0.0", Equal, Equal);
    test("1.5", Down, Up, "1.5#2", "0.0", Equal, Equal);
    test("-1.5", Down, Up, "1.5#2", "4.0#2", Equal, Greater);
    test("-1.5-0.0i", Down, Up, "1.5#2", "-4.0#2", Equal, Less);
    test("-0.0+1.5i", Down, Up, "1.5#2", "2.0#2", Equal, Greater);
    test("-1.5i", Down, Up, "1.5#2", "-2.0#2", Equal, Less);
    test("-Infinity", Down, Up, "Infinity", "4.0#1", Equal, Greater);
    test("1.0+1.0i", Down, Up, "1.0#1", "1.0#1", Less, Greater);
    test("-1.0+1.0i", Down, Up, "1.0#1", "4.0#1", Less, Greater);
    test("20.0+21.0i", Exact, Down, "29.0#5", "0.781#5", Equal, Less);
}

#[test]
#[should_panic]
fn polar_form_prec_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.polar_form_prec_round(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn polar_form_prec_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.polar_form_prec_round_ref(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn polar_form_prec_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.polar_form_prec_round(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn polar_form_prec_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.polar_form_prec_round_ref(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn polar_form_prec_round_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.polar_form_prec_round(10, 10, Exact, Floor);
}

#[test]
#[should_panic]
fn polar_form_prec_round_ref_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.polar_form_prec_round_ref(10, 10, Exact, Floor);
}

#[test]
#[should_panic]
fn polar_form_prec_round_fail_4() {
    let x = ComplexFloat::from_str("3.0+4.0i").unwrap();
    x.polar_form_prec_round(10, 10, Exact, Exact);
}

#[test]
#[should_panic]
fn polar_form_prec_round_ref_fail_4() {
    let x = ComplexFloat::from_str("3.0+4.0i").unwrap();
    x.polar_form_prec_round_ref(10, 10, Exact, Exact);
}

#[test]
#[should_panic]
fn polar_form_prec_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.polar_form_prec(0, 10);
}

#[test]
#[should_panic]
fn polar_form_prec_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.polar_form_prec_ref(0, 10);
}

#[test]
#[should_panic]
fn polar_form_prec_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.polar_form_prec(10, 0);
}

#[test]
#[should_panic]
fn polar_form_prec_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.polar_form_prec_ref(10, 0);
}

#[test]
#[should_panic]
fn polar_form_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.polar_form_round(Exact, Floor);
}

#[test]
#[should_panic]
fn polar_form_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.polar_form_round_ref(Exact, Floor);
}

#[test]
#[should_panic]
fn polar_form_round_fail_2() {
    let x = ComplexFloat::from_str("20.0+21.0i").unwrap();
    x.polar_form_round(Exact, Exact);
}

#[test]
#[should_panic]
fn polar_form_round_ref_fail_2() {
    let x = ComplexFloat::from_str("20.0+21.0i").unwrap();
    x.polar_form_round_ref(Exact, Exact);
}

fn polar_form_prec_round_helper(
    (x, prec_abs, prec_arg, rm_abs, rm_arg): (ComplexFloat, u64, u64, RoundingMode, RoundingMode),
) {
    let (abs, arg, o_abs, o_arg) = x.polar_form_prec_round_ref(prec_abs, prec_arg, rm_abs, rm_arg);
    assert!(abs.is_valid());
    assert!(arg.is_valid());
    let (abs_alt, arg_alt, o_abs_alt, o_arg_alt) = x
        .clone()
        .polar_form_prec_round(prec_abs, prec_arg, rm_abs, rm_arg);
    assert_eq!(ComparableFloatRef(&abs), ComparableFloatRef(&abs_alt));
    assert_eq!(ComparableFloatRef(&arg), ComparableFloatRef(&arg_alt));
    assert_eq!(o_abs, o_abs_alt);
    assert_eq!(o_arg, o_arg_alt);
    // - the same as computing the absolute value and the argument separately
    let (abs_alt, o_abs_alt) = x.abs_prec_round_ref(prec_abs, rm_abs);
    let (arg_alt, o_arg_alt) = x.arg_prec_round_ref(prec_arg, rm_arg);
    assert_eq!(ComparableFloatRef(&abs), ComparableFloatRef(&abs_alt));
    assert_eq!(ComparableFloatRef(&arg), ComparableFloatRef(&arg_alt));
    assert_eq!(o_abs, o_abs_alt);
    assert_eq!(o_arg, o_arg_alt);
    // - the conjugate has the same absolute value and the opposite argument
    if !arg.is_nan() {
        let (abs_alt, arg_alt, o_abs_alt, o_arg_alt) = (&x)
            .conjugate()
            .polar_form_prec_round(prec_abs, prec_arg, rm_abs, -rm_arg);
        assert_eq!(ComparableFloatRef(&abs_alt), ComparableFloatRef(&abs));
        assert_eq!(ComparableFloatRef(&arg_alt), ComparableFloatRef(&-arg));
        assert_eq!(o_abs_alt, o_abs);
        assert_eq!(o_arg_alt, o_arg.reverse());
    }
}

#[test]
fn polar_form_prec_round_properties() {
    complex_float_part_precs_and_rms_gen_var_3().test_properties(polar_form_prec_round_helper);
}

fn polar_form_prec_helper((x, prec_abs, prec_arg): (ComplexFloat, u64, u64)) {
    let (abs, arg, o_abs, o_arg) = x.polar_form_prec_ref(prec_abs, prec_arg);
    assert!(abs.is_valid());
    assert!(arg.is_valid());
    let (abs_alt, arg_alt, o_abs_alt, o_arg_alt) = x.clone().polar_form_prec(prec_abs, prec_arg);
    assert_eq!(ComparableFloatRef(&abs), ComparableFloatRef(&abs_alt));
    assert_eq!(ComparableFloatRef(&arg), ComparableFloatRef(&arg_alt));
    assert_eq!(o_abs, o_abs_alt);
    assert_eq!(o_arg, o_arg_alt);
    // - the same as computing the absolute value and the argument separately
    let (abs_alt, o_abs_alt) = x.abs_prec_ref(prec_abs);
    let (arg_alt, o_arg_alt) = x.arg_prec_ref(prec_arg);
    assert_eq!(ComparableFloatRef(&abs), ComparableFloatRef(&abs_alt));
    assert_eq!(ComparableFloatRef(&arg), ComparableFloatRef(&arg_alt));
    assert_eq!(o_abs, o_abs_alt);
    assert_eq!(o_arg, o_arg_alt);
    let (abs_alt, arg_alt, o_abs_alt, o_arg_alt) =
        x.polar_form_prec_round_ref(prec_abs, prec_arg, Nearest, Nearest);
    assert_eq!(ComparableFloatRef(&abs), ComparableFloatRef(&abs_alt));
    assert_eq!(ComparableFloatRef(&arg), ComparableFloatRef(&arg_alt));
    assert_eq!(o_abs, o_abs_alt);
    assert_eq!(o_arg, o_arg_alt);
    // - the conjugate has the same absolute value and the opposite argument
    if !arg.is_nan() {
        let (abs_alt, arg_alt, o_abs_alt, o_arg_alt) =
            (&x).conjugate().polar_form_prec(prec_abs, prec_arg);
        assert_eq!(ComparableFloatRef(&abs_alt), ComparableFloatRef(&abs));
        assert_eq!(ComparableFloatRef(&arg_alt), ComparableFloatRef(&-arg));
        assert_eq!(o_abs_alt, o_abs);
        assert_eq!(o_arg_alt, o_arg.reverse());
    }
}

#[test]
fn polar_form_prec_properties() {
    complex_float_part_precs_gen().test_properties(polar_form_prec_helper);
}

fn polar_form_round_helper((x, rm_abs, rm_arg): (ComplexFloat, RoundingMode, RoundingMode)) {
    let (abs, arg, o_abs, o_arg) = x.polar_form_round_ref(rm_abs, rm_arg);
    assert!(abs.is_valid());
    assert!(arg.is_valid());
    let (abs_alt, arg_alt, o_abs_alt, o_arg_alt) = x.clone().polar_form_round(rm_abs, rm_arg);
    assert_eq!(ComparableFloatRef(&abs), ComparableFloatRef(&abs_alt));
    assert_eq!(ComparableFloatRef(&arg), ComparableFloatRef(&arg_alt));
    assert_eq!(o_abs, o_abs_alt);
    assert_eq!(o_arg, o_arg_alt);
    // - the same as computing the absolute value and the argument separately
    let (abs_alt, o_abs_alt) = x.abs_round_ref(rm_abs);
    let (arg_alt, o_arg_alt) = x.arg_round_ref(rm_arg);
    assert_eq!(ComparableFloatRef(&abs), ComparableFloatRef(&abs_alt));
    assert_eq!(ComparableFloatRef(&arg), ComparableFloatRef(&arg_alt));
    assert_eq!(o_abs, o_abs_alt);
    assert_eq!(o_arg, o_arg_alt);
    let prec = max(x.real.significant_bits(), x.imaginary.significant_bits());
    let (abs_alt, arg_alt, o_abs_alt, o_arg_alt) =
        x.polar_form_prec_round_ref(prec, prec, rm_abs, rm_arg);
    assert_eq!(ComparableFloatRef(&abs), ComparableFloatRef(&abs_alt));
    assert_eq!(ComparableFloatRef(&arg), ComparableFloatRef(&arg_alt));
    assert_eq!(o_abs, o_abs_alt);
    assert_eq!(o_arg, o_arg_alt);
    // - the conjugate has the same absolute value and the opposite argument
    if !arg.is_nan() {
        let (abs_alt, arg_alt, o_abs_alt, o_arg_alt) =
            (&x).conjugate().polar_form_round(rm_abs, -rm_arg);
        assert_eq!(ComparableFloatRef(&abs_alt), ComparableFloatRef(&abs));
        assert_eq!(ComparableFloatRef(&arg_alt), ComparableFloatRef(&-arg));
        assert_eq!(o_abs_alt, o_abs);
        assert_eq!(o_arg_alt, o_arg.reverse());
    }
}

#[test]
fn polar_form_round_properties() {
    complex_float_rms_gen_var_3().test_properties(polar_form_round_helper);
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
        let x = ComplexFloat::from_str(s).unwrap();
        for (abs, arg, o_abs, o_arg) in [
            x.clone()
                .polar_form_with_period_prec_round(u, prec_abs, prec_arg, rm_abs, rm_arg),
            x.polar_form_with_period_prec_round_ref(u, prec_abs, prec_arg, rm_abs, rm_arg),
        ] {
            assert!(abs.is_valid());
            assert!(arg.is_valid());
            assert_eq!(ComparableFloatRef(&abs).to_string(), abs_out);
            assert_eq!(ComparableFloatRef(&arg).to_string(), arg_out);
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
        "2.0#1",
        "-64.0#1",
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
        "4.0#1",
        "-1.3e2#1",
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
        "2.0#1",
        "-1.3e2#1",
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
        "4.0#1",
        "-64.0#1",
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
        "2.0#1",
        "-64.0#1",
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
        "2.0#1",
        "-83.008923040509300324395804626792#100",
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
        "4.0#1",
        "-83.008923040509300324395804626893#100",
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
        "2.0#1",
        "-83.008923040509300324395804626893#100",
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
        "4.0#1",
        "-83.008923040509300324395804626792#100",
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
        "2.0#1",
        "-83.008923040509300324395804626792#100",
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
        "2.7386432922151806040898113840241#100",
        "-64.0#1",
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
        "2.7386432922151806040898113840273#100",
        "-1.3e2#1",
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
        "2.7386432922151806040898113840241#100",
        "-1.3e2#1",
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
        "2.7386432922151806040898113840273#100",
        "-64.0#1",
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
        "2.7386432922151806040898113840273#100",
        "-64.0#1",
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
        "2.7386398#20",
        "-83.008923040509288#53",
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
        "2.7386436#20",
        "-83.008923040509302#53",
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
        "2.7386398#20",
        "-83.008923040509302#53",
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
        "2.7386436#20",
        "-83.008923040509288#53",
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
        "2.7386436#20",
        "-83.008923040509302#53",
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
        "180.00#10",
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
        "-180.00#10",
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
        "-0.0",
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
        "45.000#10",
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
        "-135.00#10",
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
        "135.00#10",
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
        "-90.000#10",
        Equal,
        Equal,
    );
    test(
        "0.0", 360, 5, 10, Nearest, Nearest, "0.0", "0.0", Equal, Equal,
    );
    test(
        "-0.0",
        360,
        5,
        10,
        Nearest,
        Nearest,
        "0.0",
        "180.00#10",
        Equal,
        Equal,
    );
    test(
        "-0.0i", 360, 5, 10, Nearest, Nearest, "0.0", "-0.0", Equal, Equal,
    );
    test(
        "-0.0-0.0i",
        360,
        5,
        10,
        Nearest,
        Nearest,
        "0.0",
        "-180.00#10",
        Equal,
        Equal,
    );
    test(
        "1.5-0.0i", 360, 5, 10, Nearest, Nearest, "1.50#5", "-0.0", Equal, Equal,
    );
    test(
        "1.5", 360, 5, 10, Nearest, Nearest, "1.50#5", "0.0", Equal, Equal,
    );
    test(
        "-1.5",
        360,
        5,
        10,
        Nearest,
        Nearest,
        "1.50#5",
        "180.00#10",
        Equal,
        Equal,
    );
    test(
        "-1.5-0.0i",
        360,
        5,
        10,
        Nearest,
        Nearest,
        "1.50#5",
        "-180.00#10",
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
        "1.50#5",
        "90.000#10",
        Equal,
        Equal,
    );
    test(
        "-1.5i",
        360,
        5,
        10,
        Nearest,
        Nearest,
        "1.50#5",
        "-90.000#10",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        360,
        5,
        10,
        Nearest,
        Nearest,
        "Infinity",
        "180.00#10",
        Equal,
        Equal,
    );
    test(
        "1.0+1.0i",
        360,
        5,
        10,
        Nearest,
        Nearest,
        "1.44#5",
        "45.000#10",
        Greater,
        Equal,
    );
    test(
        "-1.0+1.0i",
        360,
        5,
        10,
        Nearest,
        Nearest,
        "1.44#5",
        "135.00#10",
        Greater,
        Equal,
    );
    test(
        "3.0+4.0i",
        360,
        3,
        10,
        Exact,
        Floor,
        "5.0#3",
        "53.125#10",
        Equal,
        Less,
    );
    test(
        "3.0+4.0i",
        360,
        2,
        10,
        Floor,
        Up,
        "4.0#2",
        "53.188#10",
        Less,
        Greater,
    );
    test("NaN", 360, 2, 1, Exact, Exact, "NaN", "NaN", Equal, Equal);
    test("1.5", 360, 2, 1, Exact, Exact, "1.5#2", "0.0", Equal, Equal);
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
        "2.0#1",
        "-1.0#1",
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
        "4.0#1",
        "-2.0#1",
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
        "2.0#1",
        "-2.0#1",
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
        "4.0#1",
        "-1.0#1",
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
        "2.0#1",
        "-2.0#1",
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
        "2.0#1",
        "-1.6140623924543475063076962010751#100",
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
        "4.0#1",
        "-1.6140623924543475063076962010767#100",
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
        "2.0#1",
        "-1.6140623924543475063076962010767#100",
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
        "4.0#1",
        "-1.6140623924543475063076962010751#100",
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
        "2.0#1",
        "-1.6140623924543475063076962010767#100",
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
        "2.7386432922151806040898113840241#100",
        "-1.0#1",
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
        "2.7386432922151806040898113840273#100",
        "-2.0#1",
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
        "2.7386432922151806040898113840241#100",
        "-2.0#1",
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
        "2.7386432922151806040898113840273#100",
        "-1.0#1",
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
        "2.7386432922151806040898113840273#100",
        "-2.0#1",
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
        "2.7386398#20",
        "-1.6140623924543473#53",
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
        "2.7386436#20",
        "-1.6140623924543476#53",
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
        "2.7386398#20",
        "-1.6140623924543476#53",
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
        "2.7386436#20",
        "-1.6140623924543473#53",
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
        "2.7386436#20",
        "-1.6140623924543476#53",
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
        "3.5000#10",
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
        "-3.5000#10",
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
        "-0.0",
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
        "0.87500#10",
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
        "-2.6250#10",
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
        "2.6250#10",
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
        "-1.7500#10",
        Equal,
        Equal,
    );
    test(
        "0.0", 7, 5, 10, Nearest, Nearest, "0.0", "0.0", Equal, Equal,
    );
    test(
        "-0.0",
        7,
        5,
        10,
        Nearest,
        Nearest,
        "0.0",
        "3.5000#10",
        Equal,
        Equal,
    );
    test(
        "-0.0i", 7, 5, 10, Nearest, Nearest, "0.0", "-0.0", Equal, Equal,
    );
    test(
        "-0.0-0.0i",
        7,
        5,
        10,
        Nearest,
        Nearest,
        "0.0",
        "-3.5000#10",
        Equal,
        Equal,
    );
    test(
        "1.5-0.0i", 7, 5, 10, Nearest, Nearest, "1.50#5", "-0.0", Equal, Equal,
    );
    test(
        "1.5", 7, 5, 10, Nearest, Nearest, "1.50#5", "0.0", Equal, Equal,
    );
    test(
        "-1.5",
        7,
        5,
        10,
        Nearest,
        Nearest,
        "1.50#5",
        "3.5000#10",
        Equal,
        Equal,
    );
    test(
        "-1.5-0.0i",
        7,
        5,
        10,
        Nearest,
        Nearest,
        "1.50#5",
        "-3.5000#10",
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
        "1.50#5",
        "1.7500#10",
        Equal,
        Equal,
    );
    test(
        "-1.5i",
        7,
        5,
        10,
        Nearest,
        Nearest,
        "1.50#5",
        "-1.7500#10",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        7,
        5,
        10,
        Nearest,
        Nearest,
        "Infinity",
        "3.5000#10",
        Equal,
        Equal,
    );
    test(
        "1.0+1.0i",
        7,
        5,
        10,
        Nearest,
        Nearest,
        "1.44#5",
        "0.87500#10",
        Greater,
        Equal,
    );
    test(
        "-1.0+1.0i",
        7,
        5,
        10,
        Nearest,
        Nearest,
        "1.44#5",
        "2.6250#10",
        Greater,
        Equal,
    );
    test(
        "3.0+4.0i",
        7,
        3,
        10,
        Exact,
        Floor,
        "5.0#3",
        "1.0312#10",
        Equal,
        Less,
    );
    test(
        "3.0+4.0i",
        7,
        2,
        10,
        Floor,
        Up,
        "4.0#2",
        "1.0332#10",
        Less,
        Greater,
    );
    test("NaN", 7, 2, 1, Exact, Exact, "NaN", "NaN", Equal, Equal);
    test("1.5", 7, 2, 1, Exact, Exact, "1.5#2", "0.0", Equal, Equal);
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
        "1.4141#10",
        "135.0#8",
        Less,
        Equal,
    );
    test(
        "-1.5", 360, 2, 8, Exact, Exact, "1.5#2", "180.0#8", Equal, Equal,
    );
    test(
        "0.33333333-2.7182818i",
        0,
        10,
        1,
        Nearest,
        Exact,
        "2.7383#10",
        "-0.0",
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
        let x = ComplexFloat::from_str(s).unwrap();
        for (abs, arg, o_abs, o_arg) in [
            x.clone().polar_form_with_period_prec(u, prec_abs, prec_arg),
            x.polar_form_with_period_prec_ref(u, prec_abs, prec_arg),
        ] {
            assert!(abs.is_valid());
            assert!(arg.is_valid());
            assert_eq!(ComparableFloatRef(&abs).to_string(), abs_out);
            assert_eq!(ComparableFloatRef(&arg).to_string(), arg_out);
            assert_eq!(o_abs, o_abs_out);
            assert_eq!(o_arg, o_arg_out);
        }
    };
    test(
        "0.33333333-2.7182818i",
        360,
        1,
        1,
        "2.0#1",
        "-64.0#1",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        360,
        1,
        100,
        "2.0#1",
        "-83.008923040509300324395804626792#100",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        360,
        100,
        1,
        "2.7386432922151806040898113840273#100",
        "-64.0#1",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        360,
        20,
        53,
        "2.7386436#20",
        "-83.008923040509302#53",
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
        "180.00#10",
        Equal,
        Equal,
    );
    test(
        "-Infinity-1.0i",
        360,
        5,
        10,
        "Infinity",
        "-180.00#10",
        Equal,
        Equal,
    );
    test(
        "Infinity-1.0i",
        360,
        5,
        10,
        "Infinity",
        "-0.0",
        Equal,
        Equal,
    );
    test(
        "Infinity+Infinity*i",
        360,
        5,
        10,
        "Infinity",
        "45.000#10",
        Equal,
        Equal,
    );
    test(
        "-Infinity-Infinity*i",
        360,
        5,
        10,
        "Infinity",
        "-135.00#10",
        Equal,
        Equal,
    );
    test(
        "-Infinity+Infinity*i",
        360,
        5,
        10,
        "Infinity",
        "135.00#10",
        Equal,
        Equal,
    );
    test(
        "2.0-Infinity*i",
        360,
        5,
        10,
        "Infinity",
        "-90.000#10",
        Equal,
        Equal,
    );
    test("0.0", 360, 5, 10, "0.0", "0.0", Equal, Equal);
    test("-0.0", 360, 5, 10, "0.0", "180.00#10", Equal, Equal);
    test("-0.0i", 360, 5, 10, "0.0", "-0.0", Equal, Equal);
    test("-0.0-0.0i", 360, 5, 10, "0.0", "-180.00#10", Equal, Equal);
    test("1.5-0.0i", 360, 5, 10, "1.50#5", "-0.0", Equal, Equal);
    test("1.5", 360, 5, 10, "1.50#5", "0.0", Equal, Equal);
    test("-1.5", 360, 5, 10, "1.50#5", "180.00#10", Equal, Equal);
    test(
        "-1.5-0.0i",
        360,
        5,
        10,
        "1.50#5",
        "-180.00#10",
        Equal,
        Equal,
    );
    test("-0.0+1.5i", 360, 5, 10, "1.50#5", "90.000#10", Equal, Equal);
    test("-1.5i", 360, 5, 10, "1.50#5", "-90.000#10", Equal, Equal);
    test(
        "-Infinity",
        360,
        5,
        10,
        "Infinity",
        "180.00#10",
        Equal,
        Equal,
    );
    test(
        "1.0+1.0i",
        360,
        5,
        10,
        "1.44#5",
        "45.000#10",
        Greater,
        Equal,
    );
    test(
        "-1.0+1.0i",
        360,
        5,
        10,
        "1.44#5",
        "135.00#10",
        Greater,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        7,
        1,
        1,
        "2.0#1",
        "-2.0#1",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        7,
        1,
        100,
        "2.0#1",
        "-1.6140623924543475063076962010767#100",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        7,
        100,
        1,
        "2.7386432922151806040898113840273#100",
        "-2.0#1",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        7,
        20,
        53,
        "2.7386436#20",
        "-1.6140623924543476#53",
        Greater,
        Less,
    );
    test("Infinity+NaN*i", 7, 5, 10, "Infinity", "NaN", Equal, Equal);
    test("NaN-Infinity*i", 7, 5, 10, "Infinity", "NaN", Equal, Equal);
    test("NaN", 7, 5, 10, "NaN", "NaN", Equal, Equal);
    test("1.0+NaN*i", 7, 5, 10, "NaN", "NaN", Equal, Equal);
    test(
        "-Infinity+1.0i",
        7,
        5,
        10,
        "Infinity",
        "3.5000#10",
        Equal,
        Equal,
    );
    test(
        "-Infinity-1.0i",
        7,
        5,
        10,
        "Infinity",
        "-3.5000#10",
        Equal,
        Equal,
    );
    test("Infinity-1.0i", 7, 5, 10, "Infinity", "-0.0", Equal, Equal);
    test(
        "Infinity+Infinity*i",
        7,
        5,
        10,
        "Infinity",
        "0.87500#10",
        Equal,
        Equal,
    );
    test(
        "-Infinity-Infinity*i",
        7,
        5,
        10,
        "Infinity",
        "-2.6250#10",
        Equal,
        Equal,
    );
    test(
        "-Infinity+Infinity*i",
        7,
        5,
        10,
        "Infinity",
        "2.6250#10",
        Equal,
        Equal,
    );
    test(
        "2.0-Infinity*i",
        7,
        5,
        10,
        "Infinity",
        "-1.7500#10",
        Equal,
        Equal,
    );
    test("0.0", 7, 5, 10, "0.0", "0.0", Equal, Equal);
    test("-0.0", 7, 5, 10, "0.0", "3.5000#10", Equal, Equal);
    test("-0.0i", 7, 5, 10, "0.0", "-0.0", Equal, Equal);
    test("-0.0-0.0i", 7, 5, 10, "0.0", "-3.5000#10", Equal, Equal);
    test("1.5-0.0i", 7, 5, 10, "1.50#5", "-0.0", Equal, Equal);
    test("1.5", 7, 5, 10, "1.50#5", "0.0", Equal, Equal);
    test("-1.5", 7, 5, 10, "1.50#5", "3.5000#10", Equal, Equal);
    test("-1.5-0.0i", 7, 5, 10, "1.50#5", "-3.5000#10", Equal, Equal);
    test("-0.0+1.5i", 7, 5, 10, "1.50#5", "1.7500#10", Equal, Equal);
    test("-1.5i", 7, 5, 10, "1.50#5", "-1.7500#10", Equal, Equal);
    test("-Infinity", 7, 5, 10, "Infinity", "3.5000#10", Equal, Equal);
    test("1.0+1.0i", 7, 5, 10, "1.44#5", "0.87500#10", Greater, Equal);
    test("-1.0+1.0i", 7, 5, 10, "1.44#5", "2.6250#10", Greater, Equal);
    test("-1.0+1.0i", 360, 1, 8, "1.0#1", "135.0#8", Less, Equal);
    test(
        "0.33333333-2.7182818i",
        0,
        10,
        1,
        "2.7383#10",
        "-0.0",
        Less,
        Equal,
    );
}

#[test]
fn test_polar_form_with_period_round() {
    let test = |s,
                u: u64,
                rm_abs,
                rm_arg,
                abs_out: &str,
                arg_out: &str,
                o_abs_out: Ordering,
                o_arg_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        for (abs, arg, o_abs, o_arg) in [
            x.clone().polar_form_with_period_round(u, rm_abs, rm_arg),
            x.polar_form_with_period_round_ref(u, rm_abs, rm_arg),
        ] {
            assert!(abs.is_valid());
            assert!(arg.is_valid());
            assert_eq!(ComparableFloatRef(&abs).to_string(), abs_out);
            assert_eq!(ComparableFloatRef(&arg).to_string(), arg_out);
            assert_eq!(o_abs, o_abs_out);
            assert_eq!(o_arg, o_arg_out);
        }
    };
    test(
        "0.33333333-2.7182818i",
        360,
        Floor,
        Ceiling,
        "2.738643289#27",
        "-83.00892258#27",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        360,
        Ceiling,
        Floor,
        "2.738643318#27",
        "-83.00892353#27",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        360,
        Down,
        Up,
        "2.738643289#27",
        "-83.00892353#27",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        360,
        Up,
        Down,
        "2.738643318#27",
        "-83.00892258#27",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        360,
        Nearest,
        Nearest,
        "2.738643289#27",
        "-83.00892258#27",
        Less,
        Greater,
    );
    test(
        "Infinity+NaN*i",
        360,
        Down,
        Up,
        "Infinity",
        "NaN",
        Equal,
        Equal,
    );
    test(
        "NaN-Infinity*i",
        360,
        Down,
        Up,
        "Infinity",
        "NaN",
        Equal,
        Equal,
    );
    test("NaN", 360, Down, Up, "NaN", "NaN", Equal, Equal);
    test("1.0+NaN*i", 360, Down, Up, "NaN", "NaN", Equal, Equal);
    test(
        "-Infinity+1.0i",
        360,
        Down,
        Up,
        "Infinity",
        "2.6e2#1",
        Equal,
        Greater,
    );
    test(
        "-Infinity-1.0i",
        360,
        Down,
        Up,
        "Infinity",
        "-2.6e2#1",
        Equal,
        Less,
    );
    test(
        "Infinity-1.0i",
        360,
        Down,
        Up,
        "Infinity",
        "-0.0",
        Equal,
        Equal,
    );
    test(
        "Infinity+Infinity*i",
        360,
        Down,
        Up,
        "Infinity",
        "64.0#1",
        Equal,
        Greater,
    );
    test(
        "-Infinity-Infinity*i",
        360,
        Down,
        Up,
        "Infinity",
        "-2.6e2#1",
        Equal,
        Less,
    );
    test(
        "-Infinity+Infinity*i",
        360,
        Down,
        Up,
        "Infinity",
        "2.6e2#1",
        Equal,
        Greater,
    );
    test(
        "2.0-Infinity*i",
        360,
        Down,
        Up,
        "Infinity",
        "-1.3e2#1",
        Equal,
        Less,
    );
    test("0.0", 360, Down, Up, "0.0", "0.0", Equal, Equal);
    test("-0.0", 360, Down, Up, "0.0", "2.6e2#1", Equal, Greater);
    test("-0.0i", 360, Down, Up, "0.0", "-0.0", Equal, Equal);
    test("-0.0-0.0i", 360, Down, Up, "0.0", "-2.6e2#1", Equal, Less);
    test("1.5-0.0i", 360, Down, Up, "1.5#2", "-0.0", Equal, Equal);
    test("1.5", 360, Down, Up, "1.5#2", "0.0", Equal, Equal);
    test("-1.5", 360, Down, Up, "1.5#2", "1.9e2#2", Equal, Greater);
    test("-1.5-0.0i", 360, Down, Up, "1.5#2", "-1.9e2#2", Equal, Less);
    test(
        "-0.0+1.5i",
        360,
        Down,
        Up,
        "1.5#2",
        "96.0#2",
        Equal,
        Greater,
    );
    test("-1.5i", 360, Down, Up, "1.5#2", "-96.0#2", Equal, Less);
    test(
        "-Infinity",
        360,
        Down,
        Up,
        "Infinity",
        "2.6e2#1",
        Equal,
        Greater,
    );
    test("1.0+1.0i", 360, Down, Up, "1.0#1", "64.0#1", Less, Greater);
    test(
        "-1.0+1.0i",
        360,
        Down,
        Up,
        "1.0#1",
        "2.6e2#1",
        Less,
        Greater,
    );
    test(
        "20.0+21.0i",
        360,
        Exact,
        Down,
        "29.0#5",
        "46.0#5",
        Equal,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        7,
        Floor,
        Ceiling,
        "2.738643289#27",
        "-1.614062384#27",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        7,
        Ceiling,
        Floor,
        "2.738643318#27",
        "-1.614062399#27",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        7,
        Down,
        Up,
        "2.738643289#27",
        "-1.614062399#27",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        7,
        Up,
        Down,
        "2.738643318#27",
        "-1.614062384#27",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        7,
        Nearest,
        Nearest,
        "2.738643289#27",
        "-1.614062399#27",
        Less,
        Less,
    );
    test(
        "Infinity+NaN*i",
        7,
        Down,
        Up,
        "Infinity",
        "NaN",
        Equal,
        Equal,
    );
    test(
        "NaN-Infinity*i",
        7,
        Down,
        Up,
        "Infinity",
        "NaN",
        Equal,
        Equal,
    );
    test("NaN", 7, Down, Up, "NaN", "NaN", Equal, Equal);
    test("1.0+NaN*i", 7, Down, Up, "NaN", "NaN", Equal, Equal);
    test(
        "-Infinity+1.0i",
        7,
        Down,
        Up,
        "Infinity",
        "4.0#1",
        Equal,
        Greater,
    );
    test(
        "-Infinity-1.0i",
        7,
        Down,
        Up,
        "Infinity",
        "-4.0#1",
        Equal,
        Less,
    );
    test(
        "Infinity-1.0i",
        7,
        Down,
        Up,
        "Infinity",
        "-0.0",
        Equal,
        Equal,
    );
    test(
        "Infinity+Infinity*i",
        7,
        Down,
        Up,
        "Infinity",
        "1.0#1",
        Equal,
        Greater,
    );
    test(
        "-Infinity-Infinity*i",
        7,
        Down,
        Up,
        "Infinity",
        "-4.0#1",
        Equal,
        Less,
    );
    test(
        "-Infinity+Infinity*i",
        7,
        Down,
        Up,
        "Infinity",
        "4.0#1",
        Equal,
        Greater,
    );
    test(
        "2.0-Infinity*i",
        7,
        Down,
        Up,
        "Infinity",
        "-2.0#1",
        Equal,
        Less,
    );
    test("0.0", 7, Down, Up, "0.0", "0.0", Equal, Equal);
    test("-0.0", 7, Down, Up, "0.0", "4.0#1", Equal, Greater);
    test("-0.0i", 7, Down, Up, "0.0", "-0.0", Equal, Equal);
    test("-0.0-0.0i", 7, Down, Up, "0.0", "-4.0#1", Equal, Less);
    test("1.5-0.0i", 7, Down, Up, "1.5#2", "-0.0", Equal, Equal);
    test("1.5", 7, Down, Up, "1.5#2", "0.0", Equal, Equal);
    test("-1.5", 7, Down, Up, "1.5#2", "4.0#2", Equal, Greater);
    test("-1.5-0.0i", 7, Down, Up, "1.5#2", "-4.0#2", Equal, Less);
    test("-0.0+1.5i", 7, Down, Up, "1.5#2", "2.0#2", Equal, Greater);
    test("-1.5i", 7, Down, Up, "1.5#2", "-2.0#2", Equal, Less);
    test(
        "-Infinity",
        7,
        Down,
        Up,
        "Infinity",
        "4.0#1",
        Equal,
        Greater,
    );
    test("1.0+1.0i", 7, Down, Up, "1.0#1", "1.0#1", Less, Greater);
    test("-1.0+1.0i", 7, Down, Up, "1.0#1", "4.0#1", Less, Greater);
    test(
        "20.0+21.0i",
        7,
        Exact,
        Down,
        "29.0#5",
        "0.875#5",
        Equal,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        0,
        Nearest,
        Exact,
        "2.738643289#27",
        "-0.0",
        Less,
        Equal,
    );
}

#[test]
#[should_panic]
fn polar_form_with_period_prec_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.polar_form_with_period_prec_round(360, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn polar_form_with_period_prec_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.polar_form_with_period_prec_round_ref(360, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn polar_form_with_period_prec_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.polar_form_with_period_prec_round(360, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn polar_form_with_period_prec_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.polar_form_with_period_prec_round_ref(360, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn polar_form_with_period_prec_round_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.polar_form_with_period_prec_round(360, 10, 10, Exact, Floor);
}

#[test]
#[should_panic]
fn polar_form_with_period_prec_round_ref_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.polar_form_with_period_prec_round_ref(360, 10, 10, Exact, Floor);
}

#[test]
#[should_panic]
fn polar_form_with_period_prec_round_fail_4() {
    let x = ComplexFloat::from_str("3.0+4.0i").unwrap();
    x.polar_form_with_period_prec_round(360, 10, 10, Exact, Exact);
}

#[test]
#[should_panic]
fn polar_form_with_period_prec_round_ref_fail_4() {
    let x = ComplexFloat::from_str("3.0+4.0i").unwrap();
    x.polar_form_with_period_prec_round_ref(360, 10, 10, Exact, Exact);
}

#[test]
#[should_panic]
fn polar_form_with_period_prec_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.polar_form_with_period_prec(360, 0, 10);
}

#[test]
#[should_panic]
fn polar_form_with_period_prec_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.polar_form_with_period_prec_ref(360, 0, 10);
}

#[test]
#[should_panic]
fn polar_form_with_period_prec_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.polar_form_with_period_prec(360, 10, 0);
}

#[test]
#[should_panic]
fn polar_form_with_period_prec_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.polar_form_with_period_prec_ref(360, 10, 0);
}

#[test]
#[should_panic]
fn polar_form_with_period_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.polar_form_with_period_round(360, Exact, Floor);
}

#[test]
#[should_panic]
fn polar_form_with_period_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.polar_form_with_period_round_ref(360, Exact, Floor);
}

#[test]
#[should_panic]
fn polar_form_with_period_round_fail_2() {
    let x = ComplexFloat::from_str("20.0+21.0i").unwrap();
    x.polar_form_with_period_round(360, Exact, Exact);
}

#[test]
#[should_panic]
fn polar_form_with_period_round_ref_fail_2() {
    let x = ComplexFloat::from_str("20.0+21.0i").unwrap();
    x.polar_form_with_period_round_ref(360, Exact, Exact);
}

fn polar_form_with_period_prec_round_helper(
    (x, u, prec_abs, prec_arg, rm_abs, rm_arg): (
        ComplexFloat,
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
    assert_eq!(ComparableFloatRef(&abs), ComparableFloatRef(&abs_alt));
    assert_eq!(ComparableFloatRef(&arg), ComparableFloatRef(&arg_alt));
    assert_eq!(o_abs, o_abs_alt);
    assert_eq!(o_arg, o_arg_alt);
    // - the same as computing the absolute value and the argument separately
    let (abs_alt, o_abs_alt) = x.abs_prec_round_ref(prec_abs, rm_abs);
    let (arg_alt, o_arg_alt) = x.arg_with_period_prec_round_ref(u, prec_arg, rm_arg);
    assert_eq!(ComparableFloatRef(&abs), ComparableFloatRef(&abs_alt));
    assert_eq!(ComparableFloatRef(&arg), ComparableFloatRef(&arg_alt));
    assert_eq!(o_abs, o_abs_alt);
    assert_eq!(o_arg, o_arg_alt);
    // - the conjugate has the same absolute value and the opposite argument
    if !arg.is_nan() {
        let (abs_alt, arg_alt, o_abs_alt, o_arg_alt) = (&x)
            .conjugate()
            .polar_form_with_period_prec_round(u, prec_abs, prec_arg, rm_abs, -rm_arg);
        assert_eq!(ComparableFloatRef(&abs_alt), ComparableFloatRef(&abs));
        assert_eq!(ComparableFloatRef(&arg_alt), ComparableFloatRef(&-arg));
        assert_eq!(o_abs_alt, o_abs);
        assert_eq!(o_arg_alt, o_arg.reverse());
    }
}

#[test]
fn polar_form_with_period_prec_round_properties() {
    complex_float_period_part_precs_and_rms_gen()
        .test_properties(polar_form_with_period_prec_round_helper);
}

fn polar_form_with_period_prec_helper((x, u, prec_abs, prec_arg): (ComplexFloat, u64, u64, u64)) {
    let (abs, arg, o_abs, o_arg) = x.polar_form_with_period_prec_ref(u, prec_abs, prec_arg);
    assert!(abs.is_valid());
    assert!(arg.is_valid());
    let (abs_alt, arg_alt, o_abs_alt, o_arg_alt) =
        x.clone().polar_form_with_period_prec(u, prec_abs, prec_arg);
    assert_eq!(ComparableFloatRef(&abs), ComparableFloatRef(&abs_alt));
    assert_eq!(ComparableFloatRef(&arg), ComparableFloatRef(&arg_alt));
    assert_eq!(o_abs, o_abs_alt);
    assert_eq!(o_arg, o_arg_alt);
    // - the same as computing the absolute value and the argument separately
    let (abs_alt, o_abs_alt) = x.abs_prec_ref(prec_abs);
    let (arg_alt, o_arg_alt) = x.arg_with_period_prec_ref(u, prec_arg);
    assert_eq!(ComparableFloatRef(&abs), ComparableFloatRef(&abs_alt));
    assert_eq!(ComparableFloatRef(&arg), ComparableFloatRef(&arg_alt));
    assert_eq!(o_abs, o_abs_alt);
    assert_eq!(o_arg, o_arg_alt);
    let (abs_alt, arg_alt, o_abs_alt, o_arg_alt) =
        x.polar_form_with_period_prec_round_ref(u, prec_abs, prec_arg, Nearest, Nearest);
    assert_eq!(ComparableFloatRef(&abs), ComparableFloatRef(&abs_alt));
    assert_eq!(ComparableFloatRef(&arg), ComparableFloatRef(&arg_alt));
    assert_eq!(o_abs, o_abs_alt);
    assert_eq!(o_arg, o_arg_alt);
    // - the conjugate has the same absolute value and the opposite argument
    if !arg.is_nan() {
        let (abs_alt, arg_alt, o_abs_alt, o_arg_alt) = (&x)
            .conjugate()
            .polar_form_with_period_prec(u, prec_abs, prec_arg);
        assert_eq!(ComparableFloatRef(&abs_alt), ComparableFloatRef(&abs));
        assert_eq!(ComparableFloatRef(&arg_alt), ComparableFloatRef(&-arg));
        assert_eq!(o_abs_alt, o_abs);
        assert_eq!(o_arg_alt, o_arg.reverse());
    }
}

#[test]
fn polar_form_with_period_prec_properties() {
    complex_float_period_part_precs_gen().test_properties(polar_form_with_period_prec_helper);
}

fn polar_form_with_period_round_helper(
    (x, u, rm_abs, rm_arg): (ComplexFloat, u64, RoundingMode, RoundingMode),
) {
    let (abs, arg, o_abs, o_arg) = x.polar_form_with_period_round_ref(u, rm_abs, rm_arg);
    assert!(abs.is_valid());
    assert!(arg.is_valid());
    let (abs_alt, arg_alt, o_abs_alt, o_arg_alt) =
        x.clone().polar_form_with_period_round(u, rm_abs, rm_arg);
    assert_eq!(ComparableFloatRef(&abs), ComparableFloatRef(&abs_alt));
    assert_eq!(ComparableFloatRef(&arg), ComparableFloatRef(&arg_alt));
    assert_eq!(o_abs, o_abs_alt);
    assert_eq!(o_arg, o_arg_alt);
    // - the same as computing the absolute value and the argument separately
    let (abs_alt, o_abs_alt) = x.abs_round_ref(rm_abs);
    let (arg_alt, o_arg_alt) = x.arg_with_period_round_ref(u, rm_arg);
    assert_eq!(ComparableFloatRef(&abs), ComparableFloatRef(&abs_alt));
    assert_eq!(ComparableFloatRef(&arg), ComparableFloatRef(&arg_alt));
    assert_eq!(o_abs, o_abs_alt);
    assert_eq!(o_arg, o_arg_alt);
    let prec = max(x.real.significant_bits(), x.imaginary.significant_bits());
    let (abs_alt, arg_alt, o_abs_alt, o_arg_alt) =
        x.polar_form_with_period_prec_round_ref(u, prec, prec, rm_abs, rm_arg);
    assert_eq!(ComparableFloatRef(&abs), ComparableFloatRef(&abs_alt));
    assert_eq!(ComparableFloatRef(&arg), ComparableFloatRef(&arg_alt));
    assert_eq!(o_abs, o_abs_alt);
    assert_eq!(o_arg, o_arg_alt);
    // - the conjugate has the same absolute value and the opposite argument
    if !arg.is_nan() {
        let (abs_alt, arg_alt, o_abs_alt, o_arg_alt) = (&x)
            .conjugate()
            .polar_form_with_period_round(u, rm_abs, -rm_arg);
        assert_eq!(ComparableFloatRef(&abs_alt), ComparableFloatRef(&abs));
        assert_eq!(ComparableFloatRef(&arg_alt), ComparableFloatRef(&-arg));
        assert_eq!(o_abs_alt, o_abs);
        assert_eq!(o_arg_alt, o_arg.reverse());
    }
}

#[test]
fn polar_form_with_period_round_properties() {
    complex_float_period_rms_gen().test_properties(polar_form_with_period_round_helper);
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
        let x = ComplexFloat::from_str(s).unwrap();
        for (abs, arg, o_abs, o_arg) in [
            x.clone()
                .polar_form_pi_prec_round(prec_abs, prec_arg, rm_abs, rm_arg),
            x.polar_form_pi_prec_round_ref(prec_abs, prec_arg, rm_abs, rm_arg),
        ] {
            assert!(abs.is_valid());
            assert!(arg.is_valid());
            assert_eq!(ComparableFloatRef(&abs).to_string(), abs_out);
            assert_eq!(ComparableFloatRef(&arg).to_string(), arg_out);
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
        "2.0#1",
        "-0.25#1",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Ceiling,
        Floor,
        "4.0#1",
        "-0.50#1",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Down,
        Up,
        "2.0#1",
        "-0.50#1",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Up,
        Down,
        "4.0#1",
        "-0.25#1",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Nearest,
        Nearest,
        "2.0#1",
        "-0.50#1",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Floor,
        Ceiling,
        "2.0#1",
        "-0.46116068355838500180219891459324#100",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Ceiling,
        Floor,
        "4.0#1",
        "-0.46116068355838500180219891459363#100",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Down,
        Up,
        "2.0#1",
        "-0.46116068355838500180219891459363#100",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Up,
        Down,
        "4.0#1",
        "-0.46116068355838500180219891459324#100",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Nearest,
        Nearest,
        "2.0#1",
        "-0.46116068355838500180219891459324#100",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Floor,
        Ceiling,
        "2.7386432922151806040898113840241#100",
        "-0.25#1",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Ceiling,
        Floor,
        "2.7386432922151806040898113840273#100",
        "-0.50#1",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Down,
        Up,
        "2.7386432922151806040898113840241#100",
        "-0.50#1",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Up,
        Down,
        "2.7386432922151806040898113840273#100",
        "-0.25#1",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Nearest,
        Nearest,
        "2.7386432922151806040898113840273#100",
        "-0.50#1",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Floor,
        Ceiling,
        "2.7386398#20",
        "-0.46116068355838497#53",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Ceiling,
        Floor,
        "2.7386436#20",
        "-0.46116068355838502#53",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Down,
        Up,
        "2.7386398#20",
        "-0.46116068355838502#53",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Up,
        Down,
        "2.7386436#20",
        "-0.46116068355838497#53",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Nearest,
        Nearest,
        "2.7386436#20",
        "-0.46116068355838502#53",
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
        "1.0000#10",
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
        "-1.0000#10",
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
        "-0.0",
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
        "0.25000#10",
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
        "-0.75000#10",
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
        "0.75000#10",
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
        "-0.50000#10",
        Equal,
        Equal,
    );
    test("0.0", 5, 10, Nearest, Nearest, "0.0", "0.0", Equal, Equal);
    test(
        "-0.0",
        5,
        10,
        Nearest,
        Nearest,
        "0.0",
        "1.0000#10",
        Equal,
        Equal,
    );
    test(
        "-0.0i", 5, 10, Nearest, Nearest, "0.0", "-0.0", Equal, Equal,
    );
    test(
        "-0.0-0.0i",
        5,
        10,
        Nearest,
        Nearest,
        "0.0",
        "-1.0000#10",
        Equal,
        Equal,
    );
    test(
        "1.5-0.0i", 5, 10, Nearest, Nearest, "1.50#5", "-0.0", Equal, Equal,
    );
    test(
        "1.5", 5, 10, Nearest, Nearest, "1.50#5", "0.0", Equal, Equal,
    );
    test(
        "-1.5",
        5,
        10,
        Nearest,
        Nearest,
        "1.50#5",
        "1.0000#10",
        Equal,
        Equal,
    );
    test(
        "-1.5-0.0i",
        5,
        10,
        Nearest,
        Nearest,
        "1.50#5",
        "-1.0000#10",
        Equal,
        Equal,
    );
    test(
        "-0.0+1.5i",
        5,
        10,
        Nearest,
        Nearest,
        "1.50#5",
        "0.50000#10",
        Equal,
        Equal,
    );
    test(
        "-1.5i",
        5,
        10,
        Nearest,
        Nearest,
        "1.50#5",
        "-0.50000#10",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        5,
        10,
        Nearest,
        Nearest,
        "Infinity",
        "1.0000#10",
        Equal,
        Equal,
    );
    test(
        "1.0+1.0i",
        5,
        10,
        Nearest,
        Nearest,
        "1.44#5",
        "0.25000#10",
        Greater,
        Equal,
    );
    test(
        "-1.0+1.0i",
        5,
        10,
        Nearest,
        Nearest,
        "1.44#5",
        "0.75000#10",
        Greater,
        Equal,
    );
    test(
        "3.0+4.0i",
        3,
        10,
        Exact,
        Floor,
        "5.0#3",
        "0.29492#10",
        Equal,
        Less,
    );
    test(
        "3.0+4.0i",
        2,
        10,
        Floor,
        Up,
        "4.0#2",
        "0.29541#10",
        Less,
        Greater,
    );
    test("NaN", 2, 1, Exact, Exact, "NaN", "NaN", Equal, Equal);
    test("1.5", 2, 1, Exact, Exact, "1.5#2", "0.0", Equal, Equal);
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
        "1.4141#10",
        "0.75#2",
        Less,
        Equal,
    );
    test("-1.5", 2, 2, Exact, Exact, "1.5#2", "1.0#2", Equal, Equal);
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
        let x = ComplexFloat::from_str(s).unwrap();
        for (abs, arg, o_abs, o_arg) in [
            x.clone().polar_form_pi_prec(prec_abs, prec_arg),
            x.polar_form_pi_prec_ref(prec_abs, prec_arg),
        ] {
            assert!(abs.is_valid());
            assert!(arg.is_valid());
            assert_eq!(ComparableFloatRef(&abs).to_string(), abs_out);
            assert_eq!(ComparableFloatRef(&arg).to_string(), arg_out);
            assert_eq!(o_abs, o_abs_out);
            assert_eq!(o_arg, o_arg_out);
        }
    };
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        "2.0#1",
        "-0.50#1",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        "2.0#1",
        "-0.46116068355838500180219891459324#100",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        "2.7386432922151806040898113840273#100",
        "-0.50#1",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        "2.7386436#20",
        "-0.46116068355838502#53",
        Greater,
        Less,
    );
    test("Infinity+NaN*i", 5, 10, "Infinity", "NaN", Equal, Equal);
    test("NaN-Infinity*i", 5, 10, "Infinity", "NaN", Equal, Equal);
    test("NaN", 5, 10, "NaN", "NaN", Equal, Equal);
    test("1.0+NaN*i", 5, 10, "NaN", "NaN", Equal, Equal);
    test(
        "-Infinity+1.0i",
        5,
        10,
        "Infinity",
        "1.0000#10",
        Equal,
        Equal,
    );
    test(
        "-Infinity-1.0i",
        5,
        10,
        "Infinity",
        "-1.0000#10",
        Equal,
        Equal,
    );
    test("Infinity-1.0i", 5, 10, "Infinity", "-0.0", Equal, Equal);
    test(
        "Infinity+Infinity*i",
        5,
        10,
        "Infinity",
        "0.25000#10",
        Equal,
        Equal,
    );
    test(
        "-Infinity-Infinity*i",
        5,
        10,
        "Infinity",
        "-0.75000#10",
        Equal,
        Equal,
    );
    test(
        "-Infinity+Infinity*i",
        5,
        10,
        "Infinity",
        "0.75000#10",
        Equal,
        Equal,
    );
    test(
        "2.0-Infinity*i",
        5,
        10,
        "Infinity",
        "-0.50000#10",
        Equal,
        Equal,
    );
    test("0.0", 5, 10, "0.0", "0.0", Equal, Equal);
    test("-0.0", 5, 10, "0.0", "1.0000#10", Equal, Equal);
    test("-0.0i", 5, 10, "0.0", "-0.0", Equal, Equal);
    test("-0.0-0.0i", 5, 10, "0.0", "-1.0000#10", Equal, Equal);
    test("1.5-0.0i", 5, 10, "1.50#5", "-0.0", Equal, Equal);
    test("1.5", 5, 10, "1.50#5", "0.0", Equal, Equal);
    test("-1.5", 5, 10, "1.50#5", "1.0000#10", Equal, Equal);
    test("-1.5-0.0i", 5, 10, "1.50#5", "-1.0000#10", Equal, Equal);
    test("-0.0+1.5i", 5, 10, "1.50#5", "0.50000#10", Equal, Equal);
    test("-1.5i", 5, 10, "1.50#5", "-0.50000#10", Equal, Equal);
    test("-Infinity", 5, 10, "Infinity", "1.0000#10", Equal, Equal);
    test("1.0+1.0i", 5, 10, "1.44#5", "0.25000#10", Greater, Equal);
    test("-1.0+1.0i", 5, 10, "1.44#5", "0.75000#10", Greater, Equal);
    test("-1.0+1.0i", 1, 2, "1.0#1", "0.75#2", Less, Equal);
}

#[test]
fn test_polar_form_pi_round() {
    let test = |s,
                rm_abs,
                rm_arg,
                abs_out: &str,
                arg_out: &str,
                o_abs_out: Ordering,
                o_arg_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        for (abs, arg, o_abs, o_arg) in [
            x.clone().polar_form_pi_round(rm_abs, rm_arg),
            x.polar_form_pi_round_ref(rm_abs, rm_arg),
        ] {
            assert!(abs.is_valid());
            assert!(arg.is_valid());
            assert_eq!(ComparableFloatRef(&abs).to_string(), abs_out);
            assert_eq!(ComparableFloatRef(&arg).to_string(), arg_out);
            assert_eq!(o_abs, o_abs_out);
            assert_eq!(o_arg, o_arg_out);
        }
    };
    test(
        "0.33333333-2.7182818i",
        Floor,
        Ceiling,
        "2.738643289#27",
        "-0.4611606821#27",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        Ceiling,
        Floor,
        "2.738643318#27",
        "-0.4611606859#27",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        Down,
        Up,
        "2.738643289#27",
        "-0.4611606859#27",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        Up,
        Down,
        "2.738643318#27",
        "-0.4611606821#27",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        Nearest,
        Nearest,
        "2.738643289#27",
        "-0.4611606821#27",
        Less,
        Greater,
    );
    test("Infinity+NaN*i", Down, Up, "Infinity", "NaN", Equal, Equal);
    test("NaN-Infinity*i", Down, Up, "Infinity", "NaN", Equal, Equal);
    test("NaN", Down, Up, "NaN", "NaN", Equal, Equal);
    test("1.0+NaN*i", Down, Up, "NaN", "NaN", Equal, Equal);
    test(
        "-Infinity+1.0i",
        Down,
        Up,
        "Infinity",
        "1.0#1",
        Equal,
        Equal,
    );
    test(
        "-Infinity-1.0i",
        Down,
        Up,
        "Infinity",
        "-1.0#1",
        Equal,
        Equal,
    );
    test("Infinity-1.0i", Down, Up, "Infinity", "-0.0", Equal, Equal);
    test(
        "Infinity+Infinity*i",
        Down,
        Up,
        "Infinity",
        "0.25#1",
        Equal,
        Equal,
    );
    test(
        "-Infinity-Infinity*i",
        Down,
        Up,
        "Infinity",
        "-1.0#1",
        Equal,
        Less,
    );
    test(
        "-Infinity+Infinity*i",
        Down,
        Up,
        "Infinity",
        "1.0#1",
        Equal,
        Greater,
    );
    test(
        "2.0-Infinity*i",
        Down,
        Up,
        "Infinity",
        "-0.50#1",
        Equal,
        Equal,
    );
    test("0.0", Down, Up, "0.0", "0.0", Equal, Equal);
    test("-0.0", Down, Up, "0.0", "1.0#1", Equal, Equal);
    test("-0.0i", Down, Up, "0.0", "-0.0", Equal, Equal);
    test("-0.0-0.0i", Down, Up, "0.0", "-1.0#1", Equal, Equal);
    test("1.5-0.0i", Down, Up, "1.5#2", "-0.0", Equal, Equal);
    test("1.5", Down, Up, "1.5#2", "0.0", Equal, Equal);
    test("-1.5", Down, Up, "1.5#2", "1.0#2", Equal, Equal);
    test("-1.5-0.0i", Down, Up, "1.5#2", "-1.0#2", Equal, Equal);
    test("-0.0+1.5i", Down, Up, "1.5#2", "0.50#2", Equal, Equal);
    test("-1.5i", Down, Up, "1.5#2", "-0.50#2", Equal, Equal);
    test("-Infinity", Down, Up, "Infinity", "1.0#1", Equal, Equal);
    test("1.0+1.0i", Down, Up, "1.0#1", "0.25#1", Less, Equal);
    test("-1.0+1.0i", Down, Up, "1.0#1", "1.0#1", Less, Greater);
    test("20.0+21.0i", Exact, Down, "29.0#5", "0.250#5", Equal, Less);
}

#[test]
#[should_panic]
fn polar_form_pi_prec_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.polar_form_pi_prec_round(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn polar_form_pi_prec_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.polar_form_pi_prec_round_ref(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn polar_form_pi_prec_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.polar_form_pi_prec_round(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn polar_form_pi_prec_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.polar_form_pi_prec_round_ref(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn polar_form_pi_prec_round_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.polar_form_pi_prec_round(10, 10, Exact, Floor);
}

#[test]
#[should_panic]
fn polar_form_pi_prec_round_ref_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.polar_form_pi_prec_round_ref(10, 10, Exact, Floor);
}

#[test]
#[should_panic]
fn polar_form_pi_prec_round_fail_4() {
    let x = ComplexFloat::from_str("3.0+4.0i").unwrap();
    x.polar_form_pi_prec_round(10, 10, Exact, Exact);
}

#[test]
#[should_panic]
fn polar_form_pi_prec_round_ref_fail_4() {
    let x = ComplexFloat::from_str("3.0+4.0i").unwrap();
    x.polar_form_pi_prec_round_ref(10, 10, Exact, Exact);
}

#[test]
#[should_panic]
fn polar_form_pi_prec_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.polar_form_pi_prec(0, 10);
}

#[test]
#[should_panic]
fn polar_form_pi_prec_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.polar_form_pi_prec_ref(0, 10);
}

#[test]
#[should_panic]
fn polar_form_pi_prec_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.polar_form_pi_prec(10, 0);
}

#[test]
#[should_panic]
fn polar_form_pi_prec_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.polar_form_pi_prec_ref(10, 0);
}

#[test]
#[should_panic]
fn polar_form_pi_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.polar_form_pi_round(Exact, Floor);
}

#[test]
#[should_panic]
fn polar_form_pi_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.polar_form_pi_round_ref(Exact, Floor);
}

#[test]
#[should_panic]
fn polar_form_pi_round_fail_2() {
    let x = ComplexFloat::from_str("20.0+21.0i").unwrap();
    x.polar_form_pi_round(Exact, Exact);
}

#[test]
#[should_panic]
fn polar_form_pi_round_ref_fail_2() {
    let x = ComplexFloat::from_str("20.0+21.0i").unwrap();
    x.polar_form_pi_round_ref(Exact, Exact);
}

fn polar_form_pi_prec_round_helper(
    (x, prec_abs, prec_arg, rm_abs, rm_arg): (ComplexFloat, u64, u64, RoundingMode, RoundingMode),
) {
    let (abs, arg, o_abs, o_arg) =
        x.polar_form_pi_prec_round_ref(prec_abs, prec_arg, rm_abs, rm_arg);
    assert!(abs.is_valid());
    assert!(arg.is_valid());
    let (abs_alt, arg_alt, o_abs_alt, o_arg_alt) = x
        .clone()
        .polar_form_pi_prec_round(prec_abs, prec_arg, rm_abs, rm_arg);
    assert_eq!(ComparableFloatRef(&abs), ComparableFloatRef(&abs_alt));
    assert_eq!(ComparableFloatRef(&arg), ComparableFloatRef(&arg_alt));
    assert_eq!(o_abs, o_abs_alt);
    assert_eq!(o_arg, o_arg_alt);
    // - the same as computing the absolute value and the argument separately
    let (abs_alt, o_abs_alt) = x.abs_prec_round_ref(prec_abs, rm_abs);
    let (arg_alt, o_arg_alt) = x.arg_pi_prec_round_ref(prec_arg, rm_arg);
    assert_eq!(ComparableFloatRef(&abs), ComparableFloatRef(&abs_alt));
    assert_eq!(ComparableFloatRef(&arg), ComparableFloatRef(&arg_alt));
    assert_eq!(o_abs, o_abs_alt);
    assert_eq!(o_arg, o_arg_alt);
    let (abs_alt, arg_alt, o_abs_alt, o_arg_alt) =
        x.polar_form_with_period_prec_round_ref(2, prec_abs, prec_arg, rm_abs, rm_arg);
    assert_eq!(ComparableFloatRef(&abs), ComparableFloatRef(&abs_alt));
    assert_eq!(ComparableFloatRef(&arg), ComparableFloatRef(&arg_alt));
    assert_eq!(o_abs, o_abs_alt);
    assert_eq!(o_arg, o_arg_alt);
    // - the conjugate has the same absolute value and the opposite argument
    if !arg.is_nan() {
        let (abs_alt, arg_alt, o_abs_alt, o_arg_alt) = (&x)
            .conjugate()
            .polar_form_pi_prec_round(prec_abs, prec_arg, rm_abs, -rm_arg);
        assert_eq!(ComparableFloatRef(&abs_alt), ComparableFloatRef(&abs));
        assert_eq!(ComparableFloatRef(&arg_alt), ComparableFloatRef(&-arg));
        assert_eq!(o_abs_alt, o_abs);
        assert_eq!(o_arg_alt, o_arg.reverse());
    }
}

#[test]
fn polar_form_pi_prec_round_properties() {
    complex_float_part_precs_and_rms_gen_var_4().test_properties(polar_form_pi_prec_round_helper);
}

fn polar_form_pi_prec_helper((x, prec_abs, prec_arg): (ComplexFloat, u64, u64)) {
    let (abs, arg, o_abs, o_arg) = x.polar_form_pi_prec_ref(prec_abs, prec_arg);
    assert!(abs.is_valid());
    assert!(arg.is_valid());
    let (abs_alt, arg_alt, o_abs_alt, o_arg_alt) = x.clone().polar_form_pi_prec(prec_abs, prec_arg);
    assert_eq!(ComparableFloatRef(&abs), ComparableFloatRef(&abs_alt));
    assert_eq!(ComparableFloatRef(&arg), ComparableFloatRef(&arg_alt));
    assert_eq!(o_abs, o_abs_alt);
    assert_eq!(o_arg, o_arg_alt);
    // - the same as computing the absolute value and the argument separately
    let (abs_alt, o_abs_alt) = x.abs_prec_ref(prec_abs);
    let (arg_alt, o_arg_alt) = x.arg_pi_prec_ref(prec_arg);
    assert_eq!(ComparableFloatRef(&abs), ComparableFloatRef(&abs_alt));
    assert_eq!(ComparableFloatRef(&arg), ComparableFloatRef(&arg_alt));
    assert_eq!(o_abs, o_abs_alt);
    assert_eq!(o_arg, o_arg_alt);
    let (abs_alt, arg_alt, o_abs_alt, o_arg_alt) =
        x.polar_form_pi_prec_round_ref(prec_abs, prec_arg, Nearest, Nearest);
    assert_eq!(ComparableFloatRef(&abs), ComparableFloatRef(&abs_alt));
    assert_eq!(ComparableFloatRef(&arg), ComparableFloatRef(&arg_alt));
    assert_eq!(o_abs, o_abs_alt);
    assert_eq!(o_arg, o_arg_alt);
    let (abs_alt, arg_alt, o_abs_alt, o_arg_alt) =
        x.polar_form_with_period_prec_ref(2, prec_abs, prec_arg);
    assert_eq!(ComparableFloatRef(&abs), ComparableFloatRef(&abs_alt));
    assert_eq!(ComparableFloatRef(&arg), ComparableFloatRef(&arg_alt));
    assert_eq!(o_abs, o_abs_alt);
    assert_eq!(o_arg, o_arg_alt);
    // - the conjugate has the same absolute value and the opposite argument
    if !arg.is_nan() {
        let (abs_alt, arg_alt, o_abs_alt, o_arg_alt) =
            (&x).conjugate().polar_form_pi_prec(prec_abs, prec_arg);
        assert_eq!(ComparableFloatRef(&abs_alt), ComparableFloatRef(&abs));
        assert_eq!(ComparableFloatRef(&arg_alt), ComparableFloatRef(&-arg));
        assert_eq!(o_abs_alt, o_abs);
        assert_eq!(o_arg_alt, o_arg.reverse());
    }
}

#[test]
fn polar_form_pi_prec_properties() {
    complex_float_part_precs_gen().test_properties(polar_form_pi_prec_helper);
}

fn polar_form_pi_round_helper((x, rm_abs, rm_arg): (ComplexFloat, RoundingMode, RoundingMode)) {
    let (abs, arg, o_abs, o_arg) = x.polar_form_pi_round_ref(rm_abs, rm_arg);
    assert!(abs.is_valid());
    assert!(arg.is_valid());
    let (abs_alt, arg_alt, o_abs_alt, o_arg_alt) = x.clone().polar_form_pi_round(rm_abs, rm_arg);
    assert_eq!(ComparableFloatRef(&abs), ComparableFloatRef(&abs_alt));
    assert_eq!(ComparableFloatRef(&arg), ComparableFloatRef(&arg_alt));
    assert_eq!(o_abs, o_abs_alt);
    assert_eq!(o_arg, o_arg_alt);
    // - the same as computing the absolute value and the argument separately
    let (abs_alt, o_abs_alt) = x.abs_round_ref(rm_abs);
    let (arg_alt, o_arg_alt) = x.arg_pi_round_ref(rm_arg);
    assert_eq!(ComparableFloatRef(&abs), ComparableFloatRef(&abs_alt));
    assert_eq!(ComparableFloatRef(&arg), ComparableFloatRef(&arg_alt));
    assert_eq!(o_abs, o_abs_alt);
    assert_eq!(o_arg, o_arg_alt);
    let prec = max(x.real.significant_bits(), x.imaginary.significant_bits());
    let (abs_alt, arg_alt, o_abs_alt, o_arg_alt) =
        x.polar_form_pi_prec_round_ref(prec, prec, rm_abs, rm_arg);
    assert_eq!(ComparableFloatRef(&abs), ComparableFloatRef(&abs_alt));
    assert_eq!(ComparableFloatRef(&arg), ComparableFloatRef(&arg_alt));
    assert_eq!(o_abs, o_abs_alt);
    assert_eq!(o_arg, o_arg_alt);
    let (abs_alt, arg_alt, o_abs_alt, o_arg_alt) =
        x.polar_form_with_period_round_ref(2, rm_abs, rm_arg);
    assert_eq!(ComparableFloatRef(&abs), ComparableFloatRef(&abs_alt));
    assert_eq!(ComparableFloatRef(&arg), ComparableFloatRef(&arg_alt));
    assert_eq!(o_abs, o_abs_alt);
    assert_eq!(o_arg, o_arg_alt);
    // - the conjugate has the same absolute value and the opposite argument
    if !arg.is_nan() {
        let (abs_alt, arg_alt, o_abs_alt, o_arg_alt) =
            (&x).conjugate().polar_form_pi_round(rm_abs, -rm_arg);
        assert_eq!(ComparableFloatRef(&abs_alt), ComparableFloatRef(&abs));
        assert_eq!(ComparableFloatRef(&arg_alt), ComparableFloatRef(&-arg));
        assert_eq!(o_abs_alt, o_abs);
        assert_eq!(o_arg_alt, o_arg.reverse());
    }
}

#[test]
fn polar_form_pi_round_properties() {
    complex_float_rms_gen_var_4().test_properties(polar_form_pi_round_helper);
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
        let x = ComplexFloat::from_string_base(16, s).unwrap();
        let (abs, arg, o_abs, o_arg) = x.polar_form_prec_round_ref(5, 10, rm_abs, rm_arg);
        oracle_row!(
            "azurite",
            "az_complex_float",
            "({:#x}).polar_form_prec_round_ref(5, 10, {rm_abs}, {rm_arg}) = \
             ({:#x}, {:#x}, {o_abs:?}, {o_arg:?})",
            malachite_float::ComparableComplexFloatRef(
                &ComplexFloat::from_string_base(16, s).unwrap()
            ),
            ComparableFloatRef(&abs),
            ComparableFloatRef(&arg)
        );
        assert!(abs.is_valid());
        assert!(arg.is_valid());
        assert_eq!(ComparableFloatRef(&abs).to_string_base(16), abs_out);
        assert_eq!(ComparableFloatRef(&arg).to_string_base(16), arg_out);
        assert_eq!(o_abs, o_abs_out);
        assert_eq!(o_arg, o_arg_out);
    };
    test(
        "7.0E+268435455+7.0E+268435455i",
        Floor,
        Ceiling,
        "7.cE+268435455",
        "0.c94",
        Less,
        Greater,
    );
    test(
        "7.0E+268435455+7.0E+268435455i",
        Ceiling,
        Floor,
        "Infinity",
        "0.c90",
        Greater,
        Less,
    );
    test(
        "7.0E+268435455+7.0E+268435455i",
        Down,
        Up,
        "7.cE+268435455",
        "0.c94",
        Less,
        Greater,
    );
    test(
        "7.0E+268435455+7.0E+268435455i",
        Up,
        Down,
        "Infinity",
        "0.c90",
        Greater,
        Less,
    );
    test(
        "7.0E+268435455+7.0E+268435455i",
        Nearest,
        Nearest,
        "Infinity",
        "0.c90",
        Greater,
        Less,
    );
    test(
        "-7.0E+268435455-1.0E-268435456i",
        Floor,
        Ceiling,
        "7.0E+268435455",
        "-3.24",
        Less,
        Greater,
    );
    test(
        "-7.0E+268435455-1.0E-268435456i",
        Ceiling,
        Floor,
        "7.4E+268435455",
        "-3.25",
        Greater,
        Less,
    );
    test(
        "-7.0E+268435455-1.0E-268435456i",
        Down,
        Up,
        "7.0E+268435455",
        "-3.25",
        Less,
        Less,
    );
    test(
        "-7.0E+268435455-1.0E-268435456i",
        Up,
        Down,
        "7.4E+268435455",
        "-3.24",
        Greater,
        Greater,
    );
    test(
        "-7.0E+268435455-1.0E-268435456i",
        Nearest,
        Nearest,
        "7.0E+268435455",
        "-3.24",
        Less,
        Greater,
    );
    test(
        "7.0E+268435455-1.0E-268435456i",
        Floor,
        Ceiling,
        "7.0E+268435455",
        "-0.0",
        Less,
        Greater,
    );
    test(
        "7.0E+268435455-1.0E-268435456i",
        Ceiling,
        Floor,
        "7.4E+268435455",
        "-1.000E-268435456",
        Greater,
        Less,
    );
    test(
        "7.0E+268435455-1.0E-268435456i",
        Down,
        Up,
        "7.0E+268435455",
        "-1.000E-268435456",
        Less,
        Less,
    );
    test(
        "7.0E+268435455-1.0E-268435456i",
        Up,
        Down,
        "7.4E+268435455",
        "-0.0",
        Greater,
        Greater,
    );
    test(
        "7.0E+268435455-1.0E-268435456i",
        Nearest,
        Nearest,
        "7.0E+268435455",
        "-0.0",
        Less,
        Greater,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Floor,
        Ceiling,
        "1.6E-268435456",
        "0.c94",
        Less,
        Greater,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Ceiling,
        Floor,
        "1.7E-268435456",
        "0.c90",
        Greater,
        Less,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Down,
        Up,
        "1.6E-268435456",
        "0.c94",
        Less,
        Greater,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Up,
        Down,
        "1.7E-268435456",
        "0.c90",
        Greater,
        Less,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Nearest,
        Nearest,
        "1.7E-268435456",
        "0.c90",
        Greater,
        Less,
    );
}

#[test]
fn test_polar_form() {
    let test = |s, abs_out: &str, arg_out: &str| {
        let x = ComplexFloat::from_str(s).unwrap();
        for (abs, arg) in [x.clone().polar_form(), (&x).polar_form()] {
            assert!(abs.is_valid());
            assert!(arg.is_valid());
            assert_eq!(ComparableFloatRef(&abs).to_string(), abs_out);
            assert_eq!(ComparableFloatRef(&arg).to_string(), arg_out);
        }
    };
    test("0.33333333-2.7182818i", "2.738643289#27", "-1.448779017#27");
    test("Infinity+NaN*i", "Infinity", "NaN");
    test("NaN-Infinity*i", "Infinity", "NaN");
    test("NaN", "NaN", "NaN");
    test("1.0+NaN*i", "NaN", "NaN");
    test("-Infinity+1.0i", "Infinity", "4.0#1");
    test("-Infinity-1.0i", "Infinity", "-4.0#1");
    test("Infinity-1.0i", "Infinity", "-0.0");
    test("Infinity+Infinity*i", "Infinity", "1.0#1");
    test("-Infinity-Infinity*i", "Infinity", "-2.0#1");
    test("-Infinity+Infinity*i", "Infinity", "2.0#1");
    test("2.0-Infinity*i", "Infinity", "-2.0#1");
    test("0.0", "0.0", "0.0");
    test("-0.0", "0.0", "4.0#1");
    test("-0.0i", "0.0", "-0.0");
    test("-0.0-0.0i", "0.0", "-4.0#1");
    test("1.5-0.0i", "1.5#2", "-0.0");
    test("1.5", "1.5#2", "0.0");
    test("-1.5", "1.5#2", "3.0#2");
    test("-1.5-0.0i", "1.5#2", "-3.0#2");
    test("-0.0+1.5i", "1.5#2", "1.5#2");
    test("-1.5i", "1.5#2", "-1.5#2");
    test("-Infinity", "Infinity", "4.0#1");
    test("1.0+1.0i", "1.0#1", "1.0#1");
    test("-1.0+1.0i", "1.0#1", "2.0#1");
}

#[test]
fn polar_form_properties() {
    complex_float_gen().test_properties(|x| {
        let (abs, arg) = (&x).polar_form();
        assert!(abs.is_valid());
        assert!(arg.is_valid());
        let (abs_alt, arg_alt) = x.clone().polar_form();
        assert_eq!(ComparableFloatRef(&abs), ComparableFloatRef(&abs_alt));
        assert_eq!(ComparableFloatRef(&arg), ComparableFloatRef(&arg_alt));
        let (abs_alt, arg_alt, _, _) = x.polar_form_round_ref(Nearest, Nearest);
        assert_eq!(ComparableFloatRef(&abs), ComparableFloatRef(&abs_alt));
        assert_eq!(ComparableFloatRef(&arg), ComparableFloatRef(&arg_alt));
        assert_eq!(ComparableFloatRef(&(&x).abs()), ComparableFloatRef(&abs));
        assert_eq!(ComparableFloatRef(&(&x).arg()), ComparableFloatRef(&arg));
    });
}
