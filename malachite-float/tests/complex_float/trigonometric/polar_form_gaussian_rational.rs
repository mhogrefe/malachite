// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::test_util::generators::{
    gaussian_rational_part_precs_and_rms_gen_var_1, gaussian_rational_part_precs_and_rms_gen_var_2,
    gaussian_rational_part_precs_gen, gaussian_rational_period_part_precs_and_rms_gen,
    gaussian_rational_period_part_precs_gen,
};
use malachite_float::{ComparableFloatRef, ComplexFloat};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_polar_form_gaussian_rational_prec_round() {
    let test = |x: &str,
                prec_abs: u64,
                prec_arg: u64,
                rm_abs,
                rm_arg,
                abs_out: &str,
                arg_out: &str,
                o_abs_out: Ordering,
                o_arg_out: Ordering| {
        let x = GaussianRational::from_str(x).unwrap();
        for (abs, arg, o_abs, o_arg) in [
            ComplexFloat::polar_form_gaussian_rational_prec_round_ref(
                &x, prec_abs, prec_arg, rm_abs, rm_arg,
            ),
            ComplexFloat::polar_form_gaussian_rational_prec_round(
                x, prec_abs, prec_arg, rm_abs, rm_arg,
            ),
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
        "3/5-4i/7", 1, 1, Floor, Ceiling, "0.50#1", "-0.50#1", Less, Greater,
    );
    test(
        "3/5-4i/7", 1, 1, Ceiling, Floor, "1.0#1", "-1.0#1", Greater, Less,
    );
    test("3/5-4i/7", 1, 1, Down, Up, "0.50#1", "-1.0#1", Less, Less);
    test(
        "3/5-4i/7", 1, 1, Up, Down, "1.0#1", "-0.50#1", Greater, Greater,
    );
    test(
        "3/5-4i/7", 1, 1, Nearest, Nearest, "1.0#1", "-1.0#1", Greater, Less,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Floor,
        Ceiling,
        "0.50#1",
        "-0.76101275422472977260717583362052#100",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Ceiling,
        Floor,
        "1.0#1",
        "-0.76101275422472977260717583362131#100",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Down,
        Up,
        "0.50#1",
        "-0.76101275422472977260717583362131#100",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Up,
        Down,
        "1.0#1",
        "-0.76101275422472977260717583362052#100",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Nearest,
        Nearest,
        "1.0#1",
        "-0.76101275422472977260717583362052#100",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Floor,
        Ceiling,
        "0.82857142857142857142857142857123#100",
        "-0.50#1",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Ceiling,
        Floor,
        "0.82857142857142857142857142857201#100",
        "-1.0#1",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Down,
        Up,
        "0.82857142857142857142857142857123#100",
        "-1.0#1",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Up,
        Down,
        "0.82857142857142857142857142857201#100",
        "-0.50#1",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Nearest,
        Nearest,
        "0.82857142857142857142857142857123#100",
        "-1.0#1",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Floor,
        Ceiling,
        "0.82857132#20",
        "-0.76101275422472969#53",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Ceiling,
        Floor,
        "0.82857227#20",
        "-0.76101275422472980#53",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Down,
        Up,
        "0.82857132#20",
        "-0.76101275422472980#53",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Up,
        Down,
        "0.82857227#20",
        "-0.76101275422472969#53",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Nearest,
        Nearest,
        "0.82857132#20",
        "-0.76101275422472980#53",
        Less,
        Less,
    );
    test("0", 10, 5, Nearest, Floor, "0.0", "0.0", Equal, Equal);
    test("0", 10, 5, Ceiling, Nearest, "0.0", "0.0", Equal, Equal);
    test("1", 10, 5, Nearest, Floor, "1.0000#10", "0.0", Equal, Equal);
    test(
        "1",
        10,
        5,
        Ceiling,
        Nearest,
        "1.0000#10",
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-1",
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10",
        "3.12#5",
        Equal,
        Less,
    );
    test(
        "-1",
        10,
        5,
        Ceiling,
        Nearest,
        "1.0000#10",
        "3.12#5",
        Equal,
        Less,
    );
    test(
        "i",
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10",
        "1.56#5",
        Equal,
        Less,
    );
    test(
        "i",
        10,
        5,
        Ceiling,
        Nearest,
        "1.0000#10",
        "1.56#5",
        Equal,
        Less,
    );
    test(
        "-i",
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10",
        "-1.62#5",
        Equal,
        Less,
    );
    test(
        "-i",
        10,
        5,
        Ceiling,
        Nearest,
        "1.0000#10",
        "-1.56#5",
        Equal,
        Greater,
    );
    test("2", 10, 5, Nearest, Floor, "2.0000#10", "0.0", Equal, Equal);
    test(
        "2",
        10,
        5,
        Ceiling,
        Nearest,
        "2.0000#10",
        "0.0",
        Equal,
        Equal,
    );
    test(
        "3/5+4i/5",
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10",
        "0.906#5",
        Equal,
        Less,
    );
    test(
        "3/5+4i/5",
        10,
        5,
        Ceiling,
        Nearest,
        "1.0000#10",
        "0.938#5",
        Equal,
        Greater,
    );
    test(
        "-3/4+i",
        10,
        5,
        Nearest,
        Floor,
        "1.2500#10",
        "2.12#5",
        Equal,
        Less,
    );
    test(
        "-3/4+i",
        10,
        5,
        Ceiling,
        Nearest,
        "1.2500#10",
        "2.25#5",
        Equal,
        Greater,
    );
    test(
        "-3/4-i",
        10,
        5,
        Nearest,
        Floor,
        "1.2500#10",
        "-2.25#5",
        Equal,
        Less,
    );
    test(
        "-3/4-i",
        10,
        5,
        Ceiling,
        Nearest,
        "1.2500#10",
        "-2.25#5",
        Equal,
        Less,
    );
    test(
        "4/9",
        10,
        5,
        Nearest,
        Floor,
        "0.44434#10",
        "0.0",
        Less,
        Equal,
    );
    test(
        "4/9",
        10,
        5,
        Ceiling,
        Nearest,
        "0.44482#10",
        "0.0",
        Greater,
        Equal,
    );
    test(
        "-4/9",
        10,
        5,
        Nearest,
        Floor,
        "0.44434#10",
        "3.12#5",
        Less,
        Less,
    );
    test(
        "-4/9",
        10,
        5,
        Ceiling,
        Nearest,
        "0.44482#10",
        "3.12#5",
        Greater,
        Less,
    );
    test(
        "-4i/9",
        10,
        5,
        Nearest,
        Floor,
        "0.44434#10",
        "-1.62#5",
        Less,
        Less,
    );
    test(
        "-4i/9",
        10,
        5,
        Ceiling,
        Nearest,
        "0.44482#10",
        "-1.56#5",
        Greater,
        Greater,
    );
    test(
        "1/3",
        10,
        5,
        Nearest,
        Floor,
        "0.33350#10",
        "0.0",
        Greater,
        Equal,
    );
    test(
        "1/3",
        10,
        5,
        Ceiling,
        Nearest,
        "0.33350#10",
        "0.0",
        Greater,
        Equal,
    );
    test(
        "-1/3",
        10,
        5,
        Nearest,
        Floor,
        "0.33350#10",
        "3.12#5",
        Greater,
        Less,
    );
    test(
        "-1/3",
        10,
        5,
        Ceiling,
        Nearest,
        "0.33350#10",
        "3.12#5",
        Greater,
        Less,
    );
    test(
        "2i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.66699#10",
        "1.56#5",
        Greater,
        Less,
    );
    test(
        "2i/3",
        10,
        5,
        Ceiling,
        Nearest,
        "0.66699#10",
        "1.56#5",
        Greater,
        Less,
    );
    test(
        "-1/3+i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.47119#10",
        "2.25#5",
        Less,
        Less,
    );
    test(
        "-1/3+i/3",
        10,
        5,
        Ceiling,
        Nearest,
        "0.47168#10",
        "2.38#5",
        Greater,
        Greater,
    );
    test(
        "-1/3-i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.47119#10",
        "-2.38#5",
        Less,
        Less,
    );
    test(
        "-1/3-i/3",
        10,
        5,
        Ceiling,
        Nearest,
        "0.47168#10",
        "-2.38#5",
        Greater,
        Less,
    );
    test(
        "100/3-1000i/7",
        10,
        5,
        Nearest,
        Floor,
        "146.75#10",
        "-1.38#5",
        Greater,
        Less,
    );
    test(
        "100/3-1000i/7",
        10,
        5,
        Ceiling,
        Nearest,
        "146.75#10",
        "-1.31#5",
        Greater,
        Greater,
    );
    test(
        "1/10000000000000000000000000000000000000000-i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.33350#10",
        "-1.62#5",
        Greater,
        Less,
    );
    test(
        "1/10000000000000000000000000000000000000000-i/3",
        10,
        5,
        Ceiling,
        Nearest,
        "0.33350#10",
        "-1.56#5",
        Greater,
        Greater,
    );
    test(
        "-1/3+i/10000000000000000000000000000000000000000",
        10,
        5,
        Nearest,
        Floor,
        "0.33350#10",
        "3.12#5",
        Greater,
        Less,
    );
    test(
        "-1/3+i/10000000000000000000000000000000000000000",
        10,
        5,
        Ceiling,
        Nearest,
        "0.33350#10",
        "3.12#5",
        Greater,
        Less,
    );
    test(
        "3/5+4i/5",
        1,
        20,
        Exact,
        Nearest,
        "1.0#1",
        "0.92729568#20",
        Equal,
        Greater,
    );
}

#[test]
fn test_polar_form_gaussian_rational_prec() {
    let test = |x: &str,
                prec_abs: u64,
                prec_arg: u64,
                abs_out: &str,
                arg_out: &str,
                o_abs_out: Ordering,
                o_arg_out: Ordering| {
        let x = GaussianRational::from_str(x).unwrap();
        for (abs, arg, o_abs, o_arg) in [
            ComplexFloat::polar_form_gaussian_rational_prec_ref(&x, prec_abs, prec_arg),
            ComplexFloat::polar_form_gaussian_rational_prec(x, prec_abs, prec_arg),
        ] {
            assert!(abs.is_valid());
            assert!(arg.is_valid());
            assert_eq!(ComparableFloatRef(&abs).to_string(), abs_out);
            assert_eq!(ComparableFloatRef(&arg).to_string(), arg_out);
            assert_eq!(o_abs, o_abs_out);
            assert_eq!(o_arg, o_arg_out);
        }
    };
    test("3/5-4i/7", 1, 1, "1.0#1", "-1.0#1", Greater, Less);
    test(
        "3/5-4i/7",
        1,
        100,
        "1.0#1",
        "-0.76101275422472977260717583362052#100",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        "0.82857142857142857142857142857123#100",
        "-1.0#1",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        "0.82857132#20",
        "-0.76101275422472980#53",
        Less,
        Less,
    );
    test("0", 10, 5, "0.0", "0.0", Equal, Equal);
    test("1", 10, 5, "1.0000#10", "0.0", Equal, Equal);
    test("-1", 10, 5, "1.0000#10", "3.12#5", Equal, Less);
    test("i", 10, 5, "1.0000#10", "1.56#5", Equal, Less);
    test("-i", 10, 5, "1.0000#10", "-1.56#5", Equal, Greater);
    test("2", 10, 5, "2.0000#10", "0.0", Equal, Equal);
    test("3/5+4i/5", 10, 5, "1.0000#10", "0.938#5", Equal, Greater);
    test("-3/4+i", 10, 5, "1.2500#10", "2.25#5", Equal, Greater);
    test("-3/4-i", 10, 5, "1.2500#10", "-2.25#5", Equal, Less);
    test("4/9", 10, 5, "0.44434#10", "0.0", Less, Equal);
    test("-4/9", 10, 5, "0.44434#10", "3.12#5", Less, Less);
    test("-4i/9", 10, 5, "0.44434#10", "-1.56#5", Less, Greater);
    test("1/3", 10, 5, "0.33350#10", "0.0", Greater, Equal);
    test("-1/3", 10, 5, "0.33350#10", "3.12#5", Greater, Less);
    test("2i/3", 10, 5, "0.66699#10", "1.56#5", Greater, Less);
    test("-1/3+i/3", 10, 5, "0.47119#10", "2.38#5", Less, Greater);
    test("-1/3-i/3", 10, 5, "0.47119#10", "-2.38#5", Less, Less);
    test(
        "100/3-1000i/7",
        10,
        5,
        "146.75#10",
        "-1.31#5",
        Greater,
        Greater,
    );
    test(
        "1/10000000000000000000000000000000000000000-i/3",
        10,
        5,
        "0.33350#10",
        "-1.56#5",
        Greater,
        Greater,
    );
    test(
        "-1/3+i/10000000000000000000000000000000000000000",
        10,
        5,
        "0.33350#10",
        "3.12#5",
        Greater,
        Less,
    );
}

#[test]
fn test_polar_form_with_period_gaussian_rational_prec_round() {
    let test = |x: &str,
                u: u64,
                prec_abs: u64,
                prec_arg: u64,
                rm_abs,
                rm_arg,
                abs_out: &str,
                arg_out: &str,
                o_abs_out: Ordering,
                o_arg_out: Ordering| {
        let x = GaussianRational::from_str(x).unwrap();
        for (abs, arg, o_abs, o_arg) in [
            ComplexFloat::polar_form_with_period_gaussian_rational_prec_round_ref(
                &x, u, prec_abs, prec_arg, rm_abs, rm_arg,
            ),
            ComplexFloat::polar_form_with_period_gaussian_rational_prec_round(
                x, u, prec_abs, prec_arg, rm_abs, rm_arg,
            ),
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
        "3/5-4i/7", 360, 1, 1, Floor, Ceiling, "0.50#1", "-32.0#1", Less, Greater,
    );
    test(
        "3/5-4i/7", 360, 1, 1, Ceiling, Floor, "1.0#1", "-64.0#1", Greater, Less,
    );
    test(
        "3/5-4i/7", 360, 1, 1, Down, Up, "0.50#1", "-64.0#1", Less, Less,
    );
    test(
        "3/5-4i/7", 360, 1, 1, Up, Down, "1.0#1", "-32.0#1", Greater, Greater,
    );
    test(
        "3/5-4i/7", 360, 1, 1, Nearest, Nearest, "1.0#1", "-32.0#1", Greater, Greater,
    );
    test(
        "3/5-4i/7",
        360,
        1,
        100,
        Floor,
        Ceiling,
        "0.50#1",
        "-43.602818972703623540489732173876#100",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        360,
        1,
        100,
        Ceiling,
        Floor,
        "1.0#1",
        "-43.602818972703623540489732173926#100",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        360,
        1,
        100,
        Down,
        Up,
        "0.50#1",
        "-43.602818972703623540489732173926#100",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        360,
        1,
        100,
        Up,
        Down,
        "1.0#1",
        "-43.602818972703623540489732173876#100",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        360,
        1,
        100,
        Nearest,
        Nearest,
        "1.0#1",
        "-43.602818972703623540489732173876#100",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        360,
        100,
        1,
        Floor,
        Ceiling,
        "0.82857142857142857142857142857123#100",
        "-32.0#1",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        360,
        100,
        1,
        Ceiling,
        Floor,
        "0.82857142857142857142857142857201#100",
        "-64.0#1",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        360,
        100,
        1,
        Down,
        Up,
        "0.82857142857142857142857142857123#100",
        "-64.0#1",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        360,
        100,
        1,
        Up,
        Down,
        "0.82857142857142857142857142857201#100",
        "-32.0#1",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        360,
        100,
        1,
        Nearest,
        Nearest,
        "0.82857142857142857142857142857123#100",
        "-32.0#1",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        360,
        20,
        53,
        Floor,
        Ceiling,
        "0.82857132#20",
        "-43.602818972703624#53",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        360,
        20,
        53,
        Ceiling,
        Floor,
        "0.82857227#20",
        "-43.602818972703631#53",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        360,
        20,
        53,
        Down,
        Up,
        "0.82857132#20",
        "-43.602818972703631#53",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        360,
        20,
        53,
        Up,
        Down,
        "0.82857227#20",
        "-43.602818972703624#53",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        360,
        20,
        53,
        Nearest,
        Nearest,
        "0.82857132#20",
        "-43.602818972703624#53",
        Less,
        Greater,
    );
    test("0", 360, 10, 5, Nearest, Floor, "0.0", "0.0", Equal, Equal);
    test(
        "0", 360, 10, 5, Ceiling, Nearest, "0.0", "0.0", Equal, Equal,
    );
    test(
        "1",
        360,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10",
        "0.0",
        Equal,
        Equal,
    );
    test(
        "1",
        360,
        10,
        5,
        Ceiling,
        Nearest,
        "1.0000#10",
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-1",
        360,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10",
        "176.0#5",
        Equal,
        Less,
    );
    test(
        "-1",
        360,
        10,
        5,
        Ceiling,
        Nearest,
        "1.0000#10",
        "176.0#5",
        Equal,
        Less,
    );
    test(
        "i",
        360,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10",
        "88.0#5",
        Equal,
        Less,
    );
    test(
        "i",
        360,
        10,
        5,
        Ceiling,
        Nearest,
        "1.0000#10",
        "88.0#5",
        Equal,
        Less,
    );
    test(
        "-i",
        360,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10",
        "-92.0#5",
        Equal,
        Less,
    );
    test(
        "-i",
        360,
        10,
        5,
        Ceiling,
        Nearest,
        "1.0000#10",
        "-88.0#5",
        Equal,
        Greater,
    );
    test(
        "2",
        360,
        10,
        5,
        Nearest,
        Floor,
        "2.0000#10",
        "0.0",
        Equal,
        Equal,
    );
    test(
        "2",
        360,
        10,
        5,
        Ceiling,
        Nearest,
        "2.0000#10",
        "0.0",
        Equal,
        Equal,
    );
    test(
        "3/5+4i/5",
        360,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10",
        "52.0#5",
        Equal,
        Less,
    );
    test(
        "3/5+4i/5",
        360,
        10,
        5,
        Ceiling,
        Nearest,
        "1.0000#10",
        "54.0#5",
        Equal,
        Greater,
    );
    test(
        "-3/4+i",
        360,
        10,
        5,
        Nearest,
        Floor,
        "1.2500#10",
        "124.0#5",
        Equal,
        Less,
    );
    test(
        "-3/4+i",
        360,
        10,
        5,
        Ceiling,
        Nearest,
        "1.2500#10",
        "128.0#5",
        Equal,
        Greater,
    );
    test(
        "-3/4-i",
        360,
        10,
        5,
        Nearest,
        Floor,
        "1.2500#10",
        "-128.0#5",
        Equal,
        Less,
    );
    test(
        "-3/4-i",
        360,
        10,
        5,
        Ceiling,
        Nearest,
        "1.2500#10",
        "-128.0#5",
        Equal,
        Less,
    );
    test(
        "4/9",
        360,
        10,
        5,
        Nearest,
        Floor,
        "0.44434#10",
        "0.0",
        Less,
        Equal,
    );
    test(
        "4/9",
        360,
        10,
        5,
        Ceiling,
        Nearest,
        "0.44482#10",
        "0.0",
        Greater,
        Equal,
    );
    test(
        "-4/9",
        360,
        10,
        5,
        Nearest,
        Floor,
        "0.44434#10",
        "176.0#5",
        Less,
        Less,
    );
    test(
        "-4/9",
        360,
        10,
        5,
        Ceiling,
        Nearest,
        "0.44482#10",
        "176.0#5",
        Greater,
        Less,
    );
    test(
        "-4i/9",
        360,
        10,
        5,
        Nearest,
        Floor,
        "0.44434#10",
        "-92.0#5",
        Less,
        Less,
    );
    test(
        "-4i/9",
        360,
        10,
        5,
        Ceiling,
        Nearest,
        "0.44482#10",
        "-88.0#5",
        Greater,
        Greater,
    );
    test(
        "1/3",
        360,
        10,
        5,
        Nearest,
        Floor,
        "0.33350#10",
        "0.0",
        Greater,
        Equal,
    );
    test(
        "1/3",
        360,
        10,
        5,
        Ceiling,
        Nearest,
        "0.33350#10",
        "0.0",
        Greater,
        Equal,
    );
    test(
        "-1/3",
        360,
        10,
        5,
        Nearest,
        Floor,
        "0.33350#10",
        "176.0#5",
        Greater,
        Less,
    );
    test(
        "-1/3",
        360,
        10,
        5,
        Ceiling,
        Nearest,
        "0.33350#10",
        "176.0#5",
        Greater,
        Less,
    );
    test(
        "2i/3",
        360,
        10,
        5,
        Nearest,
        Floor,
        "0.66699#10",
        "88.0#5",
        Greater,
        Less,
    );
    test(
        "2i/3",
        360,
        10,
        5,
        Ceiling,
        Nearest,
        "0.66699#10",
        "88.0#5",
        Greater,
        Less,
    );
    test(
        "-1/3+i/3",
        360,
        10,
        5,
        Nearest,
        Floor,
        "0.47119#10",
        "128.0#5",
        Less,
        Less,
    );
    test(
        "-1/3+i/3",
        360,
        10,
        5,
        Ceiling,
        Nearest,
        "0.47168#10",
        "136.0#5",
        Greater,
        Greater,
    );
    test(
        "-1/3-i/3",
        360,
        10,
        5,
        Nearest,
        Floor,
        "0.47119#10",
        "-136.0#5",
        Less,
        Less,
    );
    test(
        "-1/3-i/3",
        360,
        10,
        5,
        Ceiling,
        Nearest,
        "0.47168#10",
        "-136.0#5",
        Greater,
        Less,
    );
    test(
        "100/3-1000i/7",
        360,
        10,
        5,
        Nearest,
        Floor,
        "146.75#10",
        "-80.0#5",
        Greater,
        Less,
    );
    test(
        "100/3-1000i/7",
        360,
        10,
        5,
        Ceiling,
        Nearest,
        "146.75#10",
        "-76.0#5",
        Greater,
        Greater,
    );
    test(
        "1/10000000000000000000000000000000000000000-i/3",
        360,
        10,
        5,
        Nearest,
        Floor,
        "0.33350#10",
        "-92.0#5",
        Greater,
        Less,
    );
    test(
        "1/10000000000000000000000000000000000000000-i/3",
        360,
        10,
        5,
        Ceiling,
        Nearest,
        "0.33350#10",
        "-88.0#5",
        Greater,
        Greater,
    );
    test(
        "-1/3+i/10000000000000000000000000000000000000000",
        360,
        10,
        5,
        Nearest,
        Floor,
        "0.33350#10",
        "176.0#5",
        Greater,
        Less,
    );
    test(
        "-1/3+i/10000000000000000000000000000000000000000",
        360,
        10,
        5,
        Ceiling,
        Nearest,
        "0.33350#10",
        "176.0#5",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        0,
        10,
        5,
        Nearest,
        Floor,
        "0.82812#10",
        "-0.0",
        Less,
        Equal,
    );
    test("0", 0, 10, 5, Nearest, Floor, "0.0", "0.0", Equal, Equal);
    test(
        "3/5-4i/7",
        1,
        10,
        5,
        Nearest,
        Floor,
        "0.82812#10",
        "-0.125#5",
        Less,
        Less,
    );
    test("0", 1, 10, 5, Nearest, Floor, "0.0", "0.0", Equal, Equal);
    test(
        "3/5-4i/7",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.82812#10",
        "-0.375#5",
        Less,
        Less,
    );
    test("0", 3, 10, 5, Nearest, Floor, "0.0", "0.0", Equal, Equal);
    test(
        "3/5-4i/7",
        18446744073709551615,
        10,
        5,
        Nearest,
        Floor,
        "0.82812#10",
        "-2.31e18#5",
        Less,
        Less,
    );
    test(
        "0",
        18446744073709551615,
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-1/3+i/3",
        360,
        20,
        8,
        Nearest,
        Exact,
        "0.47140455#20",
        "135.0#8",
        Greater,
        Equal,
    );
}

#[test]
fn test_polar_form_with_period_gaussian_rational_prec() {
    let test = |x: &str,
                u: u64,
                prec_abs: u64,
                prec_arg: u64,
                abs_out: &str,
                arg_out: &str,
                o_abs_out: Ordering,
                o_arg_out: Ordering| {
        let x = GaussianRational::from_str(x).unwrap();
        for (abs, arg, o_abs, o_arg) in [
            ComplexFloat::polar_form_with_period_gaussian_rational_prec_ref(
                &x, u, prec_abs, prec_arg,
            ),
            ComplexFloat::polar_form_with_period_gaussian_rational_prec(x, u, prec_abs, prec_arg),
        ] {
            assert!(abs.is_valid());
            assert!(arg.is_valid());
            assert_eq!(ComparableFloatRef(&abs).to_string(), abs_out);
            assert_eq!(ComparableFloatRef(&arg).to_string(), arg_out);
            assert_eq!(o_abs, o_abs_out);
            assert_eq!(o_arg, o_arg_out);
        }
    };
    test("3/5-4i/7", 360, 1, 1, "1.0#1", "-32.0#1", Greater, Greater);
    test(
        "3/5-4i/7",
        360,
        1,
        100,
        "1.0#1",
        "-43.602818972703623540489732173876#100",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        360,
        100,
        1,
        "0.82857142857142857142857142857123#100",
        "-32.0#1",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        360,
        20,
        53,
        "0.82857132#20",
        "-43.602818972703624#53",
        Less,
        Greater,
    );
    test("0", 360, 10, 5, "0.0", "0.0", Equal, Equal);
    test("1", 360, 10, 5, "1.0000#10", "0.0", Equal, Equal);
    test("-1", 360, 10, 5, "1.0000#10", "176.0#5", Equal, Less);
    test("i", 360, 10, 5, "1.0000#10", "88.0#5", Equal, Less);
    test("-i", 360, 10, 5, "1.0000#10", "-88.0#5", Equal, Greater);
    test("2", 360, 10, 5, "2.0000#10", "0.0", Equal, Equal);
    test(
        "3/5+4i/5",
        360,
        10,
        5,
        "1.0000#10",
        "54.0#5",
        Equal,
        Greater,
    );
    test("-3/4+i", 360, 10, 5, "1.2500#10", "128.0#5", Equal, Greater);
    test("-3/4-i", 360, 10, 5, "1.2500#10", "-128.0#5", Equal, Less);
    test("4/9", 360, 10, 5, "0.44434#10", "0.0", Less, Equal);
    test("-4/9", 360, 10, 5, "0.44434#10", "176.0#5", Less, Less);
    test("-4i/9", 360, 10, 5, "0.44434#10", "-88.0#5", Less, Greater);
    test("1/3", 360, 10, 5, "0.33350#10", "0.0", Greater, Equal);
    test("-1/3", 360, 10, 5, "0.33350#10", "176.0#5", Greater, Less);
    test("2i/3", 360, 10, 5, "0.66699#10", "88.0#5", Greater, Less);
    test(
        "-1/3+i/3",
        360,
        10,
        5,
        "0.47119#10",
        "136.0#5",
        Less,
        Greater,
    );
    test("-1/3-i/3", 360, 10, 5, "0.47119#10", "-136.0#5", Less, Less);
    test(
        "100/3-1000i/7",
        360,
        10,
        5,
        "146.75#10",
        "-76.0#5",
        Greater,
        Greater,
    );
    test(
        "1/10000000000000000000000000000000000000000-i/3",
        360,
        10,
        5,
        "0.33350#10",
        "-88.0#5",
        Greater,
        Greater,
    );
    test(
        "-1/3+i/10000000000000000000000000000000000000000",
        360,
        10,
        5,
        "0.33350#10",
        "176.0#5",
        Greater,
        Less,
    );
    test("3/5-4i/7", 0, 10, 5, "0.82812#10", "-0.0", Less, Equal);
    test("0", 0, 10, 5, "0.0", "0.0", Equal, Equal);
    test(
        "3/5-4i/7",
        1,
        10,
        5,
        "0.82812#10",
        "-0.121#5",
        Less,
        Greater,
    );
    test("0", 1, 10, 5, "0.0", "0.0", Equal, Equal);
    test(
        "3/5-4i/7",
        3,
        10,
        5,
        "0.82812#10",
        "-0.359#5",
        Less,
        Greater,
    );
    test("0", 3, 10, 5, "0.0", "0.0", Equal, Equal);
    test(
        "3/5-4i/7",
        18446744073709551615,
        10,
        5,
        "0.82812#10",
        "-2.23e18#5",
        Less,
        Greater,
    );
    test("0", 18446744073709551615, 10, 5, "0.0", "0.0", Equal, Equal);
}

#[test]
fn test_polar_form_pi_gaussian_rational_prec_round() {
    let test = |x: &str,
                prec_abs: u64,
                prec_arg: u64,
                rm_abs,
                rm_arg,
                abs_out: &str,
                arg_out: &str,
                o_abs_out: Ordering,
                o_arg_out: Ordering| {
        let x = GaussianRational::from_str(x).unwrap();
        for (abs, arg, o_abs, o_arg) in [
            ComplexFloat::polar_form_pi_gaussian_rational_prec_round_ref(
                &x, prec_abs, prec_arg, rm_abs, rm_arg,
            ),
            ComplexFloat::polar_form_pi_gaussian_rational_prec_round(
                x, prec_abs, prec_arg, rm_abs, rm_arg,
            ),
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
        "3/5-4i/7", 1, 1, Floor, Ceiling, "0.50#1", "-0.12#1", Less, Greater,
    );
    test(
        "3/5-4i/7", 1, 1, Ceiling, Floor, "1.0#1", "-0.25#1", Greater, Less,
    );
    test("3/5-4i/7", 1, 1, Down, Up, "0.50#1", "-0.25#1", Less, Less);
    test(
        "3/5-4i/7", 1, 1, Up, Down, "1.0#1", "-0.12#1", Greater, Greater,
    );
    test(
        "3/5-4i/7", 1, 1, Nearest, Nearest, "1.0#1", "-0.25#1", Greater, Less,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Floor,
        Ceiling,
        "0.50#1",
        "-0.24223788318168679744716517874380#100",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Ceiling,
        Floor,
        "1.0#1",
        "-0.24223788318168679744716517874400#100",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Down,
        Up,
        "0.50#1",
        "-0.24223788318168679744716517874400#100",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Up,
        Down,
        "1.0#1",
        "-0.24223788318168679744716517874380#100",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Nearest,
        Nearest,
        "1.0#1",
        "-0.24223788318168679744716517874380#100",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Floor,
        Ceiling,
        "0.82857142857142857142857142857123#100",
        "-0.12#1",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Ceiling,
        Floor,
        "0.82857142857142857142857142857201#100",
        "-0.25#1",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Down,
        Up,
        "0.82857142857142857142857142857123#100",
        "-0.25#1",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Up,
        Down,
        "0.82857142857142857142857142857201#100",
        "-0.12#1",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Nearest,
        Nearest,
        "0.82857142857142857142857142857123#100",
        "-0.25#1",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Floor,
        Ceiling,
        "0.82857132#20",
        "-0.24223788318168679#53",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Ceiling,
        Floor,
        "0.82857227#20",
        "-0.24223788318168682#53",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Down,
        Up,
        "0.82857132#20",
        "-0.24223788318168682#53",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Up,
        Down,
        "0.82857227#20",
        "-0.24223788318168679#53",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Nearest,
        Nearest,
        "0.82857132#20",
        "-0.24223788318168679#53",
        Less,
        Greater,
    );
    test("0", 10, 5, Nearest, Floor, "0.0", "0.0", Equal, Equal);
    test("0", 10, 5, Ceiling, Nearest, "0.0", "0.0", Equal, Equal);
    test("1", 10, 5, Nearest, Floor, "1.0000#10", "0.0", Equal, Equal);
    test(
        "1",
        10,
        5,
        Ceiling,
        Nearest,
        "1.0000#10",
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-1",
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10",
        "1.00#5",
        Equal,
        Equal,
    );
    test(
        "-1",
        10,
        5,
        Ceiling,
        Nearest,
        "1.0000#10",
        "1.00#5",
        Equal,
        Equal,
    );
    test(
        "i",
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10",
        "0.500#5",
        Equal,
        Equal,
    );
    test(
        "i",
        10,
        5,
        Ceiling,
        Nearest,
        "1.0000#10",
        "0.500#5",
        Equal,
        Equal,
    );
    test(
        "-i",
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10",
        "-0.500#5",
        Equal,
        Equal,
    );
    test(
        "-i",
        10,
        5,
        Ceiling,
        Nearest,
        "1.0000#10",
        "-0.500#5",
        Equal,
        Equal,
    );
    test("2", 10, 5, Nearest, Floor, "2.0000#10", "0.0", Equal, Equal);
    test(
        "2",
        10,
        5,
        Ceiling,
        Nearest,
        "2.0000#10",
        "0.0",
        Equal,
        Equal,
    );
    test(
        "3/5+4i/5",
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10",
        "0.281#5",
        Equal,
        Less,
    );
    test(
        "3/5+4i/5",
        10,
        5,
        Ceiling,
        Nearest,
        "1.0000#10",
        "0.297#5",
        Equal,
        Greater,
    );
    test(
        "-3/4+i",
        10,
        5,
        Nearest,
        Floor,
        "1.2500#10",
        "0.688#5",
        Equal,
        Less,
    );
    test(
        "-3/4+i",
        10,
        5,
        Ceiling,
        Nearest,
        "1.2500#10",
        "0.719#5",
        Equal,
        Greater,
    );
    test(
        "-3/4-i",
        10,
        5,
        Nearest,
        Floor,
        "1.2500#10",
        "-0.719#5",
        Equal,
        Less,
    );
    test(
        "-3/4-i",
        10,
        5,
        Ceiling,
        Nearest,
        "1.2500#10",
        "-0.719#5",
        Equal,
        Less,
    );
    test(
        "4/9",
        10,
        5,
        Nearest,
        Floor,
        "0.44434#10",
        "0.0",
        Less,
        Equal,
    );
    test(
        "4/9",
        10,
        5,
        Ceiling,
        Nearest,
        "0.44482#10",
        "0.0",
        Greater,
        Equal,
    );
    test(
        "-4/9",
        10,
        5,
        Nearest,
        Floor,
        "0.44434#10",
        "1.00#5",
        Less,
        Equal,
    );
    test(
        "-4/9",
        10,
        5,
        Ceiling,
        Nearest,
        "0.44482#10",
        "1.00#5",
        Greater,
        Equal,
    );
    test(
        "-4i/9",
        10,
        5,
        Nearest,
        Floor,
        "0.44434#10",
        "-0.500#5",
        Less,
        Equal,
    );
    test(
        "-4i/9",
        10,
        5,
        Ceiling,
        Nearest,
        "0.44482#10",
        "-0.500#5",
        Greater,
        Equal,
    );
    test(
        "1/3",
        10,
        5,
        Nearest,
        Floor,
        "0.33350#10",
        "0.0",
        Greater,
        Equal,
    );
    test(
        "1/3",
        10,
        5,
        Ceiling,
        Nearest,
        "0.33350#10",
        "0.0",
        Greater,
        Equal,
    );
    test(
        "-1/3",
        10,
        5,
        Nearest,
        Floor,
        "0.33350#10",
        "1.00#5",
        Greater,
        Equal,
    );
    test(
        "-1/3",
        10,
        5,
        Ceiling,
        Nearest,
        "0.33350#10",
        "1.00#5",
        Greater,
        Equal,
    );
    test(
        "2i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.66699#10",
        "0.500#5",
        Greater,
        Equal,
    );
    test(
        "2i/3",
        10,
        5,
        Ceiling,
        Nearest,
        "0.66699#10",
        "0.500#5",
        Greater,
        Equal,
    );
    test(
        "-1/3+i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.47119#10",
        "0.750#5",
        Less,
        Equal,
    );
    test(
        "-1/3+i/3",
        10,
        5,
        Ceiling,
        Nearest,
        "0.47168#10",
        "0.750#5",
        Greater,
        Equal,
    );
    test(
        "-1/3-i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.47119#10",
        "-0.750#5",
        Less,
        Equal,
    );
    test(
        "-1/3-i/3",
        10,
        5,
        Ceiling,
        Nearest,
        "0.47168#10",
        "-0.750#5",
        Greater,
        Equal,
    );
    test(
        "100/3-1000i/7",
        10,
        5,
        Nearest,
        Floor,
        "146.75#10",
        "-0.438#5",
        Greater,
        Less,
    );
    test(
        "100/3-1000i/7",
        10,
        5,
        Ceiling,
        Nearest,
        "146.75#10",
        "-0.422#5",
        Greater,
        Greater,
    );
    test(
        "1/10000000000000000000000000000000000000000-i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.33350#10",
        "-0.500#5",
        Greater,
        Less,
    );
    test(
        "1/10000000000000000000000000000000000000000-i/3",
        10,
        5,
        Ceiling,
        Nearest,
        "0.33350#10",
        "-0.500#5",
        Greater,
        Less,
    );
    test(
        "-1/3+i/10000000000000000000000000000000000000000",
        10,
        5,
        Nearest,
        Floor,
        "0.33350#10",
        "0.969#5",
        Greater,
        Less,
    );
    test(
        "-1/3+i/10000000000000000000000000000000000000000",
        10,
        5,
        Ceiling,
        Nearest,
        "0.33350#10",
        "1.00#5",
        Greater,
        Greater,
    );
    test(
        "-1/3+i/3",
        20,
        2,
        Nearest,
        Exact,
        "0.47140455#20",
        "0.75#2",
        Greater,
        Equal,
    );
}

#[test]
fn test_polar_form_pi_gaussian_rational_prec() {
    let test = |x: &str,
                prec_abs: u64,
                prec_arg: u64,
                abs_out: &str,
                arg_out: &str,
                o_abs_out: Ordering,
                o_arg_out: Ordering| {
        let x = GaussianRational::from_str(x).unwrap();
        for (abs, arg, o_abs, o_arg) in [
            ComplexFloat::polar_form_pi_gaussian_rational_prec_ref(&x, prec_abs, prec_arg),
            ComplexFloat::polar_form_pi_gaussian_rational_prec(x, prec_abs, prec_arg),
        ] {
            assert!(abs.is_valid());
            assert!(arg.is_valid());
            assert_eq!(ComparableFloatRef(&abs).to_string(), abs_out);
            assert_eq!(ComparableFloatRef(&arg).to_string(), arg_out);
            assert_eq!(o_abs, o_abs_out);
            assert_eq!(o_arg, o_arg_out);
        }
    };
    test("3/5-4i/7", 1, 1, "1.0#1", "-0.25#1", Greater, Less);
    test(
        "3/5-4i/7",
        1,
        100,
        "1.0#1",
        "-0.24223788318168679744716517874380#100",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        "0.82857142857142857142857142857123#100",
        "-0.25#1",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        "0.82857132#20",
        "-0.24223788318168679#53",
        Less,
        Greater,
    );
    test("0", 10, 5, "0.0", "0.0", Equal, Equal);
    test("1", 10, 5, "1.0000#10", "0.0", Equal, Equal);
    test("-1", 10, 5, "1.0000#10", "1.00#5", Equal, Equal);
    test("i", 10, 5, "1.0000#10", "0.500#5", Equal, Equal);
    test("-i", 10, 5, "1.0000#10", "-0.500#5", Equal, Equal);
    test("2", 10, 5, "2.0000#10", "0.0", Equal, Equal);
    test("3/5+4i/5", 10, 5, "1.0000#10", "0.297#5", Equal, Greater);
    test("-3/4+i", 10, 5, "1.2500#10", "0.719#5", Equal, Greater);
    test("-3/4-i", 10, 5, "1.2500#10", "-0.719#5", Equal, Less);
    test("4/9", 10, 5, "0.44434#10", "0.0", Less, Equal);
    test("-4/9", 10, 5, "0.44434#10", "1.00#5", Less, Equal);
    test("-4i/9", 10, 5, "0.44434#10", "-0.500#5", Less, Equal);
    test("1/3", 10, 5, "0.33350#10", "0.0", Greater, Equal);
    test("-1/3", 10, 5, "0.33350#10", "1.00#5", Greater, Equal);
    test("2i/3", 10, 5, "0.66699#10", "0.500#5", Greater, Equal);
    test("-1/3+i/3", 10, 5, "0.47119#10", "0.750#5", Less, Equal);
    test("-1/3-i/3", 10, 5, "0.47119#10", "-0.750#5", Less, Equal);
    test(
        "100/3-1000i/7",
        10,
        5,
        "146.75#10",
        "-0.422#5",
        Greater,
        Greater,
    );
    test(
        "1/10000000000000000000000000000000000000000-i/3",
        10,
        5,
        "0.33350#10",
        "-0.500#5",
        Greater,
        Less,
    );
    test(
        "-1/3+i/10000000000000000000000000000000000000000",
        10,
        5,
        "0.33350#10",
        "1.00#5",
        Greater,
        Greater,
    );
}

#[test]
#[should_panic]
fn polar_form_gaussian_rational_prec_round_fail_1() {
    ComplexFloat::polar_form_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn polar_form_gaussian_rational_prec_round_ref_fail_1() {
    ComplexFloat::polar_form_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn polar_form_gaussian_rational_prec_round_fail_2() {
    ComplexFloat::polar_form_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn polar_form_gaussian_rational_prec_round_ref_fail_2() {
    ComplexFloat::polar_form_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn polar_form_gaussian_rational_prec_round_fail_3() {
    ComplexFloat::polar_form_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn polar_form_gaussian_rational_prec_round_ref_fail_3() {
    ComplexFloat::polar_form_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn polar_form_gaussian_rational_prec_round_fail_4() {
    ComplexFloat::polar_form_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn polar_form_gaussian_rational_prec_round_ref_fail_4() {
    ComplexFloat::polar_form_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn polar_form_gaussian_rational_prec_fail_1() {
    ComplexFloat::polar_form_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn polar_form_gaussian_rational_prec_ref_fail_1() {
    ComplexFloat::polar_form_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn polar_form_gaussian_rational_prec_fail_2() {
    ComplexFloat::polar_form_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
    );
}

#[test]
#[should_panic]
fn polar_form_gaussian_rational_prec_ref_fail_2() {
    ComplexFloat::polar_form_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
    );
}

#[test]
#[should_panic]
fn polar_form_with_period_gaussian_rational_prec_round_fail_1() {
    ComplexFloat::polar_form_with_period_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        360,
        0,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn polar_form_with_period_gaussian_rational_prec_round_ref_fail_1() {
    ComplexFloat::polar_form_with_period_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        360,
        0,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn polar_form_with_period_gaussian_rational_prec_round_fail_2() {
    ComplexFloat::polar_form_with_period_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        360,
        10,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn polar_form_with_period_gaussian_rational_prec_round_ref_fail_2() {
    ComplexFloat::polar_form_with_period_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        360,
        10,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn polar_form_with_period_gaussian_rational_prec_round_fail_3() {
    ComplexFloat::polar_form_with_period_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        360,
        5,
        5,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn polar_form_with_period_gaussian_rational_prec_round_ref_fail_3() {
    ComplexFloat::polar_form_with_period_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        360,
        5,
        5,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn polar_form_with_period_gaussian_rational_prec_round_fail_4() {
    ComplexFloat::polar_form_with_period_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        360,
        5,
        5,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn polar_form_with_period_gaussian_rational_prec_round_ref_fail_4() {
    ComplexFloat::polar_form_with_period_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        360,
        5,
        5,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn polar_form_with_period_gaussian_rational_prec_fail_1() {
    ComplexFloat::polar_form_with_period_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        360,
        0,
        10,
    );
}

#[test]
#[should_panic]
fn polar_form_with_period_gaussian_rational_prec_ref_fail_1() {
    ComplexFloat::polar_form_with_period_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        360,
        0,
        10,
    );
}

#[test]
#[should_panic]
fn polar_form_with_period_gaussian_rational_prec_fail_2() {
    ComplexFloat::polar_form_with_period_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        360,
        10,
        0,
    );
}

#[test]
#[should_panic]
fn polar_form_with_period_gaussian_rational_prec_ref_fail_2() {
    ComplexFloat::polar_form_with_period_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        360,
        10,
        0,
    );
}

#[test]
#[should_panic]
fn polar_form_pi_gaussian_rational_prec_round_fail_1() {
    ComplexFloat::polar_form_pi_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn polar_form_pi_gaussian_rational_prec_round_ref_fail_1() {
    ComplexFloat::polar_form_pi_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn polar_form_pi_gaussian_rational_prec_round_fail_2() {
    ComplexFloat::polar_form_pi_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn polar_form_pi_gaussian_rational_prec_round_ref_fail_2() {
    ComplexFloat::polar_form_pi_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn polar_form_pi_gaussian_rational_prec_round_fail_3() {
    ComplexFloat::polar_form_pi_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn polar_form_pi_gaussian_rational_prec_round_ref_fail_3() {
    ComplexFloat::polar_form_pi_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn polar_form_pi_gaussian_rational_prec_round_fail_4() {
    ComplexFloat::polar_form_pi_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn polar_form_pi_gaussian_rational_prec_round_ref_fail_4() {
    ComplexFloat::polar_form_pi_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn polar_form_pi_gaussian_rational_prec_fail_1() {
    ComplexFloat::polar_form_pi_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn polar_form_pi_gaussian_rational_prec_ref_fail_1() {
    ComplexFloat::polar_form_pi_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn polar_form_pi_gaussian_rational_prec_fail_2() {
    ComplexFloat::polar_form_pi_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
    );
}

#[test]
#[should_panic]
fn polar_form_pi_gaussian_rational_prec_ref_fail_2() {
    ComplexFloat::polar_form_pi_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
    );
}

#[allow(clippy::needless_pass_by_value)]
fn polar_form_gaussian_rational_prec_round_helper(
    (x, prec_abs, prec_arg, rm_abs, rm_arg): (
        GaussianRational,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (abs, arg, o_abs, o_arg) = ComplexFloat::polar_form_gaussian_rational_prec_round_ref(
        &x, prec_abs, prec_arg, rm_abs, rm_arg,
    );
    assert!(abs.is_valid());
    assert!(arg.is_valid());
    let (abs_alt, arg_alt, o_abs_alt, o_arg_alt) =
        ComplexFloat::polar_form_gaussian_rational_prec_round(
            x.clone(),
            prec_abs,
            prec_arg,
            rm_abs,
            rm_arg,
        );
    assert_eq!(ComparableFloatRef(&abs_alt), ComparableFloatRef(&abs));
    assert_eq!(ComparableFloatRef(&arg_alt), ComparableFloatRef(&arg));
    assert_eq!(o_abs_alt, o_abs);
    assert_eq!(o_arg_alt, o_arg);
    // - agrees with the separate functions
    let (abs_alt, o_abs_alt) =
        ComplexFloat::abs_gaussian_rational_prec_round_ref(&x, prec_abs, rm_abs);
    let (arg_alt, o_arg_alt) =
        ComplexFloat::arg_gaussian_rational_prec_round_ref(&x, prec_arg, rm_arg);
    assert_eq!(ComparableFloatRef(&abs_alt), ComparableFloatRef(&abs));
    assert_eq!(ComparableFloatRef(&arg_alt), ComparableFloatRef(&arg));
    assert_eq!(o_abs_alt, o_abs);
    assert_eq!(o_arg_alt, o_arg);
}

#[test]
fn polar_form_gaussian_rational_prec_round_properties() {
    gaussian_rational_part_precs_and_rms_gen_var_1()
        .test_properties(polar_form_gaussian_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn polar_form_gaussian_rational_prec_helper((x, prec_abs, prec_arg): (GaussianRational, u64, u64)) {
    let (abs, arg, o_abs, o_arg) =
        ComplexFloat::polar_form_gaussian_rational_prec_ref(&x, prec_abs, prec_arg);
    assert!(abs.is_valid());
    assert!(arg.is_valid());
    let (abs_alt, arg_alt, o_abs_alt, o_arg_alt) =
        ComplexFloat::polar_form_gaussian_rational_prec(x.clone(), prec_abs, prec_arg);
    assert_eq!(ComparableFloatRef(&abs_alt), ComparableFloatRef(&abs));
    assert_eq!(ComparableFloatRef(&arg_alt), ComparableFloatRef(&arg));
    assert_eq!(o_abs_alt, o_abs);
    assert_eq!(o_arg_alt, o_arg);
    let (abs_alt, arg_alt, o_abs_alt, o_arg_alt) =
        ComplexFloat::polar_form_gaussian_rational_prec_round_ref(
            &x, prec_abs, prec_arg, Nearest, Nearest,
        );
    assert_eq!(ComparableFloatRef(&abs_alt), ComparableFloatRef(&abs));
    assert_eq!(ComparableFloatRef(&arg_alt), ComparableFloatRef(&arg));
    assert_eq!(o_abs_alt, o_abs);
    assert_eq!(o_arg_alt, o_arg);
}

#[test]
fn polar_form_gaussian_rational_prec_properties() {
    gaussian_rational_part_precs_gen().test_properties(polar_form_gaussian_rational_prec_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn polar_form_with_period_gaussian_rational_prec_round_helper(
    (x, u, prec_abs, prec_arg, rm_abs, rm_arg): (
        GaussianRational,
        u64,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (abs, arg, o_abs, o_arg) =
        ComplexFloat::polar_form_with_period_gaussian_rational_prec_round_ref(
            &x, u, prec_abs, prec_arg, rm_abs, rm_arg,
        );
    assert!(abs.is_valid());
    assert!(arg.is_valid());
    let (abs_alt, arg_alt, o_abs_alt, o_arg_alt) =
        ComplexFloat::polar_form_with_period_gaussian_rational_prec_round(
            x.clone(),
            u,
            prec_abs,
            prec_arg,
            rm_abs,
            rm_arg,
        );
    assert_eq!(ComparableFloatRef(&abs_alt), ComparableFloatRef(&abs));
    assert_eq!(ComparableFloatRef(&arg_alt), ComparableFloatRef(&arg));
    assert_eq!(o_abs_alt, o_abs);
    assert_eq!(o_arg_alt, o_arg);
    // - agrees with the separate functions
    let (abs_alt, o_abs_alt) =
        ComplexFloat::abs_gaussian_rational_prec_round_ref(&x, prec_abs, rm_abs);
    let (arg_alt, o_arg_alt) =
        ComplexFloat::arg_with_period_gaussian_rational_prec_round_ref(&x, u, prec_arg, rm_arg);
    assert_eq!(ComparableFloatRef(&abs_alt), ComparableFloatRef(&abs));
    assert_eq!(ComparableFloatRef(&arg_alt), ComparableFloatRef(&arg));
    assert_eq!(o_abs_alt, o_abs);
    assert_eq!(o_arg_alt, o_arg);
}

#[test]
fn polar_form_with_period_gaussian_rational_prec_round_properties() {
    gaussian_rational_period_part_precs_and_rms_gen()
        .test_properties(polar_form_with_period_gaussian_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn polar_form_with_period_gaussian_rational_prec_helper(
    (x, u, prec_abs, prec_arg): (GaussianRational, u64, u64, u64),
) {
    let (abs, arg, o_abs, o_arg) =
        ComplexFloat::polar_form_with_period_gaussian_rational_prec_ref(&x, u, prec_abs, prec_arg);
    assert!(abs.is_valid());
    assert!(arg.is_valid());
    let (abs_alt, arg_alt, o_abs_alt, o_arg_alt) =
        ComplexFloat::polar_form_with_period_gaussian_rational_prec(
            x.clone(),
            u,
            prec_abs,
            prec_arg,
        );
    assert_eq!(ComparableFloatRef(&abs_alt), ComparableFloatRef(&abs));
    assert_eq!(ComparableFloatRef(&arg_alt), ComparableFloatRef(&arg));
    assert_eq!(o_abs_alt, o_abs);
    assert_eq!(o_arg_alt, o_arg);
    let (abs_alt, arg_alt, o_abs_alt, o_arg_alt) =
        ComplexFloat::polar_form_with_period_gaussian_rational_prec_round_ref(
            &x, u, prec_abs, prec_arg, Nearest, Nearest,
        );
    assert_eq!(ComparableFloatRef(&abs_alt), ComparableFloatRef(&abs));
    assert_eq!(ComparableFloatRef(&arg_alt), ComparableFloatRef(&arg));
    assert_eq!(o_abs_alt, o_abs);
    assert_eq!(o_arg_alt, o_arg);
}

#[test]
fn polar_form_with_period_gaussian_rational_prec_properties() {
    gaussian_rational_period_part_precs_gen()
        .test_properties(polar_form_with_period_gaussian_rational_prec_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn polar_form_pi_gaussian_rational_prec_round_helper(
    (x, prec_abs, prec_arg, rm_abs, rm_arg): (
        GaussianRational,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (abs, arg, o_abs, o_arg) = ComplexFloat::polar_form_pi_gaussian_rational_prec_round_ref(
        &x, prec_abs, prec_arg, rm_abs, rm_arg,
    );
    assert!(abs.is_valid());
    assert!(arg.is_valid());
    let (abs_alt, arg_alt, o_abs_alt, o_arg_alt) =
        ComplexFloat::polar_form_pi_gaussian_rational_prec_round(
            x.clone(),
            prec_abs,
            prec_arg,
            rm_abs,
            rm_arg,
        );
    assert_eq!(ComparableFloatRef(&abs_alt), ComparableFloatRef(&abs));
    assert_eq!(ComparableFloatRef(&arg_alt), ComparableFloatRef(&arg));
    assert_eq!(o_abs_alt, o_abs);
    assert_eq!(o_arg_alt, o_arg);
    // - agrees with the separate functions
    let (abs_alt, o_abs_alt) =
        ComplexFloat::abs_gaussian_rational_prec_round_ref(&x, prec_abs, rm_abs);
    let (arg_alt, o_arg_alt) =
        ComplexFloat::arg_pi_gaussian_rational_prec_round_ref(&x, prec_arg, rm_arg);
    assert_eq!(ComparableFloatRef(&abs_alt), ComparableFloatRef(&abs));
    assert_eq!(ComparableFloatRef(&arg_alt), ComparableFloatRef(&arg));
    assert_eq!(o_abs_alt, o_abs);
    assert_eq!(o_arg_alt, o_arg);
}

#[test]
fn polar_form_pi_gaussian_rational_prec_round_properties() {
    gaussian_rational_part_precs_and_rms_gen_var_2()
        .test_properties(polar_form_pi_gaussian_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn polar_form_pi_gaussian_rational_prec_helper(
    (x, prec_abs, prec_arg): (GaussianRational, u64, u64),
) {
    let (abs, arg, o_abs, o_arg) =
        ComplexFloat::polar_form_pi_gaussian_rational_prec_ref(&x, prec_abs, prec_arg);
    assert!(abs.is_valid());
    assert!(arg.is_valid());
    let (abs_alt, arg_alt, o_abs_alt, o_arg_alt) =
        ComplexFloat::polar_form_pi_gaussian_rational_prec(x.clone(), prec_abs, prec_arg);
    assert_eq!(ComparableFloatRef(&abs_alt), ComparableFloatRef(&abs));
    assert_eq!(ComparableFloatRef(&arg_alt), ComparableFloatRef(&arg));
    assert_eq!(o_abs_alt, o_abs);
    assert_eq!(o_arg_alt, o_arg);
    let (abs_alt, arg_alt, o_abs_alt, o_arg_alt) =
        ComplexFloat::polar_form_pi_gaussian_rational_prec_round_ref(
            &x, prec_abs, prec_arg, Nearest, Nearest,
        );
    assert_eq!(ComparableFloatRef(&abs_alt), ComparableFloatRef(&abs));
    assert_eq!(ComparableFloatRef(&arg_alt), ComparableFloatRef(&arg));
    assert_eq!(o_abs_alt, o_abs);
    assert_eq!(o_arg_alt, o_arg);
}

#[test]
fn polar_form_pi_gaussian_rational_prec_properties() {
    gaussian_rational_part_precs_gen().test_properties(polar_form_pi_gaussian_rational_prec_helper);
}
