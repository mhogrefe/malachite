// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::big_exponent_float::ComparableBigExponentFloatRef;
use malachite_float::test_util::generators::{
    gaussian_rational_unsigned_pair_gen_var_1,
    gaussian_rational_unsigned_rounding_mode_triple_gen_var_2,
    gaussian_rational_unsigned_rounding_mode_triple_gen_var_3,
    gaussian_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_1,
    gaussian_rational_unsigned_unsigned_triple_gen_var_1,
};
use malachite_float::{
    BigExponentFloat, ComparableFloatRef, ComplexBigExponentFloat, ComplexFloat,
};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_arg_gaussian_rational_prec_round() {
    let test = |x: &str, prec: u64, rm, out: &str, o_out: Ordering| {
        let x = GaussianRational::from_str(x).unwrap();
        for (y, o) in [
            ComplexFloat::arg_gaussian_rational_prec_round_ref(&x, prec, rm),
            ComplexFloat::arg_gaussian_rational_prec_round(x, prec, rm),
        ] {
            assert!(y.is_valid());
            assert_eq!(ComparableFloatRef(&y).to_string(), out);
            assert_eq!(o, o_out);
        }
    };
    test("3/5-4i/7", 1, Floor, "-1.0#1", Less);
    test("3/5-4i/7", 1, Ceiling, "-0.50#1", Greater);
    test("3/5-4i/7", 1, Down, "-0.50#1", Greater);
    test("3/5-4i/7", 1, Up, "-1.0#1", Less);
    test("3/5-4i/7", 1, Nearest, "-1.0#1", Less);
    test(
        "3/5-4i/7",
        100,
        Floor,
        "-0.76101275422472977260717583362131#100",
        Less,
    );
    test(
        "3/5-4i/7",
        100,
        Ceiling,
        "-0.76101275422472977260717583362052#100",
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        Down,
        "-0.76101275422472977260717583362052#100",
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        Up,
        "-0.76101275422472977260717583362131#100",
        Less,
    );
    test(
        "3/5-4i/7",
        100,
        Nearest,
        "-0.76101275422472977260717583362052#100",
        Greater,
    );
    test("3/5-4i/7", 20, Floor, "-0.76101303#20", Less);
    test("3/5-4i/7", 20, Ceiling, "-0.76101208#20", Greater);
    test("3/5-4i/7", 20, Down, "-0.76101208#20", Greater);
    test("3/5-4i/7", 20, Up, "-0.76101303#20", Less);
    test("3/5-4i/7", 20, Nearest, "-0.76101303#20", Less);
    test("0", 10, Nearest, "0.0", Equal);
    test("0", 10, Ceiling, "0.0", Equal);
    test("1", 10, Nearest, "0.0", Equal);
    test("1", 10, Ceiling, "0.0", Equal);
    test("-1", 10, Nearest, "3.1406#10", Less);
    test("-1", 10, Ceiling, "3.1445#10", Greater);
    test("i", 10, Nearest, "1.5703#10", Less);
    test("i", 10, Ceiling, "1.5723#10", Greater);
    test("-i", 10, Nearest, "-1.5703#10", Greater);
    test("-i", 10, Ceiling, "-1.5703#10", Greater);
    test("2", 10, Nearest, "0.0", Equal);
    test("2", 10, Ceiling, "0.0", Equal);
    test("3/5+4i/5", 10, Nearest, "0.92773#10", Greater);
    test("3/5+4i/5", 10, Ceiling, "0.92773#10", Greater);
    test("-3/4+i", 10, Nearest, "2.2148#10", Greater);
    test("-3/4+i", 10, Ceiling, "2.2148#10", Greater);
    test("-3/4-i", 10, Nearest, "-2.2148#10", Less);
    test("-3/4-i", 10, Ceiling, "-2.2109#10", Greater);
    test("4/9", 10, Nearest, "0.0", Equal);
    test("4/9", 10, Ceiling, "0.0", Equal);
    test("-4/9", 10, Nearest, "3.1406#10", Less);
    test("-4/9", 10, Ceiling, "3.1445#10", Greater);
    test("-4i/9", 10, Nearest, "-1.5703#10", Greater);
    test("-4i/9", 10, Ceiling, "-1.5703#10", Greater);
    test("1/3", 10, Nearest, "0.0", Equal);
    test("1/3", 10, Ceiling, "0.0", Equal);
    test("-1/3", 10, Nearest, "3.1406#10", Less);
    test("-1/3", 10, Ceiling, "3.1445#10", Greater);
    test("2i/3", 10, Nearest, "1.5703#10", Less);
    test("2i/3", 10, Ceiling, "1.5723#10", Greater);
    test("-1/3+i/3", 10, Nearest, "2.3555#10", Less);
    test("-1/3+i/3", 10, Ceiling, "2.3594#10", Greater);
    test("-1/3-i/3", 10, Nearest, "-2.3555#10", Greater);
    test("-1/3-i/3", 10, Ceiling, "-2.3555#10", Greater);
    test("100/3-1000i/7", 10, Nearest, "-1.3418#10", Less);
    test("100/3-1000i/7", 10, Ceiling, "-1.3398#10", Greater);
    test(
        "1/10000000000000000000000000000000000000000-i/3",
        10,
        Nearest,
        "-1.5703#10",
        Greater,
    );
    test(
        "1/10000000000000000000000000000000000000000-i/3",
        10,
        Ceiling,
        "-1.5703#10",
        Greater,
    );
    test(
        "-1/3+i/10000000000000000000000000000000000000000",
        10,
        Nearest,
        "3.1406#10",
        Less,
    );
    test(
        "-1/3+i/10000000000000000000000000000000000000000",
        10,
        Ceiling,
        "3.1445#10",
        Greater,
    );
}

#[test]
fn test_arg_gaussian_rational_prec() {
    let test = |x: &str, prec: u64, out: &str, o_out: Ordering| {
        let x = GaussianRational::from_str(x).unwrap();
        for (y, o) in [
            ComplexFloat::arg_gaussian_rational_prec_ref(&x, prec),
            ComplexFloat::arg_gaussian_rational_prec(x, prec),
        ] {
            assert!(y.is_valid());
            assert_eq!(ComparableFloatRef(&y).to_string(), out);
            assert_eq!(o, o_out);
        }
    };
    test("3/5-4i/7", 1, "-1.0#1", Less);
    test(
        "3/5-4i/7",
        100,
        "-0.76101275422472977260717583362052#100",
        Greater,
    );
    test("3/5-4i/7", 20, "-0.76101303#20", Less);
    test("0", 10, "0.0", Equal);
    test("1", 10, "0.0", Equal);
    test("-1", 10, "3.1406#10", Less);
    test("i", 10, "1.5703#10", Less);
    test("-i", 10, "-1.5703#10", Greater);
    test("2", 10, "0.0", Equal);
    test("3/5+4i/5", 10, "0.92773#10", Greater);
    test("-3/4+i", 10, "2.2148#10", Greater);
    test("-3/4-i", 10, "-2.2148#10", Less);
    test("4/9", 10, "0.0", Equal);
    test("-4/9", 10, "3.1406#10", Less);
    test("-4i/9", 10, "-1.5703#10", Greater);
    test("1/3", 10, "0.0", Equal);
    test("-1/3", 10, "3.1406#10", Less);
    test("2i/3", 10, "1.5703#10", Less);
    test("-1/3+i/3", 10, "2.3555#10", Less);
    test("-1/3-i/3", 10, "-2.3555#10", Greater);
    test("100/3-1000i/7", 10, "-1.3418#10", Less);
    test(
        "1/10000000000000000000000000000000000000000-i/3",
        10,
        "-1.5703#10",
        Greater,
    );
    test(
        "-1/3+i/10000000000000000000000000000000000000000",
        10,
        "3.1406#10",
        Less,
    );
}

#[test]
fn test_arg_with_period_gaussian_rational_prec_round() {
    let test = |x: &str, u: u64, prec: u64, rm, out: &str, o_out: Ordering| {
        let x = GaussianRational::from_str(x).unwrap();
        for (y, o) in [
            ComplexFloat::arg_with_period_gaussian_rational_prec_round_ref(&x, u, prec, rm),
            ComplexFloat::arg_with_period_gaussian_rational_prec_round(x, u, prec, rm),
        ] {
            assert!(y.is_valid());
            assert_eq!(ComparableFloatRef(&y).to_string(), out);
            assert_eq!(o, o_out);
        }
    };
    test("3/5-4i/7", 360, 1, Floor, "-64.0#1", Less);
    test("3/5-4i/7", 360, 1, Ceiling, "-32.0#1", Greater);
    test("3/5-4i/7", 360, 1, Down, "-32.0#1", Greater);
    test("3/5-4i/7", 360, 1, Up, "-64.0#1", Less);
    test("3/5-4i/7", 360, 1, Nearest, "-32.0#1", Greater);
    test(
        "3/5-4i/7",
        360,
        100,
        Floor,
        "-43.602818972703623540489732173926#100",
        Less,
    );
    test(
        "3/5-4i/7",
        360,
        100,
        Ceiling,
        "-43.602818972703623540489732173876#100",
        Greater,
    );
    test(
        "3/5-4i/7",
        360,
        100,
        Down,
        "-43.602818972703623540489732173876#100",
        Greater,
    );
    test(
        "3/5-4i/7",
        360,
        100,
        Up,
        "-43.602818972703623540489732173926#100",
        Less,
    );
    test(
        "3/5-4i/7",
        360,
        100,
        Nearest,
        "-43.602818972703623540489732173876#100",
        Greater,
    );
    test("3/5-4i/7", 360, 20, Floor, "-43.602844#20", Less);
    test("3/5-4i/7", 360, 20, Ceiling, "-43.602783#20", Greater);
    test("3/5-4i/7", 360, 20, Down, "-43.602783#20", Greater);
    test("3/5-4i/7", 360, 20, Up, "-43.602844#20", Less);
    test("3/5-4i/7", 360, 20, Nearest, "-43.602844#20", Less);
    test("0", 360, 10, Nearest, "0.0", Equal);
    test("0", 360, 10, Ceiling, "0.0", Equal);
    test("1", 360, 10, Nearest, "0.0", Equal);
    test("1", 360, 10, Ceiling, "0.0", Equal);
    test("-1", 360, 10, Nearest, "180.00#10", Equal);
    test("-1", 360, 10, Ceiling, "180.00#10", Equal);
    test("i", 360, 10, Nearest, "90.000#10", Equal);
    test("i", 360, 10, Ceiling, "90.000#10", Equal);
    test("-i", 360, 10, Nearest, "-90.000#10", Equal);
    test("-i", 360, 10, Ceiling, "-90.000#10", Equal);
    test("2", 360, 10, Nearest, "0.0", Equal);
    test("2", 360, 10, Ceiling, "0.0", Equal);
    test("3/5+4i/5", 360, 10, Nearest, "53.125#10", Less);
    test("3/5+4i/5", 360, 10, Ceiling, "53.188#10", Greater);
    test("-3/4+i", 360, 10, Nearest, "126.88#10", Greater);
    test("-3/4+i", 360, 10, Ceiling, "126.88#10", Greater);
    test("-3/4-i", 360, 10, Nearest, "-126.88#10", Less);
    test("-3/4-i", 360, 10, Ceiling, "-126.75#10", Greater);
    test("4/9", 360, 10, Nearest, "0.0", Equal);
    test("4/9", 360, 10, Ceiling, "0.0", Equal);
    test("-4/9", 360, 10, Nearest, "180.00#10", Equal);
    test("-4/9", 360, 10, Ceiling, "180.00#10", Equal);
    test("-4i/9", 360, 10, Nearest, "-90.000#10", Equal);
    test("-4i/9", 360, 10, Ceiling, "-90.000#10", Equal);
    test("1/3", 360, 10, Nearest, "0.0", Equal);
    test("1/3", 360, 10, Ceiling, "0.0", Equal);
    test("-1/3", 360, 10, Nearest, "180.00#10", Equal);
    test("-1/3", 360, 10, Ceiling, "180.00#10", Equal);
    test("2i/3", 360, 10, Nearest, "90.000#10", Equal);
    test("2i/3", 360, 10, Ceiling, "90.000#10", Equal);
    test("-1/3+i/3", 360, 10, Nearest, "135.00#10", Equal);
    test("-1/3+i/3", 360, 10, Ceiling, "135.00#10", Equal);
    test("-1/3-i/3", 360, 10, Nearest, "-135.00#10", Equal);
    test("-1/3-i/3", 360, 10, Ceiling, "-135.00#10", Equal);
    test("100/3-1000i/7", 360, 10, Nearest, "-76.875#10", Less);
    test("100/3-1000i/7", 360, 10, Ceiling, "-76.750#10", Greater);
    test(
        "1/10000000000000000000000000000000000000000-i/3",
        360,
        10,
        Nearest,
        "-90.000#10",
        Less,
    );
    test(
        "1/10000000000000000000000000000000000000000-i/3",
        360,
        10,
        Ceiling,
        "-89.875#10",
        Greater,
    );
    test(
        "-1/3+i/10000000000000000000000000000000000000000",
        360,
        10,
        Nearest,
        "180.00#10",
        Greater,
    );
    test(
        "-1/3+i/10000000000000000000000000000000000000000",
        360,
        10,
        Ceiling,
        "180.00#10",
        Greater,
    );
    test("3/5-4i/7", 0, 10, Nearest, "-0.0", Equal);
    test("0", 0, 10, Nearest, "0.0", Equal);
    test("3/5-4i/7", 1, 10, Nearest, "-0.12109#10", Greater);
    test("0", 1, 10, Nearest, "0.0", Equal);
    test("3/5-4i/7", 3, 10, Nearest, "-0.36328#10", Greater);
    test("0", 3, 10, Nearest, "0.0", Equal);
    test(
        "3/5-4i/7",
        18446744073709551615,
        10,
        Nearest,
        "-2.2338e18#10",
        Greater,
    );
    test("0", 18446744073709551615, 10, Nearest, "0.0", Equal);
    test("-1/3+i/3", 360, 8, Exact, "135.0#8", Equal);
}

#[test]
fn test_arg_with_period_gaussian_rational_prec() {
    let test = |x: &str, u: u64, prec: u64, out: &str, o_out: Ordering| {
        let x = GaussianRational::from_str(x).unwrap();
        for (y, o) in [
            ComplexFloat::arg_with_period_gaussian_rational_prec_ref(&x, u, prec),
            ComplexFloat::arg_with_period_gaussian_rational_prec(x, u, prec),
        ] {
            assert!(y.is_valid());
            assert_eq!(ComparableFloatRef(&y).to_string(), out);
            assert_eq!(o, o_out);
        }
    };
    test("3/5-4i/7", 360, 1, "-32.0#1", Greater);
    test(
        "3/5-4i/7",
        360,
        100,
        "-43.602818972703623540489732173876#100",
        Greater,
    );
    test("3/5-4i/7", 360, 20, "-43.602844#20", Less);
    test("0", 360, 10, "0.0", Equal);
    test("1", 360, 10, "0.0", Equal);
    test("-1", 360, 10, "180.00#10", Equal);
    test("i", 360, 10, "90.000#10", Equal);
    test("-i", 360, 10, "-90.000#10", Equal);
    test("2", 360, 10, "0.0", Equal);
    test("3/5+4i/5", 360, 10, "53.125#10", Less);
    test("-3/4+i", 360, 10, "126.88#10", Greater);
    test("-3/4-i", 360, 10, "-126.88#10", Less);
    test("4/9", 360, 10, "0.0", Equal);
    test("-4/9", 360, 10, "180.00#10", Equal);
    test("-4i/9", 360, 10, "-90.000#10", Equal);
    test("1/3", 360, 10, "0.0", Equal);
    test("-1/3", 360, 10, "180.00#10", Equal);
    test("2i/3", 360, 10, "90.000#10", Equal);
    test("-1/3+i/3", 360, 10, "135.00#10", Equal);
    test("-1/3-i/3", 360, 10, "-135.00#10", Equal);
    test("100/3-1000i/7", 360, 10, "-76.875#10", Less);
    test(
        "1/10000000000000000000000000000000000000000-i/3",
        360,
        10,
        "-90.000#10",
        Less,
    );
    test(
        "-1/3+i/10000000000000000000000000000000000000000",
        360,
        10,
        "180.00#10",
        Greater,
    );
    test("3/5-4i/7", 0, 10, "-0.0", Equal);
    test("0", 0, 10, "0.0", Equal);
    test("3/5-4i/7", 1, 10, "-0.12109#10", Greater);
    test("0", 1, 10, "0.0", Equal);
    test("3/5-4i/7", 3, 10, "-0.36328#10", Greater);
    test("0", 3, 10, "0.0", Equal);
    test(
        "3/5-4i/7",
        18446744073709551615,
        10,
        "-2.2338e18#10",
        Greater,
    );
    test("0", 18446744073709551615, 10, "0.0", Equal);
}

#[test]
fn test_arg_pi_gaussian_rational_prec_round() {
    let test = |x: &str, prec: u64, rm, out: &str, o_out: Ordering| {
        let x = GaussianRational::from_str(x).unwrap();
        for (y, o) in [
            ComplexFloat::arg_pi_gaussian_rational_prec_round_ref(&x, prec, rm),
            ComplexFloat::arg_pi_gaussian_rational_prec_round(x, prec, rm),
        ] {
            assert!(y.is_valid());
            assert_eq!(ComparableFloatRef(&y).to_string(), out);
            assert_eq!(o, o_out);
        }
    };
    test("3/5-4i/7", 1, Floor, "-0.25#1", Less);
    test("3/5-4i/7", 1, Ceiling, "-0.12#1", Greater);
    test("3/5-4i/7", 1, Down, "-0.12#1", Greater);
    test("3/5-4i/7", 1, Up, "-0.25#1", Less);
    test("3/5-4i/7", 1, Nearest, "-0.25#1", Less);
    test(
        "3/5-4i/7",
        100,
        Floor,
        "-0.24223788318168679744716517874400#100",
        Less,
    );
    test(
        "3/5-4i/7",
        100,
        Ceiling,
        "-0.24223788318168679744716517874380#100",
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        Down,
        "-0.24223788318168679744716517874380#100",
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        Up,
        "-0.24223788318168679744716517874400#100",
        Less,
    );
    test(
        "3/5-4i/7",
        100,
        Nearest,
        "-0.24223788318168679744716517874380#100",
        Greater,
    );
    test("3/5-4i/7", 20, Floor, "-0.24223804#20", Less);
    test("3/5-4i/7", 20, Ceiling, "-0.24223781#20", Greater);
    test("3/5-4i/7", 20, Down, "-0.24223781#20", Greater);
    test("3/5-4i/7", 20, Up, "-0.24223804#20", Less);
    test("3/5-4i/7", 20, Nearest, "-0.24223781#20", Greater);
    test("0", 10, Nearest, "0.0", Equal);
    test("0", 10, Ceiling, "0.0", Equal);
    test("1", 10, Nearest, "0.0", Equal);
    test("1", 10, Ceiling, "0.0", Equal);
    test("-1", 10, Nearest, "1.0000#10", Equal);
    test("-1", 10, Ceiling, "1.0000#10", Equal);
    test("i", 10, Nearest, "0.50000#10", Equal);
    test("i", 10, Ceiling, "0.50000#10", Equal);
    test("-i", 10, Nearest, "-0.50000#10", Equal);
    test("-i", 10, Ceiling, "-0.50000#10", Equal);
    test("2", 10, Nearest, "0.0", Equal);
    test("2", 10, Ceiling, "0.0", Equal);
    test("3/5+4i/5", 10, Nearest, "0.29541#10", Greater);
    test("3/5+4i/5", 10, Ceiling, "0.29541#10", Greater);
    test("-3/4+i", 10, Nearest, "0.70508#10", Greater);
    test("-3/4+i", 10, Ceiling, "0.70508#10", Greater);
    test("-3/4-i", 10, Nearest, "-0.70508#10", Less);
    test("-3/4-i", 10, Ceiling, "-0.70410#10", Greater);
    test("4/9", 10, Nearest, "0.0", Equal);
    test("4/9", 10, Ceiling, "0.0", Equal);
    test("-4/9", 10, Nearest, "1.0000#10", Equal);
    test("-4/9", 10, Ceiling, "1.0000#10", Equal);
    test("-4i/9", 10, Nearest, "-0.50000#10", Equal);
    test("-4i/9", 10, Ceiling, "-0.50000#10", Equal);
    test("1/3", 10, Nearest, "0.0", Equal);
    test("1/3", 10, Ceiling, "0.0", Equal);
    test("-1/3", 10, Nearest, "1.0000#10", Equal);
    test("-1/3", 10, Ceiling, "1.0000#10", Equal);
    test("2i/3", 10, Nearest, "0.50000#10", Equal);
    test("2i/3", 10, Ceiling, "0.50000#10", Equal);
    test("-1/3+i/3", 10, Nearest, "0.75000#10", Equal);
    test("-1/3+i/3", 10, Ceiling, "0.75000#10", Equal);
    test("-1/3-i/3", 10, Nearest, "-0.75000#10", Equal);
    test("-1/3-i/3", 10, Ceiling, "-0.75000#10", Equal);
    test("100/3-1000i/7", 10, Nearest, "-0.42725#10", Less);
    test("100/3-1000i/7", 10, Ceiling, "-0.42676#10", Greater);
    test(
        "1/10000000000000000000000000000000000000000-i/3",
        10,
        Nearest,
        "-0.50000#10",
        Less,
    );
    test(
        "1/10000000000000000000000000000000000000000-i/3",
        10,
        Ceiling,
        "-0.49951#10",
        Greater,
    );
    test(
        "-1/3+i/10000000000000000000000000000000000000000",
        10,
        Nearest,
        "1.0000#10",
        Greater,
    );
    test(
        "-1/3+i/10000000000000000000000000000000000000000",
        10,
        Ceiling,
        "1.0000#10",
        Greater,
    );
    test("-1/3+i/3", 2, Exact, "0.75#2", Equal);
}

#[test]
fn test_arg_pi_gaussian_rational_prec() {
    let test = |x: &str, prec: u64, out: &str, o_out: Ordering| {
        let x = GaussianRational::from_str(x).unwrap();
        for (y, o) in [
            ComplexFloat::arg_pi_gaussian_rational_prec_ref(&x, prec),
            ComplexFloat::arg_pi_gaussian_rational_prec(x, prec),
        ] {
            assert!(y.is_valid());
            assert_eq!(ComparableFloatRef(&y).to_string(), out);
            assert_eq!(o, o_out);
        }
    };
    test("3/5-4i/7", 1, "-0.25#1", Less);
    test(
        "3/5-4i/7",
        100,
        "-0.24223788318168679744716517874380#100",
        Greater,
    );
    test("3/5-4i/7", 20, "-0.24223781#20", Greater);
    test("0", 10, "0.0", Equal);
    test("1", 10, "0.0", Equal);
    test("-1", 10, "1.0000#10", Equal);
    test("i", 10, "0.50000#10", Equal);
    test("-i", 10, "-0.50000#10", Equal);
    test("2", 10, "0.0", Equal);
    test("3/5+4i/5", 10, "0.29541#10", Greater);
    test("-3/4+i", 10, "0.70508#10", Greater);
    test("-3/4-i", 10, "-0.70508#10", Less);
    test("4/9", 10, "0.0", Equal);
    test("-4/9", 10, "1.0000#10", Equal);
    test("-4i/9", 10, "-0.50000#10", Equal);
    test("1/3", 10, "0.0", Equal);
    test("-1/3", 10, "1.0000#10", Equal);
    test("2i/3", 10, "0.50000#10", Equal);
    test("-1/3+i/3", 10, "0.75000#10", Equal);
    test("-1/3-i/3", 10, "-0.75000#10", Equal);
    test("100/3-1000i/7", 10, "-0.42725#10", Less);
    test(
        "1/10000000000000000000000000000000000000000-i/3",
        10,
        "-0.50000#10",
        Less,
    );
    test(
        "-1/3+i/10000000000000000000000000000000000000000",
        10,
        "1.0000#10",
        Greater,
    );
}

#[test]
#[should_panic]
fn arg_gaussian_rational_prec_round_fail_1() {
    ComplexFloat::arg_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        Floor,
    );
}

#[test]
#[should_panic]
fn arg_gaussian_rational_prec_round_ref_fail_1() {
    ComplexFloat::arg_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        Floor,
    );
}

#[test]
#[should_panic]
fn arg_gaussian_rational_prec_round_fail_2() {
    ComplexFloat::arg_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        Exact,
    );
}

#[test]
#[should_panic]
fn arg_gaussian_rational_prec_round_ref_fail_2() {
    ComplexFloat::arg_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        Exact,
    );
}

#[test]
#[should_panic]
fn arg_gaussian_rational_prec_fail_1() {
    ComplexFloat::arg_gaussian_rational_prec(GaussianRational::from_str("3/5-4i/7").unwrap(), 0);
}

#[test]
#[should_panic]
fn arg_gaussian_rational_prec_ref_fail_1() {
    ComplexFloat::arg_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
    );
}

#[test]
#[should_panic]
fn arg_with_period_gaussian_rational_prec_round_fail_1() {
    ComplexFloat::arg_with_period_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        360,
        0,
        Floor,
    );
}

#[test]
#[should_panic]
fn arg_with_period_gaussian_rational_prec_round_ref_fail_1() {
    ComplexFloat::arg_with_period_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        360,
        0,
        Floor,
    );
}

#[test]
#[should_panic]
fn arg_with_period_gaussian_rational_prec_round_fail_2() {
    ComplexFloat::arg_with_period_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        360,
        5,
        Exact,
    );
}

#[test]
#[should_panic]
fn arg_with_period_gaussian_rational_prec_round_ref_fail_2() {
    ComplexFloat::arg_with_period_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        360,
        5,
        Exact,
    );
}

#[test]
#[should_panic]
fn arg_with_period_gaussian_rational_prec_fail_1() {
    ComplexFloat::arg_with_period_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        360,
        0,
    );
}

#[test]
#[should_panic]
fn arg_with_period_gaussian_rational_prec_ref_fail_1() {
    ComplexFloat::arg_with_period_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        360,
        0,
    );
}

#[test]
#[should_panic]
fn arg_pi_gaussian_rational_prec_round_fail_1() {
    ComplexFloat::arg_pi_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        Floor,
    );
}

#[test]
#[should_panic]
fn arg_pi_gaussian_rational_prec_round_ref_fail_1() {
    ComplexFloat::arg_pi_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        Floor,
    );
}

#[test]
#[should_panic]
fn arg_pi_gaussian_rational_prec_round_fail_2() {
    ComplexFloat::arg_pi_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        Exact,
    );
}

#[test]
#[should_panic]
fn arg_pi_gaussian_rational_prec_round_ref_fail_2() {
    ComplexFloat::arg_pi_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        Exact,
    );
}

#[test]
#[should_panic]
fn arg_pi_gaussian_rational_prec_fail_1() {
    ComplexFloat::arg_pi_gaussian_rational_prec(GaussianRational::from_str("3/5-4i/7").unwrap(), 0);
}

#[test]
#[should_panic]
fn arg_pi_gaussian_rational_prec_ref_fail_1() {
    ComplexFloat::arg_pi_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
    );
}

#[allow(clippy::needless_pass_by_value)]
fn arg_gaussian_rational_prec_round_helper((x, prec, rm): (GaussianRational, u64, RoundingMode)) {
    let (y, o) = ComplexFloat::arg_gaussian_rational_prec_round_ref(&x, prec, rm);
    assert!(y.is_valid());
    let (y_alt, o_alt) = ComplexFloat::arg_gaussian_rational_prec_round(x.clone(), prec, rm);
    assert_eq!(ComparableFloatRef(&y_alt), ComparableFloatRef(&y));
    assert_eq!(o_alt, o);
    // - agrees with `ComplexBigExponentFloat`, if nothing overflows or underflows
    if y.is_finite() && y != 0u32 {
        let (y_alt, o_alt) =
            ComplexBigExponentFloat::arg_gaussian_rational_prec_round_ref(&x, prec, rm);
        assert_eq!(
            ComparableBigExponentFloatRef(&y_alt),
            ComparableBigExponentFloatRef(&BigExponentFloat::from(&y))
        );
        assert_eq!(o_alt, o);
    }
    // - multiplying by a positive number does not change the argument
    let (y_alt, o_alt) =
        ComplexFloat::arg_gaussian_rational_prec_round(&x * GaussianRational::from(3u32), prec, rm);
    assert_eq!(ComparableFloatRef(&y_alt), ComparableFloatRef(&y));
    assert_eq!(o_alt, o);
}

#[test]
fn arg_gaussian_rational_prec_round_properties() {
    gaussian_rational_unsigned_rounding_mode_triple_gen_var_2()
        .test_properties(arg_gaussian_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn arg_gaussian_rational_prec_helper((x, prec): (GaussianRational, u64)) {
    let (y, o) = ComplexFloat::arg_gaussian_rational_prec_ref(&x, prec);
    assert!(y.is_valid());
    let (y_alt, o_alt) = ComplexFloat::arg_gaussian_rational_prec(x.clone(), prec);
    assert_eq!(ComparableFloatRef(&y_alt), ComparableFloatRef(&y));
    assert_eq!(o_alt, o);
    let (y_alt, o_alt) = ComplexFloat::arg_gaussian_rational_prec_round_ref(&x, prec, Nearest);
    assert_eq!(ComparableFloatRef(&y_alt), ComparableFloatRef(&y));
    assert_eq!(o_alt, o);
}

#[test]
fn arg_gaussian_rational_prec_properties() {
    gaussian_rational_unsigned_pair_gen_var_1().test_properties(arg_gaussian_rational_prec_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn arg_with_period_gaussian_rational_prec_round_helper(
    (x, u, prec, rm): (GaussianRational, u64, u64, RoundingMode),
) {
    let (y, o) = ComplexFloat::arg_with_period_gaussian_rational_prec_round_ref(&x, u, prec, rm);
    assert!(y.is_valid());
    let (y_alt, o_alt) =
        ComplexFloat::arg_with_period_gaussian_rational_prec_round(x.clone(), u, prec, rm);
    assert_eq!(ComparableFloatRef(&y_alt), ComparableFloatRef(&y));
    assert_eq!(o_alt, o);
    // - agrees with `ComplexBigExponentFloat`, if nothing overflows or underflows
    if y.is_finite() && y != 0u32 {
        let (y_alt, o_alt) =
            ComplexBigExponentFloat::arg_with_period_gaussian_rational_prec_round_ref(
                &x, u, prec, rm,
            );
        assert_eq!(
            ComparableBigExponentFloatRef(&y_alt),
            ComparableBigExponentFloatRef(&BigExponentFloat::from(&y))
        );
        assert_eq!(o_alt, o);
    }
    // - multiplying by a positive number does not change the argument
    let (y_alt, o_alt) = ComplexFloat::arg_with_period_gaussian_rational_prec_round(
        &x * GaussianRational::from(3u32),
        u,
        prec,
        rm,
    );
    assert_eq!(ComparableFloatRef(&y_alt), ComparableFloatRef(&y));
    assert_eq!(o_alt, o);
}

#[test]
fn arg_with_period_gaussian_rational_prec_round_properties() {
    gaussian_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_1()
        .test_properties(arg_with_period_gaussian_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn arg_with_period_gaussian_rational_prec_helper((x, u, prec): (GaussianRational, u64, u64)) {
    let (y, o) = ComplexFloat::arg_with_period_gaussian_rational_prec_ref(&x, u, prec);
    assert!(y.is_valid());
    let (y_alt, o_alt) = ComplexFloat::arg_with_period_gaussian_rational_prec(x.clone(), u, prec);
    assert_eq!(ComparableFloatRef(&y_alt), ComparableFloatRef(&y));
    assert_eq!(o_alt, o);
    let (y_alt, o_alt) =
        ComplexFloat::arg_with_period_gaussian_rational_prec_round_ref(&x, u, prec, Nearest);
    assert_eq!(ComparableFloatRef(&y_alt), ComparableFloatRef(&y));
    assert_eq!(o_alt, o);
}

#[test]
fn arg_with_period_gaussian_rational_prec_properties() {
    gaussian_rational_unsigned_unsigned_triple_gen_var_1()
        .test_properties(arg_with_period_gaussian_rational_prec_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn arg_pi_gaussian_rational_prec_round_helper(
    (x, prec, rm): (GaussianRational, u64, RoundingMode),
) {
    let (y, o) = ComplexFloat::arg_pi_gaussian_rational_prec_round_ref(&x, prec, rm);
    assert!(y.is_valid());
    let (y_alt, o_alt) = ComplexFloat::arg_pi_gaussian_rational_prec_round(x.clone(), prec, rm);
    assert_eq!(ComparableFloatRef(&y_alt), ComparableFloatRef(&y));
    assert_eq!(o_alt, o);
    // - agrees with `ComplexBigExponentFloat`, if nothing overflows or underflows
    if y.is_finite() && y != 0u32 {
        let (y_alt, o_alt) =
            ComplexBigExponentFloat::arg_pi_gaussian_rational_prec_round_ref(&x, prec, rm);
        assert_eq!(
            ComparableBigExponentFloatRef(&y_alt),
            ComparableBigExponentFloatRef(&BigExponentFloat::from(&y))
        );
        assert_eq!(o_alt, o);
    }
    // - multiplying by a positive number does not change the argument
    let (y_alt, o_alt) = ComplexFloat::arg_pi_gaussian_rational_prec_round(
        &x * GaussianRational::from(3u32),
        prec,
        rm,
    );
    assert_eq!(ComparableFloatRef(&y_alt), ComparableFloatRef(&y));
    assert_eq!(o_alt, o);
}

#[test]
fn arg_pi_gaussian_rational_prec_round_properties() {
    gaussian_rational_unsigned_rounding_mode_triple_gen_var_3()
        .test_properties(arg_pi_gaussian_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn arg_pi_gaussian_rational_prec_helper((x, prec): (GaussianRational, u64)) {
    let (y, o) = ComplexFloat::arg_pi_gaussian_rational_prec_ref(&x, prec);
    assert!(y.is_valid());
    let (y_alt, o_alt) = ComplexFloat::arg_pi_gaussian_rational_prec(x.clone(), prec);
    assert_eq!(ComparableFloatRef(&y_alt), ComparableFloatRef(&y));
    assert_eq!(o_alt, o);
    let (y_alt, o_alt) = ComplexFloat::arg_pi_gaussian_rational_prec_round_ref(&x, prec, Nearest);
    assert_eq!(ComparableFloatRef(&y_alt), ComparableFloatRef(&y));
    assert_eq!(o_alt, o);
}

#[test]
fn arg_pi_gaussian_rational_prec_properties() {
    gaussian_rational_unsigned_pair_gen_var_1()
        .test_properties(arg_pi_gaussian_rational_prec_helper);
}
