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
use malachite_float::test_util::generators::{
    gaussian_rational_part_precs_and_rms_gen_var_1, gaussian_rational_part_precs_and_rms_gen_var_2,
    gaussian_rational_part_precs_gen, gaussian_rational_period_part_precs_and_rms_gen,
    gaussian_rational_period_part_precs_gen,
};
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
            ComplexBigExponentFloat::polar_form_gaussian_rational_prec_round_ref(
                &x, prec_abs, prec_arg, rm_abs, rm_arg,
            ),
            ComplexBigExponentFloat::polar_form_gaussian_rational_prec_round(
                x, prec_abs, prec_arg, rm_abs, rm_arg,
            ),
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
        "3/5-4i/7", 1, 1, Floor, Ceiling, "0.50", "-0.50", Less, Greater,
    );
    test(
        "3/5-4i/7", 1, 1, Ceiling, Floor, "1.0", "-1.0", Greater, Less,
    );
    test("3/5-4i/7", 1, 1, Down, Up, "0.50", "-1.0", Less, Less);
    test("3/5-4i/7", 1, 1, Up, Down, "1.0", "-0.50", Greater, Greater);
    test(
        "3/5-4i/7", 1, 1, Nearest, Nearest, "1.0", "-1.0", Greater, Less,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Floor,
        Ceiling,
        "0.50",
        "-0.76101275422472977260717583362052",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Ceiling,
        Floor,
        "1.0",
        "-0.7610127542247297726071758336213",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Down,
        Up,
        "0.50",
        "-0.7610127542247297726071758336213",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Up,
        Down,
        "1.0",
        "-0.76101275422472977260717583362052",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Nearest,
        Nearest,
        "1.0",
        "-0.76101275422472977260717583362052",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Floor,
        Ceiling,
        "0.82857142857142857142857142857123",
        "-0.50",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Ceiling,
        Floor,
        "0.8285714285714285714285714285720",
        "-1.0",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Down,
        Up,
        "0.82857142857142857142857142857123",
        "-1.0",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Up,
        Down,
        "0.8285714285714285714285714285720",
        "-0.50",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Nearest,
        Nearest,
        "0.82857142857142857142857142857123",
        "-1.0",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Floor,
        Ceiling,
        "0.8285713",
        "-0.76101275422472969",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Ceiling,
        Floor,
        "0.82857227",
        "-0.7610127542247298",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Down,
        Up,
        "0.8285713",
        "-0.7610127542247298",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Up,
        Down,
        "0.82857227",
        "-0.76101275422472969",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Nearest,
        Nearest,
        "0.8285713",
        "-0.7610127542247298",
        Less,
        Less,
    );
    test("0", 10, 5, Nearest, Floor, "0.0", "0.0", Equal, Equal);
    test("0", 10, 5, Ceiling, Nearest, "0.0", "0.0", Equal, Equal);
    test("1", 10, 5, Nearest, Floor, "1.0", "0.0", Equal, Equal);
    test("1", 10, 5, Ceiling, Nearest, "1.0", "0.0", Equal, Equal);
    test("-1", 10, 5, Nearest, Floor, "1.0", "3.12", Equal, Less);
    test("-1", 10, 5, Ceiling, Nearest, "1.0", "3.12", Equal, Less);
    test("i", 10, 5, Nearest, Floor, "1.0", "1.56", Equal, Less);
    test("i", 10, 5, Ceiling, Nearest, "1.0", "1.56", Equal, Less);
    test("-i", 10, 5, Nearest, Floor, "1.0", "-1.62", Equal, Less);
    test(
        "-i", 10, 5, Ceiling, Nearest, "1.0", "-1.56", Equal, Greater,
    );
    test("2", 10, 5, Nearest, Floor, "2.0", "0.0", Equal, Equal);
    test("2", 10, 5, Ceiling, Nearest, "2.0", "0.0", Equal, Equal);
    test(
        "3/5+4i/5", 10, 5, Nearest, Floor, "1.0", "0.906", Equal, Less,
    );
    test(
        "3/5+4i/5", 10, 5, Ceiling, Nearest, "1.0", "0.938", Equal, Greater,
    );
    test("-3/4+i", 10, 5, Nearest, Floor, "1.2", "2.12", Equal, Less);
    test(
        "-3/4+i", 10, 5, Ceiling, Nearest, "1.2", "2.25", Equal, Greater,
    );
    test("-3/4-i", 10, 5, Nearest, Floor, "1.2", "-2.25", Equal, Less);
    test(
        "-3/4-i", 10, 5, Ceiling, Nearest, "1.2", "-2.25", Equal, Less,
    );
    test("4/9", 10, 5, Nearest, Floor, "0.4443", "0.0", Less, Equal);
    test(
        "4/9", 10, 5, Ceiling, Nearest, "0.44482", "0.0", Greater, Equal,
    );
    test("-4/9", 10, 5, Nearest, Floor, "0.4443", "3.12", Less, Less);
    test(
        "-4/9", 10, 5, Ceiling, Nearest, "0.44482", "3.12", Greater, Less,
    );
    test(
        "-4i/9", 10, 5, Nearest, Floor, "0.4443", "-1.62", Less, Less,
    );
    test(
        "-4i/9", 10, 5, Ceiling, Nearest, "0.44482", "-1.56", Greater, Greater,
    );
    test(
        "1/3", 10, 5, Nearest, Floor, "0.33350", "0.0", Greater, Equal,
    );
    test(
        "1/3", 10, 5, Ceiling, Nearest, "0.33350", "0.0", Greater, Equal,
    );
    test(
        "-1/3", 10, 5, Nearest, Floor, "0.33350", "3.12", Greater, Less,
    );
    test(
        "-1/3", 10, 5, Ceiling, Nearest, "0.33350", "3.12", Greater, Less,
    );
    test(
        "2i/3", 10, 5, Nearest, Floor, "0.66699", "1.56", Greater, Less,
    );
    test(
        "2i/3", 10, 5, Ceiling, Nearest, "0.66699", "1.56", Greater, Less,
    );
    test(
        "-1/3+i/3", 10, 5, Nearest, Floor, "0.47119", "2.25", Less, Less,
    );
    test(
        "-1/3+i/3", 10, 5, Ceiling, Nearest, "0.4717", "2.38", Greater, Greater,
    );
    test(
        "-1/3-i/3", 10, 5, Nearest, Floor, "0.47119", "-2.38", Less, Less,
    );
    test(
        "-1/3-i/3", 10, 5, Ceiling, Nearest, "0.4717", "-2.38", Greater, Less,
    );
    test(
        "100/3-1000i/7",
        10,
        5,
        Nearest,
        Floor,
        "146.75",
        "-1.38",
        Greater,
        Less,
    );
    test(
        "100/3-1000i/7",
        10,
        5,
        Ceiling,
        Nearest,
        "146.75",
        "-1.31",
        Greater,
        Greater,
    );
    test(
        "1/10000000000000000000000000000000000000000-i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.33350",
        "-1.62",
        Greater,
        Less,
    );
    test(
        "1/10000000000000000000000000000000000000000-i/3",
        10,
        5,
        Ceiling,
        Nearest,
        "0.33350",
        "-1.56",
        Greater,
        Greater,
    );
    test(
        "-1/3+i/10000000000000000000000000000000000000000",
        10,
        5,
        Nearest,
        Floor,
        "0.33350",
        "3.12",
        Greater,
        Less,
    );
    test(
        "-1/3+i/10000000000000000000000000000000000000000",
        10,
        5,
        Ceiling,
        Nearest,
        "0.33350",
        "3.12",
        Greater,
        Less,
    );
    test(
        "3/5+4i/5",
        1,
        20,
        Exact,
        Nearest,
        "1.0",
        "0.9272957",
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
            ComplexBigExponentFloat::polar_form_gaussian_rational_prec_ref(&x, prec_abs, prec_arg),
            ComplexBigExponentFloat::polar_form_gaussian_rational_prec(x, prec_abs, prec_arg),
        ] {
            assert!(abs.is_valid());
            assert!(arg.is_valid());
            assert_eq!(abs.to_string(), abs_out);
            assert_eq!(arg.to_string(), arg_out);
            assert_eq!(o_abs, o_abs_out);
            assert_eq!(o_arg, o_arg_out);
        }
    };
    test("3/5-4i/7", 1, 1, "1.0", "-1.0", Greater, Less);
    test(
        "3/5-4i/7",
        1,
        100,
        "1.0",
        "-0.76101275422472977260717583362052",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        "0.82857142857142857142857142857123",
        "-1.0",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        "0.8285713",
        "-0.7610127542247298",
        Less,
        Less,
    );
    test("0", 10, 5, "0.0", "0.0", Equal, Equal);
    test("1", 10, 5, "1.0", "0.0", Equal, Equal);
    test("-1", 10, 5, "1.0", "3.12", Equal, Less);
    test("i", 10, 5, "1.0", "1.56", Equal, Less);
    test("-i", 10, 5, "1.0", "-1.56", Equal, Greater);
    test("2", 10, 5, "2.0", "0.0", Equal, Equal);
    test("3/5+4i/5", 10, 5, "1.0", "0.938", Equal, Greater);
    test("-3/4+i", 10, 5, "1.2", "2.25", Equal, Greater);
    test("-3/4-i", 10, 5, "1.2", "-2.25", Equal, Less);
    test("4/9", 10, 5, "0.4443", "0.0", Less, Equal);
    test("-4/9", 10, 5, "0.4443", "3.12", Less, Less);
    test("-4i/9", 10, 5, "0.4443", "-1.56", Less, Greater);
    test("1/3", 10, 5, "0.33350", "0.0", Greater, Equal);
    test("-1/3", 10, 5, "0.33350", "3.12", Greater, Less);
    test("2i/3", 10, 5, "0.66699", "1.56", Greater, Less);
    test("-1/3+i/3", 10, 5, "0.47119", "2.38", Less, Greater);
    test("-1/3-i/3", 10, 5, "0.47119", "-2.38", Less, Less);
    test("100/3-1000i/7", 10, 5, "146.75", "-1.31", Greater, Greater);
    test(
        "1/10000000000000000000000000000000000000000-i/3",
        10,
        5,
        "0.33350",
        "-1.56",
        Greater,
        Greater,
    );
    test(
        "-1/3+i/10000000000000000000000000000000000000000",
        10,
        5,
        "0.33350",
        "3.12",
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
            ComplexBigExponentFloat::polar_form_with_period_gaussian_rational_prec_round_ref(
                &x, u, prec_abs, prec_arg, rm_abs, rm_arg,
            ),
            ComplexBigExponentFloat::polar_form_with_period_gaussian_rational_prec_round(
                x, u, prec_abs, prec_arg, rm_abs, rm_arg,
            ),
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
        "3/5-4i/7", 360, 1, 1, Floor, Ceiling, "0.50", "-32.0", Less, Greater,
    );
    test(
        "3/5-4i/7", 360, 1, 1, Ceiling, Floor, "1.0", "-64.0", Greater, Less,
    );
    test("3/5-4i/7", 360, 1, 1, Down, Up, "0.50", "-64.0", Less, Less);
    test(
        "3/5-4i/7", 360, 1, 1, Up, Down, "1.0", "-32.0", Greater, Greater,
    );
    test(
        "3/5-4i/7", 360, 1, 1, Nearest, Nearest, "1.0", "-32.0", Greater, Greater,
    );
    test(
        "3/5-4i/7",
        360,
        1,
        100,
        Floor,
        Ceiling,
        "0.50",
        "-43.60281897270362354048973217388",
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
        "1.0",
        "-43.602818972703623540489732173926",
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
        "0.50",
        "-43.602818972703623540489732173926",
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
        "1.0",
        "-43.60281897270362354048973217388",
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
        "1.0",
        "-43.60281897270362354048973217388",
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
        "0.82857142857142857142857142857123",
        "-32.0",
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
        "0.8285714285714285714285714285720",
        "-64.0",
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
        "0.82857142857142857142857142857123",
        "-64.0",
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
        "0.8285714285714285714285714285720",
        "-32.0",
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
        "0.82857142857142857142857142857123",
        "-32.0",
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
        "0.8285713",
        "-43.602818972703624",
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
        "0.82857227",
        "-43.60281897270363",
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
        "0.8285713",
        "-43.60281897270363",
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
        "0.82857227",
        "-43.602818972703624",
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
        "0.8285713",
        "-43.602818972703624",
        Less,
        Greater,
    );
    test("0", 360, 10, 5, Nearest, Floor, "0.0", "0.0", Equal, Equal);
    test(
        "0", 360, 10, 5, Ceiling, Nearest, "0.0", "0.0", Equal, Equal,
    );
    test("1", 360, 10, 5, Nearest, Floor, "1.0", "0.0", Equal, Equal);
    test(
        "1", 360, 10, 5, Ceiling, Nearest, "1.0", "0.0", Equal, Equal,
    );
    test(
        "-1", 360, 10, 5, Nearest, Floor, "1.0", "176.0", Equal, Less,
    );
    test(
        "-1", 360, 10, 5, Ceiling, Nearest, "1.0", "176.0", Equal, Less,
    );
    test("i", 360, 10, 5, Nearest, Floor, "1.0", "88.0", Equal, Less);
    test(
        "i", 360, 10, 5, Ceiling, Nearest, "1.0", "88.0", Equal, Less,
    );
    test(
        "-i", 360, 10, 5, Nearest, Floor, "1.0", "-92.0", Equal, Less,
    );
    test(
        "-i", 360, 10, 5, Ceiling, Nearest, "1.0", "-88.0", Equal, Greater,
    );
    test("2", 360, 10, 5, Nearest, Floor, "2.0", "0.0", Equal, Equal);
    test(
        "2", 360, 10, 5, Ceiling, Nearest, "2.0", "0.0", Equal, Equal,
    );
    test(
        "3/5+4i/5", 360, 10, 5, Nearest, Floor, "1.0", "52.0", Equal, Less,
    );
    test(
        "3/5+4i/5", 360, 10, 5, Ceiling, Nearest, "1.0", "54.0", Equal, Greater,
    );
    test(
        "-3/4+i", 360, 10, 5, Nearest, Floor, "1.2", "124.0", Equal, Less,
    );
    test(
        "-3/4+i", 360, 10, 5, Ceiling, Nearest, "1.2", "1.3e2", Equal, Greater,
    );
    test(
        "-3/4-i", 360, 10, 5, Nearest, Floor, "1.2", "-1.3e2", Equal, Less,
    );
    test(
        "-3/4-i", 360, 10, 5, Ceiling, Nearest, "1.2", "-1.3e2", Equal, Less,
    );
    test(
        "4/9", 360, 10, 5, Nearest, Floor, "0.4443", "0.0", Less, Equal,
    );
    test(
        "4/9", 360, 10, 5, Ceiling, Nearest, "0.44482", "0.0", Greater, Equal,
    );
    test(
        "-4/9", 360, 10, 5, Nearest, Floor, "0.4443", "176.0", Less, Less,
    );
    test(
        "-4/9", 360, 10, 5, Ceiling, Nearest, "0.44482", "176.0", Greater, Less,
    );
    test(
        "-4i/9", 360, 10, 5, Nearest, Floor, "0.4443", "-92.0", Less, Less,
    );
    test(
        "-4i/9", 360, 10, 5, Ceiling, Nearest, "0.44482", "-88.0", Greater, Greater,
    );
    test(
        "1/3", 360, 10, 5, Nearest, Floor, "0.33350", "0.0", Greater, Equal,
    );
    test(
        "1/3", 360, 10, 5, Ceiling, Nearest, "0.33350", "0.0", Greater, Equal,
    );
    test(
        "-1/3", 360, 10, 5, Nearest, Floor, "0.33350", "176.0", Greater, Less,
    );
    test(
        "-1/3", 360, 10, 5, Ceiling, Nearest, "0.33350", "176.0", Greater, Less,
    );
    test(
        "2i/3", 360, 10, 5, Nearest, Floor, "0.66699", "88.0", Greater, Less,
    );
    test(
        "2i/3", 360, 10, 5, Ceiling, Nearest, "0.66699", "88.0", Greater, Less,
    );
    test(
        "-1/3+i/3", 360, 10, 5, Nearest, Floor, "0.47119", "1.3e2", Less, Less,
    );
    test(
        "-1/3+i/3", 360, 10, 5, Ceiling, Nearest, "0.4717", "136.0", Greater, Greater,
    );
    test(
        "-1/3-i/3", 360, 10, 5, Nearest, Floor, "0.47119", "-136.0", Less, Less,
    );
    test(
        "-1/3-i/3", 360, 10, 5, Ceiling, Nearest, "0.4717", "-136.0", Greater, Less,
    );
    test(
        "100/3-1000i/7",
        360,
        10,
        5,
        Nearest,
        Floor,
        "146.75",
        "-80.0",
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
        "146.75",
        "-76.0",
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
        "0.33350",
        "-92.0",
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
        "0.33350",
        "-88.0",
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
        "0.33350",
        "176.0",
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
        "0.33350",
        "176.0",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7", 0, 10, 5, Nearest, Floor, "0.828", "0.0", Less, Equal,
    );
    test("0", 0, 10, 5, Nearest, Floor, "0.0", "0.0", Equal, Equal);
    test(
        "3/5-4i/7", 1, 10, 5, Nearest, Floor, "0.828", "-0.12", Less, Less,
    );
    test("0", 1, 10, 5, Nearest, Floor, "0.0", "0.0", Equal, Equal);
    test(
        "3/5-4i/7", 3, 10, 5, Nearest, Floor, "0.828", "-0.38", Less, Less,
    );
    test("0", 3, 10, 5, Nearest, Floor, "0.0", "0.0", Equal, Equal);
    test(
        "3/5-4i/7",
        18446744073709551615,
        10,
        5,
        Nearest,
        Floor,
        "0.828",
        "-2.3e18",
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
        "0.47140455",
        "135.0",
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
            ComplexBigExponentFloat::polar_form_with_period_gaussian_rational_prec_ref(
                &x, u, prec_abs, prec_arg,
            ),
            ComplexBigExponentFloat::polar_form_with_period_gaussian_rational_prec(
                x, u, prec_abs, prec_arg,
            ),
        ] {
            assert!(abs.is_valid());
            assert!(arg.is_valid());
            assert_eq!(abs.to_string(), abs_out);
            assert_eq!(arg.to_string(), arg_out);
            assert_eq!(o_abs, o_abs_out);
            assert_eq!(o_arg, o_arg_out);
        }
    };
    test("3/5-4i/7", 360, 1, 1, "1.0", "-32.0", Greater, Greater);
    test(
        "3/5-4i/7",
        360,
        1,
        100,
        "1.0",
        "-43.60281897270362354048973217388",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        360,
        100,
        1,
        "0.82857142857142857142857142857123",
        "-32.0",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        360,
        20,
        53,
        "0.8285713",
        "-43.602818972703624",
        Less,
        Greater,
    );
    test("0", 360, 10, 5, "0.0", "0.0", Equal, Equal);
    test("1", 360, 10, 5, "1.0", "0.0", Equal, Equal);
    test("-1", 360, 10, 5, "1.0", "176.0", Equal, Less);
    test("i", 360, 10, 5, "1.0", "88.0", Equal, Less);
    test("-i", 360, 10, 5, "1.0", "-88.0", Equal, Greater);
    test("2", 360, 10, 5, "2.0", "0.0", Equal, Equal);
    test("3/5+4i/5", 360, 10, 5, "1.0", "54.0", Equal, Greater);
    test("-3/4+i", 360, 10, 5, "1.2", "1.3e2", Equal, Greater);
    test("-3/4-i", 360, 10, 5, "1.2", "-1.3e2", Equal, Less);
    test("4/9", 360, 10, 5, "0.4443", "0.0", Less, Equal);
    test("-4/9", 360, 10, 5, "0.4443", "176.0", Less, Less);
    test("-4i/9", 360, 10, 5, "0.4443", "-88.0", Less, Greater);
    test("1/3", 360, 10, 5, "0.33350", "0.0", Greater, Equal);
    test("-1/3", 360, 10, 5, "0.33350", "176.0", Greater, Less);
    test("2i/3", 360, 10, 5, "0.66699", "88.0", Greater, Less);
    test("-1/3+i/3", 360, 10, 5, "0.47119", "136.0", Less, Greater);
    test("-1/3-i/3", 360, 10, 5, "0.47119", "-136.0", Less, Less);
    test(
        "100/3-1000i/7",
        360,
        10,
        5,
        "146.75",
        "-76.0",
        Greater,
        Greater,
    );
    test(
        "1/10000000000000000000000000000000000000000-i/3",
        360,
        10,
        5,
        "0.33350",
        "-88.0",
        Greater,
        Greater,
    );
    test(
        "-1/3+i/10000000000000000000000000000000000000000",
        360,
        10,
        5,
        "0.33350",
        "176.0",
        Greater,
        Less,
    );
    test("3/5-4i/7", 0, 10, 5, "0.828", "0.0", Less, Equal);
    test("0", 0, 10, 5, "0.0", "0.0", Equal, Equal);
    test("3/5-4i/7", 1, 10, 5, "0.828", "-0.121", Less, Greater);
    test("0", 1, 10, 5, "0.0", "0.0", Equal, Equal);
    test("3/5-4i/7", 3, 10, 5, "0.828", "-0.359", Less, Greater);
    test("0", 3, 10, 5, "0.0", "0.0", Equal, Equal);
    test(
        "3/5-4i/7",
        18446744073709551615,
        10,
        5,
        "0.828",
        "-2.23e18",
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
            ComplexBigExponentFloat::polar_form_pi_gaussian_rational_prec_round_ref(
                &x, prec_abs, prec_arg, rm_abs, rm_arg,
            ),
            ComplexBigExponentFloat::polar_form_pi_gaussian_rational_prec_round(
                x, prec_abs, prec_arg, rm_abs, rm_arg,
            ),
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
        "3/5-4i/7", 1, 1, Floor, Ceiling, "0.50", "-0.12", Less, Greater,
    );
    test(
        "3/5-4i/7", 1, 1, Ceiling, Floor, "1.0", "-0.25", Greater, Less,
    );
    test("3/5-4i/7", 1, 1, Down, Up, "0.50", "-0.25", Less, Less);
    test("3/5-4i/7", 1, 1, Up, Down, "1.0", "-0.12", Greater, Greater);
    test(
        "3/5-4i/7", 1, 1, Nearest, Nearest, "1.0", "-0.25", Greater, Less,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Floor,
        Ceiling,
        "0.50",
        "-0.2422378831816867974471651787438",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Ceiling,
        Floor,
        "1.0",
        "-0.24223788318168679744716517874400",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Down,
        Up,
        "0.50",
        "-0.24223788318168679744716517874400",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Up,
        Down,
        "1.0",
        "-0.2422378831816867974471651787438",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Nearest,
        Nearest,
        "1.0",
        "-0.2422378831816867974471651787438",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Floor,
        Ceiling,
        "0.82857142857142857142857142857123",
        "-0.12",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Ceiling,
        Floor,
        "0.8285714285714285714285714285720",
        "-0.25",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Down,
        Up,
        "0.82857142857142857142857142857123",
        "-0.25",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Up,
        Down,
        "0.8285714285714285714285714285720",
        "-0.12",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Nearest,
        Nearest,
        "0.82857142857142857142857142857123",
        "-0.25",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Floor,
        Ceiling,
        "0.8285713",
        "-0.24223788318168679",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Ceiling,
        Floor,
        "0.82857227",
        "-0.24223788318168682",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Down,
        Up,
        "0.8285713",
        "-0.24223788318168682",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Up,
        Down,
        "0.82857227",
        "-0.24223788318168679",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Nearest,
        Nearest,
        "0.8285713",
        "-0.24223788318168679",
        Less,
        Greater,
    );
    test("0", 10, 5, Nearest, Floor, "0.0", "0.0", Equal, Equal);
    test("0", 10, 5, Ceiling, Nearest, "0.0", "0.0", Equal, Equal);
    test("1", 10, 5, Nearest, Floor, "1.0", "0.0", Equal, Equal);
    test("1", 10, 5, Ceiling, Nearest, "1.0", "0.0", Equal, Equal);
    test("-1", 10, 5, Nearest, Floor, "1.0", "1.0", Equal, Equal);
    test("-1", 10, 5, Ceiling, Nearest, "1.0", "1.0", Equal, Equal);
    test("i", 10, 5, Nearest, Floor, "1.0", "0.50", Equal, Equal);
    test("i", 10, 5, Ceiling, Nearest, "1.0", "0.50", Equal, Equal);
    test("-i", 10, 5, Nearest, Floor, "1.0", "-0.50", Equal, Equal);
    test("-i", 10, 5, Ceiling, Nearest, "1.0", "-0.50", Equal, Equal);
    test("2", 10, 5, Nearest, Floor, "2.0", "0.0", Equal, Equal);
    test("2", 10, 5, Ceiling, Nearest, "2.0", "0.0", Equal, Equal);
    test(
        "3/5+4i/5", 10, 5, Nearest, Floor, "1.0", "0.281", Equal, Less,
    );
    test(
        "3/5+4i/5", 10, 5, Ceiling, Nearest, "1.0", "0.297", Equal, Greater,
    );
    test("-3/4+i", 10, 5, Nearest, Floor, "1.2", "0.688", Equal, Less);
    test(
        "-3/4+i", 10, 5, Ceiling, Nearest, "1.2", "0.719", Equal, Greater,
    );
    test(
        "-3/4-i", 10, 5, Nearest, Floor, "1.2", "-0.719", Equal, Less,
    );
    test(
        "-3/4-i", 10, 5, Ceiling, Nearest, "1.2", "-0.719", Equal, Less,
    );
    test("4/9", 10, 5, Nearest, Floor, "0.4443", "0.0", Less, Equal);
    test(
        "4/9", 10, 5, Ceiling, Nearest, "0.44482", "0.0", Greater, Equal,
    );
    test("-4/9", 10, 5, Nearest, Floor, "0.4443", "1.0", Less, Equal);
    test(
        "-4/9", 10, 5, Ceiling, Nearest, "0.44482", "1.0", Greater, Equal,
    );
    test(
        "-4i/9", 10, 5, Nearest, Floor, "0.4443", "-0.50", Less, Equal,
    );
    test(
        "-4i/9", 10, 5, Ceiling, Nearest, "0.44482", "-0.50", Greater, Equal,
    );
    test(
        "1/3", 10, 5, Nearest, Floor, "0.33350", "0.0", Greater, Equal,
    );
    test(
        "1/3", 10, 5, Ceiling, Nearest, "0.33350", "0.0", Greater, Equal,
    );
    test(
        "-1/3", 10, 5, Nearest, Floor, "0.33350", "1.0", Greater, Equal,
    );
    test(
        "-1/3", 10, 5, Ceiling, Nearest, "0.33350", "1.0", Greater, Equal,
    );
    test(
        "2i/3", 10, 5, Nearest, Floor, "0.66699", "0.50", Greater, Equal,
    );
    test(
        "2i/3", 10, 5, Ceiling, Nearest, "0.66699", "0.50", Greater, Equal,
    );
    test(
        "-1/3+i/3", 10, 5, Nearest, Floor, "0.47119", "0.75", Less, Equal,
    );
    test(
        "-1/3+i/3", 10, 5, Ceiling, Nearest, "0.4717", "0.75", Greater, Equal,
    );
    test(
        "-1/3-i/3", 10, 5, Nearest, Floor, "0.47119", "-0.75", Less, Equal,
    );
    test(
        "-1/3-i/3", 10, 5, Ceiling, Nearest, "0.4717", "-0.75", Greater, Equal,
    );
    test(
        "100/3-1000i/7",
        10,
        5,
        Nearest,
        Floor,
        "146.75",
        "-0.44",
        Greater,
        Less,
    );
    test(
        "100/3-1000i/7",
        10,
        5,
        Ceiling,
        Nearest,
        "146.75",
        "-0.422",
        Greater,
        Greater,
    );
    test(
        "1/10000000000000000000000000000000000000000-i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.33350",
        "-0.50",
        Greater,
        Less,
    );
    test(
        "1/10000000000000000000000000000000000000000-i/3",
        10,
        5,
        Ceiling,
        Nearest,
        "0.33350",
        "-0.50",
        Greater,
        Less,
    );
    test(
        "-1/3+i/10000000000000000000000000000000000000000",
        10,
        5,
        Nearest,
        Floor,
        "0.33350",
        "0.969",
        Greater,
        Less,
    );
    test(
        "-1/3+i/10000000000000000000000000000000000000000",
        10,
        5,
        Ceiling,
        Nearest,
        "0.33350",
        "1.0",
        Greater,
        Greater,
    );
    test(
        "-1/3+i/3",
        20,
        2,
        Nearest,
        Exact,
        "0.47140455",
        "0.75",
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
            ComplexBigExponentFloat::polar_form_pi_gaussian_rational_prec_ref(
                &x, prec_abs, prec_arg,
            ),
            ComplexBigExponentFloat::polar_form_pi_gaussian_rational_prec(x, prec_abs, prec_arg),
        ] {
            assert!(abs.is_valid());
            assert!(arg.is_valid());
            assert_eq!(abs.to_string(), abs_out);
            assert_eq!(arg.to_string(), arg_out);
            assert_eq!(o_abs, o_abs_out);
            assert_eq!(o_arg, o_arg_out);
        }
    };
    test("3/5-4i/7", 1, 1, "1.0", "-0.25", Greater, Less);
    test(
        "3/5-4i/7",
        1,
        100,
        "1.0",
        "-0.2422378831816867974471651787438",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        "0.82857142857142857142857142857123",
        "-0.25",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        "0.8285713",
        "-0.24223788318168679",
        Less,
        Greater,
    );
    test("0", 10, 5, "0.0", "0.0", Equal, Equal);
    test("1", 10, 5, "1.0", "0.0", Equal, Equal);
    test("-1", 10, 5, "1.0", "1.0", Equal, Equal);
    test("i", 10, 5, "1.0", "0.50", Equal, Equal);
    test("-i", 10, 5, "1.0", "-0.50", Equal, Equal);
    test("2", 10, 5, "2.0", "0.0", Equal, Equal);
    test("3/5+4i/5", 10, 5, "1.0", "0.297", Equal, Greater);
    test("-3/4+i", 10, 5, "1.2", "0.719", Equal, Greater);
    test("-3/4-i", 10, 5, "1.2", "-0.719", Equal, Less);
    test("4/9", 10, 5, "0.4443", "0.0", Less, Equal);
    test("-4/9", 10, 5, "0.4443", "1.0", Less, Equal);
    test("-4i/9", 10, 5, "0.4443", "-0.50", Less, Equal);
    test("1/3", 10, 5, "0.33350", "0.0", Greater, Equal);
    test("-1/3", 10, 5, "0.33350", "1.0", Greater, Equal);
    test("2i/3", 10, 5, "0.66699", "0.50", Greater, Equal);
    test("-1/3+i/3", 10, 5, "0.47119", "0.75", Less, Equal);
    test("-1/3-i/3", 10, 5, "0.47119", "-0.75", Less, Equal);
    test("100/3-1000i/7", 10, 5, "146.75", "-0.422", Greater, Greater);
    test(
        "1/10000000000000000000000000000000000000000-i/3",
        10,
        5,
        "0.33350",
        "-0.50",
        Greater,
        Less,
    );
    test(
        "-1/3+i/10000000000000000000000000000000000000000",
        10,
        5,
        "0.33350",
        "1.0",
        Greater,
        Greater,
    );
}

#[test]
#[should_panic]
fn polar_form_gaussian_rational_prec_round_fail_1() {
    ComplexBigExponentFloat::polar_form_gaussian_rational_prec_round(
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
    ComplexBigExponentFloat::polar_form_gaussian_rational_prec_round_ref(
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
    ComplexBigExponentFloat::polar_form_gaussian_rational_prec_round(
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
    ComplexBigExponentFloat::polar_form_gaussian_rational_prec_round_ref(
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
    ComplexBigExponentFloat::polar_form_gaussian_rational_prec_round(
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
    ComplexBigExponentFloat::polar_form_gaussian_rational_prec_round_ref(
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
    ComplexBigExponentFloat::polar_form_gaussian_rational_prec_round(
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
    ComplexBigExponentFloat::polar_form_gaussian_rational_prec_round_ref(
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
    ComplexBigExponentFloat::polar_form_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn polar_form_gaussian_rational_prec_ref_fail_1() {
    ComplexBigExponentFloat::polar_form_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn polar_form_gaussian_rational_prec_fail_2() {
    ComplexBigExponentFloat::polar_form_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
    );
}

#[test]
#[should_panic]
fn polar_form_gaussian_rational_prec_ref_fail_2() {
    ComplexBigExponentFloat::polar_form_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
    );
}

#[test]
#[should_panic]
fn polar_form_with_period_gaussian_rational_prec_round_fail_1() {
    ComplexBigExponentFloat::polar_form_with_period_gaussian_rational_prec_round(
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
    ComplexBigExponentFloat::polar_form_with_period_gaussian_rational_prec_round_ref(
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
    ComplexBigExponentFloat::polar_form_with_period_gaussian_rational_prec_round(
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
    ComplexBigExponentFloat::polar_form_with_period_gaussian_rational_prec_round_ref(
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
    ComplexBigExponentFloat::polar_form_with_period_gaussian_rational_prec_round(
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
    ComplexBigExponentFloat::polar_form_with_period_gaussian_rational_prec_round_ref(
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
    ComplexBigExponentFloat::polar_form_with_period_gaussian_rational_prec_round(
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
    ComplexBigExponentFloat::polar_form_with_period_gaussian_rational_prec_round_ref(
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
    ComplexBigExponentFloat::polar_form_with_period_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        360,
        0,
        10,
    );
}

#[test]
#[should_panic]
fn polar_form_with_period_gaussian_rational_prec_ref_fail_1() {
    ComplexBigExponentFloat::polar_form_with_period_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        360,
        0,
        10,
    );
}

#[test]
#[should_panic]
fn polar_form_with_period_gaussian_rational_prec_fail_2() {
    ComplexBigExponentFloat::polar_form_with_period_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        360,
        10,
        0,
    );
}

#[test]
#[should_panic]
fn polar_form_with_period_gaussian_rational_prec_ref_fail_2() {
    ComplexBigExponentFloat::polar_form_with_period_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        360,
        10,
        0,
    );
}

#[test]
#[should_panic]
fn polar_form_pi_gaussian_rational_prec_round_fail_1() {
    ComplexBigExponentFloat::polar_form_pi_gaussian_rational_prec_round(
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
    ComplexBigExponentFloat::polar_form_pi_gaussian_rational_prec_round_ref(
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
    ComplexBigExponentFloat::polar_form_pi_gaussian_rational_prec_round(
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
    ComplexBigExponentFloat::polar_form_pi_gaussian_rational_prec_round_ref(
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
    ComplexBigExponentFloat::polar_form_pi_gaussian_rational_prec_round(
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
    ComplexBigExponentFloat::polar_form_pi_gaussian_rational_prec_round_ref(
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
    ComplexBigExponentFloat::polar_form_pi_gaussian_rational_prec_round(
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
    ComplexBigExponentFloat::polar_form_pi_gaussian_rational_prec_round_ref(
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
    ComplexBigExponentFloat::polar_form_pi_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn polar_form_pi_gaussian_rational_prec_ref_fail_1() {
    ComplexBigExponentFloat::polar_form_pi_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn polar_form_pi_gaussian_rational_prec_fail_2() {
    ComplexBigExponentFloat::polar_form_pi_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
    );
}

#[test]
#[should_panic]
fn polar_form_pi_gaussian_rational_prec_ref_fail_2() {
    ComplexBigExponentFloat::polar_form_pi_gaussian_rational_prec_ref(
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
    let (abs, arg, o_abs, o_arg) =
        ComplexBigExponentFloat::polar_form_gaussian_rational_prec_round_ref(
            &x, prec_abs, prec_arg, rm_abs, rm_arg,
        );
    assert!(abs.is_valid());
    assert!(arg.is_valid());
    let (abs_alt, arg_alt, o_abs_alt, o_arg_alt) =
        ComplexBigExponentFloat::polar_form_gaussian_rational_prec_round(
            x.clone(),
            prec_abs,
            prec_arg,
            rm_abs,
            rm_arg,
        );
    assert_eq!(
        ComparableBigExponentFloatRef(&abs_alt),
        ComparableBigExponentFloatRef(&abs)
    );
    assert_eq!(
        ComparableBigExponentFloatRef(&arg_alt),
        ComparableBigExponentFloatRef(&arg)
    );
    assert_eq!(o_abs_alt, o_abs);
    assert_eq!(o_arg_alt, o_arg);
    // - agrees with the separate functions
    let (abs_alt, o_abs_alt) =
        ComplexBigExponentFloat::abs_gaussian_rational_prec_round_ref(&x, prec_abs, rm_abs);
    let (arg_alt, o_arg_alt) =
        ComplexBigExponentFloat::arg_gaussian_rational_prec_round_ref(&x, prec_arg, rm_arg);
    assert_eq!(
        ComparableBigExponentFloatRef(&abs_alt),
        ComparableBigExponentFloatRef(&abs)
    );
    assert_eq!(
        ComparableBigExponentFloatRef(&arg_alt),
        ComparableBigExponentFloatRef(&arg)
    );
    assert_eq!(o_abs_alt, o_abs);
    assert_eq!(o_arg_alt, o_arg);
    // - agrees with the function of a `ComplexBigExponentFloat`, if the input can be converted
    //   exactly
    let y_exact = GaussianRational::from(x.numerator_ref());
    let y_float = ComplexBigExponentFloat::from(x.numerator_ref());
    if rm_abs != Exact && rm_arg != Exact {
        let (abs_1, arg_1, o_abs_1, o_arg_1) =
            ComplexBigExponentFloat::polar_form_gaussian_rational_prec_round_ref(
                &y_exact, prec_abs, prec_arg, rm_abs, rm_arg,
            );
        let (abs_2, arg_2, o_abs_2, o_arg_2) =
            y_float.polar_form_prec_round_ref(prec_abs, prec_arg, rm_abs, rm_arg);
        assert_eq!(
            ComparableBigExponentFloatRef(&abs_1),
            ComparableBigExponentFloatRef(&abs_2)
        );
        assert_eq!(
            ComparableBigExponentFloatRef(&arg_1),
            ComparableBigExponentFloatRef(&arg_2)
        );
        assert_eq!(o_abs_1, o_abs_2);
        assert_eq!(o_arg_1, o_arg_2);
    }
}

#[test]
fn polar_form_gaussian_rational_prec_round_properties() {
    gaussian_rational_part_precs_and_rms_gen_var_1()
        .test_properties(polar_form_gaussian_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn polar_form_gaussian_rational_prec_helper((x, prec_abs, prec_arg): (GaussianRational, u64, u64)) {
    let (abs, arg, o_abs, o_arg) =
        ComplexBigExponentFloat::polar_form_gaussian_rational_prec_ref(&x, prec_abs, prec_arg);
    assert!(abs.is_valid());
    assert!(arg.is_valid());
    let (abs_alt, arg_alt, o_abs_alt, o_arg_alt) =
        ComplexBigExponentFloat::polar_form_gaussian_rational_prec(x.clone(), prec_abs, prec_arg);
    assert_eq!(
        ComparableBigExponentFloatRef(&abs_alt),
        ComparableBigExponentFloatRef(&abs)
    );
    assert_eq!(
        ComparableBigExponentFloatRef(&arg_alt),
        ComparableBigExponentFloatRef(&arg)
    );
    assert_eq!(o_abs_alt, o_abs);
    assert_eq!(o_arg_alt, o_arg);
    let (abs_alt, arg_alt, o_abs_alt, o_arg_alt) =
        ComplexBigExponentFloat::polar_form_gaussian_rational_prec_round_ref(
            &x, prec_abs, prec_arg, Nearest, Nearest,
        );
    assert_eq!(
        ComparableBigExponentFloatRef(&abs_alt),
        ComparableBigExponentFloatRef(&abs)
    );
    assert_eq!(
        ComparableBigExponentFloatRef(&arg_alt),
        ComparableBigExponentFloatRef(&arg)
    );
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
        ComplexBigExponentFloat::polar_form_with_period_gaussian_rational_prec_round_ref(
            &x, u, prec_abs, prec_arg, rm_abs, rm_arg,
        );
    assert!(abs.is_valid());
    assert!(arg.is_valid());
    let (abs_alt, arg_alt, o_abs_alt, o_arg_alt) =
        ComplexBigExponentFloat::polar_form_with_period_gaussian_rational_prec_round(
            x.clone(),
            u,
            prec_abs,
            prec_arg,
            rm_abs,
            rm_arg,
        );
    assert_eq!(
        ComparableBigExponentFloatRef(&abs_alt),
        ComparableBigExponentFloatRef(&abs)
    );
    assert_eq!(
        ComparableBigExponentFloatRef(&arg_alt),
        ComparableBigExponentFloatRef(&arg)
    );
    assert_eq!(o_abs_alt, o_abs);
    assert_eq!(o_arg_alt, o_arg);
    // - agrees with the separate functions
    let (abs_alt, o_abs_alt) =
        ComplexBigExponentFloat::abs_gaussian_rational_prec_round_ref(&x, prec_abs, rm_abs);
    let (arg_alt, o_arg_alt) =
        ComplexBigExponentFloat::arg_with_period_gaussian_rational_prec_round_ref(
            &x, u, prec_arg, rm_arg,
        );
    assert_eq!(
        ComparableBigExponentFloatRef(&abs_alt),
        ComparableBigExponentFloatRef(&abs)
    );
    assert_eq!(
        ComparableBigExponentFloatRef(&arg_alt),
        ComparableBigExponentFloatRef(&arg)
    );
    assert_eq!(o_abs_alt, o_abs);
    assert_eq!(o_arg_alt, o_arg);
    // - agrees with the function of a `ComplexBigExponentFloat`, if the input can be converted
    //   exactly
    let y_exact = GaussianRational::from(x.numerator_ref());
    let y_float = ComplexBigExponentFloat::from(x.numerator_ref());
    if rm_abs != Exact && rm_arg != Exact {
        let (abs_1, arg_1, o_abs_1, o_arg_1) =
            ComplexBigExponentFloat::polar_form_with_period_gaussian_rational_prec_round_ref(
                &y_exact, u, prec_abs, prec_arg, rm_abs, rm_arg,
            );
        let (abs_2, arg_2, o_abs_2, o_arg_2) =
            y_float.polar_form_with_period_prec_round_ref(u, prec_abs, prec_arg, rm_abs, rm_arg);
        assert_eq!(
            ComparableBigExponentFloatRef(&abs_1),
            ComparableBigExponentFloatRef(&abs_2)
        );
        assert_eq!(
            ComparableBigExponentFloatRef(&arg_1),
            ComparableBigExponentFloatRef(&arg_2)
        );
        assert_eq!(o_abs_1, o_abs_2);
        assert_eq!(o_arg_1, o_arg_2);
    }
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
        ComplexBigExponentFloat::polar_form_with_period_gaussian_rational_prec_ref(
            &x, u, prec_abs, prec_arg,
        );
    assert!(abs.is_valid());
    assert!(arg.is_valid());
    let (abs_alt, arg_alt, o_abs_alt, o_arg_alt) =
        ComplexBigExponentFloat::polar_form_with_period_gaussian_rational_prec(
            x.clone(),
            u,
            prec_abs,
            prec_arg,
        );
    assert_eq!(
        ComparableBigExponentFloatRef(&abs_alt),
        ComparableBigExponentFloatRef(&abs)
    );
    assert_eq!(
        ComparableBigExponentFloatRef(&arg_alt),
        ComparableBigExponentFloatRef(&arg)
    );
    assert_eq!(o_abs_alt, o_abs);
    assert_eq!(o_arg_alt, o_arg);
    let (abs_alt, arg_alt, o_abs_alt, o_arg_alt) =
        ComplexBigExponentFloat::polar_form_with_period_gaussian_rational_prec_round_ref(
            &x, u, prec_abs, prec_arg, Nearest, Nearest,
        );
    assert_eq!(
        ComparableBigExponentFloatRef(&abs_alt),
        ComparableBigExponentFloatRef(&abs)
    );
    assert_eq!(
        ComparableBigExponentFloatRef(&arg_alt),
        ComparableBigExponentFloatRef(&arg)
    );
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
    let (abs, arg, o_abs, o_arg) =
        ComplexBigExponentFloat::polar_form_pi_gaussian_rational_prec_round_ref(
            &x, prec_abs, prec_arg, rm_abs, rm_arg,
        );
    assert!(abs.is_valid());
    assert!(arg.is_valid());
    let (abs_alt, arg_alt, o_abs_alt, o_arg_alt) =
        ComplexBigExponentFloat::polar_form_pi_gaussian_rational_prec_round(
            x.clone(),
            prec_abs,
            prec_arg,
            rm_abs,
            rm_arg,
        );
    assert_eq!(
        ComparableBigExponentFloatRef(&abs_alt),
        ComparableBigExponentFloatRef(&abs)
    );
    assert_eq!(
        ComparableBigExponentFloatRef(&arg_alt),
        ComparableBigExponentFloatRef(&arg)
    );
    assert_eq!(o_abs_alt, o_abs);
    assert_eq!(o_arg_alt, o_arg);
    // - agrees with the separate functions
    let (abs_alt, o_abs_alt) =
        ComplexBigExponentFloat::abs_gaussian_rational_prec_round_ref(&x, prec_abs, rm_abs);
    let (arg_alt, o_arg_alt) =
        ComplexBigExponentFloat::arg_pi_gaussian_rational_prec_round_ref(&x, prec_arg, rm_arg);
    assert_eq!(
        ComparableBigExponentFloatRef(&abs_alt),
        ComparableBigExponentFloatRef(&abs)
    );
    assert_eq!(
        ComparableBigExponentFloatRef(&arg_alt),
        ComparableBigExponentFloatRef(&arg)
    );
    assert_eq!(o_abs_alt, o_abs);
    assert_eq!(o_arg_alt, o_arg);
    // - agrees with the function of a `ComplexBigExponentFloat`, if the input can be converted
    //   exactly
    let y_exact = GaussianRational::from(x.numerator_ref());
    let y_float = ComplexBigExponentFloat::from(x.numerator_ref());
    if rm_abs != Exact && rm_arg != Exact {
        let (abs_1, arg_1, o_abs_1, o_arg_1) =
            ComplexBigExponentFloat::polar_form_pi_gaussian_rational_prec_round_ref(
                &y_exact, prec_abs, prec_arg, rm_abs, rm_arg,
            );
        let (abs_2, arg_2, o_abs_2, o_arg_2) =
            y_float.polar_form_pi_prec_round_ref(prec_abs, prec_arg, rm_abs, rm_arg);
        assert_eq!(
            ComparableBigExponentFloatRef(&abs_1),
            ComparableBigExponentFloatRef(&abs_2)
        );
        assert_eq!(
            ComparableBigExponentFloatRef(&arg_1),
            ComparableBigExponentFloatRef(&arg_2)
        );
        assert_eq!(o_abs_1, o_abs_2);
        assert_eq!(o_arg_1, o_arg_2);
    }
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
        ComplexBigExponentFloat::polar_form_pi_gaussian_rational_prec_ref(&x, prec_abs, prec_arg);
    assert!(abs.is_valid());
    assert!(arg.is_valid());
    let (abs_alt, arg_alt, o_abs_alt, o_arg_alt) =
        ComplexBigExponentFloat::polar_form_pi_gaussian_rational_prec(
            x.clone(),
            prec_abs,
            prec_arg,
        );
    assert_eq!(
        ComparableBigExponentFloatRef(&abs_alt),
        ComparableBigExponentFloatRef(&abs)
    );
    assert_eq!(
        ComparableBigExponentFloatRef(&arg_alt),
        ComparableBigExponentFloatRef(&arg)
    );
    assert_eq!(o_abs_alt, o_abs);
    assert_eq!(o_arg_alt, o_arg);
    let (abs_alt, arg_alt, o_abs_alt, o_arg_alt) =
        ComplexBigExponentFloat::polar_form_pi_gaussian_rational_prec_round_ref(
            &x, prec_abs, prec_arg, Nearest, Nearest,
        );
    assert_eq!(
        ComparableBigExponentFloatRef(&abs_alt),
        ComparableBigExponentFloatRef(&abs)
    );
    assert_eq!(
        ComparableBigExponentFloatRef(&arg_alt),
        ComparableBigExponentFloatRef(&arg)
    );
    assert_eq!(o_abs_alt, o_abs);
    assert_eq!(o_arg_alt, o_arg);
}

#[test]
fn polar_form_pi_gaussian_rational_prec_properties() {
    gaussian_rational_part_precs_gen().test_properties(polar_form_pi_gaussian_rational_prec_helper);
}
